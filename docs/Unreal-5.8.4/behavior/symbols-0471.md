# Записи 470001–471000

[По модулям](README.md) · [Предыдущий том](symbols-0470.md) · [Следующий том](symbols-0472.md)

<a id="sym-470001"></a>

## FRtspMediaPlayer::Open

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 33 · prototype

```
bool FRtspMediaPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions)
```

[Разбор связанной реализации](symbols-0470.md#sym-469977)

<a id="sym-470002"></a>

## FRtspMediaPlayer::TickInput

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 34 · prototype

```
void FRtspMediaPlayer::TickInput(FTimespan InDeltaTime,FTimespan InTimecode)
```

[Разбор связанной реализации](symbols-0470.md#sym-469978)

<a id="sym-470003"></a>

## FRtspMediaPlayer::GetVideoTrackFormat

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 38 · prototype

```
bool FRtspMediaPlayer::GetVideoTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0470.md#sym-469981)

Комментарий исходника

```
Overridden from FStreamingMediaPlayerBase
```

<a id="sym-470004"></a>

## FRtspMediaPlayer::HandleOnClientStateChanged

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 42 · prototype

```
void FRtspMediaPlayer::HandleOnClientStateChanged(ERtspClientState InNewState,ERtspClientState InOldState)
```

[Разбор связанной реализации](symbols-0470.md#sym-469982)

<a id="sym-470005"></a>

## FRtspMediaPlayer::HandleOnRtpPacketReceived

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 43 · prototype

```
void FRtspMediaPlayer::HandleOnRtpPacketReceived(FRtpPacket InPacket)
```

[Разбор связанной реализации](symbols-0470.md#sym-469983)

<a id="sym-470006"></a>

## FRtspMediaPlayer::HandleOnSdpSessionReceived

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 44 · prototype

```
void FRtspMediaPlayer::HandleOnSdpSessionReceived(const FSdpSession & InSession)
```

[Разбор связанной реализации](symbols-0470.md#sym-469984)

<a id="sym-470007"></a>

## FRtspMediaPlayer::HandleOnVideoDimensions

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 45 · prototype

```
void FRtspMediaPlayer::HandleOnVideoDimensions(int32 InWidth,int32 InHeight)
```

[Разбор связанной реализации](symbols-0470.md#sym-469985)

<a id="sym-470008"></a>

## FRtspMediaPlayer::HandleOnDecoderError

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 46 · prototype

```
void FRtspMediaPlayer::HandleOnDecoderError()
```

[Разбор связанной реализации](symbols-0470.md#sym-469987)

<a id="sym-470009"></a>

## FRtspMediaPlayer::ResetClient

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 48 · prototype

```
void FRtspMediaPlayer::ResetClient()
```

[Разбор связанной реализации](symbols-0470.md#sym-469989)

<a id="sym-470010"></a>

## FRtspMediaPlayer::ResetDecoder

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 49 · prototype

```
void FRtspMediaPlayer::ResetDecoder()
```

[Разбор связанной реализации](symbols-0470.md#sym-469990)

<a id="sym-470011"></a>

## FRtspMediaPlayer::ResetRestartState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 50 · prototype

```
void FRtspMediaPlayer::ResetRestartState()
```

[Разбор связанной реализации](symbols-0470.md#sym-469991)

<a id="sym-470012"></a>

## FRtspMediaPlayer::InitializeClient

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 52 · prototype

```
void FRtspMediaPlayer::InitializeClient()
```

[Разбор связанной реализации](symbols-0470.md#sym-469992)

<a id="sym-470013"></a>

## FRtspMediaPlayer::HandlePlayerError

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 53 · prototype

```
void FRtspMediaPlayer::HandlePlayerError()
```

[Разбор связанной реализации](symbols-0470.md#sym-469993)

<a id="sym-470014"></a>

## FRtspMediaPlayer::ScheduleRestart

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 54 · prototype

```
void FRtspMediaPlayer::ScheduleRestart()
```

[Разбор связанной реализации](symbols-0470.md#sym-469994)

<a id="sym-470015"></a>

## FStreamingMediaPlayerBase::FStreamingMediaPlayerBase

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 9 · function

```
FStreamingMediaPlayerBase::FStreamingMediaPlayerBase(IMediaEventSink & InEventSink)
```

AST · строки 9–11

```
10 Инициализирует — : EventSink(InEventSink)
11 Пустое тело функции.
```

<a id="sym-470016"></a>

## FStreamingMediaPlayerBase::SetState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 13 · function

```
void FStreamingMediaPlayerBase::SetState(EMediaState InNewState)
```

AST · строки 13–19

```
15 Если (CurrentState != InNewState)
17   Записывает в CurrentState значение InNewState
```

<a id="sym-470017"></a>

## FStreamingMediaPlayerBase::GetCache

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 23 · function

```
IMediaCache & FStreamingMediaPlayerBase::GetCache()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 23–26

```
25 Возвращает *this
```

<a id="sym-470018"></a>

## FStreamingMediaPlayerBase::GetControls

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 28 · function

```
IMediaControls & FStreamingMediaPlayerBase::GetControls()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 28–31

```
30 Возвращает *this
```

<a id="sym-470019"></a>

## FStreamingMediaPlayerBase::GetInfo

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 33 · function

```
FString FStreamingMediaPlayerBase::GetInfo() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–37

```
36 Возвращает FString()
```

<a id="sym-470020"></a>

## FStreamingMediaPlayerBase::GetStats

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 39 · function

```
FString FStreamingMediaPlayerBase::GetStats() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–43

```
42 Возвращает FString()
```

<a id="sym-470021"></a>

## FStreamingMediaPlayerBase::GetTracks

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 45 · function

```
IMediaTracks & FStreamingMediaPlayerBase::GetTracks()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 45–48

```
47 Возвращает *this
```

<a id="sym-470022"></a>

## FStreamingMediaPlayerBase::GetUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 50 · function

```
FString FStreamingMediaPlayerBase::GetUrl() const
```

AST · строки 50–53

```
52 Возвращает CurrentUrl
```

<a id="sym-470023"></a>

## FStreamingMediaPlayerBase::GetView

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 55 · function

```
IMediaView & FStreamingMediaPlayerBase::GetView()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 55–58

```
57 Возвращает *this
```

<a id="sym-470024"></a>

## FStreamingMediaPlayerBase::Open

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 60 · function

```
bool FStreamingMediaPlayerBase::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive,const FString & InOriginalUrl,const IMediaOptions * InOptions)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–64

```
63 Возвращает false
```

<a id="sym-470025"></a>

## FStreamingMediaPlayerBase::CanControl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 70 · function

```
bool FStreamingMediaPlayerBase::CanControl(EMediaControl InControl) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–74

```
73 Возвращает false
```

<a id="sym-470026"></a>

## FStreamingMediaPlayerBase::GetDuration

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 76 · function

```
FTimespan FStreamingMediaPlayerBase::GetDuration() const
```

Возвращает результат FTimespan::MaxValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает FTimespan::MaxValue()
```

<a id="sym-470027"></a>

## FStreamingMediaPlayerBase::GetRate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 81 · function

```
float FStreamingMediaPlayerBase::GetRate() const
```

AST · строки 81–85

```
84 Возвращает 1.0f
```

<a id="sym-470028"></a>

## FStreamingMediaPlayerBase::GetState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 87 · function

```
EMediaState FStreamingMediaPlayerBase::GetState() const
```

AST · строки 87–90

```
89 Возвращает CurrentState
```

<a id="sym-470029"></a>

## FStreamingMediaPlayerBase::GetStatus

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 92 · function

```
EMediaStatus FStreamingMediaPlayerBase::GetStatus() const
```

AST · строки 92–96

```
95 Возвращает CurrentStatus
```

<a id="sym-470030"></a>

## FStreamingMediaPlayerBase::GetSupportedRates

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 98 · function

```
TRangeSet<float> FStreamingMediaPlayerBase::GetSupportedRates(EMediaRateThinning InThinning) const
```

AST · строки 98–104

```
101 Объявляет — TRangeSet<float> Rates;
102 Вызывает Rates.Add(TRange<float>(1.0f))
103 Возвращает Rates
```

<a id="sym-470031"></a>

## FStreamingMediaPlayerBase::IsLooping

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 106 · function

```
bool FStreamingMediaPlayerBase::IsLooping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–109

```
108 Возвращает false
```

<a id="sym-470032"></a>

## FStreamingMediaPlayerBase::Seek

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 111 · function

```
bool FStreamingMediaPlayerBase::Seek(const FTimespan & InTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-470033"></a>

## FStreamingMediaPlayerBase::SetLooping

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 116 · function

```
bool FStreamingMediaPlayerBase::SetLooping(bool bInLooping)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–119

```
118 Возвращает false
```

<a id="sym-470034"></a>

## FStreamingMediaPlayerBase::SetRate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 121 · function

```
bool FStreamingMediaPlayerBase::SetRate(float InRate)
```

Возвращает результат FMath::IsNearlyEqual с аргументами InRate, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–125

```
124 Возвращает FMath::IsNearlyEqual(InRate, 1.0f)
```

<a id="sym-470035"></a>

## FStreamingMediaPlayerBase::GetAudioTrackFormat

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 131 · function

```
bool FStreamingMediaPlayerBase::GetAudioTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–135

```
134 Возвращает false
```

<a id="sym-470036"></a>

## FStreamingMediaPlayerBase::GetNumTracks

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 137 · function

```
int32 FStreamingMediaPlayerBase::GetNumTracks(EMediaTrackType InTrackType) const
```

AST · строки 137–145

```
139 Выбор ветви — switch (InTrackType)
141   Ветка EMediaTrackType::Video
141     Возвращает NumVideoTracks
142   Ветка EMediaTrackType::Audio
142     Возвращает NumAudioTracks
143   Ветка default
143     Возвращает 0
```

<a id="sym-470037"></a>

## FStreamingMediaPlayerBase::GetNumTrackFormats

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 147 · function

```
int32 FStreamingMediaPlayerBase::GetNumTrackFormats(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 147–160

```
150 Если (InTrackIndex != 0)
152   Возвращает 0
154 Выбор ветви — switch (InTrackType)
156   Ветка EMediaTrackType::Video
156     Возвращает NumVideoTracks > 0 ? 1 : 0
157   Ветка EMediaTrackType::Audio
157     Возвращает NumAudioTracks > 0 ? 1 : 0
158   Ветка default
158     Возвращает 0
```

<a id="sym-470038"></a>

## FStreamingMediaPlayerBase::GetSelectedTrack

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 162 · function

```
int32 FStreamingMediaPlayerBase::GetSelectedTrack(EMediaTrackType InTrackType) const
```

AST · строки 162–170

```
164 Выбор ветви — switch (InTrackType)
166   Ветка EMediaTrackType::Video
166     Возвращает SelectedVideoTrack
167   Ветка EMediaTrackType::Audio
167     Возвращает SelectedAudioTrack
168   Ветка default
168     Возвращает INDEX_NONE
```

<a id="sym-470039"></a>

## FStreamingMediaPlayerBase::GetTrackDisplayName

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 172 · function

```
FText FStreamingMediaPlayerBase::GetTrackDisplayName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 172–180

```
174 Выбор ветви — switch (InTrackType)
176   Ветка EMediaTrackType::Video
176     Возвращает NumVideoTracks > 0 ? LOCTEXT("VideoTrackDisplayName", "Video") : FText()
177   Ветка EMediaTrackType::Audio
177     Возвращает NumAudioTracks > 0 ? LOCTEXT("AudioTrackDisplayName", "Audio") : FText()
178   Ветка default
178     Возвращает FText()
```

<a id="sym-470040"></a>

## FStreamingMediaPlayerBase::GetTrackFormat

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 182 · function

```
int32 FStreamingMediaPlayerBase::GetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 182–196

```
184 Если (InTrackIndex == 0)
186   Если (InTrackType == EMediaTrackType::Video && NumVideoTracks > 0)
188     Возвращает 0
190   Иначе
190     Если (InTrackType == EMediaTrackType::Audio && NumAudioTracks > 0)
192       Возвращает 0
195 Возвращает INDEX_NONE
```

<a id="sym-470041"></a>

## FStreamingMediaPlayerBase::GetTrackLanguage

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 198 · function

```
FString FStreamingMediaPlayerBase::GetTrackLanguage(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает FString()
```

<a id="sym-470042"></a>

## FStreamingMediaPlayerBase::GetTrackName

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 203 · function

```
FString FStreamingMediaPlayerBase::GetTrackName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 203–211

```
205 Выбор ветви — switch (InTrackType)
207   Ветка EMediaTrackType::Video
207     Возвращает NumVideoTracks > 0 ? TEXT("video") : FString()
208   Ветка EMediaTrackType::Audio
208     Возвращает NumAudioTracks > 0 ? TEXT("audio") : FString()
209   Ветка default
209     Возвращает FString()
```

<a id="sym-470043"></a>

## FStreamingMediaPlayerBase::GetVideoTrackFormat

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 213 · function

```
bool FStreamingMediaPlayerBase::GetVideoTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 213–217

```
216 Возвращает false
```

<a id="sym-470044"></a>

## FStreamingMediaPlayerBase::SelectTrack

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 219 · function

```
bool FStreamingMediaPlayerBase::SelectTrack(EMediaTrackType InTrackType,int32 InTrackIndex)
```

AST · строки 219–245

```
221 Если (InTrackIndex < 0 && InTrackIndex != INDEX_NONE)
223   Возвращает false
226 Выбор ветви — switch (InTrackType)
228   Ветка EMediaTrackType::Video
229     Если (InTrackIndex >= NumVideoTracks)
231       Возвращает false
233     Записывает в SelectedVideoTrack значение InTrackIndex
234     Возвращает true
235   Ветка EMediaTrackType::Audio
236     Если (InTrackIndex >= NumAudioTracks)
238       Возвращает false
240     Записывает в SelectedAudioTrack значение InTrackIndex
241     Возвращает true
242   Ветка default
243     Возвращает false
```

<a id="sym-470045"></a>

## FStreamingMediaPlayerBase::SetTrackFormat

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 247 · function

```
bool FStreamingMediaPlayerBase::SetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex,int32 InFormatIndex)
```

AST · строки 247–265

```
250 Если (InFormatIndex != 0)
252   Возвращает false
256 Выбор ветви — switch (InTrackType)
258   Ветка EMediaTrackType::Video
259     Возвращает InTrackIndex == 0 && NumVideoTracks > 0
260   Ветка EMediaTrackType::Audio
261     Возвращает InTrackIndex == 0 && NumAudioTracks > 0
262   Ветка default
263     Возвращает false
```

<a id="sym-470046"></a>

## FStreamingMediaPlayerBase::SetVideoTrackFrameRate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.cpp, строка 267 · function

```
bool FStreamingMediaPlayerBase::SetVideoTrackFrameRate(int32 InTrackIndex,int32 InFormatIndex,float InFrameRate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–271

```
270 Возвращает false
```

<a id="sym-470047"></a>

## FStreamingMediaPlayerBase::FStreamingMediaPlayerBase

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 21 · prototype

```
FStreamingMediaPlayerBase::FStreamingMediaPlayerBase(IMediaEventSink & MediaEventSink)
```

[Разбор связанной реализации](symbols-0471.md#sym-470015)

<a id="sym-470048"></a>

## FStreamingMediaPlayerBase::~FStreamingMediaPlayerBase

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 22 · prototype

```
FStreamingMediaPlayerBase::~FStreamingMediaPlayerBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-470049"></a>

## FStreamingMediaPlayerBase::Close

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 24 · prototype

```
void FStreamingMediaPlayerBase::Close()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470050"></a>

## FStreamingMediaPlayerBase::GetPlayerPluginGUID

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 25 · prototype

```
FGuid FStreamingMediaPlayerBase::GetPlayerPluginGUID() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470051"></a>

## FStreamingMediaPlayerBase::GetSamples

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 26 · prototype

```
IMediaSamples & FStreamingMediaPlayerBase::GetSamples()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470052"></a>

## FStreamingMediaPlayerBase::Open

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 27 · prototype

```
bool FStreamingMediaPlayerBase::Open(const FString & InUrl,const IMediaOptions * InOptions)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470053"></a>

## FStreamingMediaPlayerBase::GetCache

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 30 · prototype

```
IMediaCache & FStreamingMediaPlayerBase::GetCache()
```

[Разбор связанной реализации](symbols-0471.md#sym-470017)

Комментарий исходника

```
~ Begin IMediaPlayer
```

<a id="sym-470054"></a>

## FStreamingMediaPlayerBase::GetControls

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 31 · prototype

```
IMediaControls & FStreamingMediaPlayerBase::GetControls()
```

[Разбор связанной реализации](symbols-0471.md#sym-470018)

<a id="sym-470055"></a>

## FStreamingMediaPlayerBase::GetInfo

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 32 · prototype

```
FString FStreamingMediaPlayerBase::GetInfo() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470019)

<a id="sym-470056"></a>

## FStreamingMediaPlayerBase::GetStats

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 33 · prototype

```
FString FStreamingMediaPlayerBase::GetStats() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470020)

<a id="sym-470057"></a>

## FStreamingMediaPlayerBase::GetTracks

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 34 · prototype

```
IMediaTracks & FStreamingMediaPlayerBase::GetTracks()
```

[Разбор связанной реализации](symbols-0471.md#sym-470021)

<a id="sym-470058"></a>

## FStreamingMediaPlayerBase::GetUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 35 · prototype

```
FString FStreamingMediaPlayerBase::GetUrl() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470022)

<a id="sym-470059"></a>

## FStreamingMediaPlayerBase::GetView

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 36 · prototype

```
IMediaView & FStreamingMediaPlayerBase::GetView()
```

[Разбор связанной реализации](symbols-0471.md#sym-470023)

<a id="sym-470060"></a>

## FStreamingMediaPlayerBase::Open

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 37 · prototype

```
bool FStreamingMediaPlayerBase::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive,const FString & InOriginalUrl,const IMediaOptions * InOptions)
```

[Разбор связанной реализации](symbols-0471.md#sym-470024)

<a id="sym-470061"></a>

## FStreamingMediaPlayerBase::CanControl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 41 · prototype

```
bool FStreamingMediaPlayerBase::CanControl(EMediaControl InControl) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470025)

Комментарий исходника

```
~ Begin IMediaControls
```

<a id="sym-470062"></a>

## FStreamingMediaPlayerBase::GetDuration

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 42 · prototype

```
FTimespan FStreamingMediaPlayerBase::GetDuration() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470026)

<a id="sym-470063"></a>

## FStreamingMediaPlayerBase::GetRate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 43 · prototype

```
float FStreamingMediaPlayerBase::GetRate() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470027)

<a id="sym-470064"></a>

## FStreamingMediaPlayerBase::GetState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 44 · prototype

```
EMediaState FStreamingMediaPlayerBase::GetState() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470028)

<a id="sym-470065"></a>

## FStreamingMediaPlayerBase::GetStatus

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 45 · prototype

```
EMediaStatus FStreamingMediaPlayerBase::GetStatus() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470029)

<a id="sym-470066"></a>

## FStreamingMediaPlayerBase::GetSupportedRates

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 46 · prototype

```
TRangeSet<float> FStreamingMediaPlayerBase::GetSupportedRates(EMediaRateThinning InThinning) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470030)

<a id="sym-470067"></a>

## FStreamingMediaPlayerBase::IsLooping

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 47 · prototype

```
bool FStreamingMediaPlayerBase::IsLooping() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470031)

<a id="sym-470068"></a>

## FStreamingMediaPlayerBase::Seek

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 48 · prototype

```
bool FStreamingMediaPlayerBase::Seek(const FTimespan & InTime)
```

[Разбор связанной реализации](symbols-0471.md#sym-470032)

<a id="sym-470069"></a>

## FStreamingMediaPlayerBase::SetLooping

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 49 · prototype

```
bool FStreamingMediaPlayerBase::SetLooping(bool bInLooping)
```

[Разбор связанной реализации](symbols-0471.md#sym-470033)

<a id="sym-470070"></a>

## FStreamingMediaPlayerBase::SetRate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 50 · prototype

```
bool FStreamingMediaPlayerBase::SetRate(float InRate)
```

[Разбор связанной реализации](symbols-0471.md#sym-470034)

<a id="sym-470071"></a>

## FStreamingMediaPlayerBase::GetAudioTrackFormat

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 54 · prototype

```
bool FStreamingMediaPlayerBase::GetAudioTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470035)

Комментарий исходника

```
~ Begin IMediaTracks
```

<a id="sym-470072"></a>

## FStreamingMediaPlayerBase::GetNumTracks

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 55 · prototype

```
int32 FStreamingMediaPlayerBase::GetNumTracks(EMediaTrackType InTrackType) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470036)

<a id="sym-470073"></a>

## FStreamingMediaPlayerBase::GetNumTrackFormats

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 56 · prototype

```
int32 FStreamingMediaPlayerBase::GetNumTrackFormats(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470037)

<a id="sym-470074"></a>

## FStreamingMediaPlayerBase::GetSelectedTrack

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 57 · prototype

```
int32 FStreamingMediaPlayerBase::GetSelectedTrack(EMediaTrackType InTrackType) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470038)

<a id="sym-470075"></a>

## FStreamingMediaPlayerBase::GetTrackDisplayName

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 58 · prototype

```
FText FStreamingMediaPlayerBase::GetTrackDisplayName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470039)

<a id="sym-470076"></a>

## FStreamingMediaPlayerBase::GetTrackFormat

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 59 · prototype

```
int32 FStreamingMediaPlayerBase::GetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470040)

<a id="sym-470077"></a>

## FStreamingMediaPlayerBase::GetTrackLanguage

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 60 · prototype

```
FString FStreamingMediaPlayerBase::GetTrackLanguage(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470041)

<a id="sym-470078"></a>

## FStreamingMediaPlayerBase::GetTrackName

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 61 · prototype

```
FString FStreamingMediaPlayerBase::GetTrackName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470042)

<a id="sym-470079"></a>

## FStreamingMediaPlayerBase::GetVideoTrackFormat

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 62 · prototype

```
bool FStreamingMediaPlayerBase::GetVideoTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470043)

<a id="sym-470080"></a>

## FStreamingMediaPlayerBase::SelectTrack

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 63 · prototype

```
bool FStreamingMediaPlayerBase::SelectTrack(EMediaTrackType InTrackType,int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0471.md#sym-470044)

<a id="sym-470081"></a>

## FStreamingMediaPlayerBase::SetTrackFormat

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 64 · prototype

```
bool FStreamingMediaPlayerBase::SetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex,int32 InFormatIndex)
```

[Разбор связанной реализации](symbols-0471.md#sym-470045)

<a id="sym-470082"></a>

## FStreamingMediaPlayerBase::SetVideoTrackFrameRate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 65 · prototype

```
bool FStreamingMediaPlayerBase::SetVideoTrackFrameRate(int32 InTrackIndex,int32 InFormatIndex,float InFrameRate)
```

[Разбор связанной реализации](symbols-0471.md#sym-470046)

<a id="sym-470083"></a>

## FStreamingMediaPlayerBase::SetState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/StreamingMediaPlayerBase.h, строка 70 · prototype

```
void FStreamingMediaPlayerBase::SetState(EMediaState InNewState)
```

[Разбор связанной реализации](symbols-0471.md#sym-470016)

<a id="sym-470084"></a>

## FRtpCpuBufferWorker::FRtpCpuBufferWorker

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.cpp, строка 15 · function

```
FRtpCpuBufferWorker::FRtpCpuBufferWorker()
```

AST · строки 15–19

```
16 Инициализирует — : bStopping(false)
18 Записывает в WaitEvent значение FPlatformProcess::GetSynchEventFromPool()
```

<a id="sym-470085"></a>

## FRtpCpuBufferWorker::~FRtpCpuBufferWorker

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.cpp, строка 21 · function

```
FRtpCpuBufferWorker::~FRtpCpuBufferWorker()
```

AST · строки 21–40

```
23 Вызывает bStopping.store(true)
25 Если (WaitEvent)
27   Вызывает WaitEvent->Trigger()
30 Если (Thread.IsValid())
32   Вызывает Thread->WaitForCompletion()
35 Если (WaitEvent)
37   Вызывает FPlatformProcess::ReturnSynchEventToPool(WaitEvent)
38   Записывает в WaitEvent значение nullptr
```

<a id="sym-470086"></a>

## FRtpCpuBufferWorker::Start

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.cpp, строка 42 · function

```
bool FRtpCpuBufferWorker::Start(FMediaSamples * InSamples)
```

AST · строки 42–61

```
44 Если (!InSamples)
46   Вызывает UE_LOGF(LogRtspMedia, Error, "CPU buffer worker requires a valid FMediaSamples")
47   Возвращает false
50 Записывает в Samples значение InSamples
51 Вызывает bStopping.store(false)
53 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("RtpCpuBufferWorker"), 0, TPri_Normal))
54 Если (!Thread.IsValid())
56   Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to create CPU buffer worker thread")
57   Возвращает false
60 Возвращает true
```

<a id="sym-470087"></a>

## FRtpCpuBufferWorker::Enqueue

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.cpp, строка 63 · function

```
void FRtpCpuBufferWorker::Enqueue(FCpuBufferWorkItem InItem)
```

AST · строки 63–70

```
65 Вызывает Queue.Enqueue(MoveTemp(InItem))
66 Если (WaitEvent)
68   Вызывает WaitEvent->Trigger()
```

<a id="sym-470088"></a>

## FRtpCpuBufferWorker::Run

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.cpp, строка 72 · function

```
uint32 FRtpCpuBufferWorker::Run()
```

AST · строки 72–115

```
74 Цикл с условием — while (!bStopping.load())
76   Если (WaitEvent && WaitEvent->Wait())
78     Объявляет — FCpuBufferWorkItem Item;
79     Цикл с условием — while (!bStopping.load() && Queue.Dequeue(Item))
81       Если (!Item.TextureSample.IsValid() || !Item.VideoOutput.IsValid())
83         Переходит к следующей итерации — continue;
86       Вызывает RtspMedia::PopulateCpuBuffer(Item.TextureSample.Get(), Item.VideoOutput)
88       Если (!Item.TextureSample->Buffer.IsValid() && !bLoggedCpuBufferWarning)
90         Вызывает UE_LOGF(LogRtspMedia, Warning, "bProvideCpuBuffer is enabled but the active decoder did not provide CPU-accessible data. " "GetBuffer() will return nullptr. Ensure the selected H.264 decoder supports the force_cpu_output codec option.")
92         Записывает в bLoggedCpuBufferWarning значение true
95       Если (UE_LOG_ACTIVE(LogRtspMedia, VeryVerbose))
97         Объявляет — TOptional<FTimecode> OptionalTimecode = Item.TextureSample->GetTimecode();
98         Если (OptionalTimecode.IsSet())
100           Объявляет — const FTimecode Timecode = OptionalTimecode.GetValue();
101           Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "Adding video sample with timecode: %ls with subframe: %f", *Timecode.ToString(), Timecode.Subframe)
103         Иначе
105           Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "Adding video sample without timecode")
109       Вызывает Samples->AddVideo(Item.TextureSample.ToSharedRef())
114 Возвращает 0
```

<a id="sym-470089"></a>

## FRtpCpuBufferWorker::Stop

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.cpp, строка 117 · function

```
void FRtpCpuBufferWorker::Stop()
```

AST · строки 117–124

```
119 Вызывает bStopping.store(true)
120 Если (WaitEvent)
122   Вызывает WaitEvent->Trigger()
```

<a id="sym-470090"></a>

## FRtpCpuBufferWorker::FRtpCpuBufferWorker

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.h, строка 39 · prototype

```
FRtpCpuBufferWorker::FRtpCpuBufferWorker()
```

[Разбор связанной реализации](symbols-0471.md#sym-470084)

<a id="sym-470091"></a>

## FRtpCpuBufferWorker::~FRtpCpuBufferWorker

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.h, строка 40 · prototype

```
FRtpCpuBufferWorker::~FRtpCpuBufferWorker()
```

[Разбор связанной реализации](symbols-0471.md#sym-470085)

<a id="sym-470092"></a>

## FRtpCpuBufferWorker::Start

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.h, строка 43 · prototype

```
bool FRtpCpuBufferWorker::Start(FMediaSamples * InSamples)
```

[Разбор связанной реализации](symbols-0471.md#sym-470086)

Комментарий исходника

```
Starts the worker thread. Samples must outlive this worker.
```

<a id="sym-470093"></a>

## FRtpCpuBufferWorker::Enqueue

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.h, строка 47 · prototype

```
void FRtpCpuBufferWorker::Enqueue(FCpuBufferWorkItem InItem)
```

[Разбор связанной реализации](symbols-0471.md#sym-470087)

Комментарий исходника

```
Enqueued from the decoder thread (single producer). Items are processed
in order on the worker thread.
```

<a id="sym-470094"></a>

## FRtpCpuBufferWorker::Init

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.h, строка 51 · function

```
bool FRtpCpuBufferWorker::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-470095"></a>

## FRtpCpuBufferWorker::Run

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.h, строка 52 · prototype

```
uint32 FRtpCpuBufferWorker::Run()
```

[Разбор связанной реализации](symbols-0471.md#sym-470088)

<a id="sym-470096"></a>

## FRtpCpuBufferWorker::Stop

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpCpuBufferWorker.h, строка 53 · prototype

```
void FRtpCpuBufferWorker::Stop()
```

[Разбор связанной реализации](symbols-0471.md#sym-470089)

<a id="sym-470097"></a>

## FRtpDecoder::FRtpDecoder

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 33 · function

```
FRtpDecoder::FRtpDecoder()
```

AST · строки 33–38

```
34 Инициализирует — : bStopping(false) , FrameRate(0.0)
37 Записывает в WaitEvent значение FPlatformProcess::GetSynchEventFromPool()
```

<a id="sym-470098"></a>

## FRtpDecoder::~FRtpDecoder

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 40 · function

```
FRtpDecoder::~FRtpDecoder()
```

AST · строки 40–79

```
42 Вызывает bStopping.store(true)
44 Если (WaitEvent)
46   Вызывает WaitEvent->Trigger()
49 Если (Thread.IsValid())
51   Вызывает Thread->WaitForCompletion()
55 Если (WaitEvent)
57   Вызывает FPlatformProcess::ReturnSynchEventToPool(WaitEvent)
58   Записывает в WaitEvent значение nullptr
63 Вызывает CpuBufferWorker.Reset()
65 Вызывает ResetPlatformVideoResource()
66 Вызывает TextureSamplePool.Reset()
68 Если (H264Depacketizer.IsValid())
70   Вызывает H264Depacketizer->OnH264NalUnit.Unbind()
71   Вызывает H264Depacketizer->OnNalUnitSequenceGap.Unbind()
72   Вызывает H264Depacketizer.Reset()
75 Если (ElectraDecoder.IsValid())
77   Вызывает ElectraDecoder->Close()
```

<a id="sym-470099"></a>

## FRtpDecoder::Initialize

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 81 · function

```
bool FRtpDecoder::Initialize(FMediaSamples * InSamples,const FSdpSession & InSession,int64 InMaxFragmentBufferSize,int64 InDecoderBufferSize,uint32 InDecoderPollIntervalMs,bool bInProvideCpuBuffer)
```

AST · строки 81–145

```
83 Записывает в Samples значение InSamples
84 Записывает в MaxFragmentBufferSize значение InMaxFragmentBufferSize
85 Записывает в DecoderBufferSize значение InDecoderBufferSize
86 Записывает в DecoderPollIntervalMs значение InDecoderPollIntervalMs
87 Записывает в bProvideCpuBuffer значение bInProvideCpuBuffer
88 Записывает в TextureSamplePool значение MakeUnique<FElectraTextureSamplePool>()
90 Записывает в SdpSession значение MakeUnique<FSdpSession>(InSession)
92 Если (!SdpSession.IsValid())
94   Вызывает UE_LOGF(LogRtspMedia, Error, "Session unavailable when creating electra decoder")
95   Возвращает false
98 Если (!SdpSession->HasVideo())
100   Вызывает UE_LOGF(LogRtspMedia, Error, "Session must contain at least one video track")
101   Возвращает false
104 Объявляет — const FSdpMediaTrack* VideoTrack = SdpSession->GetFirstVideoTrack();
105 Если (!VideoTrack)
107   Вызывает UE_LOGF(LogRtspMedia, Error, "Session did not provide a video track")
108   Возвращает false
112 Объявляет — const uint32 ClockRate = VideoTrack->ClockRate;
113 Если (ClockRate == 0)
115   Вызывает UE_LOGF(LogRtspMedia, Error, "Session contains a zero clock rate when initializing decoder")
116   Возвращает false
118 Записывает в VideoClockRate значение ClockRate
123 Объявляет — const bool bHasSPS = !VideoTrack->SequenceParameterSet.IsEmpty();
124 Объявляет — const bool bHasPPS = !VideoTrack->PictureParameterSet.IsEmpty();
125 Если (bHasSPS && bHasPPS)
127   Записывает в SequenceParameterSet значение VideoTrack->SequenceParameterSet
128   Записывает в PictureParameterSet значение VideoTrack->PictureParameterSet
129   Записывает в bPendingCSDChange значение true
130   Вызывает UE_LOGF(LogRtspMedia, Verbose, "Seeded SPS (%d bytes) and PPS (%d bytes) from SDP", SequenceParameterSet.Num(), PictureParameterSet.Num())
133 Иначе
133   Если (bHasSPS || bHasPPS)
135     Вызывает UE_LOGF(LogRtspMedia, Warning, "SDP contains %ls but not %ls, deferring decoder creation until in-band parameter sets arrive", bHasSPS ? TEXT("SPS") : TEXT("PPS"), bHasSPS ? TEXT("PPS") : TEXT("SPS"))
139   Иначе
141     Вызывает UE_LOGF(LogRtspMedia, Verbose, "No SPS or PPS in SDP, deferring decoder creation until in-band parameter sets arrive")
144 Возвращает true
```

<a id="sym-470100"></a>

## FRtpDecoder::Start

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 147 · function

```
bool FRtpDecoder::Start()
```

AST · строки 147–173

```
151 Если (bProvideCpuBuffer)
153   Записывает в CpuBufferWorker значение MakeUnique<FRtpCpuBufferWorker>()
154   Если (!CpuBufferWorker->Start(Samples))
156     Вызывает CpuBufferWorker.Reset()
157     Возвращает false
161 Вызывает bStopping.store(false)
163 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("RtpDecoderThread"), 0, TPri_Normal))
165 Если (!Thread.IsValid())
167   Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to create decoder thread")
168   Вызывает CpuBufferWorker.Reset()
169   Возвращает false
172 Возвращает true
```

<a id="sym-470101"></a>

## FRtpDecoder::Shutdown

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 175 · function

```
void FRtpDecoder::Shutdown()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает Stop()
```

<a id="sym-470102"></a>

## FRtpDecoder::EnqueuePacket

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 180 · function

```
void FRtpDecoder::EnqueuePacket(FRtpPacket InPacket)
```

AST · строки 180–187

```
182 Вызывает Queue.Enqueue(FQueuedRtpPacket{MoveTemp(InPacket), FPlatformTime::Seconds()})
183 Если (WaitEvent)
185   Вызывает WaitEvent->Trigger()
```

<a id="sym-470103"></a>

## FRtpDecoder::GetFrameRate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 189 · function

```
double FRtpDecoder::GetFrameRate() const
```

Возвращает результат FrameRate.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает FrameRate.load(std::memory_order_relaxed)
```

<a id="sym-470104"></a>

## FRtpDecoder::Init

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 194 · function

```
bool FRtpDecoder::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 194–197

```
196 Возвращает true
```

<a id="sym-470105"></a>

## FRtpDecoder::Run

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 199 · function

```
uint32 FRtpDecoder::Run()
```

AST · строки 199–260

```
201 Цикл с условием — while (!bStopping.load())
204   Вызывает PollDecodedOutput()
207   Если (WaitEvent && WaitEvent->Wait(DecoderPollIntervalMs))
209     Объявляет — FQueuedRtpPacket QueuedPacket;
210     Цикл с условием — while (!bStopping.load() && Queue.Dequeue(QueuedPacket))
218       Если (!bWaitForIDRFrame)
220         Объявляет — const double LagSeconds = FPlatformTime::Seconds() - QueuedPacket.EnqueueTimeSeconds;
221         Объявляет — const int32 LagMs = static_cast<int32>(LagSeconds * 1000.0);
222         Если (LagMs > RtspMedia::Default::DecoderLagThresholdMs)
224           Вызывает UE_LOGF(LogRtspMedia, Warning, "RtpDecoder fell %dms behind input. Dropping frames until next IDR.", LagMs)
226           Вызывает Queue.Empty()
231           Если (H264Depacketizer.IsValid())
233             Вызывает H264Depacketizer->OnH264NalUnit.Unbind()
234             Вызывает H264Depacketizer->OnNalUnitSequenceGap.Unbind()
235             Вызывает H264Depacketizer.Reset()
238           Вызывает BeginIDRRecovery()
242           Переходит к следующей итерации — continue;
246       Если (!H264Depacketizer.IsValid())
248         Записывает в H264Depacketizer значение MakeUnique<FRtpH264Depacketizer>()
249         Вызывает H264Depacketizer->SetMaxFragmentBufferSize(MaxFragmentBufferSize)
250         Вызывает H264Depacketizer->OnH264NalUnit.BindRaw(this, &FRtpDecoder::HandleOnH264NalUnit)
251         Вызывает H264Depacketizer->OnNalUnitSequenceGap.BindRaw(this, &FRtpDecoder::HandleOnNalUnitSequenceGap)
253       Объявляет — const FRtpHeader Header = QueuedPacket.Packet.Header;
254       Вызывает H264Depacketizer->ProcessRtpPayload(MoveTemp(QueuedPacket.Packet.Payload), Header.SequenceNumber, Header.Timestamp, Header.bMarker)
259 Возвращает 0
```

<a id="sym-470106"></a>

## FRtpDecoder::Stop

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 262 · function

```
void FRtpDecoder::Stop()
```

AST · строки 262–269

```
264 Вызывает bStopping.store(true)
265 Если (WaitEvent)
267   Вызывает WaitEvent->Trigger()
```

<a id="sym-470107"></a>

## FRtpDecoder::CreateElectraDecoder

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 271 · function

```
bool FRtpDecoder::CreateElectraDecoder(const TArray<uint8> & InSequenceParameterSet,const TArray<uint8> & InPictureParameterSet)
```

AST с фрагментами · строки 271–399

```
282 Объявляет — constexpr uint8 H264AnnexBStartCode[] = {0x00, 0x00, 0x00, 0x01};
284 Объявляет — TArray<uint8> CodecSpecificData;
285 Вызывает CodecSpecificData.Append(H264AnnexBStartCode, 4)
286 Вызывает CodecSpecificData.Append(InSequenceParameterSet)
287 Вызывает CodecSpecificData.Append(H264AnnexBStartCode, 4)
288 Вызывает CodecSpecificData.Append(InPictureParameterSet)
290 Вызывает CodecOptions.Empty()
291 Записывает в CodecTypeFormat значение {}
294 Объявляет — ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord AvcConfigurationRecord;
295 Если (AvcConfigurationRecord.CreateFromCodecSpecificData(CodecSpecificData))
298   Вызывает CodecOptions.Emplace("dcr", AvcConfigurationRecord.GetRawData())
299   Вызывает CodecOptions.Emplace("csd", AvcConfigurationRecord.GetCodecSpecificData())
300   Вызывает CodecOptions.Emplace("max_output_buffers", FVariant(DecoderBufferSize))
301   Если (bProvideCpuBuffer)
303     Вызывает CodecOptions.Emplace("force_cpu_output", FVariant(static_cast<int64>(1)))
309   Записывает в CodecTypeFormat.RFC6381 значение AvcConfigurationRecord.GetCodecSpecifierRFC6381(TEXT("avc1"))
310   Записывает в CodecTypeFormat.DCR значение AvcConfigurationRecord.GetRawData()
311   Если (!ElectraDecodersUtil::PrepareCodecTypeFormat(CodecTypeFormat) || !CodecTypeFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
313     Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to prepare codec type format from H.264 configuration")
314     Возвращает false
316   Объявляет — const Electra::FCodecTypeFormat::FVideo& vid(CodecTypeFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
317   Если (vid.Width && vid.Height)
319     Вызывает CodecOptions.Emplace("max_width", FVariant(static_cast<int64>(vid.Width)))
320     Вызывает CodecOptions.Emplace("max_height", FVariant(static_cast<int64>(vid.Height)))
321     Вызывает UE_LOGF(LogRtspMedia, Verbose, "Determined max image dimensions for decoder from SPS. MaxWidth: %d MaxHeight %d", vid.Width, vid.Height)
323   Иначе
325     Вызывает UE_LOGF(LogRtspMedia, Error, "No or invalid sequence parameter sets within H.264 configuration")
326     Возвращает false
329 Иначе
331   Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to create AVC configuration record from CSD")
332   Возвращает false
335 Объявляет — IElectraCodecFactoryModule* FactoryModule = FModuleManager::Get().GetModulePtr<IElectraCodecFactoryModule>("ElectraCodecFactory");
336 Если (!FactoryModule)
338   Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to get ElectraCodecFactoryModule")
339   Возвращает false
359 Если (CodecTypeFormat.Type == Electra::FCodecTypeFormat::EType::Invalid)
361   Вызывает UE_LOGF(LogRtspMedia, Error, "CodecFormat was empty when preparing to create decoder")
362   Возвращает false
365 Объявляет — TMap<FString, FVariant> FormatInfo;
366 Записывает в CodecFactory значение FactoryModule->GetBestDecoderFactoryForFormat(FormatInfo, CodecTypeFormat, CodecOptions)
367 Если (CodecFactory)
369   Если (ElectraDecoder.IsValid())
371     Вызывает ElectraDecoder->Close()
374   Записывает в ElectraDecoder значение CodecFactory->CreateDecoder(CodecTypeFormat, CodecOptions)
376   Если (!ElectraDecoder.IsValid())
378     Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to create decoder for format: %ls", *CodecTypeFormat.RFC6381)
379     Возвращает false
382 Иначе
384   Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to create codec factory for unsupported format: %ls", *CodecTypeFormat.RFC6381)
385   Возвращает false
388 Вызывает BitstreamProcessor.Reset()
389 Вызывает BitstreamInfoQueue.Empty()
390 Записывает в BitstreamProcessor значение ElectraDecoder->CreateBitstreamProcessor()
392 Если (!BitstreamProcessor.IsValid())
394   Вызывает UE_LOGF(LogRtspMedia, Error, "Decoder failed to create bitstream processor")
395   Возвращает false
398 Возвращает true
```

<a id="sym-470108"></a>

## FRtpDecoder::HandleOnNalUnitSequenceGap

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 401 · function

```
void FRtpDecoder::HandleOnNalUnitSequenceGap()
```

Передаёт управление BeginIDRRecovery без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 401–407

```
406 Вызывает BeginIDRRecovery()
```

<a id="sym-470109"></a>

## FRtpDecoder::ResetIDRRecoveryState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 409 · function

```
void FRtpDecoder::ResetIDRRecoveryState()
```

AST · строки 409–419

```
411 Записывает в bWaitForIDRFrame значение true
413 Вызывает FrameBuffer.Empty()
414 Вызывает BitstreamInfoQueue.Empty()
416 Записывает в LastPresentationTimestamp значение FTimespan::Zero()
417 Записывает в NumFramesSinceLastUpdate значение 0
418 Записывает в LastFrameRateUpdate значение 0.0
```

<a id="sym-470110"></a>

## FRtpDecoder::BeginIDRRecovery

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 421 · function

```
void FRtpDecoder::BeginIDRRecovery()
```

AST · строки 421–438

```
423 Вызывает ResetIDRRecoveryState()
432 Если (ElectraDecoder.IsValid() && ElectraDecoder->Flush() == IElectraDecoder::EDecoderError::Error)
434   Объявляет — const IElectraDecoder::FError FlushError = ElectraDecoder->GetError();
435   Вызывает UE_LOGF(LogRtspMedia, Warning, "ElectraDecoder flush failed during IDR recovery: \"%ls\" Code: %d SDK Error: %d. Recreating.", *FlushError.GetMessage(), FlushError.GetCode(), FlushError.GetSdkCode())
436   Вызывает TryRecreateDecoder()
```

<a id="sym-470111"></a>

## FRtpDecoder::TryRecreateDecoder

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 440 · function

```
bool FRtpDecoder::TryRecreateDecoder()
```

AST · строки 440–451

```
442 Если (CreateElectraDecoder(SequenceParameterSet, PictureParameterSet))
444   Возвращает true
447 Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to recreate ElectraDecoder.")
448 Вызывает OnDecoderError.ExecuteIfBound()
449 Вызывает bStopping.store(true)
450 Возвращает false
```

<a id="sym-470112"></a>

## FRtpDecoder::HandleOnH264NalUnit

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 453 · function

```
void FRtpDecoder::HandleOnH264NalUnit(FRtpH264NalUnit InNalUnit)
```

AST с фрагментами · строки 453–598

```
456 Если (!InNalUnit.SequenceParameterSet.IsEmpty() && InNalUnit.SequenceParameterSet != SequenceParameterSet)
458   Вызывает UE_LOGF(LogRtspMedia, Verbose, "In-band SPS changed (%d bytes)", InNalUnit.SequenceParameterSet.Num())
459   Записывает в SequenceParameterSet значение MoveTemp(InNalUnit.SequenceParameterSet)
460   Записывает в bPendingCSDChange значение true
463 Если (!InNalUnit.PictureParameterSet.IsEmpty() && InNalUnit.PictureParameterSet != PictureParameterSet)
465   Вызывает UE_LOGF(LogRtspMedia, Verbose, "In-band PPS changed (%d bytes)", InNalUnit.PictureParameterSet.Num())
466   Записывает в PictureParameterSet значение MoveTemp(InNalUnit.PictureParameterSet)
467   Записывает в bPendingCSDChange значение true
471 Если (bWaitForIDRFrame)
473   Если (!InNalUnit.bIsIDRFrame)
476     Завершает вызов без значения
478   Записывает в bWaitForIDRFrame значение false
481   Вызывает ResetFrameBuffer()
485 Вызывает FrameBuffer.Append(InNalUnit.Data)
491 Если (!InNalUnit.bIsMarkerBitSet)
493   Завершает вызов без значения
501 Если (!InNalUnit.bIsSlice)
503   Завершает вызов без значения
506 Объявляет — bool bDecodedSuccessfully = false;
510 Операция — ON_SCOPE_EXIT { ResetFrameBuffer()
516 Если (!bDecodedSuccessfully)
518   Записывает в bWaitForIDRFrame значение true
```

<a id="sym-470113"></a>

## FRtpDecoder::PollDecodedOutput

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 600 · function

```
void FRtpDecoder::PollDecodedOutput()
```

AST · строки 600–773

```
602 Если (!ElectraDecoder.IsValid())
604   Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "Attempted to process decoded output without an electra decoder instance")
605   Завершает вызов без значения
608 Если (!TextureSamplePool.IsValid())
610   Вызывает UE_LOGF(LogRtspMedia, Error, "Texture sample buffer not available when processing decoded output")
611   Завершает вызов без значения
614 Цикл с условием — while (ElectraDecoder->HaveOutput() == IElectraDecoder::EOutputStatus::Available)
616   Объявляет — TSharedPtr<IElectraDecoderOutput> Output = ElectraDecoder->GetOutput();
620   Объявляет — TSharedPtr<IElectraDecoderBitstreamInfo, ESPMode::ThreadSafe> FrameBitstreamInfo;
621   Вызывает BitstreamInfoQueue.Dequeue(FrameBitstreamInfo)
623   Если (!Output.IsValid())
625     Вызывает UE_LOGF(LogRtspMedia, Warning, "Received null output from electra decoder")
626     Переходит к следующей итерации — continue;
629   Объявляет — TSharedPtr<IElectraDecoderVideoOutput> VideoOutput = StaticCastSharedPtr<IElectraDecoderVideoOutput>(Output);
631   Если (!VideoOutput.IsValid())
633     Вызывает UE_LOGF(LogRtspMedia, Warning, "Cast from IElectraDecoderOutput to IElectraDecoderVideoOutput failed")
634     Переходит к следующей итерации — continue;
637   Если (VideoOutput->GetOutputType() == IElectraDecoderVideoOutput::EOutputType::DoNotOutput)
640     Вызывает UE_LOGF(LogRtspMedia, Warning, "Video output type is 'DoNotOutput'. Discarding")
641     Переходит к следующей итерации — continue;
644   Объявляет — TSharedPtr<FElectraTextureSample, ESPMode::ThreadSafe> TextureSample = TextureSamplePool->AcquireShared();
645   Если (!TextureSample.IsValid())
647     Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to acquire texture sample from pool")
648     Переходит к следующей итерации — continue;
654   Объявляет — const int32 VideoWidth = VideoOutput->GetWidth();
655   Объявляет — const int32 VideoHeight = VideoOutput->GetHeight();
659   Если (VideoWidth != CurrentVideoWidth || VideoHeight != CurrentVideoHeight)
661     Вызывает ResetPlatformVideoResource()
662     Записывает в CurrentVideoWidth значение VideoWidth
663     Записывает в CurrentVideoHeight значение VideoHeight
664     Если (OnVideoDimensions.IsBound())
666       Вызывает OnVideoDimensions.Execute(VideoWidth, VideoHeight)
672   Если (!PlatformResource)
674     Объявляет — TMap<FString, FVariant> PlatformOptions;
675     Вызывает PlatformOptions.Emplace(TEXT("max_width"), FVariant(static_cast<int64>(VideoWidth)))
676     Вызывает PlatformOptions.Emplace(TEXT("max_height"), FVariant(static_cast<int64>(VideoHeight)))
677     Записывает в PlatformResource значение FElectraDecodersPlatformResources::CreatePlatformVideoResource(this, PlatformOptions)
681   Объявляет — const FTimespan CurrentPresentationTimestamp = VideoOutput->GetPTS();
682   Если (!LastPresentationTimestamp.IsZero() && CurrentPresentationTimestamp > LastPresentationTimestamp)
684     Объявляет — const FTimespan FrameDuration = CurrentPresentationTimestamp - LastPresentationTimestamp;
685     Записывает в FrameDurationTicks значение FrameDuration.GetTicks()
687     Операция — NumFramesSinceLastUpdate++
690     Объявляет — constexpr double FrameRateUpdateIntervalSeconds = 1.0;
691     Объявляет — const double Now = FPlatformTime::Seconds();
692     Объявляет — const double TimeSinceLastUpdate = Now - LastFrameRateUpdate;
693     Если (TimeSinceLastUpdate > FrameRateUpdateIntervalSeconds)
695       Объявляет — const double Average = TimeSinceLastUpdate / NumFramesSinceLastUpdate;
696       Объявляет — const double NewFrameRate = 1.0 / Average;
697       Вызывает FrameRate.store(FMath::RoundToDouble(NewFrameRate), std::memory_order_relaxed)
698       Записывает в NumFramesSinceLastUpdate значение 0
699       Записывает в LastFrameRateUpdate значение Now
702   Записывает в LastPresentationTimestamp значение CurrentPresentationTimestamp
705   Объявляет — TSharedPtr<Electra::FParamDict, ESPMode::ThreadSafe> BufferProperties = MakeShared<Electra::FParamDict, ESPMode::ThreadSafe>();
709   Объявляет — const int64 PresentationTimeTicks = CurrentPresentationTimestamp.GetTicks();
710   Вызывает BufferProperties->Set(IDecoderOutputOptionNames::PTS, Electra::FVariantValue(Electra::FTimeValue(PresentationTimeTicks)))
711   Вызывает BufferProperties->Set(IDecoderOutputOptionNames::Duration, Electra::FVariantValue(Electra::FTimeValue(FrameDurationTicks)))
714   Если (BitstreamProcessor.IsValid() && FrameBitstreamInfo.IsValid())
716     Объявляет — TMap<FString, FVariant> BsiProperties;
717     Вызывает BitstreamProcessor->SetPropertiesOnOutput(BsiProperties, FrameBitstreamInfo)
719     Объявляет — TArray<uint8> PicTiming = ElectraDecodersUtil::GetVariantValueUInt8Array(BsiProperties, IElectraDecoderBitstreamProcessorInfo::CommonPictureTiming);
720     Если (PicTiming.Num() == sizeof(ElectraDecodersUtil::MPEG::FCommonPictureTiming))
722       Объявляет — TSharedPtr<Electra::MPEG::FVideoDecoderTimecode> Timecode = MakeShared<Electra::MPEG::FVideoDecoderTimecode, ESPMode::ThreadSafe>();
723       Вызывает Timecode->UpdateWith(*reinterpret_cast<const ElectraDecodersUtil::MPEG::FCommonPictureTiming*>(PicTiming.GetData()))
724       Вызывает BufferProperties->Set(IDecoderOutputOptionNames::Timecode, Electra::FVariantValue(Timecode))
728   Объявляет — FString SetupOutputTextureSampleError;
729   Объявляет — const bool bSuccess = FElectraDecodersPlatformResources::SetupOutputTextureSample( SetupOutputTextureSampleError, TextureSample, VideoOutput, BufferProperties, PlatformResource );
737   Если (!bSuccess)
739     Вызывает UE_LOGF(LogRtspMedia, Warning, "Failed to set up texture sample: %ls", *SetupOutputTextureSampleError)
740     Переходит к следующей итерации — continue;
748   Если (CpuBufferWorker.IsValid())
750     Объявляет — FCpuBufferWorkItem WorkItem;
751     Записывает в WorkItem.TextureSample значение TextureSample
752     Записывает в WorkItem.VideoOutput значение VideoOutput
753     Вызывает CpuBufferWorker->Enqueue(MoveTemp(WorkItem))
754     Переходит к следующей итерации — continue;
757   Если (UE_LOG_ACTIVE(LogRtspMedia, VeryVerbose))
759     Объявляет — TOptional<FTimecode> OptionalTimecode = TextureSample->GetTimecode();
760     Если (OptionalTimecode.IsSet())
762       Объявляет — const FTimecode Timecode = OptionalTimecode.GetValue();
763       Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "Adding video sample with timecode: %ls with subframe: %f", *Timecode.ToString(), Timecode.Subframe)
765     Иначе
767       Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "Adding video sample without timecode")
771   Вызывает Samples->AddVideo(TextureSample.ToSharedRef())
```

<a id="sym-470114"></a>

## FRtpDecoder::ResetFrameBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 775 · function

```
void FRtpDecoder::ResetFrameBuffer()
```

Передаёт управление FrameBuffer.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 775–778

```
777 Вызывает FrameBuffer.Empty()
```

<a id="sym-470115"></a>

## FRtpDecoder::ResetPlatformVideoResource

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.cpp, строка 780 · function

```
void FRtpDecoder::ResetPlatformVideoResource()
```

AST · строки 780–787

```
782 Если (PlatformResource)
784   Вызывает FElectraDecodersPlatformResources::ReleasePlatformVideoResource(this, PlatformResource)
785   Записывает в PlatformResource значение nullptr
```

<a id="sym-470116"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 41 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnVideoDimensions,int32,int32)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVideoDimensions,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-470117"></a>

## DECLARE_DELEGATE

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 43 · prototype

```
DECLARE_DELEGATE(FOnDecoderError)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDecoderError). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-470118"></a>

## FRtpDecoder::FRtpDecoder

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 57 · prototype

```
FRtpDecoder::FRtpDecoder()
```

[Разбор связанной реализации](symbols-0471.md#sym-470097)

<a id="sym-470119"></a>

## FRtpDecoder::~FRtpDecoder

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 58 · prototype

```
FRtpDecoder::~FRtpDecoder()
```

[Разбор связанной реализации](symbols-0471.md#sym-470098)

<a id="sym-470120"></a>

## FRtpDecoder::Initialize

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 60 · prototype

```
bool FRtpDecoder::Initialize(FMediaSamples * InSamples,const FSdpSession & InSession,int64 InMaxFragmentBufferSize,int64 InDecoderBufferSize,uint32 InDecoderPollIntervalMs,bool bInProvideCpuBuffer)
```

[Разбор связанной реализации](symbols-0471.md#sym-470099)

<a id="sym-470121"></a>

## FRtpDecoder::Start

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 68 · prototype

```
bool FRtpDecoder::Start()
```

[Разбор связанной реализации](symbols-0471.md#sym-470100)

<a id="sym-470122"></a>

## FRtpDecoder::Shutdown

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 69 · prototype

```
void FRtpDecoder::Shutdown()
```

[Разбор связанной реализации](symbols-0471.md#sym-470101)

<a id="sym-470123"></a>

## FRtpDecoder::EnqueuePacket

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 70 · prototype

```
void FRtpDecoder::EnqueuePacket(FRtpPacket InPacket)
```

[Разбор связанной реализации](symbols-0471.md#sym-470102)

<a id="sym-470124"></a>

## FRtpDecoder::GetFrameRate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 72 · prototype

```
double FRtpDecoder::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470103)

<a id="sym-470125"></a>

## FRtpDecoder::Init

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 79 · prototype

```
bool FRtpDecoder::Init()
```

[Разбор связанной реализации](symbols-0471.md#sym-470104)

Комментарий исходника

```
~FRunnable Start
```

<a id="sym-470126"></a>

## FRtpDecoder::Run

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 80 · prototype

```
uint32 FRtpDecoder::Run()
```

[Разбор связанной реализации](symbols-0471.md#sym-470105)

<a id="sym-470127"></a>

## FRtpDecoder::Stop

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 81 · prototype

```
void FRtpDecoder::Stop()
```

[Разбор связанной реализации](symbols-0471.md#sym-470106)

<a id="sym-470128"></a>

## FRtpDecoder::CreateElectraDecoder

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 84 · prototype

```
bool FRtpDecoder::CreateElectraDecoder(const TArray<uint8> & InSequenceParameterSet,const TArray<uint8> & InPictureParameterSet)
```

[Разбор связанной реализации](symbols-0471.md#sym-470107)

<a id="sym-470129"></a>

## FRtpDecoder::HandleOnH264NalUnit

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 85 · prototype

```
void FRtpDecoder::HandleOnH264NalUnit(FRtpH264NalUnit InNalUnit)
```

[Разбор связанной реализации](symbols-0471.md#sym-470112)

<a id="sym-470130"></a>

## FRtpDecoder::HandleOnNalUnitSequenceGap

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 86 · prototype

```
void FRtpDecoder::HandleOnNalUnitSequenceGap()
```

[Разбор связанной реализации](symbols-0471.md#sym-470108)

<a id="sym-470131"></a>

## FRtpDecoder::PollDecodedOutput

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 87 · prototype

```
void FRtpDecoder::PollDecodedOutput()
```

[Разбор связанной реализации](symbols-0471.md#sym-470113)

<a id="sym-470132"></a>

## FRtpDecoder::ResetIDRRecoveryState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 91 · prototype

```
void FRtpDecoder::ResetIDRRecoveryState()
```

[Разбор связанной реализации](symbols-0471.md#sym-470109)

Комментарий исходника

```
Clears the partial access unit, pending bitstream info, and frame-timing
state, and sets bWaitForIDRFrame. Does not touch the ElectraDecoder.
```

<a id="sym-470133"></a>

## FRtpDecoder::BeginIDRRecovery

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 95 · prototype

```
void FRtpDecoder::BeginIDRRecovery()
```

[Разбор связанной реализации](symbols-0471.md#sym-470110)

Комментарий исходника

```
Resets recovery state and flushes the ElectraDecoder so the next IDR is
decoded cleanly. Recreates the decoder if the flush itself fails.
```

<a id="sym-470134"></a>

## FRtpDecoder::TryRecreateDecoder

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 100 · prototype

```
bool FRtpDecoder::TryRecreateDecoder()
```

[Разбор связанной реализации](symbols-0471.md#sym-470111)

Комментарий исходника

```
Tears down the existing ElectraDecoder and recreates it from the cached
SPS/PPS. On failure, signals OnDecoderError and sets bStopping. Returns
true on success.
```

<a id="sym-470135"></a>

## FRtpDecoder::ResetFrameBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 102 · prototype

```
void FRtpDecoder::ResetFrameBuffer()
```

[Разбор связанной реализации](symbols-0471.md#sym-470114)

<a id="sym-470136"></a>

## FRtpDecoder::ResetPlatformVideoResource

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoder.h, строка 103 · prototype

```
void FRtpDecoder::ResetPlatformVideoResource()
```

[Разбор связанной реализации](symbols-0471.md#sym-470115)

<a id="sym-470137"></a>

## RtspMedia::PopulateCpuBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoderCpuBuffer.h, строка 21 · prototype

```
void RtspMedia::PopulateCpuBuffer(FElectraTextureSample * InTextureSample,const TSharedPtr<IElectraDecoderVideoOutput> & InVideoOutput)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0471.md#sym-470138) · [вариант 2](symbols-0471.md#sym-470139) · [вариант 3](symbols-0471.md#sym-470140)

Комментарий исходника

```
Populates FElectraTextureSample::Buffer with NV12 pixel data for CPU access.
Called after SetupOutputTextureSample succeeds. The GPU rendering path is unaffected.

Platform behavior:
- macOS/iOS: Locks the CVPixelBuffer and copies Y + CbCr planes
- Windows: Extracts MFSample via GetPlatformOutputHandle and copies via Lock2D
- Linux: No-op (SetupOutputTextureSample already populates Buffer)
```

<a id="sym-470138"></a>

## RtspMedia::PopulateCpuBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoderCpuBuffer_Apple.cpp, строка 17 · function

```
void RtspMedia::PopulateCpuBuffer(FElectraTextureSample * InTextureSample,const TSharedPtr<IElectraDecoderVideoOutput> & InVideoOutput)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_APPLE
```

AST с фрагментами · строки 17–78

```
19 Если (!InTextureSample || !InVideoOutput.IsValid())
21   Завершает вызов без значения
26 Объявляет — CVPixelBufferRef PixelBuffer = InTextureSample->ImageBufferRef;
27 Если (!PixelBuffer)
29   Вызывает UE_LOGF(LogRtspMedia, Warning, "PopulateCpuBuffer: No CVPixelBuffer available")
30   Завершает вызов без значения
33 Объявляет — const CVReturn LockResult = CVPixelBufferLockBaseAddress(PixelBuffer, kCVPixelBufferLock_ReadOnly);
34 Если (LockResult != kCVReturnSuccess)
36   Вызывает UE_LOGF(LogRtspMedia, Warning, "PopulateCpuBuffer: CVPixelBufferLockBaseAddress failed (%d)", static_cast<int32>(LockResult))
37   Завершает вызов без значения
40 Операция — ON_SCOPE_EXIT { CVPixelBufferUnlockBaseAddress(PixelBuffer, kCVPixelBufferLock_ReadOnly); }
45 Объявляет — const size_t PlaneCount = CVPixelBufferGetPlaneCount(PixelBuffer);
46 Если (PlaneCount < 2)
48   Вызывает UE_LOGF(LogRtspMedia, Warning, "PopulateCpuBuffer: Expected 2 planes (NV12), got %d", static_cast<int32>(PlaneCount))
49   Завершает вызов без значения
53 Объявляет — const uint8* YBaseAddress = static_cast<const uint8*>(CVPixelBufferGetBaseAddressOfPlane(PixelBuffer, 0));
54 Объявляет — const size_t YBytesPerRow = CVPixelBufferGetBytesPerRowOfPlane(PixelBuffer, 0);
55 Объявляет — const size_t YHeight = CVPixelBufferGetHeightOfPlane(PixelBuffer, 0);
58 Объявляет — const uint8* CbCrBaseAddress = static_cast<const uint8*>(CVPixelBufferGetBaseAddressOfPlane(PixelBuffer, 1));
59 Объявляет — const size_t CbCrBytesPerRow = CVPixelBufferGetBytesPerRowOfPlane(PixelBuffer, 1);
60 Объявляет — const size_t CbCrHeight = CVPixelBufferGetHeightOfPlane(PixelBuffer, 1);
62 Если (!YBaseAddress || !CbCrBaseAddress)
64   Вызывает UE_LOGF(LogRtspMedia, Warning, "PopulateCpuBuffer: CVPixelBufferGetBaseAddressOfPlane returned null (Y=%p, CbCr=%p)", YBaseAddress, CbCrBaseAddress)
65   Завершает вызов без значения
68 Объявляет — const size_t TotalBytes = (YBytesPerRow * YHeight) + (CbCrBytesPerRow * CbCrHeight);
70 Записывает в InTextureSample->Buffer значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
71 Вызывает InTextureSample->Buffer->SetNumUninitialized(static_cast<int64>(TotalBytes))
73 Объявляет — uint8* Dest = InTextureSample->Buffer->GetData();
74 Вызывает FMemory::Memcpy(Dest, YBaseAddress, YBytesPerRow * YHeight)
75 Вызывает FMemory::Memcpy(Dest + (YBytesPerRow * YHeight), CbCrBaseAddress, CbCrBytesPerRow * CbCrHeight)
77 Записывает в InTextureSample->Stride значение static_cast<uint32>(YBytesPerRow)
```

<a id="sym-470139"></a>

## RtspMedia::PopulateCpuBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoderCpuBuffer_Linux.cpp, строка 9 · function

```
void RtspMedia::PopulateCpuBuffer(FElectraTextureSample * InTextureSample,const TSharedPtr<IElectraDecoderVideoOutput> & InVideoOutput)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_LINUX
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-470140"></a>

## RtspMedia::PopulateCpuBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpDecoderCpuBuffer_Windows.cpp, строка 23 · function

```
void RtspMedia::PopulateCpuBuffer(FElectraTextureSample * InTextureSample,const TSharedPtr<IElectraDecoderVideoOutput> & InVideoOutput)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST с фрагментами · строки 23–95

```
25 Если (!InTextureSample || !InVideoOutput.IsValid())
27   Завершает вызов без значения
32 Если (InTextureSample->Buffer.IsValid())
34   Завершает вызов без значения
37 Объявляет — void* MFSampleHandle = InVideoOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::MFSample);
38 Если (!MFSampleHandle)
40   Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "PopulateCpuBuffer: No MFSample available on video output")
41   Завершает вызов без значения
44 Объявляет — TRefCountPtr<IMFSample> Sample = static_cast<IMFSample*>(MFSampleHandle);
45 Объявляет — TRefCountPtr<IMFMediaBuffer> MediaBuffer;
46 Объявляет — HRESULT Result = Sample->GetBufferByIndex(0, MediaBuffer.GetInitReference());
47 Если (FAILED(Result))
49   Вызывает UE_LOGF(LogRtspMedia, Warning, "PopulateCpuBuffer: GetBufferByIndex failed (0x%08X)", static_cast<uint32>(Result))
50   Завершает вызов без значения
53 Объявляет — TRefCountPtr<IMF2DBuffer> Buffer2D;
54 Записывает в Result значение MediaBuffer->QueryInterface(__uuidof(IMF2DBuffer), reinterpret_cast<void**>(Buffer2D.GetInitReference()))
55 Если (FAILED(Result))
57   Вызывает UE_LOGF(LogRtspMedia, Warning, "PopulateCpuBuffer: IMF2DBuffer query failed (0x%08X)", static_cast<uint32>(Result))
58   Завершает вызов без значения
61 Объявляет — uint8* Data = nullptr;
62 Объявляет — LONG Pitch = 0;
63 Записывает в Result значение Buffer2D->Lock2D(&Data, &Pitch)
64 Если (FAILED(Result))
66   Вызывает UE_LOGF(LogRtspMedia, Warning, "PopulateCpuBuffer: Lock2D failed (0x%08X)", static_cast<uint32>(Result))
67   Завершает вызов без значения
70 Операция — ON_SCOPE_EXIT { Buffer2D->Unlock2D(); }
75 Если (!Data || Pitch <= 0)
77   Вызывает UE_LOGF(LogRtspMedia, Warning, "PopulateCpuBuffer: Lock2D returned invalid data (Data=%p, Pitch=%d)", Data, static_cast<int32>(Pitch))
78   Завершает вызов без значения
82 Объявляет — const int32 DecodedHeight = InVideoOutput->GetDecodedHeight();
83 Объявляет — const int64 TotalBytes = static_cast<int64>(Pitch) * DecodedHeight * 3 / 2;
85 Если (TotalBytes <= 0)
87   Вызывает UE_LOGF(LogRtspMedia, Warning, "PopulateCpuBuffer: Invalid buffer dimensions (Pitch=%d, DecodedHeight=%d)", static_cast<int32>(Pitch), DecodedHeight)
88   Завершает вызов без значения
91 Записывает в InTextureSample->Buffer значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
92 Вызывает InTextureSample->Buffer->SetNumUninitialized(TotalBytes)
93 Вызывает FMemory::Memcpy(InTextureSample->Buffer->GetData(), Data, TotalBytes)
94 Записывает в InTextureSample->Stride значение static_cast<uint32>(Pitch)
```

<a id="sym-470141"></a>

## FRtpH264Depacketizer::ProcessRtpPayload

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.cpp, строка 7 · function

```
void FRtpH264Depacketizer::ProcessRtpPayload(TArray<uint8> InRtpPayload,uint16 InSequenceNumber,uint32 InTimestamp,bool bInMarker)
```

AST · строки 7–69

```
9 Если (InRtpPayload.IsEmpty())
11   Вызывает UE_LOGF(LogRtspMedia, Warning, "H264 depacketizer was provided with an empty payload")
12   Вызывает ResetFragmentBuffer()
13   Завершает вызов без значения
16 Если (!bIsFirstPacket)
18   Объявляет — const uint16 ExpectedSequenceNumber = LastSequenceNumber + 1;
19   Если (InSequenceNumber != ExpectedSequenceNumber)
21     Вызывает UE_LOGF(LogRtspMedia, Warning, "H264 depacketizer expected sequence number %d but got %d", ExpectedSequenceNumber, InSequenceNumber)
23     Вызывает ResetFragmentBuffer()
26     Вызывает OnNalUnitSequenceGap.ExecuteIfBound()
29 Иначе
31   Записывает в bIsFirstPacket значение false
34 Записывает в LastSequenceNumber значение InSequenceNumber
41 Объявляет — const uint8 PacketizationType = InRtpPayload[0] & 0x1F;
44 Если (PacketizationType > 0 && PacketizationType < 24)
46   Вызывает HandleSingleUnit(InRtpPayload, InTimestamp, bInMarker)
49 Иначе
49   Если (PacketizationType == 24)
51     Вызывает HandleAggregate(InRtpPayload, InTimestamp, bInMarker)
54   Иначе
54     Если (PacketizationType == 28)
56       Вызывает HandleFragment(InRtpPayload, InTimestamp, bInMarker)
58     Иначе
60       Вызывает UE_LOGF(LogRtspMedia, Warning, "H264 depacketizer encountered unknown NAL unit type: %d", PacketizationType)
64       Если (bFragmentInProgress)
66         Вызывает ResetFragmentBuffer()
```

<a id="sym-470142"></a>

## FRtpH264Depacketizer::SetMaxFragmentBufferSize

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.cpp, строка 71 · function

```
void FRtpH264Depacketizer::SetMaxFragmentBufferSize(int64 InMaxFragmentBufferSize)
```

AST · строки 71–77

```
73 Если (ensureMsgf(InMaxFragmentBufferSize > 0, TEXT("Attempted to set a zero or negative max fragment buffer size")))
75   Записывает в MaxFragmentBufferSize значение InMaxFragmentBufferSize
```

<a id="sym-470143"></a>

## FRtpH264Depacketizer::ResetFragmentBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.cpp, строка 79 · function

```
void FRtpH264Depacketizer::ResetFragmentBuffer()
```

AST · строки 79–84

```
81 Вызывает FragmentBuffer.Empty()
82 Записывает в bFragmentInProgress значение false
83 Записывает в FragmentTimestamp значение 0
```

<a id="sym-470144"></a>

## FRtpH264Depacketizer::StripAnnexBStartCodes

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.cpp, строка 90 · function

```
TArrayView<const uint8> FRtpH264Depacketizer::StripAnnexBStartCodes(TArrayView<const uint8> InNalData)
```

AST · строки 90–110

```
92 Объявляет — const uint8* Data = InNalData.GetData();
93 Объявляет — const int32 Size = InNalData.Num();
96 Если (Size >= 4 && Data[0] == 0x00 && Data[1] == 0x00 && Data[2] == 0x00 && Data[3] == 0x01)
98   Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "Stripping 4 byte Annex B start code from non-compliant NAL unit")
99   Возвращает TArrayView<const uint8>(Data + 4, Size - 4)
103 Если (Size >= 3 && Data[0] == 0x00 && Data[1] == 0x00 && Data[2] == 0x01)
105   Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "Stripping 3 byte Annex B start code from non-compliant NAL unit")
106   Возвращает TArrayView<const uint8>(Data + 3, Size - 3)
109 Возвращает InNalData
```

<a id="sym-470145"></a>

## FRtpH264Depacketizer::HandleSingleUnit

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.cpp, строка 112 · function

```
void FRtpH264Depacketizer::HandleSingleUnit(TArrayView<const uint8> InPayload,uint32 InTimestamp,bool bInMarker)
```

Передаёт управление EmitNalUnit с аргументами InPayload, InTimestamp, bInMarker. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает EmitNalUnit(InPayload, InTimestamp, bInMarker)
```

<a id="sym-470146"></a>

## FRtpH264Depacketizer::HandleAggregate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.cpp, строка 117 · function

```
void FRtpH264Depacketizer::HandleAggregate(TArrayView<const uint8> InPayload,uint32 InTimestamp,bool bInMarker)
```

AST · строки 117–154

```
119 Объявляет — const uint8* Data = InPayload.GetData();
120 Объявляет — const int32 DataSize = InPayload.Num();
123 Объявляет — int32 Offset = 1;
125 Цикл с условием — while (Offset + 2 <= DataSize)
128   Объявляет — const uint16 NalSize = (static_cast<uint16>(Data[Offset]) << 8) | Data[Offset + 1];
129   Обновляет Offset операцией += с 2
131   Если (NalSize == 0)
133     Вызывает UE_LOGF(LogRtspMedia, Warning, "Detected NAL size of zero within aggregate packet")
134     Переходит к следующей итерации — continue;
137   Если (Offset + NalSize > DataSize)
139     Вызывает UE_LOGF(LogRtspMedia, Warning, "H264 depacketizer encountered malformed aggregate payload")
140     Выходит из ближайшего цикла или switch — break;
143   Объявляет — const TArrayView<const uint8> NalData(Data + Offset, NalSize);
146   Объявляет — bool bIsLastNal = false;
147   Если (Offset + NalSize >= DataSize)
149     Записывает в bIsLastNal значение true
151   Вызывает EmitNalUnit(NalData, InTimestamp, bIsLastNal && bInMarker)
152   Обновляет Offset операцией += с NalSize
```

<a id="sym-470147"></a>

## FRtpH264Depacketizer::HandleFragment

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.cpp, строка 156 · function

```
void FRtpH264Depacketizer::HandleFragment(TArrayView<const uint8> InPayload,uint32 InTimestamp,bool bInMarker)
```

AST · строки 156–215

```
158 Объявляет — const uint8* Data = InPayload.GetData();
159 Объявляет — const int32 DataSize = InPayload.Num();
161 Если (DataSize < 2)
163   Вызывает UE_LOGF(LogRtspMedia, Warning, "H264 depacketizer encountered fragment payload containing less than 2 bytes")
164   Завершает вызов без значения
167 Объявляет — const uint8 FragmentIndicator = Data[0];
168 Объявляет — const uint8 FragmentHeader = Data[1];
175 Объявляет — const bool bIsStart = (FragmentHeader >> 7) & 0x01;
176 Объявляет — const bool bIsEnd = (FragmentHeader >> 6) & 0x01;
178 Объявляет — constexpr uint32 FragmentOffset = 2;
179 Объявляет — const TArrayView<const uint8> FragmentData(Data + FragmentOffset, DataSize - FragmentOffset);
181 Если (bIsStart)
183   Вызывает ResetFragmentBuffer()
189   Объявляет — const uint8 NalType = FragmentHeader & 0x1F;
190   Объявляет — const uint8 ReconstructedNalHeader = (FragmentIndicator & 0xE0) | NalType;
191   Вызывает FragmentBuffer.Add(ReconstructedNalHeader)
192   Записывает в bFragmentInProgress значение true
195   Записывает в FragmentTimestamp значение InTimestamp
198 Если (bFragmentInProgress)
201   Если (static_cast<int64>(FragmentBuffer.Num()) + static_cast<int64>(FragmentData.Num()) > MaxFragmentBufferSize)
203     Вызывает UE_LOGF(LogRtspMedia, Warning, "Max fragment buffer size (%lld) exceeded. Dropping fragmented NAL unit.", MaxFragmentBufferSize)
204     Вызывает ResetFragmentBuffer()
205     Завершает вызов без значения
207   Вызывает FragmentBuffer.Append(FragmentData.GetData(), FragmentData.Num())
210 Если (bIsEnd && bFragmentInProgress)
212   Вызывает EmitNalUnit(FragmentBuffer, FragmentTimestamp, bInMarker)
213   Вызывает ResetFragmentBuffer()
```

<a id="sym-470148"></a>

## FRtpH264Depacketizer::EmitNalUnit

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.cpp, строка 217 · function

```
void FRtpH264Depacketizer::EmitNalUnit(TArrayView<const uint8> InNalUnit,uint32 InTimestamp,bool bInMarker)
```

AST · строки 217–272

```
219 Если (!ensureMsgf(!InNalUnit.IsEmpty(), TEXT("NAL unit is empty at point of emission from depacketizer")))
221   Завершает вызов без значения
227 Записывает в InNalUnit значение StripAnnexBStartCodes(InNalUnit)
229 Если (InNalUnit.IsEmpty())
231   Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "Non-compliant NAL unit is empty after stripping annex B start codes")
232   Завершает вызов без значения
237 Объявляет — const uint8 NalType = InNalUnit[0] & 0x1F;
241 Объявляет — const int32 NalUnitSize = InNalUnit.Num();
242 Объявляет — const uint8 HeaderByte0 = (NalUnitSize >> 24) & 0xFF;
243 Объявляет — const uint8 HeaderByte1 = (NalUnitSize >> 16) & 0xFF;
244 Объявляет — const uint8 HeaderByte2 = (NalUnitSize >> 8) & 0xFF;
245 Объявляет — const uint8 HeaderByte3 = NalUnitSize & 0xFF;
247 Объявляет — TArray<uint8> AvccNalUnit;
248 Вызывает AvccNalUnit.Add(HeaderByte0)
249 Вызывает AvccNalUnit.Add(HeaderByte1)
250 Вызывает AvccNalUnit.Add(HeaderByte2)
251 Вызывает AvccNalUnit.Add(HeaderByte3)
252 Вызывает AvccNalUnit.Append(InNalUnit.GetData(), NalUnitSize)
254 Объявляет — FRtpH264NalUnit NalUnit;
255 Записывает в NalUnit.Data значение MoveTemp(AvccNalUnit)
256 Записывает в NalUnit.Timestamp значение InTimestamp
257 Записывает в NalUnit.NalType значение NalType
258 Записывает в NalUnit.bIsIDRFrame значение NalType == 5
259 Записывает в NalUnit.bIsMarkerBitSet значение bInMarker
260 Записывает в NalUnit.bIsSlice значение NalType >= 1 && NalType <= 5
262 Если (NalType == 7)
264   Записывает в NalUnit.SequenceParameterSet значение TArray<uint8>(InNalUnit.GetData(), InNalUnit.Num())
266 Иначе
266   Если (NalType == 8)
268     Записывает в NalUnit.PictureParameterSet значение TArray<uint8>(InNalUnit.GetData(), InNalUnit.Num())
271 Вызывает OnH264NalUnit.ExecuteIfBound(MoveTemp(NalUnit))
```

<a id="sym-470149"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.h, строка 9 · prototype

```
DECLARE_DELEGATE_OneParam(FOnH264NalUnit,FRtpH264NalUnit)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnH264NalUnit,FRtpH264NalUnit). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-470150"></a>

## DECLARE_DELEGATE

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.h, строка 10 · prototype

```
DECLARE_DELEGATE(FOnNalUnitSequenceGap)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNalUnitSequenceGap). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-470151"></a>

## FRtpH264Depacketizer::ProcessRtpPayload

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.h, строка 15 · prototype

```
void FRtpH264Depacketizer::ProcessRtpPayload(TArray<uint8> InRtpPayload,uint16 InSequenceNumber,uint32 InTimestamp,bool bInMarker)
```

[Разбор связанной реализации](symbols-0471.md#sym-470141)

<a id="sym-470152"></a>

## FRtpH264Depacketizer::SetMaxFragmentBufferSize

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.h, строка 16 · prototype

```
void FRtpH264Depacketizer::SetMaxFragmentBufferSize(int64 InMaxFragmentBufferSize)
```

[Разбор связанной реализации](symbols-0471.md#sym-470142)

<a id="sym-470153"></a>

## FRtpH264Depacketizer::HandleSingleUnit

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.h, строка 21 · prototype

```
void FRtpH264Depacketizer::HandleSingleUnit(TArrayView<const uint8> InPayload,uint32 InTimestamp,bool bInMarker)
```

[Разбор связанной реализации](symbols-0471.md#sym-470145)

<a id="sym-470154"></a>

## FRtpH264Depacketizer::HandleAggregate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.h, строка 22 · prototype

```
void FRtpH264Depacketizer::HandleAggregate(TArrayView<const uint8> InPayload,uint32 InTimestamp,bool bInMarker)
```

[Разбор связанной реализации](symbols-0471.md#sym-470146)

<a id="sym-470155"></a>

## FRtpH264Depacketizer::HandleFragment

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.h, строка 23 · prototype

```
void FRtpH264Depacketizer::HandleFragment(TArrayView<const uint8> InPayload,uint32 InTimestamp,bool bInMarker)
```

[Разбор связанной реализации](symbols-0471.md#sym-470147)

<a id="sym-470156"></a>

## FRtpH264Depacketizer::EmitNalUnit

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.h, строка 25 · prototype

```
void FRtpH264Depacketizer::EmitNalUnit(TArrayView<const uint8> InNalUnit,uint32 InTimestamp,bool bInMarker)
```

[Разбор связанной реализации](symbols-0471.md#sym-470148)

<a id="sym-470157"></a>

## FRtpH264Depacketizer::ResetFragmentBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.h, строка 27 · prototype

```
void FRtpH264Depacketizer::ResetFragmentBuffer()
```

[Разбор связанной реализации](symbols-0471.md#sym-470143)

<a id="sym-470158"></a>

## FRtpH264Depacketizer::StripAnnexBStartCodes

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpH264Depacketizer.h, строка 29 · prototype

```
TArrayView<const uint8> FRtpH264Depacketizer::StripAnnexBStartCodes(TArrayView<const uint8> InNalData)
```

[Разбор связанной реализации](symbols-0471.md#sym-470144)

<a id="sym-470159"></a>

## FRtpJitterBuffer::Initialize

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.cpp, строка 9 · function

```
bool FRtpJitterBuffer::Initialize(const uint32 InBufferDepthMs,const uint32 InClockRate)
```

AST · строки 9–27

```
11 Если (InClockRate == 0)
13   Вызывает UE_LOGF(LogRtspMedia, Error, "Attempted to initialize RTP jitter buffer with a zero clock rate")
14   Возвращает false
17 Записывает в ClockRate значение InClockRate
18 Записывает в PacketBufferDepthSeconds значение InBufferDepthMs / 1000.0f
20 Вызывает ResetBuffer()
21 Вызывает ResetPacing()
23 Записывает в bInitialized значение true
25 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Initialized RTP jitter buffer with buffer depth: %.1fms Clock rate: %u", PacketBufferDepthSeconds * 1000.0f, ClockRate)
26 Возвращает true
```

<a id="sym-470160"></a>

## FRtpJitterBuffer::EnqueuePacket

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.cpp, строка 29 · function

```
void FRtpJitterBuffer::EnqueuePacket(FRtpPacket InPacket)
```

AST · строки 29–60

```
31 Если (!ensureMsgf(bInitialized, TEXT("RTP jitter must be initialized before enqueuing packets")))
33   Завершает вызов без значения
37 Если (bFilling && !bFirstPacketEnqueued)
39   Записывает в FillStartTimeSeconds значение FPlatformTime::Seconds()
43 Объявляет — const uint32 Timestamp = InPacket.Header.Timestamp;
44 Если (!bFirstPacketEnqueued || Timestamp != LastEnqueuedTimestamp)
46   Операция — ++QueuedFrameCount
49 Вызывает UE_LOGF( LogRtspMedia, VeryVerbose, "RTP jitter buffer enqueuing packet with sequence number: %u RTP timestamp: %u", InPacket.Header.SequenceNumber, InPacket.Header.Timestamp)
56 Вызывает PacketBuffer.Emplace(MoveTemp(InPacket))
58 Записывает в LastEnqueuedTimestamp значение Timestamp
59 Записывает в bFirstPacketEnqueued значение true
```

<a id="sym-470161"></a>

## FRtpJitterBuffer::DequeueIfReady

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.cpp, строка 62 · function

```
bool FRtpJitterBuffer::DequeueIfReady(FRtpPacket & OutPacket)
```

AST · строки 62–167

```
64 Если (!ensureMsgf(bInitialized, TEXT("RTP jitter must be initialized before dequeuing packets")))
66   Возвращает false
69 Если (PacketBuffer.IsEmpty())
71   Возвращает false
74 Если (!ensureMsgf(QueueIndex < PacketBuffer.Num(), TEXT("QueueIndex: %d exceeds the number of packets in the jitter buffer: %d Discarding pending packets"), QueueIndex, PacketBuffer.Num()))
76   Вызывает ResetBuffer()
77   Вызывает ResetPacing()
78   Возвращает false
81 Объявляет — const double Now = FPlatformTime::Seconds();
83 Объявляет — FRtpPacket& FirstPacket = PacketBuffer[QueueIndex];
86 Если (PacketBufferDepthSeconds > 0.0f)
88   Если (bFilling)
90     Если (!bFirstPacketEnqueued)
92       Возвращает false
95     Если (Now - FillStartTimeSeconds < PacketBufferDepthSeconds)
97       Возвращает false
101     Записывает в NextReleaseTimeSeconds значение Now
102     Записывает в bFilling значение false
106   Объявляет — const bool bSameTimestamp = bFirstPacketDequeued && FirstPacket.Header.Timestamp == LastDequeuedTimestamp;
107   Если (!bSameTimestamp)
110     Если (EstimatedFrameIntervalSeconds > 0.0f && Now < NextReleaseTimeSeconds)
112       Возвращает false
116     Если (EstimatedFrameIntervalSeconds == 0.0f && QueuedFrameCount >= 2)
119       Объявляет — const int32 Span = static_cast<int32>(PacketBuffer.Last().Header.Timestamp - FirstPacket.Header.Timestamp);
122       Если (Span > 0)
124         Записывает в EstimatedFrameIntervalSeconds значение (static_cast<float>(Span) / ClockRate) / (QueuedFrameCount - 1)
129     Если (EstimatedFrameIntervalSeconds > 0.0f)
131       Объявляет — const float TargetFrameCount = PacketBufferDepthSeconds / EstimatedFrameIntervalSeconds;
134       Объявляет — const float Error = (static_cast<float>(QueuedFrameCount) - TargetFrameCount) / TargetFrameCount;
137       Объявляет — const float Adjustment = FMath::Max(1.0f - BufferLevelGain * Error, BufferLevelGain);
140       Обновляет EstimatedFrameIntervalSeconds операцией *= с Adjustment
144     Обновляет NextReleaseTimeSeconds операцией += с EstimatedFrameIntervalSeconds
148 Если (!bFirstPacketDequeued || FirstPacket.Header.Timestamp != LastDequeuedTimestamp)
150   Операция — --QueuedFrameCount
153 Вызывает UE_LOGF( LogRtspMedia, VeryVerbose, "Dequeuing RTP packet from jitter buffer. Sequence Number: %u Timestamp: %u", FirstPacket.Header.SequenceNumber, FirstPacket.Header.Timestamp)
160 Записывает в bFirstPacketDequeued значение true
161 Записывает в LastDequeuedTimestamp значение FirstPacket.Header.Timestamp
162 Записывает в OutPacket значение MoveTemp(FirstPacket)
163 Операция — ++QueueIndex
164 Вызывает CompactPacketBuffer()
166 Возвращает true
```

<a id="sym-470162"></a>

## FRtpJitterBuffer::SetTargetBufferDepth

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.cpp, строка 169 · function

```
void FRtpJitterBuffer::SetTargetBufferDepth(float InDepthSeconds)
```

AST · строки 169–179

```
171 Объявляет — const float PreviousDepthSeconds = PacketBufferDepthSeconds;
172 Записывает в PacketBufferDepthSeconds значение FMath::Max(InDepthSeconds, 0.0f)
174 Если (!FMath::IsNearlyEqual(PacketBufferDepthSeconds, PreviousDepthSeconds, 0.001f))
176   Вызывает UE_LOGF(LogRtspMedia, Verbose, "Jitter buffer depth updated: %.1fms -> %.1fms", PreviousDepthSeconds * 1000.0f, PacketBufferDepthSeconds * 1000.0f)
```

<a id="sym-470163"></a>

## FRtpJitterBuffer::NumQueuedPackets

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.cpp, строка 181 · function

```
int32 FRtpJitterBuffer::NumQueuedPackets() const
```

AST · строки 181–184

```
183 Возвращает PacketBuffer.Num() - QueueIndex
```

<a id="sym-470164"></a>

## FRtpJitterBuffer::CompactPacketBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.cpp, строка 186 · function

```
void FRtpJitterBuffer::CompactPacketBuffer()
```

AST · строки 186–199

```
188 Если (QueueIndex > NumQueuedPackets())
190   Вызывает PacketBuffer.RemoveAt(0, QueueIndex)
191   Записывает в QueueIndex значение 0
194 Если (NumQueuedPackets() == 0)
196   Вызывает ResetBuffer()
197   Вызывает ResetPacing()
```

<a id="sym-470165"></a>

## FRtpJitterBuffer::ResetBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.cpp, строка 201 · function

```
void FRtpJitterBuffer::ResetBuffer()
```

AST · строки 201–205

```
203 Вызывает PacketBuffer.Empty()
204 Записывает в QueueIndex значение 0
```

<a id="sym-470166"></a>

## FRtpJitterBuffer::ResetPacing

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.cpp, строка 207 · function

```
void FRtpJitterBuffer::ResetPacing()
```

AST · строки 207–218

```
209 Записывает в EstimatedFrameIntervalSeconds значение 0.0f
210 Записывает в bFilling значение true
211 Записывает в FillStartTimeSeconds значение 0.0
212 Записывает в bFirstPacketDequeued значение false
213 Записывает в bFirstPacketEnqueued значение false
214 Записывает в LastDequeuedTimestamp значение 0
215 Записывает в LastEnqueuedTimestamp значение 0
216 Записывает в NextReleaseTimeSeconds значение 0.0
217 Записывает в QueuedFrameCount значение 0
```

<a id="sym-470167"></a>

## FRtpJitterBuffer::Initialize

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.h, строка 16 · prototype

```
bool FRtpJitterBuffer::Initialize(const uint32 InBufferDepthMs,const uint32 InClockRate)
```

[Разбор связанной реализации](symbols-0471.md#sym-470159)

<a id="sym-470168"></a>

## FRtpJitterBuffer::EnqueuePacket

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.h, строка 17 · prototype

```
void FRtpJitterBuffer::EnqueuePacket(FRtpPacket InPacket)
```

[Разбор связанной реализации](symbols-0471.md#sym-470160)

<a id="sym-470169"></a>

## FRtpJitterBuffer::DequeueIfReady

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.h, строка 18 · prototype

```
bool FRtpJitterBuffer::DequeueIfReady(FRtpPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0471.md#sym-470161)

<a id="sym-470170"></a>

## FRtpJitterBuffer::SetTargetBufferDepth

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.h, строка 19 · prototype

```
void FRtpJitterBuffer::SetTargetBufferDepth(float InDepthSeconds)
```

[Разбор связанной реализации](symbols-0471.md#sym-470162)

<a id="sym-470171"></a>

## FRtpJitterBuffer::CompactPacketBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.h, строка 22 · prototype

```
void FRtpJitterBuffer::CompactPacketBuffer()
```

[Разбор связанной реализации](symbols-0471.md#sym-470164)

<a id="sym-470172"></a>

## FRtpJitterBuffer::NumQueuedPackets

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.h, строка 23 · prototype

```
int32 FRtpJitterBuffer::NumQueuedPackets() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470163)

<a id="sym-470173"></a>

## FRtpJitterBuffer::ResetBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.h, строка 24 · prototype

```
void FRtpJitterBuffer::ResetBuffer()
```

[Разбор связанной реализации](symbols-0471.md#sym-470165)

<a id="sym-470174"></a>

## FRtpJitterBuffer::ResetPacing

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterBuffer.h, строка 25 · prototype

```
void FRtpJitterBuffer::ResetPacing()
```

[Разбор связанной реализации](symbols-0471.md#sym-470166)

<a id="sym-470175"></a>

## FRtpJitterEstimator::Initialize

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterEstimator.cpp, строка 9 · function

```
bool FRtpJitterEstimator::Initialize(uint32 InClockRate,float InObservationWindowSeconds)
```

AST · строки 9–35

```
11 Если (InClockRate == 0)
13   Вызывает UE_LOGF(LogRtspMedia, Error, "Attempted to initialize jitter estimator with a zero clock rate")
14   Возвращает false
17 Если (InObservationWindowSeconds <= 0.0f)
19   Вызывает UE_LOGF(LogRtspMedia, Error, "Attempted to initialize jitter estimator with a non-positive observation window")
20   Возвращает false
23 Записывает в ClockRate значение InClockRate
24 Записывает в ObservationWindowSeconds значение InObservationWindowSeconds
25 Записывает в BaselineSeconds значение 0.0
26 Записывает в RecentMaxLatenessSeconds значение 0.0
27 Записывает в WindowStartTimeSeconds значение 0.0
28 Записывает в LastTimestamp значение 0
29 Записывает в LastArrivalTimeSeconds значение 0.0
30 Записывает в bFirstFrame значение true
31 Записывает в bInitialized значение true
33 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Initialized jitter estimator with clock rate: %u observation window: %.1fs", ClockRate, ObservationWindowSeconds)
34 Возвращает true
```

<a id="sym-470176"></a>

## FRtpJitterEstimator::RecordArrival

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterEstimator.cpp, строка 37 · function

```
void FRtpJitterEstimator::RecordArrival(uint32 InRtpTimestamp)
```

AST · строки 37–102

```
39 Если (!bInitialized)
41   Завершает вызов без значения
45 Если (!bFirstFrame && InRtpTimestamp == LastTimestamp)
47   Завершает вызов без значения
50 Объявляет — const double Now = FPlatformTime::Seconds();
52 Если (bFirstFrame)
54   Записывает в LastTimestamp значение InRtpTimestamp
55   Записывает в LastArrivalTimeSeconds значение Now
56   Записывает в WindowStartTimeSeconds значение Now
57   Записывает в bFirstFrame значение false
58   Завершает вызов без значения
63 Объявляет — const double ExpectedInterval = static_cast<double>(static_cast<int32>(InRtpTimestamp - LastTimestamp)) / ClockRate;
68 Если (ExpectedInterval <= 0.0)
70   Завершает вызов без значения
73 Объявляет — const double ActualInterval = Now - LastArrivalTimeSeconds;
74 Объявляет — const double Lateness = ActualInterval - ExpectedInterval;
77 Если (Lateness > BaselineSeconds)
79   Записывает в BaselineSeconds значение CeilToGranularity(Lateness)
80   Записывает в WindowStartTimeSeconds значение Now
81   Записывает в RecentMaxLatenessSeconds значение 0.0
85 Записывает в RecentMaxLatenessSeconds значение FMath::Max(RecentMaxLatenessSeconds, FMath::Max(Lateness, 0.0))
88 Если ((Now - WindowStartTimeSeconds) >= ObservationWindowSeconds)
90   Если (RecentMaxLatenessSeconds < BaselineSeconds)
92     Записывает в BaselineSeconds значение CeilToGranularity(RecentMaxLatenessSeconds)
96   Записывает в WindowStartTimeSeconds значение Now
97   Записывает в RecentMaxLatenessSeconds значение 0.0
100 Записывает в LastTimestamp значение InRtpTimestamp
101 Записывает в LastArrivalTimeSeconds значение Now
```

<a id="sym-470177"></a>

## FRtpJitterEstimator::GetTargetBufferDepthSeconds

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterEstimator.cpp, строка 104 · function

```
float FRtpJitterEstimator::GetTargetBufferDepthSeconds() const
```

AST · строки 104–107

```
106 Возвращает static_cast<float>(CeilToGranularity(BaselineSeconds * HeadroomMultiplier))
```

<a id="sym-470178"></a>

## FRtpJitterEstimator::CeilToGranularity

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterEstimator.cpp, строка 109 · function

```
double FRtpJitterEstimator::CeilToGranularity(double InSeconds)
```

AST · строки 109–116

```
111 Если (InSeconds <= 0.0)
113   Возвращает 0.0
115 Возвращает FMath::CeilToDouble(InSeconds / GranularitySeconds) * GranularitySeconds
```

<a id="sym-470179"></a>

## FRtpJitterEstimator::Initialize

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterEstimator.h, строка 29 · prototype

```
bool FRtpJitterEstimator::Initialize(uint32 InClockRate,float InObservationWindowSeconds)
```

[Разбор связанной реализации](symbols-0471.md#sym-470175)

<a id="sym-470180"></a>

## FRtpJitterEstimator::RecordArrival

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterEstimator.h, строка 30 · prototype

```
void FRtpJitterEstimator::RecordArrival(uint32 InRtpTimestamp)
```

[Разбор связанной реализации](symbols-0471.md#sym-470176)

<a id="sym-470181"></a>

## FRtpJitterEstimator::GetTargetBufferDepthSeconds

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterEstimator.h, строка 31 · prototype

```
float FRtpJitterEstimator::GetTargetBufferDepthSeconds() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470177)

<a id="sym-470182"></a>

## FRtpJitterEstimator::CeilToGranularity

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpJitterEstimator.h, строка 35 · prototype

```
double FRtpJitterEstimator::CeilToGranularity(double InSeconds)
```

[Разбор связанной реализации](symbols-0471.md#sym-470178)

Комментарий исходника

```
Round up to the nearest 10ms. Returns 0 for values at or below 0.
```

<a id="sym-470183"></a>

## FRtpParser::Parse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpParser.cpp, строка 7 · function

```
bool FRtpParser::Parse(const TArrayView<const uint8> InData,FRtpHeader & OutHeader,TArrayView<const uint8> & OutPayload)
```

AST · строки 7–128

```
9 Объявляет — const int32 DataSize = InData.Num();
11 Объявляет — constexpr int32 MinimumHeaderSize = 12;
14 Если (DataSize < MinimumHeaderSize)
16   Вызывает UE_LOGF(LogRtspMedia, Error, "RTP packet size is below the minimum header size: %d", MinimumHeaderSize)
17   Возвращает false
20 Объявляет — FRtpHeader Header;
22 Объявляет — const uint8* Data = InData.GetData();
25 Объявляет — const uint8 Byte0 = Data[0];
26 Записывает в Header.Version значение (Byte0 >> 6) & 0x03
27 Записывает в Header.bPadding значение (Byte0 >> 5) & 0x01
28 Записывает в Header.bExtension значение (Byte0 >> 4) & 0x01
29 Записывает в Header.CsrcCount значение Byte0 & 0x0F
31 Если (Header.Version != 2)
33   Вызывает UE_LOGF(LogRtspMedia, Error, "RTP packet version must be '2' instead we received '%d'", Header.Version)
34   Возвращает false
38 Объявляет — const uint8 Byte1 = Data[1];
39 Записывает в Header.bMarker значение (Byte1 >> 7) & 0x01
40 Записывает в Header.PayloadType значение Byte1 & 0x7F
44 Записывает в Header.SequenceNumber значение (static_cast<uint16>(Data[2]) << 8) | Data[3]
47 Объявляет — const uint32 TimestampByte0 = static_cast<uint32>(Data[4]) << 24;
48 Объявляет — const uint32 TimestampByte1 = static_cast<uint32>(Data[5]) << 16;
49 Объявляет — const uint32 TimestampByte2 = static_cast<uint32>(Data[6]) << 8;
50 Объявляет — const uint32 TimestampByte3 = static_cast<uint32>(Data[7]);
51 Записывает в Header.Timestamp значение TimestampByte0 | TimestampByte1 | TimestampByte2 | TimestampByte3
54 Объявляет — const uint32 SsrcByte0 = static_cast<uint32>(Data[8]) << 24;
55 Объявляет — const uint32 SsrcByte1 = static_cast<uint32>(Data[9]) << 16;
56 Объявляет — const uint32 SsrcByte2 = static_cast<uint32>(Data[10]) << 8;
57 Объявляет — const uint32 SsrcByte3 = static_cast<uint32>(Data[11]);
58 Записывает в Header.Ssrc значение SsrcByte0 | SsrcByte1 | SsrcByte2 | SsrcByte3
62 Объявляет — constexpr int32 ContributingSourceIdentifierSize = 4;
63 Объявляет — int32 HeaderSize = MinimumHeaderSize + (Header.CsrcCount * ContributingSourceIdentifierSize);
65 Если (Header.bExtension)
74   Объявляет — constexpr int32 MinimumExtensionHeaderSize = 4;
76   Объявляет — const int32 MinimumSizeWithExtensionHeader = HeaderSize + MinimumExtensionHeaderSize;
77   Если (DataSize < MinimumSizeWithExtensionHeader)
80     Вызывает UE_LOGF(LogRtspMedia, Warning, "RTP packet (size: %d) containing extension header below minimum size: %d", DataSize, MinimumSizeWithExtensionHeader)
81     Возвращает false
87   Объявляет — const uint16 ExtensionLengthByte0 = static_cast<uint16>(Data[HeaderSize + 2]) << 8;
88   Объявляет — const uint16 ExtensionLengthByte1 = static_cast<uint16>(Data[HeaderSize + 3]);
89   Объявляет — const uint16 ExtensionLength = ExtensionLengthByte0 | ExtensionLengthByte1;
92   Обновляет HeaderSize операцией += с MinimumExtensionHeaderSize + (static_cast<int32>(ExtensionLength) * 4)
96 Если (DataSize < HeaderSize)
99   Вызывает UE_LOGF(LogRtspMedia, Warning, "RTP packet (size: %d) is below expected header size: %d", DataSize, HeaderSize)
100   Возвращает false
103 Записывает в OutHeader значение Header
104 Записывает в OutPayload значение InData.Slice(HeaderSize, DataSize - HeaderSize)
106 Если (Header.bPadding)
108   Если (OutPayload.IsEmpty())
110     Вызывает UE_LOGF(LogRtspMedia, Warning, "RTP packet padding bit is set but the payload is empty. Packet is malformed")
111     Возвращает false
114   Объявляет — const int32 PayloadSize = OutPayload.Num();
115   Объявляет — const uint8 PaddingCount = OutPayload.Last();
116   Если (PaddingCount > 0 && PaddingCount <= PayloadSize)
118     Записывает в OutPayload значение OutPayload.Slice(0, PayloadSize - PaddingCount)
120   Иначе
122     Вызывает UE_LOGF(LogRtspMedia, Warning, "Padding count invalid within RTP packet: %d. Payload size is: %d", PaddingCount, PayloadSize)
123     Возвращает false
127 Возвращает true
```

<a id="sym-470184"></a>

## FRtpParser::Parse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTP/RtpParser.h, строка 12 · prototype

```
bool FRtpParser::Parse(const TArrayView<const uint8> InData,FRtpHeader & OutHeader,TArrayView<const uint8> & OutPayload)
```

[Разбор связанной реализации](symbols-0471.md#sym-470183)

<a id="sym-470185"></a>

## FRtspClient::~FRtspClient

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 24 · function

```
FRtspClient::~FRtspClient()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Disconnect()
```

<a id="sym-470186"></a>

## FRtspClient::Initialize

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 29 · function

```
bool FRtspClient::Initialize(const FRtspClientConfiguration & InConfiguration)
```

AST · строки 29–67

```
31 Если (GetState() != ERtspClientState::Disconnected)
33   Вызывает UE_LOGF(LogRtspMedia, Warning, "Can only initialize when disconnected")
34   Возвращает false
38 Объявляет — const FString Url = InConfiguration.Url;
39 Если (!ParseUrl(Url, Host, Port, Path))
41   Вызывает UE_LOGF(LogRtspMedia, Error, "Invalid RTSP URL: %ls", *Url)
42   Возвращает false
46 Записывает в Configuration значение InConfiguration
48 Объявляет — FString BaseUrl = FString::Printf(TEXT("rtsp://%s:%d"), *Host, Port);
49 Записывает в FullUrl значение Path.IsEmpty() ? BaseUrl : (BaseUrl / Path)
52 Вызывает UE_LOGF(LogRtspMedia, Log, "Connecting to %ls", *FullUrl)
53 Вызывает SetState(ERtspClientState::Connecting)
55 Вызывает bStopping.store(false)
57 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("RtspClientThread"), 0, TPri_Normal))
59 Если (!Thread.IsValid())
61   Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to create network thread")
62   Вызывает SetState(ERtspClientState::Error)
63   Возвращает false
66 Возвращает true
```

<a id="sym-470187"></a>

## FRtspClient::Disconnect

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 69 · function

```
void FRtspClient::Disconnect()
```

AST · строки 69–85

```
71 Если (GetState() == ERtspClientState::Disconnected)
73   Завершает вызов без значения
76 Вызывает UE_LOGF(LogRtspMedia, Log, "Disconnecting from %ls", *FullUrl)
78 Вызывает bStopping.store(true)
80 Если (Thread.IsValid())
82   Вызывает Thread->Kill(true)
83   Вызывает Thread.Reset()
```

<a id="sym-470188"></a>

## FRtspClient::InitializeJitterBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 87 · function

```
bool FRtspClient::InitializeJitterBuffer(const uint32 InClockRate)
```

AST · строки 87–111

```
89 Объявляет — uint32 BufferDepthMs = Configuration.JitterBufferDepthMs;
91 Если (Configuration.bJitterBufferAutoAdjust)
93   Записывает в JitterEstimator значение MakeUnique<FRtpJitterEstimator>()
94   Если (!JitterEstimator->Initialize(InClockRate, Configuration.JitterBufferObservationWindowSeconds))
96     Вызывает JitterEstimator.Reset()
97     Возвращает false
99   Записывает в BufferDepthMs значение 0
102 Записывает в JitterBuffer значение MakeUnique<FRtpJitterBuffer>()
103 Если (!JitterBuffer->Initialize(BufferDepthMs, InClockRate))
105   Вызывает JitterBuffer.Reset()
106   Вызывает JitterEstimator.Reset()
107   Возвращает false
110 Возвращает true
```

<a id="sym-470189"></a>

## FRtspClient::GetState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 113 · function

```
ERtspClientState FRtspClient::GetState() const
```

AST · строки 113–118

```
116 Объявляет — FScopeLock Lock(&StateLock);
117 Возвращает State
```

<a id="sym-470190"></a>

## FRtspClient::Init

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 120 · function

```
bool FRtspClient::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–123

```
122 Возвращает true
```

<a id="sym-470191"></a>

## FRtspClient::Run

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 125 · function

```
uint32 FRtspClient::Run()
```

AST · строки 125–266

```
127 Записывает в Socket значение TUniquePtr<FSocket>( FTcpSocketBuilder(TEXT("RtspSocket")) .AsNonBlocking() .AsReusable() .WithReceiveBufferSize(Configuration.SocketBufferSizeBytes) .WithSendBufferSize(Configuration.SocketBufferSizeBytes) .Build() )
136 Если (!Socket.IsValid())
138   Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to create socket")
139   Возвращает HandleRunError()
144 Вызывает Socket->SetNoDelay(true)
146 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
147 Если (SocketSubsystem == nullptr)
149   Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to get socket subsystem")
150   Возвращает HandleRunError()
153 Объявляет — FAddressInfoResult AddressInfoResult = SocketSubsystem->GetAddressInfo(*Host, nullptr, EAddressInfoFlags::Default, NAME_None);
154 Если (AddressInfoResult.ReturnCode != SE_NO_ERROR || AddressInfoResult.Results.IsEmpty())
156   Вызывает UE_LOGF(LogRtspMedia, Warning, "Failed to resolve host: %ls", *Host)
157   Возвращает HandleRunError()
159 Объявляет — TSharedRef<FInternetAddr> ServerAddress = AddressInfoResult.Results[0].Address;
161 Вызывает ServerAddress->SetPort(Port)
169 Объявляет — const bool bConnected = Socket->Connect(*ServerAddress);
170 Если (!bConnected)
172   Вызывает UE_LOGF(LogRtspMedia, Warning, "Failed to connect socket for host: %ls", *Host)
173   Возвращает HandleRunError()
177 Если (!Socket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(5.0)))
179   Вызывает UE_LOGF(LogRtspMedia, Warning, "Connection timed out for host: %ls", *Host)
180   Возвращает HandleRunError()
183 Если (Socket->GetConnectionState() != SCS_Connected)
185   Вызывает UE_LOGF(LogRtspMedia, Warning, "Connection failed for host: %ls", *Host)
186   Возвращает HandleRunError()
189 Вызывает UE_LOGF(LogRtspMedia, Log, "Connected to host: %ls", *Host)
190 Вызывает SetState(ERtspClientState::Connected)
192 Вызывает ReceiveBuffer.SetNumUninitialized(4096)
196 Цикл с условием — while (!bStopping.load())
198   Вызывает ProcessState()
200   Если (GetState() == ERtspClientState::Error)
202     Выходит из ближайшего цикла или switch — break;
205   Если (Socket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromMilliseconds(5)))
207     Если (!ProcessIncomingData())
209       Вызывает SetState(ERtspClientState::Error)
210       Переходит к следующей итерации — continue;
215   Если (JitterBuffer.IsValid())
217     Если (JitterEstimator.IsValid())
219       Вызывает JitterBuffer->SetTargetBufferDepth(JitterEstimator->GetTargetBufferDepthSeconds())
222     Объявляет — FRtpPacket BufferedPacket;
223     Цикл с условием — while (JitterBuffer->DequeueIfReady(BufferedPacket))
226       Вызывает OnRtpPacketReceived.ExecuteIfBound(MoveTemp(BufferedPacket))
231   Объявляет — TArray<FRtspPendingRequest> ExpiredRequests = RequestTracker.GetExpiredRequests(Configuration.RequestTimeoutSeconds);
232   Если (ExpiredRequests.Num() > 0)
234     Объявляет — const FRtspPendingRequest& ExpiredRequest = ExpiredRequests[0];
235     Объявляет — const ERtspRequestMethod Method = ExpiredRequest.Request.GetRequestMethod().Get(ERtspRequestMethod::Unknown);
236     Объявляет — FString MethodString = FRtspMessage::RequestMethodToString(Method);
237     Вызывает UE_LOGF(LogRtspMedia, Error, "%ls request timed out", *MethodString)
238     Вызывает SetState(ERtspClientState::Error)
241   Если (GetState() == ERtspClientState::Playing)
244     Объявляет — const double Now = FPlatformTime::Seconds();
245     Если (Now - LastKeepAlive > KeepAliveInterval)
247       Если (!SendKeepAlive())
249         Вызывает SetState(ERtspClientState::Error)
253   Иначе
255     Вызывает FPlatformProcess::Sleep(0.001f)
259 Вызывает TeardownConnection()
261 Вызывает SetState(ERtspClientState::Disconnected)
263 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Network thread exiting")
265 Возвращает 0
```

<a id="sym-470192"></a>

## FRtspClient::Stop

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 268 · function

```
void FRtspClient::Stop()
```

Передаёт управление bStopping.store с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает bStopping.store(true)
```

<a id="sym-470193"></a>

## FRtspClient::StateToString

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 273 · function

```
const TCHAR * FRtspClient::StateToString(ERtspClientState InState)
```

AST · строки 273–287

```
275 Выбор ветви — switch (InState)
277   Ветка ERtspClientState::Disconnected
277     Возвращает TEXT("Disconnected")
278   Ветка ERtspClientState::Connecting
278     Возвращает TEXT("Connecting")
279   Ветка ERtspClientState::Connected
279     Возвращает TEXT("Connected")
280   Ветка ERtspClientState::Ready
280     Возвращает TEXT("Ready")
281   Ветка ERtspClientState::Described
281     Возвращает TEXT("Described")
282   Ветка ERtspClientState::Setup
282     Возвращает TEXT("Setup")
283   Ветка ERtspClientState::Playing
283     Возвращает TEXT("Playing")
284   Ветка ERtspClientState::Error
284     Возвращает TEXT("Error")
285   Ветка default
285     Возвращает TEXT("Unknown")
```

<a id="sym-470194"></a>

## FRtspClient::SetState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 289 · function

```
void FRtspClient::SetState(ERtspClientState InNewState)
```

AST · строки 289–310

```
291 Объявляет — ERtspClientState OldState;
293 Объявляет — FScopeLock Lock(&StateLock);
295 Если (State == InNewState)
297   Завершает вызов без значения
300 Записывает в OldState значение State
301 Записывает в State значение InNewState
304 Вызывает UE_LOGF(LogRtspMedia, Verbose, "State changed: %ls -> %ls", StateToString(OldState), StateToString(InNewState))
306 Вызывает AsyncTask(ENamedThreads::GameThread, [Delegate = OnStateChanged, InNewState, OldState]() { Delegate.ExecuteIfBound(InNewState, OldState); })
```

<a id="sym-470195"></a>

## FRtspClient::SetState::__anon410d74500102

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 307 · function

```
FRtspClient::SetState::__anon410d74500102()
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [Delegate = OnStateChanged, InNewState, OldState]
308 Вызывает Delegate.ExecuteIfBound(InNewState, OldState)
```

<a id="sym-470196"></a>

## FRtspClient::ProcessState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 312 · function

```
void FRtspClient::ProcessState()
```

AST · строки 312–369

```
316 Если (RequestTracker.HasPendingRequests())
318   Завершает вызов без значения
321 Объявляет — ERtspClientState CurrentState = GetState();
322 Выбор ветви — switch (CurrentState)
325   Ветка ERtspClientState::Connected
326     Если (!SendOptions())
328       Вызывает SetState(ERtspClientState::Error)
330     Выходит из ближайшего цикла или switch — break;
332   Ветка ERtspClientState::Ready
333     Если (!SendDescribe())
335       Вызывает SetState(ERtspClientState::Error)
337     Выходит из ближайшего цикла или switch — break;
340   Ветка ERtspClientState::Described
341     Если (SdpSession.IsValid() && SdpSession->VideoTracks.Num() > 0)
343       Объявляет — const FSdpMediaTrack& Track = SdpSession->VideoTracks[0];
344       Если (!SendSetup(Track.ControlUrl, 0))
346         Вызывает SetState(ERtspClientState::Error)
349     Иначе
351       Вызывает UE_LOGF(LogRtspMedia, Error, "No video tracks in session description")
352       Вызывает SetState(ERtspClientState::Error)
354     Выходит из ближайшего цикла или switch — break;
356   Ветка ERtspClientState::Setup
357     Если (!SendPlay())
359       Вызывает SetState(ERtspClientState::Error)
361     Выходит из ближайшего цикла или switch — break;
362   Ветка ERtspClientState::Playing
363   Ветка ERtspClientState::Error
364   Ветка ERtspClientState::Disconnected
365   Ветка ERtspClientState::Connecting
367     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-470197"></a>

## FRtspClient::ProcessIncomingData

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 371 · function

```
bool FRtspClient::ProcessIncomingData()
```

AST · строки 371–424

```
373 Объявляет — int32 BytesRead = 0;
374 Объявляет — const bool bSuccess = Socket->Recv(ReceiveBuffer.GetData(), ReceiveBuffer.Num(), BytesRead);
376 Если (!bSuccess)
378   Вызывает UE_LOGF(LogRtspMedia, Warning, "Failed to receive data from socket")
379   Возвращает false
382 Если (BytesRead == 0)
384   Вызывает UE_LOGF(LogRtspMedia, Warning, "Connection closed by server")
385   Возвращает false
389 Объявляет — constexpr int32 MaxProcessBufferSize = 64 * 1024;
390 Если (ProcessBuffer.Num() + BytesRead > MaxProcessBufferSize)
392   Вызывает UE_LOGF(LogRtspMedia, Error, "Max RTSP process buffer size (%d) exceeded.", MaxProcessBufferSize)
393   Вызывает ProcessBuffer.Reset()
394   Возвращает false
397 Вызывает ProcessBuffer.Append(ReceiveBuffer.GetData(), BytesRead)
399 Цикл с условием — while (!ProcessBuffer.IsEmpty())
401   Объявляет — const int32 ProcessBufferSize = ProcessBuffer.Num();
403   Если (ProcessBuffer[0] == '$')
405     Вызывает ProcessInterleavedPacket()
407   Иначе
409     Если (!ProcessRtspMessage())
411       Возвращает false
417   Если (ProcessBufferSize == ProcessBuffer.Num())
419     Выходит из ближайшего цикла или switch — break;
423 Возвращает true
```

<a id="sym-470198"></a>

## FRtspClient::ProcessInterleavedPacket

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 426 · function

```
void FRtspClient::ProcessInterleavedPacket()
```

AST · строки 426–497

```
428 Объявляет — constexpr int32 HeaderLength = 4;
429 Если (ProcessBuffer.Num() < HeaderLength)
433   Завершает вызов без значения
439 Объявляет — const uint8 Channel = ProcessBuffer[1];
443 Объявляет — const uint16 InterleavedPayloadLengthByte0 = static_cast<uint16>(ProcessBuffer[2]) << 8;
444 Объявляет — const uint16 InterleavedPayloadLengthByte1 = static_cast<uint16>(ProcessBuffer[3]);
445 Объявляет — const uint16 InterleavedPayloadLength = InterleavedPayloadLengthByte0 | InterleavedPayloadLengthByte1;
447 Если (ProcessBuffer.Num() < HeaderLength + InterleavedPayloadLength)
451   Завершает вызов без значения
461 Если (Channel == 0)
463   Объявляет — const TArrayView<const uint8> InterleavedPayload(ProcessBuffer.GetData() + HeaderLength, InterleavedPayloadLength);
465   Объявляет — FRtpHeader Header;
466   Объявляет — TArrayView<const uint8> RtpPayload;
467   Если (FRtpParser::Parse(InterleavedPayload, Header, RtpPayload))
469     Если (JitterEstimator.IsValid())
471       Вызывает JitterEstimator->RecordArrival(Header.Timestamp)
474     Если (JitterBuffer.IsValid())
476       Объявляет — FRtpPacket Packet{Header, TArray<uint8>(RtpPayload)};
477       Вызывает JitterBuffer->EnqueuePacket(MoveTemp(Packet))
479     Иначе
481       Вызывает UE_LOGF(LogRtspMedia, Verbose, "Jitter buffer not initialized when processing interleaved RTP packet")
484   Иначе
486     Вызывает UE_LOGF(LogRtspMedia, Warning, "Failed to parse RTP packet")
489 Иначе
491   Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "Dropping unsupported packet on channel %d", Channel)
496 Вызывает ProcessBuffer.RemoveAt(0, HeaderLength + InterleavedPayloadLength)
```

<a id="sym-470199"></a>

## FRtspClient::ProcessRtspMessage

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 499 · function

```
bool FRtspClient::ProcessRtspMessage()
```

AST · строки 499–531

```
501 Объявляет — FRtspMessage Message;
502 Объявляет — int32 BytesConsumed = 0;
504 Выбор ветви — switch (FRtspMessage::Parse(ProcessBuffer, Message, BytesConsumed))
507   Ветка ERtspMessageParseResult::Incomplete
508     Возвращает true
510   Ветка ERtspMessageParseResult::Error
511     Возвращает false
513   Ветка ERtspMessageParseResult::Complete
514     Выходит из ближайшего цикла или switch — break;
517 Вызывает ProcessBuffer.RemoveAt(0, BytesConsumed)
519 Выбор ветви — switch (Message.GetMessageType())
521   Ветка ERtspMessageType::Unknown
522     Вызывает UE_LOGF(LogRtspMedia, Error, "Received RTSP message of an unknown type")
523     Возвращает false
524   Ветка ERtspMessageType::Request
525     Возвращает HandleRequest(Message)
526   Ветка ERtspMessageType::Response
527     Возвращает HandleResponse(Message)
530 Возвращает true
```

<a id="sym-470200"></a>

## FRtspClient::HandleResponse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 533 · function

```
bool FRtspClient::HandleResponse(const FRtspMessage & InResponse)
```

AST с фрагментами · строки 533–614

```
535 Если (InResponse.GetMessageType() != ERtspMessageType::Response)
537   Вызывает UE_LOGF(LogRtspMedia, Error, "Handle response called with non-response RTSP message")
538   Возвращает false
541 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Received RTSP response:\n%ls-----\n", *InResponse.ToString())
543 Объявляет — const TOptional<int32> ResponseCommandId = InResponse.GetCommandId();
545 Если (!ResponseCommandId.IsSet())
547   Вызывает UE_LOGF(LogRtspMedia, Warning, "Failed to process RTSP response with missing command ID")
548   Возвращает false
551 Объявляет — FRtspPendingRequest PendingRequest;
552 Если (!RequestTracker.TakePendingRequest(ResponseCommandId.GetValue(), PendingRequest))
554   Вызывает UE_LOGF(LogRtspMedia, Warning, "Received RTSP response with unknown command ID: %d", ResponseCommandId.GetValue())
556   Возвращает true
559 Объявляет — TOptional<int32> StatusCode = InResponse.GetResponseStatusCode();
560 Объявляет — int32 StatusCodeValue = -1;
561 Объявляет — bool bSuccess = false;
562 Если (StatusCode.IsSet())
564   Записывает в StatusCodeValue значение StatusCode.GetValue()
565   Записывает в bSuccess значение StatusCodeValue >= 200 && StatusCodeValue < 300
568 Объявляет — TOptional<FString> Reason = InResponse.GetResponseReason();
569 Объявляет — FString ReasonString;
570 Если (Reason.IsSet())
572   Записывает в ReasonString значение Reason.GetValue()
575 Объявляет — FRtspMessage Request = PendingRequest.Request;
577 Объявляет — TOptional<ERtspRequestMethod> Method = Request.GetRequestMethod();
578 Если (!Method.IsSet())
581   Вызывает UE_LOGF(LogRtspMedia, Warning, "Pending request doesn't contain a METHOD")
582   Возвращает true
585 Если (!bSuccess)
587   Объявляет — FString MethodString = FRtspMessage::RequestMethodToString(Method.GetValue());
588   Вызывает UE_LOGF(LogRtspMedia, Warning, "%ls request failed: %d %ls", *MethodString, StatusCodeValue, *ReasonString)
591 Выбор ветви — switch (Method.GetValue())
593   Ветка ERtspRequestMethod::Options
594     Возвращает HandleOptionsResponse(StatusCodeValue, bSuccess, Request)
595   Ветка ERtspRequestMethod::Describe
596     Возвращает HandleDescribeResponse(bSuccess, InResponse, Request)
597   Ветка ERtspRequestMethod::Setup
598     Возвращает HandleSetupResponse(bSuccess, InResponse)
599   Ветка ERtspRequestMethod::Play
600     Если (!bSuccess)
602       Возвращает false
604     Вызывает UE_LOGF(LogRtspMedia, Log, "Playback started")
606     Записывает в LastKeepAlive значение FPlatformTime::Seconds()
607     Вызывает SetState(ERtspClientState::Playing)
608     Выходит из ближайшего цикла или switch — break;
609   Ветка default
610     Выходит из ближайшего цикла или switch — break;
613 Возвращает true
```

<a id="sym-470201"></a>

## FRtspClient::HandleOptionsResponse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 616 · function

```
bool FRtspClient::HandleOptionsResponse(const int32 InStatusCodeValue,const bool bInSuccess,const FRtspMessage & InOriginalRequest)
```

AST · строки 616–644

```
621 Если (InOriginalRequest.GetSessionId().IsSet())
623   Если (bInSuccess)
625     Возвращает true
628   Если (InStatusCodeValue == 454)
630     Вызывает UE_LOGF(LogRtspMedia, Error, "Keep-alive failed. Session not found.")
634 Иначе
636   Если (bInSuccess)
638     Вызывает SetState(ERtspClientState::Ready)
639     Возвращает true
643 Возвращает false
```

<a id="sym-470202"></a>

## FRtspClient::HandleDescribeResponse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 646 · function

```
bool FRtspClient::HandleDescribeResponse(const bool bInSuccess,const FRtspMessage & InResponse,const FRtspMessage & InOriginalRequest)
```

AST · строки 646–693

```
648 Если (!bInSuccess)
650   Возвращает false
653 Объявляет — TOptional<FString> ContentBaseUrl = InResponse.GetContentBaseUrl();
654 Объявляет — FString ContentBaseUrlString;
655 Если (ContentBaseUrl.IsSet())
657   Записывает в ContentBaseUrlString значение ContentBaseUrl.GetValue()
659 Иначе
662   Записывает в ContentBaseUrlString значение InOriginalRequest.GetRequestUrl().Get(FString())
666 Записывает в SdpSession значение FSdpParser::Parse(InResponse.GetBody(), ContentBaseUrlString)
667 Если (!SdpSession.IsValid())
669   Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to parse SDP session")
670   Возвращает false
673 Объявляет — const FSdpMediaTrack* VideoTrack = SdpSession->GetFirstVideoTrack();
674 Если (VideoTrack == nullptr)
676   Вызывает UE_LOGF(LogRtspMedia, Error, "No video track found within SDP session")
677   Возвращает false
681 Если (!InitializeJitterBuffer(VideoTrack->ClockRate))
683   Возвращает false
686 Вызывает AsyncTask(ENamedThreads::GameThread, [Delegate = OnSdpSessionReceived, SdpSession = *SdpSession]() { Delegate.ExecuteIfBound(SdpSession); })
691 Вызывает SetState(ERtspClientState::Described)
692 Возвращает true
```

<a id="sym-470203"></a>

## FRtspClient::HandleDescribeResponse::__anon410d74500202

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 687 · function

```
FRtspClient::HandleDescribeResponse::__anon410d74500202()
```

Лямбда AST · строки 687–689

```
686 Захват лямбды — [Delegate = OnSdpSessionReceived, SdpSession = *SdpSession]
688 Вызывает Delegate.ExecuteIfBound(SdpSession)
```

<a id="sym-470204"></a>

## FRtspClient::HandleSetupResponse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 695 · function

```
bool FRtspClient::HandleSetupResponse(const bool bInSuccess,const FRtspMessage & InResponse)
```

AST · строки 695–730

```
697 Если (!bInSuccess)
699   Возвращает false
702 Если (SessionId.IsEmpty())
704   Объявляет — TOptional<FString> ResponseSessionId = InResponse.GetSessionId();
705   Если (!ResponseSessionId.IsSet())
707     Вызывает UE_LOGF(LogRtspMedia, Error, "No session ID in SETUP response")
708     Возвращает false
711   Записывает в SessionId значение ResponseSessionId.GetValue()
712   Вызывает UE_LOGF(LogRtspMedia, Verbose, "Session ID: %ls", *SessionId)
714   Объявляет — TOptional<int32> SessionTimeout = InResponse.GetSessionTimeout();
715   Если (SessionTimeout.IsSet())
717     Записывает в SessionTimeoutSeconds значение SessionTimeout.GetValue()
718     Записывает в KeepAliveInterval значение static_cast<double>(SessionTimeoutSeconds) / 2.0
719     Вызывает UE_LOGF(LogRtspMedia, Verbose, "SETUP response provided session timeout of %d seconds", SessionTimeoutSeconds)
721   Иначе
723     Вызывает UE_LOGF(LogRtspMedia, Verbose, "No timeout specified in SETUP response. Assuming %d seconds", SessionTimeoutSeconds)
725   Вызывает UE_LOGF(LogRtspMedia, Verbose, "Keep-alive interval set to %.2f seconds", KeepAliveInterval)
728 Вызывает SetState(ERtspClientState::Setup)
729 Возвращает true
```

<a id="sym-470205"></a>

## FRtspClient::HandleRequest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 732 · function

```
bool FRtspClient::HandleRequest(const FRtspMessage & InRequest)
```

AST · строки 732–818

```
734 Если (InRequest.GetMessageType() != ERtspMessageType::Request)
736   Возвращает false
739 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Received RTSP request:\n%ls-----\n", *InRequest.ToString())
741 Объявляет — const ERtspRequestMethod Method = InRequest.GetRequestMethod().Get(ERtspRequestMethod::Unknown);
742 Объявляет — const TOptional<int32> RequestCommandId = InRequest.GetCommandId();
744 Если (!RequestCommandId.IsSet())
746   Вызывает UE_LOGF(LogRtspMedia, Warning, "Cannot process RTSP request with missing command ID")
747   Возвращает false
750 Объявляет — const FString RequestMethodString = FRtspMessage::RequestMethodToString(Method);
752 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Received RTSP %ls request from server with command ID: %d", *RequestMethodString, RequestCommandId.GetValue())
754 Объявляет — FRtspMessage Response;
756 Выбор ветви — switch (Method)
758   Ветка ERtspRequestMethod::GetParameter
759     Если (InRequest.GetBody().IsEmpty())
765       Записывает в Response значение FRtspMessage::Response(200, TEXT("OK"), RequestCommandId.GetValue())
767     Иначе
770       Записывает в Response значение FRtspMessage::Response(451, TEXT("Parameter Not Understood"), RequestCommandId.GetValue())
772     Выходит из ближайшего цикла или switch — break;
773   Ветка ERtspRequestMethod::Options
777     Записывает в Response значение FRtspMessage::Response(200, TEXT("OK"), RequestCommandId.GetValue())
778     Вызывает Response.SetHeader(TEXT("Public"), TEXT("GET_PARAMETER, OPTIONS"))
779     Выходит из ближайшего цикла или switch — break;
780   Ветка default
781     Вызывает UE_LOGF(LogRtspMedia, Verbose, "Received unsupported RTSP request from server: %ls", *RequestMethodString)
782     Записывает в Response значение FRtspMessage::Response(501, TEXT("Not Implemented"), RequestCommandId.GetValue())
786 Объявляет — TOptional<FString> RequestSessionId = InRequest.GetSessionId();
787 Если (RequestSessionId.IsSet())
789   Объявляет — FString RequestSessionIdString = RequestSessionId.GetValue();
790   Объявляет — bool bSessionNotFound = false;
793   Если (SessionId.IsEmpty())
795     Вызывает UE_LOGF(LogRtspMedia, Warning, "RTSP request contains a session ID (%ls), but setup is yet to occur.", *RequestSessionIdString)
796     Записывает в bSessionNotFound значение true
800   Иначе
800     Если (RequestSessionIdString != SessionId)
802       Вызывает UE_LOGF(LogRtspMedia, Warning, "Received request for unknown session ID: %ls Expected: %ls", *RequestSessionIdString, *SessionId)
803       Записывает в bSessionNotFound значение true
807   Если (bSessionNotFound)
809     Записывает в Response значение FRtspMessage::Response(454, TEXT("Session Not Found"), RequestCommandId.GetValue())
811   Иначе
813     Вызывает Response.SetSession(RequestSessionIdString)
817 Возвращает SendMessage(Response)
```

<a id="sym-470206"></a>

## FRtspClient::SendOptions

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 820 · function

```
bool FRtspClient::SendOptions()
```

AST · строки 820–825

```
822 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Sending OPTIONS")
823 Объявляет — const FRtspMessage Request = FRtspMessage::Request(ERtspRequestMethod::Options, FullUrl, ++CommandId);
824 Возвращает SendRequest(Request)
```

<a id="sym-470207"></a>

## FRtspClient::SendDescribe

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 827 · function

```
bool FRtspClient::SendDescribe()
```

AST · строки 827–833

```
829 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Sending DESCRIBE")
830 Объявляет — FRtspMessage Request = FRtspMessage::Request(ERtspRequestMethod::Describe, FullUrl, ++CommandId);
831 Вызывает Request.SetAccept(TEXT("application/sdp"))
832 Возвращает SendRequest(Request)
```

<a id="sym-470208"></a>

## FRtspClient::SendSetup

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 835 · function

```
bool FRtspClient::SendSetup(const FString & InControlUrl,const int32 InTrackIndex)
```

AST · строки 835–868

```
837 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Sending SETUP for track %d: %ls", InTrackIndex, *InControlUrl)
839 Объявляет — const FString ResolvedControlUrl = SdpSession->ResolveControlUrl(InControlUrl);
840 Объявляет — FRtspMessage Request = FRtspMessage::Request(ERtspRequestMethod::Setup, ResolvedControlUrl, ++CommandId);
842 Если (!SessionId.IsEmpty())
844   Вызывает Request.SetSession(SessionId)
847 Объявляет — FRtspTransportConfiguration::TransportProtocol TransportProtocol = Configuration.TransportProtocol;
848 Вызывает check(TransportProtocol == FRtspTransportConfiguration::TransportProtocol::TCP || TransportProtocol == FRtspTransportConfiguration::TransportProtocol::UDP)
852 Если (TransportProtocol == FRtspTransportConfiguration::TransportProtocol::TCP)
854   Объявляет — const int32 RtpChannel = InTrackIndex * 2;
855   Объявляет — const int32 RtcpChannel = RtpChannel + 1;
856   Вызывает Request.SetTransport(FRtspTransportConfiguration::TcpInterleaved(RtpChannel, RtcpChannel))
858 Иначе
858   Если (TransportProtocol == FRtspTransportConfiguration::TransportProtocol::UDP)
862     Объявляет — const int32 RtpPort = 50000 + InTrackIndex * 2;
863     Объявляет — const int32 RtcpPort = RtpPort + 1;
864     Вызывает Request.SetTransport(FRtspTransportConfiguration::Udp(RtpPort, RtcpPort))
867 Возвращает SendRequest(Request)
```

<a id="sym-470209"></a>

## FRtspClient::SendPlay

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 870 · function

```
bool FRtspClient::SendPlay()
```

AST · строки 870–876

```
872 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Sending PLAY")
873 Объявляет — FRtspMessage Request = FRtspMessage::Request(ERtspRequestMethod::Play, FullUrl, ++CommandId);
874 Вызывает Request.SetSession(SessionId)
875 Возвращает SendRequest(Request)
```

<a id="sym-470210"></a>

## FRtspClient::SendTeardown

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 878 · function

```
bool FRtspClient::SendTeardown()
```

AST · строки 878–886

```
880 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Sending TEARDOWN")
881 Объявляет — FRtspMessage Request = FRtspMessage::Request(ERtspRequestMethod::Teardown, FullUrl, ++CommandId);
882 Вызывает Request.SetSession(SessionId)
885 Возвращает SendMessage(Request)
```

<a id="sym-470211"></a>

## FRtspClient::SendKeepAlive

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 890 · function

```
bool FRtspClient::SendKeepAlive()
```

AST · строки 890–897

```
892 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Sending keep-alive (OPTIONS)")
893 Объявляет — FRtspMessage Request = FRtspMessage::Request(ERtspRequestMethod::Options, FullUrl, ++CommandId);
894 Вызывает Request.SetSession(SessionId)
895 Записывает в LastKeepAlive значение FPlatformTime::Seconds()
896 Возвращает SendRequest(Request)
```

<a id="sym-470212"></a>

## FRtspClient::SendMessage

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 899 · function

```
bool FRtspClient::SendMessage(const FRtspMessage & InMessage)
```

AST · строки 899–931

```
901 Объявляет — const FString MessageString = InMessage.ToString();
902 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Sending RTSP message:\n%ls-----\n", *MessageString)
904 Объявляет — const FTCHARToUTF8 Utf8MessageString(*MessageString);
906 Объявляет — const uint8* Data = reinterpret_cast<const uint8*>(Utf8MessageString.Get());
907 Объявляет — const int32 Length = Utf8MessageString.Length();
908 Объявляет — int32 TotalBytesSent = 0;
910 Цикл с условием — while (TotalBytesSent < Length)
912   Объявляет — const bool bReadyToWrite = Socket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(1.0));
913   Если (bReadyToWrite == false)
915     Вызывает UE_LOGF(LogRtspMedia, Warning, "Write timeout when sending RTSP message: %ls", *MessageString)
916     Возвращает false
919   Объявляет — int32 BytesSent = 0;
920   Объявляет — const bool bSuccess = Socket->Send(Data + TotalBytesSent, Length - TotalBytesSent, BytesSent);
921   Если (!bSuccess || BytesSent <= 0)
923     Вызывает UE_LOGF(LogRtspMedia, Warning, "Failed to send RTSP message: %ls", *MessageString)
924     Возвращает false
927   Обновляет TotalBytesSent операцией += с BytesSent
930 Возвращает true
```

<a id="sym-470213"></a>

## FRtspClient::SendRequest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 933 · function

```
bool FRtspClient::SendRequest(const FRtspMessage & InRequest)
```

AST · строки 933–949

```
935 Объявляет — const TOptional <int32> RequestCommandId = InRequest.GetCommandId();
936 Если (!ensureMsgf(RequestCommandId.IsSet(), TEXT("Cannot send request if command ID is not set")))
938   Возвращает false
941 Если (SendMessage(InRequest))
944   Вызывает RequestTracker.AddPendingRequest(RequestCommandId.GetValue(), FRtspPendingRequest{InRequest, FPlatformTime::Seconds()})
945   Возвращает true
948 Возвращает false
```

<a id="sym-470214"></a>

## FRtspClient::ParseUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 951 · function

```
bool FRtspClient::ParseUrl(const FString & InUrl,FString & OutHost,int32 & OutPort,FString & OutPath)
```

AST · строки 951–996

```
955 Объявляет — const FString Scheme = "rtsp://";
956 Если (!InUrl.StartsWith(Scheme, ESearchCase::IgnoreCase))
958   Возвращает false
961 Объявляет — FString Remainder = InUrl.Mid(Scheme.Len());
962 Объявляет — int32 FirstSlashIndex = Remainder.Find(TEXT("/"));
963 Объявляет — FString HostPort;
965 Если (FirstSlashIndex != INDEX_NONE)
967   Записывает в HostPort значение Remainder.Left(FirstSlashIndex)
968   Записывает в OutPath значение Remainder.Mid(FirstSlashIndex + 1)
970 Иначе
972   Записывает в HostPort значение Remainder
973   Записывает в OutPath значение FString()
976 Объявляет — int32 ColonIndex = HostPort.Find(TEXT(":"));
978 Объявляет — int32 DefaultRtspPort = 554;
979 Если (ColonIndex != INDEX_NONE)
981   Записывает в OutHost значение HostPort.Left(ColonIndex)
982   Записывает в OutPort значение FCString::Atoi(*HostPort.Mid(ColonIndex + 1))
984   Если (OutPort <= 0 || OutPort > 65535)
986     Записывает в OutPort значение DefaultRtspPort
989 Иначе
991   Записывает в OutHost значение HostPort
992   Записывает в OutPort значение DefaultRtspPort
995 Возвращает !OutHost.IsEmpty()
```

<a id="sym-470215"></a>

## FRtspClient::TeardownConnection

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 998 · function

```
void FRtspClient::TeardownConnection()
```

AST · строки 998–1021

```
1000 Если (!SessionId.IsEmpty() && Socket.IsValid() && Socket->GetConnectionState() == SCS_Connected)
1002   Вызывает SendTeardown()
1005 Если (Socket.IsValid())
1007   Вызывает Socket->Close()
1008   Вызывает Socket.Reset()
1011 Вызывает SessionId.Empty()
1012 Записывает в CommandId значение 0
1013 Вызывает SdpSession.Reset()
1015 Вызывает JitterBuffer.Reset()
1016 Вызывает JitterEstimator.Reset()
1017 Вызывает RequestTracker.Clear()
1019 Вызывает ReceiveBuffer.Reset()
1020 Вызывает ProcessBuffer.Reset()
```

<a id="sym-470216"></a>

## FRtspClient::HandleRunError

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.cpp, строка 1023 · function

```
int32 FRtspClient::HandleRunError()
```

AST · строки 1023–1028

```
1025 Вызывает TeardownConnection()
1026 Вызывает SetState(ERtspClientState::Error)
1027 Возвращает 1
```

<a id="sym-470217"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 47 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnRtspClientStateChanged,ERtspClientState,ERtspClientState)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRtspClientStateChanged,ERtspClientState,ERtspClientState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-470218"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 48 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSdpSessionReceived,const FSdpSession &)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSdpSessionReceived,const FSdpSession &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-470219"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 51 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRtpPacketReceived,FRtpPacket)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRtpPacketReceived,FRtpPacket). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-470220"></a>

## FRtspClient::Initialize

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 73 · prototype

```
bool FRtspClient::Initialize(const FRtspClientConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-0471.md#sym-470186)

<a id="sym-470221"></a>

## FRtspClient::Disconnect

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 74 · prototype

```
void FRtspClient::Disconnect()
```

[Разбор связанной реализации](symbols-0471.md#sym-470187)

<a id="sym-470222"></a>

## FRtspClient::Init

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 82 · prototype

```
bool FRtspClient::Init()
```

[Разбор связанной реализации](symbols-0471.md#sym-470190)

<a id="sym-470223"></a>

## FRtspClient::Run

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 83 · prototype

```
uint32 FRtspClient::Run()
```

[Разбор связанной реализации](symbols-0471.md#sym-470191)

<a id="sym-470224"></a>

## FRtspClient::Stop

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 84 · prototype

```
void FRtspClient::Stop()
```

[Разбор связанной реализации](symbols-0471.md#sym-470192)

<a id="sym-470225"></a>

## FRtspClient::StateToString

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 86 · prototype

```
const TCHAR * FRtspClient::StateToString(const ERtspClientState InState)
```

[Разбор связанной реализации](symbols-0471.md#sym-470193)

<a id="sym-470226"></a>

## FRtspClient::GetState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 88 · prototype

```
ERtspClientState FRtspClient::GetState() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470189)

<a id="sym-470227"></a>

## FRtspClient::SetState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 89 · prototype

```
void FRtspClient::SetState(ERtspClientState InNewState)
```

[Разбор связанной реализации](symbols-0471.md#sym-470194)

<a id="sym-470228"></a>

## FRtspClient::ProcessState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 91 · prototype

```
void FRtspClient::ProcessState()
```

[Разбор связанной реализации](symbols-0471.md#sym-470196)

<a id="sym-470229"></a>

## FRtspClient::ProcessIncomingData

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 92 · prototype

```
bool FRtspClient::ProcessIncomingData()
```

[Разбор связанной реализации](symbols-0471.md#sym-470197)

<a id="sym-470230"></a>

## FRtspClient::ProcessInterleavedPacket

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 93 · prototype

```
void FRtspClient::ProcessInterleavedPacket()
```

[Разбор связанной реализации](symbols-0471.md#sym-470198)

<a id="sym-470231"></a>

## FRtspClient::ProcessRtspMessage

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 94 · prototype

```
bool FRtspClient::ProcessRtspMessage()
```

[Разбор связанной реализации](symbols-0471.md#sym-470199)

<a id="sym-470232"></a>

## FRtspClient::HandleResponse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 96 · prototype

```
bool FRtspClient::HandleResponse(const FRtspMessage & InMessage)
```

[Разбор связанной реализации](symbols-0471.md#sym-470200)

<a id="sym-470233"></a>

## FRtspClient::HandleRequest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 97 · prototype

```
bool FRtspClient::HandleRequest(const FRtspMessage & InRequest)
```

[Разбор связанной реализации](symbols-0471.md#sym-470205)

<a id="sym-470234"></a>

## FRtspClient::HandleOptionsResponse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 99 · prototype

```
bool FRtspClient::HandleOptionsResponse(const int32 InStatusCodeValue,const bool bInSuccess,const FRtspMessage & InOriginalRequest)
```

[Разбор связанной реализации](symbols-0471.md#sym-470201)

<a id="sym-470235"></a>

## FRtspClient::HandleDescribeResponse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 100 · prototype

```
bool FRtspClient::HandleDescribeResponse(const bool bInSuccess,const FRtspMessage & InResponse,const FRtspMessage & InOriginalRequest)
```

[Разбор связанной реализации](symbols-0471.md#sym-470202)

<a id="sym-470236"></a>

## FRtspClient::HandleSetupResponse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 101 · prototype

```
bool FRtspClient::HandleSetupResponse(const bool bInSuccess,const FRtspMessage & InResponse)
```

[Разбор связанной реализации](symbols-0471.md#sym-470204)

<a id="sym-470237"></a>

## FRtspClient::InitializeJitterBuffer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 103 · prototype

```
bool FRtspClient::InitializeJitterBuffer(const uint32 InClockRate)
```

[Разбор связанной реализации](symbols-0471.md#sym-470188)

<a id="sym-470238"></a>

## FRtspClient::SendOptions

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 105 · prototype

```
bool FRtspClient::SendOptions()
```

[Разбор связанной реализации](symbols-0471.md#sym-470206)

<a id="sym-470239"></a>

## FRtspClient::SendDescribe

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 106 · prototype

```
bool FRtspClient::SendDescribe()
```

[Разбор связанной реализации](symbols-0471.md#sym-470207)

<a id="sym-470240"></a>

## FRtspClient::SendSetup

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 107 · prototype

```
bool FRtspClient::SendSetup(const FString & InControlUrl,const int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0471.md#sym-470208)

<a id="sym-470241"></a>

## FRtspClient::SendPlay

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 108 · prototype

```
bool FRtspClient::SendPlay()
```

[Разбор связанной реализации](symbols-0471.md#sym-470209)

<a id="sym-470242"></a>

## FRtspClient::SendTeardown

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 109 · prototype

```
bool FRtspClient::SendTeardown()
```

[Разбор связанной реализации](symbols-0471.md#sym-470210)

<a id="sym-470243"></a>

## FRtspClient::SendKeepAlive

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 110 · prototype

```
bool FRtspClient::SendKeepAlive()
```

[Разбор связанной реализации](symbols-0471.md#sym-470211)

<a id="sym-470244"></a>

## FRtspClient::SendMessage

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 112 · prototype

```
bool FRtspClient::SendMessage(const FRtspMessage & InMessage)
```

[Разбор связанной реализации](symbols-0471.md#sym-470212)

<a id="sym-470245"></a>

## FRtspClient::SendRequest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 113 · prototype

```
bool FRtspClient::SendRequest(const FRtspMessage & InRequest)
```

[Разбор связанной реализации](symbols-0471.md#sym-470213)

<a id="sym-470246"></a>

## FRtspClient::ParseUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 115 · prototype

```
bool FRtspClient::ParseUrl(const FString & InUrl,FString & OutHost,int32 & OutPort,FString & OutPath)
```

[Разбор связанной реализации](symbols-0471.md#sym-470214)

<a id="sym-470247"></a>

## FRtspClient::TeardownConnection

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 117 · prototype

```
void FRtspClient::TeardownConnection()
```

[Разбор связанной реализации](symbols-0471.md#sym-470215)

<a id="sym-470248"></a>

## FRtspClient::HandleRunError

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspClient.h, строка 118 · prototype

```
int32 FRtspClient::HandleRunError()
```

[Разбор связанной реализации](symbols-0471.md#sym-470216)

<a id="sym-470249"></a>

## FRtspMessage::Request

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 9 · function

```
FRtspMessage FRtspMessage::Request(const ERtspRequestMethod InMethod,const FString & InUrl,const int32 InCommandId)
```

AST · строки 9–17

```
11 Объявляет — FRtspMessage Request;
12 Вызывает Request.SetMessageType(ERtspMessageType::Request)
13 Вызывает Request.SetRequestMethod(InMethod)
14 Вызывает Request.SetRequestUrl(InUrl)
15 Вызывает Request.SetCommandId(InCommandId)
16 Возвращает Request
```

<a id="sym-470250"></a>

## FRtspMessage::Response

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 19 · function

```
FRtspMessage FRtspMessage::Response(const int32 InStatusCode,const FString & InReason,int32 InCommandId)
```

AST · строки 19–27

```
21 Объявляет — FRtspMessage Response;
22 Вызывает Response.SetMessageType(ERtspMessageType::Response)
23 Вызывает Response.SetResponseStatusCode(InStatusCode)
24 Вызывает Response.SetResponseReason(InReason)
25 Вызывает Response.SetCommandId(InCommandId)
26 Возвращает Response
```

<a id="sym-470251"></a>

## FRtspMessage::Parse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 29 · function

```
ERtspMessageParseResult FRtspMessage::Parse(TArrayView<const uint8> InBuffer,FRtspMessage & OutMessage,int32 & OutBytesConsumed)
```

AST · строки 29–105

```
31 Записывает в OutMessage значение FRtspMessage()
32 Записывает в OutBytesConsumed значение 0
34 Если (InBuffer.Num() < 4)
36   Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "RTSP message parsing attempted with a buffer containing less than 4 bytes")
37   Возвращает ERtspMessageParseResult::Incomplete
41 Объявляет — int32 HeadersEndIndex = INDEX_NONE;
42 Объявляет — constexpr int32 HeadersEndPatternLength = 4;
43 Объявляет — constexpr uint8 HeadersEndPattern[] = {'\r', '\n', '\r', '\n'};
44 Объявляет — const int32 LastSearchIndex = InBuffer.Num() - HeadersEndPatternLength;
45 Цикл — for (int32 i = 0; i <= LastSearchIndex; ++i)
47   Если (FMemory::Memcmp(InBuffer.GetData() + i, HeadersEndPattern, HeadersEndPatternLength) == 0)
49     Записывает в HeadersEndIndex значение i
50     Выходит из ближайшего цикла или switch — break;
54 Если (HeadersEndIndex == INDEX_NONE)
56   Вызывает UE_LOGF(LogRtspMedia, VeryVerbose, "RTSP message parsing didn't find the header end pattern.")
57   Возвращает ERtspMessageParseResult::Incomplete
60 Объявляет — const auto HeadersStringConversion = StringCast<TCHAR>(reinterpret_cast<const UTF8CHAR*>(InBuffer.GetData()), HeadersEndIndex);
61 Объявляет — const FString HeadersString(HeadersStringConversion.Length(), HeadersStringConversion.Get());
63 Объявляет — TArray<FString> HeaderLines;
64 Вызывает HeadersString.ParseIntoArrayLines(HeaderLines)
66 Если (HeaderLines.IsEmpty())
68   Вызывает UE_LOGF(LogRtspMedia, Error, "RTSP message header contains zero lines")
69   Возвращает ERtspMessageParseResult::Error
72 Если (!ParseStartLine(HeaderLines[0], OutMessage))
74   Вызывает UE_LOGF(LogRtspMedia, Error, "RTSP message start line parsing failed")
75   Возвращает ERtspMessageParseResult::Error
78 Цикл — for (int32 i = 1; i < HeaderLines.Num(); ++i)
80   Вызывает ParseHeaderLine(HeaderLines[i], OutMessage)
83 Объявляет — const int32 BodyStartIndex = HeadersEndIndex + HeadersEndPatternLength;
84 Объявляет — const int32 BodyLength = OutMessage.GetContentLength();
86 Если (BodyLength < 0)
88   Возвращает ERtspMessageParseResult::Error
91 Если (InBuffer.Num() - BodyStartIndex < BodyLength)
93   Возвращает ERtspMessageParseResult::Incomplete
97 Если (BodyLength > 0)
99   Объявляет — const auto BodyStringConversion = StringCast<TCHAR>(reinterpret_cast<const UTF8CHAR*>(InBuffer.GetData() + BodyStartIndex), BodyLength);
100   Записывает в OutMessage.Body значение FString(BodyStringConversion.Length(), BodyStringConversion.Get())
103 Записывает в OutBytesConsumed значение BodyStartIndex + BodyLength
104 Возвращает ERtspMessageParseResult::Complete
```

<a id="sym-470252"></a>

## FRtspMessage::GetMessageType

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 107 · function

```
ERtspMessageType FRtspMessage::GetMessageType() const
```

AST · строки 107–110

```
109 Возвращает MessageType
```

<a id="sym-470253"></a>

## FRtspMessage::GetCommandId

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 112 · function

```
TOptional<int32> FRtspMessage::GetCommandId() const
```

AST · строки 112–124

```
114 Объявляет — TOptional<FString> Value = GetHeaderValue(TEXT("CSeq"));
115 Если (Value.IsSet())
117   Объявляет — const FString StringCommandId = Value.GetValue();
118   Если (StringCommandId.IsNumeric())
120     Возвращает FCString::Atoi(*StringCommandId)
123 Возвращает {}
```

<a id="sym-470254"></a>

## FRtspMessage::GetRequestMethod

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 126 · function

```
TOptional<ERtspRequestMethod> FRtspMessage::GetRequestMethod() const
```

AST · строки 126–129

```
128 Возвращает RequestMethod
```

<a id="sym-470255"></a>

## FRtspMessage::GetRequestUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 131 · function

```
TOptional<FString> FRtspMessage::GetRequestUrl() const
```

AST · строки 131–134

```
133 Возвращает RequestUrl
```

<a id="sym-470256"></a>

## FRtspMessage::GetResponseStatusCode

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 136 · function

```
TOptional<int32> FRtspMessage::GetResponseStatusCode() const
```

AST · строки 136–139

```
138 Возвращает ResponseStatusCode
```

<a id="sym-470257"></a>

## FRtspMessage::GetResponseReason

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 141 · function

```
TOptional<FString> FRtspMessage::GetResponseReason() const
```

AST · строки 141–144

```
143 Возвращает ResponseReason
```

<a id="sym-470258"></a>

## FRtspMessage::GetContentBaseUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 146 · function

```
TOptional<FString> FRtspMessage::GetContentBaseUrl() const
```

AST · строки 146–149

```
148 Возвращает GetHeaderValue(TEXT("Content-Base"))
```

<a id="sym-470259"></a>

## FRtspMessage::GetContentLength

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 151 · function

```
int32 FRtspMessage::GetContentLength() const
```

AST · строки 151–173

```
153 Объявляет — TOptional<FString> ContentLengthHeader = GetHeaderValue(TEXT("Content-Length"));
155 Если (ContentLengthHeader.IsSet())
157   Объявляет — const FString ContentLengthString = ContentLengthHeader.GetValue();
158   Если (!ContentLengthString.IsNumeric())
160     Вызывает UE_LOGF(LogRtspMedia, Warning, "RTSP message content length header value must be numeric. Was: %ls", *ContentLengthString)
161     Возвращает -1
163   Объявляет — const int32 ContentLength = FCString::Atoi(*ContentLengthString);
164   Если (ContentLength >= 0)
166     Возвращает ContentLength
168   Вызывает UE_LOGF(LogRtspMedia, Warning, "Invalid Content-Length value found within RTSP message header: %d", ContentLength)
169   Возвращает -1
172 Возвращает 0
```

<a id="sym-470260"></a>

## FRtspMessage::GetHeaderValue

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 175 · function

```
TOptional<FString> FRtspMessage::GetHeaderValue(const FString & InName) const
```

AST · строки 175–182

```
177 Если (const FString* Value = Headers.Find(InName))
179   Возвращает *Value
181 Возвращает {}
```

<a id="sym-470261"></a>

## FRtspMessage::GetSessionId

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 184 · function

```
TOptional<FString> FRtspMessage::GetSessionId() const
```

AST · строки 184–207

```
186 Объявляет — TOptional<FString> SessionHeader = GetHeaderValue(TEXT("Session"));
187 Если (!SessionHeader.IsSet())
189   Возвращает {}
193 Объявляет — const int32 SemicolonIndex = SessionHeader->Find(TEXT(";"));
194 Объявляет — FString SessionIdString;
195 Если (SemicolonIndex != INDEX_NONE)
197   Записывает в SessionIdString значение SessionHeader->Left(SemicolonIndex).TrimStartAndEnd()
201 Иначе
203   Записывает в SessionIdString значение SessionHeader.GetValue()
206 Возвращает SessionIdString.TrimStartAndEnd()
```

<a id="sym-470262"></a>

## FRtspMessage::GetSessionTimeout

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 209 · function

```
TOptional<int32> FRtspMessage::GetSessionTimeout() const
```

AST · строки 209–244

```
211 Объявляет — TOptional<FString> SessionHeader = GetHeaderValue(TEXT("Session"));
212 Если (!SessionHeader.IsSet())
214   Возвращает {}
217 Объявляет — const FString TimeoutPrefix = TEXT("timeout=");
218 Объявляет — const int32 TimeoutIndex = SessionHeader->Find(TimeoutPrefix);
219 Если (TimeoutIndex == INDEX_NONE)
221   Возвращает {}
224 Объявляет — const FString TimeoutInclusiveSuffix = SessionHeader->Mid(TimeoutIndex + TimeoutPrefix.Len());
225 Объявляет — const int32 PostTimeoutSemiColonIndex = TimeoutInclusiveSuffix.Find(TEXT(";"));
227 Объявляет — FString TimeoutString;
228 Если (PostTimeoutSemiColonIndex != INDEX_NONE)
230   Записывает в TimeoutString значение TimeoutInclusiveSuffix.Left(PostTimeoutSemiColonIndex)
232 Иначе
235   Записывает в TimeoutString значение TimeoutInclusiveSuffix
238 Если (TimeoutString.IsNumeric())
240   Возвращает FCString::Atoi(*TimeoutString)
243 Возвращает {}
```

<a id="sym-470263"></a>

## FRtspMessage::GetBody

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 246 · function

```
const FString & FRtspMessage::GetBody() const
```

Границы Ctags · строки 246–249

```
248 Возвращает Body
```

<a id="sym-470264"></a>

## FRtspMessage::SetMessageType

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 251 · function

```
void FRtspMessage::SetMessageType(const ERtspMessageType InMessageType)
```

Выполняет присваивание MessageType из InMessageType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–254

```
253 Записывает в MessageType значение InMessageType
```

<a id="sym-470265"></a>

## FRtspMessage::SetCommandId

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 256 · function

```
void FRtspMessage::SetCommandId(const int32 InCommandId)
```

AST · строки 256–259

```
258 Вызывает SetHeader(TEXT("CSeq"), FString::FromInt(InCommandId))
```

<a id="sym-470266"></a>

## FRtspMessage::SetHeader

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 261 · function

```
void FRtspMessage::SetHeader(const FString & InName,const FString & InValue)
```

Передаёт управление Headers.Emplace с аргументами InName, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает Headers.Emplace(InName, InValue)
```

<a id="sym-470267"></a>

## FRtspMessage::SetSession

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 266 · function

```
void FRtspMessage::SetSession(const FString & InSessionId)
```

AST · строки 266–269

```
268 Вызывает SetHeader(TEXT("Session"), InSessionId)
```

<a id="sym-470268"></a>

## FRtspMessage::SetTransport

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 271 · function

```
void FRtspMessage::SetTransport(const FRtspTransportConfiguration & InConfiguration)
```

AST · строки 271–274

```
273 Вызывает SetHeader(TEXT("Transport"), InConfiguration.BuildHeader())
```

<a id="sym-470269"></a>

## FRtspMessage::SetAccept

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 276 · function

```
void FRtspMessage::SetAccept(const FString & InMimeType)
```

AST · строки 276–279

```
278 Вызывает SetHeader(TEXT("Accept"), InMimeType)
```

<a id="sym-470270"></a>

## FRtspMessage::SetBody

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 281 · function

```
void FRtspMessage::SetBody(const FString & InBody)
```

AST · строки 281–288

```
283 Записывает в Body значение InBody
286 Объявляет — const FTCHARToUTF8 Utf8BodyString(*InBody);
287 Вызывает SetHeader(TEXT("Content-Length"), FString::FromInt(Utf8BodyString.Length()))
```

<a id="sym-470271"></a>

## FRtspMessage::SetRequestMethod

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 290 · function

```
void FRtspMessage::SetRequestMethod(const ERtspRequestMethod InMethod)
```

Выполняет присваивание RequestMethod из InMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–293

```
292 Записывает в RequestMethod значение InMethod
```

<a id="sym-470272"></a>

## FRtspMessage::SetRequestUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 295 · function

```
void FRtspMessage::SetRequestUrl(const FString & InUrl)
```

Выполняет присваивание RequestUrl из InUrl. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–298

```
297 Записывает в RequestUrl значение InUrl
```

<a id="sym-470273"></a>

## FRtspMessage::SetResponseStatusCode

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 300 · function

```
void FRtspMessage::SetResponseStatusCode(const int32 InStatusCode)
```

Выполняет присваивание ResponseStatusCode из InStatusCode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–303

```
302 Записывает в ResponseStatusCode значение InStatusCode
```

<a id="sym-470274"></a>

## FRtspMessage::SetResponseReason

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 305 · function

```
void FRtspMessage::SetResponseReason(const FString & InReason)
```

Выполняет присваивание ResponseReason из InReason. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в ResponseReason значение InReason
```

<a id="sym-470275"></a>

## FRtspMessage::ToString

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 310 · function

```
FString FRtspMessage::ToString() const
```

AST · строки 310–345

```
312 Объявляет — TArray<FString> Lines;
314 Если (MessageType == ERtspMessageType::Request && RequestMethod.IsSet() && RequestUrl.IsSet())
317   Объявляет — TArray<FString> RequestLineComponents;
318   Вызывает RequestLineComponents.Add(RequestMethodToString(RequestMethod.GetValue()))
319   Вызывает RequestLineComponents.Add(RequestUrl.GetValue())
320   Вызывает RequestLineComponents.Add(TEXT("RTSP/1.0"))
321   Вызывает Lines.Add(FString::Join(RequestLineComponents, TEXT(" ")))
323 Иначе
323   Если (MessageType == ERtspMessageType::Response && ResponseStatusCode.IsSet() && ResponseReason.IsSet())
326     Объявляет — TArray<FString> ResponseLineComponents;
327     Вызывает ResponseLineComponents.Add(TEXT("RTSP/1.0"))
328     Вызывает ResponseLineComponents.Add(FString::Printf(TEXT("%d"), ResponseStatusCode.GetValue()))
329     Вызывает ResponseLineComponents.Add(ResponseReason.GetValue())
330     Вызывает Lines.Add(FString::Join(ResponseLineComponents, TEXT(" ")))
332   Иначе
334     Возвращает FString()
338 Перебор — for (const TPair<FString, FString>& Pair : Headers)
340   Вызывает Lines.Add(FString::Printf(TEXT("%s: %s"), *Pair.Key, *Pair.Value))
344 Возвращает FString::Join(Lines, TEXT("\r\n")) + TEXT("\r\n\r\n") + Body
```

<a id="sym-470276"></a>

## FRtspMessage::RequestMethodToString

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 347 · function

```
FString FRtspMessage::RequestMethodToString(const ERtspRequestMethod InMethod)
```

AST · строки 347–366

```
349 Выбор ветви — switch (InMethod)
351   Ветка ERtspRequestMethod::Options
351     Возвращает TEXT("OPTIONS")
352   Ветка ERtspRequestMethod::Describe
352     Возвращает TEXT("DESCRIBE")
353   Ветка ERtspRequestMethod::Announce
353     Возвращает TEXT("ANNOUNCE")
354   Ветка ERtspRequestMethod::Setup
354     Возвращает TEXT("SETUP")
355   Ветка ERtspRequestMethod::Play
355     Возвращает TEXT("PLAY")
356   Ветка ERtspRequestMethod::Pause
356     Возвращает TEXT("PAUSE")
357   Ветка ERtspRequestMethod::Teardown
357     Возвращает TEXT("TEARDOWN")
358   Ветка ERtspRequestMethod::GetParameter
358     Возвращает TEXT("GET_PARAMETER")
359   Ветка ERtspRequestMethod::SetParameter
359     Возвращает TEXT("SET_PARAMETER")
360   Ветка ERtspRequestMethod::Redirect
360     Возвращает TEXT("REDIRECT")
361   Ветка ERtspRequestMethod::Record
361     Возвращает TEXT("RECORD")
362   Ветка ERtspRequestMethod::Unknown
363   Ветка default
364     Возвращает TEXT("UNKNOWN")
```

<a id="sym-470277"></a>

## FRtspMessage::StringToRequestMethod

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 368 · function

```
ERtspRequestMethod FRtspMessage::StringToRequestMethod(const FString & InString)
```

AST · строки 368–382

```
370 Если (InString == TEXT("OPTIONS"))
370   Возвращает ERtspRequestMethod::Options
371 Если (InString == TEXT("DESCRIBE"))
371   Возвращает ERtspRequestMethod::Describe
372 Если (InString == TEXT("ANNOUNCE"))
372   Возвращает ERtspRequestMethod::Announce
373 Если (InString == TEXT("SETUP"))
373   Возвращает ERtspRequestMethod::Setup
374 Если (InString == TEXT("PLAY"))
374   Возвращает ERtspRequestMethod::Play
375 Если (InString == TEXT("PAUSE"))
375   Возвращает ERtspRequestMethod::Pause
376 Если (InString == TEXT("TEARDOWN"))
376   Возвращает ERtspRequestMethod::Teardown
377 Если (InString == TEXT("GET_PARAMETER"))
377   Возвращает ERtspRequestMethod::GetParameter
378 Если (InString == TEXT("SET_PARAMETER"))
378   Возвращает ERtspRequestMethod::SetParameter
379 Если (InString == TEXT("REDIRECT"))
379   Возвращает ERtspRequestMethod::Redirect
380 Если (InString == TEXT("RECORD"))
380   Возвращает ERtspRequestMethod::Record
381 Возвращает ERtspRequestMethod::Unknown
```

<a id="sym-470278"></a>

## FRtspMessage::ParseStartLine

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 384 · function

```
bool FRtspMessage::ParseStartLine(const FString & InLine,FRtspMessage & OutMessage)
```

AST · строки 384–434

```
389 Если (InLine.StartsWith(TEXT("RTSP/")))
391   Записывает в OutMessage.MessageType значение ERtspMessageType::Response
393   Объявляет — const int32 FirstSpaceIndex = InLine.Find(TEXT(" "));
394   Если (FirstSpaceIndex == INDEX_NONE)
396     Вызывает UE_LOGF(LogRtspMedia, Warning, "Malformed RTSP response start line, no space characters found: \"%ls\"", *InLine)
397     Возвращает false
400   Объявляет — const int32 SecondSpaceIndex = InLine.Find(TEXT(" "), ESearchCase::IgnoreCase, ESearchDir::FromStart, FirstSpaceIndex + 1);
401   Если (SecondSpaceIndex == INDEX_NONE)
403     Вызывает UE_LOGF(LogRtspMedia, Warning, "Malformed RTSP response start line, second space character not found: \"%ls\"", *InLine)
404     Возвращает false
407   Объявляет — const FString StatusCodeString = InLine.Mid(FirstSpaceIndex + 1, SecondSpaceIndex - FirstSpaceIndex - 1);
408   Записывает в OutMessage.ResponseStatusCode значение FCString::Atoi(*StatusCodeString)
410   Записывает в OutMessage.ResponseReason значение InLine.Mid(SecondSpaceIndex + 1)
416 Иначе
418   Записывает в OutMessage.MessageType значение ERtspMessageType::Request
420   Объявляет — TArray<FString> RequestStatusLineComponents;
421   Вызывает InLine.ParseIntoArray(RequestStatusLineComponents, TEXT(" "))
423   Если (RequestStatusLineComponents.Num() != 3)
425     Вызывает UE_LOGF(LogRtspMedia, Warning, "Expected 3 components in RTSP request status line \"%ls\" but found %d.", *InLine, RequestStatusLineComponents.Num())
426     Возвращает false
429   Записывает в OutMessage.RequestMethod значение StringToRequestMethod(RequestStatusLineComponents[0])
430   Записывает в OutMessage.RequestUrl значение RequestStatusLineComponents[1]
433 Возвращает true
```

<a id="sym-470279"></a>

## FRtspMessage::ParseHeaderLine

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.cpp, строка 436 · function

```
void FRtspMessage::ParseHeaderLine(const FString & Line,FRtspMessage & OutMessage)
```

AST · строки 436–448

```
440 Объявляет — const int32 ColonIndex = Line.Find(TEXT(":"));
441 Если (ColonIndex != INDEX_NONE)
444   Объявляет — const FString HeaderName = Line.Left(ColonIndex).TrimStartAndEnd();
445   Объявляет — const FString HeaderValue = Line.Mid(ColonIndex + 1).TrimStartAndEnd();
446   Вызывает OutMessage.SetHeader(HeaderName, HeaderValue)
```

<a id="sym-470280"></a>

## FCaseInsensitiveMapKeyMatch::Matches

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 15 · function

```
bool FCaseInsensitiveMapKeyMatch::Matches(const FString & InA,const FString & InB)
```

Возвращает результат InA.Equals с аргументами InB, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает InA.Equals(InB, ESearchCase::IgnoreCase)
```

<a id="sym-470281"></a>

## FCaseInsensitiveMapKeyMatch::GetKeyHash

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 20 · function

```
uint32 FCaseInsensitiveMapKeyMatch::GetKeyHash(const FString & InKey)
```

AST · строки 20–23

```
22 Возвращает GetTypeHash(InKey.ToLower())
```

<a id="sym-470282"></a>

## FRtspMessage::Request

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 59 · prototype

```
FRtspMessage FRtspMessage::Request(const ERtspRequestMethod InMethod,const FString & InUrl,const int32 InCommandId)
```

[Разбор связанной реализации](symbols-0471.md#sym-470249)

<a id="sym-470283"></a>

## FRtspMessage::Response

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 60 · prototype

```
FRtspMessage FRtspMessage::Response(const int32 InStatusCode,const FString & InReason,const int32 InCommandId)
```

[Разбор связанной реализации](symbols-0471.md#sym-470250)

<a id="sym-470284"></a>

## FRtspMessage::Parse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 61 · prototype

```
ERtspMessageParseResult FRtspMessage::Parse(TArrayView<const uint8> InData,FRtspMessage & OutMessage,int32 & OutBytesConsumed)
```

[Разбор связанной реализации](symbols-0471.md#sym-470251)

<a id="sym-470285"></a>

## FRtspMessage::RequestMethodToString

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 63 · prototype

```
FString FRtspMessage::RequestMethodToString(const ERtspRequestMethod InMethod)
```

[Разбор связанной реализации](symbols-0471.md#sym-470276)

<a id="sym-470286"></a>

## FRtspMessage::StringToRequestMethod

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 64 · prototype

```
ERtspRequestMethod FRtspMessage::StringToRequestMethod(const FString & InString)
```

[Разбор связанной реализации](symbols-0471.md#sym-470277)

<a id="sym-470287"></a>

## FRtspMessage::GetMessageType

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 66 · prototype

```
ERtspMessageType FRtspMessage::GetMessageType() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470252)

<a id="sym-470288"></a>

## FRtspMessage::GetCommandId

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 68 · prototype

```
TOptional<int32> FRtspMessage::GetCommandId() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470253)

<a id="sym-470289"></a>

## FRtspMessage::GetRequestMethod

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 70 · prototype

```
TOptional<ERtspRequestMethod> FRtspMessage::GetRequestMethod() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470254)

<a id="sym-470290"></a>

## FRtspMessage::GetRequestUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 71 · prototype

```
TOptional<FString> FRtspMessage::GetRequestUrl() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470255)

<a id="sym-470291"></a>

## FRtspMessage::GetResponseStatusCode

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 72 · prototype

```
TOptional<int32> FRtspMessage::GetResponseStatusCode() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470256)

<a id="sym-470292"></a>

## FRtspMessage::GetResponseReason

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 73 · prototype

```
TOptional<FString> FRtspMessage::GetResponseReason() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470257)

<a id="sym-470293"></a>

## FRtspMessage::GetContentBaseUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 74 · prototype

```
TOptional<FString> FRtspMessage::GetContentBaseUrl() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470258)

<a id="sym-470294"></a>

## FRtspMessage::GetContentLength

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 75 · prototype

```
int32 FRtspMessage::GetContentLength() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470259)

<a id="sym-470295"></a>

## FRtspMessage::GetHeaderValue

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 76 · prototype

```
TOptional<FString> FRtspMessage::GetHeaderValue(const FString & InName) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470260)

<a id="sym-470296"></a>

## FRtspMessage::GetSessionId

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 77 · prototype

```
TOptional<FString> FRtspMessage::GetSessionId() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470261)

<a id="sym-470297"></a>

## FRtspMessage::GetSessionTimeout

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 78 · prototype

```
TOptional<int32> FRtspMessage::GetSessionTimeout() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470262)

<a id="sym-470298"></a>

## FRtspMessage::GetBody

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 79 · prototype

```
const FString & FRtspMessage::GetBody() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470263)

<a id="sym-470299"></a>

## FRtspMessage::SetMessageType

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 81 · prototype

```
void FRtspMessage::SetMessageType(const ERtspMessageType InMessageType)
```

[Разбор связанной реализации](symbols-0471.md#sym-470264)

<a id="sym-470300"></a>

## FRtspMessage::SetCommandId

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 82 · prototype

```
void FRtspMessage::SetCommandId(const int32 InCommandId)
```

[Разбор связанной реализации](symbols-0471.md#sym-470265)

<a id="sym-470301"></a>

## FRtspMessage::SetHeader

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 83 · prototype

```
void FRtspMessage::SetHeader(const FString & InName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0471.md#sym-470266)

<a id="sym-470302"></a>

## FRtspMessage::SetSession

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 84 · prototype

```
void FRtspMessage::SetSession(const FString & InSessionId)
```

[Разбор связанной реализации](symbols-0471.md#sym-470267)

<a id="sym-470303"></a>

## FRtspMessage::SetTransport

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 85 · prototype

```
void FRtspMessage::SetTransport(const FRtspTransportConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-0471.md#sym-470268)

<a id="sym-470304"></a>

## FRtspMessage::SetAccept

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 86 · prototype

```
void FRtspMessage::SetAccept(const FString & InMimeType)
```

[Разбор связанной реализации](symbols-0471.md#sym-470269)

<a id="sym-470305"></a>

## FRtspMessage::SetBody

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 87 · prototype

```
void FRtspMessage::SetBody(const FString & InBody)
```

[Разбор связанной реализации](symbols-0471.md#sym-470270)

<a id="sym-470306"></a>

## FRtspMessage::SetRequestMethod

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 89 · prototype

```
void FRtspMessage::SetRequestMethod(const ERtspRequestMethod InMethod)
```

[Разбор связанной реализации](symbols-0471.md#sym-470271)

<a id="sym-470307"></a>

## FRtspMessage::SetRequestUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 90 · prototype

```
void FRtspMessage::SetRequestUrl(const FString & InUrl)
```

[Разбор связанной реализации](symbols-0471.md#sym-470272)

<a id="sym-470308"></a>

## FRtspMessage::SetResponseStatusCode

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 91 · prototype

```
void FRtspMessage::SetResponseStatusCode(const int32 InStatusCode)
```

[Разбор связанной реализации](symbols-0471.md#sym-470273)

<a id="sym-470309"></a>

## FRtspMessage::SetResponseReason

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 92 · prototype

```
void FRtspMessage::SetResponseReason(const FString & InReason)
```

[Разбор связанной реализации](symbols-0471.md#sym-470274)

<a id="sym-470310"></a>

## FRtspMessage::ToString

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 94 · prototype

```
FString FRtspMessage::ToString() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470275)

<a id="sym-470311"></a>

## FRtspMessage::ParseStartLine

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 97 · prototype

```
bool FRtspMessage::ParseStartLine(const FString & InLine,FRtspMessage & OutMessage)
```

[Разбор связанной реализации](symbols-0471.md#sym-470278)

<a id="sym-470312"></a>

## FRtspMessage::ParseHeaderLine

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspMessage.h, строка 98 · prototype

```
void FRtspMessage::ParseHeaderLine(const FString & InLine,FRtspMessage & OutMessage)
```

[Разбор связанной реализации](symbols-0471.md#sym-470279)

<a id="sym-470313"></a>

## FRtspRequestTracker::AddPendingRequest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspRequestTracker.cpp, строка 7 · function

```
void FRtspRequestTracker::AddPendingRequest(int32 InCommandId,const FRtspPendingRequest & InRequest)
```

Передаёт управление PendingRequests.Emplace с аргументами InCommandId, InRequest. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает PendingRequests.Emplace(InCommandId, InRequest)
```

<a id="sym-470314"></a>

## FRtspRequestTracker::HasPendingRequests

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspRequestTracker.cpp, строка 12 · function

```
bool FRtspRequestTracker::HasPendingRequests() const
```

AST · строки 12–15

```
14 Возвращает !PendingRequests.IsEmpty()
```

<a id="sym-470315"></a>

## FRtspRequestTracker::TakePendingRequest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspRequestTracker.cpp, строка 17 · function

```
bool FRtspRequestTracker::TakePendingRequest(const int32 CommandId,FRtspPendingRequest & OutRequest)
```

Возвращает результат PendingRequests.RemoveAndCopyValue с аргументами CommandId, OutRequest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает PendingRequests.RemoveAndCopyValue(CommandId, OutRequest)
```

<a id="sym-470316"></a>

## FRtspRequestTracker::GetExpiredRequests

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspRequestTracker.cpp, строка 22 · function

```
TArray<FRtspPendingRequest> FRtspRequestTracker::GetExpiredRequests(const double TimeoutSeconds)
```

AST · строки 22–38

```
24 Объявляет — const double Now = FPlatformTime::Seconds();
25 Объявляет — TArray<FRtspPendingRequest> ExpiredRequests;
26 Объявляет — auto Iterator = PendingRequests.CreateIterator();
27 Цикл с условием — while (Iterator)
29   Объявляет — FRtspPendingRequest& PendingRequest = Iterator.Value();
30   Если (Now - PendingRequest.SentTimestamp > TimeoutSeconds)
32     Вызывает ExpiredRequests.Emplace(MoveTemp(PendingRequest))
33     Вызывает Iterator.RemoveCurrent()
35   Операция — ++Iterator
37 Возвращает ExpiredRequests
```

<a id="sym-470317"></a>

## FRtspRequestTracker::Clear

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspRequestTracker.cpp, строка 40 · function

```
void FRtspRequestTracker::Clear()
```

Передаёт управление PendingRequests.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает PendingRequests.Empty()
```

<a id="sym-470318"></a>

## FRtspRequestTracker::AddPendingRequest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspRequestTracker.h, строка 18 · prototype

```
void FRtspRequestTracker::AddPendingRequest(int32 InCommandId,const FRtspPendingRequest & InRequest)
```

[Разбор связанной реализации](symbols-0471.md#sym-470313)

<a id="sym-470319"></a>

## FRtspRequestTracker::HasPendingRequests

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspRequestTracker.h, строка 19 · prototype

```
bool FRtspRequestTracker::HasPendingRequests() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470314)

<a id="sym-470320"></a>

## FRtspRequestTracker::TakePendingRequest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspRequestTracker.h, строка 20 · prototype

```
bool FRtspRequestTracker::TakePendingRequest(const int32 CommandId,FRtspPendingRequest & OutRequest)
```

[Разбор связанной реализации](symbols-0471.md#sym-470315)

<a id="sym-470321"></a>

## FRtspRequestTracker::GetExpiredRequests

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspRequestTracker.h, строка 21 · prototype

```
TArray<FRtspPendingRequest> FRtspRequestTracker::GetExpiredRequests(const double TimeoutSeconds)
```

[Разбор связанной реализации](symbols-0471.md#sym-470316)

<a id="sym-470322"></a>

## FRtspRequestTracker::Clear

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspRequestTracker.h, строка 22 · prototype

```
void FRtspRequestTracker::Clear()
```

[Разбор связанной реализации](symbols-0471.md#sym-470317)

<a id="sym-470323"></a>

## FRtspTransportConfiguration::TcpInterleaved

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspTransportConfiguration.cpp, строка 5 · function

```
FRtspTransportConfiguration FRtspTransportConfiguration::TcpInterleaved(int32 InRtpChannel,int32 InRtcpChannel)
```

AST · строки 5–12

```
7 Объявляет — FRtspTransportConfiguration Configuration;
8 Записывает в Configuration.Protocol значение TransportProtocol::TCP
9 Записывает в Configuration.TcpInterleavedRtpChannel значение InRtpChannel
10 Записывает в Configuration.TcpInterleavedRtcpChannel значение InRtcpChannel
11 Возвращает Configuration
```

<a id="sym-470324"></a>

## FRtspTransportConfiguration::Udp

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspTransportConfiguration.cpp, строка 14 · function

```
FRtspTransportConfiguration FRtspTransportConfiguration::Udp(int32 InClientRtpPort,int32 InClientRtcpPort)
```

AST · строки 14–21

```
16 Объявляет — FRtspTransportConfiguration Configuration;
17 Записывает в Configuration.Protocol значение TransportProtocol::UDP
18 Записывает в Configuration.UdpClientRtpPort значение InClientRtpPort
19 Записывает в Configuration.UdpClientRtcpPort значение InClientRtcpPort
20 Возвращает Configuration
```

<a id="sym-470325"></a>

## FRtspTransportConfiguration::BuildHeader

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspTransportConfiguration.cpp, строка 23 · function

```
FString FRtspTransportConfiguration::BuildHeader() const
```

AST · строки 23–50

```
25 Объявляет — TArray<FString> StackComponents;
26 Вызывает StackComponents.Add(TEXT("RTP"))
27 Вызывает StackComponents.Add(TEXT("AVP"))
29 Объявляет — FString ParameterKey;
30 Объявляет — FString ParameterValue;
32 Если (Protocol == TransportProtocol::TCP)
34   Вызывает StackComponents.Add(TEXT("TCP"))
35   Записывает в ParameterKey значение TEXT("interleaved")
36   Записывает в ParameterValue значение FString::Printf(TEXT("%d-%d"), TcpInterleavedRtpChannel, TcpInterleavedRtcpChannel)
38 Иначе
38   Если (Protocol == TransportProtocol::UDP)
40     Записывает в ParameterKey значение TEXT("client_port")
41     Записывает в ParameterValue значение FString::Printf(TEXT("%d-%d"), UdpClientRtpPort, UdpClientRtcpPort)
44 Объявляет — TArray<FString> Components;
45 Вызывает Components.Add(FString::Join(StackComponents, TEXT("/")))
46 Вызывает Components.Add(TEXT("unicast"))
47 Вызывает Components.Add(ParameterKey + TEXT("=") + ParameterValue)
49 Возвращает FString::Join(Components, TEXT(";"))
```

<a id="sym-470326"></a>

## FRtspTransportConfiguration::TcpInterleaved

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspTransportConfiguration.h, строка 23 · prototype

```
FRtspTransportConfiguration FRtspTransportConfiguration::TcpInterleaved(int32 InRtpChannel,int32 InRtcpChannel)
```

[Разбор связанной реализации](symbols-0471.md#sym-470323)

<a id="sym-470327"></a>

## FRtspTransportConfiguration::Udp

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspTransportConfiguration.h, строка 24 · prototype

```
FRtspTransportConfiguration FRtspTransportConfiguration::Udp(int32 InClientRtpPort,int32 InClientRtcpPort)
```

[Разбор связанной реализации](symbols-0471.md#sym-470324)

<a id="sym-470328"></a>

## FRtspTransportConfiguration::BuildHeader

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RTSP/RtspTransportConfiguration.h, строка 26 · prototype

```
FString FRtspTransportConfiguration::BuildHeader() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470325)

<a id="sym-470329"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaConstants.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRtspMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-470330"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogRtspMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-470331"></a>

## FRtspMediaModule::StartupModule

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 21 · prototype

```
void FRtspMediaModule::StartupModule()
```

[Разбор связанной реализации](symbols-0471.md#sym-470341)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-470332"></a>

## FRtspMediaModule::ShutdownModule

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 22 · prototype

```
void FRtspMediaModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0471.md#sym-470342)

<a id="sym-470333"></a>

## FRtspMediaModule::CanPlayUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 25 · prototype

```
bool FRtspMediaModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470343)

Комментарий исходника

```
~ Begin IMediaPlayerFactory
```

<a id="sym-470334"></a>

## FRtspMediaModule::GetPlayabilityConfidenceScore

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 26 · prototype

```
int32 FRtspMediaModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470344)

<a id="sym-470335"></a>

## FRtspMediaModule::CreatePlayer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 27 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FRtspMediaModule::CreatePlayer(IMediaEventSink & InEventSink)
```

[Разбор связанной реализации](symbols-0471.md#sym-470345)

<a id="sym-470336"></a>

## FRtspMediaModule::GetDisplayName

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 28 · prototype

```
FText FRtspMediaModule::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470346)

<a id="sym-470337"></a>

## FRtspMediaModule::GetPlayerName

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 29 · prototype

```
FName FRtspMediaModule::GetPlayerName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470347)

<a id="sym-470338"></a>

## FRtspMediaModule::GetPlayerPluginGUID

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 30 · prototype

```
FGuid FRtspMediaModule::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470348)

<a id="sym-470339"></a>

## FRtspMediaModule::GetSupportedPlatforms

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 31 · prototype

```
const TArray<FString> & FRtspMediaModule::GetSupportedPlatforms() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470349)

<a id="sym-470340"></a>

## FRtspMediaModule::SupportsFeature

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 32 · prototype

```
bool FRtspMediaModule::SupportsFeature(EMediaFeature Feature) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470350)

<a id="sym-470341"></a>

## FRtspMediaModule::StartupModule

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 40 · function

```
void FRtspMediaModule::StartupModule()
```

AST · строки 40–52

```
43 Вызывает SupportedPlatforms.Add(TEXT("Windows"))
44 Вызывает SupportedPlatforms.Add(TEXT("Mac"))
45 Вызывает SupportedPlatforms.Add(TEXT("Linux"))
48 Если (IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media"))
50   Вызывает MediaModule->RegisterPlayerFactory(*this)
```

<a id="sym-470342"></a>

## FRtspMediaModule::ShutdownModule

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 54 · function

```
void FRtspMediaModule::ShutdownModule()
```

AST · строки 54–61

```
57 Если (IMediaModule* MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media"))
59   Вызывает MediaModule->UnregisterPlayerFactory(*this)
```

<a id="sym-470343"></a>

## FRtspMediaModule::CanPlayUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 63 · function

```
bool FRtspMediaModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 63–66

```
65 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0
```

<a id="sym-470344"></a>

## FRtspMediaModule::GetPlayabilityConfidenceScore

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 68 · function

```
int32 FRtspMediaModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 68–102

```
70 Объявляет — FString Scheme;
71 Объявляет — FString Location;
74 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
76   Если (OutErrors != nullptr)
78     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
81   Возвращает 0
84 Если (!Scheme.Equals(TEXT("rtsp"), ESearchCase::IgnoreCase))
86   Если (OutErrors != nullptr)
88     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
91   Возвращает 0
101 Возвращает 70
```

<a id="sym-470345"></a>

## FRtspMediaModule::CreatePlayer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 104 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FRtspMediaModule::CreatePlayer(IMediaEventSink & InEventSink)
```

AST · строки 104–107

```
106 Возвращает MakeShared<FRtspMediaPlayer, ESPMode::ThreadSafe>(InEventSink)
```

<a id="sym-470346"></a>

## FRtspMediaModule::GetDisplayName

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 109 · function

```
FText FRtspMediaModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "RTSP Media". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает LOCTEXT("DisplayName", "RTSP Media")
```

<a id="sym-470347"></a>

## FRtspMediaModule::GetPlayerName

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 114 · function

```
FName FRtspMediaModule::GetPlayerName() const
```

AST · строки 114–117

```
116 Возвращает RtspMedia::PlayerName
```

<a id="sym-470348"></a>

## FRtspMediaModule::GetPlayerPluginGUID

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 119 · function

```
FGuid FRtspMediaModule::GetPlayerPluginGUID() const
```

AST · строки 119–122

```
121 Возвращает RtspMedia::PlayerPluginGUID
```

<a id="sym-470349"></a>

## FRtspMediaModule::GetSupportedPlatforms

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 124 · function

```
const TArray<FString> & FRtspMediaModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 124–127

```
126 Возвращает SupportedPlatforms
```

<a id="sym-470350"></a>

## FRtspMediaModule::SupportsFeature

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaModule.cpp, строка 129 · function

```
bool FRtspMediaModule::SupportsFeature(EMediaFeature Feature) const
```

Результат определяет оператор == для левого операнда Feature и правого операнда EMediaFeature::VideoSamples.

AST · строки 129–132

```
131 Возвращает Feature == EMediaFeature::VideoSamples
```

<a id="sym-470351"></a>

## URtspMediaSource::GetUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaSource.cpp, строка 7 · function

```
FString URtspMediaSource::GetUrl() const
```

AST · строки 7–18

```
9 Объявляет — const FString TrimmedHost = Host.TrimStartAndEnd();
10 Объявляет — const FString TrimmedPath = Path.TrimStartAndEnd();
12 Объявляет — FString Url = FString::Printf(TEXT("rtsp://%s:%d"), *TrimmedHost, Port);
13 Если (!TrimmedPath.IsEmpty())
15   Обновляет Url операцией += с "/" + TrimmedPath
17 Возвращает Url
```

<a id="sym-470352"></a>

## URtspMediaSource::Validate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaSource.cpp, строка 20 · function

```
bool URtspMediaSource::Validate() const
```

AST · строки 20–34

```
22 Объявляет — const FString TrimmedHost = Host.TrimStartAndEnd();
23 Объявляет — const FString TrimmedPath = Path.TrimStartAndEnd();
25 Если (TrimmedHost.IsEmpty() || Port <= 0 || Port > TNumericLimits<uint16>::Max() || TrimmedPath.StartsWith(TEXT("/")))
30   Возвращает false
33 Возвращает true
```

<a id="sym-470353"></a>

## URtspMediaSource::GetMediaOption

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaSource.cpp, строка 36 · function

```
bool URtspMediaSource::GetMediaOption(const FName & InKey,bool InDefaultValue) const
```

AST · строки 36–54

```
38 Если (InKey == RtspMedia::Option::AutoReconnect)
40   Возвращает bAutoReconnect
43 Если (InKey == RtspMedia::Option::ProvideCpuBuffer)
45   Возвращает bProvideCpuBuffer
48 Если (InKey == RtspMedia::Option::JitterBufferAutoAdjust)
50   Возвращает bJitterBufferAutoAdjust
53 Возвращает Super::GetMediaOption(InKey, InDefaultValue)
```

<a id="sym-470354"></a>

## URtspMediaSource::GetDesiredPlayerName

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaSource.cpp, строка 56 · function

```
FName URtspMediaSource::GetDesiredPlayerName() const
```

AST · строки 56–59

```
58 Возвращает RtspMedia::PlayerName
```

<a id="sym-470355"></a>

## URtspMediaSource::GetMediaOption

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaSource.cpp, строка 61 · function

```
int64 URtspMediaSource::GetMediaOption(const FName & InKey,int64 InDefaultValue) const
```

AST · строки 61–104

```
63 Если (InKey == RtspMedia::Option::DecoderBufferSize)
65   Возвращает DecoderBufferSize
68 Если (InKey == RtspMedia::Option::DecoderPollIntervalMs)
70   Возвращает DecoderPollIntervalMs
73 Если (InKey == RtspMedia::Option::JitterBufferDepthMs)
75   Возвращает JitterBufferDepthMs
78 Если (InKey == RtspMedia::Option::MaxQueuedVideoSamples)
80   Возвращает MaxQueuedVideoSamples
83 Если (InKey == RtspMedia::Option::MaxFragmentBufferSize)
85   Возвращает MaxFragmentBufferSizeMb
88 Если (InKey == RtspMedia::Option::MaxReconnectAttempts)
90   Возвращает MaxReconnectAttempts
93 Если (InKey == RtspMedia::Option::TransportProtocol)
95   Возвращает static_cast<int64>(TransportProtocol)
98 Если (InKey == RtspMedia::Option::SocketBufferSize)
100   Возвращает static_cast<int64>(SocketBufferSizeKb)
103 Возвращает Super::GetMediaOption(InKey, InDefaultValue)
```

<a id="sym-470356"></a>

## URtspMediaSource::GetMediaOption

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaSource.cpp, строка 106 · function

```
double URtspMediaSource::GetMediaOption(const FName & InKey,double InDefaultValue) const
```

AST · строки 106–129

```
108 Если (InKey == RtspMedia::Option::JitterBufferObservationWindowSeconds)
110   Возвращает JitterBufferObservationWindowSeconds
113 Если (InKey == RtspMedia::Option::MaxReconnectDelaySeconds)
115   Возвращает MaxReconnectDelaySeconds
118 Если (InKey == RtspMedia::Option::MinReconnectDelaySeconds)
120   Возвращает MinReconnectDelaySeconds
123 Если (InKey == RtspMedia::Option::RequestTimeoutSeconds)
125   Возвращает RequestTimeoutSeconds
128 Возвращает Super::GetMediaOption(InKey, InDefaultValue)
```

<a id="sym-470357"></a>

## URtspMediaSource::HasMediaOption

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/RtspMediaSource.cpp, строка 131 · function

```
bool URtspMediaSource::HasMediaOption(const FName & InKey) const
```

AST · строки 131–153

```
133 Если (InKey == RtspMedia::Option::ProvideCpuBuffer || InKey == RtspMedia::Option::AutoReconnect || InKey == RtspMedia::Option::DecoderBufferSize || InKey == RtspMedia::Option::DecoderPollIntervalMs || InKey == RtspMedia::Option::JitterBufferAutoAdjust || InKey == RtspMedia::Option::JitterBufferDepthMs || InKey == RtspMedia::Option::JitterBufferObservationWindowSeconds || InKey == RtspMedia::Option::MaxFragmentBufferSize || InKey == RtspMedia::Option::MaxQueuedVideoSamples || InKey == RtspMedia::Option::MaxReconnectAttempts || InKey == RtspMedia::Option::MaxReconnectDelaySeconds || InKey == RtspMedia::Option::MinReconnectDelaySeconds || InKey == RtspMedia::Option::RequestTimeoutSeconds || InKey == RtspMedia::Option::SocketBufferSize || InKey == RtspMedia::Option::TransportProtocol)
149   Возвращает true
152 Возвращает Super::HasMediaOption(InKey)
```

<a id="sym-470358"></a>

## FSdpParser::Parse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.cpp, строка 10 · function

```
TUniquePtr<FSdpSession> FSdpParser::Parse(const FString & InSdpBody,const FString & InContentBaseUrl)
```

AST · строки 10–109

```
12 Если (InSdpBody.IsEmpty())
14   Вызывает UE_LOGF(LogRtspMedia, Error, "Empty SDP body")
15   Возвращает nullptr
18 Объявляет — TUniquePtr<FSdpSession> Session = MakeUnique<FSdpSession>();
19 Записывает в Session->ContentBaseUrl значение InContentBaseUrl
21 Объявляет — TArray<FString> Lines;
22 Вызывает InSdpBody.ParseIntoArrayLines(Lines)
24 Объявляет — TArray<FSdpMediaTrack> MediaTracks;
26 Цикл — for (int32 i = 0; i < Lines.Num(); ++i)
28   Объявляет — const FString& Line = Lines[i];
31   Если (Line.IsEmpty())
33     Переходит к следующей итерации — continue;
38   Если (Line.Len() < 2 || Line[1] != TEXT('='))
40     Переходит к следующей итерации — continue;
43   Объявляет — const TCHAR Type = Line[0];
44   Объявляет — FString Value = Line.Mid(2);
46   Выбор ветви — switch (Type)
49     Ветка TEXT('s')
50       Записывает в Session->SessionName значение Value
51       Выходит из ближайшего цикла или switch — break;
53     Ветка TEXT('i')
54       Записывает в Session->SessionInfo значение Value
55       Выходит из ближайшего цикла или switch — break;
57     Ветка TEXT('m')
59       Объявляет — FSdpMediaTrack MediaTrack;
60       Если (!ParseMediaLine(Value, MediaTrack))
62         Вызывает UE_LOGF(LogRtspMedia, Warning, "SDP parser encountered invalid media line '%ls'.", *Value)
63         Переходит к следующей итерации — continue;
65       Вызывает MediaTracks.Add(MoveTemp(MediaTrack))
66       Выходит из ближайшего цикла или switch — break;
68     Ветка TEXT('a')
69       Если (!MediaTracks.IsEmpty())
71         Если (!ParseAttributeLine(Value, MediaTracks.Last()))
73           Переходит к следующей итерации — continue;
76       Иначе
78         Вызывает UE_LOGF(LogRtspMedia, Verbose, "SDP parser encountered attribute line '%ls' but no media track is defined at this point.", *Value)
80       Выходит из ближайшего цикла или switch — break;
81     Ветка default
83       Выходит из ближайшего цикла или switch — break;
88 Перебор — for (FSdpMediaTrack& MediaTrack : MediaTracks)
90   Вызывает UE_LOGF(LogRtspMedia, Verbose, "Parsed SDP track: Type: %ls Codec: %ls Clock Rate: %u Control URL: %ls", *MediaTrack.MediaType, *MediaTrack.Codec, MediaTrack.ClockRate, *MediaTrack.ControlUrl)
92   Если (MediaTrack.MediaType == TEXT("video"))
94     Вызывает Session->VideoTracks.Add(MoveTemp(MediaTrack))
96   Иначе
96     Если (MediaTrack.MediaType == TEXT("audio"))
98       Вызывает Session->AudioTracks.Add(MoveTemp(MediaTrack))
106 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Parsed SDP: %d video tracks, %d audio tracks", Session->VideoTracks.Num(), Session->AudioTracks.Num())
108 Возвращает Session
```

<a id="sym-470359"></a>

## FSdpParser::ParseMediaLine

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.cpp, строка 111 · function

```
bool FSdpParser::ParseMediaLine(const FString & InMediaLine,FSdpMediaTrack & OutMediaTrack)
```

AST · строки 111–131

```
115 Объявляет — TArray<FString> Parts;
116 Вызывает InMediaLine.ParseIntoArray(Parts, TEXT(" "))
118 Если (Parts.Num() >= 4)
120   Записывает в OutMediaTrack.MediaType значение Parts[0]
121   Записывает в OutMediaTrack.Port значение FCString::Atoi(*Parts[1])
122   Записывает в OutMediaTrack.Protocol значение Parts[2]
123   Записывает в OutMediaTrack.PayloadType значение FCString::Atoi(*Parts[3])
124   Возвращает true
126 Иначе
128   Вызывает UE_LOGF(LogRtspMedia, Warning, "Ignoring malformed media line in SDP: %ls", *InMediaLine)
129   Возвращает false
```

<a id="sym-470360"></a>

## FSdpParser::ParseAttributeLine

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.cpp, строка 133 · function

```
bool FSdpParser::ParseAttributeLine(const FString & InAttributeLine,FSdpMediaTrack & InMediaTrack)
```

AST · строки 133–162

```
139 Объявляет — int32 ColonIndex;
140 Если (InAttributeLine.FindChar(TEXT(':'), ColonIndex))
142   Объявляет — const FString AttributeName = InAttributeLine.Left(ColonIndex).TrimStartAndEnd();
143   Объявляет — const FString AttributeData = InAttributeLine.Mid(ColonIndex + 1).TrimStartAndEnd();
146   Если (AttributeName == TEXT("rtpmap"))
148     Возвращает ParseRtpMap(AttributeData, InMediaTrack)
151   Иначе
151     Если (AttributeName == TEXT("fmtp"))
153       Возвращает ParseFormatParameters(AttributeData, InMediaTrack)
155     Иначе
155       Если (AttributeName == TEXT("control"))
157         Записывает в InMediaTrack.ControlUrl значение AttributeData
161 Возвращает true
```

<a id="sym-470361"></a>

## FSdpParser::ParseRtpMap

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.cpp, строка 164 · function

```
bool FSdpParser::ParseRtpMap(const FString & InRtpMap,FSdpMediaTrack & InTrack)
```

AST · строки 164–204

```
169 Объявляет — int32 SpaceIndex;
170 Если (!InRtpMap.FindChar(TEXT(' '), SpaceIndex))
172   Вызывает UE_LOGF(LogRtspMedia, Warning, "SDP track does not contain format information")
173   Возвращает false
176 Объявляет — const FString Encoding = InRtpMap.Mid(SpaceIndex + 1);
178 Объявляет — TArray<FString> EncodingParts;
179 Вызывает Encoding.ParseIntoArray(EncodingParts, TEXT("/"))
181 Если (EncodingParts.Num() >= 1)
183   Записывает в InTrack.Codec значение EncodingParts[0]
186 Если (EncodingParts.Num() >= 2)
188   Объявляет — const FString ClockRateString = EncodingParts[1];
189   Объявляет — const int32 ParsedClockRate = FCString::Atoi(*ClockRateString);
190   Если (ParsedClockRate <= 0)
192     Вызывает UE_LOGF(LogRtspMedia, Warning, "SDP parser found invalid clock rate: '%ls'", *ClockRateString)
193     Возвращает false
195   Записывает в InTrack.ClockRate значение static_cast<uint32>(ParsedClockRate)
198 Если (EncodingParts.Num() >= 3)
200   Записывает в InTrack.Channels значение FCString::Atoi(*EncodingParts[2])
203 Возвращает true
```

<a id="sym-470362"></a>

## FSdpParser::ParseFormatParameters

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.cpp, строка 206 · function

```
bool FSdpParser::ParseFormatParameters(const FString & InFormatParameters,FSdpMediaTrack & InTrack)
```

AST · строки 206–267

```
210 Объявляет — int32 SpaceIndex;
211 Если (!InFormatParameters.FindChar(TEXT(' '), SpaceIndex))
213   Возвращает false
217 Записывает в InTrack.FormatParameters значение InFormatParameters.Mid(SpaceIndex + 1)
219 Объявляет — TArray<FString> Parameters;
220 Вызывает InTrack.FormatParameters.ParseIntoArray(Parameters, TEXT(";"))
222 Перебор — for (const FString& Parameter : Parameters)
224   Объявляет — FString ParameterKey;
225   Объявляет — FString ParameterValue;
227   Если (Parameter.Split(TEXT("="), &ParameterKey, &ParameterValue))
229     Вызывает ParameterKey.TrimStartAndEndInline()
230     Вызывает ParameterValue.TrimStartAndEndInline()
233     Если (ParameterKey == TEXT("sprop-parameter-sets"))
235       Если (!ParseH264StreamPropertyParameterSets(ParameterValue, InTrack))
237         Возвращает false
246     Иначе
246       Если (ParameterKey == TEXT("packetization-mode"))
248         Записывает в InTrack.PacketizationMode значение FCString::Atoi(*ParameterValue)
251       Иначе
251         Если (ParameterKey == TEXT("config"))
253           Если (HexDecode(ParameterValue, InTrack.AudioConfig))
255             Вызывает UE_LOGF(LogRtspMedia, Verbose, "Decoded AAC config: %d bytes", InTrack.AudioConfig.Num())
257           Иначе
259             Вызывает UE_LOGF(LogRtspMedia, Warning, "Failed to decode hex AAC configuration string: %ls", *ParameterValue)
260             Возвращает false
266 Возвращает true
```

<a id="sym-470363"></a>

## FSdpParser::ParseH264StreamPropertyParameterSets

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.cpp, строка 269 · function

```
bool FSdpParser::ParseH264StreamPropertyParameterSets(const FString & InH264StreamPropertyParameterSets,FSdpMediaTrack & InTrack)
```

AST · строки 269–305

```
273 Объявляет — TArray<FString> Parts;
274 Вызывает InH264StreamPropertyParameterSets.ParseIntoArray(Parts, TEXT(","))
276 Если (Parts.Num() >= 1)
278   Объявляет — const FString SequenceParameterSetBase64String = Parts[0];
279   Если (Base64Decode(SequenceParameterSetBase64String, InTrack.SequenceParameterSet))
281     Вызывает UE_LOGF(LogRtspMedia, Verbose, "Parsed sequence parameter set: %d bytes", InTrack.SequenceParameterSet.Num())
283   Иначе
285     Вызывает UE_LOGF(LogRtspMedia, Warning, "Failed to decode sequence parameter set from base 64 encoded string: %ls", *SequenceParameterSetBase64String)
286     Возвращает false
290 Если (Parts.Num() >= 2)
292   Объявляет — const FString PictureParameterSetBase64String = Parts[1];
293   Если (Base64Decode(PictureParameterSetBase64String, InTrack.PictureParameterSet))
295     Вызывает UE_LOGF(LogRtspMedia, Verbose, "Parsed picture parameter set: %d bytes", InTrack.PictureParameterSet.Num())
297   Иначе
299     Вызывает UE_LOGF(LogRtspMedia, Warning, "Failed to decode picture parameter set from base 64 encoded string: %ls", *PictureParameterSetBase64String)
300     Возвращает false
304 Возвращает true
```

<a id="sym-470364"></a>

## FSdpParser::Base64Decode

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.cpp, строка 307 · function

```
bool FSdpParser::Base64Decode(const FString & InBase64EncodedString,TArray<uint8> & OutBuffer)
```

AST · строки 307–311

```
309 Объявляет — const FString Trimmed = InBase64EncodedString.TrimStartAndEnd();
310 Возвращает FBase64::Decode(Trimmed, OutBuffer)
```

<a id="sym-470365"></a>

## FSdpParser::HexDecode

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.cpp, строка 313 · function

```
bool FSdpParser::HexDecode(const FString & InHexEncodedString,TArray<uint8> & OutBuffer)
```

AST · строки 313–336

```
315 Объявляет — TArray<uint8> Decoded;
316 Объявляет — const FString Trimmed = InHexEncodedString.TrimStartAndEnd();
319 Если (Trimmed.Len() % 2 != 0)
321   Возвращает false
324 Цикл — for (int32 i = 0; i + 1 < Trimmed.Len(); i += 2)
326   Объявляет — FString HexString = Trimmed.Mid(i, 2);
327   Если (!FChar::IsHexDigit(HexString[0]) || !FChar::IsHexDigit(HexString[1]))
329     Возвращает false
331   Объявляет — uint8 ByteValue = static_cast<uint8>(FCString::Strtoi(*HexString, nullptr, 16));
332   Вызывает Decoded.Add(ByteValue)
334 Записывает в OutBuffer значение Decoded
335 Возвращает true
```

<a id="sym-470366"></a>

## FSdpParser::Parse

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.h, строка 13 · prototype

```
TUniquePtr<FSdpSession> FSdpParser::Parse(const FString & InSdpBody,const FString & InContentBaseUrl)
```

[Разбор связанной реализации](symbols-0471.md#sym-470358)

<a id="sym-470367"></a>

## FSdpParser::ParseMediaLine

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.h, строка 16 · prototype

```
bool FSdpParser::ParseMediaLine(const FString & InMediaLine,FSdpMediaTrack & OutMediaTrack)
```

[Разбор связанной реализации](symbols-0471.md#sym-470359)

<a id="sym-470368"></a>

## FSdpParser::ParseAttributeLine

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.h, строка 17 · prototype

```
bool FSdpParser::ParseAttributeLine(const FString & InAttributeLine,FSdpMediaTrack & InMediaTrack)
```

[Разбор связанной реализации](symbols-0471.md#sym-470360)

<a id="sym-470369"></a>

## FSdpParser::ParseRtpMap

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.h, строка 18 · prototype

```
bool FSdpParser::ParseRtpMap(const FString & InRtpMap,FSdpMediaTrack & InTrack)
```

[Разбор связанной реализации](symbols-0471.md#sym-470361)

<a id="sym-470370"></a>

## FSdpParser::ParseFormatParameters

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.h, строка 19 · prototype

```
bool FSdpParser::ParseFormatParameters(const FString & InFormatParameters,FSdpMediaTrack & InTrack)
```

[Разбор связанной реализации](symbols-0471.md#sym-470362)

<a id="sym-470371"></a>

## FSdpParser::ParseH264StreamPropertyParameterSets

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.h, строка 20 · prototype

```
bool FSdpParser::ParseH264StreamPropertyParameterSets(const FString & InH264StreamPropertyParameterSets,FSdpMediaTrack & InTrack)
```

[Разбор связанной реализации](symbols-0471.md#sym-470363)

<a id="sym-470372"></a>

## FSdpParser::Base64Decode

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.h, строка 22 · prototype

```
bool FSdpParser::Base64Decode(const FString & InBase64EncodedString,TArray<uint8> & OutBuffer)
```

[Разбор связанной реализации](symbols-0471.md#sym-470364)

<a id="sym-470373"></a>

## FSdpParser::HexDecode

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpParser.h, строка 23 · prototype

```
bool FSdpParser::HexDecode(const FString & InHexEncodedString,TArray<uint8> & OutBuffer)
```

[Разбор связанной реализации](symbols-0471.md#sym-470365)

<a id="sym-470374"></a>

## FSdpSession::HasVideo

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpSession.cpp, строка 5 · function

```
bool FSdpSession::HasVideo() const
```

AST · строки 5–8

```
7 Возвращает !VideoTracks.IsEmpty()
```

<a id="sym-470375"></a>

## FSdpSession::HasAudio

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpSession.cpp, строка 10 · function

```
bool FSdpSession::HasAudio() const
```

AST · строки 10–13

```
12 Возвращает !AudioTracks.IsEmpty()
```

<a id="sym-470376"></a>

## FSdpSession::GetFirstVideoTrack

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpSession.cpp, строка 15 · function

```
const FSdpMediaTrack * FSdpSession::GetFirstVideoTrack() const
```

AST · строки 15–18

```
17 Возвращает HasVideo() ? &VideoTracks[0] : nullptr
```

<a id="sym-470377"></a>

## FSdpSession::GetFirstAudioTrack

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpSession.cpp, строка 20 · function

```
const FSdpMediaTrack * FSdpSession::GetFirstAudioTrack() const
```

AST · строки 20–23

```
22 Возвращает HasAudio() ? &AudioTracks[0] : nullptr
```

<a id="sym-470378"></a>

## FSdpSession::ResolveControlUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpSession.cpp, строка 25 · function

```
FString FSdpSession::ResolveControlUrl(const FString & InControlUrl) const
```

AST · строки 25–84

```
29 Если (InControlUrl == TEXT("*"))
31   Возвращает ContentBaseUrl
34 Объявляет — const FString SchemeAuthorityDelimiter = TEXT("://");
37 Если (InControlUrl.Contains(SchemeAuthorityDelimiter))
39   Возвращает InControlUrl
45 Если (InControlUrl.StartsWith(TEXT("/")))
48   Объявляет — const int32 SchemeEndIndex = ContentBaseUrl.Find(SchemeAuthorityDelimiter);
49   Если (SchemeEndIndex != INDEX_NONE)
51     Объявляет — const int32 PathStart = ContentBaseUrl.Find( TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromStart, SchemeEndIndex + SchemeAuthorityDelimiter.Len());
57     Объявляет — FString Root;
58     Если (PathStart != INDEX_NONE)
60       Записывает в Root значение ContentBaseUrl.Left(PathStart)
62     Иначе
64       Записывает в Root значение ContentBaseUrl
67     Возвращает Root + InControlUrl
72 Объявляет — FString BaseUrl;
74 Если (ContentBaseUrl.EndsWith(TEXT("/")))
76   Записывает в BaseUrl значение ContentBaseUrl.Left(ContentBaseUrl.Len() - 1)
78 Иначе
80   Записывает в BaseUrl значение ContentBaseUrl
83 Возвращает BaseUrl + TEXT("/") + InControlUrl
```

<a id="sym-470379"></a>

## FSdpSession::HasVideo

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpSession.h, строка 55 · prototype

```
bool FSdpSession::HasVideo() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470374)

<a id="sym-470380"></a>

## FSdpSession::HasAudio

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpSession.h, строка 56 · prototype

```
bool FSdpSession::HasAudio() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470375)

<a id="sym-470381"></a>

## FSdpSession::GetFirstVideoTrack

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpSession.h, строка 57 · prototype

```
const FSdpMediaTrack * FSdpSession::GetFirstVideoTrack() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470376)

<a id="sym-470382"></a>

## FSdpSession::GetFirstAudioTrack

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpSession.h, строка 58 · prototype

```
const FSdpMediaTrack * FSdpSession::GetFirstAudioTrack() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470377)

<a id="sym-470383"></a>

## FSdpSession::ResolveControlUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/SDP/SdpSession.h, строка 59 · prototype

```
FString FSdpSession::ResolveControlUrl(const FString & InControlUrl) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470378)

<a id="sym-470384"></a>

## FResolveControlUrl_AggregateControl::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_AggregateControl,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.AggregateControl.ReturnsContentBase",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_AggregateControl::RunTest(const FString & Parameters)
```

AST · строки 15–23

```
17 Объявляет — FSdpSession Session;
18 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554/stream/")
19 Вызывает TestEqual(TEXT("Aggregate control returns Content-Base"), Session.ResolveControlUrl(TEXT("*")), TEXT("rtsp://example.com:8554/stream/"))
22 Возвращает true
```

<a id="sym-470385"></a>

## FResolveControlUrl_AbsoluteUrl_RtspScheme::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 31 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_AbsoluteUrl_RtspScheme,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.AbsoluteUrl.RtspScheme",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_AbsoluteUrl_RtspScheme::RunTest(const FString & Parameters)
```

AST · строки 31–39

```
33 Объявляет — FSdpSession Session;
34 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554/stream/")
35 Вызывает TestEqual(TEXT("Absolute URL returned as-is"), Session.ResolveControlUrl(TEXT("rtsp://other-server.com:554/track1")), TEXT("rtsp://other-server.com:554/track1"))
38 Возвращает true
```

<a id="sym-470386"></a>

## FResolveControlUrl_AbsoluteUrl_HttpScheme::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 45 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_AbsoluteUrl_HttpScheme,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.AbsoluteUrl.HttpScheme",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_AbsoluteUrl_HttpScheme::RunTest(const FString & Parameters)
```

AST · строки 45–53

```
47 Объявляет — FSdpSession Session;
48 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554/stream/")
49 Вызывает TestEqual(TEXT("HTTP scheme returned as-is"), Session.ResolveControlUrl(TEXT("http://example.com/track1")), TEXT("http://example.com/track1"))
52 Возвращает true
```

<a id="sym-470387"></a>

## FResolveControlUrl_AbsolutePath_WithPath::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 61 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_AbsolutePath_WithPath,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.AbsolutePath.ContentBaseWithPath",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_AbsolutePath_WithPath::RunTest(const FString & Parameters)
```

AST · строки 61–69

```
63 Объявляет — FSdpSession Session;
64 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554/stream/")
65 Вызывает TestEqual(TEXT("Absolute path resolves against server root"), Session.ResolveControlUrl(TEXT("/track1")), TEXT("rtsp://example.com:8554/track1"))
68 Возвращает true
```

<a id="sym-470388"></a>

## FResolveControlUrl_AbsolutePath_NoTrailingSlash::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 75 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_AbsolutePath_NoTrailingSlash,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.AbsolutePath.ContentBaseNoTrailingSlash",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_AbsolutePath_NoTrailingSlash::RunTest(const FString & Parameters)
```

AST · строки 75–83

```
77 Объявляет — FSdpSession Session;
78 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554/stream")
79 Вызывает TestEqual(TEXT("Absolute path resolves against server root without trailing slash"), Session.ResolveControlUrl(TEXT("/track1")), TEXT("rtsp://example.com:8554/track1"))
82 Возвращает true
```

<a id="sym-470389"></a>

## FResolveControlUrl_AbsolutePath_NoPath::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 89 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_AbsolutePath_NoPath,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.AbsolutePath.ContentBaseNoPath",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_AbsolutePath_NoPath::RunTest(const FString & Parameters)
```

AST · строки 89–97

```
91 Объявляет — FSdpSession Session;
92 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554")
93 Вызывает TestEqual(TEXT("Absolute path appended to authority"), Session.ResolveControlUrl(TEXT("/track1")), TEXT("rtsp://example.com:8554/track1"))
96 Возвращает true
```

<a id="sym-470390"></a>

## FResolveControlUrl_AbsolutePath_DeepPath::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 103 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_AbsolutePath_DeepPath,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.AbsolutePath.DeepAbsolutePath",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_AbsolutePath_DeepPath::RunTest(const FString & Parameters)
```

AST · строки 103–111

```
105 Объявляет — FSdpSession Session;
106 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554/live/stream/")
107 Вызывает TestEqual(TEXT("Deep absolute path still resolves against root"), Session.ResolveControlUrl(TEXT("/deep/path/track1")), TEXT("rtsp://example.com:8554/deep/path/track1"))
110 Возвращает true
```

<a id="sym-470391"></a>

## FResolveControlUrl_AbsolutePath_NoPort::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 117 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_AbsolutePath_NoPort,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.AbsolutePath.ContentBaseNoPort",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_AbsolutePath_NoPort::RunTest(const FString & Parameters)
```

AST · строки 117–125

```
119 Объявляет — FSdpSession Session;
120 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com/stream/")
121 Вызывает TestEqual(TEXT("Absolute path resolves against portless server root"), Session.ResolveControlUrl(TEXT("/track1")), TEXT("rtsp://example.com/track1"))
124 Возвращает true
```

<a id="sym-470392"></a>

## FResolveControlUrl_RelativePath_TrailingSlash::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 133 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_RelativePath_TrailingSlash,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.RelativePath.ContentBaseTrailingSlash",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_RelativePath_TrailingSlash::RunTest(const FString & Parameters)
```

AST · строки 133–141

```
135 Объявляет — FSdpSession Session;
136 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554/stream/")
137 Вызывает TestEqual(TEXT("Relative path appended to Content-Base"), Session.ResolveControlUrl(TEXT("trackID=0")), TEXT("rtsp://example.com:8554/stream/trackID=0"))
140 Возвращает true
```

<a id="sym-470393"></a>

## FResolveControlUrl_RelativePath_NoTrailingSlash::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 147 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_RelativePath_NoTrailingSlash,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.RelativePath.ContentBaseNoTrailingSlash",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_RelativePath_NoTrailingSlash::RunTest(const FString & Parameters)
```

AST · строки 147–155

```
149 Объявляет — FSdpSession Session;
150 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554/stream")
151 Вызывает TestEqual(TEXT("Relative path appended with separator"), Session.ResolveControlUrl(TEXT("trackID=0")), TEXT("rtsp://example.com:8554/stream/trackID=0"))
154 Возвращает true
```

<a id="sym-470394"></a>

## FResolveControlUrl_RelativePath_SimpleTrackName::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 161 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_RelativePath_SimpleTrackName,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.RelativePath.SimpleTrackName",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_RelativePath_SimpleTrackName::RunTest(const FString & Parameters)
```

AST · строки 161–169

```
163 Объявляет — FSdpSession Session;
164 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554/live/")
165 Вызывает TestEqual(TEXT("Simple track name appended"), Session.ResolveControlUrl(TEXT("video")), TEXT("rtsp://example.com:8554/live/video"))
168 Возвращает true
```

<a id="sym-470395"></a>

## FResolveControlUrl_RelativePath_NoPath::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 175 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_RelativePath_NoPath,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.RelativePath.ContentBaseNoPath",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_RelativePath_NoPath::RunTest(const FString & Parameters)
```

AST · строки 175–183

```
177 Объявляет — FSdpSession Session;
178 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com:8554")
179 Вызывает TestEqual(TEXT("Relative path appended to authority-only Content-Base"), Session.ResolveControlUrl(TEXT("trackID=0")), TEXT("rtsp://example.com:8554/trackID=0"))
182 Возвращает true
```

<a id="sym-470396"></a>

## FResolveControlUrl_RelativePath_NoPort::RunTest

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Tests/SdpSessionTests.cpp, строка 189 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResolveControlUrl_RelativePath_NoPort,"Plugins.RTSPMedia.SdpSession.ResolveControlUrl.RelativePath.ContentBaseNoPort",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FResolveControlUrl_RelativePath_NoPort::RunTest(const FString & Parameters)
```

AST · строки 189–197

```
191 Объявляет — FSdpSession Session;
192 Записывает в Session.ContentBaseUrl значение TEXT("rtsp://example.com/stream/")
193 Вызывает TestEqual(TEXT("Relative path appended to portless Content-Base"), Session.ResolveControlUrl(TEXT("trackID=0")), TEXT("rtsp://example.com/stream/trackID=0"))
196 Возвращает true
```

<a id="sym-470397"></a>

## URtspMediaSource::GetUrl

Plugins/Media/RTSPMedia/Source/RTSPMedia/Public/RtspMediaSource.h, строка 118 · prototype

```
FString URtspMediaSource::GetUrl() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470351)

Комментарий исходника

```
~ Begin UMediaSource
```

<a id="sym-470398"></a>

## URtspMediaSource::Validate

Plugins/Media/RTSPMedia/Source/RTSPMedia/Public/RtspMediaSource.h, строка 119 · prototype

```
bool URtspMediaSource::Validate() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470352)

<a id="sym-470399"></a>

## URtspMediaSource::GetMediaOption

Plugins/Media/RTSPMedia/Source/RTSPMedia/Public/RtspMediaSource.h, строка 123 · prototype

```
bool URtspMediaSource::GetMediaOption(const FName & InKey,bool InDefaultValue) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470353)

Комментарий исходника

```
~ Begin IMediaOptions
```

<a id="sym-470400"></a>

## URtspMediaSource::GetMediaOption

Plugins/Media/RTSPMedia/Source/RTSPMedia/Public/RtspMediaSource.h, строка 124 · prototype

```
int64 URtspMediaSource::GetMediaOption(const FName & InKey,int64 InDefaultValue) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470355)

<a id="sym-470401"></a>

## URtspMediaSource::GetMediaOption

Plugins/Media/RTSPMedia/Source/RTSPMedia/Public/RtspMediaSource.h, строка 125 · prototype

```
double URtspMediaSource::GetMediaOption(const FName & InKey,double InDefaultValue) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470356)

<a id="sym-470402"></a>

## URtspMediaSource::HasMediaOption

Plugins/Media/RTSPMedia/Source/RTSPMedia/Public/RtspMediaSource.h, строка 126 · prototype

```
bool URtspMediaSource::HasMediaOption(const FName & InKey) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470357)

<a id="sym-470403"></a>

## URtspMediaSource::GetDesiredPlayerName

Plugins/Media/RTSPMedia/Source/RTSPMedia/Public/RtspMediaSource.h, строка 130 · prototype

```
FName URtspMediaSource::GetDesiredPlayerName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470354)

Комментарий исходника

```
~ Begin UBaseMediaSource
```

<a id="sym-470404"></a>

## UAssetDefinition_RtspMediaSource::GetAssetDisplayName

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/AssetDefinition/AssetDefinition_RtspMediaSource.h, строка 14 · function

```
FText UAssetDefinition_RtspMediaSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_RtspMediaSource", "RTSP Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_RtspMediaSource", "RTSP Media Source")
```

<a id="sym-470405"></a>

## UAssetDefinition_RtspMediaSource::GetAssetColor

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/AssetDefinition/AssetDefinition_RtspMediaSource.h, строка 15 · function

```
FLinearColor UAssetDefinition_RtspMediaSource::GetAssetColor() const
```

AST · строки 15–15

```
15 Возвращает FLinearColor(FColor(0, 180, 160))
```

<a id="sym-470406"></a>

## UAssetDefinition_RtspMediaSource::GetAssetClass

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/AssetDefinition/AssetDefinition_RtspMediaSource.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_RtspMediaSource::GetAssetClass() const
```

Возвращает результат URtspMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает URtspMediaSource::StaticClass()
```

<a id="sym-470407"></a>

## UAssetDefinition_RtspMediaSource::GetAssetCategories

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/AssetDefinition/AssetDefinition_RtspMediaSource.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_RtspMediaSource::GetAssetCategories() const
```

AST · строки 17–21

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_RtspMediaSourceSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
20 Возвращает Categories
```

<a id="sym-470408"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaEditorModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRtspMediaEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-470409"></a>

## FRtspMediaEditorModule::StartupModule

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaEditorModule.cpp, строка 19 · prototype

```
void FRtspMediaEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0471.md#sym-470413)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-470410"></a>

## FRtspMediaEditorModule::ShutdownModule

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaEditorModule.cpp, строка 20 · prototype

```
void FRtspMediaEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0471.md#sym-470414)

<a id="sym-470411"></a>

## FRtspMediaEditorModule::RegisterStyle

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaEditorModule.cpp, строка 23 · prototype

```
void FRtspMediaEditorModule::RegisterStyle()
```

[Разбор связанной реализации](symbols-0471.md#sym-470415)

<a id="sym-470412"></a>

## FRtspMediaEditorModule::UnregisterStyle

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaEditorModule.cpp, строка 24 · prototype

```
void FRtspMediaEditorModule::UnregisterStyle()
```

[Разбор связанной реализации](symbols-0471.md#sym-470416)

<a id="sym-470413"></a>

## FRtspMediaEditorModule::StartupModule

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaEditorModule.cpp, строка 29 · function

```
void FRtspMediaEditorModule::StartupModule()
```

Передаёт управление RegisterStyle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает RegisterStyle()
```

<a id="sym-470414"></a>

## FRtspMediaEditorModule::ShutdownModule

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaEditorModule.cpp, строка 34 · function

```
void FRtspMediaEditorModule::ShutdownModule()
```

Передаёт управление UnregisterStyle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает UnregisterStyle()
```

<a id="sym-470415"></a>

## FRtspMediaEditorModule::RegisterStyle

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaEditorModule.cpp, строка 39 · function

```
void FRtspMediaEditorModule::RegisterStyle()
```

AST · строки 39–64

```
41 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("RTSPMedia"));
43 Если (!Plugin.IsValid())
45   Завершает вызов без значения
48 Объявляет — const FString ContentDirectory = Plugin->GetContentDir();
50 Записывает в StyleInstance значение MakeUnique<FSlateStyleSet>("RtspMediaStyle")
51 Вызывает StyleInstance->SetContentRoot(ContentDirectory / TEXT("Editor/Icons"))
53 Вызывает StyleInstance->Set( "ClassIcon.RtspMediaSource", new FSlateVectorImageBrush(StyleInstance->RootToContentDir(TEXT("RtspMediaSource_16"), TEXT(".svg")), CoreStyleConstants::Icon16x16) )
58 Вызывает StyleInstance->Set( "ClassThumbnail.RtspMediaSource", new FSlateVectorImageBrush(StyleInstance->RootToContentDir(TEXT("RtspMediaSource_64"), TEXT(".svg")), CoreStyleConstants::Icon64x64) )
63 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-470416"></a>

## FRtspMediaEditorModule::UnregisterStyle

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaEditorModule.cpp, строка 66 · function

```
void FRtspMediaEditorModule::UnregisterStyle()
```

AST · строки 66–73

```
68 Если (StyleInstance.IsValid())
70   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
71   Вызывает StyleInstance.Reset()
```

<a id="sym-470417"></a>

## URtspMediaSourceFactory::URtspMediaSourceFactory

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaSourceFactory.cpp, строка 8 · function

```
URtspMediaSourceFactory::URtspMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в SupportedClass значение URtspMediaSource::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
```

<a id="sym-470418"></a>

## URtspMediaSourceFactory::FactoryCreateNew

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaSourceFactory.cpp, строка 16 · function

```
UObject * URtspMediaSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 16–19

```
18 Возвращает NewObject<URtspMediaSource>(InParent, InClass, InName, InFlags)
```

<a id="sym-470419"></a>

## URtspMediaSourceFactory::GetMenuCategories

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaSourceFactory.cpp, строка 21 · function

```
uint32 URtspMediaSourceFactory::GetMenuCategories() const
```

AST · строки 21–24

```
23 Возвращает EAssetTypeCategories::Media
```

<a id="sym-470420"></a>

## URtspMediaSourceFactory::ShouldShowInNewMenu

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaSourceFactory.cpp, строка 26 · function

```
bool URtspMediaSourceFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-470421"></a>

## URtspMediaSourceFactory::URtspMediaSourceFactory

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaSourceFactory.h, строка 15 · prototype

```
URtspMediaSourceFactory::URtspMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0471.md#sym-470417)

<a id="sym-470422"></a>

## URtspMediaSourceFactory::FactoryCreateNew

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaSourceFactory.h, строка 18 · prototype

```
UObject * URtspMediaSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0471.md#sym-470418)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-470423"></a>

## URtspMediaSourceFactory::GetMenuCategories

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaSourceFactory.h, строка 19 · prototype

```
uint32 URtspMediaSourceFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470419)

<a id="sym-470424"></a>

## URtspMediaSourceFactory::ShouldShowInNewMenu

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/Private/RtspMediaSourceFactory.h, строка 20 · prototype

```
bool URtspMediaSourceFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470420)

<a id="sym-470425"></a>

## TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::FTimecodeInputSourceValidator

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 38 · function

```
TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::FTimecodeInputSourceValidator(const FTimecodeSynchronizerCachedSyncState & InSyncState,const FTimecodeSynchronizerActiveTimecodedInputSource & InitialInputSource)
```

AST · строки 38–50

```
38 Инициализирует — : SyncState(InSyncState)
41 Вызывает ValidateSource(InitialInputSource)
42 Если (AllSourcesAreValid())
44   Объявляет — const FTimecodeSourceState& SynchronizerRelativeState = InitialInputSource.GetSynchronizerRelativeState();
45   Записывает в Newest значение SynchronizerRelativeState.NewestAvailableSample
46   Записывает в Oldest значение SynchronizerRelativeState.OldestAvailableSample
47   Записывает в bAnySourcesHadRollover значение (SyncState.RolloverFrame.IsSet() && Newest < Oldest)
48   Записывает в bAllSourcesHadRollover значение bAnySourcesHadRollover
```

<a id="sym-470426"></a>

## TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::UpdateFrameTimes

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 52 · function

```
void TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::UpdateFrameTimes(const FTimecodeSynchronizerActiveTimecodedInputSource & InputSource)
```

AST · строки 52–61

```
54 Вызывает ValidateSource(InputSource)
55 Если (AllSourcesAreValid())
57   Объявляет — const FTimecodeSourceState& SynchronizerRelativeState = InputSource.GetSynchronizerRelativeState();
58   Записывает в Oldest значение FMath::Max(SynchronizerRelativeState.OldestAvailableSample, Oldest)
59   Записывает в Newest значение FMath::Min(SynchronizerRelativeState.NewestAvailableSample, Newest)
```

<a id="sym-470427"></a>

## TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::AllSourcesAreValid

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 63 · function

```
const bool TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::AllSourcesAreValid() const
```

AST · строки 63–66

```
65 Возвращает !FoundTimecodeErrors() && !FoundFrameRolloverMistmatch()
```

<a id="sym-470428"></a>

## TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::FoundFrameRolloverMistmatch

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 68 · function

```
const bool TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::FoundFrameRolloverMistmatch() const
```

Результат определяет оператор != для левого операнда bAllSourcesHadRollover и правого операнда bAnySourcesHadRollover.

AST · строки 68–71

```
70 Возвращает bAllSourcesHadRollover != bAnySourcesHadRollover
```

<a id="sym-470429"></a>

## TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::FoundTimecodeErrors

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 73 · function

```
const bool TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::FoundTimecodeErrors() const
```

AST · строки 73–76

```
75 Возвращает bTimecodeErrors
```

<a id="sym-470430"></a>

## TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::DoAllSourcesContainFrame

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 78 · function

```
const bool TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::DoAllSourcesContainFrame(const FFrameTime & FrameToCheck) const
```

AST · строки 78–92

```
80 Если (FoundTimecodeErrors() || FoundFrameRolloverMistmatch())
82   Возвращает false
84 Иначе
84   Если (!SyncState.RolloverFrame.IsSet() || !bAnySourcesHadRollover)
86     Возвращает (Oldest <= FrameToCheck) && (FrameToCheck <= Newest)
88   Иначе
90     Возвращает UTimeSynchronizationSource::IsFrameBetweenWithRolloverModulus(FrameToCheck, Oldest, Newest, SyncState.RolloverFrame.GetValue())
```

<a id="sym-470431"></a>

## TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::CalculateOffsetNewest

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 94 · function

```
const int32 TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::CalculateOffsetNewest(const FFrameTime & FrameTime) const
```

AST · строки 94–102

```
97 Вызывает ensureAlwaysMsgf(!FoundTimecodeErrors(), TEXT("FTimecodeInputSourceValidator::CalculateOffsetNewest - Called with TimecodeErrors"))
98 Вызывает ensureAlwaysMsgf(!FoundFrameRolloverMistmatch(), TEXT("FTimecodeInputSourceValidater::CalculateOffsetNewest - Called with FrameRolloverMismatch"))
100 Объявляет — bool bUnused_DidRollover;
101 Возвращает UTimeSynchronizationSource::FindDistanceBetweenFramesWithRolloverModulus(FrameTime, Newest, SyncState.RolloverFrame, bUnused_DidRollover)
```

<a id="sym-470432"></a>

## TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::CalculateOffsetOldest

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 104 · function

```
const int32 TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::CalculateOffsetOldest(const FFrameTime & FrameTime) const
```

AST · строки 104–114

```
107 Вызывает ensureAlwaysMsgf(!FoundTimecodeErrors(), TEXT("FTimecodeInputSourceValidator::CalculateOffsetOldest - Called with TimecodeErrors"))
108 Вызывает ensureAlwaysMsgf(!FoundFrameRolloverMistmatch(), TEXT("FTimecodeInputSourceValidater::CalculateOffsetOldest - Called with FrameRolloverMismatch"))
110 Объявляет — bool bUnused_DidRollover;
113 Возвращает -UTimeSynchronizationSource::FindDistanceBetweenFramesWithRolloverModulus(Oldest, FrameTime, SyncState.RolloverFrame, bUnused_DidRollover)
```

<a id="sym-470433"></a>

## TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::ValidateSource

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 118 · function

```
void TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator::ValidateSource(const FTimecodeSynchronizerActiveTimecodedInputSource & InputSource)
```

AST · строки 118–172

```
120 Объявляет — const FTimecodeSourceState& SynchronizerRelativeState = InputSource.GetSynchronizerRelativeState();
121 Объявляет — const FFrameTime& OldestSample = SynchronizerRelativeState.OldestAvailableSample;
122 Объявляет — const FFrameTime& NewestSample = SynchronizerRelativeState.NewestAvailableSample;
124 Объявляет — const bool bUseRollover = SyncState.RolloverFrame.IsSet();
125 Объявляет — const bool bSourceBufferHasRolledOver = (bUseRollover && OldestSample > NewestSample);
127 Если (!bUseRollover)
131   Если (OldestSample > NewestSample)
133     Вызывает UE_LOGF(LogTimecodeSynchronizer, Warning, "Source %ls reported out of order frame times (Oldest = %d | Newest = %d)", *InputSource.GetDisplayName(), OldestSample.GetFrame().Value, NewestSample.GetFrame().Value)
136     Записывает в bTimecodeErrors значение true
139 Иначе
141   Объявляет — const FFrameTime& RolloverFrame = SyncState.RolloverFrame.GetValue();
145   Если ((OldestSample >= RolloverFrame) || (NewestSample >= RolloverFrame))
147     Вызывает UE_LOGF(LogTimecodeSynchronizer, Warning, "Source %ls reported frames that go beyond expected rollover point (Oldest = %d | Newest = %d | Rollover = %d", *InputSource.GetDisplayName(), OldestSample.GetFrame().Value, NewestSample.GetFrame().Value, RolloverFrame.GetFrame().Value)
150     Записывает в bTimecodeErrors значение true
153   Если (bSourceBufferHasRolledOver)
159     Объявляет — const int32 Offset = (OldestSample - NewestSample).GetFrame().Value;
160     Если (FMath::Abs<int32>(Offset) < (RolloverFrame.GetFrame().Value / 2))
162       Вызывает UE_LOGF(LogTimecodeSynchronizer, Warning, "Source %ls reported out of order frame times (Oldest = %d | Newest = %d)", *InputSource.GetDisplayName(), OldestSample.GetFrame().Value, NewestSample.GetFrame().Value)
165       Записывает в bTimecodeErrors значение true
170 Обновляет bAllSourcesHadRollover операцией &= с bSourceBufferHasRolledOver
171 Обновляет bAnySourcesHadRollover операцией |= с bSourceBufferHasRolledOver
```

<a id="sym-470434"></a>

## TimecodeSynchronizerPrivate::ShowSlateNotification

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 175 · function

```
void TimecodeSynchronizerPrivate::ShowSlateNotification()
```

AST · строки 175–185

```
177 Ветка препроцессора — #if WITH_EDITOR
178   Если (GIsEditor)
180     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("TimecodeSynchronizerError", "The synchronization failed. Check the Output Log for details."));
181     Записывает в NotificationInfo.ExpireDuration значение 2.0f
182     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-470435"></a>

## UTimecodeSynchronizer::UTimecodeSynchronizer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 192 · function

```
UTimecodeSynchronizer::UTimecodeSynchronizer()
```

AST · строки 192–210

```
193 Инициализирует — : FixedFrameRate(30, 1) , TimecodeProviderType(ETimecodeSynchronizationTimecodeType::TimecodeProvider) , TimecodeProvider(nullptr) , MainSynchronizationSourceIndex(INDEX_NONE) , PreRollingTimecodeMarginOfErrors(4) , PreRollingTimeout(30.f) , bIsTickEnabled(false) , State(ESynchronizationState::None) , StartPreRollingTime(0.0) , bRegistered(false) , PreviousFixedFrameRate(0.f) , bPreviousUseFixedFrameRate(false) , ActiveMainSynchronizationTimecodedSourceIndex(INDEX_NONE) , bFailGuard(false) , bAddSourcesGuard(false) , bShouldResetTimecodeProvider(false)
209 Пустое тело функции.
```

<a id="sym-470436"></a>

## UTimecodeSynchronizer::BeginDestroy

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 212 · function

```
void UTimecodeSynchronizer::BeginDestroy()
```

AST · строки 212–220

```
214 Вызывает Super::BeginDestroy()
216 Если (!HasAnyFlags(RF_ClassDefaultObject))
218   Вызывает Unregister()
```

<a id="sym-470437"></a>

## UTimecodeSynchronizer::CanEditChange

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 223 · function

```
bool UTimecodeSynchronizer::CanEditChange(const FProperty * InProperty) const
```

AST · строки 223–254

```
225 Если (!Super::CanEditChange(InProperty))
227   Возвращает false
230 Объявляет — const FName PropertyName = InProperty->GetFName();
231 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTimecodeSynchronizer, TimecodeProvider))
233   Возвращает TimecodeProviderType == ETimecodeSynchronizationTimecodeType::TimecodeProvider
235 Иначе
235   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTimecodeSynchronizer, FixedFrameRate))
237     Возвращает FrameRateSource == ETimecodeSynchronizationFrameRateSources::CustomFrameRate
239   Иначе
239     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTimecodeSynchronizer, MainSynchronizationSourceIndex))
241       Возвращает TimecodeProviderType == ETimecodeSynchronizationTimecodeType::InputSource
243     Иначе
243       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTimecodeSynchronizer, FrameOffset))
245         Возвращает SyncMode == ETimecodeSynchronizationSyncMode::UserDefinedOffset
247       Иначе
247         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTimecodeSynchronizer, AutoFrameOffset))
249           Возвращает (SyncMode == ETimecodeSynchronizationSyncMode::Auto) || (SyncMode == ETimecodeSynchronizationSyncMode::AutoOldest)
253 Возвращает true
```

<a id="sym-470438"></a>

## UTimecodeSynchronizer::PostEditChangeChainProperty

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 256 · function

```
void UTimecodeSynchronizer::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 256–271

```
259 Если (TimecodeProviderType == ETimecodeSynchronizationTimecodeType::InputSource)
261   Если (!TimeSynchronizationInputSources.IsValidIndex(MainSynchronizationSourceIndex) || TimeSynchronizationInputSources[MainSynchronizationSourceIndex] == nullptr || !TimeSynchronizationInputSources[MainSynchronizationSourceIndex]->bUseForSynchronization)
265     Записывает в MainSynchronizationSourceIndex значение INDEX_NONE
266     Вызывает UE_LOGF(LogTimecodeSynchronizer, Warning, "The MainSynchronizationSourceIndex is not valid.")
270 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-470439"></a>

## UTimecodeSynchronizer::GetQualifiedFrameTime

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 274 · function

```
FQualifiedFrameTime UTimecodeSynchronizer::GetQualifiedFrameTime() const
```

AST · строки 274–277

```
276 Возвращает FQualifiedFrameTime(GetTimecodeInternal(), GetFrameRateInternal())
```

<a id="sym-470440"></a>

## UTimecodeSynchronizer::GetTimecodeInternal

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 279 · function

```
FTimecode UTimecodeSynchronizer::GetTimecodeInternal() const
```

AST · строки 279–296

```
281 Объявляет — FTimecode Timecode;
282 Если (IsSynchronized())
284   Записывает в Timecode значение UTimeSynchronizationSource::ConvertFrameTimeToTimecode(CurrentSystemFrameTime.GetValue(), CachedSyncState.FrameRate)
286 Иначе
286   Если (IsSynchronizing())
288     Записывает в Timecode значение UTimeSynchronizationSource::ConvertFrameTimeToTimecode(CurrentProviderFrameTime, CachedSyncState.FrameRate)
290   Иначе
292     Записывает в Timecode значение UTimeSynchronizationSource::ConvertFrameTimeToTimecode(GetProviderFrameTime(), GetFrameRateInternal())
295 Возвращает Timecode
```

<a id="sym-470441"></a>

## UTimecodeSynchronizer::GetProviderFrameTime

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 298 · function

```
FFrameTime UTimecodeSynchronizer::GetProviderFrameTime() const
```

AST · строки 298–333

```
300 Объявляет — FFrameTime ProviderFrameTime;
302 Если (TimecodeProviderType == ETimecodeSynchronizationTimecodeType::InputSource)
304   Если (SynchronizedSources.IsValidIndex(ActiveMainSynchronizationTimecodedSourceIndex))
306     Объявляет — const FTimecodeSynchronizerActiveTimecodedInputSource& TimecodedInputSource = SynchronizedSources[ActiveMainSynchronizationTimecodedSourceIndex];
308     Если (GFrameCounter != LastUpdatedSources)
310       Вызывает const_cast<FTimecodeSynchronizerActiveTimecodedInputSource&>(TimecodedInputSource).UpdateSourceState(GetFrameRateInternal())
313     Если (TimecodedInputSource.IsReady())
315       Записывает в ProviderFrameTime значение TimecodedInputSource.GetSynchronizerRelativeState().NewestAvailableSample
317     Иначе
319       Вызывает UE_LOGF(LogTimecodeSynchronizer, Log, "Unable to get frame time - Specified source was not ready.")
322   Иначе
324     Вызывает UE_LOGF(LogTimecodeSynchronizer, Log, "Unable to get frame time - Invalid source specified.")
327 Иначе
327   Если (CachedProxiedTimecodeProvider)
329     Записывает в ProviderFrameTime значение FFrameTime(CachedProxiedTimecodeProvider->GetTimecode().ToFrameNumber(GetFrameRateInternal()))
332 Возвращает ProviderFrameTime
```

<a id="sym-470442"></a>

## UTimecodeSynchronizer::GetFrameRateInternal

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 335 · function

```
FFrameRate UTimecodeSynchronizer::GetFrameRateInternal() const
```

AST · строки 335–338

```
337 Возвращает RegisteredCustomTimeStep ? RegisteredCustomTimeStep->GetFixedFrameRate() : FixedFrameRate
```

<a id="sym-470443"></a>

## UTimecodeSynchronizer::GetSynchronizationState

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 340 · function

```
ETimecodeProviderSynchronizationState UTimecodeSynchronizer::GetSynchronizationState() const
```

AST · строки 340–355

```
342 Выбор ветви — switch (State)
344   Ветка ESynchronizationState::Initializing
345   Ветка ESynchronizationState::PreRolling_WaitGenlockTimecodeProvider
346   Ветка ESynchronizationState::PreRolling_WaitReadiness
347   Ветка ESynchronizationState::PreRolling_Synchronizing
348     Возвращает ETimecodeProviderSynchronizationState::Synchronizing
349   Ветка ESynchronizationState::Synchronized
350     Возвращает ETimecodeProviderSynchronizationState::Synchronized
351   Ветка ESynchronizationState::Error
352     Возвращает ETimecodeProviderSynchronizationState::Error
354 Возвращает ETimecodeProviderSynchronizationState::Closed
```

<a id="sym-470444"></a>

## UTimecodeSynchronizer::Initialize

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 357 · function

```
bool UTimecodeSynchronizer::Initialize(class UEngine * InEngine)
```

AST · строки 357–368

```
362 Если (CachedProxiedTimecodeProvider)
364   Возвращает CachedProxiedTimecodeProvider->Initialize(InEngine)
367 Возвращает true
```

<a id="sym-470445"></a>

## UTimecodeSynchronizer::Shutdown

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 370 · function

```
void UTimecodeSynchronizer::Shutdown(class UEngine * InEngine)
```

AST · строки 370–376

```
372 Если (CachedProxiedTimecodeProvider)
374   Вызывает CachedProxiedTimecodeProvider->Shutdown(InEngine)
```

<a id="sym-470446"></a>

## UTimecodeSynchronizer::IsSynchronizing

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 378 · function

```
bool UTimecodeSynchronizer::IsSynchronizing() const
```

AST · строки 378–384

```
380 Возвращает State == ESynchronizationState::PreRolling_WaitGenlockTimecodeProvider || State == ESynchronizationState::PreRolling_WaitReadiness || State == ESynchronizationState::PreRolling_Synchronizing || State == ESynchronizationState::Initializing
```

<a id="sym-470447"></a>

## UTimecodeSynchronizer::IsSynchronized

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 386 · function

```
bool UTimecodeSynchronizer::IsSynchronized() const
```

Результат определяет оператор == для левого операнда State и правого операнда ESynchronizationState::Synchronized.

AST · строки 386–389

```
388 Возвращает State == ESynchronizationState::Synchronized
```

<a id="sym-470448"></a>

## UTimecodeSynchronizer::IsError

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 391 · function

```
bool UTimecodeSynchronizer::IsError() const
```

Результат определяет оператор == для левого операнда State и правого операнда ESynchronizationState::Error.

AST · строки 391–394

```
393 Возвращает State == ESynchronizationState::Error
```

<a id="sym-470449"></a>

## UTimecodeSynchronizer::Register

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 396 · function

```
void UTimecodeSynchronizer::Register()
```

AST · строки 396–457

```
398 Если (!bRegistered)
400   Записывает в bRegistered значение true
401   Записывает в bShouldResetTimecodeProvider значение false
403   Если (FrameRateSource == ETimecodeSynchronizationFrameRateSources::EngineCustomTimeStepFrameRate)
405     Если (GEngine->GetCustomTimeStep() == nullptr)
407       Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "Engine does not have Genlock in place.")
408       Вызывает SwitchState(ESynchronizationState::Error)
409       Завершает вызов без значения
412     Объявляет — UFixedFrameRateCustomTimeStep* FixedFrameRateCustomTimeStep = Cast< UFixedFrameRateCustomTimeStep>(GEngine->GetCustomTimeStep());
414     Если (FixedFrameRateCustomTimeStep == nullptr)
416       Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "Engine CustomTimeStep must be a FixedFrameRateCustomTimeStep.")
417       Вызывает SwitchState(ESynchronizationState::Error)
418       Завершает вызов без значения
421     Записывает в RegisteredCustomTimeStep значение FixedFrameRateCustomTimeStep
423   Иначе
425     Записывает в PreviousFixedFrameRate значение GEngine->FixedFrameRate
426     Записывает в bPreviousUseFixedFrameRate значение GEngine->bUseFixedFrameRate
427     Записывает в GEngine->FixedFrameRate значение FixedFrameRate.AsDecimal()
428     Записывает в GEngine->bUseFixedFrameRate значение true
431   Записывает в CachedPreviousTimecodeProvider значение GEngine->GetTimecodeProvider()
432   Если (TimecodeProviderType == ETimecodeSynchronizationTimecodeType::TimecodeProvider)
434     Записывает в CachedProxiedTimecodeProvider значение TimecodeProvider
436   Иначе
436     Если (TimecodeProviderType == ETimecodeSynchronizationTimecodeType::DefaultProvider)
438       Записывает в CachedProxiedTimecodeProvider значение GEngine->GetTimecodeProvider()
440     Иначе
442       Записывает в CachedProxiedTimecodeProvider значение nullptr
445   Записывает в bShouldResetTimecodeProvider значение true
446   Если (!GEngine->SetTimecodeProvider(this))
448     Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "TimecodeProvider failed to be set on Engine.")
449     Вызывает SwitchState(ESynchronizationState::Error)
450     Завершает вызов без значения
453   Вызывает GEngine->OnTimecodeProviderChanged().AddUObject(this, &UTimecodeSynchronizer::OnTimecodeProviderChanged)
455   Вызывает SetTickEnabled(true)
```

<a id="sym-470450"></a>

## UTimecodeSynchronizer::Unregister

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 459 · function

```
void UTimecodeSynchronizer::Unregister()
```

AST · строки 459–483

```
461 Если (bRegistered)
463   Записывает в bRegistered значение false
465   Вызывает GEngine->OnTimecodeProviderChanged().RemoveAll(this)
466   Если (GEngine->GetTimecodeProvider() == this)
468     Вызывает GEngine->SetTimecodeProvider(bShouldResetTimecodeProvider ? CachedPreviousTimecodeProvider : nullptr)
469     Записывает в bShouldResetTimecodeProvider значение false
471   Записывает в CachedPreviousTimecodeProvider значение nullptr
472   Записывает в CachedProxiedTimecodeProvider значение nullptr
474   Если (RegisteredCustomTimeStep == nullptr)
476     Записывает в GEngine->FixedFrameRate значение PreviousFixedFrameRate
477     Записывает в GEngine->bUseFixedFrameRate значение bPreviousUseFixedFrameRate
479   Записывает в RegisteredCustomTimeStep значение nullptr
481   Вызывает SetTickEnabled(false)
```

<a id="sym-470451"></a>

## UTimecodeSynchronizer::OnTimecodeProviderChanged

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 485 · function

```
void UTimecodeSynchronizer::OnTimecodeProviderChanged()
```

AST · строки 485–494

```
487 Если (bRegistered && !IsError())
489   Записывает в bShouldResetTimecodeProvider значение false
490   Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "The Engine's TimecodeProvider changed.")
491   Вызывает SwitchState(ESynchronizationState::Error)
492   Завершает вызов без значения
```

<a id="sym-470452"></a>

## UTimecodeSynchronizer::SetTickEnabled

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 496 · function

```
void UTimecodeSynchronizer::SetTickEnabled(bool bEnabled)
```

Выполняет присваивание bIsTickEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 496–499

```
498 Записывает в bIsTickEnabled значение bEnabled
```

<a id="sym-470453"></a>

## UTimecodeSynchronizer::IsTickable

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 501 · function

```
bool UTimecodeSynchronizer::IsTickable() const
```

AST · строки 501–504

```
503 Возвращает bIsTickEnabled
```

<a id="sym-470454"></a>

## UTimecodeSynchronizer::Tick

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 506 · function

```
void UTimecodeSynchronizer::Tick(float DeltaTime)
```

AST · строки 506–522

```
508 Вызывает UpdateSourceStates()
509 Записывает в CurrentProviderFrameTime значение GetProviderFrameTime()
511 Вызывает Tick_Switch()
513 Если (IsSynchronizing() && bUsePreRollingTimeout)
515   Объявляет — const double TimeSinceStarted = FApp::GetCurrentTime() - StartPreRollingTime;
516   Если (TimeSinceStarted > PreRollingTimeout)
518     Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "PreRoll Timeout.")
519     Вызывает SwitchState(ESynchronizationState::Error)
```

<a id="sym-470455"></a>

## UTimecodeSynchronizer::StartSynchronization

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 524 · function

```
bool UTimecodeSynchronizer::StartSynchronization()
```

AST · строки 524–565

```
526 Если (IsSynchronizing() || IsSynchronized())
528   Вызывает UE_LOGF(LogTimecodeSynchronizer, Log, "Already synchronizing or synchronized.")
529   Возвращает true
531 Иначе
533   Если (!ensure(SynchronizedSources.Num() == 0) || !ensure(NonSynchronizedSources.Num() == 0) || !ensure(ActiveMainSynchronizationTimecodedSourceIndex))
535     Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "StartSynchronization called without properly closing sources")
536     Вызывает CloseSources()
539   Вызывает DynamicSources.Reset()
540   Вызывает SwitchState(ESynchronizationState::Initializing)
541   Вызывает OpenSources()
543   Если (SynchronizedSources.Num() == 0)
545     Вызывает UE_LOGF(LogTimecodeSynchronizer, Warning, "No sources available to synchronize.")
546     Вызывает SwitchState(ESynchronizationState::Error)
548   Иначе
548     Если (TimecodeProviderType == ETimecodeSynchronizationTimecodeType::InputSource && ActiveMainSynchronizationTimecodedSourceIndex == INDEX_NONE)
550       Вызывает UE_LOGF(LogTimecodeSynchronizer, Warning, "The Main Synchronization Source could not be found.")
551       Вызывает SwitchState(ESynchronizationState::Error)
553     Иначе
555       Вызывает Register()
557       Если (bRegistered)
559         Вызывает SwitchState(ESynchronizationState::PreRolling_WaitGenlockTimecodeProvider)
563   Возвращает bRegistered
```

<a id="sym-470456"></a>

## UTimecodeSynchronizer::StopSynchronization

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 567 · function

```
void UTimecodeSynchronizer::StopSynchronization()
```

AST · строки 567–583

```
569 Если (IsSynchronizing() || IsSynchronized() || IsError())
571   Вызывает Unregister()
572   Вызывает CloseSources()
574   Записывает в LastUpdatedSources значение 0
575   Вызывает CurrentSystemFrameTime.Reset()
576   Записывает в CurrentProviderFrameTime значение FFrameTime(0)
577   Записывает в StartPreRollingTime значение 0.f
578   Вызывает DynamicSources.Reset()
580   Вызывает SynchronizationEvent.Broadcast(bFailGuard ? ETimecodeSynchronizationEvent::SynchronizationFailed : ETimecodeSynchronizationEvent::SynchronizationStopped)
581   Вызывает SwitchState(ESynchronizationState::None)
```

<a id="sym-470457"></a>

## UTimecodeSynchronizer::AddRuntimeTimeSynchronizationSource

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 585 · function

```
void UTimecodeSynchronizer::AddRuntimeTimeSynchronizationSource(UTimeSynchronizationSource * Source)
```

AST · строки 585–591

```
587 Если (Source && bAddSourcesGuard)
589   Вызывает DynamicSources.AddUnique(Source)
```

<a id="sym-470458"></a>

## UTimecodeSynchronizer::SwitchState

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 593 · function

```
void UTimecodeSynchronizer::SwitchState(const ESynchronizationState NewState)
```

AST · строки 593–649

```
595 Если (NewState != State)
597   Записывает в State значение NewState
600   Выбор ветви — switch (NewState)
602     Ветка ESynchronizationState::Initializing
603       Записывает в CachedSyncState.FrameRate значение GetFrameRate()
604       Записывает в CachedSyncState.SyncMode значение SyncMode
605       Записывает в CachedSyncState.FrameOffset значение FrameOffset
608       Если (bWithRollover)
612         Записывает в CachedSyncState.RolloverFrame значение FTimecode(24, 0, 0, 0, false).ToFrameNumber(CachedSyncState.FrameRate)
614       Иначе
616         Вызывает CachedSyncState.RolloverFrame.Reset()
620       Объявляет — TGuardValue<bool> LocalAddSourcesGuard(bAddSourcesGuard, true);
621       Вызывает SynchronizationEvent.Broadcast(ETimecodeSynchronizationEvent::SynchronizationStarted)
624       Выходит из ближайшего цикла или switch — break;
626     Ветка ESynchronizationState::PreRolling_WaitGenlockTimecodeProvider
627       Записывает в StartPreRollingTime значение FApp::GetCurrentTime()
628       Выходит из ближайшего цикла или switch — break;
630     Ветка ESynchronizationState::Synchronized
631       Вызывает StartSources()
632       Вызывает SynchronizationEvent.Broadcast(ETimecodeSynchronizationEvent::SynchronizationSucceeded)
633       Выходит из ближайшего цикла или switch — break;
635     Ветка ESynchronizationState::Error
637       Объявляет — TGuardValue<bool> FailScope(bFailGuard, true);
638       Вызывает StopSynchronization()
639       Вызывает TimecodeSynchronizerPrivate::ShowSlateNotification()
640       Выходит из ближайшего цикла или switch — break;
643     Ветка default
644       Выходит из ближайшего цикла или switch — break;
645   Операция — ;
647   Вызывает Tick_Switch()
```

<a id="sym-470459"></a>

## UTimecodeSynchronizer::Tick_Switch

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 651 · function

```
void UTimecodeSynchronizer::Tick_Switch()
```

AST · строки 651–682

```
653 Операция — #define CONDITIONALLY_CALL_TICK(TickFunc) {if (ShouldTick()) {TickFunc();}}
655 Выбор ветви — switch (State)
657   Ветка ESynchronizationState::Initializing
658     Выходит из ближайшего цикла или switch — break;
660   Ветка ESynchronizationState::PreRolling_WaitGenlockTimecodeProvider
661     Вызывает CONDITIONALLY_CALL_TICK(TickPreRolling_WaitGenlockTimecodeProvider)
662     Выходит из ближайшего цикла или switch — break;
664   Ветка ESynchronizationState::PreRolling_WaitReadiness
665     Вызывает CONDITIONALLY_CALL_TICK(TickPreRolling_WaitReadiness)
666     Выходит из ближайшего цикла или switch — break;
668   Ветка ESynchronizationState::PreRolling_Synchronizing
669     Вызывает CONDITIONALLY_CALL_TICK(TickPreRolling_Synchronizing)
670     Выходит из ближайшего цикла или switch — break;
672   Ветка ESynchronizationState::Synchronized
673     Вызывает CONDITIONALLY_CALL_TICK(Tick_Synchronized)
674     Выходит из ближайшего цикла или switch — break;
676   Ветка default
677     Вызывает SetTickEnabled(false)
678     Выходит из ближайшего цикла или switch — break;
681 Операция — #undef CONDITIONALLY_CALL_TICK
```

<a id="sym-470460"></a>

## UTimecodeSynchronizer::ShouldTick

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 684 · function

```
bool UTimecodeSynchronizer::ShouldTick()
```

AST · строки 684–687

```
686 Возвращает Tick_TestGenlock() && Tick_TestTimecode()
```

<a id="sym-470461"></a>

## UTimecodeSynchronizer::Tick_TestGenlock

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 689 · function

```
bool UTimecodeSynchronizer::Tick_TestGenlock()
```

AST · строки 689–718

```
691 Если (FrameRateSource == ETimecodeSynchronizationFrameRateSources::EngineCustomTimeStepFrameRate)
693   Если (RegisteredCustomTimeStep == nullptr)
695     Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "The registered Genlock source is invalid.")
696     Вызывает SwitchState(ESynchronizationState::Error)
697     Возвращает false
700   Если (GEngine->GetCustomTimeStep() != RegisteredCustomTimeStep)
702     Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "The registered Genlock source is not the Engine CustomTimeStep.")
703     Вызывает SwitchState(ESynchronizationState::Error)
704     Возвращает false
707   Объявляет — const ECustomTimeStepSynchronizationState SynchronizationState = RegisteredCustomTimeStep->GetSynchronizationState();
708   Если (SynchronizationState != ECustomTimeStepSynchronizationState::Synchronized && SynchronizationState != ECustomTimeStepSynchronizationState::Synchronizing)
710     Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "The Genlock source stopped while synchronizing.")
711     Вызывает SwitchState(ESynchronizationState::Error)
712     Возвращает false
715   Возвращает SynchronizationState == ECustomTimeStepSynchronizationState::Synchronized
717 Возвращает true
```

<a id="sym-470462"></a>

## UTimecodeSynchronizer::Tick_TestTimecode

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 720 · function

```
bool UTimecodeSynchronizer::Tick_TestTimecode()
```

AST · строки 720–765

```
722 Если (GEngine->GetTimecodeProvider() != this)
724   Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "The registered TimecodeProvider is not the Engine TimecodeProvider.")
725   Вызывает SwitchState(ESynchronizationState::Error)
726   Возвращает false
729 Если (TimecodeProviderType == ETimecodeSynchronizationTimecodeType::InputSource)
731   Если (!SynchronizedSources.IsValidIndex(ActiveMainSynchronizationTimecodedSourceIndex))
733     Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "The InputSource '%d' that we try to synchronize on is not valid.", ActiveMainSynchronizationTimecodedSourceIndex)
734     Вызывает SwitchState(ESynchronizationState::Error)
735     Возвращает false
738   Возвращает SynchronizedSources[ActiveMainSynchronizationTimecodedSourceIndex].IsReady()
740 Иначе
742   Если (CachedProxiedTimecodeProvider == nullptr)
744     Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "The TimecodeProvider became invalid while synchronizing.")
745     Вызывает SwitchState(ESynchronizationState::Error)
746     Возвращает false
749   Объявляет — const ETimecodeProviderSynchronizationState SynchronizationState = CachedProxiedTimecodeProvider->GetSynchronizationState();
750   Если (SynchronizationState != ETimecodeProviderSynchronizationState::Synchronized && SynchronizationState != ETimecodeProviderSynchronizationState::Synchronizing)
752     Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "The TimecodeProvider stopped while synchronizing.")
753     Вызывает SwitchState(ESynchronizationState::Error)
754     Возвращает false
757   Если (CachedProxiedTimecodeProvider->GetFrameRate() != GetFrameRate())
759     Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "The TimecodeProvider frame rate do not correspond to the specified frame rate.")
760     Вызывает SwitchState(ESynchronizationState::Error)
763   Возвращает SynchronizationState == ETimecodeProviderSynchronizationState::Synchronized
```

<a id="sym-470463"></a>

## UTimecodeSynchronizer::TickPreRolling_WaitGenlockTimecodeProvider

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 767 · function

```
void UTimecodeSynchronizer::TickPreRolling_WaitGenlockTimecodeProvider()
```

Передаёт управление SwitchState с аргументами ESynchronizationState::PreRolling_WaitReadiness. Сам вызов записан как отдельная инструкция.

AST · строки 767–770

```
769 Вызывает SwitchState(ESynchronizationState::PreRolling_WaitReadiness)
```

<a id="sym-470464"></a>

## UTimecodeSynchronizer::TickPreRolling_WaitReadiness

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 772 · function

```
void UTimecodeSynchronizer::TickPreRolling_WaitReadiness()
```

AST с фрагментами · строки 772–796

```
774 Объявляет — bool bAllSourceAreReady = true;
776 Перебор — for (const FTimecodeSynchronizerActiveTimecodedInputSource& InputSource : SynchronizedSources)
778   Если (InputSource.IsReady())
780     Объявляет — const FFrameRate SourceFrameRate = InputSource.GetFrameRate();
781     Если (!SourceFrameRate.IsMultipleOf(CachedSyncState.FrameRate) && !SourceFrameRate.IsFactorOf(CachedSyncState.FrameRate))
783       Вызывает UE_LOGF(LogTimecodeSynchronizer, Warning, "Source %ls doesn't have a frame rate common to TimecodeSynchronizer frame rate.", *InputSource.GetDisplayName())
786   Иначе
788     Записывает в bAllSourceAreReady значение false
792 Если (bAllSourceAreReady)
794   Вызывает SwitchState(ESynchronizationState::PreRolling_Synchronizing)
```

<a id="sym-470465"></a>

## UTimecodeSynchronizer::TickPreRolling_Synchronizing

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 798 · function

```
void UTimecodeSynchronizer::TickPreRolling_Synchronizing()
```

AST · строки 798–828

```
800 Объявляет — TimecodeSynchronizerPrivate::FTimecodeInputSourceValidator Validator(CachedSyncState, SynchronizedSources[0]);
801 Цикл — for (int32 i = 1; i < SynchronizedSources.Num(); ++i)
803   Вызывает Validator.UpdateFrameTimes(SynchronizedSources[i])
806 Если (Validator.AllSourcesAreValid())
808   Выбор ветви — switch (CachedSyncState.SyncMode)
810     Ветка ETimecodeSynchronizationSyncMode::Auto
811       Записывает в ActualFrameOffset значение Validator.CalculateOffsetNewest(CurrentProviderFrameTime) - AutoFrameOffset
812       Выходит из ближайшего цикла или switch — break;
814     Ветка ETimecodeSynchronizationSyncMode::AutoOldest
815       Записывает в ActualFrameOffset значение Validator.CalculateOffsetOldest(CurrentProviderFrameTime) + AutoFrameOffset
816       Выходит из ближайшего цикла или switch — break;
818     Ветка default
819       Записывает в ActualFrameOffset значение CachedSyncState.FrameOffset
820       Выходит из ближайшего цикла или switch — break;
823   Если (Validator.DoAllSourcesContainFrame(CalculateSyncTime()))
825     Вызывает SwitchState(ESynchronizationState::Synchronized)
```

<a id="sym-470466"></a>

## UTimecodeSynchronizer::Tick_Synchronized

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 830 · function

```
void UTimecodeSynchronizer::Tick_Synchronized()
```

AST · строки 830–858

```
833 Записывает в CurrentSystemFrameTime значение CalculateSyncTime()
834 Объявляет — const FFrameTime& UseFrameTime = CurrentSystemFrameTime.GetValue();
836 Если (CachedSyncState.RolloverFrame.IsSet())
838   Перебор — for (const FTimecodeSynchronizerActiveTimecodedInputSource& InputSource : SynchronizedSources)
840     Объявляет — const FTimecodeSourceState& SynchronizerRelativeState = InputSource.GetSynchronizerRelativeState();
841     Если (!UTimeSynchronizationSource::IsFrameBetweenWithRolloverModulus(UseFrameTime, SynchronizerRelativeState.OldestAvailableSample, SynchronizerRelativeState.NewestAvailableSample, CachedSyncState.RolloverFrame.GetValue()))
843       Вызывает UE_LOGF(LogTimecodeSynchronizer, Warning, "Source '%ls' doesn't have the timecode ready.", *InputSource.GetDisplayName())
847 Иначе
849   Перебор — for (const FTimecodeSynchronizerActiveTimecodedInputSource& InputSource : SynchronizedSources)
851     Объявляет — const FTimecodeSourceState& SynchronizerRelativeState = InputSource.GetSynchronizerRelativeState();
852     Если (SynchronizerRelativeState.OldestAvailableSample > UseFrameTime || UseFrameTime > SynchronizerRelativeState.NewestAvailableSample)
854       Вызывает UE_LOGF(LogTimecodeSynchronizer, Warning, "Source '%ls' doesn't have the timecode ready.", *InputSource.GetDisplayName())
```

<a id="sym-470467"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::UpdateSourceState

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 860 · function

```
const bool FTimecodeSynchronizerActiveTimecodedInputSource::UpdateSourceState(const FFrameRate & SynchronizerFrameRate)
```

AST · строки 860–885

```
862 Вызывает check(InputSource)
864 Записывает в bIsReady значение InputSource->IsReady() && InputSource->GetFrameRate().IsValid() && InputSource->GetFrameRate().Numerator > 0
866 Если (bIsReady)
868   Записывает в FrameRate значение InputSource->GetFrameRate()
870   Записывает в InputSourceState.NewestAvailableSample значение InputSource->GetNewestSampleTime()
871   Записывает в InputSourceState.OldestAvailableSample значение InputSource->GetOldestSampleTime()
873   Если (FrameRate != SynchronizerFrameRate)
875     Записывает в SynchronizerRelativeState.NewestAvailableSample значение FFrameRate::TransformTime(InputSourceState.NewestAvailableSample, FrameRate, SynchronizerFrameRate)
876     Записывает в SynchronizerRelativeState.OldestAvailableSample значение FFrameRate::TransformTime(InputSourceState.OldestAvailableSample, FrameRate, SynchronizerFrameRate)
878   Иначе
880     Записывает в SynchronizerRelativeState значение InputSourceState
884 Возвращает bIsReady
```

<a id="sym-470468"></a>

## UTimecodeSynchronizer::StartSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 887 · function

```
void UTimecodeSynchronizer::StartSources()
```

AST · строки 887–909

```
889 Объявляет — FTimeSynchronizationStartData StartData;
890 Записывает в CurrentSystemFrameTime значение StartData.StartFrame = CalculateSyncTime()
892 Вызывает FApp::SetCurrentFrameTime(GetDelayedQualifiedFrameTime())
894 Перебор — for (UTimeSynchronizationSource* InputSource : TimeSynchronizationInputSources)
896   Если (InputSource != nullptr)
898     Вызывает InputSource->Start(StartData)
902 Перебор — for (UTimeSynchronizationSource* InputSource : DynamicSources)
904   Если (InputSource != nullptr)
906     Вызывает InputSource->Start(StartData)
```

<a id="sym-470469"></a>

## UTimecodeSynchronizer::OpenSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 911 · function

```
void UTimecodeSynchronizer::OpenSources()
```

AST · строки 911–953

```
913 Объявляет — FTimeSynchronizationOpenData OpenData;
914 Записывает в OpenData.RolloverFrame значение CachedSyncState.RolloverFrame
915 Записывает в OpenData.SynchronizationFrameRate значение CachedSyncState.FrameRate
916 Цикл — for (int32 Index = 0; Index < TimeSynchronizationInputSources.Num(); ++Index)
918   Если (UTimeSynchronizationSource* InputSource = TimeSynchronizationInputSources[Index])
920     Если (InputSource->Open(OpenData))
922       Если (InputSource->bUseForSynchronization)
924         Объявляет — FTimecodeSynchronizerActiveTimecodedInputSource& NewSource = SynchronizedSources.Emplace_GetRef(InputSource);
925         Если (TimecodeProviderType == ETimecodeSynchronizationTimecodeType::InputSource && Index == MainSynchronizationSourceIndex)
927           Записывает в ActiveMainSynchronizationTimecodedSourceIndex значение SynchronizedSources.Num() - 1
930       Иначе
932         Вызывает NonSynchronizedSources.Emplace(InputSource)
935     Иначе
937       Вызывает UE_LOGF(LogTimecodeSynchronizer, Warning, "Source %d, could not be open.", Index)
943 Перебор — for (UTimeSynchronizationSource* InputSource : DynamicSources)
945   Если (InputSource != nullptr)
947     Если (InputSource->Open(OpenData))
949       Вызывает (InputSource->bUseForSynchronization ? SynchronizedSources : NonSynchronizedSources).Emplace(InputSource)
```

<a id="sym-470470"></a>

## UTimecodeSynchronizer::CloseSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 955 · function

```
void UTimecodeSynchronizer::CloseSources()
```

AST · строки 955–976

```
957 Перебор — for (UTimeSynchronizationSource* InputSource : TimeSynchronizationInputSources)
959   Если (InputSource != nullptr)
961     Вызывает InputSource->Close()
965 Перебор — for (UTimeSynchronizationSource* InputSource : DynamicSources)
967   Если (InputSource != nullptr)
969     Вызывает InputSource->Close()
973 Вызывает SynchronizedSources.Reset()
974 Вызывает NonSynchronizedSources.Reset()
975 Записывает в ActiveMainSynchronizationTimecodedSourceIndex значение INDEX_NONE
```

<a id="sym-470471"></a>

## UTimecodeSynchronizer::UpdateSourceStates

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 978 · function

```
void UTimecodeSynchronizer::UpdateSourceStates()
```

AST · строки 978–1040

```
981 Если (GFrameCounter != LastUpdatedSources)
983   Записывает в LastUpdatedSources значение GFrameCounter
988   Объявляет — const bool bTreatUnreadyAsError = (State > ESynchronizationState::PreRolling_WaitReadiness);
989   Объявляет — TArray<const FTimecodeSynchronizerActiveTimecodedInputSource*> UnreadySources;
990   Объявляет — TArray<const FTimecodeSynchronizerActiveTimecodedInputSource*> InvalidSources;
992   Объявляет — const FFrameRate FrameRate = GetFrameRate();
993   Перебор — for (FTimecodeSynchronizerActiveTimecodedInputSource& InputSource : SynchronizedSources)
995     Вызывает InputSource.UpdateSourceState(FrameRate)
996     Если (!InputSource.IsInputSourceValid())
998       Вызывает InvalidSources.Add(&InputSource)
1000     Иначе
1000       Если (!InputSource.IsReady())
1002         Вызывает UnreadySources.Add(&InputSource)
1007   Перебор — for (FTimecodeSynchronizerActiveTimecodedInputSource& InputSource : NonSynchronizedSources)
1009     Вызывает InputSource.UpdateSourceState(FrameRate)
1010     Если (!InputSource.IsInputSourceValid())
1012       Вызывает InvalidSources.Add(&InputSource)
1016   Объявляет — const FString StateString = SynchronizationStateToString(State);
1017   Если (InvalidSources.Num() > 0)
1019     Перебор — for (const FTimecodeSynchronizerActiveTimecodedInputSource* InvalidSource : InvalidSources)
1021       Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "Source '%ls' is not valid during State '%ls'", *(InvalidSource->GetDisplayName()), *StateString)
1027   Если (bTreatUnreadyAsError && UnreadySources.Num() > 0)
1029     Перебор — for (const FTimecodeSynchronizerActiveTimecodedInputSource* UnreadySource : UnreadySources)
1031       Вызывает UE_LOGF(LogTimecodeSynchronizer, Error, "Source '%ls' became unready during State '%ls'", *(UnreadySource->GetDisplayName()), *StateString)
1035   Если (InvalidSources.Num() > 0 || (bTreatUnreadyAsError && UnreadySources.Num() > 0))
1037     Вызывает SwitchState(ESynchronizationState::Error)
```

<a id="sym-470472"></a>

## UTimecodeSynchronizer::CalculateSyncTime

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizer.cpp, строка 1042 · function

```
FFrameTime UTimecodeSynchronizer::CalculateSyncTime()
```

AST · строки 1042–1052

```
1044 Если (CachedSyncState.RolloverFrame.IsSet())
1046   Возвращает UTimeSynchronizationSource::AddOffsetWithRolloverModulus(CurrentProviderFrameTime, ActualFrameOffset, CachedSyncState.RolloverFrame.GetValue())
1048 Иначе
1050   Возвращает CurrentProviderFrameTime + ActualFrameOffset
```

<a id="sym-470473"></a>

## FTimecodeSynchronizer::Exec

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizerModule.cpp, строка 19 · function

```
bool FTimecodeSynchronizer::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 19–37

```
21 Если (FParse::Command(&Cmd, TEXT("TimecodeSynchronizer")))
23   Если (FParse::Command(&Cmd, TEXT("Synchronization")))
25     Если (FParse::Command(&Cmd, TEXT("Start")))
27       Возвращает HandleStartSynchronization()
29     Иначе
29       Если (FParse::Command(&Cmd, TEXT("Stop")))
31         Возвращает HandleStopSynchronization()
33     Возвращает true
36 Возвращает false
```

<a id="sym-470474"></a>

## FTimecodeSynchronizer::HandleStartSynchronization

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizerModule.cpp, строка 40 · function

```
bool FTimecodeSynchronizer::HandleStartSynchronization()
```

AST · строки 40–51

```
42 Объявляет — TSoftObjectPtr<UTimecodeSynchronizer>& MediaAsset = UTimecodeSynchronizerProjectSettings::StaticClass()->GetDefaultObject<UTimecodeSynchronizerProjectSettings>()->DefaultTimecodeSynchronizer;
43 Если (!MediaAsset.IsNull())
45   Если (UTimecodeSynchronizer* Asset = MediaAsset.LoadSynchronous())
47     Вызывает Asset->StartSynchronization()
50 Возвращает true
```

<a id="sym-470475"></a>

## FTimecodeSynchronizer::HandleStopSynchronization

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizerModule.cpp, строка 53 · function

```
bool FTimecodeSynchronizer::HandleStopSynchronization()
```

AST · строки 53–64

```
55 Объявляет — TSoftObjectPtr<UTimecodeSynchronizer>& MediaAsset = UTimecodeSynchronizerProjectSettings::StaticClass()->GetDefaultObject<UTimecodeSynchronizerProjectSettings>()->DefaultTimecodeSynchronizer;
56 Если (!MediaAsset.IsNull())
58   Если (UTimecodeSynchronizer* Asset = MediaAsset.LoadSynchronous())
60     Вызывает Asset->StopSynchronization()
63 Возвращает true
```

<a id="sym-470476"></a>

## IMPLEMENT_MODULE

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Private/TimecodeSynchronizerModule.cpp, строка 69 · prototype

```
IMPLEMENT_MODULE(FTimecodeSynchronizer,TimecodeSynchronizer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-470477"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::FTimecodeSynchronizerActiveTimecodedInputSource

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 139 · function

```
FTimecodeSynchronizerActiveTimecodedInputSource::FTimecodeSynchronizerActiveTimecodedInputSource()
```

AST · строки 139–146

```
140 Инициализирует — : bIsReady(false) , bCanBeSynchronized(false) , TotalNumberOfSamples(0) , FrameRate(60, 1) , InputSource(nullptr)
145 Пустое тело функции.
```

<a id="sym-470478"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::FTimecodeSynchronizerActiveTimecodedInputSource

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 148 · function

```
FTimecodeSynchronizerActiveTimecodedInputSource::FTimecodeSynchronizerActiveTimecodedInputSource(UTimeSynchronizationSource * Source)
```

AST · строки 148–155

```
149 Инициализирует — : bIsReady(false) , bCanBeSynchronized(Source->bUseForSynchronization) , TotalNumberOfSamples(0) , FrameRate(60, 1) , InputSource(Source)
154 Пустое тело функции.
```

<a id="sym-470479"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::UpdateSourceState

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 158 · prototype

```
const bool FTimecodeSynchronizerActiveTimecodedInputSource::UpdateSourceState(const FFrameRate & SynchronizerFrameRate)
```

[Разбор связанной реализации](symbols-0471.md#sym-470467)

Комментарий исходника

```
Updates the internal state of this source, returning whether or not the source is ready (e.g. IsReady() == true).
```

<a id="sym-470480"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::GetInputSource

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 160 · function

```
const UTimeSynchronizationSource * FTimecodeSynchronizerActiveTimecodedInputSource::GetInputSource() const
```

AST · строки 160–163

```
162 Возвращает InputSource
```

<a id="sym-470481"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::IsInputSourceValid

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 165 · function

```
bool FTimecodeSynchronizerActiveTimecodedInputSource::IsInputSourceValid() const
```

Результат определяет оператор != для левого операнда nullptr и правого операнда InputSource.

AST · строки 165–168

```
167 Возвращает nullptr != InputSource
```

<a id="sym-470482"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::GetDisplayName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 170 · function

```
FString FTimecodeSynchronizerActiveTimecodedInputSource::GetDisplayName() const
```

Возвращает результат InputSource->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает InputSource->GetDisplayName()
```

<a id="sym-470483"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::IsReady

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 176 · function

```
bool FTimecodeSynchronizerActiveTimecodedInputSource::IsReady() const
```

AST · строки 176–179

```
178 Возвращает bIsReady
```

<a id="sym-470484"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::CanBeSynchronized

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 182 · function

```
bool FTimecodeSynchronizerActiveTimecodedInputSource::CanBeSynchronized() const
```

AST · строки 182–185

```
184 Возвращает bCanBeSynchronized
```

<a id="sym-470485"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::GetFrameRate

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 188 · function

```
const FFrameRate & FTimecodeSynchronizerActiveTimecodedInputSource::GetFrameRate() const
```

Границы Ctags · строки 188–191

```
190 Возвращает FrameRate
```

<a id="sym-470486"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::GetInputSourceState

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 194 · function

```
const FTimecodeSourceState & FTimecodeSynchronizerActiveTimecodedInputSource::GetInputSourceState() const
```

Границы Ctags · строки 194–197

```
196 Возвращает InputSourceState
```

<a id="sym-470487"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::GetSynchronizerRelativeState

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 200 · function

```
const FTimecodeSourceState & FTimecodeSynchronizerActiveTimecodedInputSource::GetSynchronizerRelativeState() const
```

Границы Ctags · строки 200–203

```
202 Возвращает SynchronizerRelativeState
```

<a id="sym-470488"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::FTimecodeSynchronizerActiveTimecodedInputSource

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 227 · prototype

```
FTimecodeSynchronizerActiveTimecodedInputSource::FTimecodeSynchronizerActiveTimecodedInputSource(const FTimecodeSynchronizerActiveTimecodedInputSource &)
```

Явное объявление · строки 227–227

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-470489"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::operator =

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 228 · prototype

```
FTimecodeSynchronizerActiveTimecodedInputSource & FTimecodeSynchronizerActiveTimecodedInputSource::operator =(const FTimecodeSynchronizerActiveTimecodedInputSource &)
```

Явное объявление · строки 228–228

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-470490"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::FTimecodeSynchronizerActiveTimecodedInputSource

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 229 · prototype

```
FTimecodeSynchronizerActiveTimecodedInputSource::FTimecodeSynchronizerActiveTimecodedInputSource(FTimecodeSynchronizerActiveTimecodedInputSource &&)
```

Явное объявление · строки 229–229

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-470491"></a>

## FTimecodeSynchronizerActiveTimecodedInputSource::operator =

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 230 · prototype

```
FTimecodeSynchronizerActiveTimecodedInputSource & FTimecodeSynchronizerActiveTimecodedInputSource::operator =(FTimecodeSynchronizerActiveTimecodedInputSource &&)
```

Явное объявление · строки 230–230

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-470492"></a>

## UTimecodeSynchronizer::UTimecodeSynchronizer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 265 · prototype

```
UTimecodeSynchronizer::UTimecodeSynchronizer()
```

[Разбор связанной реализации](symbols-0471.md#sym-470435)

<a id="sym-470493"></a>

## UTimecodeSynchronizer::BeginDestroy

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 268 · prototype

```
void UTimecodeSynchronizer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0471.md#sym-470436)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-470494"></a>

## UTimecodeSynchronizer::CanEditChange

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 270 · prototype

```
bool UTimecodeSynchronizer::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470437)

<a id="sym-470495"></a>

## UTimecodeSynchronizer::PostEditChangeChainProperty

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 271 · prototype

```
void UTimecodeSynchronizer::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0471.md#sym-470438)

<a id="sym-470496"></a>

## UTimecodeSynchronizer::GetQualifiedFrameTime

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 276 · prototype

```
FQualifiedFrameTime UTimecodeSynchronizer::GetQualifiedFrameTime() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470439)

Комментарий исходника

```
~ Begin TimecodeProvider Interface
```

<a id="sym-470497"></a>

## UTimecodeSynchronizer::GetSynchronizationState

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 277 · prototype

```
ETimecodeProviderSynchronizationState UTimecodeSynchronizer::GetSynchronizationState() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470443)

<a id="sym-470498"></a>

## UTimecodeSynchronizer::Initialize

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 278 · prototype

```
bool UTimecodeSynchronizer::Initialize(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0471.md#sym-470444)

<a id="sym-470499"></a>

## UTimecodeSynchronizer::Shutdown

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 279 · prototype

```
void UTimecodeSynchronizer::Shutdown(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0471.md#sym-470445)

<a id="sym-470500"></a>

## UTimecodeSynchronizer::GetTickableTickType

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 283 · function

```
ETickableTickType UTimecodeSynchronizer::GetTickableTickType() const
```

AST · строки 283–283

```
283 Возвращает ETickableTickType::Conditional
```

<a id="sym-470501"></a>

## UTimecodeSynchronizer::IsTickableWhenPaused

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 284 · function

```
bool UTimecodeSynchronizer::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 284–284

```
284 Возвращает true
```

<a id="sym-470502"></a>

## UTimecodeSynchronizer::IsTickableInEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 285 · function

```
bool UTimecodeSynchronizer::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 285–285

```
285 Возвращает true
```

<a id="sym-470503"></a>

## UTimecodeSynchronizer::IsTickable

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 286 · prototype

```
bool UTimecodeSynchronizer::IsTickable() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470453)

<a id="sym-470504"></a>

## UTimecodeSynchronizer::Tick

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 287 · prototype

```
void UTimecodeSynchronizer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0471.md#sym-470454)

<a id="sym-470505"></a>

## UTimecodeSynchronizer::GetStatId

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 288 · function

```
TStatId UTimecodeSynchronizer::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами TimecodeSynchronizer, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 288–288

```
288 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(TimecodeSynchronizer, STATGROUP_Tickables)
```

<a id="sym-470506"></a>

## UTimecodeSynchronizer::StartSynchronization

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 298 · prototype

```
bool UTimecodeSynchronizer::StartSynchronization()
```

[Разбор связанной реализации](symbols-0471.md#sym-470455)

Комментарий исходника

```
Starts the synchronization process. Does nothing if we're already synchronized, or attempting to synchronize.

@return True if the synchronization process was successfully started (or was previously started).
```

<a id="sym-470507"></a>

## UTimecodeSynchronizer::StopSynchronization

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 301 · prototype

```
void UTimecodeSynchronizer::StopSynchronization()
```

[Разбор связанной реализации](symbols-0471.md#sym-470456)

Комментарий исходника

```
Stops the synchronization process. Does nothing if we're not synchronized, or attempting to synchronize.
```

<a id="sym-470508"></a>

## UTimecodeSynchronizer::GetTimecodedSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 304 · function

```
const TArray<FTimecodeSynchronizerActiveTimecodedInputSource> & UTimecodeSynchronizer::GetTimecodedSources() const
```

Возвращает результат GetSynchronizedSources без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 304–304

```
304 Возвращает GetSynchronizedSources()
```

<a id="sym-470509"></a>

## UTimecodeSynchronizer::GetSynchronizationSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 307 · function

```
const TArray<FTimecodeSynchronizerActiveTimecodedInputSource> & UTimecodeSynchronizer::GetSynchronizationSources() const
```

Возвращает результат GetNonSynchronizedSources без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 307–307

```
307 Возвращает GetNonSynchronizedSources()
```

<a id="sym-470510"></a>

## UTimecodeSynchronizer::GetSynchronizedSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 310 · function

```
const TArray<FTimecodeSynchronizerActiveTimecodedInputSource> & UTimecodeSynchronizer::GetSynchronizedSources() const
```

Границы Ctags · строки 310–310

```
310 Возвращает SynchronizedSources
```

<a id="sym-470511"></a>

## UTimecodeSynchronizer::GetNonSynchronizedSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 313 · function

```
const TArray<FTimecodeSynchronizerActiveTimecodedInputSource> & UTimecodeSynchronizer::GetNonSynchronizedSources() const
```

Границы Ctags · строки 313–313

```
313 Возвращает NonSynchronizedSources
```

<a id="sym-470512"></a>

## UTimecodeSynchronizer::GetActiveMainSynchronizationTimecodedSourceIndex

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 316 · function

```
int32 UTimecodeSynchronizer::GetActiveMainSynchronizationTimecodedSourceIndex() const
```

AST · строки 316–316

```
316 Возвращает MainSynchronizationSourceIndex
```

<a id="sym-470513"></a>

## UTimecodeSynchronizer::DECLARE_EVENT_OneParam

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 323 · function

```
UTimecodeSynchronizer::DECLARE_EVENT_OneParam(UTimecodeSynchronizer,FOnTimecodeSynchronizationEvent,ETimecodeSynchronizationEvent)
```

Границы Ctags · строки 323–327

```
326 Возвращает SynchronizationEvent
```

<a id="sym-470514"></a>

## UTimecodeSynchronizer::AddRuntimeTimeSynchronizationSource

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 339 · prototype

```
void UTimecodeSynchronizer::AddRuntimeTimeSynchronizationSource(UTimeSynchronizationSource * Source)
```

[Разбор связанной реализации](symbols-0471.md#sym-470457)

Комментарий исходника

```
Adds a "runtime" source to the synchronizer.
These sources can only be added from StartSynchronization callback, and will automatically
be removed once synchronization has stopped (or failed).

While the synchronization process is active, it's guaranteed that the TimecodeSynchronizer
will keep a hard reference to the source.

Sources added this way should be added every time the StartSynchronization event is fired.
```

<a id="sym-470515"></a>

## UTimecodeSynchronizer::GetCurrentSystemFrameTime

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 346 · function

```
FFrameTime UTimecodeSynchronizer::GetCurrentSystemFrameTime() const
```

AST · строки 346–356

```
348 Если (CurrentSystemFrameTime.IsSet())
350   Возвращает CurrentSystemFrameTime.GetValue()
352 Иначе
354   Возвращает FFrameTime()
```

<a id="sym-470516"></a>

## UTimecodeSynchronizer::SynchronizationStateToString

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 373 · function

```
FString UTimecodeSynchronizer::SynchronizationStateToString(ESynchronizationState InState)
```

AST · строки 373–401

```
375 Выбор ветви — switch (InState)
377   Ветка ESynchronizationState::None
378     Возвращает FString(TEXT("None"))
380   Ветка ESynchronizationState::Initializing
381     Возвращает FString(TEXT("Initializing"))
383   Ветка ESynchronizationState::PreRolling_WaitGenlockTimecodeProvider
384     Возвращает FString(TEXT("WaitGenlockTimecodeProvider"))
386   Ветка ESynchronizationState::PreRolling_WaitReadiness
387     Возвращает FString(TEXT("WaitReadiness"))
389   Ветка ESynchronizationState::PreRolling_Synchronizing
390     Возвращает FString(TEXT("Synchronizing"))
392   Ветка ESynchronizationState::Synchronized
393     Возвращает FString(TEXT("Synchronized"))
395   Ветка ESynchronizationState::Error
396     Возвращает FString(TEXT("Error"))
398   Ветка default
399     Возвращает FString::Printf(TEXT("Invalid State %d"), static_cast<int32>(InState))
```

<a id="sym-470517"></a>

## UTimecodeSynchronizer::OnTimecodeProviderChanged

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 404 · prototype

```
void UTimecodeSynchronizer::OnTimecodeProviderChanged()
```

[Разбор связанной реализации](symbols-0471.md#sym-470451)

Комментарий исходника

```
Callback when the engine's TimecodeProvider changed.
```

<a id="sym-470518"></a>

## UTimecodeSynchronizer::SetTickEnabled

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 407 · prototype

```
void UTimecodeSynchronizer::SetTickEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0471.md#sym-470452)

Комментарий исходника

```
Registers asset to MediaModule tick
```

<a id="sym-470519"></a>

## UTimecodeSynchronizer::Tick_Switch

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 410 · prototype

```
void UTimecodeSynchronizer::Tick_Switch()
```

[Разбор связанной реализации](symbols-0471.md#sym-470459)

Комментарий исходника

```
Switches on current state and ticks it
```

<a id="sym-470520"></a>

## UTimecodeSynchronizer::ShouldTick

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 412 · prototype

```
bool UTimecodeSynchronizer::ShouldTick()
```

[Разбор связанной реализации](symbols-0471.md#sym-470460)

<a id="sym-470521"></a>

## UTimecodeSynchronizer::Tick_TestGenlock

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 415 · prototype

```
bool UTimecodeSynchronizer::Tick_TestGenlock()
```

[Разбор связанной реализации](symbols-0471.md#sym-470461)

Комментарий исходника

```
Test if the genlock & timecode provider are properly setup
```

<a id="sym-470522"></a>

## UTimecodeSynchronizer::Tick_TestTimecode

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 416 · prototype

```
bool UTimecodeSynchronizer::Tick_TestTimecode()
```

[Разбор связанной реализации](symbols-0471.md#sym-470462)

<a id="sym-470523"></a>

## UTimecodeSynchronizer::TickPreRolling_WaitGenlockTimecodeProvider

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 419 · prototype

```
void UTimecodeSynchronizer::TickPreRolling_WaitGenlockTimecodeProvider()
```

[Разбор связанной реализации](symbols-0471.md#sym-470463)

Комментарий исходника

```
Process PreRolling_WaitGenlockTimecodeProvider state.
```

<a id="sym-470524"></a>

## UTimecodeSynchronizer::TickPreRolling_WaitReadiness

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 422 · prototype

```
void UTimecodeSynchronizer::TickPreRolling_WaitReadiness()
```

[Разбор связанной реализации](symbols-0471.md#sym-470464)

Комментарий исходника

```
Process PreRolling_WaitReadiness state.
```

<a id="sym-470525"></a>

## UTimecodeSynchronizer::TickPreRolling_Synchronizing

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 425 · prototype

```
void UTimecodeSynchronizer::TickPreRolling_Synchronizing()
```

[Разбор связанной реализации](symbols-0471.md#sym-470465)

Комментарий исходника

```
Process PreRolling_Synchronizing state.
```

<a id="sym-470526"></a>

## UTimecodeSynchronizer::Tick_Synchronized

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 428 · prototype

```
void UTimecodeSynchronizer::Tick_Synchronized()
```

[Разбор связанной реализации](symbols-0471.md#sym-470466)

Комментарий исходника

```
Process Synchronized state.
```

<a id="sym-470527"></a>

## UTimecodeSynchronizer::Register

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 431 · prototype

```
void UTimecodeSynchronizer::Register()
```

[Разбор связанной реализации](symbols-0471.md#sym-470449)

Комментарий исходника

```
Register TimecodeSynchronizer as the TimecodeProvider
```

<a id="sym-470528"></a>

## UTimecodeSynchronizer::Unregister

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 434 · prototype

```
void UTimecodeSynchronizer::Unregister()
```

[Разбор связанной реализации](symbols-0471.md#sym-470450)

Комментарий исходника

```
Unregister TimecodeSynchronizer as the TimecodeProvider
```

<a id="sym-470529"></a>

## UTimecodeSynchronizer::OpenSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 436 · prototype

```
void UTimecodeSynchronizer::OpenSources()
```

[Разбор связанной реализации](symbols-0471.md#sym-470469)

<a id="sym-470530"></a>

## UTimecodeSynchronizer::StartSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 437 · prototype

```
void UTimecodeSynchronizer::StartSources()
```

[Разбор связанной реализации](symbols-0471.md#sym-470468)

<a id="sym-470531"></a>

## UTimecodeSynchronizer::CloseSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 438 · prototype

```
void UTimecodeSynchronizer::CloseSources()
```

[Разбор связанной реализации](symbols-0471.md#sym-470470)

<a id="sym-470532"></a>

## UTimecodeSynchronizer::UpdateSourceStates

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 441 · prototype

```
void UTimecodeSynchronizer::UpdateSourceStates()
```

[Разбор связанной реализации](symbols-0471.md#sym-470471)

Комментарий исходника

```
Updates and caches the state of the sources.
```

<a id="sym-470533"></a>

## UTimecodeSynchronizer::CalculateSyncTime

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 442 · prototype

```
FFrameTime UTimecodeSynchronizer::CalculateSyncTime()
```

[Разбор связанной реализации](symbols-0471.md#sym-470472)

<a id="sym-470534"></a>

## UTimecodeSynchronizer::GetTimecodeInternal

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 444 · prototype

```
FTimecode UTimecodeSynchronizer::GetTimecodeInternal() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470440)

<a id="sym-470535"></a>

## UTimecodeSynchronizer::GetFrameRateInternal

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 445 · prototype

```
FFrameRate UTimecodeSynchronizer::GetFrameRateInternal() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470442)

<a id="sym-470536"></a>

## UTimecodeSynchronizer::IsSynchronizing

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 447 · prototype

```
bool UTimecodeSynchronizer::IsSynchronizing() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470446)

<a id="sym-470537"></a>

## UTimecodeSynchronizer::IsSynchronized

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 448 · prototype

```
bool UTimecodeSynchronizer::IsSynchronized() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470447)

<a id="sym-470538"></a>

## UTimecodeSynchronizer::IsError

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 449 · prototype

```
bool UTimecodeSynchronizer::IsError() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470448)

<a id="sym-470539"></a>

## UTimecodeSynchronizer::SwitchState

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 452 · prototype

```
void UTimecodeSynchronizer::SwitchState(const ESynchronizationState NewState)
```

[Разбор связанной реализации](symbols-0471.md#sym-470458)

Комментарий исходника

```
Changes internal state and execute it if required
```

<a id="sym-470540"></a>

## UTimecodeSynchronizer::GetProviderFrameTime

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizer.h, строка 454 · prototype

```
FFrameTime UTimecodeSynchronizer::GetProviderFrameTime() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470441)

<a id="sym-470541"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizerModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTimecodeSynchronizer,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-470542"></a>

## ITimecodeSynchronizerModule::Get

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizerModule.h, строка 22 · function

```
ITimecodeSynchronizerModule & ITimecodeSynchronizerModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<ITimecodeSynchronizerModule>(TIMECODESYNCHRONIZER_MODULE_NAME)
```

<a id="sym-470543"></a>

## ITimecodeSynchronizerModule::IsAvailable

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizerModule.h, строка 31 · function

```
bool ITimecodeSynchronizerModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded(TIMECODESYNCHRONIZER_MODULE_NAME)
```

<a id="sym-470544"></a>

## UTimecodeSynchronizerProjectSettings::UTimecodeSynchronizerProjectSettings

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizerProjectSettings.h, строка 23 · function

```
UTimecodeSynchronizerProjectSettings::UTimecodeSynchronizerProjectSettings()
```

AST · строки 23–25

```
24 Инициализирует — : bDisplayInToolbar(false)
25 Пустое тело функции.
```

<a id="sym-470545"></a>

## UTimecodeSynchronizerProjectSettings::PostEditChangeProperty

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/Public/TimecodeSynchronizerProjectSettings.h, строка 36 · function

```
void UTimecodeSynchronizerProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 36–44

```
38 Если (GET_MEMBER_NAME_CHECKED(ThisClass, DefaultTimecodeSynchronizer) == PropertyChangedEvent.GetPropertyName())
40   Вызывает OnDefaultTimecodeSynchronizerChanged.Broadcast()
43 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-470546"></a>

## FTimecodeSynchronizerEditorToolkit::CreateEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 37 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<FTimecodeSynchronizerEditorToolkit> FTimecodeSynchronizerEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UTimecodeSynchronizer * InTimecodeSynchronizer)
```

AST · строки 37–42

```
39 Объявляет — TSharedRef<FTimecodeSynchronizerEditorToolkit> NewEditor(new FTimecodeSynchronizerEditorToolkit());
40 Вызывает NewEditor->InitTimecodeSynchronizerEditor(Mode, InitToolkitHost, InTimecodeSynchronizer)
41 Возвращает NewEditor
```

<a id="sym-470547"></a>

## FTimecodeSynchronizerEditorToolkit::InitTimecodeSynchronizerEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 44 · function

```
void FTimecodeSynchronizerEditorToolkit::InitTimecodeSynchronizerEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UTimecodeSynchronizer * InTimecodeSynchronizer)
```

AST · строки 44–121

```
46 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddRaw(this, &FTimecodeSynchronizerEditorToolkit::HandleAssetPostImport)
48 Объявляет — FDetailsViewArgs DetailsViewArgs;
49 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
50 Записывает в DetailsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs)
51 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout(TimecodeSynchronizerEditorToolkit::Layout) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.9f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.5f) ->Split ( // Source display FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(TimecodeSynchronizerEditorToolkit::SourceViewerTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.4f) ->Split ( FTabManager::NewStack() ->AddTab(TimecodeSynchronizerEditorToolkit::PropertiesTabId, ETabState::OpenedTab) ) ) ) ) );
86 Вызывает InTimecodeSynchronizer->OnSynchronizationEvent().AddSP(this, &FTimecodeSynchronizerEditorToolkit::HandleSynchronizationEvent)
88 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
89 Объявляет — const bool bCreateDefaultToolbar = true;
90 Вызывает Super::InitAssetEditor(Mode, InitToolkitHost, TimecodeSynchronizerEditorToolkit::AppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InTimecodeSynchronizer)
92 Вызывает ExtendToolBar()
95 Объявляет — TArray<UObject*> ObjectsToEditInDetailsView;
96 Вызывает ObjectsToEditInDetailsView.Add(InTimecodeSynchronizer)
99 Перебор — for (UObject* ObjectToEditInDetailsView : ObjectsToEditInDetailsView)
101   Вызывает ObjectToEditInDetailsView->SetFlags(RF_Transactional)
104 Если (DetailsView.IsValid())
107   Вызывает DetailsView->SetObjects(ObjectsToEditInDetailsView)
108   Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate ( FIsPropertyEditingEnabled::CreateLambda([&] { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState(); return State == ETimecodeProviderSynchronizationState::Closed; } return false; }) )
```

<a id="sym-470548"></a>

## FTimecodeSynchronizerEditorToolkit::InitTimecodeSynchronizerEditor::__anon9ba6dd300102

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 111 · function

```
FTimecodeSynchronizerEditorToolkit::InitTimecodeSynchronizerEditor::__anon9ba6dd300102
```

Лямбда AST · строки 111–118

```
110 Захват лямбды — [&]
112 Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
114   Объявляет — ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState();
115   Возвращает State == ETimecodeProviderSynchronizationState::Closed
117 Возвращает false
```

<a id="sym-470549"></a>

## FTimecodeSynchronizerEditorToolkit::~FTimecodeSynchronizerEditorToolkit

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 123 · function

```
FTimecodeSynchronizerEditorToolkit::~FTimecodeSynchronizerEditorToolkit()
```

AST · строки 123–130

```
125 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
126 Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
128   Вызывает Asset->OnSynchronizationEvent().RemoveAll(this)
```

<a id="sym-470550"></a>

## FTimecodeSynchronizerEditorToolkit::GetToolkitFName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 132 · function

```
FName FTimecodeSynchronizerEditorToolkit::GetToolkitFName() const
```

AST · строки 132–135

```
134 Возвращает TimecodeSynchronizerEditorToolkit::AppIdentifier
```

<a id="sym-470551"></a>

## FTimecodeSynchronizerEditorToolkit::GetBaseToolkitName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 137 · function

```
FText FTimecodeSynchronizerEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Timecode Synchronizer Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает LOCTEXT("AppLabel", "Timecode Synchronizer Editor")
```

<a id="sym-470552"></a>

## FTimecodeSynchronizerEditorToolkit::GetToolkitName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 142 · function

```
FText FTimecodeSynchronizerEditorToolkit::GetToolkitName() const
```

AST · строки 142–153

```
144 Объявляет — const UObject* EditingObject = GetEditingObject();
146 Объявляет — const bool bDirtyState = EditingObject->GetOutermost()->IsDirty();
148 Объявляет — FFormatNamedArguments Args;
149 Вызывает Args.Add(TEXT("ToolkitName"), GetBaseToolkitName())
150 Вызывает Args.Add(TEXT("ObjectName"), FText::FromString(EditingObject->GetName()))
151 Вызывает Args.Add(TEXT("DirtyState"), bDirtyState ? FText::FromString(TEXT("*")) : FText::GetEmpty())
152 Возвращает FText::Format(LOCTEXT("ToolkitTitle", "{ObjectName}{DirtyState} - {ToolkitName}"), Args)
```

<a id="sym-470553"></a>

## FTimecodeSynchronizerEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 155 · function

```
FString FTimecodeSynchronizerEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 155–158

```
157 Возвращает LOCTEXT("WorldCentricTabPrefix", "TimecodeSynchronizer ").ToString()
```

<a id="sym-470554"></a>

## FTimecodeSynchronizerEditorToolkit::GetWorldCentricTabColorScale

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 160 · function

```
FLinearColor FTimecodeSynchronizerEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.2f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FLinearColor(0.0f, 0.0f, 0.2f, 0.5f)
```

<a id="sym-470555"></a>

## FTimecodeSynchronizerEditorToolkit::RegisterTabSpawners

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 165 · function

```
void FTimecodeSynchronizerEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 165–185

```
167 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_TimecodeSynchronizerEditor", "Timecode Synchronizer Editor"))
169 Вызывает Super::RegisterTabSpawners(InTabManager)
171 Вызывает InTabManager->RegisterTabSpawner(TimecodeSynchronizerEditorToolkit::PropertiesTabId, FOnSpawnTab::CreateSP(this, &FTimecodeSynchronizerEditorToolkit::SpawnPropertiesTab)) .SetDisplayName(LOCTEXT("PropertiesTab", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
176 Вызывает InTabManager->RegisterTabSpawner(TimecodeSynchronizerEditorToolkit::SourceViewerTabId, FOnSpawnTab::CreateSP(this, &FTimecodeSynchronizerEditorToolkit::SpawnSourceViewerTab)) .SetDisplayName(LOCTEXT("SourceViewerTab", "Sources")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
181 Вызывает InTabManager->RegisterTabSpawner(TimecodeSynchronizerEditorToolkit::SynchronizerWidgetTabId, FOnSpawnTab::CreateSP(this, &FTimecodeSynchronizerEditorToolkit::SpawnSynchronizerWidgetTab)) .SetDisplayName(LOCTEXT("SynchronizationTab", "Synchronization")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FTimecodeSynchronizerEditorStyle::GetStyleSetName(), "SynchronizationWidget.small"))
```

<a id="sym-470556"></a>

## FTimecodeSynchronizerEditorToolkit::UnregisterTabSpawners

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 187 · function

```
void FTimecodeSynchronizerEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 187–193

```
189 Вызывает Super::UnregisterTabSpawners(InTabManager)
191 Вызывает InTabManager->UnregisterTabSpawner(TimecodeSynchronizerEditorToolkit::PropertiesTabId)
192 Вызывает InTabManager->UnregisterTabSpawner(TimecodeSynchronizerEditorToolkit::SourceViewerTabId)
```

<a id="sym-470557"></a>

## FTimecodeSynchronizerEditorToolkit::GetTimecodeSynchronizer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 195 · function

```
UTimecodeSynchronizer * FTimecodeSynchronizerEditorToolkit::GetTimecodeSynchronizer() const
```

AST · строки 195–198

```
197 Возвращает Cast<UTimecodeSynchronizer>(GetEditingObject())
```

<a id="sym-470558"></a>

## FTimecodeSynchronizerEditorToolkit::SpawnPropertiesTab

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 200 · function

```
TSharedRef<SDockTab> FTimecodeSynchronizerEditorToolkit::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

AST · строки 200–254

```
202 Вызывает check(Args.GetTabId() == TimecodeSynchronizerEditorToolkit::PropertiesTabId)
204 Возвращает SNew(SDockTab) .Label(LOCTEXT("GenericDetailsTitle", "Details")) .TabColorScale(GetTabColorScale()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SProgressBar) .ToolTipText(LOCTEXT("BufferingTooltip", "Buffering...")) .Visibility_Lambda([this]() -> EVisibility { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState(); return State == ETimecodeProviderSynchronizationState::Synchronizing ? EVisibility::Visible : EVisibility::Hidden; } return EVisibility::Hidden; }) ] + SOverlay::Slot() [ SNew(SColorBlock) .Color(this, &FTimecodeSynchronizerEditorToolkit::GetProgressColor) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .Visibility_Lambda([this]() -> EVisibility { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState(); return State == ETimecodeProviderSynchronizationState::Synchronizing ? EVisibility::Hidden : EVisibility::Visible; } return EVisibility::Hidden; }) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ DetailsView.ToSharedRef() ] ]
```

<a id="sym-470559"></a>

## FTimecodeSynchronizerEditorToolkit::SpawnPropertiesTab::__anon9ba6dd300202

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 220 · function

```
EVisibility FTimecodeSynchronizerEditorToolkit::SpawnPropertiesTab::__anon9ba6dd300202()
```

Лямбда AST · строки 220–227

```
219 Захват лямбды — [this]
221 Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
223   Объявляет — ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState();
224   Возвращает State == ETimecodeProviderSynchronizationState::Synchronizing ? EVisibility::Visible : EVisibility::Hidden
226 Возвращает EVisibility::Hidden
```

<a id="sym-470560"></a>

## FTimecodeSynchronizerEditorToolkit::SpawnPropertiesTab::__anon9ba6dd300302

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 235 · function

```
EVisibility FTimecodeSynchronizerEditorToolkit::SpawnPropertiesTab::__anon9ba6dd300302()
```

Лямбда AST · строки 235–242

```
234 Захват лямбды — [this]
236 Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
238   Объявляет — ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState();
239   Возвращает State == ETimecodeProviderSynchronizationState::Synchronizing ? EVisibility::Hidden : EVisibility::Visible
241 Возвращает EVisibility::Hidden
```

<a id="sym-470561"></a>

## FTimecodeSynchronizerEditorToolkit::SpawnSourceViewerTab

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 256 · function

```
TSharedRef<SDockTab> FTimecodeSynchronizerEditorToolkit::SpawnSourceViewerTab(const FSpawnTabArgs & Args)
```

AST · строки 256–268

```
258 Вызывает check(Args.GetTabId() == TimecodeSynchronizerEditorToolkit::SourceViewerTabId)
260 Объявляет — TSharedPtr<SWidget> TabWidget = SNew(STimecodeSynchronizerSourceViewer, *GetTimecodeSynchronizer());
262 Возвращает SNew(SDockTab) .Label(LOCTEXT("GenericSourceViewerTitle", "Sources")) .TabColorScale(GetTabColorScale()) [ TabWidget.ToSharedRef() ]
```

<a id="sym-470562"></a>

## FTimecodeSynchronizerEditorToolkit::SpawnSynchronizerWidgetTab

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 270 · function

```
TSharedRef<SDockTab> FTimecodeSynchronizerEditorToolkit::SpawnSynchronizerWidgetTab(const FSpawnTabArgs & Args)
```

AST · строки 270–286

```
272 Вызывает check(Args.GetTabId() == TimecodeSynchronizerEditorToolkit::SynchronizerWidgetTabId)
274 Объявляет — TSharedPtr<SWidget> TabWidget = SNew(STimecodeSynchronizerWidget, *GetTimecodeSynchronizer());
276 Возвращает SNew(SDockTab) .Label(LOCTEXT("SynchronizerWidget", "Synchronization")) .TabColorScale(GetTabColorScale()) [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ TabWidget.ToSharedRef() ] ]
```

<a id="sym-470563"></a>

## FTimecodeSynchronizerEditorToolkit::HandleAssetPostImport

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 288 · function

```
void FTimecodeSynchronizerEditorToolkit::HandleAssetPostImport(UFactory * InFactory,UObject * InObject)
```

AST · строки 288–297

```
290 Если (GetEditingObject() == InObject)
293   Объявляет — TArray<UObject*> PostImportedEditingObjects;
294   Вызывает PostImportedEditingObjects.Add(InObject)
295   Вызывает DetailsView->SetObjects(PostImportedEditingObjects)
```

<a id="sym-470564"></a>

## FTimecodeSynchronizerEditorToolkit::ExtendToolBar

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 299 · function

```
void FTimecodeSynchronizerEditorToolkit::ExtendToolBar()
```

AST · строки 299–368

```
301 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
302 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([&](FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("TimecodeSynchronizer"); { ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([&]() { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { Asset->StartSynchronization(); } }), FCanExecuteAction::CreateLambda([&]() { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState(); return State == ETimecodeProviderSynchronizationState::Closed || State == ETimecodeProviderSynchronizationState::Error; } return false; }), FIsActionChecked() ), NAME_None, LOCTEXT("PreRoll", "Start Synchronization"), LOCTEXT("PreRoll_ToolTip", "Start all medias and synchronize them."), FSlateIcon(FTimecodeSynchronizerEditorStyle::GetStyleSetName(), "Synchronized") ); ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([&]() { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { Asset->StopSynchronization(); } }), FCanExecuteAction::CreateLambda([&]() { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState(); return State == ETimecodeProviderSynchronizationState::Synchronizing || State == ETimecodeProviderSynchronizationState::Synchronized; } return false; }), FIsActionChecked() ), NAME_None, LOCTEXT("StopPreRoll", "Stop Synchronization"), LOCTEXT("StopPreRoll_ToolTip", "Stop all medias and remove the genlock (if enabled)."), FSlateIcon(FTimecodeSynchronizerEditorStyle::GetStyleSetName(), "Stop") ); } ToolbarBuilder.EndSection(); }) )
365 Вызывает AddToolbarExtender(ToolbarExtender)
367 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-470565"></a>

## FTimecodeSynchronizerEditorToolkit::ExtendToolBar::__anon9ba6dd300402

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 307 · function

```
FTimecodeSynchronizerEditorToolkit::ExtendToolBar::__anon9ba6dd300402(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 307–363

```
306 Захват лямбды — [&]
308 Вызывает ToolbarBuilder.BeginSection("TimecodeSynchronizer")
310 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([&]() { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { Asset->StartSynchronization(); } }), FCanExecuteAction::CreateLambda([&]() { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState(); return State == ETimecodeProviderSynchronizationState::Closed || State == ETimecodeProviderSynchronizationState::Error; } return false; }), FIsActionChecked() ), NAME_None, LOCTEXT("PreRoll", "Start Synchronization"), LOCTEXT("PreRoll_ToolTip", "Start all medias and synchronize them."), FSlateIcon(FTimecodeSynchronizerEditorStyle::GetStyleSetName(), "Synchronized") )
336 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([&]() { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { Asset->StopSynchronization(); } }), FCanExecuteAction::CreateLambda([&]() { if (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer()) { ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState(); return State == ETimecodeProviderSynchronizationState::Synchronizing || State == ETimecodeProviderSynchronizationState::Synchronized; } return false; }), FIsActionChecked() ), NAME_None, LOCTEXT("StopPreRoll", "Stop Synchronization"), LOCTEXT("StopPreRoll_ToolTip", "Stop all medias and remove the genlock (if enabled)."), FSlateIcon(FTimecodeSynchronizerEditorStyle::GetStyleSetName(), "Stop") )
362 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-470566"></a>

## FTimecodeSynchronizerEditorToolkit::ExtendToolBar::__anon9ba6dd300402::__anon9ba6dd300502

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 313 · function

```
FTimecodeSynchronizerEditorToolkit::ExtendToolBar::__anon9ba6dd300402::__anon9ba6dd300502()
```

Лямбда AST · строки 313–318

```
312 Захват лямбды — [&]
314 Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
316   Вызывает Asset->StartSynchronization()
```

<a id="sym-470567"></a>

## FTimecodeSynchronizerEditorToolkit::ExtendToolBar::__anon9ba6dd300402::__anon9ba6dd300602

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 320 · function

```
FTimecodeSynchronizerEditorToolkit::ExtendToolBar::__anon9ba6dd300402::__anon9ba6dd300602()
```

Лямбда AST · строки 320–327

```
319 Захват лямбды — [&]
321 Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
323   Объявляет — ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState();
324   Возвращает State == ETimecodeProviderSynchronizationState::Closed || State == ETimecodeProviderSynchronizationState::Error
326 Возвращает false
```

<a id="sym-470568"></a>

## FTimecodeSynchronizerEditorToolkit::ExtendToolBar::__anon9ba6dd300402::__anon9ba6dd300702

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 339 · function

```
FTimecodeSynchronizerEditorToolkit::ExtendToolBar::__anon9ba6dd300402::__anon9ba6dd300702()
```

Лямбда AST · строки 339–344

```
338 Захват лямбды — [&]
340 Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
342   Вызывает Asset->StopSynchronization()
```

<a id="sym-470569"></a>

## FTimecodeSynchronizerEditorToolkit::ExtendToolBar::__anon9ba6dd300402::__anon9ba6dd300802

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 346 · function

```
FTimecodeSynchronizerEditorToolkit::ExtendToolBar::__anon9ba6dd300402::__anon9ba6dd300802()
```

Лямбда AST · строки 346–353

```
345 Захват лямбды — [&]
347 Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
349   Объявляет — ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState();
350   Возвращает State == ETimecodeProviderSynchronizationState::Synchronizing || State == ETimecodeProviderSynchronizationState::Synchronized
352 Возвращает false
```

<a id="sym-470570"></a>

## FTimecodeSynchronizerEditorToolkit::GetProgressColor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 370 · function

```
FLinearColor FTimecodeSynchronizerEditorToolkit::GetProgressColor() const
```

AST · строки 370–388

```
372 Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
374   Объявляет — ETimecodeProviderSynchronizationState State = Asset->GetSynchronizationState();
375   Выбор ветви — switch(State)
377     Ветка ETimecodeProviderSynchronizationState::Error
378       Возвращает FColor::Red
379     Ветка ETimecodeProviderSynchronizationState::Closed
380       Возвращает FColor::Black
381     Ветка ETimecodeProviderSynchronizationState::Synchronized
382       Возвращает FColor::Green
383     Ветка ETimecodeProviderSynchronizationState::Synchronizing
384       Возвращает FColor::Yellow
387 Возвращает FColor::Black
```

<a id="sym-470571"></a>

## FTimecodeSynchronizerEditorToolkit::HandleSynchronizationEvent

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 390 · function

```
void FTimecodeSynchronizerEditorToolkit::HandleSynchronizationEvent(ETimecodeSynchronizationEvent Event)
```

AST · строки 390–402

```
392 Если (Event == ETimecodeSynchronizationEvent::SynchronizationFailed)
394   Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
396     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("FailedError", "Failed to synchronize. Check Output Log for details!"));
398     Записывает в NotificationInfo.ExpireDuration значение 2.0f
399     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-470572"></a>

## FTimecodeSynchronizerEditorToolkit::RemoveEditingObject

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.cpp, строка 404 · function

```
void FTimecodeSynchronizerEditorToolkit::RemoveEditingObject(UObject * Object)
```

AST · строки 404–414

```
406 Если (UTimecodeSynchronizer* Asset = GetTimecodeSynchronizer())
408   Если (Asset == Object)
410     Вызывает Asset->OnSynchronizationEvent().RemoveAll(this)
413 Вызывает Super::RemoveEditingObject(Object)
```

<a id="sym-470573"></a>

## FTimecodeSynchronizerEditorToolkit::CreateEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 21 · prototype

```
TSharedRef<FTimecodeSynchronizerEditorToolkit> FTimecodeSynchronizerEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UTimecodeSynchronizer * InTimecodeSynchronizer)
```

[Разбор связанной реализации](symbols-0471.md#sym-470546)

<a id="sym-470574"></a>

## FTimecodeSynchronizerEditorToolkit::InitTimecodeSynchronizerEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 30 · prototype

```
void FTimecodeSynchronizerEditorToolkit::InitTimecodeSynchronizerEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UTimecodeSynchronizer * InTimecodeSynchronizer)
```

[Разбор связанной реализации](symbols-0471.md#sym-470547)

Комментарий исходника

```
Edits the specified table

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	InTimecodeSynchronizer	The TimecodeSynchronizer asset to edit
```

<a id="sym-470575"></a>

## FTimecodeSynchronizerEditorToolkit::~FTimecodeSynchronizerEditorToolkit

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 31 · prototype

```
FTimecodeSynchronizerEditorToolkit::~FTimecodeSynchronizerEditorToolkit()
```

[Разбор связанной реализации](symbols-0471.md#sym-470549)

<a id="sym-470576"></a>

## FTimecodeSynchronizerEditorToolkit::GetToolkitFName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 34 · prototype

```
FName FTimecodeSynchronizerEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470550)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-470577"></a>

## FTimecodeSynchronizerEditorToolkit::GetBaseToolkitName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 35 · prototype

```
FText FTimecodeSynchronizerEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470551)

<a id="sym-470578"></a>

## FTimecodeSynchronizerEditorToolkit::GetToolkitName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 36 · prototype

```
FText FTimecodeSynchronizerEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470552)

<a id="sym-470579"></a>

## FTimecodeSynchronizerEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 37 · prototype

```
FString FTimecodeSynchronizerEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470553)

<a id="sym-470580"></a>

## FTimecodeSynchronizerEditorToolkit::GetWorldCentricTabColorScale

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 38 · prototype

```
FLinearColor FTimecodeSynchronizerEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470554)

<a id="sym-470581"></a>

## FTimecodeSynchronizerEditorToolkit::RemoveEditingObject

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 39 · prototype

```
void FTimecodeSynchronizerEditorToolkit::RemoveEditingObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0471.md#sym-470572)

<a id="sym-470582"></a>

## FTimecodeSynchronizerEditorToolkit::RegisterTabSpawners

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 41 · prototype

```
void FTimecodeSynchronizerEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0471.md#sym-470555)

<a id="sym-470583"></a>

## FTimecodeSynchronizerEditorToolkit::UnregisterTabSpawners

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 42 · prototype

```
void FTimecodeSynchronizerEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0471.md#sym-470556)

<a id="sym-470584"></a>

## FTimecodeSynchronizerEditorToolkit::GetTimecodeSynchronizer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 45 · prototype

```
class:UTimecodeSynchronizer * FTimecodeSynchronizerEditorToolkit::GetTimecodeSynchronizer() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470557)

Комментарий исходника

```
Get the TimecodeSynchronizer Asset being edited
```

<a id="sym-470585"></a>

## FTimecodeSynchronizerEditorToolkit::HandleAssetPostImport

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 48 · prototype

```
void FTimecodeSynchronizerEditorToolkit::HandleAssetPostImport(UFactory * InFactory,UObject * InObject)
```

[Разбор связанной реализации](symbols-0471.md#sym-470563)

<a id="sym-470586"></a>

## FTimecodeSynchronizerEditorToolkit::SpawnPropertiesTab

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 49 · prototype

```
TSharedRef<SDockTab> FTimecodeSynchronizerEditorToolkit::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0471.md#sym-470558)

<a id="sym-470587"></a>

## FTimecodeSynchronizerEditorToolkit::SpawnSourceViewerTab

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 50 · prototype

```
TSharedRef<SDockTab> FTimecodeSynchronizerEditorToolkit::SpawnSourceViewerTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0471.md#sym-470561)

<a id="sym-470588"></a>

## FTimecodeSynchronizerEditorToolkit::SpawnSynchronizerWidgetTab

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 51 · prototype

```
TSharedRef<SDockTab> FTimecodeSynchronizerEditorToolkit::SpawnSynchronizerWidgetTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0471.md#sym-470562)

<a id="sym-470589"></a>

## FTimecodeSynchronizerEditorToolkit::ExtendToolBar

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 53 · prototype

```
void FTimecodeSynchronizerEditorToolkit::ExtendToolBar()
```

[Разбор связанной реализации](symbols-0471.md#sym-470564)

<a id="sym-470590"></a>

## FTimecodeSynchronizerEditorToolkit::GetProgressColor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 55 · prototype

```
FLinearColor FTimecodeSynchronizerEditorToolkit::GetProgressColor() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470570)

<a id="sym-470591"></a>

## FTimecodeSynchronizerEditorToolkit::HandleSynchronizationEvent

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetEditor/TimecodeSynchronizerEditorToolkit.h, строка 56 · prototype

```
void FTimecodeSynchronizerEditorToolkit::HandleSynchronizationEvent(ETimecodeSynchronizationEvent Event)
```

[Разбор связанной реализации](symbols-0471.md#sym-470571)

<a id="sym-470592"></a>

## FAssetTypeActions_TimecodeSynchronizer::GetName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetTypeActions/AssetTypeActions_TimecodeSynchronizer.cpp, строка 10 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FText FAssetTypeActions_TimecodeSynchronizer::GetName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_TimecodeSynchronizer", "Timecode Synchronizer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("AssetTypeActions_TimecodeSynchronizer", "Timecode Synchronizer")
```

<a id="sym-470593"></a>

## FAssetTypeActions_TimecodeSynchronizer::GetSupportedClass

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetTypeActions/AssetTypeActions_TimecodeSynchronizer.cpp, строка 15 · function

```
UClass * FAssetTypeActions_TimecodeSynchronizer::GetSupportedClass() const
```

Возвращает результат UTimecodeSynchronizer::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UTimecodeSynchronizer::StaticClass()
```

<a id="sym-470594"></a>

## FAssetTypeActions_TimecodeSynchronizer::OpenAssetEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetTypeActions/AssetTypeActions_TimecodeSynchronizer.cpp, строка 20 · function

```
void FAssetTypeActions_TimecodeSynchronizer::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 20–29

```
22 Перебор — for (UObject* Obj : InObjects)
24   Если (UTimecodeSynchronizer* Asset = Cast<UTimecodeSynchronizer>(Obj))
26     Вызывает FTimecodeSynchronizerEditorToolkit::CreateEditor(EToolkitMode::Standalone, EditWithinLevelEditor, Asset)
```

<a id="sym-470595"></a>

## FAssetTypeActions_TimecodeSynchronizer::GetTypeColor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetTypeActions/AssetTypeActions_TimecodeSynchronizer.h, строка 10 · function

```
FColor FAssetTypeActions_TimecodeSynchronizer::GetTypeColor() const
```

Возвращает результат FColor с аргументами 140, 62, 35. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–10

```
10 Возвращает FColor(140, 62, 35)
```

<a id="sym-470596"></a>

## FAssetTypeActions_TimecodeSynchronizer::GetCategories

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetTypeActions/AssetTypeActions_TimecodeSynchronizer.h, строка 11 · function

```
uint32 FAssetTypeActions_TimecodeSynchronizer::GetCategories()
```

AST · строки 11–11

```
11 Возвращает EAssetTypeCategories::Media
```

<a id="sym-470597"></a>

## FAssetTypeActions_TimecodeSynchronizer::IsImportedAsset

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetTypeActions/AssetTypeActions_TimecodeSynchronizer.h, строка 12 · function

```
bool FAssetTypeActions_TimecodeSynchronizer::IsImportedAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–12

```
12 Возвращает false
```

<a id="sym-470598"></a>

## FAssetTypeActions_TimecodeSynchronizer::GetName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetTypeActions/AssetTypeActions_TimecodeSynchronizer.h, строка 14 · prototype

```
FText FAssetTypeActions_TimecodeSynchronizer::GetName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470592)

<a id="sym-470599"></a>

## FAssetTypeActions_TimecodeSynchronizer::GetSupportedClass

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetTypeActions/AssetTypeActions_TimecodeSynchronizer.h, строка 15 · prototype

```
UClass * FAssetTypeActions_TimecodeSynchronizer::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470593)

<a id="sym-470600"></a>

## FAssetTypeActions_TimecodeSynchronizer::OpenAssetEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/AssetTypeActions/AssetTypeActions_TimecodeSynchronizer.h, строка 16 · prototype

```
void FAssetTypeActions_TimecodeSynchronizer::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0471.md#sym-470594)

<a id="sym-470601"></a>

## UTimecodeSynchronizerFactory::UTimecodeSynchronizerFactory

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Factory/TimecodeSynchronizerFactory.cpp, строка 8 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UTimecodeSynchronizerFactory::UTimecodeSynchronizerFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в SupportedClass значение UTimecodeSynchronizer::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
```

<a id="sym-470602"></a>

## UTimecodeSynchronizerFactory::FactoryCreateNew

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Factory/TimecodeSynchronizerFactory.cpp, строка 16 · function

```
UObject * UTimecodeSynchronizerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–22

```
18 Вызывает ensure(UTimecodeSynchronizer::StaticClass() == Class)
19 Вызывает ensure(0 != (RF_Public & Flags))
20 Объявляет — UTimecodeSynchronizer* TimecodeSynchronizer = NewObject<UTimecodeSynchronizer>(InParent, Name, Flags);
21 Возвращает TimecodeSynchronizer
```

<a id="sym-470603"></a>

## FTimecodeSynchronizerEditorModule::StartupModule

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/TimecodeSynchronizerEditorModule.cpp, строка 23 · function

```
void FTimecodeSynchronizerEditorModule::StartupModule()
```

AST · строки 23–47

```
25 Вызывает LLM_SCOPE_BYNAME(TEXT("TimecodeSynchronizerEditor"))
27 Если (!IsRunningCommandlet())
29   Вызывает FTimecodeSynchronizerEditorStyle::Register()
30   Вызывает FTimecodeSynchronizerEditorCommand::Register()
31   Если (GetDefault<UTimecodeSynchronizerProjectSettings>()->bDisplayInToolbar)
33     Записывает в LevelToolbar значение new FTimecodeSynchronizerEditorLevelToolbar()
37   Записывает в AssetTypeAction значение MakeShareable(new FAssetTypeActions_TimecodeSynchronizer())
38   Вызывает FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get().RegisterAssetTypeActions(AssetTypeAction.ToSharedRef())
41   Объявляет — ISettingsSectionPtr SettingsSection = FModuleManager::GetModulePtr<ISettingsModule>("Settings")->RegisterSettings("Project", "Plugins", "TimecodeSynchronizer", LOCTEXT("TimecodeSynchronizerSettingsName", "Timecode Synchronizer"), LOCTEXT("TimecodeSynchronizerSettingsDescription", "Configure the TimecodeSynchronizer plug-in."), GetMutableDefault<UTimecodeSynchronizerProjectSettings>() );
```

<a id="sym-470604"></a>

## FTimecodeSynchronizerEditorModule::ShutdownModule

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/TimecodeSynchronizerEditorModule.cpp, строка 49 · function

```
void FTimecodeSynchronizerEditorModule::ShutdownModule()
```

AST · строки 49–64

```
51 Если (!IsRunningCommandlet() && UObjectInitialized() && !IsEngineExitRequested())
54   Вызывает FModuleManager::GetModulePtr<ISettingsModule>("Settings")->UnregisterSettings("Project", "Plugins", "TimecodeSynchronizer")
57   Вызывает FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get().UnregisterAssetTypeActions(AssetTypeAction.ToSharedRef())
59   Вызывает FTimecodeSynchronizerEditorCommand::Unregister()
60   Вызывает FTimecodeSynchronizerEditorStyle::Unregister()
63 Операция — delete LevelToolbar
```

<a id="sym-470605"></a>

## IMPLEMENT_MODULE

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/TimecodeSynchronizerEditorModule.cpp, строка 72 · prototype

```
IMPLEMENT_MODULE(FTimecodeSynchronizerEditorModule,TimecodeSynchronizerEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-470606"></a>

## FTimecodeSynchronizerEditorCommand::FTimecodeSynchronizerEditorCommand

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorCommand.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTimecodeSynchronizerEditorCommand::FTimecodeSynchronizerEditorCommand()
```

AST · строки 19–27

```
20 Инициализирует — : TCommands<FTimecodeSynchronizerEditorCommand>( "TimecodeSynchronizerEditorCommands", // Context name for fast lookup NSLOCTEXT("TimecodeSynchronizerEditorCommands", "TimecodeSynchronizer Commands", "TimecodeSynchronizer Commands"), // Localized context name for displaying FName(), FTimecodeSynchronizerEditorStyle::GetStyleSetName() // Icon Style Set )
26 Пустое тело функции.
```

<a id="sym-470607"></a>

## FTimecodeSynchronizerEditorCommand::RegisterCommands

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorCommand.cpp, строка 29 · function

```
void FTimecodeSynchronizerEditorCommand::RegisterCommands()
```

AST · строки 29–41

```
31 Вызывает UI_COMMAND(OpenEditorCommand, "Timecode Synchronizer", "Open TimecodeSynchronizer Editor", EUserInterfaceActionType::Button, FInputChord())
34 Записывает в CommandActionList значение MakeShareable(new FUICommandList)
36 Вызывает CommandActionList->MapAction( OpenEditorCommand, FExecuteAction::CreateStatic(&FTimecodeSynchronizerEditorCommand::OpenTimecodeSynchronizerEditor), FCanExecuteAction::CreateStatic(&FTimecodeSynchronizerEditorCommand::CanOpenTimecodeSynchronizerEditor) )
```

<a id="sym-470608"></a>

## FTimecodeSynchronizerEditorCommand::OpenTimecodeSynchronizerEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorCommand.cpp, строка 46 · function

```
void FTimecodeSynchronizerEditorCommand::OpenTimecodeSynchronizerEditor()
```

AST · строки 46–56

```
48 Объявляет — TSoftObjectPtr<UTimecodeSynchronizer>& TimecodeSynchronizer = UTimecodeSynchronizerProjectSettings::StaticClass()->GetDefaultObject<UTimecodeSynchronizerProjectSettings>()->DefaultTimecodeSynchronizer;
49 Если (!TimecodeSynchronizer.IsNull())
51   Если (UTimecodeSynchronizer* Asset = TimecodeSynchronizer.LoadSynchronous())
53     Вызывает FTimecodeSynchronizerEditorToolkit::CreateEditor(EToolkitMode::Standalone, nullptr, Asset)
```

<a id="sym-470609"></a>

## FTimecodeSynchronizerEditorCommand::CanOpenTimecodeSynchronizerEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorCommand.cpp, строка 58 · function

```
bool FTimecodeSynchronizerEditorCommand::CanOpenTimecodeSynchronizerEditor()
```

AST · строки 58–61

```
60 Возвращает !UTimecodeSynchronizerProjectSettings::StaticClass()->GetDefaultObject<UTimecodeSynchronizerProjectSettings>()->DefaultTimecodeSynchronizer.IsNull()
```

<a id="sym-470610"></a>

## FTimecodeSynchronizerEditorCommand::FTimecodeSynchronizerEditorCommand

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorCommand.h, строка 13 · prototype

```
FTimecodeSynchronizerEditorCommand::FTimecodeSynchronizerEditorCommand()
```

[Разбор связанной реализации](symbols-0471.md#sym-470606)

<a id="sym-470611"></a>

## FTimecodeSynchronizerEditorCommand::RegisterCommands

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorCommand.h, строка 16 · prototype

```
void FTimecodeSynchronizerEditorCommand::RegisterCommands()
```

[Разбор связанной реализации](symbols-0471.md#sym-470607)

Комментарий исходника

```
Describe and instantiate the commands in here by using the UI COMMAND macro.
```

<a id="sym-470612"></a>

## FTimecodeSynchronizerEditorCommand::OpenTimecodeSynchronizerEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorCommand.h, строка 19 · prototype

```
void FTimecodeSynchronizerEditorCommand::OpenTimecodeSynchronizerEditor()
```

[Разбор связанной реализации](symbols-0471.md#sym-470608)

<a id="sym-470613"></a>

## FTimecodeSynchronizerEditorCommand::CanOpenTimecodeSynchronizerEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorCommand.h, строка 20 · prototype

```
bool FTimecodeSynchronizerEditorCommand::CanOpenTimecodeSynchronizerEditor()
```

[Разбор связанной реализации](symbols-0471.md#sym-470609)

<a id="sym-470614"></a>

## FTimecodeSynchronizerEditorLevelToolbar::FTimecodeSynchronizerEditorLevelToolbar

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 28 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTimecodeSynchronizerEditorLevelToolbar::FTimecodeSynchronizerEditorLevelToolbar()
```

AST · строки 28–37

```
30 Записывает в CurrentTimecodeSynchronizer значение GetDefault<UTimecodeSynchronizerEditorSettings>()->UserTimecodeSynchronizer.LoadSynchronous()
31 Если (CurrentTimecodeSynchronizer == nullptr)
33   Записывает в CurrentTimecodeSynchronizer значение GetDefault<UTimecodeSynchronizerProjectSettings>()->DefaultTimecodeSynchronizer.LoadSynchronous()
36 Вызывает ExtendLevelEditorToolbar()
```

<a id="sym-470615"></a>

## FTimecodeSynchronizerEditorLevelToolbar::~FTimecodeSynchronizerEditorLevelToolbar

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 39 · function

```
FTimecodeSynchronizerEditorLevelToolbar::~FTimecodeSynchronizerEditorLevelToolbar()
```

AST · строки 39–50

```
41 Если (UObjectInitialized() && LevelToolbarExtender.IsValid() && !IsEngineExitRequested())
44   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
45   Если (LevelEditorModule.GetToolBarExtensibilityManager().IsValid())
47     Вызывает LevelEditorModule.GetToolBarExtensibilityManager()->RemoveExtender(LevelToolbarExtender)
```

<a id="sym-470616"></a>

## FTimecodeSynchronizerEditorLevelToolbar::ExtendLevelEditorToolbar

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 52 · function

```
void FTimecodeSynchronizerEditorLevelToolbar::ExtendLevelEditorToolbar()
```

AST · строки 52–68

```
54 Вызывает check(!LevelToolbarExtender.IsValid())
57 Записывает в LevelToolbarExtender значение MakeShareable(new FExtender)
58 Вызывает LevelToolbarExtender->AddToolBarExtension( "Settings", EExtensionHook::After, FTimecodeSynchronizerEditorCommand::Get().CommandActionList, FToolBarExtensionDelegate::CreateRaw(this, &FTimecodeSynchronizerEditorLevelToolbar::FillToolbar) )
66 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
67 Вызывает LevelEditorModule.GetToolBarExtensibilityManager()->AddExtender(LevelToolbarExtender)
```

<a id="sym-470617"></a>

## FTimecodeSynchronizerEditorLevelToolbar::FillToolbar

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 70 · function

```
void FTimecodeSynchronizerEditorLevelToolbar::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 70–108

```
72 Вызывает ToolbarBuilder.BeginSection("TimecodeSynchronizer")
74 Объявляет — auto TooltipLambda = [this]() { if (!CurrentTimecodeSynchronizer.IsValid()) { return LOCTEXT("EmptyTimecodeSynchronizer_ToolTip", "Select a Timecode Synchronizer to edit it."); } return FText::Format(LOCTEXT("TimecodeSynchronizer_ToolTip", "Edit '{0}'") , FText::FromName(CurrentTimecodeSynchronizer->GetFName())); };
85 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateRaw(this, &FTimecodeSynchronizerEditorLevelToolbar::OpenCurrentTimecodeSynchronizer), FCanExecuteAction::CreateLambda([this] { return CurrentTimecodeSynchronizer.IsValid(); }), FIsActionChecked::CreateLambda([this] { return CurrentTimecodeSynchronizer.IsValid(); }) ), NAME_None, LOCTEXT("TimecodeSynch_Label", "Timecode Synchronizer"), MakeAttributeLambda(TooltipLambda), FSlateIcon(FTimecodeSynchronizerEditorStyle::GetStyleSetName(), TEXT("Console")) )
98 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(this, &FTimecodeSynchronizerEditorLevelToolbar::GenerateMenuContent), FText::GetEmpty(), LOCTEXT("TimecodeSynchButton_ToolTip", "List of Timecode Synchronizer available to the user for editing or creation."), FSlateIcon(), true )
107 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-470618"></a>

## FTimecodeSynchronizerEditorLevelToolbar::FillToolbar::__anon7f456e8c0102

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 75 · function

```
FTimecodeSynchronizerEditorLevelToolbar::FillToolbar::__anon7f456e8c0102()
```

Лямбда AST · строки 75–82

```
74 Захват лямбды — [this]
76 Если (!CurrentTimecodeSynchronizer.IsValid())
78   Возвращает LOCTEXT("EmptyTimecodeSynchronizer_ToolTip", "Select a Timecode Synchronizer to edit it.")
80 Возвращает FText::Format(LOCTEXT("TimecodeSynchronizer_ToolTip", "Edit '{0}'") , FText::FromName(CurrentTimecodeSynchronizer->GetFName()))
```

<a id="sym-470619"></a>

## FTimecodeSynchronizerEditorLevelToolbar::FillToolbar::__anon7f456e8c0202

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 88 · function

```
FTimecodeSynchronizerEditorLevelToolbar::FillToolbar::__anon7f456e8c0202
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [this]
88 Возвращает CurrentTimecodeSynchronizer.IsValid()
```

<a id="sym-470620"></a>

## FTimecodeSynchronizerEditorLevelToolbar::FillToolbar::__anon7f456e8c0302

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 89 · function

```
FTimecodeSynchronizerEditorLevelToolbar::FillToolbar::__anon7f456e8c0302
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [this]
89 Возвращает CurrentTimecodeSynchronizer.IsValid()
```

<a id="sym-470621"></a>

## FTimecodeSynchronizerEditorLevelToolbar::GenerateMenuContent

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 110 · function

```
TSharedRef<SWidget> FTimecodeSynchronizerEditorLevelToolbar::GenerateMenuContent()
```

AST · строки 110–144

```
112 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
113 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
115 Вызывает MenuBuilder.BeginSection("TimecodeSynchronizer", LOCTEXT("NewTimecodeSynchronizerSection", "New"))
117 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateMenuLabel", "New Empty Timecode Synchronizer"), LOCTEXT("CreateMenuTooltip", "Create a new Timecode Synchronizer asset."), FSlateIcon(FTimecodeSynchronizerEditorStyle::GetStyleSetName(), TEXT("Console")), FUIAction( FExecuteAction::CreateRaw(this, &FTimecodeSynchronizerEditorLevelToolbar::CreateNewTimecodeSynchronizer) ) )
126 Вызывает MenuBuilder.EndSection()
128 Вызывает MenuBuilder.BeginSection("TimecodeSynchronizer", LOCTEXT("TimecodeSynchronizerSection", "Timecode Synchronizer"))
130 Объявляет — const bool bIsTimecodeSynchronizerValid = CurrentTimecodeSynchronizer.IsValid();
132 Вызывает MenuBuilder.AddSubMenu( bIsTimecodeSynchronizerValid ? FText::FromName(CurrentTimecodeSynchronizer->GetFName()) : LOCTEXT("SelectMenuLabel", "Select a Timecode Synchronizer"), LOCTEXT("SelectMenuTooltip", "Select the current timecode synchronizer for this editor."), FNewMenuDelegate::CreateRaw(this, &FTimecodeSynchronizerEditorLevelToolbar::AddObjectSubMenu), FUIAction(), NAME_None, EUserInterfaceActionType::RadioButton )
141 Вызывает MenuBuilder.EndSection()
143 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-470622"></a>

## FTimecodeSynchronizerEditorLevelToolbar::AddObjectSubMenu

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 146 · function

```
void FTimecodeSynchronizerEditorLevelToolbar::AddObjectSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 146–168

```
148 Объявляет — FAssetData CurrentAssetData = CurrentTimecodeSynchronizer.IsValid() ? FAssetData(CurrentTimecodeSynchronizer.Get()) : FAssetData();
150 Объявляет — TArray<const UClass*> ClassFilters;
151 Вызывает ClassFilters.Add(UTimecodeSynchronizer::StaticClass())
153 Вызывает MenuBuilder.AddWidget( PropertyCustomizationHelpers::MakeAssetPickerWithMenu( CurrentAssetData, CurrentTimecodeSynchronizer.IsValid(), false, ClassFilters, TArray<UFactory*>(), FOnShouldFilterAsset::CreateLambda([CurrentAssetData](const FAssetData& InAssetData) { return InAssetData == CurrentAssetData; }), FOnAssetSelected::CreateRaw(this, &FTimecodeSynchronizerEditorLevelToolbar::NewTimecodeSynchronizerSelected), FSimpleDelegate() ), FText::GetEmpty(), true, false )
```

<a id="sym-470623"></a>

## FTimecodeSynchronizerEditorLevelToolbar::AddObjectSubMenu::__anon7f456e8c0402

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 160 · function

```
FTimecodeSynchronizerEditorLevelToolbar::AddObjectSubMenu::__anon7f456e8c0402(const FAssetData& InAssetData)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [CurrentAssetData]
160 Возвращает InAssetData == CurrentAssetData
```

<a id="sym-470624"></a>

## FTimecodeSynchronizerEditorLevelToolbar::OpenCurrentTimecodeSynchronizer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 170 · function

```
void FTimecodeSynchronizerEditorLevelToolbar::OpenCurrentTimecodeSynchronizer()
```

AST · строки 170–173

```
172 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CurrentTimecodeSynchronizer.Get())
```

<a id="sym-470625"></a>

## FTimecodeSynchronizerEditorLevelToolbar::CreateNewTimecodeSynchronizer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 175 · function

```
void FTimecodeSynchronizerEditorLevelToolbar::CreateNewTimecodeSynchronizer()
```

AST · строки 175–187

```
177 Объявляет — UTimecodeSynchronizerFactory* FactoryInstance = DuplicateObject<UTimecodeSynchronizerFactory>(GetDefault<UTimecodeSynchronizerFactory>(), GetTransientPackage());
178 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
179 Объявляет — UTimecodeSynchronizer* NewAsset = Cast<UTimecodeSynchronizer>(FAssetToolsModule::GetModule().Get().CreateAssetWithDialog(FactoryInstance->GetSupportedClass(), FactoryInstance));
180 Если (NewAsset != nullptr)
182   Записывает в GetMutableDefault<UTimecodeSynchronizerEditorSettings>()->UserTimecodeSynchronizer значение NewAsset
183   Вызывает GetMutableDefault<UTimecodeSynchronizerEditorSettings>()->SaveConfig()
184   Записывает в CurrentTimecodeSynchronizer значение NewAsset
185   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewAsset)
```

<a id="sym-470626"></a>

## FTimecodeSynchronizerEditorLevelToolbar::NewTimecodeSynchronizerSelected

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.cpp, строка 189 · function

```
void FTimecodeSynchronizerEditorLevelToolbar::NewTimecodeSynchronizerSelected(const FAssetData & AssetData)
```

AST · строки 189–200

```
191 Вызывает FSlateApplication::Get().DismissAllMenus()
193 Вызывает GWarn->BeginSlowTask(LOCTEXT("TImecodeSynchronizerLoadPackage", "Loading Timecode Synchronizer"), true, false)
194 Объявляет — UTimecodeSynchronizer* Asset = Cast<UTimecodeSynchronizer>(AssetData.GetAsset());
195 Вызывает GWarn->EndSlowTask()
197 Записывает в GetMutableDefault<UTimecodeSynchronizerEditorSettings>()->UserTimecodeSynchronizer значение Asset
198 Вызывает GetMutableDefault<UTimecodeSynchronizerEditorSettings>()->SaveConfig()
199 Записывает в CurrentTimecodeSynchronizer значение Asset
```

<a id="sym-470627"></a>

## FTimecodeSynchronizerEditorLevelToolbar::FTimecodeSynchronizerEditorLevelToolbar

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.h, строка 21 · prototype

```
FTimecodeSynchronizerEditorLevelToolbar::FTimecodeSynchronizerEditorLevelToolbar()
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается FTimecodeSynchronizerEditorLevelToolbar(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-470628"></a>

## FTimecodeSynchronizerEditorLevelToolbar::~FTimecodeSynchronizerEditorLevelToolbar

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.h, строка 22 · prototype

```
FTimecodeSynchronizerEditorLevelToolbar::~FTimecodeSynchronizerEditorLevelToolbar()
```

[Разбор связанной реализации](symbols-0471.md#sym-470615)

<a id="sym-470629"></a>

## FTimecodeSynchronizerEditorLevelToolbar::ExtendLevelEditorToolbar

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.h, строка 25 · prototype

```
void FTimecodeSynchronizerEditorLevelToolbar::ExtendLevelEditorToolbar()
```

[Разбор связанной реализации](symbols-0471.md#sym-470616)

<a id="sym-470630"></a>

## FTimecodeSynchronizerEditorLevelToolbar::FillToolbar

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.h, строка 26 · prototype

```
void FTimecodeSynchronizerEditorLevelToolbar::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0471.md#sym-470617)

<a id="sym-470631"></a>

## FTimecodeSynchronizerEditorLevelToolbar::AddObjectSubMenu

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.h, строка 28 · prototype

```
void FTimecodeSynchronizerEditorLevelToolbar::AddObjectSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0471.md#sym-470622)

<a id="sym-470632"></a>

## FTimecodeSynchronizerEditorLevelToolbar::GenerateMenuContent

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.h, строка 29 · prototype

```
TSharedRef<SWidget> FTimecodeSynchronizerEditorLevelToolbar::GenerateMenuContent()
```

[Разбор связанной реализации](symbols-0471.md#sym-470621)

<a id="sym-470633"></a>

## FTimecodeSynchronizerEditorLevelToolbar::OpenCurrentTimecodeSynchronizer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.h, строка 30 · prototype

```
void FTimecodeSynchronizerEditorLevelToolbar::OpenCurrentTimecodeSynchronizer()
```

[Разбор связанной реализации](symbols-0471.md#sym-470624)

<a id="sym-470634"></a>

## FTimecodeSynchronizerEditorLevelToolbar::CreateNewTimecodeSynchronizer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.h, строка 31 · prototype

```
void FTimecodeSynchronizerEditorLevelToolbar::CreateNewTimecodeSynchronizer()
```

[Разбор связанной реализации](symbols-0471.md#sym-470625)

<a id="sym-470635"></a>

## FTimecodeSynchronizerEditorLevelToolbar::NewTimecodeSynchronizerSelected

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorLevelToolbar.h, строка 32 · prototype

```
void FTimecodeSynchronizerEditorLevelToolbar::NewTimecodeSynchronizerSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0471.md#sym-470626)

<a id="sym-470636"></a>

## FTimecodeSynchronizerEditorStyle::Register

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorStyle.cpp, строка 25 · function

```
void FTimecodeSynchronizerEditorStyle::Register()
```

AST · строки 25–42

```
27 Записывает в TimecodeSynchronizerStyle::StyleInstance значение MakeUnique<FSlateStyleSet>(TimecodeSynchronizerStyle::NAME_StyleName)
28 Вызывает TimecodeSynchronizerStyle::StyleInstance->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Media/TimecodeSynchronizer/Content/Editor/Icons"))
30 Вызывает TimecodeSynchronizerStyle::StyleInstance->Set("ClassThumbnail.TimecodeSynchronizer", new IMAGE_BRUSH("TimecodeSynchronizer_64x", TimecodeSynchronizerStyle::Icon64x64))
31 Вызывает TimecodeSynchronizerStyle::StyleInstance->Set("ClassIcon.TimecodeSynchronizer", new IMAGE_BRUSH("TimecodeSynchronizer_20x", TimecodeSynchronizerStyle::Icon20x20))
33 Вызывает TimecodeSynchronizerStyle::StyleInstance->Set("Console", new IMAGE_BRUSH("Icon_TimecodeSynchronizer_40x", TimecodeSynchronizerStyle::Icon40x40))
34 Вызывает TimecodeSynchronizerStyle::StyleInstance->Set("Console.Small", new IMAGE_BRUSH("Icon_TimecodeSynchronizer_20x", TimecodeSynchronizerStyle::Icon20x20))
35 Вызывает TimecodeSynchronizerStyle::StyleInstance->Set("Synchronized", new IMAGE_BRUSH("Icon_Synchronized_40x", TimecodeSynchronizerStyle::Icon40x40))
36 Вызывает TimecodeSynchronizerStyle::StyleInstance->Set("Synchronized.Small", new IMAGE_BRUSH("Icon_Synchronized_40x", TimecodeSynchronizerStyle::Icon20x20))
37 Вызывает TimecodeSynchronizerStyle::StyleInstance->Set("Stop", new IMAGE_BRUSH("Icon_Stop_40x", TimecodeSynchronizerStyle::Icon40x40))
38 Вызывает TimecodeSynchronizerStyle::StyleInstance->Set("Stop.Small", new IMAGE_BRUSH("Icon_Stop_40x", TimecodeSynchronizerStyle::Icon20x20))
39 Вызывает TimecodeSynchronizerStyle::StyleInstance->Set("SynchronizationWidget.Small", new IMAGE_BRUSH("Icon_SynchronizationWidget_20x", TimecodeSynchronizerStyle::Icon20x20))
41 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*TimecodeSynchronizerStyle::StyleInstance.Get())
```

<a id="sym-470637"></a>

## FTimecodeSynchronizerEditorStyle::Unregister

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorStyle.cpp, строка 44 · function

```
void FTimecodeSynchronizerEditorStyle::Unregister()
```

AST · строки 44–48

```
46 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*TimecodeSynchronizerStyle::StyleInstance.Get())
47 Вызывает TimecodeSynchronizerStyle::StyleInstance.Reset()
```

<a id="sym-470638"></a>

## FTimecodeSynchronizerEditorStyle::GetStyleSetName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorStyle.cpp, строка 50 · function

```
FName FTimecodeSynchronizerEditorStyle::GetStyleSetName()
```

AST · строки 50–53

```
52 Возвращает TimecodeSynchronizerStyle::NAME_StyleName
```

<a id="sym-470639"></a>

## FTimecodeSynchronizerEditorStyle::Get

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorStyle.cpp, строка 55 · function

```
const ISlateStyle & FTimecodeSynchronizerEditorStyle::Get()
```

Границы Ctags · строки 55–59

```
57 Вызывает check(TimecodeSynchronizerStyle::StyleInstance.IsValid())
58 Возвращает *TimecodeSynchronizerStyle::StyleInstance.Get()
```

<a id="sym-470640"></a>

## FTimecodeSynchronizerEditorStyle::Register

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorStyle.h, строка 16 · prototype

```
void FTimecodeSynchronizerEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0471.md#sym-470636)

<a id="sym-470641"></a>

## FTimecodeSynchronizerEditorStyle::Unregister

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorStyle.h, строка 17 · prototype

```
void FTimecodeSynchronizerEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0471.md#sym-470637)

<a id="sym-470642"></a>

## FTimecodeSynchronizerEditorStyle::GetStyleSetName

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorStyle.h, строка 19 · prototype

```
FName FTimecodeSynchronizerEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0471.md#sym-470638)

<a id="sym-470643"></a>

## FTimecodeSynchronizerEditorStyle::Get

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/UI/TimecodeSynchronizerEditorStyle.h, строка 21 · prototype

```
const ISlateStyle & FTimecodeSynchronizerEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0471.md#sym-470639)

<a id="sym-470644"></a>

## STimecodeSynchronizerSourceViewer::STimecodeSynchronizerSourceViewer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.cpp, строка 16 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS STimecodeSynchronizerSourceViewer::STimecodeSynchronizerSourceViewer()
```

AST · строки 16–21

```
17 Инициализирует — : TimecodeSynchronizer(nullptr) , ViewportVerticalBox(nullptr)
19 Пустое тело функции.
```

<a id="sym-470645"></a>

## STimecodeSynchronizerSourceViewer::~STimecodeSynchronizerSourceViewer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.cpp, строка 23 · function

```
STimecodeSynchronizerSourceViewer::~STimecodeSynchronizerSourceViewer()
```

AST · строки 23–29

```
25 Если (TimecodeSynchronizer.IsValid())
27   Вызывает TimecodeSynchronizer->OnSynchronizationEvent().RemoveAll(this)
```

<a id="sym-470646"></a>

## STimecodeSynchronizerSourceViewer::Construct

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.cpp, строка 34 · function

```
void STimecodeSynchronizerSourceViewer::Construct(const FArguments & InArgs,UTimecodeSynchronizer & InTimecodeSynchronization)
```

AST · строки 34–54

```
36 Вызывает TimecodeSynchronizer.Reset(&InTimecodeSynchronization)
37 Вызывает TimecodeSynchronizer->OnSynchronizationEvent().AddSP(this, &STimecodeSynchronizerSourceViewer::HandleSynchronizationEvent)
40 Записывает в ViewportVerticalBox значение SNew(SVerticalBox)
43 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ ViewportVerticalBox.ToSharedRef() ] ]
53 Вызывает PopulateActiveSources()
```

<a id="sym-470647"></a>

## STimecodeSynchronizerSourceViewer::GetVisualWidget

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.cpp, строка 56 · function

```
TSharedRef<SWidget> STimecodeSynchronizerSourceViewer::GetVisualWidget(const FTimecodeSynchronizerActiveTimecodedInputSource & InSource)
```

AST · строки 56–66

```
58 Если (const UTimeSynchronizationSource* SyncSource = InSource.GetInputSource())
60   Возвращает SyncSource->GetVisualWidget()
62 Иначе
64   Возвращает SNullWidget::NullWidget
```

<a id="sym-470648"></a>

## STimecodeSynchronizerSourceViewer::PopulateActiveSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.cpp, строка 68 · function

```
void STimecodeSynchronizerSourceViewer::PopulateActiveSources()
```

AST · строки 68–102

```
70 Вызывает ViewportVerticalBox->ClearChildren()
72 Если (TimecodeSynchronizer.IsValid())
74   Операция — struct FLocal { static void BuildViewportsForSources(UTimecodeSynchronizer* Synchronizer, TSharedPtr<SVerticalBox> Owner, const bool bSynchronizedSources) { const TArray<FTimecodeSynchronizerActiveTimecodedInputSource>& TimecodedSources = bSynchronizedSources ? Synchronizer->GetSynchronizedSources() : Synchronizer->GetNonSynchronizedSources(); for (int32 Index = 0; Index < TimecodedSources.Num(); ++Index) { const FTimecodeSynchronizerActiveTimecodedInputSource& Source = TimecodedSources[Index]; //Add a Viewport Widget for each active Source Owner->AddSlot() .Padding(1.0f, 1.0f, 1.0f, 1.0f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("GreenBrush")) .Padding(0.0f) [ //Source area SNew(STimecodeSynchronizerSourceViewport, Synchronizer, Index, bSynchronizedSources, GetVisualWidget(TimecodedSources[Index])) ] ]; } } }
99   Вызывает FLocal::BuildViewportsForSources(TimecodeSynchronizer.Get(), ViewportVerticalBox, true)
100   Вызывает FLocal::BuildViewportsForSources(TimecodeSynchronizer.Get(), ViewportVerticalBox, false)
```

<a id="sym-470649"></a>

## STimecodeSynchronizerSourceViewer::PopulateActiveSources::FLocal::BuildViewportsForSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.cpp, строка 76 · function

```
void STimecodeSynchronizerSourceViewer::PopulateActiveSources::FLocal::BuildViewportsForSources(UTimecodeSynchronizer * Synchronizer,TSharedPtr<SVerticalBox> Owner,const bool bSynchronizedSources)
```

AST · строки 76–96

```
78 Объявляет — const TArray<FTimecodeSynchronizerActiveTimecodedInputSource>& TimecodedSources = bSynchronizedSources ? Synchronizer->GetSynchronizedSources() : Synchronizer->GetNonSynchronizedSources();
79 Цикл — for (int32 Index = 0; Index < TimecodedSources.Num(); ++Index)
81   Объявляет — const FTimecodeSynchronizerActiveTimecodedInputSource& Source = TimecodedSources[Index];
84   Операция — Owner->AddSlot() .Padding(1.0f, 1.0f, 1.0f, 1.0f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("GreenBrush")) .Padding(0.0f) [ //Source area SNew(STimecodeSynchronizerSourceViewport, Synchronizer, Index, bSynchronizedSources, GetVisualWidget(TimecodedSources[Index])) ] ]
```

<a id="sym-470650"></a>

## STimecodeSynchronizerSourceViewer::HandleSynchronizationEvent

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.cpp, строка 104 · function

```
void STimecodeSynchronizerSourceViewer::HandleSynchronizationEvent(ETimecodeSynchronizationEvent Event)
```

AST · строки 104–110

```
106 Если (Event == ETimecodeSynchronizationEvent::SynchronizationSucceeded || Event == ETimecodeSynchronizationEvent::SynchronizationStopped)
108   Вызывает PopulateActiveSources()
```

<a id="sym-470651"></a>

## STimecodeSynchronizerSourceViewer::SLATE_BEGIN_ARGS

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.h, строка 26 · function

```
STimecodeSynchronizerSourceViewer::SLATE_BEGIN_ARGS(STimecodeSynchronizerSourceViewer)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-470652"></a>

## STimecodeSynchronizerSourceViewer::STimecodeSynchronizerSourceViewer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.h, строка 32 · prototype

```
STimecodeSynchronizerSourceViewer::STimecodeSynchronizerSourceViewer()
```

[Разбор связанной реализации](symbols-0471.md#sym-470644)

Комментарий исходника

```
Default constructor.
```

<a id="sym-470653"></a>

## STimecodeSynchronizerSourceViewer::~STimecodeSynchronizerSourceViewer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.h, строка 35 · prototype

```
STimecodeSynchronizerSourceViewer::~STimecodeSynchronizerSourceViewer()
```

[Разбор связанной реализации](symbols-0471.md#sym-470645)

Комментарий исходника

```
Default destructor.
```

<a id="sym-470654"></a>

## STimecodeSynchronizerSourceViewer::Construct

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.h, строка 45 · prototype

```
void STimecodeSynchronizerSourceViewer::Construct(const FArguments & InArgs,UTimecodeSynchronizer & InTimecodeSynchronizer)
```

[Разбор связанной реализации](symbols-0471.md#sym-470646)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InTimecodeSynchronizer The active Asset.
```

<a id="sym-470655"></a>

## STimecodeSynchronizerSourceViewer::PopulateActiveSources

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.h, строка 49 · prototype

```
void STimecodeSynchronizerSourceViewer::PopulateActiveSources()
```

[Разбор связанной реализации](symbols-0471.md#sym-470648)

<a id="sym-470656"></a>

## STimecodeSynchronizerSourceViewer::HandleSynchronizationEvent

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.h, строка 50 · prototype

```
void STimecodeSynchronizerSourceViewer::HandleSynchronizationEvent(ETimecodeSynchronizationEvent Event)
```

[Разбор связанной реализации](symbols-0471.md#sym-470650)

<a id="sym-470657"></a>

## STimecodeSynchronizerSourceViewer::GetVisualWidget

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewer.h, строка 51 · prototype

```
TSharedRef<SWidget> STimecodeSynchronizerSourceViewer::GetVisualWidget(const FTimecodeSynchronizerActiveTimecodedInputSource & InSource)
```

[Разбор связанной реализации](symbols-0471.md#sym-470647)

<a id="sym-470658"></a>

## STimecodeSynchronizerSourceViewport::STimecodeSynchronizerSourceViewport

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.cpp, строка 21 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS STimecodeSynchronizerSourceViewport::STimecodeSynchronizerSourceViewport()
```

AST · строки 21–26

```
22 Инициализирует — : SourceTextBox(nullptr) , TimecodeSynchronization(nullptr) , AttachedSourceIndex(INDEX_NONE) , bIsSynchronizedSource(false)
26 Пустое тело функции.
```

<a id="sym-470659"></a>

## STimecodeSynchronizerSourceViewport::Construct

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.cpp, строка 31 · function

```
void STimecodeSynchronizerSourceViewport::Construct(const FArguments & InArgs,UTimecodeSynchronizer * InTimecodeSynchronizer,int32 InAttachedSourceIndex,bool bInIsSynchronizedSource,TSharedRef<SWidget> InVisualWidget)
```

AST · строки 31–157

```
33 Вызывает TimecodeSynchronization.Reset(InTimecodeSynchronizer)
34 Записывает в AttachedSourceIndex значение InAttachedSourceIndex
35 Записывает в bIsSynchronizedSource значение bInIsSynchronizedSource
37 Объявляет — FSlateFontInfo Font18 = FCoreStyle::Get().GetFontStyle(TEXT("NormalFont"));
38 Записывает в Font18.Size значение 18
40 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ //Source display name SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(1.0f, 1.0f, 1.0f, 1.0f) [ // Display name box SAssignNew(SourceTextBox, SEditableTextBox) .ClearKeyboardFocusOnCommit(true) .HintText(LOCTEXT("SourceTextBoxHint", "Source Name")) .IsReadOnly(true) .Text_Lambda([&]() -> FText { const FTimecodeSynchronizerActiveTimecodedInputSource* AttachedSource = GetAttachedSource(); if (AttachedSource && AttachedSource->IsReady()) { return FText::FromString(GetAttachedSource()->GetDisplayName()); } return FText(); }) ] ] + SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ InVisualWidget ] + SOverlay::Slot() .Padding(FMargin(12.0f, 8.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ //Source Timecode Interval SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) [ // Min Timecode SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(Font18) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(this, &STimecodeSynchronizerSourceViewport::HandleIntervalMinTimecodeText) .Justification(ETextJustify::Right) .ToolTipText(LOCTEXT("OverlayMinTimecodeDataTooltip", "Buffered minimum Timecode of this source")) ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) [ // Max Timecode SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(Font18) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(this, &STimecodeSynchronizerSourceViewport::HandleIntervalMaxTimecodeText) .Justification(ETextJustify::Right) .ToolTipText(LOCTEXT("OverlayMaxTimecodeDataTooltip", "Buffered maximum Timecode of this source")) ] ] ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) [ // Display if source is the owner SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(Font18) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(this, &STimecodeSynchronizerSourceViewport::HandleIsSourceMainText) .ToolTipText(LOCTEXT("OverlayOwnerSourceTooltip", "Is this source used as the owner")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ // Current Timecode SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(Font18) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(this, &STimecodeSynchronizerSourceViewport::HandleCurrentTimecodeText) .Justification(ETextJustify::Right) .ToolTipText(LOCTEXT("OverlayCurrentTimecodeDataTooltip", "Current Timecode of system")) ] ] ] ] ] ]
```

<a id="sym-470660"></a>

## STimecodeSynchronizerSourceViewport::Construct::__anon9aa2bf170102

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.cpp, строка 61 · function

```
FText STimecodeSynchronizerSourceViewport::Construct::__anon9aa2bf170102()
```

Лямбда AST · строки 61–68

```
60 Захват лямбды — [&]
62 Объявляет — const FTimecodeSynchronizerActiveTimecodedInputSource* AttachedSource = GetAttachedSource();
63 Если (AttachedSource && AttachedSource->IsReady())
65   Возвращает FText::FromString(GetAttachedSource()->GetDisplayName())
67 Возвращает FText()
```

<a id="sym-470661"></a>

## STimecodeSynchronizerSourceViewport::HandleIntervalMinTimecodeText

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.cpp, строка 162 · function

```
FText STimecodeSynchronizerSourceViewport::HandleIntervalMinTimecodeText() const
```

AST · строки 162–173

```
164 Объявляет — FTimecode Timecode;
165 Объявляет — const FTimecodeSynchronizerActiveTimecodedInputSource* AttachedSource = GetAttachedSource();
166 Если (AttachedSource && AttachedSource->IsReady())
168   Объявляет — const FFrameNumber OldestFrame = AttachedSource->GetInputSourceState().OldestAvailableSample.RoundToFrame();
169   Записывает в Timecode значение FTimecode::FromFrameNumber(OldestFrame, AttachedSource->GetFrameRate())
172 Возвращает FText::FromString(FString("Minimum: ") + Timecode.ToString())
```

<a id="sym-470662"></a>

## STimecodeSynchronizerSourceViewport::HandleIntervalMaxTimecodeText

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.cpp, строка 175 · function

```
FText STimecodeSynchronizerSourceViewport::HandleIntervalMaxTimecodeText() const
```

AST · строки 175–186

```
177 Объявляет — FTimecode Timecode;
178 Объявляет — const FTimecodeSynchronizerActiveTimecodedInputSource* AttachedSource = GetAttachedSource();
179 Если (AttachedSource && AttachedSource->IsReady())
181   Объявляет — const FFrameNumber NewestFrame = AttachedSource->GetInputSourceState().NewestAvailableSample.RoundToFrame();
182   Записывает в Timecode значение FTimecode::FromFrameNumber(NewestFrame, AttachedSource->GetFrameRate())
185 Возвращает FText::FromString(FString("Maximum: ") + Timecode.ToString())
```

<a id="sym-470663"></a>

## STimecodeSynchronizerSourceViewport::HandleCurrentTimecodeText

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.cpp, строка 188 · function

```
FText STimecodeSynchronizerSourceViewport::HandleCurrentTimecodeText() const
```

AST · строки 188–191

```
190 Возвращает FText::FromString(FString("Current: ") + FApp::GetTimecode().ToString())
```

<a id="sym-470664"></a>

## STimecodeSynchronizerSourceViewport::HandleIsSourceMainText

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.cpp, строка 193 · function

```
FText STimecodeSynchronizerSourceViewport::HandleIsSourceMainText() const
```

AST · строки 193–202

```
195 Объявляет — FText Role;
196 Если (TimecodeSynchronization && AttachedSourceIndex != INDEX_NONE && bIsSynchronizedSource && TimecodeSynchronization->GetActiveMainSynchronizationTimecodedSourceIndex() == AttachedSourceIndex)
198   Записывает в Role значение LOCTEXT("MainLabel", "Main")
201 Возвращает Role
```

<a id="sym-470665"></a>

## STimecodeSynchronizerSourceViewport::GetAttachedSource

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.cpp, строка 204 · function

```
const FTimecodeSynchronizerActiveTimecodedInputSource * STimecodeSynchronizerSourceViewport::GetAttachedSource() const
```

AST · строки 204–218

```
206 Объявляет — const FTimecodeSynchronizerActiveTimecodedInputSource* Result = nullptr;
208 Если (TimecodeSynchronization && AttachedSourceIndex != INDEX_NONE)
210   Объявляет — const TArray<FTimecodeSynchronizerActiveTimecodedInputSource>& Sources = bIsSynchronizedSource ? TimecodeSynchronization->GetSynchronizedSources() : TimecodeSynchronization->GetNonSynchronizedSources();
211   Если (Sources.IsValidIndex(AttachedSourceIndex))
213     Записывает в Result значение &Sources[AttachedSourceIndex]
217 Возвращает Result
```

<a id="sym-470666"></a>

## STimecodeSynchronizerSourceViewport::SLATE_BEGIN_ARGS

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.h, строка 20 · function

```
STimecodeSynchronizerSourceViewport::SLATE_BEGIN_ARGS(STimecodeSynchronizerSourceViewport)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-470667"></a>

## STimecodeSynchronizerSourceViewport::STimecodeSynchronizerSourceViewport

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.h, строка 26 · prototype

```
STimecodeSynchronizerSourceViewport::STimecodeSynchronizerSourceViewport()
```

[Разбор связанной реализации](symbols-0471.md#sym-470658)

Комментарий исходника

```
Default constructor.
```

<a id="sym-470668"></a>

## STimecodeSynchronizerSourceViewport::Construct

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.h, строка 38 · prototype

```
void STimecodeSynchronizerSourceViewport::Construct(const FArguments & InArgs,UTimecodeSynchronizer * InTimecodeSynchronization,int32 InAttachedSourceIndex,bool InTimecodedSource,TSharedRef<SWidget> InVisualWidget)
```

[Разбор связанной реализации](symbols-0471.md#sym-470659)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InTimecodeSynchronization The Asset currently active.
@param InAttachedSource The Source to display.
@param InTexture The source texture to render if any
```

<a id="sym-470669"></a>

## STimecodeSynchronizerSourceViewport::HandleIntervalMinTimecodeText

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.h, строка 43 · prototype

```
FText STimecodeSynchronizerSourceViewport::HandleIntervalMinTimecodeText() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470661)

Комментарий исходника

```
Callback for getting the overlay text of Source minimum Timecode buffered.
```

<a id="sym-470670"></a>

## STimecodeSynchronizerSourceViewport::HandleIntervalMaxTimecodeText

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.h, строка 46 · prototype

```
FText STimecodeSynchronizerSourceViewport::HandleIntervalMaxTimecodeText() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470662)

Комментарий исходника

```
Callback for getting the overlay text of Source maximum Timecode buffered.
```

<a id="sym-470671"></a>

## STimecodeSynchronizerSourceViewport::HandleCurrentTimecodeText

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.h, строка 49 · prototype

```
FText STimecodeSynchronizerSourceViewport::HandleCurrentTimecodeText() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470663)

Комментарий исходника

```
Callback for getting the text of the Current Synchronized Timecode.
```

<a id="sym-470672"></a>

## STimecodeSynchronizerSourceViewport::HandleIsSourceMainText

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.h, строка 52 · prototype

```
FText STimecodeSynchronizerSourceViewport::HandleIsSourceMainText() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470664)

Комментарий исходника

```
Callback setuping the text if the source is the main source.
```

<a id="sym-470673"></a>

## STimecodeSynchronizerSourceViewport::GetAttachedSource

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerSourceViewport.h, строка 55 · prototype

```
const FTimecodeSynchronizerActiveTimecodedInputSource * STimecodeSynchronizerSourceViewport::GetAttachedSource() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470665)

Комментарий исходника

```
Get the attached Input source in TimecodeSynchronization.GetActiveSources() at the AttachedSourceIndex index
```

<a id="sym-470674"></a>

## STimecodeSynchronizerBarWidget::STimecodeSynchronizerBarWidget

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 26 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS STimecodeSynchronizerBarWidget::STimecodeSynchronizerBarWidget()
```

AST · строки 26–45

```
27 Инициализирует — : SWidget() , CurrentFrameWidth(10) , CurrentFrameValue(0) , CurrentFrame(0) , CurrentOwnerIndex(0) , MinOldestFrameTime(0) , MaxOldestFrameTime(0) , MinNewestFrameTime(0) , MaxNewestFrameTime(0) , DarkBrush(FAppStyle::GetBrush("ToolPanel.GroupBorder")) , BrightBrush(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox").BackgroundImageNormal) , FontMeasureService(FSlateApplication::Get().GetRenderer()->GetFontMeasureService()) , FontInfo(FCoreStyle::GetDefaultFontStyle("Regular", TimecodeSynchronizerBarWidget::TextSize)) , ColorSynchronizedSamples(0.0f, 0.5f, 0.0f, 1.0f) , ColorFutureSamples(0.5f, 0.5f, 0.0f, 1.0f) , ColorPastSamples(0.5f, 0.25f, 0.0f, 1.0f)
44 Записывает в bCanHaveChildren значение false
```

<a id="sym-470675"></a>

## STimecodeSynchronizerBarWidget::ComputeDesiredSize

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 47 · function

```
FVector2D STimecodeSynchronizerBarWidget::ComputeDesiredSize(float) const
```

AST · строки 47–50

```
49 Возвращает FVector2D(TimecodeSynchronizerBarWidget::Width, (TimecodeSynchronizer->GetSynchronizedSources().Num() + 1) * TimecodeSynchronizerBarWidget::RowHeight)
```

<a id="sym-470676"></a>

## STimecodeSynchronizerBarWidget::GetChildren

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 52 · function

```
FChildren * STimecodeSynchronizerBarWidget::GetChildren()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–55

```
54 Возвращает nullptr
```

<a id="sym-470677"></a>

## STimecodeSynchronizerBarWidget::OnArrangeChildren

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 57 · function

```
void STimecodeSynchronizerBarWidget::OnArrangeChildren(const FGeometry &,FArrangedChildren &) const
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-470678"></a>

## STimecodeSynchronizerBarWidget::Tick

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 61 · function

```
void STimecodeSynchronizerBarWidget::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 61–109

```
63 Если ((GFrameNumber % UpdateRate.Get()) == 0)
65   Записывает в CurrentFrameWidth значение FrameWidth.Get()
67   Объявляет — int32 SourceCount = TimecodeSynchronizer->GetSynchronizedSources().Num();
68   Если (SourceCount)
70     Объявляет — const FTimecodeSourceState& FirstSynchronizerRelativeState = TimecodeSynchronizer->GetSynchronizedSources()[0].GetSynchronizerRelativeState();
71     Записывает в MinOldestFrameTime значение FirstSynchronizerRelativeState.OldestAvailableSample.GetFrame().Value
72     Записывает в MaxOldestFrameTime значение FirstSynchronizerRelativeState.OldestAvailableSample.GetFrame().Value
73     Записывает в MinNewestFrameTime значение FirstSynchronizerRelativeState.NewestAvailableSample.GetFrame().Value
74     Записывает в MaxNewestFrameTime значение FirstSynchronizerRelativeState.NewestAvailableSample.GetFrame().Value
76     Цикл — for (int32 i = 1; i < SourceCount; i++)
78       Объявляет — const FTimecodeSourceState& SynchronizerRelativeState = TimecodeSynchronizer->GetSynchronizedSources()[i].GetSynchronizerRelativeState();
79       Записывает в MinOldestFrameTime значение FMath::Min(MinOldestFrameTime, SynchronizerRelativeState.OldestAvailableSample.GetFrame().Value)
80       Записывает в MaxOldestFrameTime значение FMath::Max(MaxOldestFrameTime, SynchronizerRelativeState.OldestAvailableSample.GetFrame().Value)
81       Записывает в MinNewestFrameTime значение FMath::Min(MinNewestFrameTime, SynchronizerRelativeState.NewestAvailableSample.GetFrame().Value)
82       Записывает в MaxNewestFrameTime значение FMath::Max(MaxNewestFrameTime, SynchronizerRelativeState.NewestAvailableSample.GetFrame().Value)
85     Обновляет MinOldestFrameTime операцией *= с CurrentFrameWidth
86     Обновляет MaxOldestFrameTime операцией *= с CurrentFrameWidth
87     Обновляет MinNewestFrameTime операцией *= с CurrentFrameWidth
88     Обновляет MaxNewestFrameTime операцией *= с CurrentFrameWidth
91   Вызывает DisplayData.Empty()
93   Цикл — for (int32 i = 0; i < SourceCount; i++)
95     Объявляет — FrameTimeDisplayData DisplayDataItem;
96     Объявляет — const FTimecodeSynchronizerActiveTimecodedInputSource& SynchronizedSource = TimecodeSynchronizer->GetSynchronizedSources()[i];
97     Объявляет — const FTimecodeSourceState& SynchronizerRelativeState = SynchronizedSource.GetSynchronizerRelativeState();
98     Записывает в DisplayDataItem.OldestFrameTime значение SynchronizerRelativeState.OldestAvailableSample.GetFrame().Value * CurrentFrameWidth
99     Записывает в DisplayDataItem.NewestFrameTime значение SynchronizerRelativeState.NewestAvailableSample.GetFrame().Value * CurrentFrameWidth
100     Записывает в DisplayDataItem.Name значение SynchronizedSource.GetDisplayName()
101     Вызывает DisplayData.Add(DisplayDataItem)
104   Записывает в CurrentFrameValue значение TimecodeSynchronizer->GetCurrentSystemFrameTime().GetFrame().Value
105   Записывает в CurrentFrameRate значение TimecodeSynchronizer->GetFrameRate()
106   Записывает в CurrentFrame значение TimecodeSynchronizer->GetCurrentSystemFrameTime().GetFrame().Value * CurrentFrameWidth
107   Записывает в CurrentOwnerIndex значение TimecodeSynchronizer->GetActiveMainSynchronizationTimecodedSourceIndex()
```

<a id="sym-470679"></a>

## STimecodeSynchronizerBarWidget::OnPaint

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 111 · function

```
int32 STimecodeSynchronizerBarWidget::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 111–251

```
113 Если (TimecodeSynchronizer.IsValid())
115   Объявляет — const int32 Delta = InAllottedGeometry.GetLocalSize().X;
117   Если (Delta <= 0)
119     Возвращает InLayerId
122   Операция — InLayerId++
124   Объявляет — const int32 SourceCount = DisplayData.Num();
126   Если (SourceCount)
128     Объявляет — const int32 HeaderOffsetY = InAllottedGeometry.GetLocalSize().Y / (SourceCount + 1);
129     Объявляет — const int32 SizeY = InAllottedGeometry.GetLocalSize().Y - HeaderOffsetY;
131     Объявляет — const int32 TextMinX = 0;
132     Объявляет — const int32 TextMaxX = InAllottedGeometry.GetLocalSize().X;
134     Вызывает DrawText( InAllottedGeometry, OutDrawElements, InLayerId, CenterJustification, FTimecode::FromFrameNumber(CurrentFrameValue, CurrentFrameRate, false).ToString() + FString(TEXT(" (0)")), FBox2D(FVector2D(TextMinX, 0), FVector2D(TextMaxX, HeaderOffsetY)), InWidgetStyle)
143     Объявляет — const int32 FrameValueOffset = int32((InAllottedGeometry.GetLocalSize().X / 2) / CurrentFrameWidth);
145     Вызывает DrawText( InAllottedGeometry, OutDrawElements, InLayerId, LeftJustification, FTimecode::FromFrameNumber(CurrentFrameValue - FrameValueOffset, CurrentFrameRate, false).ToString() + FString::Printf(TEXT(" (%d)"), -FrameValueOffset), FBox2D(FVector2D(TextMinX, 0), FVector2D(TextMaxX, HeaderOffsetY)), InWidgetStyle)
154     Вызывает DrawText( InAllottedGeometry, OutDrawElements, InLayerId, RightJustification, FTimecode::FromFrameNumber(CurrentFrameValue + FrameValueOffset, CurrentFrameRate, false).ToString() + FString::Printf(TEXT(" (%d)"), FrameValueOffset), FBox2D(FVector2D(TextMinX, 0), FVector2D(TextMaxX, HeaderOffsetY)), InWidgetStyle)
163     Цикл — for (int32 i = 0; i < SourceCount + 1; i++)
165       Вызывает DrawBoxWithBorder( InAllottedGeometry, OutDrawElements, InLayerId, 0, InAllottedGeometry.GetLocalSize().X, i * SizeY / SourceCount, i * SizeY / SourceCount + HeaderOffsetY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), DarkBrush, InWidgetStyle.GetForegroundColor())
180     Объявляет — const float ValidMinX = FMath::Clamp(InAllottedGeometry.GetLocalSize().X / 2 + InAllottedGeometry.GetLocalSize().X * (MaxOldestFrameTime - CurrentFrame) / Delta, 0.0f, InAllottedGeometry.GetLocalSize().X);
181     Объявляет — const float ValidMaxX = FMath::Clamp(InAllottedGeometry.GetLocalSize().X / 2 + InAllottedGeometry.GetLocalSize().X * (MinNewestFrameTime - CurrentFrame) / Delta, 0.0f, InAllottedGeometry.GetLocalSize().X);
183     Цикл — for (int32 i = 0; i < SourceCount; i++)
185       Объявляет — float MinX = FMath::Clamp(InAllottedGeometry.GetLocalSize().X / 2 + InAllottedGeometry.GetLocalSize().X * (DisplayData[i].OldestFrameTime - CurrentFrame) / Delta, 0.0f, InAllottedGeometry.GetLocalSize().X);
186       Объявляет — float MaxX = FMath::Clamp(InAllottedGeometry.GetLocalSize().X / 2 + InAllottedGeometry.GetLocalSize().X * (DisplayData[i].NewestFrameTime - CurrentFrame) / Delta, 0.0f, InAllottedGeometry.GetLocalSize().X);
188       Объявляет — float MinY = i * SizeY / SourceCount + HeaderOffsetY;
189       Объявляет — float MaxY = (i + 1) * SizeY / SourceCount + HeaderOffsetY;
191       Если (MinX < ValidMinX)
193         Если (MaxX < ValidMinX)
195           Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, MinX, MaxX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, ColorPastSamples)
197         Иначе
197           Если (MaxX < ValidMaxX)
199             Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, MinX, ValidMinX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, ColorPastSamples)
200             Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, ValidMinX, MaxX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, ColorSynchronizedSamples)
202           Иначе
204             Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, MinX, ValidMinX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, ColorPastSamples)
205             Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, ValidMinX, ValidMaxX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, ColorSynchronizedSamples)
206             Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, ValidMaxX, MaxX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, ColorFutureSamples)
209       Иначе
209         Если (MinX < ValidMaxX)
211           Если (MaxX < ValidMaxX)
213             Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, MinX, MaxX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, ColorSynchronizedSamples)
215           Иначе
217             Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, MinX, ValidMaxX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, ColorSynchronizedSamples)
218             Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, ValidMaxX, MaxX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, ColorFutureSamples)
221         Иначе
223           Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, MinX, MaxX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, ColorFutureSamples)
226       Записывает в MinX значение FMath::Clamp(InAllottedGeometry.GetLocalSize().X / 2 + InAllottedGeometry.GetLocalSize().X * 0 / Delta, 0.0f, InAllottedGeometry.GetLocalSize().X)
227       Записывает в MaxX значение FMath::Clamp(InAllottedGeometry.GetLocalSize().X / 2 + InAllottedGeometry.GetLocalSize().X * CurrentFrameWidth / Delta, 0.0f, InAllottedGeometry.GetLocalSize().X)
229       Если ((MaxOldestFrameTime <= CurrentFrame) && (CurrentFrame <= MinNewestFrameTime))
231         Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, MinX, MaxX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, FLinearColor::Green)
233       Иначе
235         Вызывает DrawBoxWithBorder(InAllottedGeometry, OutDrawElements, InLayerId, MinX, MaxX, MinY, MaxY, InWidgetStyle, DarkBrush, InWidgetStyle.GetColorAndOpacityTint(), BrightBrush, FLinearColor::Red)
238       Вызывает DrawText( InAllottedGeometry, OutDrawElements, InLayerId, LeftJustification, FString::Printf(TEXT("[%d] - %s %s (%d)"), i, *DisplayData[i].Name, (i == CurrentOwnerIndex) ? TEXT(" - Owner") : TEXT(""), (DisplayData[i].NewestFrameTime - DisplayData[i].OldestFrameTime) / CurrentFrameWidth), FBox2D(FVector2D(TextMinX, MinY), FVector2D(TextMaxX, MaxY)), InWidgetStyle)
250 Возвращает InLayerId
```

<a id="sym-470680"></a>

## STimecodeSynchronizerBarWidget::DrawBoxWithBorder

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 253 · function

```
void STimecodeSynchronizerBarWidget::DrawBoxWithBorder(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,float InMinX,float InMaxX,float InMinY,float InMaxY,const FWidgetStyle & InWidgetStyle,const FSlateBrush * InBorderBrush,const FLinearColor & InBorderTint,const FSlateBrush * InInsideBrush,const FLinearColor & InInsideTint) const
```

AST · строки 253–280

```
255 Если (((InMaxX - InMinX) <= 0) || ((InMaxY - InMinY) <= 0))
257   Завершает вызов без значения
260 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry(FVector2D(InMaxX - InMinX, InMaxY - InMinY), FSlateLayoutTransform(FVector2D(InMinX, InMinY))), InBorderBrush, ESlateDrawEffect::None, InInsideBrush->GetTint(InWidgetStyle) * InBorderTint)
268 Если (((InMaxX - InMinX) <= 2) || ((InMaxY - InMinY) <= 2))
270   Завершает вызов без значения
273 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry(FVector2D(InMaxX - InMinX-2, InMaxY - InMinY-2), FSlateLayoutTransform(FVector2D(InMinX+1, InMinY+1))), InInsideBrush, ESlateDrawEffect::None, InInsideBrush->GetTint(InWidgetStyle) * InInsideTint)
```

<a id="sym-470681"></a>

## STimecodeSynchronizerBarWidget::DrawText

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 282 · function

```
void STimecodeSynchronizerBarWidget::DrawText(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,uint32 InLayerId,Justification InJustification,const FString & InText,const FBox2D & InRegion,const FWidgetStyle & InWidgetStyle) const
```

AST · строки 282–307

```
284 Объявляет — const float BorderOffsetX = 3;
285 Объявляет — FVector2D Size = FontMeasureService->Measure(InText, FontInfo);
286 Объявляет — float VOffset = InRegion.Min.Y + (InRegion.GetSize().Y - Size.Y) / 2;
287 Объявляет — float HOffset = BorderOffsetX;
289 Если (InJustification == CenterJustification)
291   Записывает в HOffset значение (InRegion.GetSize().X - Size.X) / 2
293 Иначе
293   Если (InJustification == RightJustification)
295     Записывает в HOffset значение InRegion.GetSize().X - Size.X - BorderOffsetX
298 Вызывает FSlateDrawElement::MakeText( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry(InRegion.GetSize() - FVector2D(HOffset, VOffset), FSlateLayoutTransform(FVector2D(HOffset, VOffset))), InText, FontInfo, ESlateDrawEffect::None, InWidgetStyle.GetColorAndOpacityTint())
```

<a id="sym-470682"></a>

## STimecodeSynchronizerBarWidget::Construct

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 309 · function

```
void STimecodeSynchronizerBarWidget::Construct(const FArguments & InArgs,UTimecodeSynchronizer & InTimecodeSynchronizer)
```

AST · строки 309–316

```
311 Записывает в UpdateRate значение InArgs._UpdateRate
312 Записывает в FrameWidth значение InArgs._FrameWidth
314 Вызывает TimecodeSynchronizer.Reset(&InTimecodeSynchronizer)
315 Вызывает SetCanTick(true)
```

<a id="sym-470683"></a>

## STimecodeSynchronizerBarWidget::SetUpdateRate

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 318 · function

```
void STimecodeSynchronizerBarWidget::SetUpdateRate(int32 InUpdateFrequency)
```

Передаёт управление UpdateRate.Set с аргументами InUpdateFrequency. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает UpdateRate.Set(InUpdateFrequency)
```

<a id="sym-470684"></a>

## STimecodeSynchronizerBarWidget::SetFrameWidth

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 323 · function

```
void STimecodeSynchronizerBarWidget::SetFrameWidth(int32 InFrameWidth)
```

Передаёт управление FrameWidth.Set с аргументами InFrameWidth. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает FrameWidth.Set(InFrameWidth)
```

<a id="sym-470685"></a>

## STimecodeSynchronizerWidget::Construct

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 328 · function

```
void STimecodeSynchronizerWidget::Construct(const FArguments & InArgs,UTimecodeSynchronizer & InTimecodeSynchronizer)
```

AST · строки 328–394

```
330 Записывает в BarWidget значение SNew(STimecodeSynchronizerBarWidget, InTimecodeSynchronizer)
332 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(0.3f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Update Rate (Frame)"))) ] ] + SSplitter::Slot() .Value(0.3f) [ SNew(SSpinBox<int32>) .MinValue(1) .MaxValue(60) .Value(1) .Delta(1) .OnValueChanged(this, &STimecodeSynchronizerWidget::SetUpdateRate) ] + SSplitter::Slot() .Value(0.3f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Frame Display Width (Pixels)"))) ] ] + SSplitter::Slot() .Value(0.3f) [ SNew(SSpinBox<int32>) .MinValue(10) .MaxValue(100) .Value(10) .Delta(10) .OnValueChanged(this, &STimecodeSynchronizerWidget::SetFrameWidth) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ BarWidget.ToSharedRef() ] ]
```

<a id="sym-470686"></a>

## STimecodeSynchronizerWidget::SetUpdateRate

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 396 · function

```
void STimecodeSynchronizerWidget::SetUpdateRate(int32 InUpdateRate)
```

Передаёт управление BarWidget->SetUpdateRate с аргументами InUpdateRate. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает BarWidget->SetUpdateRate(InUpdateRate)
```

<a id="sym-470687"></a>

## STimecodeSynchronizerWidget::SetFrameWidth

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.cpp, строка 401 · function

```
void STimecodeSynchronizerWidget::SetFrameWidth(int32 InFrameWidth)
```

Передаёт управление BarWidget->SetFrameWidth с аргументами InFrameWidth. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает BarWidget->SetFrameWidth(InFrameWidth)
```

<a id="sym-470688"></a>

## STimecodeSynchronizerBarWidget::STimecodeSynchronizerBarWidget

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 19 · prototype

```
STimecodeSynchronizerBarWidget::STimecodeSynchronizerBarWidget()
```

Вхождение вызова · строки 19–19

```
19 В теле другой функции вызывается STimecodeSynchronizerBarWidget(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-470689"></a>

## STimecodeSynchronizerBarWidget::SLATE_BEGIN_ARGS

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 21 · function

```
STimecodeSynchronizerBarWidget::SLATE_BEGIN_ARGS(STimecodeSynchronizerBarWidget)
```

AST · строки 21–24

```
22 Инициализирует — : _UpdateRate(1) , _FrameWidth(10)
24 Пустое тело функции.
```

<a id="sym-470690"></a>

## STimecodeSynchronizerBarWidget::SLATE_ATTRIBUTE

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 25 · prototype

```
STimecodeSynchronizerBarWidget::SLATE_ATTRIBUTE(int32,UpdateRate)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-470691"></a>

## STimecodeSynchronizerBarWidget::SLATE_ATTRIBUTE

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 26 · prototype

```
STimecodeSynchronizerBarWidget::SLATE_ATTRIBUTE(int32,FrameWidth)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-470692"></a>

## STimecodeSynchronizerBarWidget::ComputeDesiredSize

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 30 · prototype

```
FVector2D STimecodeSynchronizerBarWidget::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470675)

<a id="sym-470693"></a>

## STimecodeSynchronizerBarWidget::GetChildren

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 31 · prototype

```
FChildren * STimecodeSynchronizerBarWidget::GetChildren()
```

[Разбор связанной реализации](symbols-0471.md#sym-470676)

<a id="sym-470694"></a>

## STimecodeSynchronizerBarWidget::OnArrangeChildren

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 32 · prototype

```
void STimecodeSynchronizerBarWidget::OnArrangeChildren(const FGeometry &,FArrangedChildren &) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470677)

<a id="sym-470695"></a>

## STimecodeSynchronizerBarWidget::Tick

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 33 · prototype

```
void STimecodeSynchronizerBarWidget::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0471.md#sym-470678)

<a id="sym-470696"></a>

## STimecodeSynchronizerBarWidget::OnPaint

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 34 · prototype

```
int32 STimecodeSynchronizerBarWidget::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470679)

<a id="sym-470697"></a>

## STimecodeSynchronizerBarWidget::Construct

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 35 · prototype

```
void STimecodeSynchronizerBarWidget::Construct(const FArguments & InArgs,UTimecodeSynchronizer & InTimecodeSynchronizer)
```

[Разбор связанной реализации](symbols-0471.md#sym-470682)

<a id="sym-470698"></a>

## STimecodeSynchronizerBarWidget::SetUpdateRate

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 38 · prototype

```
void STimecodeSynchronizerBarWidget::SetUpdateRate(int32 InUpdateFrequency)
```

[Разбор связанной реализации](symbols-0471.md#sym-470683)

<a id="sym-470699"></a>

## STimecodeSynchronizerBarWidget::SetFrameWidth

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 39 · prototype

```
void STimecodeSynchronizerBarWidget::SetFrameWidth(int32 InFrameWidth)
```

[Разбор связанной реализации](symbols-0471.md#sym-470684)

<a id="sym-470700"></a>

## STimecodeSynchronizerBarWidget::DrawBoxWithBorder

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 49 · prototype

```
void STimecodeSynchronizerBarWidget::DrawBoxWithBorder(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,float InMinX,float InMaxX,float InMinY,float InMaxY,const FWidgetStyle & InWidgetStyle,const FSlateBrush * InBorderBrush,const FLinearColor & InBorderTint,const FSlateBrush * InInsideBrush,const FLinearColor & InInsideTint) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470680)

<a id="sym-470701"></a>

## STimecodeSynchronizerBarWidget::DrawText

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 50 · prototype

```
void STimecodeSynchronizerBarWidget::DrawText(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,uint32 InLayerId,Justification InJustification,const FString & InText,const FBox2D & InRegion,const FWidgetStyle & InWidgetStyle) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470681)

<a id="sym-470702"></a>

## STimecodeSynchronizerWidget::SLATE_BEGIN_ARGS

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 92 · function

```
STimecodeSynchronizerWidget::SLATE_BEGIN_ARGS(STimecodeSynchronizerWidget)
```

AST · строки 92–93

```
93 Пустое тело функции.
```

<a id="sym-470703"></a>

## STimecodeSynchronizerWidget::Construct

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 97 · prototype

```
void STimecodeSynchronizerWidget::Construct(const FArguments & InArgs,UTimecodeSynchronizer & InTimecodeSynchronizer)
```

[Разбор связанной реализации](symbols-0471.md#sym-470685)

<a id="sym-470704"></a>

## STimecodeSynchronizerWidget::SetUpdateRate

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 99 · prototype

```
void STimecodeSynchronizerWidget::SetUpdateRate(int32 InUpdateRate)
```

[Разбор связанной реализации](symbols-0471.md#sym-470686)

<a id="sym-470705"></a>

## STimecodeSynchronizerWidget::SetFrameWidth

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Private/Widgets/STimecodeSynchronizerWidget.h, строка 100 · prototype

```
void STimecodeSynchronizerWidget::SetFrameWidth(int32 InFrameWidth)
```

[Разбор связанной реализации](symbols-0471.md#sym-470687)

<a id="sym-470706"></a>

## ITimecodeSynchronizerEditorModule::Get

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Public/TimecodeSynchronizerEditorModule.h, строка 19 · function

```
ITimecodeSynchronizerEditorModule & ITimecodeSynchronizerEditorModule::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::LoadModuleChecked<ITimecodeSynchronizerEditorModule>(TIMECODESYNCHRONIZEREDITOR_MODULE_NAME)
```

<a id="sym-470707"></a>

## ITimecodeSynchronizerEditorModule::IsAvailable

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Public/TimecodeSynchronizerEditorModule.h, строка 28 · function

```
bool ITimecodeSynchronizerEditorModule::IsAvailable()
```

AST · строки 28–31

```
30 Возвращает FModuleManager::Get().IsModuleLoaded(TIMECODESYNCHRONIZEREDITOR_MODULE_NAME)
```

<a id="sym-470708"></a>

## UTimecodeSynchronizerFactory::FactoryCreateNew

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/Public/TimecodeSynchronizerFactory.h, строка 17 · prototype

```
UObject * UTimecodeSynchronizerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0471.md#sym-470602)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-470709"></a>

## ApplyColorTransformRGB

Plugins/Media/TmvMedia/Shaders/Private/TmvColorProcessing.ush, строка 13 · function

```
float3 ApplyColorTransformRGB(float3 InColor,float4x4 InColorSpaceMatrix,uint InEOTF)
```

AST · строки 13–32

```
16 Выбор ветви — switch(InEOTF)
18   Ветка UE_Color_EEncoding_sRGB
18     Записывает в InColor значение sRGBToLinear(InColor)
18     Выходит из ближайшего цикла или switch — break;
19   Ветка UE_Color_EEncoding_ST2084
19     Записывает в InColor значение ST2084ToLinear(InColor)
19     Выходит из ближайшего цикла или switch — break;
20   Ветка UE_Color_EEncoding_SLog3
20     Записывает в InColor значение SLog3ToLinear(InColor)
20     Выходит из ближайшего цикла или switch — break;
21   Ветка UE_Color_EEncoding_HLG
21     Записывает в InColor значение HLGToLinear(InColor)
21     Выходит из ближайшего цикла или switch — break;
22   Ветка default
22     Выходит из ближайшего цикла или switch — break;
26 Объявляет — float3 OutColor;
27 Объявляет — float4 Color = float4(InColor, 1);
28 Записывает в OutColor.x значение dot(InColorSpaceMatrix[0], Color)
29 Записывает в OutColor.y значение dot(InColorSpaceMatrix[1], Color)
30 Записывает в OutColor.z значение dot(InColorSpaceMatrix[2], Color)
31 Возвращает OutColor
```

<a id="sym-470710"></a>

## YuvToRgb

Plugins/Media/TmvMedia/Shaders/Private/TmvColorProcessing.ush, строка 34 · function

```
float3 YuvToRgb(float3 InYUV,float4x4 InYUVMatrix)
```

AST · строки 34–44

```
36 Объявляет — float3 Color;
37 Объявляет — float4 YUV4 = float4(InYUV, 1);
38 Записывает в Color.x значение dot(InYUVMatrix[0], YUV4)
39 Записывает в Color.y значение dot(InYUVMatrix[1], YUV4)
40 Записывает в Color.z значение dot(InYUVMatrix[2], YUV4)
43 Возвращает max(Color, 0.0f)
```

<a id="sym-470711"></a>

## ApplyColorTransform

Plugins/Media/TmvMedia/Shaders/Private/TmvColorProcessing.ush, строка 47 · function

```
float3 ApplyColorTransform(float3 InYUV,float4x4 InYUVMatrix,float4x4 InColorSpaceMatrix,uint InEOTF)
```

AST · строки 47–50

```
49 Возвращает ApplyColorTransformRGB(YuvToRgb(InYUV, InYUVMatrix), InColorSpaceMatrix, InEOTF)
```

<a id="sym-470712"></a>

## DrawRectangle

Plugins/Media/TmvMedia/Shaders/Private/TmvStructuredBufferSwizzler.usf, строка 89 · prototype

```
DrawRectangle(InPosition,InTexCoord,OutPosition,OutUVAndScreenPos)
```

Вхождение вызова · строки 89–89

```
89 В теле другой функции вызывается DrawRectangle(InPosition, InTexCoord, OutPosition, OutUVAndScreenPos). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-470713"></a>

## GetBufferValue

Plugins/Media/TmvMedia/Shaders/Private/TmvStructuredBufferSwizzler.usf, строка 93 · function

```
float GetBufferValue(int BufferOffset)
```

AST · строки 93–113

```
98 Объявляет — int UnpackedLocation = BufferOffset;
100 Объявляет — int Remainder = UnpackedLocation % 2;
103 Объявляет — int PackedPosition = (UnpackedLocation - Remainder) >> 1;
105 Объявляет — uint PackedValue = (UnswizzledBuffer[PackedPosition] >> (16 * Remainder)) & 0xffff;
107 Ветка препроцессора — #if ELEMENT_FORMAT == 0
109   Возвращает (half)f16tof32(PackedValue)
110   Ветка препроцессора — #else
111     Возвращает (float)PackedValue
```

<a id="sym-470714"></a>

## GetBufferPositions_PartialTiles

Plugins/Media/TmvMedia/Shaders/Private/TmvStructuredBufferSwizzler.usf, строка 116 · function

```
void GetBufferPositions_PartialTiles(in int2 InPixelPos,out int4 OutBufferPositions)
```

AST · строки 116–153

```
118 Объявляет — int2 TileCoord = int2(ceil(InPixelPos.x / TileSize.x), ceil(InPixelPos.y / TileSize.y));
119 Объявляет — FTileDesc TileDesc = TileMappingBuffer[TileCoord.y * NumTiles.x + TileCoord.x];
121 Объявляет — int xTileCoord = (InPixelPos.x) % TileSize.x;
122 Объявляет — int yTileCoord = (InPixelPos.y) % TileSize.y;
125 Записывает в OutBufferPositions значение 0
136 Если (TileDesc.Strides[0] == 0)
138   Записывает в OutBufferPositions значение int4(-1, -1, -1, -1)
139   Завершает вызов без значения
143 Записывает в OutBufferPositions[0] значение TileDesc.Offsets[0] + yTileCoord * TileDesc.Strides[0] + xTileCoord
146 Цикл — for (int i=1; i < NUM_CHANNELS; ++i)
149   Записывает в OutBufferPositions[i] значение TileDesc.Offsets[i] + (yTileCoord / PlaneHeightRatios[i]) * TileDesc.Strides[i] + xTileCoord / PlaneWidthRatios[i]
```

<a id="sym-470715"></a>

## GetBufferPositions_RenderTiles

Plugins/Media/TmvMedia/Shaders/Private/TmvStructuredBufferSwizzler.usf, строка 156 · function

```
void GetBufferPositions_RenderTiles(in int2 InPixelPos,out int4 OutBufferPositions)
```

AST · строки 156–181

```
159 Объявляет — int TileX = floor((InPixelPos.x) / TileSize.x);
160 Объявляет — int TileY = floor((InPixelPos.y) / TileSize.y);
162 Объявляет — int xTileCoord = (InPixelPos.x) % TileSize.x;
163 Объявляет — int yTileCoord = (InPixelPos.y) % TileSize.y;
165 Объявляет — int TileBufferOffset = TileY * NumTiles.x + TileX * TileBufferFullStride;
168 Записывает в OutBufferPositions значение 0
171 Записывает в OutBufferPositions[0] значение TileBufferOffset + TileBufferOffsets[0] + yTileCoord * TileBufferStrides[0] + xTileCoord
174 Цикл — for (int i=1; i < NUM_CHANNELS; ++i)
177   Записывает в OutBufferPositions[i] значение TileBufferOffset + TileBufferOffsets[i] + (yTileCoord / PlaneHeightRatios[i]) * TileBufferStrides[i] + xTileCoord / PlaneWidthRatios[i]
```

<a id="sym-470716"></a>

## GetBufferPositions_Planar

Plugins/Media/TmvMedia/Shaders/Private/TmvStructuredBufferSwizzler.usf, строка 184 · function

```
void GetBufferPositions_Planar(in int2 InPixelPos,out int4 OutBufferPositions)
```

AST · строки 184–200

```
187 Записывает в OutBufferPositions значение 0
190 Записывает в OutBufferPositions[0] значение PlaneBufferOffsets[0] + InPixelPos.y * PlaneBufferStrides[0] + InPixelPos.x
193 Цикл — for (int i=1; i < NUM_CHANNELS; ++i)
196   Записывает в OutBufferPositions[i] значение PlaneBufferOffsets[i] + (InPixelPos.y / PlaneHeightRatios[i]) * PlaneBufferStrides[i] + InPixelPos.x / PlaneWidthRatios[i]
```

<a id="sym-470717"></a>

## SampleComponent

Plugins/Media/TmvMedia/Shaders/Private/TmvTextureBufferSwizzler.usf, строка 36 · function

```
float SampleComponent(Texture2D InTexture,float2 UV)
```

AST · строки 36–39

```
38 Возвращает Texture2DSample(InTexture, InPlaneTextureSampler, UV).r
```

<a id="sym-470718"></a>

## GenericColorTransform

Plugins/Media/TmvMedia/Shaders/Private/TmvTextureYuvConverter.usf, строка 35 · function

```
float3 GenericColorTransform(float3 InColor,float4x4 InMatrix)
```

AST · строки 35–43

```
37 Объявляет — float3 OutColor;
38 Объявляет — float4 Color = float4(InColor, 1);
39 Записывает в OutColor.x значение dot(InMatrix[0], Color)
40 Записывает в OutColor.y значение dot(InMatrix[1], Color)
41 Записывает в OutColor.z значение dot(InMatrix[2], Color)
42 Возвращает OutColor
```

<a id="sym-470719"></a>

## LinearToSLog3

Plugins/Media/TmvMedia/Shaders/Private/TmvTextureYuvConverter.usf, строка 48 · function

```
float3 LinearToSLog3(float3 Value)
```

AST · строки 48–53

```
50 Возвращает select(Value >= 0.01125000f, (420.0f + log10((Value + 0.01f) / 0.19f) * 261.5f) / 1023.0f, (Value * 76.2102946929f / 0.01125f + 95.0f) / 1023.0f)
```

<a id="sym-470720"></a>

## EncodeTransferFunction

Plugins/Media/TmvMedia/Shaders/Private/TmvTextureYuvConverter.usf, строка 55 · function

```
float3 EncodeTransferFunction(float3 InColor,uint InEOTF)
```

AST · строки 55–81

```
57 Выбор ветви — switch(InEOTF)
59   Ветка UE_Color_EEncoding_sRGB
60     Записывает в InColor значение LinearToSrgb(InColor)
61     Выходит из ближайшего цикла или switch — break;
63   Ветка UE_Color_EEncoding_ST2084
64     Записывает в InColor значение LinearToST2084(InColor)
65     Выходит из ближайшего цикла или switch — break;
67   Ветка UE_Color_EEncoding_SLog3
68     Записывает в InColor значение LinearToSLog3(InColor)
69     Выходит из ближайшего цикла или switch — break;
71   Ветка UE_Color_EEncoding_HLG
74     Записывает в InColor значение min(LinearToHLG(InColor), 1.0f)
75     Выходит из ближайшего цикла или switch — break;
77   Ветка default
78     Выходит из ближайшего цикла или switch — break;
80 Возвращает InColor
```

<a id="sym-470721"></a>

## ScreenPosToUV

Plugins/Media/TmvMedia/Shaders/Private/TmvTextureYuvConverter.usf, строка 84 · function

```
float2 ScreenPosToUV(float2 InScreenPos)
```

AST · строки 84–87

```
86 Возвращает InScreenPos * UVScaleAndOffset.xy + UVScaleAndOffset.zw
```

<a id="sym-470722"></a>

## FApvMediaTmvEncoderOptions::FApvMediaTmvEncoderOptions

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTmvEncoderOptions.h, строка 21 · function

```
FApvMediaTmvEncoderOptions::FApvMediaTmvEncoderOptions()
```

AST · строки 21–29

```
24 Записывает в bEnableColorManagement значение true
25 Записывает в DestinationColorSpace значение ETextureColorSpace::TCS_sRGB
26 Записывает в DestinationEncoding значение ETmvMediaEncoderEncoding::sRGB
27 Записывает в YuvMatrix значение ETmvMediaEncoderColorMatrix::Rec709
28 Записывает в YuvMatrixRange значение ETmvMediaEncoderColorMatrixRange::Full
```

<a id="sym-470723"></a>

## FApvMediaTmvEncoderOptions::~FApvMediaTmvEncoderOptions

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTmvEncoderOptions.h, строка 31 · prototype

```
FApvMediaTmvEncoderOptions::~FApvMediaTmvEncoderOptions()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-470724"></a>

## FApvMediaTmvEncoderOptions::GetEncoderName

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTmvEncoderOptions.h, строка 34 · prototype

```
UE_API FName FApvMediaTmvEncoderOptions::GetEncoderName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470896)

Комментарий исходника

```
~ Begin FTmvMediaEncoderOptions
```

<a id="sym-470725"></a>

## FApvMediaTmvEncoderOptions::GetFileSequenceExtension

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTmvEncoderOptions.h, строка 35 · function

```
FString FApvMediaTmvEncoderOptions::GetFileSequenceExtension() const
```

Возвращает результат TEXT с аргументами "apv1". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает TEXT("apv1")
```

<a id="sym-470726"></a>

## FApvMediaTmvEncoderOptions::GetCodecFourCC

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTmvEncoderOptions.h, строка 36 · prototype

```
UE_API uint32 FApvMediaTmvEncoderOptions::GetCodecFourCC() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470897)

<a id="sym-470727"></a>

## FApvMediaTmvEncoderOptions::GetSupportedDestinationColorSpaces

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTmvEncoderOptions.h, строка 38 · function

```
void FApvMediaTmvEncoderOptions::GetSupportedDestinationColorSpaces(TArray<ETextureColorSpace> & OutSupportedColorSpaces) const
```

AST · строки 38–43

```
42 Записывает в OutSupportedColorSpaces значение { ETextureColorSpace::TCS_sRGB, ETextureColorSpace::TCS_Rec2020 }
```

<a id="sym-470728"></a>

## FApvMediaTmvEncoderOptions::GetSupportedDestinationEncodings

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTmvEncoderOptions.h, строка 45 · function

```
void FApvMediaTmvEncoderOptions::GetSupportedDestinationEncodings(TArray<ETmvMediaEncoderEncoding> & OutSupportedEncodings) const
```

AST · строки 45–54

```
47 Записывает в OutSupportedEncodings значение { ETmvMediaEncoderEncoding::Linear, ETmvMediaEncoderEncoding::sRGB, ETmvMediaEncoderEncoding::ST2084, ETmvMediaEncoderEncoding::SLog3, ETmvMediaEncoderEncoding::HLG, }
```

<a id="sym-470729"></a>

## FApvMediaTmvEncoderOptions::GetChromaFormat

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTmvEncoderOptions.h, строка 58 · function

```
EApvMediaChromaFormat FApvMediaTmvEncoderOptions::GetChromaFormat() const
```

Возвращает результат UE::ApvMedia::GetChromaFormat с аргументами Profile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает UE::ApvMedia::GetChromaFormat(Profile)
```

<a id="sym-470730"></a>

## FApvMediaTmvEncoderOptions::GetBitDepth

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTmvEncoderOptions.h, строка 64 · function

```
int8 FApvMediaTmvEncoderOptions::GetBitDepth() const
```

Возвращает результат UE::ApvMedia::GetBitDepth с аргументами Profile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает UE::ApvMedia::GetBitDepth(Profile)
```

<a id="sym-470731"></a>

## UE::ApvMedia::GetChromaFormat

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTypes.h, строка 170 · function

```
EApvMediaChromaFormat UE::ApvMedia::GetChromaFormat(const EApvMediaProfile InProfile)
```

AST · строки 170–191

```
172 Выбор ветви — switch (InProfile)
174   Ветка EApvMediaProfile::YCbCr400_10
175     Возвращает EApvMediaChromaFormat::YCbCr400
176   Ветка EApvMediaProfile::YCbCr422_10
177     Возвращает EApvMediaChromaFormat::YCbCr422
178   Ветка EApvMediaProfile::YCbCr422_12
179     Возвращает EApvMediaChromaFormat::YCbCr422
180   Ветка EApvMediaProfile::YCbCr444_10
181     Возвращает EApvMediaChromaFormat::YCbCr444
182   Ветка EApvMediaProfile::YCbCr444_12
183     Возвращает EApvMediaChromaFormat::YCbCr444
184   Ветка EApvMediaProfile::YCbCr4444_10
185     Возвращает EApvMediaChromaFormat::YCbCrA4444
186   Ветка EApvMediaProfile::YCbCr4444_12
187     Возвращает EApvMediaChromaFormat::YCbCrA4444
188   Ветка default
189     Возвращает EApvMediaChromaFormat::YCbCr422
```

<a id="sym-470732"></a>

## UE::ApvMedia::GetBitDepth

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTypes.h, строка 194 · function

```
int8 UE::ApvMedia::GetBitDepth(const EApvMediaProfile InProfile)
```

AST · строки 194–215

```
196 Выбор ветви — switch (InProfile)
198   Ветка EApvMediaProfile::YCbCr400_10
199     Возвращает 10
200   Ветка EApvMediaProfile::YCbCr422_10
201     Возвращает 10
202   Ветка EApvMediaProfile::YCbCr422_12
203     Возвращает 12
204   Ветка EApvMediaProfile::YCbCr444_10
205     Возвращает 10
206   Ветка EApvMediaProfile::YCbCr444_12
207     Возвращает 12
208   Ветка EApvMediaProfile::YCbCr4444_10
209     Возвращает 10
210   Ветка EApvMediaProfile::YCbCr4444_12
211     Возвращает 12
212   Ветка default
213     Возвращает 10
```

<a id="sym-470733"></a>

## UE::ApvMedia::GetNumComponents

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTypes.h, строка 218 · function

```
int32 UE::ApvMedia::GetNumComponents(const EApvMediaChromaFormat InFormat)
```

AST · строки 218–233

```
220 Выбор ветви — switch (InFormat)
222   Ветка EApvMediaChromaFormat::YCbCr400
223     Возвращает 1
224   Ветка EApvMediaChromaFormat::YCbCr422
225   Ветка EApvMediaChromaFormat::YCbCr422_P2
226   Ветка EApvMediaChromaFormat::YCbCr444
227     Возвращает 3
228   Ветка EApvMediaChromaFormat::YCbCrA4444
229     Возвращает 4
230   Ветка default
231     Возвращает 3
```

<a id="sym-470734"></a>

## UE::ApvMedia::GetNumPlanes

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTypes.h, строка 236 · function

```
int32 UE::ApvMedia::GetNumPlanes(const EApvMediaChromaFormat InFormat)
```

AST · строки 236–252

```
238 Выбор ветви — switch (InFormat)
240   Ветка EApvMediaChromaFormat::YCbCr400
241     Возвращает 1
242   Ветка EApvMediaChromaFormat::YCbCr422_P2
243     Возвращает 2
244   Ветка EApvMediaChromaFormat::YCbCr422
245   Ветка EApvMediaChromaFormat::YCbCr444
246     Возвращает 3
247   Ветка EApvMediaChromaFormat::YCbCrA4444
248     Возвращает 4
249   Ветка default
250     Возвращает 3
```

<a id="sym-470735"></a>

## UE::ApvMedia::GetPlaneNumComponents

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTypes.h, строка 255 · function

```
int32 UE::ApvMedia::GetPlaneNumComponents(const int32 InPlaneIndex,const EApvMediaChromaFormat InFormat)
```

AST · строки 255–262

```
257 Если (InFormat == EApvMediaChromaFormat::YCbCr422_P2)
259   Возвращает InPlaneIndex == 0 ? 1 : 2
261 Возвращает 1
```

<a id="sym-470736"></a>

## UE::ApvMedia::GetSubWidthC

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTypes.h, строка 265 · function

```
int32 UE::ApvMedia::GetSubWidthC(const EApvMediaChromaFormat InFormat)
```

AST · строки 265–273

```
268 Если (InFormat == EApvMediaChromaFormat::YCbCr422_P2 || InFormat == EApvMediaChromaFormat::YCbCr422)
270   Возвращает 2
272 Возвращает 1
```

<a id="sym-470737"></a>

## UE::ApvMedia::GetSubHeightC

Plugins/Media/TmvMedia/Source/ApvMedia/Internal/ApvMediaTypes.h, строка 276 · function

```
int32 UE::ApvMedia::GetSubHeightC(const EApvMediaChromaFormat InFormat)
```

AST · строки 276–282

```
281 Возвращает 1
```

<a id="sym-470738"></a>

## UE::ApvMedia::GetApvErrorString

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 9 · function

```
const TCHAR * UE::ApvMedia::GetApvErrorString(int32 InError)
```

AST · строки 9–50

```
11 Выбор ветви — switch (InError)
13   Ветка OAPV_ERR
14     Возвращает TEXT("Generic Error")
15   Ветка OAPV_ERR_INVALID_ARGUMENT
16     Возвращает TEXT("Invalid argument")
17   Ветка OAPV_ERR_OUT_OF_MEMORY
18     Возвращает TEXT("Out of memory")
19   Ветка OAPV_ERR_REACHED_MAX
20     Возвращает TEXT("reached max")
21   Ветка OAPV_ERR_UNSUPPORTED
22     Возвращает TEXT("Unsupported operation")
23   Ветка OAPV_ERR_UNEXPECTED
24     Возвращает TEXT("Unexpected error")
25   Ветка OAPV_ERR_UNSUPPORTED_COLORSPACE
26     Возвращает TEXT("Unsupported color space")
27   Ветка OAPV_ERR_MALFORMED_BITSTREAM
28     Возвращает TEXT("Malformed bitstream")
29   Ветка OAPV_ERR_OUT_OF_BS_BUF
30     Возвращает TEXT("Bitstream buffer too small")
31   Ветка OAPV_ERR_NOT_FOUND
32     Возвращает TEXT("Not found")
33   Ветка OAPV_ERR_FAILED_SYSCALL
34     Возвращает TEXT("System call failed")
35   Ветка OAPV_ERR_INVALID_PROFILE
36     Возвращает TEXT("Invalid profile")
37   Ветка OAPV_ERR_INVALID_LEVEL
38     Возвращает TEXT("Invalid level")
39   Ветка OAPV_ERR_INVALID_WIDTH
40     Возвращает TEXT("Invalid width")
41   Ветка OAPV_ERR_INVALID_HEIGHT
42     Возвращает TEXT("Invalid height")
43   Ветка OAPV_ERR_INVALID_QP
44     Возвращает TEXT("Invalid QP")
45   Ветка OAPV_ERR_INVALID_FAMILY
46     Возвращает TEXT("Invalid Family Number")
47   Ветка default
48     Возвращает TEXT("Unknown error")
```

<a id="sym-470739"></a>

## UE::ApvMedia::FApvImageBitmap::FApvImageBitmap

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 52 · function

```
UE::ApvMedia::FApvImageBitmap::FApvImageBitmap()
```

AST · строки 52–56

```
53 Инициализирует — : ReferenceCount(0)
55 Вызывает FMemory::Memset(this, 0, sizeof(oapv_imgb_t))
```

<a id="sym-470740"></a>

## UE::ApvMedia::FApvImageBitmap::Create

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 59 · function

```
oapv_imgb_t * UE::ApvMedia::FApvImageBitmap::Create(int InWidth,int InHeight,int InColorSpace,bool bInAllocate)
```

AST · строки 59–67

```
61 Объявляет — TUniquePtr<FApvImageBitmap> ImageBitmap = MakeUnique<FApvImageBitmap>();
62 Если (ImageBitmap->Init(InWidth, InHeight, InColorSpace, bInAllocate))
64   Возвращает ImageBitmap.Release()
66 Возвращает nullptr
```

<a id="sym-470741"></a>

## UE::ApvMedia::FApvImageBitmap::Init

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 69 · function

```
bool UE::ApvMedia::FApvImageBitmap::Init(int InWidth,int InHeight,int InColorSpace,bool bInAllocate)
```

AST · строки 69–136

```
71 Объявляет — int bd = OAPV_CS_GET_BYTE_DEPTH(InColorSpace);
73 Записывает в w[0] значение InWidth
74 Записывает в h[0] значение InHeight
75 Выбор ветви — switch(OAPV_CS_GET_FORMAT(InColorSpace))
77   Ветка OAPV_CF_YCBCR400
78     Записывает в w[1] значение w[2] = InWidth
79     Записывает в h[1] значение h[2] = InHeight
80     Записывает в np значение 1
81     Выходит из ближайшего цикла или switch — break;
82   Ветка OAPV_CF_YCBCR420
83     Записывает в w[1] значение w[2] = (InWidth + 1) >> 1
84     Записывает в h[1] значение h[2] = (InHeight + 1) >> 1
85     Записывает в np значение 3
86     Выходит из ближайшего цикла или switch — break;
87   Ветка OAPV_CF_YCBCR422
88     Записывает в w[1] значение w[2] = (InWidth + 1) >> 1
89     Записывает в h[1] значение h[2] = InHeight
90     Записывает в np значение 3
91     Выходит из ближайшего цикла или switch — break;
92   Ветка OAPV_CF_YCBCR444
93     Записывает в w[1] значение w[2] = InWidth
94     Записывает в h[1] значение h[2] = InHeight
95     Записывает в np значение 3
96     Выходит из ближайшего цикла или switch — break;
97   Ветка OAPV_CF_YCBCR4444
98     Записывает в w[1] значение w[2] = w[3] = InWidth
99     Записывает в h[1] значение h[2] = h[3] = InHeight
100     Записывает в np значение 4
101     Выходит из ближайшего цикла или switch — break;
102   Ветка OAPV_CF_PLANAR2
103     Записывает в w[1] значение InWidth
104     Записывает в h[1] значение InHeight
105     Записывает в np значение 2
106     Выходит из ближайшего цикла или switch — break;
107   Ветка default
108     Вызывает UE_LOGF(LogApvMedia, Error, "FApvImageBitmap: unsupported color format")
109     Возвращает false
112 Цикл — for(int i = 0; i < np; i++)
115   Записывает в aw[i] значение Align(w[i], OAPV_MB_W)
116   Записывает в s[i] значение aw[i] * bd
117   Записывает в ah[i] значение Align(h[i], OAPV_MB_H)
118   Записывает в e[i] значение ah[i]
120   Записывает в bsize[i] значение s[i] * e[i]
122   Если (bInAllocate)
124     Записывает в a[i] значение baddr[i] = FMemory::Malloc(bsize[i])
125     Вызывает FMemory::Memset(a[i], 0, bsize[i])
129 Записывает в cs значение InColorSpace
130 Записывает в addref значение FApvImageBitmap::AddRef
131 Записывает в getref значение FApvImageBitmap::GetRef
132 Записывает в release значение FApvImageBitmap::Release
133 Вызывает addref(this)
135 Возвращает true
```

<a id="sym-470742"></a>

## UE::ApvMedia::FApvImageBitmap::ReleaseImpl

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 139 · function

```
int UE::ApvMedia::FApvImageBitmap::ReleaseImpl()
```

AST · строки 139–155

```
141 Объявляет — const int RefCount = DecRefImpl();
142 Если (RefCount == 0)
144   Цикл — for(int i = 0; i < OAPV_MAX_CC; i++)
146     Если (baddr[i])
148       Вызывает FMemory::Free(baddr[i])
152   Операция — delete this
154 Возвращает RefCount
```

<a id="sym-470743"></a>

## UE::ApvMedia::ApvMallocHandler

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 158 · function

```
void * UE::ApvMedia::ApvMallocHandler(size_t InSize)
```

Возвращает результат FMemory::Malloc с аргументами InSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает FMemory::Malloc(InSize)
```

<a id="sym-470744"></a>

## UE::ApvMedia::ApvCallocHandler

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 163 · function

```
void * UE::ApvMedia::ApvCallocHandler(size_t InCount,size_t InSize)
```

Возвращает результат FMemory::MallocZeroed с аргументами InCount * InSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает FMemory::MallocZeroed(InCount * InSize)
```

<a id="sym-470745"></a>

## UE::ApvMedia::ApvReallocHandler

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 168 · function

```
void * UE::ApvMedia::ApvReallocHandler(void * InBlock,size_t InSize)
```

Возвращает результат FMemory::Realloc с аргументами InBlock, InSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает FMemory::Realloc(InBlock, InSize)
```

<a id="sym-470746"></a>

## UE::ApvMedia::ApvFreeHandler

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 173 · function

```
void UE::ApvMedia::ApvFreeHandler(void * InBlock)
```

Возвращает результат FMemory::Free с аргументами InBlock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FMemory::Free(InBlock)
```

<a id="sym-470747"></a>

## UE::ApvMedia::ApvInstallMemoryHooks

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 178 · function

```
void UE::ApvMedia::ApvInstallMemoryHooks()
```

AST · строки 178–195

```
180 Объявляет — static bool bIsInstalled = false;
181 Если (!bIsInstalled)
183   Объявляет — oapv_memory_callbacks_t ApvMemoryCallbacks;
184   Вызывает FMemory::Memzero(&ApvMemoryCallbacks, sizeof(ApvMemoryCallbacks))
185   Записывает в ApvMemoryCallbacks.malloc значение ApvMallocHandler
186   Записывает в ApvMemoryCallbacks.calloc значение ApvCallocHandler
187   Записывает в ApvMemoryCallbacks.realloc значение ApvReallocHandler
188   Записывает в ApvMemoryCallbacks.free значение ApvFreeHandler
189   Если (oapv_set_memory_callbacks(&ApvMemoryCallbacks) != OAPV_OK)
191     Вызывает UE_LOGF(LogApvMedia, Error, "ApvDecoder: Failed to install APV memory callback handlers.")
193   Записывает в bIsInstalled значение true
```

<a id="sym-470748"></a>

## UE::ApvMedia::ApvLogHandler

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 199 · function

```
void UE::ApvMedia::ApvLogHandler(const char * message,int verbosity,void * userdata)
```

AST · строки 199–216

```
201 Выбор ветви — switch (verbosity)
203   Ветка OAPV_LOG_ERROR
204     Вызывает UE_LOGF(LogApvMedia, Error, "OpenApv: %ls", StringCast<TCHAR>(message).Get())
205     Выходит из ближайшего цикла или switch — break;
206   Ветка OAPV_LOG_WARNING
207     Вызывает UE_LOGF(LogApvMedia, Warning, "OpenApv: %ls", StringCast<TCHAR>(message).Get())
208     Выходит из ближайшего цикла или switch — break;
209   Ветка OAPV_LOG_INFO
210     Вызывает UE_LOGF(LogApvMedia, Log, "OpenApv: %ls", StringCast<TCHAR>(message).Get())
211     Выходит из ближайшего цикла или switch — break;
212   Ветка OAPV_LOG_DEBUG
213     Вызывает UE_LOGF(LogApvMedia, Verbose, "OpenApv: %ls", StringCast<TCHAR>(message).Get())
214     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-470749"></a>

## UE::ApvMedia::ApvInstallLogHandler

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 218 · function

```
void UE::ApvMedia::ApvInstallLogHandler()
```

AST · строки 218–228

```
220 Объявляет — static bool bIsInstalled = false;
221 Если (!bIsInstalled)
223   Вызывает oapv_set_logging_callback(ApvLogHandler, nullptr)
224   Вызывает oapv_set_logging_verbosity(OAPV_LOG_WARNING)
225   Записывает в bIsInstalled значение true
```

<a id="sym-470750"></a>

## UE::ApvMedia::ApvCpuTraceBegin

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 232 · function

```
void UE::ApvMedia::ApvCpuTraceBegin(const char * InName,const char * InFile,int InLine)
```

Передаёт управление FCpuProfilerTrace::OutputBeginDynamicEvent с аргументами InName, InFile, InLine. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает FCpuProfilerTrace::OutputBeginDynamicEvent(InName, InFile, InLine)
```

<a id="sym-470751"></a>

## UE::ApvMedia::ApvCpuTraceEnd

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 237 · function

```
void UE::ApvMedia::ApvCpuTraceEnd()
```

Передаёт управление FCpuProfilerTrace::OutputEndEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает FCpuProfilerTrace::OutputEndEvent()
```

<a id="sym-470752"></a>

## UE::ApvMedia::ApvInstallCpuTraceHandlers

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 242 · function

```
void UE::ApvMedia::ApvInstallCpuTraceHandlers()
```

AST · строки 242–257

```
244 Объявляет — static bool bIsInstalled = false;
245 Если (!bIsInstalled)
247   Объявляет — oapv_cputrace_callbacks_t ApvCpuTraceCallbacks;
248   Вызывает FMemory::Memzero(&ApvCpuTraceCallbacks, sizeof(ApvCpuTraceCallbacks))
249   Записывает в ApvCpuTraceCallbacks.begin_event значение ApvCpuTraceBegin
250   Записывает в ApvCpuTraceCallbacks.end_event значение ApvCpuTraceEnd
251   Если (oapv_set_cputrace_callbacks(&ApvCpuTraceCallbacks) != OAPV_OK)
253     Вызывает UE_LOGF(LogApvMedia, Error, "ApvDecoder: Failed to install APV cpu trace callback handlers.")
255   Записывает в bIsInstalled значение true
```

<a id="sym-470753"></a>

## UE::ApvMedia::FApvDecoderContext::FApvDecoderContext

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 260 · function

```
UE::ApvMedia::FApvDecoderContext::FApvDecoderContext(int32 InNumDecodeThreads)
```

AST · строки 260–295

```
262 Ветка препроцессора — #if OAPV_HAS_MEMORY_API
263   Вызывает ApvInstallMemoryHooks()
265 Ветка препроцессора — #if OAPV_HAS_LOGGING_API
266   Вызывает ApvInstallLogHandler()
269 Ветка препроцессора — #if OAPV_HAS_CPU_TRACE_API && CPUPROFILERTRACE_ENABLED
270   Вызывает ApvInstallCpuTraceHandlers()
273 Объявляет — oapvd_cdesc_t DecoderDescriptor;
274 Вызывает FMemory::Memzero(&DecoderDescriptor, sizeof(oapvd_cdesc_t))
275 Записывает в DecoderDescriptor.threads значение InNumDecodeThreads
277 Объявляет — int Err = 0;
278 Записывает в did значение oapvd_create(&DecoderDescriptor, &Err)
279 Если (did == nullptr)
281   Вызывает UE_LOGF(LogApvMedia, Error, "ApvDecoderContext: cannot create OpenApv decoder (err=%d)", Err)
283 Иначе
285   Вызывает UE_LOGF(LogApvMedia, Log, "ApvDecoderContext: created OpenApv decoder (v%ls) with %d worker threads", StringCast<TCHAR>(oapv_version(nullptr)).Get(), DecoderDescriptor.threads)
290 Записывает в mid значение oapvm_create(&Err)
291 Если (OAPV_FAILED(Err))
293   Вызывает UE_LOGF(LogApvMedia, Error, "ApvDecoderContext: cannot create OpenApv metadata container (err=%d)", Err)
```

<a id="sym-470754"></a>

## UE::ApvMedia::FApvDecoderContext::~FApvDecoderContext

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.cpp, строка 297 · function

```
UE::ApvMedia::FApvDecoderContext::~FApvDecoderContext()
```

AST · строки 297–309

```
299 Если (did != nullptr)
301   Вызывает oapvd_delete(did)
302   Записывает в did значение nullptr
304 Если (mid != nullptr)
306   Вызывает oapvm_delete(mid)
307   Записывает в mid значение nullptr
```

<a id="sym-470755"></a>

## UE::ApvMedia::GetApvErrorString

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 11 · prototype

```
const TCHAR * UE::ApvMedia::GetApvErrorString(int32 InError)
```

[Разбор связанной реализации](symbols-0471.md#sym-470738)

Комментарий исходника

```
Returns the error string corresponding to the error code (OAPV_ERR_...) to use for error reporting.
```

<a id="sym-470756"></a>

## UE::ApvMedia::FApvImageBitmap::FApvImageBitmap

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 18 · prototype

```
UE::ApvMedia::FApvImageBitmap::FApvImageBitmap()
```

[Разбор связанной реализации](symbols-0471.md#sym-470739)

<a id="sym-470757"></a>

## UE::ApvMedia::FApvImageBitmap::Create

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 21 · prototype

```
oapv_imgb_t * UE::ApvMedia::FApvImageBitmap::Create(int InWidth,int InHeight,int InColorSpace,bool bInAllocate=true)
```

[Разбор связанной реализации](symbols-0471.md#sym-470740)

Комментарий исходника

```
Creates an image buffer of the given dimensions and color space.
```

<a id="sym-470758"></a>

## UE::ApvMedia::FApvImageBitmap::Init

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 24 · prototype

```
bool UE::ApvMedia::FApvImageBitmap::Init(int InWidth,int InHeight,int InColorSpace,bool bInAllocate=true)
```

[Разбор связанной реализации](symbols-0471.md#sym-470741)

Комментарий исходника

```
Initialise
```

<a id="sym-470759"></a>

## UE::ApvMedia::FApvImageBitmap::AddRefImpl

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 30 · function

```
int UE::ApvMedia::FApvImageBitmap::AddRefImpl()
```

AST · строки 30–34

```
32 Объявляет — int OldRef = ReferenceCount.fetch_add(1);
33 Возвращает OldRef + 1
```

<a id="sym-470760"></a>

## UE::ApvMedia::FApvImageBitmap::DecRefImpl

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 36 · function

```
int UE::ApvMedia::FApvImageBitmap::DecRefImpl()
```

AST · строки 36–40

```
38 Объявляет — int OldRef = ReferenceCount.fetch_sub(1);
39 Возвращает OldRef - 1
```

<a id="sym-470761"></a>

## UE::ApvMedia::FApvImageBitmap::GetRefImpl

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 42 · function

```
int UE::ApvMedia::FApvImageBitmap::GetRefImpl() const
```

Возвращает результат ReferenceCount.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает ReferenceCount.load()
```

<a id="sym-470762"></a>

## UE::ApvMedia::FApvImageBitmap::ReleaseImpl

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 47 · prototype

```
int UE::ApvMedia::FApvImageBitmap::ReleaseImpl()
```

[Разбор связанной реализации](symbols-0471.md#sym-470742)

<a id="sym-470763"></a>

## UE::ApvMedia::FApvImageBitmap::AddRef

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 49 · function

```
int UE::ApvMedia::FApvImageBitmap::AddRef(oapv_imgb_t * imgb)
```

AST · строки 49–52

```
51 Возвращает static_cast<FApvImageBitmap*>(imgb)->AddRefImpl()
```

<a id="sym-470764"></a>

## UE::ApvMedia::FApvImageBitmap::GetRef

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 54 · function

```
int UE::ApvMedia::FApvImageBitmap::GetRef(oapv_imgb_t * imgb)
```

AST · строки 54–57

```
56 Возвращает static_cast<FApvImageBitmap*>(imgb)->GetRefImpl()
```

<a id="sym-470765"></a>

## UE::ApvMedia::FApvImageBitmap::Release

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 59 · function

```
int UE::ApvMedia::FApvImageBitmap::Release(oapv_imgb_t * imgb)
```

AST · строки 59–62

```
61 Возвращает static_cast<FApvImageBitmap*>(imgb)->ReleaseImpl()
```

<a id="sym-470766"></a>

## UE::ApvMedia::FApvFrames::FApvFrames

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 68 · function

```
UE::ApvMedia::FApvFrames::FApvFrames()
```

AST · строки 68–71

```
70 Вызывает FMemory::Memset(this, 0, sizeof(oapv_frms_t))
```

<a id="sym-470767"></a>

## UE::ApvMedia::FApvFrames::~FApvFrames

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 73 · function

```
UE::ApvMedia::FApvFrames::~FApvFrames()
```

AST · строки 73–82

```
75 Цикл — for(int i = 0; i < num_frms; i++)
77   Если (frm[i].imgb != nullptr)
79     Вызывает frm[i].imgb->release(frm[i].imgb)
```

<a id="sym-470768"></a>

## UE::ApvMedia::FApvDecoderContext::FApvDecoderContext

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 91 · prototype

```
UE::ApvMedia::FApvDecoderContext::FApvDecoderContext(int32 InNumDecodeThreads)
```

[Разбор связанной реализации](symbols-0471.md#sym-470753)

<a id="sym-470769"></a>

## UE::ApvMedia::FApvDecoderContext::~FApvDecoderContext

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 93 · prototype

```
UE::ApvMedia::FApvDecoderContext::~FApvDecoderContext()
```

[Разбор связанной реализации](symbols-0471.md#sym-470754)

<a id="sym-470770"></a>

## UE::ApvMedia::FApvDecoderContext::IsValid

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvDecoder.h, строка 95 · function

```
bool UE::ApvMedia::FApvDecoderContext::IsValid() const
```

AST · строки 95–98

```
97 Возвращает did != nullptr && mid != nullptr
```

<a id="sym-470771"></a>

## UE::ApvMedia::GetProfileIdc

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.cpp, строка 18 · function

```
int32 UE::ApvMedia::GetProfileIdc(EApvMediaProfile InProfile)
```

AST · строки 18–39

```
20 Выбор ветви — switch (InProfile)
22   Ветка EApvMediaProfile::YCbCr400_10
23     Возвращает OAPV_PROFILE_400_10
24   Ветка EApvMediaProfile::YCbCr422_10
25     Возвращает OAPV_PROFILE_422_10
26   Ветка EApvMediaProfile::YCbCr422_12
27     Возвращает OAPV_PROFILE_422_12
28   Ветка EApvMediaProfile::YCbCr444_10
29     Возвращает OAPV_PROFILE_444_10
30   Ветка EApvMediaProfile::YCbCr444_12
31     Возвращает OAPV_PROFILE_444_12
32   Ветка EApvMediaProfile::YCbCr4444_10
33     Возвращает OAPV_PROFILE_4444_10
34   Ветка EApvMediaProfile::YCbCr4444_12
35     Возвращает OAPV_PROFILE_4444_12
36   Ветка default
37     Возвращает OAPV_PROFILE_422_10
```

<a id="sym-470772"></a>

## UE::ApvMedia::GetPreset

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.cpp, строка 41 · function

```
int32 UE::ApvMedia::GetPreset(EApvMediaPreset InPreset)
```

AST · строки 41–57

```
43 Выбор ветви — switch (InPreset)
45   Ветка EApvMediaPreset::Fastest
46     Возвращает OAPV_PRESET_FASTEST
47   Ветка EApvMediaPreset::Fast
48     Возвращает OAPV_PRESET_FAST
49   Ветка EApvMediaPreset::Medium
50     Возвращает OAPV_PRESET_MEDIUM
51   Ветка EApvMediaPreset::Slow
52     Возвращает OAPV_PRESET_SLOW
53   Ветка EApvMediaPreset::Placebo
54     Возвращает OAPV_PRESET_PLACEBO
56 Возвращает OAPV_PRESET_DEFAULT
```

<a id="sym-470773"></a>

## UE::ApvMedia::GetValidatedNumThreads

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.cpp, строка 59 · function

```
int32 UE::ApvMedia::GetValidatedNumThreads(int32 InNumThreads)
```

AST · строки 59–67

```
61 Объявляет — int32 NumThreads = InNumThreads > 0 ? InNumThreads : FMath::Min(FPlatformMisc::NumberOfCores(), OAPV_MAX_THREADS);
62 Если (NumThreads > OAPV_MAX_THREADS)
64   Вызывает UE_LOGF(LogApvMedia, Warning, "Explicitly requested number of threads (%d) exceeds maximum OpenAPV threads (%d).", NumThreads, OAPV_MAX_THREADS)
66 Возвращает FMath::Clamp(NumThreads, 1, OAPV_MAX_THREADS)
```

<a id="sym-470774"></a>

## UE::ApvMedia::GetEnumNameStringByValue

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.cpp, строка 71 · function

```
FString UE::ApvMedia::GetEnumNameStringByValue(const int64 InValue)
```

AST · строки 71–75

```
73 Объявляет — FString ValueName = StaticEnum<InEnumType>()->GetNameStringByValue(InValue);
74 Возвращает !ValueName.IsEmpty() ? ValueName : TEXT("<invalid_enum_value>")
```

<a id="sym-470775"></a>

## UE::ApvMedia::FApvEncoderContext::FApvEncoderContext

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.cpp, строка 77 · function

```
UE::ApvMedia::FApvEncoderContext::FApvEncoderContext(const FApvMediaTmvEncoderOptions & InOptions,const FTmvMediaEncoderMipInfo & InMipInfo,const FTmvMediaFrameTimeInfo & InTimeInfo,FTmvMediaMessageContext * OutMessageContext)
```

AST · строки 77–234

```
86 Объявляет — oapve_cdesc_t EncoderDescriptor;
87 Вызывает FMemory::Memzero(&EncoderDescriptor, sizeof(oapve_cdesc_t))
90 Объявляет — oapve_param_t& PrimaryFrameParams = EncoderDescriptor.param[0];
91 Вызывает oapve_param_default(&PrimaryFrameParams)
92 Записывает в EncoderDescriptor.max_num_frms значение 1
95 Если (InMipInfo.Width <= 0 || InMipInfo.Height <= 0)
97   Объявляет — FText Message = FText::Format( LOCTEXT("InvalidFrameDim", "Invalid frame dimensions ({0} x {1})"), FText::AsNumber(InMipInfo.Width), FText::AsNumber(InMipInfo.Height));
100   Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("ApvEncoderContext"), Message)
101   Завершает вызов без значения
105 Записывает в PrimaryFrameParams.w значение InMipInfo.Width
106 Записывает в PrimaryFrameParams.h значение InMipInfo.Height
107 Записывает в PrimaryFrameParams.tile_w значение Align(InOptions.TileSize.X, OAPV_MB_W)
108 Записывает в PrimaryFrameParams.tile_h значение Align(InOptions.TileSize.Y, OAPV_MB_H)
109 Записывает в PrimaryFrameParams.profile_idc значение GetProfileIdc(InOptions.Profile)
110 Записывает в PrimaryFrameParams.band_idc значение FMath::Clamp(static_cast<std::underlying_type_t<EApvMediaBand>>(InOptions.Band), 0, 3)
111 Записывает в PrimaryFrameParams.preset значение GetPreset(InOptions.Preset)
115 Объявляет — const FFrameRate FrameRate = UE::TmvMedia::TimeUtils::ComputeFrameRateFromDuration(InTimeInfo.FrameDuration, FFrameRate(24, 1));
116 Записывает в PrimaryFrameParams.fps_den значение FrameRate.Denominator
117 Записывает в PrimaryFrameParams.fps_num значение FrameRate.Numerator
121 Записывает в PrimaryFrameParams.rc_type значение OAPV_RC_ABR
124 Если (InMipInfo.ColorInfo.Encoding != UE::Color::EEncoding::None || InMipInfo.ColorInfo.ColorSpace != UE::Color::EColorSpace::None || InMipInfo.ColorInfo.YuvMatrix != ETmvMediaFrameColorMatrix::None)
128   Записывает в PrimaryFrameParams.color_description_present_flag значение 1
130   Объявляет — const TOptional<EApvMediaColorTransfer> ApvColorTransfer = GetApvColorTransfer(InMipInfo.ColorInfo.Encoding);
131   Если (ApvColorTransfer.IsSet())
133     Записывает в PrimaryFrameParams.transfer_characteristics значение ToUnderlyingType(ApvColorTransfer.GetValue())
135   Иначе
137     Вызывает UE_LOGF(LogApvMedia, Warning, "Encoder: Requested transfer function \"%ls\" doesn't exist in Apv, will remain \"unspecified\".", *GetEnumNameStringByValue<ETextureSourceEncoding>(ToUnderlyingType(InMipInfo.ColorInfo.Encoding)))
142   Объявляет — const TOptional<EApvMediaColorSpace> ApvColorSpace = GetApvColorSpace(InMipInfo.ColorInfo.ColorSpace);
143   Если (ApvColorSpace.IsSet())
145     Записывает в PrimaryFrameParams.color_primaries значение ToUnderlyingType(ApvColorSpace.GetValue())
147   Иначе
149     Вызывает UE_LOGF(LogApvMedia, Warning, "Encoder: Requested color space \"%ls\" doesn't exist in Apv, will remain \"unspecified\".", *GetEnumNameStringByValue<ETextureColorSpace>(ToUnderlyingType(InMipInfo.ColorInfo.ColorSpace)))
154   Записывает в PrimaryFrameParams.matrix_coefficients значение ToUnderlyingType(GetApvColorMatrix(InMipInfo.ColorInfo.YuvMatrix))
155   Записывает в PrimaryFrameParams.full_range_flag значение ToUnderlyingType(GetApvColorMatrixRange(InMipInfo.ColorInfo.YuvMatrixRange))
159 Если (InMipInfo.bEnableMips && (PrimaryFrameParams.w > 1 || PrimaryFrameParams.h > 1))
161   Объявляет — const EApvMediaChromaFormat ChromaFormat = InOptions.GetChromaFormat();
163   Объявляет — const int32 MaxNumMips = FTmvMediaUtils::GetMaxMipCountFromDimensions(PrimaryFrameParams.w, PrimaryFrameParams.h);
166   Цикл — for (int32 MipIndex = 1; MipIndex < MaxNumMips; ++MipIndex)
168     Объявляет — const int32 MipWidth = FMath::Max(1, PrimaryFrameParams.w >> MipIndex);
169     Объявляет — const int32 MipHeight = FMath::Max(1, PrimaryFrameParams.h >> MipIndex);
171     Если (GetSubWidthC(ChromaFormat) == 2 && MipWidth & 0x1)
173       Вызывает UE_LOGF(LogApvMedia, Warning, "Can't generate mip of width %d. Not a multiple of two (YUC 422/420 constraint)", MipWidth)
174       Выходит из ближайшего цикла или switch — break;
177     Если (GetSubHeightC(ChromaFormat) == 2 && MipHeight & 0x1)
179       Вызывает UE_LOGF(LogApvMedia, Warning, "Can't generate mip of height %d. Not a multiple of two (YUC 420 constraint)", MipHeight)
180       Выходит из ближайшего цикла или switch — break;
183     Объявляет — const int32 FrameIndex = EncoderDescriptor.max_num_frms;
185     Если (FrameIndex >= OAPV_MAX_NUM_FRAMES)
187       Вызывает UE_LOGF(LogApvMedia, Warning, "Reached OpenApv encoder maximum number of frames (%d); stopping mip generation.", OAPV_MAX_NUM_FRAMES)
188       Выходит из ближайшего цикла или switch — break;
191     Записывает в EncoderDescriptor.param[FrameIndex] значение PrimaryFrameParams
192     Записывает в EncoderDescriptor.param[FrameIndex].w значение MipWidth
193     Записывает в EncoderDescriptor.param[FrameIndex].h значение MipHeight
194     Операция — ++EncoderDescriptor.max_num_frms
198 Записывает в EncoderDescriptor.threads значение GetValidatedNumThreads(InOptions.NumThreads)
199 Записывает в EncoderDescriptor.max_bs_buf_size значение GetDefault<UApvMediaSettings>()->MaxEncoderBitStreamBufferSize
202 Если (EncoderDescriptor.max_bs_buf_size <= 0)
204   Объявляет — FText Message = FText::Format( LOCTEXT("InvalidBitstreamSize", "Invalid MaxEncoderBitStreamBufferSize {0}. Recommended 128 MB"), FText::AsNumber(EncoderDescriptor.max_bs_buf_size));
206   Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("ApvEncoderContext"), Message)
207   Завершает вызов без значения
210 Объявляет — int Err = 0;
211 Записывает в eid значение oapve_create(&EncoderDescriptor, &Err)
212 Если (eid == nullptr)
214   Объявляет — FText Message = FText::Format( LOCTEXT("FailedCreateEncoder", "Cannot create OpenApv encoder, error: {0} ({1})"), FText::FromString(GetApvErrorString(Err)), FText::AsNumber(Err));
217   Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("ApvEncoderContext"), Message)
219 Иначе
221   Вызывает UE_LOGF(LogApvMedia, Log, "ApvEncoderContext: created OpenApv encoder (v%ls) with %d worker threads", StringCast<TCHAR>(oapv_version(nullptr)).Get(), EncoderDescriptor.threads)
226 Записывает в mid значение oapvm_create(&Err)
227 Если (OAPV_FAILED(Err))
229   Объявляет — FText Message = FText::Format( LOCTEXT("FailedCreateMetadata", "Cannot create OpenApv metadata container, error: {0} ({1})"), FText::FromString(GetApvErrorString(Err)), FText::AsNumber(Err));
232   Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("ApvEncoderContext"), Message)
```

<a id="sym-470776"></a>

## UE::ApvMedia::FApvEncoderContext::~FApvEncoderContext

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.cpp, строка 236 · function

```
UE::ApvMedia::FApvEncoderContext::~FApvEncoderContext()
```

AST · строки 236–248

```
238 Если (eid != nullptr)
240   Вызывает oapve_delete(eid)
241   Записывает в eid значение nullptr
243 Если (mid != nullptr)
245   Вызывает oapvm_delete(mid)
246   Записывает в mid значение nullptr
```

<a id="sym-470777"></a>

## UE::ApvMedia::FApvEncoderContext::FApvEncoderContext

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.h, строка 28 · prototype

```
UE::ApvMedia::FApvEncoderContext::FApvEncoderContext(const FApvMediaTmvEncoderOptions & InOptions,const FTmvMediaEncoderMipInfo & InMipInfo,const FTmvMediaFrameTimeInfo & InTimeInfo,FTmvMediaMessageContext * OutMessageContext)
```

[Разбор связанной реализации](symbols-0471.md#sym-470775)

Комментарий исходника

```
Construct the OpenApv encoder context.
@param InOptions Encoder options (user specified)
@param InMipInfo Primary Mip (mip 0) descriptor
@param InTimeInfo Only Time info's frame rate is used as a hint for bit rate calculations.
@param OutMessageContext Optional message context for the given operation.
@remark Sequence's frame rate can't be stored by OpenApv frame header (not supported).
```

<a id="sym-470778"></a>

## UE::ApvMedia::FApvEncoderContext::FApvEncoderContext

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.h, строка 35 · prototype

```
UE::ApvMedia::FApvEncoderContext::FApvEncoderContext(const FApvEncoderContext & InOther)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-470779"></a>

## UE::ApvMedia::FApvEncoderContext::operator =

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.h, строка 36 · prototype

```
FApvEncoderContext & UE::ApvMedia::FApvEncoderContext::operator =(const FApvEncoderContext & InOther)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-470780"></a>

## UE::ApvMedia::FApvEncoderContext::~FApvEncoderContext

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.h, строка 38 · prototype

```
UE::ApvMedia::FApvEncoderContext::~FApvEncoderContext()
```

[Разбор связанной реализации](symbols-0471.md#sym-470776)

<a id="sym-470781"></a>

## UE::ApvMedia::FApvEncoderContext::IsValid

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvEncoder.h, строка 41 · function

```
bool UE::ApvMedia::FApvEncoderContext::IsValid() const
```

AST · строки 41–44

```
43 Возвращает eid != nullptr && mid != nullptr
```

<a id="sym-470782"></a>

## UE::ApvMedia::GetApvColorFormat

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 18 · function

```
int32 UE::ApvMedia::GetApvColorFormat(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 18–44

```
20 Выбор ветви — switch (InMipInfo.Planes.Num())
22   Ветка 1
23     Возвращает OAPV_CF_YCBCR400
24   Ветка 2
25     Возвращает OAPV_CF_PLANAR2
26   Ветка 3
28     Если (InMipInfo.Planes[1].Height == InMipInfo.Height)
30       Если (InMipInfo.Planes[1].Width == InMipInfo.Width)
32         Возвращает OAPV_CF_YCBCR444
34       Возвращает OAPV_CF_YCBCR422
36     Возвращает OAPV_CF_YCBCR420
37   Ветка 4
38     Возвращает OAPV_CF_YCBCR4444
39   Ветка default
40     Вызывает UE_LOGF(LogApvMedia, Error, "GetApvColorFormat: Unsupported number of planes (%d).", InMipInfo.Planes.Num())
42     Возвращает OAPV_CF_UNKNOWN
```

<a id="sym-470783"></a>

## UE::ApvMedia::GetBitDepth

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 47 · function

```
uint8 UE::ApvMedia::GetBitDepth(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 47–50

```
49 Возвращает !InMipInfo.Planes.IsEmpty() ? InMipInfo.Planes[0].BitDepth : 0
```

<a id="sym-470784"></a>

## UE::ApvMedia::GetApvColorSpace

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 53 · function

```
int32 UE::ApvMedia::GetApvColorSpace(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 53–56

```
55 Возвращает OAPV_CS_SET(GetApvColorFormat(InMipInfo), GetBitDepth(InMipInfo), 0)
```

<a id="sym-470785"></a>

## UE::ApvMedia::ApvSetupImageBuffer

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 59 · function

```
oapv_imgb_t * UE::ApvMedia::ApvSetupImageBuffer(const FTmvMediaFrameMipInfo & InMipInfo,FTmvMediaFrameMipBuffer & InResourceBuffer)
```

AST · строки 59–109

```
61 Объявляет — TUniquePtr<FApvImageBitmap> OutFrame = MakeUnique<FApvImageBitmap>();
62 Если (OutFrame->Init(InMipInfo.Width, InMipInfo.Height, GetApvColorSpace(InMipInfo), /*bAllocate*/ false))
64   Цикл — for (int i = 0; i < OutFrame->np; ++i)
72     Записывает в OutFrame->a[i] значение InResourceBuffer.GetPlaneBufferForComponent(i)
73     Если (!OutFrame->a[i])
75       Вызывает UE_LOGF(LogApvMedia, Warning, "ApvSetupImageBuffer: GetPlaneBufferForComponent(%d) returned null for mip=%d - decode will be skipped (this frame's tile bytes won't reach the buffer; shader will read stale/uninit slot bytes if rendered before next decode lands).", i, InMipInfo.MipLevel)
78       Возвращает nullptr
82   Если (InMipInfo.Layout == ETmvMediaFrameBufferLayout::Tiled)
88     Записывает в OutFrame->tiled_layout значение 1
89     Записывает в OutFrame->num_tile_cols значение InMipInfo.NumTiles.X
90     Записывает в OutFrame->num_tile_rows значение InMipInfo.NumTiles.Y
91     Записывает в OutFrame->tile_size значение static_cast<int>(InMipInfo.GetAllPlaneMemorySizeInBytes())
92     Цикл — for (int c = 0; c < OutFrame->np && c < OAPV_MAX_CC && c < InMipInfo.Planes.Num(); ++c)
94       Объявляет — const FTmvMediaFramePlaneInfo& PlaneInfo = InMipInfo.Planes[c];
98       Записывает в OutFrame->tile_h[c] значение PlaneInfo.NumLines
99       Записывает в OutFrame->tile_stride[c] значение static_cast<int>(PlaneInfo.Stride)
101       Объявляет — const int32 BytesPerComp = (PlaneInfo.BitDepth + 7) / 8;
102       Записывает в OutFrame->tile_w[c] значение (BytesPerComp > 0) ? (static_cast<int>(PlaneInfo.Stride) / BytesPerComp) : 0
106   Возвращает OutFrame.Release()
108 Возвращает nullptr
```

<a id="sym-470786"></a>

## UE::ApvMedia::ToUnderlyingType

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 116 · function

```
auto UE::ApvMedia::ToUnderlyingType(Enum Val)
```

AST · строки 116–119

```
118 Возвращает static_cast<std::underlying_type_t<Enum>>(Val)
```

<a id="sym-470787"></a>

## UE::ApvMedia::GetApvColorTransfer

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 125 · function

```
TOptional<EApvMediaColorTransfer> UE::ApvMedia::GetApvColorTransfer(UE::Color::EEncoding InEncoding)
```

AST · строки 125–182

```
128 Объявляет — using namespace Color;
129 Выбор ветви — switch (InEncoding)
131   Ветка EEncoding::None
132     Возвращает EApvMediaColorTransfer::Unspecified
134   Ветка EEncoding::Linear
135     Возвращает EApvMediaColorTransfer::Linear
137   Ветка EEncoding::sRGB
138     Возвращает EApvMediaColorTransfer::Bt709
141   Ветка EEncoding::ST2084
142     Возвращает EApvMediaColorTransfer::Smpte2084
144   Ветка EEncoding::Gamma22
145     Возвращает EApvMediaColorTransfer::Bt709
165   Ветка EEncoding::SLog3
166     Возвращает EApvMediaColorTransfer::Log316
176   Ветка EEncoding::HLG
177     Возвращает EApvMediaColorTransfer::Arib_std_b67
179   Ветка default
180     Возвращает TOptional<EApvMediaColorTransfer>()
```

<a id="sym-470788"></a>

## UE::ApvMedia::GetColorEncoding

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 188 · function

```
Color::EEncoding UE::ApvMedia::GetColorEncoding(EApvMediaColorTransfer InApvTransfer)
```

AST · строки 188–215

```
191 Объявляет — using namespace Color;
192 Выбор ветви — switch (InApvTransfer)
194   Ветка EApvMediaColorTransfer::Unspecified
195     Возвращает EEncoding::None
197   Ветка EApvMediaColorTransfer::Linear
198     Возвращает EEncoding::Linear
200   Ветка EApvMediaColorTransfer::Bt709
201     Возвращает EEncoding::sRGB
203   Ветка EApvMediaColorTransfer::Smpte2084
204     Возвращает EEncoding::ST2084
206   Ветка EApvMediaColorTransfer::Log316
207     Возвращает EEncoding::SLog3
209   Ветка EApvMediaColorTransfer::Arib_std_b67
210     Возвращает EEncoding::HLG
212   Ветка default
213     Возвращает EEncoding::sRGB
```

<a id="sym-470789"></a>

## UE::ApvMedia::GetApvColorSpace

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 221 · function

```
TOptional<EApvMediaColorSpace> UE::ApvMedia::GetApvColorSpace(Color::EColorSpace InColorSpace)
```

AST · строки 221–273

```
223 Объявляет — using namespace Color;
224 Выбор ветви — switch (InColorSpace)
226   Ветка EColorSpace::None
227     Возвращает EApvMediaColorSpace::Unspecified
230   Ветка EColorSpace::sRGB
231     Возвращает EApvMediaColorSpace::Bt709
234   Ветка EColorSpace::Rec2020
235     Возвращает EApvMediaColorSpace::Bt2020
270   Ветка default
271     Возвращает TOptional<EApvMediaColorSpace>()
```

<a id="sym-470790"></a>

## UE::ApvMedia::GetColorSpace

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 279 · function

```
Color::EColorSpace UE::ApvMedia::GetColorSpace(EApvMediaColorSpace InApvColorSpace)
```

AST · строки 279–297

```
282 Объявляет — using namespace Color;
283 Выбор ветви — switch (InApvColorSpace)
285   Ветка EApvMediaColorSpace::Unspecified
286     Возвращает EColorSpace::None
288   Ветка EApvMediaColorSpace::Bt709
289     Возвращает EColorSpace::sRGB
291   Ветка EApvMediaColorSpace::Bt2020
292     Возвращает EColorSpace::Rec2020
294   Ветка default
295     Возвращает EColorSpace::sRGB
```

<a id="sym-470791"></a>

## UE::ApvMedia::GetApvColorMatrix

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 302 · function

```
EApvMediaColorMatrix UE::ApvMedia::GetApvColorMatrix(ETmvMediaFrameColorMatrix InColorMatrix)
```

AST · строки 302–324

```
304 Выбор ветви — switch (InColorMatrix)
306   Ветка ETmvMediaFrameColorMatrix::None
307     Возвращает EApvMediaColorMatrix::Unspecified
309   Ветка ETmvMediaFrameColorMatrix::Identity
310     Возвращает EApvMediaColorMatrix::Gbr
312   Ветка ETmvMediaFrameColorMatrix::Rec601
313     Возвращает EApvMediaColorMatrix::Bt470bg
315   Ветка ETmvMediaFrameColorMatrix::Rec709
316     Возвращает EApvMediaColorMatrix::Bt709
318   Ветка ETmvMediaFrameColorMatrix::Rec2020
319     Возвращает EApvMediaColorMatrix::Bt2020c
321   Ветка default
322     Возвращает EApvMediaColorMatrix::Bt709
```

<a id="sym-470792"></a>

## UE::ApvMedia::GetColorMatrix

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 329 · function

```
ETmvMediaFrameColorMatrix UE::ApvMedia::GetColorMatrix(EApvMediaColorMatrix InApvColorMatrix)
```

AST · строки 329–353

```
331 Выбор ветви — switch (InApvColorMatrix)
333   Ветка EApvMediaColorMatrix::Unspecified
334     Возвращает ETmvMediaFrameColorMatrix::None
336   Ветка EApvMediaColorMatrix::Gbr
337     Возвращает ETmvMediaFrameColorMatrix::Identity
339   Ветка EApvMediaColorMatrix::Bt470bg
340   Ветка EApvMediaColorMatrix::Smpte170m
341     Возвращает ETmvMediaFrameColorMatrix::Rec601
343   Ветка EApvMediaColorMatrix::Bt709
344     Возвращает ETmvMediaFrameColorMatrix::Rec709
346   Ветка EApvMediaColorMatrix::Bt2020nc
347   Ветка EApvMediaColorMatrix::Bt2020c
348     Возвращает ETmvMediaFrameColorMatrix::Rec2020
350   Ветка default
351     Возвращает ETmvMediaFrameColorMatrix::Rec709
```

<a id="sym-470793"></a>

## UE::ApvMedia::GetApvColorMatrixRange

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 356 · function

```
EApvMediaColorMatrixRange UE::ApvMedia::GetApvColorMatrixRange(ETmvMediaFrameColorMatrixRange InColorMatrixRange)
```

AST · строки 356–359

```
358 Возвращает InColorMatrixRange == ETmvMediaFrameColorMatrixRange::Limited ? EApvMediaColorMatrixRange::Limited : EApvMediaColorMatrixRange::Full
```

<a id="sym-470794"></a>

## UE::ApvMedia::GetColorMatrixRange

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvMipBufferUtils.h, строка 362 · function

```
ETmvMediaFrameColorMatrixRange UE::ApvMedia::GetColorMatrixRange(EApvMediaColorMatrixRange InApvColorMatrixRange)
```

AST · строки 362–365

```
364 Возвращает InApvColorMatrixRange == EApvMediaColorMatrixRange::Limited ? ETmvMediaFrameColorMatrixRange::Limited : ETmvMediaFrameColorMatrixRange::Full
```

<a id="sym-470795"></a>

## UE::ApvMedia::FApvBitReader::FApvBitReader

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.cpp, строка 9 · function

```
UE::ApvMedia::FApvBitReader::FApvBitReader(const FString & InFilename,FArchive * InArchive)
```

AST · строки 9–18

```
10 Инициализирует — : Filename(InFilename) , FileReader(InArchive)
13 Если (!InArchive)
15   Вызывает OwnedFileReader.Reset(IFileManager::Get().CreateFileReader(*InFilename))
16   Записывает в FileReader значение OwnedFileReader.Get()
```

<a id="sym-470796"></a>

## UE::ApvMedia::FApvBitReader::~FApvBitReader

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.cpp, строка 20 · function

```
UE::ApvMedia::FApvBitReader::~FApvBitReader()
```

AST · строки 20–26

```
22 Если (OwnedFileReader)
24   Вызывает OwnedFileReader->Close()
```

<a id="sym-470797"></a>

## UE::ApvMedia::FApvParser::ParseFrameInfo

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.cpp, строка 28 · function

```
bool UE::ApvMedia::FApvParser::ParseFrameInfo(FApvBitReader & InStream,const FApvAccessUnitHeader & InAccessUnitHeader,TArray<FApvParserFrameHeader> & OutFrameHeaders)
```

AST · строки 28–91

```
30 Если (InStream.AtEnd() || !InStream.IsValid())
32   Вызывает UE_LOGF(LogApvMedia, Error, "FApvParser::ParseFrameInfo: No more data to read.")
33   Возвращает false
37 Объявляет — int64 AccessUnitEnd = InAccessUnitHeader.StartOffset + InAccessUnitHeader.Size;
39 Объявляет — uint32 Signature = 0;
41 Если (AccessUnitEnd - InStream.Tell() < static_cast<int32>(sizeof(Signature)))
43   Вызывает UE_LOGF(LogApvMedia, Error, "FApvParser::ParseFrameInfo: Not enough data to read signature.")
44   Возвращает false
47 Операция — InStream << Signature
49 Если (Signature != Apv1Signature)
51   Вызывает UE_LOGF(LogApvMedia, Error, "FApvParser::ParseFrameInfo: Unexpected access unit signature.")
52   Возвращает false
55 Объявляет — constexpr int32 SizeOfPbuSize = sizeof(int32);
58 Цикл с условием — while (!InStream.AtEnd() && InStream.Tell() + SizeOfPbuSize < AccessUnitEnd)
60   Объявляет — int32 PbuSize = 0;
61   Операция — InStream << PbuSize
63   Объявляет — const int64 PbuStartOffset = InStream.Tell();
65   Если (PbuSize < 0 || (PbuSize + PbuStartOffset) > AccessUnitEnd)
67     Вызывает UE_LOGF(LogApvMedia, Error, "FApvParser::ParseFrameInfo: Unexpected pbu size (%d).", PbuSize)
68     Возвращает false
72   Объявляет — FApvPbuHeader PbuHeader;
73   Вызывает PbuHeader.Read(InStream)
76   Если (PbuHeader.Type == OAPV_PBU_TYPE_PRIMARY_FRAME || PbuHeader.Type == OAPV_PBU_TYPE_NON_PRIMARY_FRAME)
78     Объявляет — FApvParserFrameHeader ParserFrameHeader;
79     Записывает в ParserFrameHeader.PbuStartOffset значение PbuStartOffset
80     Записывает в ParserFrameHeader.PbuSize значение PbuSize
81     Записывает в ParserFrameHeader.GroupId значение PbuHeader.GroupId
82     Вызывает ParserFrameHeader.FrameHeader.Read(InStream)
83     Вызывает OutFrameHeaders.Add(MoveTemp(ParserFrameHeader))
87   Вызывает InStream.Seek(PbuStartOffset + PbuSize)
90 Возвращает !OutFrameHeaders.IsEmpty()
```

<a id="sym-470798"></a>

## UE::ApvMedia::FApvBitReader::FApvBitReader

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 36 · prototype

```
UE::ApvMedia::FApvBitReader::FApvBitReader(const FString & InFilename,FArchive * InArchive=nullptr)
```

[Разбор связанной реализации](symbols-0471.md#sym-470795)

Комментарий исходника

```
Construct the bit reader.
@param InFileName filename of the file to read from.
@param InArchive Archive to use instead of opening one.
```

<a id="sym-470799"></a>

## UE::ApvMedia::FApvBitReader::~FApvBitReader

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 38 · prototype

```
UE::ApvMedia::FApvBitReader::~FApvBitReader()
```

[Разбор связанной реализации](symbols-0471.md#sym-470796)

<a id="sym-470800"></a>

## UE::ApvMedia::FApvBitReader::IsValid

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 40 · function

```
bool UE::ApvMedia::FApvBitReader::IsValid() const
```

Результат определяет оператор != для левого операнда FileReader и правого операнда nullptr.

AST · строки 40–43

```
42 Возвращает FileReader != nullptr
```

<a id="sym-470801"></a>

## UE::ApvMedia::FApvBitReader::Tell

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 45 · function

```
int64 UE::ApvMedia::FApvBitReader::Tell() const
```

AST · строки 45–48

```
47 Возвращает FileReader ? FileReader->Tell() - (LeftBits >> 3) : 0
```

<a id="sym-470802"></a>

## UE::ApvMedia::FApvBitReader::TotalSize

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 50 · function

```
int64 UE::ApvMedia::FApvBitReader::TotalSize() const
```

AST · строки 50–53

```
52 Возвращает FileReader ? FileReader->TotalSize() : 0
```

<a id="sym-470803"></a>

## UE::ApvMedia::FApvBitReader::AtEnd

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 55 · function

```
bool UE::ApvMedia::FApvBitReader::AtEnd() const
```

AST · строки 55–58

```
57 Возвращает FileReader ? (FileReader->AtEnd() && LeftBits == 0) : false
```

<a id="sym-470804"></a>

## UE::ApvMedia::FApvBitReader::Seek

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 60 · function

```
void UE::ApvMedia::FApvBitReader::Seek(int64 InOffset)
```

AST · строки 60–68

```
62 Если (FileReader)
64   Вызывает FileReader->Seek(InOffset)
65   Записывает в Code значение 0
66   Записывает в LeftBits значение 0
```

<a id="sym-470805"></a>

## UE::ApvMedia::FApvBitReader::Flush

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 70 · function

```
bool UE::ApvMedia::FApvBitReader::Flush(int32 InNumBytes)
```

AST · строки 70–102

```
72 Если (InNumBytes <= 0 || InNumBytes > 4)
74   Записывает в Code значение 0
75   Записывает в LeftBits значение 0
76   Возвращает false
79 Если (!FileReader)
81   Возвращает false
84 Объявляет — int64 Remaining = FileReader->TotalSize() - FileReader->Tell();
85 Если (static_cast<int64>(InNumBytes) > Remaining)
87   Записывает в InNumBytes значение static_cast<int32>(Remaining)
90 Объявляет — uint32 Shift = 24;
91 Записывает в LeftBits значение InNumBytes << 3
92 Записывает в Code значение 0
93 Цикл с условием — while (InNumBytes)
95   Объявляет — uint8 ReadByte = 0;
96   Операция — *FileReader << ReadByte
97   Обновляет Code операцией |= с static_cast<uint32>(ReadByte) << Shift
98   Операция — InNumBytes--
99   Обновляет Shift операцией -= с 8
101 Возвращает true
```

<a id="sym-470806"></a>

## UE::ApvMedia::FApvBitReader::Align8

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 104 · function

```
void UE::ApvMedia::FApvBitReader::Align8()
```

AST · строки 104–109

```
106 Объявляет — int32 Size = LeftBits & 0x7;
107 Обновляет Code операцией <<= с Size
108 Обновляет LeftBits операцией -= с Size
```

<a id="sym-470807"></a>

## UE::ApvMedia::FApvBitReader::SkipCode

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 111 · function

```
void UE::ApvMedia::FApvBitReader::SkipCode(int32 InNumBits)
```

AST · строки 111–123

```
113 Если (InNumBits >= 32)
115   Записывает в Code значение 0
116   Записывает в LeftBits значение 0
118 Иначе
120   Обновляет Code операцией <<= с InNumBits
121   Обновляет LeftBits операцией -= с InNumBits
```

<a id="sym-470808"></a>

## UE::ApvMedia::FApvBitReader::Skip

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 125 · function

```
void UE::ApvMedia::FApvBitReader::Skip(int32 InNumBits)
```

AST · строки 125–140

```
127 Вызывает check(InNumBits > 0)
128 Вызывает check(InNumBits <= 32)
130 Если (LeftBits < InNumBits)
132   Обновляет InNumBits операцией -= с LeftBits
133   Если (!Flush(4))
135     Завершает вызов без значения
139 Вызывает SkipCode(InNumBits)
```

<a id="sym-470809"></a>

## UE::ApvMedia::FApvBitReader::ReadBits

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 142 · function

```
uint32 UE::ApvMedia::FApvBitReader::ReadBits(int32 InNumBits)
```

AST · строки 142–160

```
144 Объявляет — uint32 OutCode = 0;
145 Если (LeftBits < InNumBits)
147   Записывает в OutCode значение Code >> (32 - InNumBits)
148   Обновляет InNumBits операцией -= с LeftBits
149   Если (!Flush(4))
151     Возвращает static_cast<uint32>(-1)
155 Обновляет OutCode операцией |= с Code >> (32 - InNumBits)
157 Вызывает SkipCode(InNumBits)
159 Возвращает OutCode
```

<a id="sym-470810"></a>

## UE::ApvMedia::FApvBitReader::ReadValue

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 163 · function

```
void UE::ApvMedia::FApvBitReader::ReadValue(T & OutValue)
```

AST · строки 163–166

```
165 Записывает в OutValue значение static_cast<T>(ReadBits(sizeof(T)*8))
```

<a id="sym-470811"></a>

## UE::ApvMedia::operator <<

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 169 · function

```
FApvBitReader & UE::ApvMedia::operator <<(FApvBitReader & InBitStream,T & OutValue)
```

Границы Ctags · строки 169–173

```
171 Записывает в OutValue значение InBitStream.ReadBits(sizeof(T)*8)
172 Возвращает InBitStream
```

<a id="sym-470812"></a>

## UE::ApvMedia::FApvAccessUnitHeader::Read

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 199 · function

```
void UE::ApvMedia::FApvAccessUnitHeader::Read(FApvBitReader & InBitStream)
```

AST · строки 199–205

```
201 Операция — InBitStream << Size
204 Записывает в StartOffset значение InBitStream.Tell()
```

<a id="sym-470813"></a>

## UE::ApvMedia::FApvPbuHeader::Read

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 213 · function

```
void UE::ApvMedia::FApvPbuHeader::Read(FApvBitReader & InBitStream)
```

AST · строки 213–218

```
215 Операция — InBitStream << Type
216 Операция — InBitStream << GroupId
217 Вызывает InBitStream.Skip(8)
```

<a id="sym-470814"></a>

## UE::ApvMedia::FApvFrameInfo::Read

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 232 · function

```
void UE::ApvMedia::FApvFrameInfo::Read(FApvBitReader & InBitStream)
```

AST · строки 232–244

```
234 Операция — InBitStream << ProfileIdc
235 Операция — InBitStream << LevelIdc
236 Записывает в BandIdc значение InBitStream.ReadBits(3)
237 Вызывает InBitStream.Skip(5)
238 Записывает в Width значение InBitStream.ReadBits(24)
239 Записывает в Height значение InBitStream.ReadBits(24)
240 Записывает в ChromaFormatIdc значение InBitStream.ReadBits(4)
241 Записывает в BitDepth значение InBitStream.ReadBits(4) + 8
242 Операция — InBitStream << CaptureTimeDistance
243 Вызывает InBitStream.Skip(8)
```

<a id="sym-470815"></a>

## UE::ApvMedia::FApvFrameInfo::GetNumComponents

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 246 · function

```
int32 UE::ApvMedia::FApvFrameInfo::GetNumComponents() const
```

AST · строки 246–254

```
248 Выбор ветви — switch (ChromaFormatIdc)
250   Ветка 0
250     Возвращает 1
251   Ветка 4
251     Возвращает 4
252   Ветка default
252     Возвращает 3
```

<a id="sym-470816"></a>

## UE::ApvMedia::FApvFrameInfo::GetColorFormat

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 256 · function

```
int32 UE::ApvMedia::FApvFrameInfo::GetColorFormat() const
```

AST · строки 256–267

```
258 Выбор ветви — switch (ChromaFormatIdc)
260   Ветка 0
260     Возвращает OAPV_CF_YCBCR400
261   Ветка 1
261     Возвращает OAPV_CF_YCBCR420
262   Ветка 2
262     Возвращает OAPV_CF_YCBCR422
263   Ветка 3
263     Возвращает OAPV_CF_YCBCR444
264   Ветка 4
264     Возвращает OAPV_CF_YCBCR4444
265   Ветка default
265     Возвращает OAPV_CF_UNKNOWN
```

<a id="sym-470817"></a>

## UE::ApvMedia::FApvFrameInfo::GetColorSpace

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 270 · function

```
int32 UE::ApvMedia::FApvFrameInfo::GetColorSpace() const
```

AST · строки 270–275

```
273 Объявляет — int32 ColorSpace = OAPV_CS_SET(GetColorFormat(), static_cast<int32>(BitDepth), 0);
274 Возвращает ColorSpace
```

<a id="sym-470818"></a>

## UE::ApvMedia::FApvFrameInfo::AlignWidthToMB

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 278 · function

```
int32 UE::ApvMedia::FApvFrameInfo::AlignWidthToMB(int32 InWidth)
```

AST · строки 278–281

```
280 Возвращает ((InWidth + (OAPV_MB_W - 1)) >> OAPV_LOG2_MB_W) << OAPV_LOG2_MB_W
```

<a id="sym-470819"></a>

## UE::ApvMedia::FApvFrameInfo::AlignHeightToMB

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 284 · function

```
int32 UE::ApvMedia::FApvFrameInfo::AlignHeightToMB(int32 InHeight)
```

AST · строки 284–287

```
286 Возвращает ((InHeight + (OAPV_MB_H - 1)) >> OAPV_LOG2_MB_H) << OAPV_LOG2_MB_H
```

<a id="sym-470820"></a>

## UE::ApvMedia::FApvFrameInfo::GetPlaneWidth

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 294 · function

```
int32 UE::ApvMedia::FApvFrameInfo::GetPlaneWidth(int32 InComponent,bool bInMBAligned) const
```

AST · строки 294–299

```
297 Объявляет — int32 PlaneWidth = (InComponent == 0) ? Width : Width / GetSubWidthC();
298 Возвращает bInMBAligned ? AlignWidthToMB(PlaneWidth) : PlaneWidth
```

<a id="sym-470821"></a>

## UE::ApvMedia::FApvFrameInfo::GetPlaneHeight

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 302 · function

```
int32 UE::ApvMedia::FApvFrameInfo::GetPlaneHeight(int32 InComponent,bool bInMBAligned) const
```

AST · строки 302–307

```
305 Объявляет — int32 PlaneHeight = (InComponent == 0) ? Height : Height / GetSubHeightC();
306 Возвращает bInMBAligned ? AlignHeightToMB(PlaneHeight) : PlaneHeight
```

<a id="sym-470822"></a>

## UE::ApvMedia::FApvFrameInfo::GetWidth_MBAligned

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 310 · function

```
int32 UE::ApvMedia::FApvFrameInfo::GetWidth_MBAligned() const
```

Возвращает результат AlignWidthToMB с аргументами Width. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает AlignWidthToMB(Width)
```

<a id="sym-470823"></a>

## UE::ApvMedia::FApvFrameInfo::GetHeight_MBAligned

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 316 · function

```
int32 UE::ApvMedia::FApvFrameInfo::GetHeight_MBAligned() const
```

Возвращает результат AlignHeightToMB с аргументами Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает AlignHeightToMB(Height)
```

<a id="sym-470824"></a>

## UE::ApvMedia::FApvFrameInfo::GetSubWidthC

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 321 · function

```
int32 UE::ApvMedia::FApvFrameInfo::GetSubWidthC() const
```

AST · строки 321–325

```
324 Возвращает (ChromaFormatIdc == 1 || ChromaFormatIdc == 2) ? 2 : 1
```

<a id="sym-470825"></a>

## UE::ApvMedia::FApvFrameInfo::GetSubHeightC

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 327 · function

```
int32 UE::ApvMedia::FApvFrameInfo::GetSubHeightC() const
```

AST · строки 327–331

```
330 Возвращает ChromaFormatIdc == 1 ? 2 : 1
```

<a id="sym-470826"></a>

## UE::ApvMedia::FApvFrameInfo::ToFrameInfo

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 334 · function

```
void UE::ApvMedia::FApvFrameInfo::ToFrameInfo(const FApvPbuHeader & InPbuHeader,oapv_frm_info_t & OutFrameInfo) const
```

AST · строки 334–347

```
336 Записывает в OutFrameInfo.w значение static_cast<int>(Width)
337 Записывает в OutFrameInfo.h значение static_cast<int>(Height)
338 Записывает в OutFrameInfo.cs значение OAPV_CS_SET(GetColorFormat(), BitDepth, 0)
339 Записывает в OutFrameInfo.pbu_type значение InPbuHeader.Type
340 Записывает в OutFrameInfo.group_id значение InPbuHeader.GroupId
341 Записывает в OutFrameInfo.profile_idc значение ProfileIdc
342 Записывает в OutFrameInfo.level_idc значение LevelIdc
343 Записывает в OutFrameInfo.band_idc значение BandIdc
344 Записывает в OutFrameInfo.chroma_format_idc значение ChromaFormatIdc
345 Записывает в OutFrameInfo.bit_depth значение BitDepth
346 Записывает в OutFrameInfo.capture_time_distance значение CaptureTimeDistance
```

<a id="sym-470827"></a>

## UE::ApvMedia::FApvFrameInfo::SetChromaFormatFromColorSpace

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 349 · function

```
void UE::ApvMedia::FApvFrameInfo::SetChromaFormatFromColorSpace(int InColorSpace)
```

AST · строки 349–360

```
351 Выбор ветви — switch(OAPV_CS_GET_FORMAT(InColorSpace))
353   Ветка OAPV_CF_YCBCR400
353     Записывает в ChromaFormatIdc значение 0
353     Выходит из ближайшего цикла или switch — break;
354   Ветка OAPV_CF_YCBCR420
354     Записывает в ChromaFormatIdc значение 1
354     Выходит из ближайшего цикла или switch — break;
355   Ветка OAPV_CF_YCBCR422
355     Записывает в ChromaFormatIdc значение 2
355     Выходит из ближайшего цикла или switch — break;
356   Ветка OAPV_CF_YCBCR444
356     Записывает в ChromaFormatIdc значение 3
356     Выходит из ближайшего цикла или switch — break;
357   Ветка OAPV_CF_YCBCR4444
357     Записывает в ChromaFormatIdc значение 4
357     Выходит из ближайшего цикла или switch — break;
358   Ветка default
358     Записывает в ChromaFormatIdc значение 0
358     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-470828"></a>

## UE::ApvMedia::FApvFrameInfo::FromFrameInfo

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 362 · function

```
void UE::ApvMedia::FApvFrameInfo::FromFrameInfo(const oapv_frm_info_t & InFrameInfo)
```

AST · строки 362–372

```
364 Записывает в ProfileIdc значение InFrameInfo.profile_idc
365 Записывает в LevelIdc значение InFrameInfo.level_idc
366 Записывает в BandIdc значение InFrameInfo.band_idc
367 Записывает в Width значение InFrameInfo.w
368 Записывает в Height значение InFrameInfo.h
369 Вызывает SetChromaFormatFromColorSpace(InFrameInfo.cs)
370 Записывает в BitDepth значение InFrameInfo.bit_depth
371 Записывает в CaptureTimeDistance значение InFrameInfo.capture_time_distance
```

<a id="sym-470829"></a>

## UE::ApvMedia::FApvColorDescription::Read

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 382 · function

```
void UE::ApvMedia::FApvColorDescription::Read(FApvBitReader & InBitStream)
```

AST · строки 382–388

```
384 Операция — InBitStream << ColorPrimaries
385 Операция — InBitStream << TransferCharacteristic
386 Операция — InBitStream << MatrixCoefficients
387 Записывает в FullRangeFlag значение InBitStream.ReadBits(1)
```

<a id="sym-470830"></a>

## UE::ApvMedia::FApvTileInfo::Read

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 398 · function

```
void UE::ApvMedia::FApvTileInfo::Read(const FApvFrameInfo & InFrameInfo,FApvBitReader & InBitStream)
```

AST · строки 398–421

```
401 Записывает в TileWidthInMbs значение InBitStream.ReadBits(20)
402 Записывает в TileHeightInMbs значение InBitStream.ReadBits(20)
403 Записывает в TileSizePresentInHeaderFlag значение InBitStream.ReadBits(1)
405 Если (TileSizePresentInHeaderFlag)
407   Объявляет — const FIntPoint NumTiles = GetNumTiles(InFrameInfo);
409   Объявляет — const int32 TotalTiles = FMath::Min(NumTiles.X * NumTiles.Y, OAPV_MAX_TILES);
410   Вызывает TileSizes.SetNumUninitialized(TotalTiles)
412   Перебор — for (uint32& TileSize : TileSizes)
414     Если (InBitStream.AtEnd())
416       Выходит из ближайшего цикла или switch — break;
418     Записывает в TileSize значение InBitStream.ReadBits(32)
```

<a id="sym-470831"></a>

## UE::ApvMedia::FApvTileInfo::GetTileWidthInSamples

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 423 · function

```
int32 UE::ApvMedia::FApvTileInfo::GetTileWidthInSamples() const
```

AST · строки 423–426

```
425 Возвращает TileWidthInMbs * OAPV_MB_W
```

<a id="sym-470832"></a>

## UE::ApvMedia::FApvTileInfo::GetTileHeightInSamples

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 428 · function

```
int32 UE::ApvMedia::FApvTileInfo::GetTileHeightInSamples() const
```

AST · строки 428–431

```
430 Возвращает TileHeightInMbs * OAPV_MB_H
```

<a id="sym-470833"></a>

## UE::ApvMedia::FApvTileInfo::GetTileSizeInSamples

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 433 · function

```
FIntPoint UE::ApvMedia::FApvTileInfo::GetTileSizeInSamples() const
```

AST · строки 433–436

```
435 Возвращает FIntPoint(GetTileWidthInSamples(), GetTileHeightInSamples())
```

<a id="sym-470834"></a>

## UE::ApvMedia::FApvTileInfo::GetNumTiles

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 438 · function

```
FIntPoint UE::ApvMedia::FApvTileInfo::GetNumTiles(const FApvFrameInfo & InFrameInfo) const
```

AST · строки 438–454

```
440 Объявляет — const int32 TileWidth = GetTileWidthInSamples();
441 Объявляет — const int32 TileHeight = GetTileHeightInSamples();
443 Если (TileWidth != 0 && TileHeight != 0)
445   Объявляет — const int32 FrameWidth = ((InFrameInfo.Width + (OAPV_MB_W - 1)) >> OAPV_LOG2_MB_W) << OAPV_LOG2_MB_W;
446   Объявляет — const int32 FrameHeight = ((InFrameInfo.Height + (OAPV_MB_H - 1)) >> OAPV_LOG2_MB_H) << OAPV_LOG2_MB_H;
449   Объявляет — const int32 NumTileColumns = FMath::Clamp((FrameWidth + (TileWidth - 1)) / TileWidth, 1, OAPV_MAX_TILE_COLS);
450   Объявляет — const int32 NumTileRows = FMath::Clamp((FrameHeight + (TileHeight - 1)) / TileHeight, 1, OAPV_MAX_TILE_ROWS);
451   Возвращает FIntPoint(NumTileColumns, NumTileRows)
453 Возвращает FIntPoint(1, 1)
```

<a id="sym-470835"></a>

## UE::ApvMedia::FApvFrameHeader::Read

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 467 · function

```
void UE::ApvMedia::FApvFrameHeader::Read(FApvBitReader & InBitStream)
```

AST · строки 467–495

```
469 Вызывает FrameInfo.Read(InBitStream)
470 Вызывает InBitStream.Skip(8)
472 Записывает в ColorDescriptionPresentFlag значение InBitStream.ReadBits(1)
473 Если (ColorDescriptionPresentFlag)
475   Вызывает ColorDescription.Read(InBitStream)
477 Иначе
479   Записывает в ColorDescription значение FApvColorDescription()
481 Записывает в UseQMatrix значение InBitStream.ReadBits(1)
482 Если (UseQMatrix)
484   Вызывает ReadQMatrix(InBitStream)
486 Иначе
488   Вызывает InitQMatrix()
491 Вызывает TileInfo.Read(FrameInfo, InBitStream)
493 Вызывает InBitStream.Skip(8)
494 Вызывает InBitStream.Align8()
```

<a id="sym-470836"></a>

## UE::ApvMedia::FApvFrameHeader::ToFrameInfo

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 497 · function

```
void UE::ApvMedia::FApvFrameHeader::ToFrameInfo(const FApvPbuHeader & InPbuHeader,oapv_frm_info_t & OutFrameInfo) const
```

AST · строки 497–514

```
499 Вызывает FrameInfo.ToFrameInfo(InPbuHeader, OutFrameInfo)
500 Записывает в OutFrameInfo.use_q_matrix значение UseQMatrix
501 Цикл — for(int32 c = 0; c < OAPV_MAX_CC; c++)
503   Объявляет — constexpr int32 Mod = (1 << OAPV_LOG2_BLK) - 1;
504   Цикл — for(int32 i = 0; i < OAPV_BLK_D; i++)
506     Записывает в OutFrameInfo.q_matrix[c][i] значение QMatrix[c][i >> OAPV_LOG2_BLK][i & Mod]
509 Записывает в OutFrameInfo.color_description_present_flag значение ColorDescriptionPresentFlag
510 Записывает в OutFrameInfo.color_primaries значение ColorDescription.ColorPrimaries
511 Записывает в OutFrameInfo.transfer_characteristics значение ColorDescription.TransferCharacteristic
512 Записывает в OutFrameInfo.matrix_coefficients значение ColorDescription.MatrixCoefficients
513 Записывает в OutFrameInfo.full_range_flag значение ColorDescription.FullRangeFlag
```

<a id="sym-470837"></a>

## UE::ApvMedia::FApvFrameHeader::GetTileSizeInSamples

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 516 · function

```
FIntPoint UE::ApvMedia::FApvFrameHeader::GetTileSizeInSamples() const
```

Возвращает результат TileInfo.GetTileSizeInSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает TileInfo.GetTileSizeInSamples()
```

<a id="sym-470838"></a>

## UE::ApvMedia::FApvFrameHeader::GetNumTiles

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 521 · function

```
FIntPoint UE::ApvMedia::FApvFrameHeader::GetNumTiles() const
```

Возвращает результат TileInfo.GetNumTiles с аргументами FrameInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает TileInfo.GetNumTiles(FrameInfo)
```

<a id="sym-470839"></a>

## UE::ApvMedia::FApvFrameHeader::ReadQMatrix

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 527 · function

```
void UE::ApvMedia::FApvFrameHeader::ReadQMatrix(FApvBitReader & InBitStream)
```

AST · строки 527–540

```
529 Объявляет — int32 num_comp = FrameInfo.GetNumComponents();
530 Цикл — for(int32 cidx = 0; cidx < num_comp; cidx++)
532   Цикл — for(int32 y = 0; y < OAPV_BLK_H; y++)
534     Цикл — for(int32 x = 0; x < OAPV_BLK_W; x++)
536       Операция — InBitStream << QMatrix[cidx][y][x]
```

<a id="sym-470840"></a>

## UE::ApvMedia::FApvFrameHeader::InitQMatrix

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 542 · function

```
void UE::ApvMedia::FApvFrameHeader::InitQMatrix()
```

AST · строки 542–555

```
544 Объявляет — const int32 num_comp = FrameInfo.GetNumComponents();
545 Цикл — for(int32 cidx = 0; cidx < num_comp; cidx++)
547   Цикл — for(int32 y = 0; y < OAPV_BLK_H; y++)
549     Цикл — for(int32 x = 0; x < OAPV_BLK_W; x++)
551       Записывает в QMatrix[cidx][y][x] значение 16
```

<a id="sym-470841"></a>

## UE::ApvMedia::FApvParser::ParseFrameInfo

Plugins/Media/TmvMedia/Source/ApvMedia/Private/Apv/ApvParser.h, строка 583 · prototype

```
bool UE::ApvMedia::FApvParser::ParseFrameInfo(FApvBitReader & InStream,const FApvAccessUnitHeader & InAccessUnitHeader,TArray<FApvParserFrameHeader> & OutFrameHeaders)
```

[Разбор связанной реализации](symbols-0471.md#sym-470797)

Комментарий исходника

```
This function is a version of oapvd_info that doesn't require reading the whole access unit in memory.
It parses info on all primary and non-primary frames.
```

<a id="sym-470842"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogApvMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-470843"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogApvMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-470844"></a>

## FApvMediaModule::StartupModule

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaModule.cpp, строка 17 · function

```
void FApvMediaModule::StartupModule()
```

AST · строки 17–23

```
19 Записывает в DecoderFactory значение MakeShared<FApvMediaTmvDecoderFactory>()
20 Вызывает ITmvMediaModule::GetOrLoad().RegisterDecoderFactory(DecoderFactory)
21 Записывает в EncoderFactory значение MakeShared<FApvMediaTmvEncoderFactory>()
22 Вызывает ITmvMediaModule::GetOrLoad().RegisterEncoderFactory(EncoderFactory)
```

<a id="sym-470845"></a>

## FApvMediaModule::ShutdownModule

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaModule.cpp, строка 25 · function

```
void FApvMediaModule::ShutdownModule()
```

AST · строки 25–34

```
27 Если (ITmvMediaModule* TmvMediaModule = ITmvMediaModule::Get())
29   Вызывает TmvMediaModule->UnregisterDecoderFactory(DecoderFactory)
30   Вызывает TmvMediaModule->UnregisterEncoderFactory(EncoderFactory)
32 Вызывает DecoderFactory.Reset()
33 Вызывает EncoderFactory.Reset()
```

<a id="sym-470846"></a>

## IMPLEMENT_MODULE

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaModule.cpp, строка 45 · prototype

```
IMPLEMENT_MODULE(FApvMediaModule,ApvMedia)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-470847"></a>

## UApvMediaSettings::UApvMediaSettings

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaSettings.h, строка 15 · function

```
UApvMediaSettings::UApvMediaSettings()
```

AST · строки 15–19

```
17 Записывает в CategoryName значение TEXT("Plugins")
18 Записывает в SectionName значение TEXT("Apv Media")
```

<a id="sym-470848"></a>

## UE::ApvMedia::FApvAccessUnitInputStream::FApvAccessUnitInputStream

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 42 · function

```
UE::ApvMedia::FApvAccessUnitInputStream::FApvAccessUnitInputStream(ITmvMediaDecoderAccessUnit * InAccessUnit)
```

AST · строки 42–49

```
44 Вызывает check(InAccessUnit)
45 Записывает в data значение InAccessUnit
46 Записывает в tell значение FApvAccessUnitInputStream::TellImpl
47 Записывает в seek значение FApvAccessUnitInputStream::SeekImpl
48 Записывает в read значение FApvAccessUnitInputStream::ReadImpl
```

<a id="sym-470849"></a>

## UE::ApvMedia::FApvAccessUnitInputStream::TellImpl

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 51 · function

```
long long UE::ApvMedia::FApvAccessUnitInputStream::TellImpl(oapvd_istream_t * InInputStream)
```

AST · строки 51–54

```
53 Возвращает reinterpret_cast<ITmvMediaDecoderAccessUnit*>(InInputStream->data)->Tell()
```

<a id="sym-470850"></a>

## UE::ApvMedia::FApvAccessUnitInputStream::SeekImpl

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 56 · function

```
int UE::ApvMedia::FApvAccessUnitInputStream::SeekImpl(oapvd_istream_t * InInputStream,long long InOffset,int InOrigin)
```

AST · строки 56–75

```
58 Объявляет — ITmvMediaDecoderAccessUnit* AccessUnit = reinterpret_cast<ITmvMediaDecoderAccessUnit*>(InInputStream->data);
60 Объявляет — bool bSuccess;
62 Выбор ветви — switch (InOrigin)
64   Ветка SEEK_CUR
65     Записывает в bSuccess значение AccessUnit->Seek(AccessUnit->Tell() + InOffset)
66     Выходит из ближайшего цикла или switch — break;
67   Ветка SEEK_END
68     Записывает в bSuccess значение AccessUnit->Seek(AccessUnit->GetTotalSize() + InOffset)
69     Выходит из ближайшего цикла или switch — break;
70   Ветка default
71     Записывает в bSuccess значение AccessUnit->Seek(InOffset)
72     Выходит из ближайшего цикла или switch — break;
74 Возвращает bSuccess ? 0 : -1
```

<a id="sym-470851"></a>

## UE::ApvMedia::FApvAccessUnitInputStream::ReadImpl

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 77 · function

```
size_t UE::ApvMedia::FApvAccessUnitInputStream::ReadImpl(oapvd_istream_t * InInputStream,void * OutBuffer,size_t InSize,size_t InCount)
```

AST · строки 77–85

```
79 Если (InSize != 0 && InCount != 0)
81   Объявляет — int64 ReadBytes = reinterpret_cast<ITmvMediaDecoderAccessUnit*>(InInputStream->data)->Read(OutBuffer, InSize * InCount);
82   Возвращает ReadBytes >= 0 ? static_cast<size_t>(ReadBytes)/InSize : 0
84 Возвращает 0
```

<a id="sym-470852"></a>

## UE::ApvMedia::SetupTileRequest

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 89 · function

```
void UE::ApvMedia::SetupTileRequest(const TArray<FIntRect> & InTileRegions,const FIntPoint & InNumTiles,oapv_mip_request & OutMipRequest)
```

AST · строки 89–116

```
91 Записывает в OutMipRequest.num_tiles значение 0
92 Перебор — for (const FIntRect& TileRegion : InTileRegions)
95   Объявляет — const FIntRect& ClampedTileRegion = FIntRect( FIntPoint(FMath::Max(TileRegion.Min.X, 0), FMath::Max(TileRegion.Min.Y, 0)), FIntPoint(FMath::Min(TileRegion.Max.X, InNumTiles.X), FMath::Min(TileRegion.Max.Y, InNumTiles.Y)));
99   Цикл — for (int32 TileRow = ClampedTileRegion.Min.Y; TileRow < ClampedTileRegion.Max.Y; TileRow++)
101     Цикл — for (int32 TileCol = ClampedTileRegion.Min.X; TileCol < ClampedTileRegion.Max.X; TileCol++)
104       Если (!ensure(OutMipRequest.num_tiles < OAPV_MAX_TILES))
106         Завершает вызов без значения
109       Объявляет — int32 TileIdx = OutMipRequest.num_tiles;
110       Записывает в OutMipRequest.tile_coords[TileIdx * 2] значение TileCol
111       Записывает в OutMipRequest.tile_coords[TileIdx * 2 + 1] значение TileRow
112       Операция — OutMipRequest.num_tiles++
```

<a id="sym-470853"></a>

## FApvMediaParser::ParseMipInfos

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 119 · function

```
ETmvMediaDecoderResult FApvMediaParser::ParseMipInfos(ITmvMediaDecoderAccessUnit & InAccessUnit,TArray<FTmvMediaFrameMipInfo> & OutMipInfos)
```

AST · строки 119–207

```
121 Объявляет — using namespace UE::ApvMedia;
122 Объявляет — FApvBitReader BitStreamReader(InAccessUnit.GetFilename(), InAccessUnit.GetUnderlyingArchive());
123 Если (!BitStreamReader.IsValid())
125   Возвращает ETmvMediaDecoderResult::Fail
129 Объявляет — FApvAccessUnitHeader AccessUnitHeader;
130 Вызывает AccessUnitHeader.Read(BitStreamReader)
132 Объявляет — TArray<FApvParserFrameHeader> FrameHeaders;
133 Вызывает FrameHeaders.Reserve(OAPV_MAX_NUM_FRAMES)
134 Если (!FApvParser::ParseFrameInfo(BitStreamReader, AccessUnitHeader, FrameHeaders) || FrameHeaders.IsEmpty())
136   Возвращает ETmvMediaDecoderResult::Fail
139 Вызывает OutMipInfos.Reserve(FrameHeaders.Num())
140 Перебор — for (const FApvParserFrameHeader& FrameHeader : FrameHeaders)
142   Объявляет — const FApvFrameInfo& FrameInfo = FrameHeader.FrameHeader.FrameInfo;
143   Объявляет — FTmvMediaFrameMipInfo MipInfo;
144   Записывает в MipInfo.MipLevel значение OutMipInfos.Num()
145   Записывает в MipInfo.Height значение FrameInfo.Height
146   Записывает в MipInfo.Width значение FrameInfo.Width
147   Записывает в MipInfo.NumComponents значение FrameInfo.GetNumComponents()
148   Записывает в MipInfo.ColorModel значение ETmvMediaFrameColorModel::YUV
149   Записывает в MipInfo.ColorInfo.Encoding значение GetColorEncoding(static_cast<EApvMediaColorTransfer>(FrameHeader.FrameHeader.ColorDescription.TransferCharacteristic))
151   Объявляет — const bool bIsHDR = MipInfo.ColorInfo.Encoding == UE::Color::EEncoding::ST2084 || MipInfo.ColorInfo.Encoding == UE::Color::EEncoding::HLG;
152   Записывает в MipInfo.ColorInfo.ReferenceWhiteOverride значение bIsHDR ? UE::Color::EReferenceWhite::BT2408 : UE::Color::EReferenceWhite::None
153   Записывает в MipInfo.ColorInfo.ColorSpace значение GetColorSpace(static_cast<EApvMediaColorSpace>(FrameHeader.FrameHeader.ColorDescription.ColorPrimaries))
154   Записывает в MipInfo.ColorInfo.YuvMatrix значение GetColorMatrix(static_cast<EApvMediaColorMatrix>(FrameHeader.FrameHeader.ColorDescription.MatrixCoefficients))
155   Записывает в MipInfo.ColorInfo.YuvMatrixRange значение GetColorMatrixRange(static_cast<EApvMediaColorMatrixRange>(FrameHeader.FrameHeader.ColorDescription.FullRangeFlag))
156   Записывает в MipInfo.TileWidth значение FrameHeader.FrameHeader.TileInfo.GetTileWidthInSamples()
157   Записывает в MipInfo.TileHeight значение FrameHeader.FrameHeader.TileInfo.GetTileHeightInSamples()
158   Записывает в MipInfo.NumTiles значение FrameHeader.FrameHeader.GetNumTiles()
161   Объявляет — const bool bUseTiled = (GTmvUseTiledLayoutForApv != 0);
162   Записывает в MipInfo.Layout значение bUseTiled ? ETmvMediaFrameBufferLayout::Tiled : ETmvMediaFrameBufferLayout::ScanLine
165   Вызывает MipInfo.Planes.Reserve(FrameInfo.GetNumComponents())
166   Объявляет — const int32 NumBytesPerComp = (FrameInfo.BitDepth + 7)/8;
167   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < FrameInfo.GetNumComponents(); ++ComponentIndex)
169     Объявляет — FTmvMediaFramePlaneInfo PlaneInfo;
170     Записывает в PlaneInfo.NumComponents значение 1
171     Записывает в PlaneInfo.BitDepth значение FrameInfo.BitDepth
172     Если (bUseTiled)
178       Объявляет — const int32 WidthRatio = (FrameInfo.GetPlaneWidth(ComponentIndex, false) != 0) ? (FrameInfo.Width / FrameInfo.GetPlaneWidth(ComponentIndex, false)) : 1;
180       Объявляет — const int32 HeightRatio = (FrameInfo.GetPlaneHeight(ComponentIndex, false) != 0) ? (FrameInfo.Height / FrameInfo.GetPlaneHeight(ComponentIndex, false)) : 1;
182       Объявляет — const int32 TileWPlane = MipInfo.TileWidth / FMath::Max(1, WidthRatio);
183       Объявляет — const int32 TileHPlane = MipInfo.TileHeight / FMath::Max(1, HeightRatio);
184       Записывает в PlaneInfo.Width значение FrameInfo.GetPlaneWidth(ComponentIndex, false)
185       Записывает в PlaneInfo.Height значение FrameInfo.GetPlaneHeight(ComponentIndex, false)
186       Записывает в PlaneInfo.Stride значение TileWPlane * NumBytesPerComp
187       Записывает в PlaneInfo.NumLines значение TileHPlane
188       Записывает в PlaneInfo.WidthRatio значение WidthRatio
189       Записывает в PlaneInfo.HeightRatio значение HeightRatio
191     Иначе
193       Записывает в PlaneInfo.Width значение FrameInfo.GetPlaneWidth(ComponentIndex, /*bInMBAligned*/ false)
194       Записывает в PlaneInfo.Height значение FrameInfo.GetPlaneHeight(ComponentIndex, /*bInMBAligned*/ false)
195       Записывает в PlaneInfo.Stride значение FrameInfo.GetPlaneWidth(ComponentIndex, /*bInMBAligned*/ true) * NumBytesPerComp
196       Записывает в PlaneInfo.NumLines значение FrameInfo.GetPlaneHeight(ComponentIndex, /*bInMBAligned*/ true)
197       Записывает в PlaneInfo.WidthRatio значение PlaneInfo.Width != 0 ? FrameInfo.Width / PlaneInfo.Width : 1
198       Записывает в PlaneInfo.HeightRatio значение PlaneInfo.Height != 0 ? FrameInfo.Height / PlaneInfo.Height : 1
200     Записывает в PlaneInfo.Type значение ETmvMediaFrameComponentType::Int
201     Вызывает MipInfo.Planes.Add(PlaneInfo)
203   Вызывает OutMipInfos.Add(MipInfo)
206 Возвращает ETmvMediaDecoderResult::Success
```

<a id="sym-470854"></a>

## FApvMediaTmvDecoder::FApvMediaTmvDecoder

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 209 · function

```
FApvMediaTmvDecoder::FApvMediaTmvDecoder(int32 InNumDecodeThreads)
```

AST · строки 209–212

```
211 Записывает в DecoderContext значение MakeUnique<UE::ApvMedia::FApvDecoderContext>(InNumDecodeThreads)
```

<a id="sym-470855"></a>

## FApvMediaTmvDecoder::~FApvMediaTmvDecoder

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 214 · prototype

```
FApvMediaTmvDecoder::~FApvMediaTmvDecoder()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-470856"></a>

## FApvMediaTmvDecoder::Decode

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 216 · function

```
ETmvMediaDecoderResult FApvMediaTmvDecoder::Decode(ITmvMediaDecoderAccessUnit & InAccessUnit,TArrayView<FTmvMediaDecoderMipRequest> InMipRequests)
```

AST с фрагментами · строки 216–390

```
218 Объявляет — using namespace UE::ApvMedia;
220 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("ApvMedia.Decode %d"), InAccessUnit.GetFrameId()))
222 Если (!DecoderContext || !DecoderContext->IsValid())
224   Возвращает ETmvMediaDecoderResult::Fail
228 Если (InMipRequests.IsEmpty())
230   Возвращает ETmvMediaDecoderResult::Skipped
233 Ветка препроцессора — #if OAPV_HAS_SELECTIVE_MULTI_MIPS_DECODE_API
241   Объявляет — TArray<const FTmvSharedTilePool*, TInlineAllocator<8>> PoolsToLock;
242   Перебор — for (const FTmvMediaDecoderMipRequest& MipRequest : InMipRequests)
244     Объявляет — const FTmvMediaTileResidency* Residency = MipRequest.MipBuffer.IsValid() ? MipRequest.MipBuffer->GetResidency() : nullptr;
245     Если (Residency && Residency->IsShared())
247       Объявляет — const FTmvSharedTilePool* Pool = Residency->SharedPool.Get();
248       Если (Pool)
250         Вызывает PoolsToLock.AddUnique(Pool)
254   Вызывает PoolsToLock.Sort([](const FTmvSharedTilePool& A, const FTmvSharedTilePool& B) { return &A < &B; })
258   Объявляет — const double LockStartT = FPlatformTime::Seconds();
259   Перебор — for (const FTmvSharedTilePool* Pool : PoolsToLock)
261     Вызывает Pool->AcquireReadLock()
263   Объявляет — const double LockAcquiredT = FPlatformTime::Seconds();
264   Объявляет — const double ReadLockMs = (LockAcquiredT - LockStartT) * 1000.0;
265   Если (ReadLockMs > 50.0)
267     Вызывает UE_LOGF(LogApvMedia, Display, "ApvMediaTmvDecoder.Decode: read-lock acquire took %.0f ms across %d pools (frame %d)", ReadLockMs, PoolsToLock.Num(), InAccessUnit.GetFrameId())
271   Операция — ON_SCOPE_EXIT { for (int32 i = PoolsToLock.Num() - 1; i >= 0; --i) { PoolsToLock[i]->ReleaseReadLock(); } }
279   Объявляет — TArray<oapv_mip_request> ApvMipRequests;
280   Вызывает ApvMipRequests.Reserve(InMipRequests.Num())
283   Перебор — for (FTmvMediaDecoderMipRequest& MipRequest : InMipRequests)
291     Если (MipRequest.MipBuffer.IsValid())
293       Вызывает MipRequest.MipBuffer->CaptureWriteState()
296     Если (oapv_imgb_t* OutputBuffer = ApvSetupImageBuffer(MipRequest.MipInfo, *MipRequest.MipBuffer))
298       Объявляет — oapv_mip_request& ApvMipRequest = ApvMipRequests.Emplace_GetRef();
299       Вызывает FMemory::Memzero(&ApvMipRequest, sizeof(oapv_mip_request))
300       Записывает в ApvMipRequest.mip_level значение MipRequest.MipInfo.MipLevel
301       Записывает в ApvMipRequest.output_buffer значение OutputBuffer
309       Объявляет — const TArray<FIntPoint>* TileCoords = nullptr;
310       Объявляет — const TArray<int32>* TileDstSlots = nullptr;
311       Если (MipRequest.MipBuffer.IsValid())
313         Записывает в TileCoords значение &MipRequest.MipBuffer->GetPendingDecodeTileCoords()
314         Записывает в TileDstSlots значение &MipRequest.MipBuffer->GetPendingDecodeTileDstSlots()
316       Если (TileCoords && !TileCoords->IsEmpty() && TileCoords->Num() == TileDstSlots->Num())
318         Объявляет — const int32 NumTiles = FMath::Min<int32>(TileCoords->Num(), OAPV_MAX_TILES);
319         Цикл — for (int32 t = 0; t < NumTiles; ++t)
321           Объявляет — const FIntPoint& Tile = (*TileCoords)[t];
322           Записывает в ApvMipRequest.tile_coords[t * 2] значение Tile.X
323           Записывает в ApvMipRequest.tile_coords[t * 2 + 1] значение Tile.Y
325         Записывает в ApvMipRequest.num_tiles значение NumTiles
326         Записывает в ApvMipRequest.tile_dst_slots значение TileDstSlots->GetData()
328       Иначе
330         Вызывает SetupTileRequest(MipRequest.TileRegions, MipRequest.MipInfo.NumTiles, ApvMipRequest)
337   Если (ApvMipRequests.IsEmpty())
339     Возвращает ETmvMediaDecoderResult::Fail
342   Операция — ON_SCOPE_EXIT { for (const oapv_mip_request& ApvMipRequest : ApvMipRequests) { if (ApvMipRequest.output_buffer) { ApvMipRequest.output_buffer->release(ApvMipRequest.output_buffer); } } }
353   Объявляет — FApvAccessUnitInputStream InputStream(&InAccessUnit);
355   Объявляет — oapv_multi_mip_decode_t DecodeMultiMip;
356   Записывает в DecodeMultiMip.num_mips значение ApvMipRequests.Num()
357   Записывает в DecodeMultiMip.mip_requests значение ApvMipRequests.GetData()
359   Объявляет — oapvd_stat_t stat;
360   Вызывает FMemory::Memset(&stat, 0, sizeof(oapvd_stat_t))
362   Объявляет — int ret = oapvd_decode_selective_multi_mips(DecoderContext->did, &InputStream, &DecodeMultiMip, DecoderContext->mid, &stat);
364   Если (OAPV_FAILED(ret))
366     Вызывает UE_LOGF(LogApvMedia, Error, "Failed to decode frame %d in file \"%ls\": Code %d", InAccessUnit.GetFrameId(), *InAccessUnit.GetFilename(), ret)
367     Возвращает ETmvMediaDecoderResult::Fail
371   Вызывает oapvm_rem_all(DecoderContext->mid)
374   Перебор — for (const oapv_mip_request& ApvMipRequest : ApvMipRequests)
376     Объявляет — FTmvMediaDecoderMipRequest* MipRequest = InMipRequests.FindByPredicate([MipLevel = ApvMipRequest.mip_level](const FTmvMediaDecoderMipRequest& InMipRequest) { return InMipRequest.MipInfo.MipLevel == MipLevel; });
381     Если (MipRequest)
383       Записывает в MipRequest->OutResult значение ApvMipRequest.status == OAPV_OK ? ETmvMediaDecoderResult::Success : ETmvMediaDecoderResult::Fail
384       Записывает в MipRequest->OutNumTilesDecoded значение ApvMipRequest.num_tiles
387   Возвращает ETmvMediaDecoderResult::Success
389 Возвращает ETmvMediaDecoderResult::Fail
```

<a id="sym-470857"></a>

## FApvMediaTmvDecoder::Decode::__anona4f8f8b00102

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 255 · function

```
FApvMediaTmvDecoder::Decode::__anona4f8f8b00102(const FTmvSharedTilePool& A, const FTmvSharedTilePool& B)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — []
256 Возвращает &A < &B
```

<a id="sym-470858"></a>

## FApvMediaTmvDecoder::Decode::__anona4f8f8b00202

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.cpp, строка 377 · function

```
FApvMediaTmvDecoder::Decode::__anona4f8f8b00202(const FTmvMediaDecoderMipRequest& InMipRequest)
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [MipLevel = ApvMipRequest.mip_level]
378 Возвращает InMipRequest.MipInfo.MipLevel == MipLevel
```

<a id="sym-470859"></a>

## FApvMediaParser::FApvMediaParser

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.h, строка 18 · prototype

```
FApvMediaParser::FApvMediaParser()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-470860"></a>

## FApvMediaParser::~FApvMediaParser

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.h, строка 19 · prototype

```
FApvMediaParser::~FApvMediaParser()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-470861"></a>

## FApvMediaParser::ParseMipInfos

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.h, строка 22 · prototype

```
ETmvMediaDecoderResult FApvMediaParser::ParseMipInfos(ITmvMediaDecoderAccessUnit & InAccessUnit,TArray<FTmvMediaFrameMipInfo> & OutMipInfos)
```

[Разбор связанной реализации](symbols-0471.md#sym-470853)

Комментарий исходника

```
~ Begin ITmvMediaParser
```

<a id="sym-470862"></a>

## FApvMediaTmvDecoder::FApvMediaTmvDecoder

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.h, строка 32 · prototype

```
FApvMediaTmvDecoder::FApvMediaTmvDecoder(int32 InNumDecodeThreads)
```

[Разбор связанной реализации](symbols-0471.md#sym-470854)

<a id="sym-470863"></a>

## FApvMediaTmvDecoder::Decode

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoder.h, строка 36 · prototype

```
ETmvMediaDecoderResult FApvMediaTmvDecoder::Decode(ITmvMediaDecoderAccessUnit & InAccessUnit,TArrayView<FTmvMediaDecoderMipRequest> InMipRequests)
```

[Разбор связанной реализации](symbols-0471.md#sym-470856)

Комментарий исходника

```
~ Begin ITmvMediaDecoder
```

<a id="sym-470864"></a>

## FApvMediaTmvDecoderFactory::GetName

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.cpp, строка 10 · function

```
const FString & FApvMediaTmvDecoderFactory::GetName() const
```

Границы Ctags · строки 10–14

```
12 Объявляет — static const FString DecoderName = TEXT("APV");
13 Возвращает DecoderName
```

<a id="sym-470865"></a>

## FApvMediaTmvDecoderFactory::GetSupportedFileExtensions

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.cpp, строка 16 · function

```
TArray<FString> FApvMediaTmvDecoderFactory::GetSupportedFileExtensions() const
```

AST · строки 16–20

```
18 Объявляет — const TArray<FString> Extensions = { TEXT("apv1")};
19 Возвращает Extensions
```

<a id="sym-470866"></a>

## FApvMediaTmvDecoderFactory::SupportsFormat

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.cpp, строка 22 · function

```
int32 FApvMediaTmvDecoderFactory::SupportsFormat(const FString & InCodecFormat,const TMap<FString,FVariant> & InOptions) const
```

AST · строки 22–32

```
24 Объявляет — static const FString Apv1(TEXT("apv1"));
27 Если (InCodecFormat == Apv1)
29   Возвращает 80
31 Возвращает 0
```

<a id="sym-470867"></a>

## FApvMediaTmvDecoderFactory::GetParserOptions

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.cpp, строка 34 · function

```
void FApvMediaTmvDecoderFactory::GetParserOptions(TMap<FString,FVariant> & OutOptions) const
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-470868"></a>

## FApvMediaTmvDecoderFactory::CreateParser

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.cpp, строка 39 · function

```
TSharedPtr<ITmvMediaParser,ESPMode::ThreadSafe> FApvMediaTmvDecoderFactory::CreateParser(const FString & InCodecFormat,const TMap<FString,FVariant> & InOptions)
```

AST · строки 39–42

```
41 Возвращает MakeShared<FApvMediaParser, ESPMode::ThreadSafe>()
```

<a id="sym-470869"></a>

## FApvMediaTmvDecoderFactory::GetDecoderOptions

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.cpp, строка 44 · function

```
void FApvMediaTmvDecoderFactory::GetDecoderOptions(TMap<FString,FVariant> & OutOptions) const
```

AST · строки 44–47

```
45 Пустое тело функции.
```

<a id="sym-470870"></a>

## FApvMediaTmvDecoderFactory::CreateDecoder

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.cpp, строка 49 · function

```
TSharedPtr<ITmvMediaDecoder,ESPMode::ThreadSafe> FApvMediaTmvDecoderFactory::CreateDecoder(const FString & InCodecFormat,const TMap<FString,FVariant> & InOptions)
```

AST · строки 49–59

```
51 Объявляет — const UApvMediaSettings* Settings = GetDefault<UApvMediaSettings>();
52 Объявляет — int32 NumThreads = (Settings && Settings->DecoderThreads > 0) ? Settings->DecoderThreads : FMath::Min(FPlatformMisc::NumberOfCores(), OAPV_MAX_THREADS);
53 Если (NumThreads > OAPV_MAX_THREADS)
55   Вызывает UE_LOGF(LogApvMedia, Warning, "Explicitly requested number of threads (%d) exceeds maximum OpenAPV threads (%d).", NumThreads, OAPV_MAX_THREADS)
57 Записывает в NumThreads значение FMath::Clamp(NumThreads, 1, OAPV_MAX_THREADS)
58 Возвращает MakeShared<FApvMediaTmvDecoder, ESPMode::ThreadSafe>(NumThreads)
```

<a id="sym-470871"></a>

## FApvMediaTmvDecoderFactory::~FApvMediaTmvDecoderFactory

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.h, строка 10 · prototype

```
FApvMediaTmvDecoderFactory::~FApvMediaTmvDecoderFactory()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-470872"></a>

## FApvMediaTmvDecoderFactory::GetName

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.h, строка 13 · prototype

```
const FString & FApvMediaTmvDecoderFactory::GetName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470864)

Комментарий исходника

```
~ Begin ITmvMediaDecoderFactory
```

<a id="sym-470873"></a>

## FApvMediaTmvDecoderFactory::GetSupportedFileExtensions

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.h, строка 14 · prototype

```
TArray<FString> FApvMediaTmvDecoderFactory::GetSupportedFileExtensions() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470865)

<a id="sym-470874"></a>

## FApvMediaTmvDecoderFactory::SupportsFormat

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.h, строка 15 · prototype

```
int32 FApvMediaTmvDecoderFactory::SupportsFormat(const FString & InCodecFormat,const TMap<FString,FVariant> & InOptions) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470866)

<a id="sym-470875"></a>

## FApvMediaTmvDecoderFactory::GetParserOptions

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.h, строка 16 · prototype

```
void FApvMediaTmvDecoderFactory::GetParserOptions(TMap<FString,FVariant> & OutOptions) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470867)

<a id="sym-470876"></a>

## FApvMediaTmvDecoderFactory::CreateParser

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.h, строка 17 · prototype

```
TSharedPtr<ITmvMediaParser,ESPMode::ThreadSafe> FApvMediaTmvDecoderFactory::CreateParser(const FString & InAccessUnitFormat,const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0471.md#sym-470868)

<a id="sym-470877"></a>

## FApvMediaTmvDecoderFactory::GetDecoderOptions

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.h, строка 18 · prototype

```
void FApvMediaTmvDecoderFactory::GetDecoderOptions(TMap<FString,FVariant> & OutOptions) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470869)

<a id="sym-470878"></a>

## FApvMediaTmvDecoderFactory::CreateDecoder

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvDecoderFactory.h, строка 19 · prototype

```
TSharedPtr<ITmvMediaDecoder,ESPMode::ThreadSafe> FApvMediaTmvDecoderFactory::CreateDecoder(const FString & InCodecFormat,const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0471.md#sym-470870)

<a id="sym-470879"></a>

## UE::ApvMedia::Encoder::AlignWidthToMB

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.cpp, строка 18 · function

```
int32 UE::ApvMedia::Encoder::AlignWidthToMB(int32 InWidth)
```

AST · строки 18–21

```
20 Возвращает ((InWidth + (OAPV_MB_W - 1)) >> OAPV_LOG2_MB_W) << OAPV_LOG2_MB_W
```

<a id="sym-470880"></a>

## UE::ApvMedia::Encoder::AlignHeightToMB

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.cpp, строка 24 · function

```
int32 UE::ApvMedia::Encoder::AlignHeightToMB(int32 InHeight)
```

AST · строки 24–27

```
26 Возвращает ((InHeight + (OAPV_MB_H - 1)) >> OAPV_LOG2_MB_H) << OAPV_LOG2_MB_H
```

<a id="sym-470881"></a>

## UE::ApvMedia::Encoder::IsChromaPlane

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.cpp, строка 30 · function

```
bool UE::ApvMedia::Encoder::IsChromaPlane(int32 InPlaneIndex)
```

AST · строки 30–33

```
32 Возвращает InPlaneIndex > 0 && InPlaneIndex <= 2
```

<a id="sym-470882"></a>

## UE::ApvMedia::Encoder::GetPlaneWidth

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.cpp, строка 36 · function

```
int32 UE::ApvMedia::Encoder::GetPlaneWidth(int32 InPlaneIndex,EApvMediaChromaFormat InFormat,int32 InWidth,bool bInMBAligned)
```

AST · строки 36–40

```
38 Объявляет — const int32 PlaneWidth = IsChromaPlane(InPlaneIndex) ? InWidth / GetSubWidthC(InFormat) : InWidth;
39 Возвращает bInMBAligned ? AlignWidthToMB(PlaneWidth) : PlaneWidth
```

<a id="sym-470883"></a>

## UE::ApvMedia::Encoder::GetPlaneHeight

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.cpp, строка 43 · function

```
int32 UE::ApvMedia::Encoder::GetPlaneHeight(int32 InPlaneIndex,EApvMediaChromaFormat InFormat,int32 InHeight,bool bInMBAligned)
```

AST · строки 43–47

```
45 Объявляет — const int32 PlaneHeight = IsChromaPlane(InPlaneIndex) ? InHeight / GetSubHeightC(InFormat) : InHeight;
46 Возвращает bInMBAligned ? AlignHeightToMB(PlaneHeight) : PlaneHeight
```

<a id="sym-470884"></a>

## UE::ApvMedia::Encoder::IsMipSizeValid

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.cpp, строка 50 · function

```
bool UE::ApvMedia::Encoder::IsMipSizeValid(int32 InMipWidth,int32 InMipHeight,EApvMediaChromaFormat InFormat)
```

AST · строки 50–58

```
53 Если ((InFormat == EApvMediaChromaFormat::YCbCr422 || InFormat == EApvMediaChromaFormat::YCbCr422_P2) && InMipWidth & 0x1)
55   Возвращает false
57 Возвращает true
```

<a id="sym-470885"></a>

## FApvMediaTmvEncoder::FApvMediaTmvEncoder

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.cpp, строка 62 · function

```
FApvMediaTmvEncoder::FApvMediaTmvEncoder(const FApvMediaTmvEncoderOptions & InEncoderOptions)
```

AST · строки 62–66

```
63 Инициализирует — : EncoderOptions(InEncoderOptions)
64 Пустое тело функции.
```

<a id="sym-470886"></a>

## FApvMediaTmvEncoder::~FApvMediaTmvEncoder

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.cpp, строка 68 · prototype

```
FApvMediaTmvEncoder::~FApvMediaTmvEncoder()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-470887"></a>

## FApvMediaTmvEncoder::RequestMipInfos

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.cpp, строка 70 · function

```
ETmvMediaEncoderResult FApvMediaTmvEncoder::RequestMipInfos(const FTmvMediaFrameTimeInfo & InTimeInfo,const FTmvMediaEncoderMipInfo & InFrameInfo,TArray<FTmvMediaFrameMipInfo> & OutFrameMipInfo,FTmvMediaMessageContext * OutMessageContext)
```

AST · строки 70–151

```
76 Объявляет — using namespace UE::ApvMedia;
78 Если (InFrameInfo.Width <= 0 || InFrameInfo.Height <= 0)
80   Объявляет — FText Message = FText::Format( LOCTEXT("PrimaryFrameInvalidDim", "Primary Frame has invalid dimensions ({0} x {1})"), FText::AsNumber(InFrameInfo.Width), FText::AsNumber(InFrameInfo.Height));
83   Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("RequestMipInfos"), Message)
84   Возвращает ETmvMediaEncoderResult::Fail
87 Объявляет — const int32 MaxNumMips = FTmvMediaUtils::GetMaxMipCountFromDimensions(InFrameInfo.Width, InFrameInfo.Height);
88 Объявляет — const int32 NumMips = InFrameInfo.bEnableMips ? MaxNumMips : 1;
89 Вызывает OutFrameMipInfo.Reserve(NumMips)
91 Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
93   Объявляет — const int32 MipWidth = FMath::Max(1, InFrameInfo.Width >> MipIndex);
94   Объявляет — const int32 MipHeight = FMath::Max(1, InFrameInfo.Height >> MipIndex);
96   Если (!Encoder::IsMipSizeValid(MipWidth, MipHeight, EncoderOptions.GetChromaFormat()))
99     Если (MipIndex == 0)
101       Объявляет — FText Message = FText::Format( LOCTEXT("PrimaryFrameInvalidDimForFormat", "Primary Frame has invalid dimensions ({0} x {1}) for the selected chroma format ({2})"), FText::AsNumber(MipWidth), FText::AsNumber(MipHeight), UE::TmvMedia::Utils::StaticEnumToText(EncoderOptions.GetChromaFormat()));
104       Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("RequestMipInfos"), Message)
105       Возвращает ETmvMediaEncoderResult::Fail
107     Выходит из ближайшего цикла или switch — break;
110   Объявляет — const EApvMediaChromaFormat ChromaFormat = EncoderOptions.GetChromaFormat();
111   Объявляет — const uint8 BitDepth = EncoderOptions.GetBitDepth();
113   Объявляет — FTmvMediaFrameMipInfo MipInfo;
114   Записывает в MipInfo.MipLevel значение MipIndex
115   Записывает в MipInfo.Width значение MipWidth
116   Записывает в MipInfo.Height значение MipHeight
117   Записывает в MipInfo.NumComponents значение GetNumComponents(ChromaFormat)
118   Записывает в MipInfo.ColorModel значение ETmvMediaFrameColorModel::YUV
120   Записывает в MipInfo.ColorInfo.Encoding значение UE::Color::EEncoding::None
121   Записывает в MipInfo.ColorInfo.ColorSpace значение UE::Color::EColorSpace::None
122   Записывает в MipInfo.ColorInfo.YuvMatrix значение ETmvMediaFrameColorMatrix::Rec709
123   Записывает в MipInfo.ColorInfo.YuvMatrixRange значение ETmvMediaFrameColorMatrixRange::Full
125   Вызывает MipInfo.ColorInfo.ApplyOverrides(InFrameInfo.ColorInfo)
126   Записывает в MipInfo.TileWidth значение EncoderOptions.TileSize.X
127   Записывает в MipInfo.TileHeight значение EncoderOptions.TileSize.Y
128   Записывает в MipInfo.NumTiles значение 0
129   Записывает в MipInfo.Layout значение ETmvMediaFrameBufferLayout::ScanLine
130   Объявляет — const int32 NumPlanes = GetNumPlanes(ChromaFormat);
131   Вызывает MipInfo.Planes.Reserve(NumPlanes)
132   Объявляет — const int32 NumBytesPerComp = (BitDepth + 7)/8;
133   Цикл — for (int32 PlaneIndex = 0; PlaneIndex < NumPlanes; ++PlaneIndex)
135     Объявляет — FTmvMediaFramePlaneInfo PlaneInfo;
136     Записывает в PlaneInfo.NumComponents значение GetPlaneNumComponents(PlaneIndex, ChromaFormat)
137     Записывает в PlaneInfo.BitDepth значение BitDepth
138     Записывает в PlaneInfo.Width значение Encoder::GetPlaneWidth(PlaneIndex, ChromaFormat, MipWidth, /*bInMBAligned*/ false)
139     Записывает в PlaneInfo.Height значение Encoder::GetPlaneHeight(PlaneIndex, ChromaFormat, MipHeight, /*bInMBAligned*/ false)
140     Записывает в PlaneInfo.Stride значение Encoder::GetPlaneWidth(PlaneIndex, ChromaFormat, MipWidth, /*bInMBAligned*/ true) * PlaneInfo.NumComponents * NumBytesPerComp
141     Записывает в PlaneInfo.NumLines значение Encoder::GetPlaneHeight(PlaneIndex, ChromaFormat, MipHeight, /*bInMBAligned*/ true)
142     Записывает в PlaneInfo.WidthRatio значение PlaneInfo.Width != 0 ? MipWidth / PlaneInfo.Width : 1
143     Записывает в PlaneInfo.HeightRatio значение PlaneInfo.Height != 0 ? MipHeight / PlaneInfo.Height : 1
144     Записывает в PlaneInfo.Type значение ETmvMediaFrameComponentType::Int
145     Вызывает MipInfo.Planes.Add(PlaneInfo)
147   Вызывает OutFrameMipInfo.Add(MipInfo)
150 Возвращает ETmvMediaEncoderResult::Success
```

<a id="sym-470888"></a>

## FApvMediaTmvEncoder::Encode

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.cpp, строка 153 · function

```
ETmvMediaEncoderResult FApvMediaTmvEncoder::Encode(const FTmvMediaFrameTimeInfo & InTimeInfo,ITmvMediaEncoderAccessUnit & InAccessUnit,TArrayView<FTmvMediaEncoderMipRequest> InMipRequests,FTmvMediaMessageContext * OutMessageContext)
```

AST · строки 153–252

```
159 Если (InMipRequests.IsEmpty())
161   Возвращает ETmvMediaEncoderResult::Fail
164 Если (!EncoderContext)
166   Если (FTmvMediaFrameMipBufferHandle MipBuffer = InMipRequests.IsValidIndex(0) ? InMipRequests[0].MipBuffer : nullptr)
168     Объявляет — FTmvMediaEncoderMipInfo EncoderMipInfo;
169     Записывает в EncoderMipInfo.Width значение MipBuffer->GetMipInfoRef().Width
170     Записывает в EncoderMipInfo.Height значение MipBuffer->GetMipInfoRef().Height
171     Записывает в EncoderMipInfo.ColorInfo значение MipBuffer->GetMipInfoRef().ColorInfo
172     Записывает в EncoderMipInfo.bEnableMips значение InMipRequests.Num() > 1 ? true : false
173     Записывает в EncoderContext значение MakeUnique<UE::ApvMedia::FApvEncoderContext>(EncoderOptions, EncoderMipInfo, InTimeInfo, OutMessageContext)
175   Иначе
177     Объявляет — FText Message = LOCTEXT("MissingMipBufferIndex0", "Missing mip buffer for index 0");
178     Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("Encode"), Message)
179     Возвращает ETmvMediaEncoderResult::Fail
183 Если (!EncoderContext || !EncoderContext->IsValid())
185   Возвращает ETmvMediaEncoderResult::Fail
189 Объявляет — UE::ApvMedia::FApvFrames InputFrames;
190 Записывает в InputFrames.num_frms значение FMath::Min(InMipRequests.Num(), OAPV_MAX_NUM_FRAMES)
191 Цикл — for (int32 FrameIndex = 0; FrameIndex < InputFrames.num_frms; ++FrameIndex)
193   Объявляет — FTmvMediaFrameMipBufferHandle& MipBuffer = InMipRequests[FrameIndex].MipBuffer;
194   Если (!MipBuffer.IsValid())
196     Объявляет — FText Message = FText::Format(LOCTEXT("MissingMipBufferIndex", "Missing mip buffer for index {0}"), FText::AsNumber(FrameIndex));
197     Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("Encode"), Message)
198     Возвращает ETmvMediaEncoderResult::Fail
201   Записывает в InputFrames.frm[FrameIndex].imgb значение UE::ApvMedia::ApvSetupImageBuffer(MipBuffer->GetMipInfoRef(), *MipBuffer)
202   Если (InputFrames.frm[FrameIndex].imgb == nullptr)
204     Объявляет — FText Message = FText::Format(LOCTEXT("FailedAllocApvImageBuffer", "Failed to set up OpenAPV image buffer for index {0}"), FText::AsNumber(FrameIndex));
205     Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("Encode"), Message)
206     Возвращает ETmvMediaEncoderResult::Fail
209   Записывает в InputFrames.frm[FrameIndex].group_id значение 1 + FrameIndex
210   Записывает в InputFrames.frm[FrameIndex].pbu_type значение FrameIndex == 0 ? OAPV_PBU_TYPE_PRIMARY_FRAME : OAPV_PBU_TYPE_NON_PRIMARY_FRAME
214 Если (BitStreamBuffer.IsEmpty())
216   Вызывает BitStreamBuffer.SetNumUninitialized(GetDefault<UApvMediaSettings>()->MaxEncoderBitStreamBufferSize)
219 Объявляет — oapv_bitb_t BitStream;
220 Записывает в BitStream.addr значение BitStreamBuffer.GetData()
221 Записывает в BitStream.bsize значение BitStreamBuffer.Num()
224 Объявляет — UE::ApvMedia::FApvFrames DummyFrames;
226 Объявляет — oapve_stat_t EncodeStat;
227 Вызывает FMemory::Memset(&EncodeStat, 0, sizeof(oapve_stat_t))
229 Объявляет — int32 EncodeResult = oapve_encode(EncoderContext->eid, &InputFrames, EncoderContext->mid, &BitStream, &EncodeStat, &DummyFrames);
230 Если (OAPV_FAILED(EncodeResult))
232   Объявляет — FText Message = FText::Format( LOCTEXT("FailedEncodeFrame", "Failed to encode frame: Error {0} ({1})"), FText::FromString(UE::ApvMedia::GetApvErrorString(EncodeResult)), FText::AsNumber(EncodeResult));
235   Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("Encode"), Message)
236   Возвращает ETmvMediaEncoderResult::Fail
240 Если (EncodeStat.write < 0 || EncodeStat.write > BitStreamBuffer.Num())
242   Объявляет — FText Message = FText::Format( LOCTEXT("EncodedDataOverflow", "Encoded data size ({0}) overflows encoded buffer size ({1})"), FText::AsNumber(EncodeStat.write), FText::AsNumber(BitStreamBuffer.Num()));
245   Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogApvMedia, Error, TEXT("Encode"), Message)
246   Возвращает ETmvMediaEncoderResult::Fail
250 Вызывает InAccessUnit.Write(BitStreamBuffer.GetData(), EncodeStat.write)
251 Возвращает ETmvMediaEncoderResult::Success
```

<a id="sym-470889"></a>

## FApvMediaTmvEncoder::FApvMediaTmvEncoder

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.h, строка 19 · prototype

```
FApvMediaTmvEncoder::FApvMediaTmvEncoder(const FApvMediaTmvEncoderOptions & InEncoderOptions)
```

[Разбор связанной реализации](symbols-0471.md#sym-470885)

<a id="sym-470890"></a>

## FApvMediaTmvEncoder::RequestMipInfos

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.h, строка 23 · prototype

```
ETmvMediaEncoderResult FApvMediaTmvEncoder::RequestMipInfos(const FTmvMediaFrameTimeInfo & InTimeInfo,const FTmvMediaEncoderMipInfo & InFrameInfo,TArray<FTmvMediaFrameMipInfo> & OutFrameMipInfo,FTmvMediaMessageContext * OutMessageContext)
```

[Разбор связанной реализации](symbols-0471.md#sym-470887)

Комментарий исходника

```
~ Begin ITmvMediaEncoder
```

<a id="sym-470891"></a>

## FApvMediaTmvEncoder::Encode

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoder.h, строка 29 · prototype

```
ETmvMediaEncoderResult FApvMediaTmvEncoder::Encode(const FTmvMediaFrameTimeInfo & InTimeInfo,ITmvMediaEncoderAccessUnit & InAccessUnit,TArrayView<FTmvMediaEncoderMipRequest> InMipRequests,FTmvMediaMessageContext * OutMessageContext)
```

[Разбор связанной реализации](symbols-0471.md#sym-470888)

<a id="sym-470892"></a>

## FApvMediaTmvEncoderFactory::GetName

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.cpp, строка 15 · function

```
FName FApvMediaTmvEncoderFactory::GetName() const
```

AST · строки 15–18

```
17 Возвращает EncoderName
```

<a id="sym-470893"></a>

## FApvMediaTmvEncoderFactory::GetDisplayName

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.cpp, строка 20 · function

```
FText FApvMediaTmvEncoderFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FactoryDisplayName", "OpenApv". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("FactoryDisplayName", "OpenApv")
```

<a id="sym-470894"></a>

## FApvMediaTmvEncoderFactory::GetEncoderOptions

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.cpp, строка 25 · function

```
void FApvMediaTmvEncoderFactory::GetEncoderOptions(TInstancedStruct<FTmvMediaEncoderOptions> & OutOptions) const
```

AST · строки 25–28

```
27 Вызывает OutOptions.InitializeAs<FApvMediaTmvEncoderOptions>()
```

<a id="sym-470895"></a>

## FApvMediaTmvEncoderFactory::CreateEncoder

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.cpp, строка 30 · function

```
TSharedPtr<ITmvMediaEncoder,ESPMode::ThreadSafe> FApvMediaTmvEncoderFactory::CreateEncoder(const FString & InCodecFormat,const TInstancedStruct<FTmvMediaEncoderOptions> & InOptions)
```

AST · строки 30–40

```
32 Если (const FApvMediaTmvEncoderOptions* ApvEncoderOptions = InOptions.GetPtr<FApvMediaTmvEncoderOptions>())
34   Возвращает MakeShared<FApvMediaTmvEncoder, ESPMode::ThreadSafe>(*ApvEncoderOptions)
37 Вызывает UE_LOGF(LogApvMedia, Error, "Unexpected encoder options (%ls).", InOptions.GetScriptStruct() ? *InOptions.GetScriptStruct()->GetName() : TEXT("<null>"))
39 Возвращает nullptr
```

<a id="sym-470896"></a>

## FApvMediaTmvEncoderOptions::GetEncoderName

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.cpp, строка 42 · function

```
FName FApvMediaTmvEncoderOptions::GetEncoderName() const
```

AST · строки 42–45

```
44 Возвращает FApvMediaTmvEncoderFactory::EncoderName
```

<a id="sym-470897"></a>

## FApvMediaTmvEncoderOptions::GetCodecFourCC

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.cpp, строка 47 · function

```
uint32 FApvMediaTmvEncoderOptions::GetCodecFourCC() const
```

Возвращает результат UE::TmvMedia::Utils::MakeFourCC с аргументами 'a', 'p', 'v', '1'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–51

```
50 Возвращает UE::TmvMedia::Utils::MakeFourCC('a', 'p', 'v', '1')
```

<a id="sym-470898"></a>

## FApvMediaTmvEncoderFactory::~FApvMediaTmvEncoderFactory

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.h, строка 11 · prototype

```
FApvMediaTmvEncoderFactory::~FApvMediaTmvEncoderFactory()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-470899"></a>

## FApvMediaTmvEncoderFactory::GetName

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.h, строка 14 · prototype

```
FName FApvMediaTmvEncoderFactory::GetName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470892)

Комментарий исходника

```
~ Begin ITmvMediaEncoderFactory
```

<a id="sym-470900"></a>

## FApvMediaTmvEncoderFactory::GetDisplayName

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.h, строка 15 · prototype

```
FText FApvMediaTmvEncoderFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0471.md#sym-470893)

<a id="sym-470901"></a>

## FApvMediaTmvEncoderFactory::SupportsMemoryAccessUnit

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.h, строка 16 · function

```
bool FApvMediaTmvEncoderFactory::SupportsMemoryAccessUnit() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-470902"></a>

## FApvMediaTmvEncoderFactory::GetEncoderOptions

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.h, строка 17 · prototype

```
void FApvMediaTmvEncoderFactory::GetEncoderOptions(TInstancedStruct<FTmvMediaEncoderOptions> & OutOptions) const
```

[Разбор связанной реализации](symbols-0471.md#sym-470894)

<a id="sym-470903"></a>

## FApvMediaTmvEncoderFactory::CreateEncoder

Plugins/Media/TmvMedia/Source/ApvMedia/Private/ApvMediaTmvEncoderFactory.h, строка 18 · prototype

```
TSharedPtr<ITmvMediaEncoder,ESPMode::ThreadSafe> FApvMediaTmvEncoderFactory::CreateEncoder(const FString & InCodecFormat,const TInstancedStruct<FTmvMediaEncoderOptions> & InOptions)
```

[Разбор связанной реализации](symbols-0471.md#sym-470895)

<a id="sym-470904"></a>

## FTmvSparseOutputManager::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 75 · prototype

```
FTmvSparseOutputManager & FTmvSparseOutputManager::Get()
```

[Разбор связанной реализации](symbols-0472.md#sym-471183)

Комментарий исходника

```
Process-wide singleton. Lazily constructs on first access.
```

<a id="sym-470905"></a>

## FTmvSparseOutputManager::IsEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 78 · function

```
bool FTmvSparseOutputManager::IsEnabled() const
```

Возвращает результат Backend.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает Backend.IsValid()
```

<a id="sym-470906"></a>

## FTmvSparseOutputManager::RegisterOutput

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 86 · prototype

```
bool FTmvSparseOutputManager::RegisterOutput(FRHITexture * Texture,const FTmvSparseOutputLayout & Layout)
```

[Разбор связанной реализации](symbols-0472.md#sym-471190)

Комментарий исходника

```
Per-resource setup. Forwards to the backend for tile-count query and
always-resident pre-commit; tracks the texture in the LRU and the
total-committed-bytes accounting. Returns false on any backend failure;
caller should treat the texture as non-sparse in that case.
```

<a id="sym-470907"></a>

## FTmvSparseOutputManager::UnregisterOutput

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 89 · prototype

```
void FTmvSparseOutputManager::UnregisterOutput(FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-0472.md#sym-471191)

Комментарий исходника

```
Per-resource teardown. Forwards to the backend, drops LRU entry.
```

<a id="sym-470908"></a>

## FTmvSparseOutputManager::RequestFloor

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 103 · prototype

```
void FTmvSparseOutputManager::RequestFloor(const FTmvSparseOutputFrameRequest & Request)
```

[Разбор связанной реализации](symbols-0472.md#sym-471192)

Комментарий исходника

```
Converter entry point. Eager-commits sparse mips at or above TargetFloor;
publishes the new resident_floor so the swizzler skips write passes for
non-resident mips (read-side safety comes from the Tier-2 reserved-resource
read-zero guarantee - see the class header).

If a commit steals from another texture (oldest-LRU chunk past
hysteresis), the manager raises that texture's ResidentFloor in the
same call. Pool growth is gated by the configured budget; if the cap
is hit, the backend force-steals the oldest chunk regardless of
hysteresis. No timer ever decommits.
```

<a id="sym-470909"></a>

## FTmvSparseOutputManager::RequestFullResidency

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 111 · prototype

```
void FTmvSparseOutputManager::RequestFullResidency(FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-0472.md#sym-471193)

Комментарий исходника

```
Pin all sparse mips committed for a specific texture, ignoring the
camera-derived floor for the duration of a render pass. Used by MRQ /
capture passes that sample mip 0 outside the player camera prediction.
Released by the matching ReleaseFullResidency call.
```

<a id="sym-470910"></a>

## FTmvSparseOutputManager::ReleaseFullResidency

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 112 · prototype

```
void FTmvSparseOutputManager::ReleaseFullResidency(FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-0472.md#sym-471194)

<a id="sym-470911"></a>

## FTmvSparseOutputManager::GetResidentFloor

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 121 · prototype

```
int32 FTmvSparseOutputManager::GetResidentFloor(FRHITexture * Texture) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471195)

Комментарий исходника

```
Smallest mip index currently backed by physical memory for this texture.
The swizzler uses this to skip below-floor write passes; a read-side
MostDetailedMip clamp on the sampling SRV is optional (see the class
header - Tier-2 read-zero makes below-floor sampling safe). Takes the
manager lock for the duration of the read.
```

<a id="sym-470912"></a>

## FTmvSparseOutputManager::Dump

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 124 · prototype

```
void FTmvSparseOutputManager::Dump(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471196)

Комментарий исходника

```
Backend for tmvmedia.dumpmipbuffers - emits per-texture, per-mip committed-byte rows.
```

<a id="sym-470913"></a>

## FTmvSparseOutputManager::FTmvSparseOutputManager

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 127 · prototype

```
FTmvSparseOutputManager::FTmvSparseOutputManager()
```

[Разбор связанной реализации](symbols-0472.md#sym-471184)

<a id="sym-470914"></a>

## FTmvSparseOutputManager::~FTmvSparseOutputManager

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 128 · prototype

```
FTmvSparseOutputManager::~FTmvSparseOutputManager()
```

[Разбор связанной реализации](symbols-0472.md#sym-471187)

<a id="sym-470915"></a>

## FTmvSparseOutputManager::FTmvSparseOutputManager

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 130 · prototype

```
FTmvSparseOutputManager::FTmvSparseOutputManager(const FTmvSparseOutputManager &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-470916"></a>

## FTmvSparseOutputManager::operator =

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 131 · prototype

```
FTmvSparseOutputManager & FTmvSparseOutputManager::operator =(const FTmvSparseOutputManager &)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-470917"></a>

## FTmvSparseOutputManager::DrainAll_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 142 · prototype

```
void FTmvSparseOutputManager::DrainAll_NoLock()
```

[Разбор связанной реализации](symbols-0472.md#sym-471189)

<a id="sym-470918"></a>

## FTmvSparseOutputManager::HandleMediaTextureReleased

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/SparseOutputMip/TmvSparseOutputManager.h, строка 144 · prototype

```
void FTmvSparseOutputManager::HandleMediaTextureReleased(FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-0472.md#sym-471188)

<a id="sym-470919"></a>

## FTmvMediaFrameMipBuffer::FTmvMediaFrameMipBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 31 · prototype

```
FTmvMediaFrameMipBuffer::FTmvMediaFrameMipBuffer()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-470920"></a>

## FTmvMediaFrameMipBuffer::~FTmvMediaFrameMipBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 34 · prototype

```
FTmvMediaFrameMipBuffer::~FTmvMediaFrameMipBuffer()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-470921"></a>

## FTmvMediaFrameMipBuffer::GetAllocatedBufferSize

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 37 · function

```
SIZE_T FTmvMediaFrameMipBuffer::GetAllocatedBufferSize() const
```

AST · строки 37–40

```
39 Возвращает AllocatedBufferSize
```

<a id="sym-470922"></a>

## FTmvMediaFrameMipBuffer::GetMipInfoRef

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 43 · function

```
const FTmvMediaFrameMipInfo & FTmvMediaFrameMipBuffer::GetMipInfoRef() const
```

Границы Ctags · строки 43–46

```
45 Возвращает MipInfo
```

<a id="sym-470923"></a>

## FTmvMediaFrameMipBuffer::RequestAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 56 · prototype

```
bool FTmvMediaFrameMipBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470924"></a>

## FTmvMediaFrameMipBuffer::WaitAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 62 · prototype

```
void FTmvMediaFrameMipBuffer::WaitAllocation()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470925"></a>

## FTmvMediaFrameMipBuffer::TryUpdateMipInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 73 · prototype

```
bool FTmvMediaFrameMipBuffer::TryUpdateMipInfo(const FTmvMediaFrameMipInfo & InMipInfo)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470926"></a>

## FTmvMediaFrameMipBuffer::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 76 · prototype

```
void * FTmvMediaFrameMipBuffer::GetMappedBuffer()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470927"></a>

## FTmvMediaFrameMipBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 84 · prototype

```
void * FTmvMediaFrameMipBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470928"></a>

## FTmvMediaFrameMipBuffer::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 92 · prototype

```
FShaderResourceViewRHIRef FTmvMediaFrameMipBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470929"></a>

## FTmvMediaFrameMipBuffer::CopyTileRegions

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 107 · prototype

```
void FTmvMediaFrameMipBuffer::CopyTileRegions(int32 InFrameId,const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions,TConstArrayView<FTmvMediaShaderTileDesc> InTileInfos)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470930"></a>

## FTmvMediaFrameMipBuffer::CaptureWriteState

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 121 · function

```
void FTmvMediaFrameMipBuffer::CaptureWriteState()
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-470931"></a>

## FTmvMediaFrameMipBuffer::IsValidForRendering

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 124 · prototype

```
bool FTmvMediaFrameMipBuffer::IsValidForRendering() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-470932"></a>

## FTmvMediaFrameMipBuffer::IsStructuredBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 127 · function

```
bool FTmvMediaFrameMipBuffer::IsStructuredBuffer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–130

```
129 Возвращает false
```

<a id="sym-470933"></a>

## FTmvMediaFrameMipBuffer::EnsureCapacityFor

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 144 · function

```
bool FTmvMediaFrameMipBuffer::EnsureCapacityFor(int32 InMinCapacity)
```

Результат определяет оператор <= для левого операнда InMinCapacity и правого операнда 0.

AST · строки 144–149

```
148 Возвращает InMinCapacity <= 0
```

<a id="sym-470934"></a>

## FTmvMediaFrameMipBuffer::GetResidency

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 159 · function

```
FTmvMediaTileResidency * FTmvMediaFrameMipBuffer::GetResidency()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 159–159

```
159 Возвращает nullptr
```

<a id="sym-470935"></a>

## FTmvMediaFrameMipBuffer::GetResidency

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 160 · function

```
const FTmvMediaTileResidency * FTmvMediaFrameMipBuffer::GetResidency() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 160–160

```
160 Возвращает nullptr
```

<a id="sym-470936"></a>

## FTmvMediaFrameMipBuffer::IsAllocatedVirtualized

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 174 · prototype

```
UE_API bool FTmvMediaFrameMipBuffer::IsAllocatedVirtualized() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471198)

Комментарий исходника

```
True when this buffer was allocated with a virtualized (budgeted) residency.
This is the latched allocation-time decision: RequestAllocation initializes
the residency to a positive capacity (or shared-pool mode) only for
virtualized mips, and TryUpdateMipInfo keeps it in sync on pool reuse.

Consumers downstream of allocation (the reader's slot assignment and the
post-decode descriptor rebuild) MUST read this rather than
FTmvMediaFrameMipInfo::IsVirtualized(), which re-reads the live CVars on
every call - a mid-clip toggle would otherwise make those consumers
disagree with how the buffer was actually sized.
```

<a id="sym-470937"></a>

## FTmvMediaFrameMipBuffer::ResetUploadTracking

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 189 · function

```
void FTmvMediaFrameMipBuffer::ResetUploadTracking()
```

AST · строки 189–197

```
191 Записывает в UploadEnqueuedSeq значение 0
192 Записывает в UploadRecordedSeq значение 0
194 Вызывает PendingDecodeTileCoords.Reset()
195 Вызывает PendingDecodeTileDstSlots.Reset()
196 Записывает в PendingDecodeOverflowCount значение 0
```

<a id="sym-470938"></a>

## FTmvMediaFrameMipBuffer::BeginUpload

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 203 · function

```
uint64 FTmvMediaFrameMipBuffer::BeginUpload()
```

AST · строки 203–206

```
205 Возвращает ++UploadEnqueuedSeq
```

<a id="sym-470939"></a>

## FTmvMediaFrameMipBuffer::RecordUploadExecuted

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 209 · function

```
void FTmvMediaFrameMipBuffer::RecordUploadExecuted(uint64 InSeq)
```

AST · строки 209–217

```
213 Если (InSeq > UploadRecordedSeq)
215   Записывает в UploadRecordedSeq значение InSeq
```

<a id="sym-470940"></a>

## FTmvMediaFrameMipBuffer::IsUploadPending

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 227 · function

```
bool FTmvMediaFrameMipBuffer::IsUploadPending() const
```

Результат определяет оператор < для левого операнда UploadRecordedSeq и правого операнда UploadEnqueuedSeq.

AST · строки 227–230

```
229 Возвращает UploadRecordedSeq < UploadEnqueuedSeq
```

<a id="sym-470941"></a>

## FTmvMediaFrameMipBuffer::SetPendingDecodeRouting

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 241 · function

```
void FTmvMediaFrameMipBuffer::SetPendingDecodeRouting(TArray<FIntPoint> && InTileCoords,TArray<int32> && InTileDstSlots)
```

AST · строки 241–245

```
243 Записывает в PendingDecodeTileCoords значение MoveTemp(InTileCoords)
244 Записывает в PendingDecodeTileDstSlots значение MoveTemp(InTileDstSlots)
```

<a id="sym-470942"></a>

## FTmvMediaFrameMipBuffer::GetPendingDecodeTileCoords

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 248 · function

```
const TArray<FIntPoint> & FTmvMediaFrameMipBuffer::GetPendingDecodeTileCoords() const
```

Границы Ctags · строки 248–248

```
248 Возвращает PendingDecodeTileCoords
```

<a id="sym-470943"></a>

## FTmvMediaFrameMipBuffer::GetPendingDecodeTileDstSlots

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 249 · function

```
const TArray<int32> & FTmvMediaFrameMipBuffer::GetPendingDecodeTileDstSlots() const
```

Границы Ctags · строки 249–249

```
249 Возвращает PendingDecodeTileDstSlots
```

<a id="sym-470944"></a>

## FTmvMediaFrameMipBuffer::SetPendingDecodeOverflowCount

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 252 · function

```
void FTmvMediaFrameMipBuffer::SetPendingDecodeOverflowCount(int32 InCount)
```

Выполняет присваивание PendingDecodeOverflowCount из InCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–252

```
252 Записывает в PendingDecodeOverflowCount значение InCount
```

<a id="sym-470945"></a>

## FTmvMediaFrameMipBuffer::GetPendingDecodeOverflowCount

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipBuffer.h, строка 253 · function

```
int32 FTmvMediaFrameMipBuffer::GetPendingDecodeOverflowCount() const
```

AST · строки 253–253

```
253 Возвращает PendingDecodeOverflowCount
```

<a id="sym-470946"></a>

## FTmvMediaFrameMipImageBuffer::FTmvMediaFrameMipImageBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 22 · prototype

```
UE_API FTmvMediaFrameMipImageBuffer::FTmvMediaFrameMipImageBuffer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471223)

Комментарий исходника

```
Constructor
```

<a id="sym-470947"></a>

## FTmvMediaFrameMipImageBuffer::FTmvMediaFrameMipImageBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 25 · prototype

```
UE_API FTmvMediaFrameMipImageBuffer::FTmvMediaFrameMipImageBuffer(const TSharedPtr<FImage> & InImage,int32 InMipLevel)
```

[Разбор связанной реализации](symbols-0472.md#sym-471224)

Комментарий исходника

```
Construct from an existing image, using the image as backing buffer.
```

<a id="sym-470948"></a>

## FTmvMediaFrameMipImageBuffer::~FTmvMediaFrameMipImageBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 28 · prototype

```
UE_API FTmvMediaFrameMipImageBuffer::~FTmvMediaFrameMipImageBuffer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471225)

Комментарий исходника

```
Destructor to clean up render resources
```

<a id="sym-470949"></a>

## FTmvMediaFrameMipImageBuffer::RequestAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 31 · prototype

```
UE_API bool FTmvMediaFrameMipImageBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471226)

Комментарий исходника

```
~ Begin FTmvMediaFrameMipBuffer
```

<a id="sym-470950"></a>

## FTmvMediaFrameMipImageBuffer::WaitAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 32 · function

```
void FTmvMediaFrameMipImageBuffer::WaitAllocation()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-470951"></a>

## FTmvMediaFrameMipImageBuffer::TryUpdateMipInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 33 · function

```
bool FTmvMediaFrameMipImageBuffer::TryUpdateMipInfo(const FTmvMediaFrameMipInfo & InMipInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-470952"></a>

## FTmvMediaFrameMipImageBuffer::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 34 · prototype

```
UE_API void * FTmvMediaFrameMipImageBuffer::GetMappedBuffer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471227)

<a id="sym-470953"></a>

## FTmvMediaFrameMipImageBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 35 · prototype

```
UE_API void * FTmvMediaFrameMipImageBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

[Разбор связанной реализации](symbols-0472.md#sym-471228)

<a id="sym-470954"></a>

## FTmvMediaFrameMipImageBuffer::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 36 · prototype

```
UE_API FShaderResourceViewRHIRef FTmvMediaFrameMipImageBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471229)

<a id="sym-470955"></a>

## FTmvMediaFrameMipImageBuffer::CopyTileRegions

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 37 · function

```
void FTmvMediaFrameMipImageBuffer::CopyTileRegions(int32 InFrameId,const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions,TConstArrayView<FTmvMediaShaderTileDesc> InTileInfos)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-470956"></a>

## FTmvMediaFrameMipImageBuffer::IsValidForRendering

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaFrameMipImageBuffer.h, строка 38 · function

```
bool FTmvMediaFrameMipImageBuffer::IsValidForRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-470957"></a>

## FTmvMediaTextureSampleConverter::FTmvMediaTextureSampleConverter

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTextureSampleConverter.h, строка 74 · prototype

```
UE_API FTmvMediaTextureSampleConverter::FTmvMediaTextureSampleConverter()
```

[Разбор связанной реализации](symbols-0472.md#sym-471321)

<a id="sym-470958"></a>

## FTmvMediaTextureSampleConverter::~FTmvMediaTextureSampleConverter

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTextureSampleConverter.h, строка 75 · prototype

```
UE_API FTmvMediaTextureSampleConverter::~FTmvMediaTextureSampleConverter()
```

[Разбор связанной реализации](symbols-0472.md#sym-471322)

<a id="sym-470959"></a>

## FTmvMediaTextureSampleConverter::Convert

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTextureSampleConverter.h, строка 78 · prototype

```
UE_API bool FTmvMediaTextureSampleConverter::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

[Разбор связанной реализации](symbols-0472.md#sym-471323)

Комментарий исходника

```
~ Begin IMediaTextureSampleConverter
```

<a id="sym-470960"></a>

## FTmvMediaTextureSampleConverter::HasMipLevelBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTextureSampleConverter.h, строка 82 · prototype

```
UE_API bool FTmvMediaTextureSampleConverter::HasMipLevelBuffer(int32 RequestedMipLevel) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471324)

Комментарий исходника

```
Returns true if the given mip level already has a cached mip buffer in the converter.
```

<a id="sym-470961"></a>

## FTmvMediaTextureSampleConverter::GetOrCreateMipLevelBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTextureSampleConverter.h, строка 85 · prototype

```
UE_API FTmvMediaFrameMipBufferHandle FTmvMediaTextureSampleConverter::GetOrCreateMipLevelBuffer(int32 RequestedMipLevel,TFunction<FTmvMediaFrameMipBufferHandle ()> AllocatorFunc)
```

[Разбор связанной реализации](symbols-0472.md#sym-471326)

Комментарий исходника

```
A Mip Buffer for the given mip level will either be acquired from the internal cache if available or created using the provided function if not.
```

<a id="sym-470962"></a>

## FTmvMediaTextureSampleConverter::ClearInactiveOwnerVisibility

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTextureSampleConverter.h, строка 100 · prototype

```
UE_API void FTmvMediaTextureSampleConverter::ClearInactiveOwnerVisibility(const TSet<int32> & InActiveMipLevels)
```

[Разбор связанной реализации](symbols-0472.md#sym-471325)

Комментарий исходника

```
Publish empty owner-visibility on the shared tile pool for every
cached mip buffer not in the active set this frame. Without this,
a mip the plate stopped using (e.g. mip 1+2 when it zooms out to
mip 4+5) keeps its old `VisibleTiles` snapshot in that pool - those
slots stay non-evictable, other plates can't reuse them, and the
pool grows past the actual concurrent demand. This is the root of
the "we're allocating much more than visible tiles need" behavior.

Call this in the reader, just before iterating MipTilesCopy. The
iteration will re-set the visibility for active mips; this clears
stale visibility for the rest in one pass.
```

<a id="sym-470963"></a>

## FTmvMediaTextureSampleConverter::GetParams_ThreadSafe

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTextureSampleConverter.h, строка 103 · function

```
FTmvMediaTextureSampleConverterParameters FTmvMediaTextureSampleConverter::GetParams_ThreadSafe()
```

AST · строки 103–107

```
105 Объявляет — FScopeLock ScopeLock(&ParamsCriticalSection);
106 Возвращает ConverterParams
```

<a id="sym-470964"></a>

## FTmvMediaTextureSampleConverter::SetParams_ThreadSafe

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTextureSampleConverter.h, строка 110 · function

```
void FTmvMediaTextureSampleConverter::SetParams_ThreadSafe(const FTmvMediaTextureSampleConverterParameters & InParams)
```

AST · строки 110–114

```
112 Объявляет — FScopeLock ScopeLock(&ParamsCriticalSection);
113 Записывает в ConverterParams значение InParams
```

<a id="sym-470965"></a>

## FTmvMediaTileResidency::InvalidTile

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTileResidency.h, строка 30 · function

```
FIntPoint FTmvMediaTileResidency::InvalidTile()
```

Возвращает результат FIntPoint с аргументами INT32_MIN, INT32_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FIntPoint(INT32_MIN, INT32_MIN)
```

<a id="sym-470966"></a>

## FTmvMediaTileResidency::IsShared

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTileResidency.h, строка 52 · function

```
bool FTmvMediaTileResidency::IsShared() const
```

Возвращает результат SharedPool.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает SharedPool.IsValid()
```

<a id="sym-470967"></a>

## FTmvMediaTileResidency::Initialize

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTileResidency.h, строка 55 · function

```
void FTmvMediaTileResidency::Initialize(int32 InCapacity)
```

AST · строки 55–65

```
57 Вызывает SharedPool.Reset()
58 Записывает в SharedOwner значение FTmvSharedTilePool::FOwnerHandle{}
59 Записывает в Capacity значение FMath::Max(0, InCapacity)
60 Вызывает SlotToTile.Reset()
61 Вызывает SlotToTile.Init(InvalidTile(), Capacity)
62 Вызывает TileToSlot.Reset()
63 Вызывает LruOrder.Reset()
64 Вызывает LruOrder.Reserve(Capacity)
```

<a id="sym-470968"></a>

## FTmvMediaTileResidency::InitializeShared

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTileResidency.h, строка 68 · function

```
void FTmvMediaTileResidency::InitializeShared(const TSharedPtr<FTmvSharedTilePool,ESPMode::ThreadSafe> & InPool,FTmvSharedTilePool::FOwnerHandle InOwner)
```

AST · строки 68–76

```
70 Записывает в SharedPool значение InPool
71 Записывает в SharedOwner значение InOwner
72 Вызывает SlotToTile.Reset()
73 Вызывает LruOrder.Reset()
74 Вызывает TileToSlot.Reset()
75 Записывает в Capacity значение SharedPool.IsValid() ? SharedPool->GetCapacity() : 0
```

<a id="sym-470969"></a>

## FTmvMediaTileResidency::Reset

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTileResidency.h, строка 79 · function

```
void FTmvMediaTileResidency::Reset()
```

AST · строки 79–93

```
81 Если (IsShared())
84   Вызывает TileToSlot.Reset()
85   Завершает вызов без значения
87 Перебор — for (FIntPoint& Slot : SlotToTile)
89   Записывает в Slot значение InvalidTile()
91 Вызывает TileToSlot.Reset()
92 Вызывает LruOrder.Reset()
```

<a id="sym-470970"></a>

## FTmvMediaTileResidency::GetSlot

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTileResidency.h, строка 95 · function

```
int32 FTmvMediaTileResidency::GetSlot(FIntPoint InTile) const
```

AST · строки 95–106

```
97 Если (IsShared())
99   Возвращает SharedPool->GetSlot(SharedOwner, InTile)
101 Если (const int32* Found = TileToSlot.Find(InTile))
103   Возвращает *Found
105 Возвращает INDEX_NONE
```

<a id="sym-470971"></a>

## FTmvMediaTileResidency::IsResident

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTileResidency.h, строка 108 · function

```
bool FTmvMediaTileResidency::IsResident(FIntPoint InTile) const
```

AST · строки 108–115

```
110 Если (IsShared())
112   Возвращает SharedPool->GetSlot(SharedOwner, InTile) != INDEX_NONE
114 Возвращает TileToSlot.Contains(InTile)
```

<a id="sym-470972"></a>

## FTmvMediaTileResidency::AllocateSlot

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvMediaTileResidency.h, строка 117 · function

```
int32 FTmvMediaTileResidency::AllocateSlot(FIntPoint InTile,const TSet<FIntPoint> & InVisibleSet)
```

AST · строки 117–166

```
119 Если (IsShared())
121   Объявляет — const int32 Slot = SharedPool->AllocateSlot(SharedOwner, InTile);
122   Если (Slot != INDEX_NONE)
124     Вызывает TileToSlot.Add(InTile, Slot)
126   Возвращает Slot
129 Если (Capacity <= 0)
131   Возвращает INDEX_NONE
133 Если (const int32* Existing = TileToSlot.Find(InTile))
135   Объявляет — const int32 Slot = *Existing;
136   Вызывает LruOrder.RemoveSingle(Slot)
137   Вызывает LruOrder.Add(Slot)
138   Возвращает Slot
141 Если (LruOrder.Num() < Capacity)
143   Объявляет — const int32 Slot = LruOrder.Num();
144   Записывает в SlotToTile[Slot] значение InTile
145   Вызывает TileToSlot.Add(InTile, Slot)
146   Вызывает LruOrder.Add(Slot)
147   Возвращает Slot
150 Цикл — for (int32 i = 0; i < LruOrder.Num(); ++i)
152   Объявляет — const int32 CandidateSlot = LruOrder[i];
153   Объявляет — const FIntPoint CandidateTile = SlotToTile[CandidateSlot];
154   Если (CandidateTile == InvalidTile() || !InVisibleSet.Contains(CandidateTile))
156     Вызывает TileToSlot.Remove(CandidateTile)
157     Вызывает LruOrder.RemoveAt(i)
158     Записывает в SlotToTile[CandidateSlot] значение InTile
159     Вызывает TileToSlot.Add(InTile, CandidateSlot)
160     Вызывает LruOrder.Add(CandidateSlot)
161     Возвращает CandidateSlot
165 Возвращает INDEX_NONE
```

<a id="sym-470973"></a>

## FTmvSharedTilePool::FKey::operator ==

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 74 · function

```
bool FTmvSharedTilePool::FKey::operator ==(const FKey & Other) const
```

AST · строки 74–78

```
76 Возвращает PerTileBytes == Other.PerTileBytes && NumPlanes == Other.NumPlanes
```

<a id="sym-470974"></a>

## FTmvSharedTilePool::GetTypeHash

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 80 · function

```
uint32 FTmvSharedTilePool::GetTypeHash(const FKey & K)
```

AST · строки 80–83

```
82 Возвращает HashCombine(GetTypeHash(K.PerTileBytes), GetTypeHash(K.NumPlanes))
```

<a id="sym-470975"></a>

## FTmvSharedTilePool::FOwnerHandle::IsValid

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 90 · function

```
bool FTmvSharedTilePool::FOwnerHandle::IsValid() const
```

Результат определяет оператор != для левого операнда OwnerId и правого операнда INDEX_NONE.

AST · строки 90–90

```
90 Возвращает OwnerId != INDEX_NONE
```

<a id="sym-470976"></a>

## FTmvSharedTilePool::MakeKey

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 93 · prototype

```
UE_API FKey FTmvSharedTilePool::MakeKey(const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471327)

<a id="sym-470977"></a>

## FTmvSharedTilePool::FTmvSharedTilePool

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 95 · prototype

```
UE_API FTmvSharedTilePool::FTmvSharedTilePool(const FKey & InKey,int32 InInitialCapacity)
```

[Разбор связанной реализации](symbols-0472.md#sym-471329)

<a id="sym-470978"></a>

## FTmvSharedTilePool::~FTmvSharedTilePool

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 96 · prototype

```
UE_API FTmvSharedTilePool::~FTmvSharedTilePool()
```

[Разбор связанной реализации](symbols-0472.md#sym-471330)

<a id="sym-470979"></a>

## FTmvSharedTilePool::RegisterOwner

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 98 · prototype

```
UE_API FOwnerHandle FTmvSharedTilePool::RegisterOwner()
```

[Разбор связанной реализации](symbols-0472.md#sym-471342)

<a id="sym-470980"></a>

## FTmvSharedTilePool::UnregisterOwner

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 99 · prototype

```
UE_API void FTmvSharedTilePool::UnregisterOwner(FOwnerHandle InHandle)
```

[Разбор связанной реализации](symbols-0472.md#sym-471343)

<a id="sym-470981"></a>

## FTmvSharedTilePool::GetOwnerCount

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 102 · prototype

```
UE_API int32 FTmvSharedTilePool::GetOwnerCount() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471344)

Комментарий исходника

```
Number of currently-registered owners. Zero means the pool is unused.
```

<a id="sym-470982"></a>

## FTmvSharedTilePool::GetSlot

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 105 · prototype

```
UE_API int32 FTmvSharedTilePool::GetSlot(FOwnerHandle InOwner,FIntPoint InTile) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471345)

Комментарий исходника

```
Returns slot index for the given owner+tile, or INDEX_NONE if not resident.
```

<a id="sym-470983"></a>

## FTmvSharedTilePool::AllocateSlot

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 112 · prototype

```
UE_API int32 FTmvSharedTilePool::AllocateSlot(FOwnerHandle InOwner,FIntPoint InTile)
```

[Разбор связанной реализации](symbols-0472.md#sym-471346)

Комментарий исходника

```
Allocates a slot for the given owner+tile. Returns the slot index, or
INDEX_NONE if the pool is full of currently-visible tiles across all
owners (caller should grow or fall back to shader discard).
```

<a id="sym-470984"></a>

## FTmvSharedTilePool::SetOwnerVisibility

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 115 · prototype

```
UE_API void FTmvSharedTilePool::SetOwnerVisibility(FOwnerHandle InOwner,const TSet<FIntPoint> & InVisible)
```

[Разбор связанной реализации](symbols-0472.md#sym-471347)

Комментарий исходника

```
Publishes the owner's currently-visible tile set; used by eviction.
```

<a id="sym-470985"></a>

## FTmvSharedTilePool::EnsureCapacityFor

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 124 · prototype

```
UE_API bool FTmvSharedTilePool::EnsureCapacityFor(int32 InMinCapacity)
```

[Разбор связанной реализации](symbols-0472.md#sym-471349)

Комментарий исходника

```
Request the GPU buffer grow so total slot count >= InMinCapacity.
Non-blocking: enqueues the grow render command and returns immediately.
If another grow is already in flight, this is a no-op (the next call
after grow completes will see the larger pool).
Returns true if grow was initiated or already sufficient.
```

<a id="sym-470986"></a>

## FTmvSharedTilePool::IsReady

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 131 · function

```
bool FTmvSharedTilePool::IsReady() const
```

Возвращает результат bGpuReady.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает bGpuReady.load(std::memory_order_relaxed)
```

<a id="sym-470987"></a>

## FTmvSharedTilePool::WaitForReady

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 143 · prototype

```
UE_API void FTmvSharedTilePool::WaitForReady()
```

[Разбор связанной реализации](symbols-0472.md#sym-471339)

Комментарий исходника

```
Block the calling thread until the initial GPU allocation completes
(bGpuReady transitions to true). No-op if already ready. Used by the
shared-mode FTmvMediaFrameMipStructuredBuffer::WaitAllocation so the
decoder doesn't try to write through a still-null mapped pointer in
the window between RequestAllocation and the render thread completing
the async alloc - that race was producing 10s blocking-media timeouts
(ImgMedia.BlockingFetch deadline) and stale slot reads ("green frames")
during multi-plate ramp-up.
```

<a id="sym-470988"></a>

## FTmvSharedTilePool::WaitForGrowComplete

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 157 · prototype

```
UE_API void FTmvSharedTilePool::WaitForGrowComplete()
```

[Разбор связанной реализации](symbols-0472.md#sym-471338)

Комментарий исходника

```
Block the calling (worker / decode) thread until any in-flight grow
completes - i.e. until bGrowing transitions back to false. No-op if
no grow is pending. Used by the reader's slot-allocation path to make
AllocateSlot effectively non-failing under blocking-media mode: when
AllocateSlot returns INDEX_NONE (pool full of pinned tiles), the
reader triggers a grow, calls this, then retries. The cost is a brief
(~30 ms typical) worker stall during the grow; the alternative is
shipping a sample with missing tiles which the shader then either
upscales from a lower mip (perf hit on the upscale-fallback path) or
reads as stale slot bytes ("green frames").
```

<a id="sym-470989"></a>

## FTmvSharedTilePool::FReadLockScope::FReadLockScope

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 175 · function

```
FTmvSharedTilePool::FReadLockScope::FReadLockScope(FTmvSharedTilePool & InPool)
```

AST · строки 175–177

```
176 Инициализирует — : Scope(InPool.GrowLock, SLT_ReadOnly)
177 Пустое тело функции.
```

<a id="sym-470990"></a>

## FTmvSharedTilePool::AcquireReadLock

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 190 · function

```
void FTmvSharedTilePool::AcquireReadLock() const
```

Передаёт управление GrowLock.ReadLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 190–190

```
190 Вызывает GrowLock.ReadLock()
```

<a id="sym-470991"></a>

## FTmvSharedTilePool::ReleaseReadLock

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 191 · function

```
void FTmvSharedTilePool::ReleaseReadLock() const
```

Передаёт управление GrowLock.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает GrowLock.ReadUnlock()
```

<a id="sym-470992"></a>

## FTmvSharedTilePool::MatchesMipInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 194 · prototype

```
UE_API bool FTmvSharedTilePool::MatchesMipInfo(const FTmvMediaFrameMipInfo & InMipInfo) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471328)

Комментарий исходника

```
Returns true if a buffer-info matches this pool's compatibility class.
```

<a id="sym-470993"></a>

## FTmvSharedTilePool::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 199 · prototype

```
UE_API void * FTmvSharedTilePool::GetMappedBuffer() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471351)

Комментарий исходника

```
GPU resource accessors (used by FTmvMediaFrameMipBuffer in shared mode).
Return null until the pool is Ready. Callers must hold an FReadLockScope
across any decoder writes that use the mapped pointer.
```

<a id="sym-470994"></a>

## FTmvSharedTilePool::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 200 · prototype

```
UE_API FShaderResourceViewRHIRef FTmvSharedTilePool::GetShaderResourceView() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471352)

<a id="sym-470995"></a>

## FTmvSharedTilePool::GetUploadBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 201 · prototype

```
UE_API FBufferRHIRef FTmvSharedTilePool::GetUploadBuffer() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471353)

<a id="sym-470996"></a>

## FTmvSharedTilePool::GetShaderAccessBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 202 · prototype

```
UE_API FBufferRHIRef FTmvSharedTilePool::GetShaderAccessBuffer() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471354)

<a id="sym-470997"></a>

## FTmvSharedTilePool::GetCapacity

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 204 · function

```
int32 FTmvSharedTilePool::GetCapacity() const
```

AST · строки 204–204

```
204 Возвращает Capacity
```

<a id="sym-470998"></a>

## FTmvSharedTilePool::GetSlotBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 205 · function

```
int32 FTmvSharedTilePool::GetSlotBytes() const
```

AST · строки 205–205

```
205 Возвращает Key.PerTileBytes
```

<a id="sym-470999"></a>

## FTmvSharedTilePool::GetKey

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 206 · function

```
const FKey & FTmvSharedTilePool::GetKey() const
```

Границы Ctags · строки 206–206

```
206 Возвращает Key
```

<a id="sym-471000"></a>

## FTmvSharedTilePool::GetAllocatedBufferSize

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 207 · function

```
SIZE_T FTmvSharedTilePool::GetAllocatedBufferSize() const
```

AST · строки 207–207

```
207 Возвращает AllocatedBufferSize
```

