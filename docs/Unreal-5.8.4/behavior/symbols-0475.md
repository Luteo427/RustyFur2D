# Записи 474001–475000

[По модулям](README.md) · [Предыдущий том](symbols-0474.md) · [Следующий том](symbols-0476.md)

<a id="sym-474001"></a>

## FWebMAudioDecoder::InitializeOpus

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 51 · prototype

```
void FWebMAudioDecoder::InitializeOpus()
```

[Разбор связанной реализации](symbols-0474.md#sym-473833)

<a id="sym-474002"></a>

## FWebMAudioDecoder::InitializeVorbis

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 52 · prototype

```
bool FWebMAudioDecoder::InitializeVorbis(const uint8 * CodecPrivateData,size_t CodecPrivateDataSize)
```

[Разбор связанной реализации](symbols-0474.md#sym-473834)

<a id="sym-474003"></a>

## FWebMAudioDecoder::DoDecodeAudioFrames

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 53 · prototype

```
void FWebMAudioDecoder::DoDecodeAudioFrames(const TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & AudioFrames)
```

[Разбор связанной реализации](symbols-0474.md#sym-473838)

<a id="sym-474004"></a>

## FWebMAudioDecoder::DecodeOpus

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 54 · prototype

```
int32 FWebMAudioDecoder::DecodeOpus(const TSharedPtr<FWebMFrame,ESPMode::ThreadSafe> & AudioFrame)
```

[Разбор связанной реализации](symbols-0474.md#sym-473839)

<a id="sym-474005"></a>

## FWebMAudioDecoder::DecodeVorbis

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 55 · prototype

```
int32 FWebMAudioDecoder::DecodeVorbis(const TSharedPtr<FWebMFrame,ESPMode::ThreadSafe> & AudioFrame)
```

[Разбор связанной реализации](symbols-0474.md#sym-473840)

<a id="sym-474006"></a>

## FWebMContainer::FWebMContainer

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMContainer.h, строка 34 · prototype

```
UE_API FWebMContainer::FWebMContainer()
```

[Разбор связанной реализации](symbols-0474.md#sym-473981)

<a id="sym-474007"></a>

## FWebMContainer::~FWebMContainer

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMContainer.h, строка 35 · prototype

```
UE_API FWebMContainer::~FWebMContainer()
```

[Разбор связанной реализации](symbols-0474.md#sym-473982)

<a id="sym-474008"></a>

## FWebMContainer::Open

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMContainer.h, строка 37 · prototype

```
UE_API bool FWebMContainer::Open(const FString & File)
```

[Разбор связанной реализации](symbols-0474.md#sym-473983)

<a id="sym-474009"></a>

## FWebMContainer::ReadFrames

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMContainer.h, строка 38 · prototype

```
UE_API void FWebMContainer::ReadFrames(FTimespan AmountOfTimeToRead,TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & AudioFrames,TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & VideoFrames)
```

[Разбор связанной реализации](symbols-0474.md#sym-473984)

<a id="sym-474010"></a>

## FWebMContainer::GetCurrentAudioTrackInfo

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMContainer.h, строка 39 · prototype

```
UE_API FWebMAudioTrackInfo FWebMContainer::GetCurrentAudioTrackInfo() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473985)

<a id="sym-474011"></a>

## FWebMContainer::GetCurrentVideoTrackInfo

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMContainer.h, строка 40 · prototype

```
UE_API FWebMVideoTrackInfo FWebMContainer::GetCurrentVideoTrackInfo() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473986)

<a id="sym-474012"></a>

## FWebMContainer::SeekToNextValidBlock

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMContainer.h, строка 51 · prototype

```
void FWebMContainer::SeekToNextValidBlock()
```

[Разбор связанной реализации](symbols-0474.md#sym-473987)

<a id="sym-474013"></a>

## FWebMMediaAudioSample::FWebMMediaAudioSample

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 24 · function

```
FWebMMediaAudioSample::FWebMMediaAudioSample()
```

AST · строки 24–30

```
25 Инициализирует — : Channels(0) , Duration(FTimespan::Zero()) , SampleRate(0) , Time(FTimespan::Zero()) , DecoderIndex(0)
30 Пустое тело функции.
```

<a id="sym-474014"></a>

## FWebMMediaAudioSample::~FWebMMediaAudioSample

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 33 · function

```
FWebMMediaAudioSample::~FWebMMediaAudioSample()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-474015"></a>

## FWebMMediaAudioSample::Initialize

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 48 · function

```
void FWebMMediaAudioSample::Initialize(const uint8 * InBuffer,uint32 InSize,uint32 InChannels,uint32 InSampleRate,FMediaTimeStamp InTime,FTimespan InDuration,uint32 InDecoderIndex)
```

AST · строки 48–67

```
57 Вызывает check(InBuffer && InSize > 0)
59 Вызывает Buffer.Reset(InSize)
60 Вызывает Buffer.Append(InBuffer, InSize)
62 Записывает в Channels значение InChannels
63 Записывает в Duration значение InDuration
64 Записывает в SampleRate значение InSampleRate
65 Записывает в Time значение InTime
66 Записывает в DecoderIndex значение InDecoderIndex
```

<a id="sym-474016"></a>

## FWebMMediaAudioSample::DECLARE_DELEGATE_OneParam

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 69 · prototype

```
FWebMMediaAudioSample::DECLARE_DELEGATE_OneParam(FShutdownPoolableDlg,const FWebMMediaAudioSample *)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FShutdownPoolableDlg,const FWebMMediaAudioSample *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-474017"></a>

## FWebMMediaAudioSample::SetShutdownPoolableDelegate

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 70 · function

```
void FWebMMediaAudioSample::SetShutdownPoolableDelegate(FShutdownPoolableDlg InDelegate)
```

AST · строки 70–71

```
71 Записывает в ShutdownDelegate значение MoveTemp(InDelegate)
```

<a id="sym-474018"></a>

## FWebMMediaAudioSample::GetBuffer

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 77 · function

```
const void * FWebMMediaAudioSample::GetBuffer()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Buffer.GetData()
```

<a id="sym-474019"></a>

## FWebMMediaAudioSample::GetChannels

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 82 · function

```
uint32 FWebMMediaAudioSample::GetChannels() const
```

AST · строки 82–85

```
84 Возвращает Channels
```

<a id="sym-474020"></a>

## FWebMMediaAudioSample::GetDuration

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 87 · function

```
FTimespan FWebMMediaAudioSample::GetDuration() const
```

AST · строки 87–90

```
89 Возвращает Duration
```

<a id="sym-474021"></a>

## FWebMMediaAudioSample::GetFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 92 · function

```
EMediaAudioSampleFormat FWebMMediaAudioSample::GetFormat() const
```

AST · строки 92–95

```
94 Возвращает EMediaAudioSampleFormat::Int16
```

<a id="sym-474022"></a>

## FWebMMediaAudioSample::GetFrames

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 97 · function

```
uint32 FWebMMediaAudioSample::GetFrames() const
```

AST · строки 97–100

```
99 Возвращает Buffer.Num() / (Channels * sizeof(int16))
```

<a id="sym-474023"></a>

## FWebMMediaAudioSample::GetSampleRate

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 102 · function

```
uint32 FWebMMediaAudioSample::GetSampleRate() const
```

AST · строки 102–105

```
104 Возвращает SampleRate
```

<a id="sym-474024"></a>

## FWebMMediaAudioSample::GetTime

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 107 · function

```
FMediaTimeStamp FWebMMediaAudioSample::GetTime() const
```

AST · строки 107–110

```
109 Возвращает Time
```

<a id="sym-474025"></a>

## FWebMMediaAudioSample::GetDataBuffer

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 112 · function

```
const TArray<uint8> & FWebMMediaAudioSample::GetDataBuffer() const
```

Границы Ctags · строки 112–115

```
114 Возвращает Buffer
```

<a id="sym-474026"></a>

## FWebMMediaAudioSample::ShutdownPoolable

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 118 · function

```
void FWebMMediaAudioSample::ShutdownPoolable()
```

Передаёт управление ShutdownDelegate.ExecuteIfBound с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 118–119

```
119 Вызывает ShutdownDelegate.ExecuteIfBound(this)
```

<a id="sym-474027"></a>

## FWebMMediaAudioSample::GetDecoderIndex

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaAudioSample.h, строка 121 · function

```
uint32 FWebMMediaAudioSample::GetDecoderIndex() const
```

AST · строки 121–122

```
122 Возвращает DecoderIndex
```

<a id="sym-474028"></a>

## FWebMMediaTextureSample::FWebMMediaTextureSample

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 22 · prototype

```
UE_API FWebMMediaTextureSample::FWebMMediaTextureSample()
```

[Разбор связанной реализации](symbols-0474.md#sym-473952)

<a id="sym-474029"></a>

## FWebMMediaTextureSample::FImagePlaneDesc::operator ==

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 32 · function

```
bool FWebMMediaTextureSample::FImagePlaneDesc::operator ==(const FImagePlaneDesc & rhs) const
```

AST · строки 32–39

```
34 Возвращает Dimensions[0] == rhs.Dimensions[0] && Stride[0] == rhs.Stride[0] && BytesPerPixel[0] == rhs.BytesPerPixel[0] && Dimensions[1] == rhs.Dimensions[1] && Stride[1] == rhs.Stride[1] && BytesPerPixel[1] == rhs.BytesPerPixel[1] && Dimensions[2] == rhs.Dimensions[2] && Stride[2] == rhs.Stride[2] && BytesPerPixel[2] == rhs.BytesPerPixel[2] && Dimensions[3] == rhs.Dimensions[3] && Stride[3] == rhs.Stride[3] && BytesPerPixel[3] == rhs.BytesPerPixel[3] && VpxColorSpace == rhs.VpxColorSpace && VpxFullRange == rhs.VpxFullRange
```

<a id="sym-474030"></a>

## FWebMMediaTextureSample::FImagePlaneDesc::operator !=

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 40 · function

```
bool FWebMMediaTextureSample::FImagePlaneDesc::operator !=(const FImagePlaneDesc & rhs) const
```

AST · строки 40–41

```
41 Возвращает !operator==(rhs)
```

<a id="sym-474031"></a>

## FWebMMediaTextureSample::Initialize

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 48 · prototype

```
UE_API void FWebMMediaTextureSample::Initialize(const FSourceImageDesc & InSourcePlanes,FIntPoint InDisplaySize,FMediaTimeStamp InTime,FTimespan InDuration,uint32 InDecoderIndex)
```

[Разбор связанной реализации](symbols-0474.md#sym-473953)

<a id="sym-474032"></a>

## FWebMMediaTextureSample::GetBuffer

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 51 · prototype

```
UE_API const void * FWebMMediaTextureSample::GetBuffer()
```

[Разбор связанной реализации](symbols-0474.md#sym-473954)

Комментарий исходника

```
~ IMediaTextureSample interface
```

<a id="sym-474033"></a>

## FWebMMediaTextureSample::GetDim

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 52 · prototype

```
UE_API FIntPoint FWebMMediaTextureSample::GetDim() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473955)

<a id="sym-474034"></a>

## FWebMMediaTextureSample::GetDuration

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 53 · prototype

```
UE_API FTimespan FWebMMediaTextureSample::GetDuration() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473956)

<a id="sym-474035"></a>

## FWebMMediaTextureSample::GetFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 54 · prototype

```
UE_API EMediaTextureSampleFormat FWebMMediaTextureSample::GetFormat() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473957)

<a id="sym-474036"></a>

## FWebMMediaTextureSample::GetOutputDim

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 55 · prototype

```
UE_API FIntPoint FWebMMediaTextureSample::GetOutputDim() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473958)

<a id="sym-474037"></a>

## FWebMMediaTextureSample::GetStride

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 56 · prototype

```
UE_API uint32 FWebMMediaTextureSample::GetStride() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473959)

<a id="sym-474038"></a>

## FWebMMediaTextureSample::GetTexture

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 57 · prototype

```
UE_API FRHITexture * FWebMMediaTextureSample::GetTexture() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473960)

<a id="sym-474039"></a>

## FWebMMediaTextureSample::GetTime

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 58 · prototype

```
UE_API FMediaTimeStamp FWebMMediaTextureSample::GetTime() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473961)

<a id="sym-474040"></a>

## FWebMMediaTextureSample::IsCacheable

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 59 · prototype

```
UE_API bool FWebMMediaTextureSample::IsCacheable() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473962)

<a id="sym-474041"></a>

## FWebMMediaTextureSample::IsOutputSrgb

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 60 · prototype

```
UE_API bool FWebMMediaTextureSample::IsOutputSrgb() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473963)

<a id="sym-474042"></a>

## FWebMMediaTextureSample::GetMediaTextureSampleConverter

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 61 · prototype

```
UE_API IMediaTextureSampleConverter * FWebMMediaTextureSample::GetMediaTextureSampleConverter()
```

[Разбор связанной реализации](symbols-0474.md#sym-473966)

<a id="sym-474043"></a>

## FWebMMediaTextureSample::GetConverterInfoFlags

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 64 · prototype

```
UE_API uint32 FWebMMediaTextureSample::GetConverterInfoFlags() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473967)

Комментарий исходника

```
~ IMediaTextureSampleConverter interface
```

<a id="sym-474044"></a>

## FWebMMediaTextureSample::Convert

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 65 · prototype

```
UE_API bool FWebMMediaTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

[Разбор связанной реализации](symbols-0474.md#sym-473968)

<a id="sym-474045"></a>

## FWebMMediaTextureSample::DECLARE_DELEGATE_OneParam

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 68 · prototype

```
FWebMMediaTextureSample::DECLARE_DELEGATE_OneParam(FShutdownPoolableDlg,const FWebMMediaTextureSample *)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (FShutdownPoolableDlg,const FWebMMediaTextureSample *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-474046"></a>

## FWebMMediaTextureSample::SetShutdownPoolableDelegate

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 69 · function

```
void FWebMMediaTextureSample::SetShutdownPoolableDelegate(FShutdownPoolableDlg InDelegate)
```

AST · строки 69–70

```
70 Записывает в ShutdownDelegate значение MoveTemp(InDelegate)
```

<a id="sym-474047"></a>

## FWebMMediaTextureSample::GetDecoderIndex

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 71 · function

```
uint32 FWebMMediaTextureSample::GetDecoderIndex() const
```

AST · строки 71–72

```
72 Возвращает DecoderIndex
```

<a id="sym-474048"></a>

## FWebMMediaTextureSample::ShutdownPoolable

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 75 · prototype

```
UE_API void FWebMMediaTextureSample::ShutdownPoolable()
```

[Разбор связанной реализации](symbols-0474.md#sym-473964)

Комментарий исходника

```
~ IMediaPoolable interface
```

<a id="sym-474049"></a>

## FWebMMediaTextureSample::GetTextureRef

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 77 · prototype

```
UE_API TRefCountPtr<FRHITexture> FWebMMediaTextureSample::GetTextureRef() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473965)

<a id="sym-474050"></a>

## FWebMMediaTextureSample::FImagePlanes::operator =

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 82 · function

```
FImagePlanes & FWebMMediaTextureSample::FImagePlanes::operator =(const FImagePlaneDesc & rhs)
```

Границы Ctags · строки 82–86

```
84 Вызывает FImagePlaneDesc::operator=(rhs)
85 Возвращает *this
```

<a id="sym-474051"></a>

## FWebMMediaTextureSample::FImagePlanes::~FImagePlanes

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 90 · function

```
FWebMMediaTextureSample::FImagePlanes::~FImagePlanes()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Reset()
```

<a id="sym-474052"></a>

## FWebMMediaTextureSample::FImagePlanes::Reset

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMMediaTextureSample.h, строка 94 · function

```
void FWebMMediaTextureSample::FImagePlanes::Reset()
```

AST · строки 94–106

```
96 Цикл — for(int32 i=0; i<4; ++i)
98   Если (Data[i])
100     Вызывает FMemory::Free(Data[i])
101     Записывает в Data[i] значение nullptr
103   Записывает в AllocatedDataSize[i] значение 0
104   Вызывает SrcPlaneTexture[i].SafeRelease()
```

<a id="sym-474053"></a>

## IWebMSamplesSink::AddVideoSampleFromDecodingThread

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMSamplesSink.h, строка 14 · prototype

```
void IWebMSamplesSink::AddVideoSampleFromDecodingThread(TSharedRef<FWebMMediaTextureSample,ESPMode::ThreadSafe> Sample)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474054"></a>

## IWebMSamplesSink::AddAudioSampleFromDecodingThread

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMSamplesSink.h, строка 15 · prototype

```
void IWebMSamplesSink::AddAudioSampleFromDecodingThread(TSharedRef<FWebMMediaAudioSample,ESPMode::ThreadSafe> Sample)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474055"></a>

## IWebMSamplesSink::ReportVideoDecodingError

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMSamplesSink.h, строка 16 · prototype

```
void IWebMSamplesSink::ReportVideoDecodingError(FString InErrorMessage)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474056"></a>

## IWebMSamplesSink::ReportAudioDecodingError

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMSamplesSink.h, строка 17 · prototype

```
void IWebMSamplesSink::ReportAudioDecodingError(FString InErrorMessage)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474057"></a>

## IWebMSamplesSink::~IWebMSamplesSink

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMSamplesSink.h, строка 19 · function

```
IWebMSamplesSink::~IWebMSamplesSink()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-474058"></a>

## FWebMVideoDecoder::FWebMVideoDecoder

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMVideoDecoder.h, строка 24 · prototype

```
FWebMVideoDecoder::FWebMVideoDecoder(IWebMSamplesSink & InSamples)
```

[Разбор связанной реализации](symbols-0474.md#sym-473969)

<a id="sym-474059"></a>

## FWebMVideoDecoder::~FWebMVideoDecoder

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMVideoDecoder.h, строка 25 · prototype

```
FWebMVideoDecoder::~FWebMVideoDecoder()
```

[Разбор связанной реализации](symbols-0474.md#sym-473970)

<a id="sym-474060"></a>

## FWebMVideoDecoder::Initialize

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMVideoDecoder.h, строка 28 · prototype

```
bool FWebMVideoDecoder::Initialize(const char * CodecName)
```

[Разбор связанной реализации](symbols-0474.md#sym-473971)

<a id="sym-474061"></a>

## FWebMVideoDecoder::DecodeVideoFramesAsync

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMVideoDecoder.h, строка 29 · prototype

```
void FWebMVideoDecoder::DecodeVideoFramesAsync(const TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & VideoFrames)
```

[Разбор связанной реализации](symbols-0474.md#sym-473973)

<a id="sym-474062"></a>

## FWebMVideoDecoder::IsBusy

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMVideoDecoder.h, строка 30 · prototype

```
bool FWebMVideoDecoder::IsBusy() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473975)

<a id="sym-474063"></a>

## FWebMVideoDecoder::InitializeInternal

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMVideoDecoder.h, строка 51 · prototype

```
bool FWebMVideoDecoder::InitializeInternal(FString InCodecName)
```

[Разбор связанной реализации](symbols-0474.md#sym-473972)

<a id="sym-474064"></a>

## FWebMVideoDecoder::DoDecodeVideoFrames

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMVideoDecoder.h, строка 52 · prototype

```
void FWebMVideoDecoder::DoDecodeVideoFrames(const TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & VideoFrames)
```

[Разбор связанной реализации](symbols-0474.md#sym-473976)

<a id="sym-474065"></a>

## FWebMVideoDecoder::Close

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMVideoDecoder.h, строка 53 · prototype

```
void FWebMVideoDecoder::Close()
```

[Разбор связанной реализации](symbols-0474.md#sym-473980)

<a id="sym-474066"></a>

## FWebMVideoDecoder::FlushPendingFrameInfos

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMVideoDecoder.h, строка 54 · prototype

```
void FWebMVideoDecoder::FlushPendingFrameInfos()
```

[Разбор связанной реализации](symbols-0474.md#sym-473979)

<a id="sym-474067"></a>

## UWebMPlatFileMediaSourceFactory::UWebMPlatFileMediaSourceFactory

Plugins/Media/WebMMedia/Source/WebMMediaEditor/Private/WebMFileMediaSourceFactory.cpp, строка 14 · function

```
UWebMPlatFileMediaSourceFactory::UWebMPlatFileMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–23

```
15 Инициализирует — : Super(ObjectInitializer)
18 Вызывает Formats.Add(TEXT("webm;WebM Multimedia File"))
20 Записывает в SupportedClass значение UFileMediaSource::StaticClass()
22 Записывает в bEditorImport значение true
```

<a id="sym-474068"></a>

## UWebMPlatFileMediaSourceFactory::FactoryCanImport

Plugins/Media/WebMMedia/Source/WebMMediaEditor/Private/WebMFileMediaSourceFactory.cpp, строка 29 · function

```
bool UWebMPlatFileMediaSourceFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-474069"></a>

## UWebMPlatFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/WebMMedia/Source/WebMMediaEditor/Private/WebMFileMediaSourceFactory.cpp, строка 34 · function

```
UObject * UWebMPlatFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 34–40

```
36 Объявляет — UFileMediaSource* MediaSource = NewObject<UFileMediaSource>(InParent, InClass, InName, Flags);
37 Вызывает MediaSource->SetFilePath(CurrentFilename)
39 Возвращает MediaSource
```

<a id="sym-474070"></a>

## UWebMPlatFileMediaSourceFactory::FactoryCanImport

Plugins/Media/WebMMedia/Source/WebMMediaEditor/Private/WebMFileMediaSourceFactory.h, строка 22 · prototype

```
bool UWebMPlatFileMediaSourceFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0475.md#sym-474068)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-474071"></a>

## UWebMPlatFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/WebMMedia/Source/WebMMediaEditor/Private/WebMFileMediaSourceFactory.h, строка 23 · prototype

```
UObject * UWebMPlatFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0475.md#sym-474069)

<a id="sym-474072"></a>

## FWebMPlatMediaEditorModule::StartupModule

Plugins/Media/WebMMedia/Source/WebMMediaEditor/Private/WebMMediaEditorModule.cpp, строка 16 · function

```
void FWebMPlatMediaEditorModule::StartupModule()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-474073"></a>

## FWebMPlatMediaEditorModule::ShutdownModule

Plugins/Media/WebMMedia/Source/WebMMediaEditor/Private/WebMMediaEditorModule.cpp, строка 17 · function

```
void FWebMPlatMediaEditorModule::ShutdownModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-474074"></a>

## IMPLEMENT_MODULE

Plugins/Media/WebMMedia/Source/WebMMediaEditor/Private/WebMMediaEditorModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FWebMPlatMediaEditorModule,WebMMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-474075"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogWebMMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-474076"></a>

## FWebMMediaFactoryModule::CanPlayUrl

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 37 · function

```
bool FWebMMediaFactoryModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 37–40

```
39 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-474077"></a>

## FWebMMediaFactoryModule::GetPlayabilityConfidenceScore

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 42 · function

```
int32 FWebMMediaFactoryModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 42–85

```
44 Объявляет — FString Scheme;
45 Объявляет — FString Location;
48 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
50   Если (OutErrors != nullptr)
52     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
55   Возвращает 0
58 Если (!SupportedUriSchemes.Contains(Scheme))
60   Если (OutErrors != nullptr)
62     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
65   Возвращает 0
69 Если (Scheme == TEXT("file"))
71   Объявляет — const FString Extension = FPaths::GetExtension(Location, false);
73   Если (!SupportedFileExtensions.Contains(Extension))
75     Если (OutErrors != nullptr)
77       Вызывает OutErrors->Add(FText::Format(LOCTEXT("ExtensionNotSupported", "The file extension '{0}' is not supported"), FText::FromString(Extension)))
80     Возвращает 0
84 Возвращает 80
```

<a id="sym-474078"></a>

## FWebMMediaFactoryModule::CreatePlayer

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 87 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FWebMMediaFactoryModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 87–91

```
89 Объявляет — auto WebMMediaModule = FModuleManager::LoadModulePtr<IWebMMediaModule>("WebMMedia");
90 Возвращает (WebMMediaModule != nullptr) ? WebMMediaModule->CreatePlayer(EventSink) : nullptr
```

<a id="sym-474079"></a>

## FWebMMediaFactoryModule::GetDisplayName

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 93 · function

```
FText FWebMMediaFactoryModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerDisplayName", "WebM Media". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает LOCTEXT("MediaPlayerDisplayName", "WebM Media")
```

<a id="sym-474080"></a>

## FWebMMediaFactoryModule::GetPlayerName

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 98 · function

```
FName FWebMMediaFactoryModule::GetPlayerName() const
```

AST · строки 98–102

```
100 Объявляет — static FName PlayerName(TEXT("WebMMedia"));
101 Возвращает PlayerName
```

<a id="sym-474081"></a>

## FWebMMediaFactoryModule::GetPlayerPluginGUID

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 104 · function

```
FGuid FWebMMediaFactoryModule::GetPlayerPluginGUID() const
```

AST · строки 104–108

```
106 Объявляет — static FGuid PlayerPluginGUID(0xdfbb4e57, 0x07dc4b4a, 0xa25b5cba, 0x0f963ac3);
107 Возвращает PlayerPluginGUID
```

<a id="sym-474082"></a>

## FWebMMediaFactoryModule::GetSupportedPlatforms

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 110 · function

```
const TArray<FString> & FWebMMediaFactoryModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 110–113

```
112 Возвращает SupportedPlatforms
```

<a id="sym-474083"></a>

## FWebMMediaFactoryModule::SupportsFeature

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 115 · function

```
bool FWebMMediaFactoryModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 115–118

```
117 Возвращает Feature == EMediaFeature::AudioSamples || Feature == EMediaFeature::VideoSamples
```

<a id="sym-474084"></a>

## FWebMMediaFactoryModule::StartupModule

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 124 · function

```
void FWebMMediaFactoryModule::StartupModule()
```

AST · строки 124–146

```
127 Вызывает SupportedFileExtensions.Add(TEXT("webm"))
130 Вызывает SupportedPlatforms.Add(TEXT("Linux"))
131 Вызывает SupportedPlatforms.Add(TEXT("Mac"))
132 Вызывает SupportedPlatforms.Add(TEXT("Windows"))
133 Вызывает AddSupportedPlatform(FGuid(0x5636fbc1, 0xd2b54f62, 0xac8e7d4f, 0xb184b45a))
134 Вызывает SupportedPlatforms.AddUnique(FPlatformProperties::IniPlatformName())
137 Вызывает SupportedUriSchemes.Add(TEXT("file"))
140 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
142 Если (MediaModule != nullptr)
144   Вызывает MediaModule->RegisterPlayerFactory(*this)
```

<a id="sym-474085"></a>

## FWebMMediaFactoryModule::ShutdownModule

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 148 · function

```
void FWebMMediaFactoryModule::ShutdownModule()
```

AST · строки 148–157

```
151 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
153 Если (MediaModule != nullptr)
155   Вызывает MediaModule->UnregisterPlayerFactory(*this)
```

<a id="sym-474086"></a>

## FWebMMediaFactoryModule::AddSupportedPlatform

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 160 · function

```
void FWebMMediaFactoryModule::AddSupportedPlatform(const FGuid & PlatformGuid)
```

AST · строки 160–171

```
162 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
163 Если (MediaModule)
165   Объявляет — FName PlatformName = MediaModule->GetPlatformName(PlatformGuid);
166   Если (!PlatformName.IsNone())
168     Вызывает SupportedPlatforms.Add(PlatformName.ToString())
```

<a id="sym-474087"></a>

## IMPLEMENT_MODULE

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryModule.cpp, строка 186 · prototype

```
IMPLEMENT_MODULE(FWebMMediaFactoryModule,WebMMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-474088"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/WebMMedia/Source/WebMMediaFactory/Private/WebMMediaFactoryPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebMMediaFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the the module.
```

<a id="sym-474089"></a>

## FWmfMediaAudioSample::FWmfMediaAudioSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaAudioSample.h, строка 24 · function

```
FWmfMediaAudioSample::FWmfMediaAudioSample()
```

AST · строки 24–29

```
25 Инициализирует — : Channels(0) , Duration(FTimespan::Zero()) , SampleRate(0) , Time(FTimespan::Zero(), 0)
29 Пустое тело функции.
```

<a id="sym-474090"></a>

## FWmfMediaAudioSample::~FWmfMediaAudioSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaAudioSample.h, строка 32 · prototype

```
FWmfMediaAudioSample::~FWmfMediaAudioSample()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-474091"></a>

## FWmfMediaAudioSample::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaAudioSample.h, строка 44 · function

```
bool FWmfMediaAudioSample::Initialize(const uint8 * InBuffer,uint32 InSize,uint32 InChannels,uint32 InSampleRate,FMediaTimeStamp InTime,FTimespan InDuration)
```

AST · строки 44–66

```
52 Если ((InBuffer == nullptr) || (InSize == 0))
54   Возвращает false
57 Вызывает Buffer.Reset(InSize)
58 Вызывает Buffer.Append(InBuffer, InSize)
60 Записывает в Channels значение InChannels
61 Записывает в Duration значение InDuration
62 Записывает в SampleRate значение InSampleRate
63 Записывает в Time значение InTime
65 Возвращает true
```

<a id="sym-474092"></a>

## FWmfMediaAudioSample::GetBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaAudioSample.h, строка 72 · function

```
const void * FWmfMediaAudioSample::GetBuffer()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Buffer.GetData()
```

<a id="sym-474093"></a>

## FWmfMediaAudioSample::GetChannels

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaAudioSample.h, строка 77 · function

```
uint32 FWmfMediaAudioSample::GetChannels() const
```

AST · строки 77–80

```
79 Возвращает Channels
```

<a id="sym-474094"></a>

## FWmfMediaAudioSample::GetDuration

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaAudioSample.h, строка 82 · function

```
FTimespan FWmfMediaAudioSample::GetDuration() const
```

AST · строки 82–85

```
84 Возвращает Duration
```

<a id="sym-474095"></a>

## FWmfMediaAudioSample::GetFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaAudioSample.h, строка 87 · function

```
EMediaAudioSampleFormat FWmfMediaAudioSample::GetFormat() const
```

AST · строки 87–90

```
89 Возвращает EMediaAudioSampleFormat::Int16
```

<a id="sym-474096"></a>

## FWmfMediaAudioSample::GetFrames

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaAudioSample.h, строка 92 · function

```
uint32 FWmfMediaAudioSample::GetFrames() const
```

AST · строки 92–95

```
94 Возвращает Buffer.Num() / (Channels * sizeof(int16))
```

<a id="sym-474097"></a>

## FWmfMediaAudioSample::GetSampleRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaAudioSample.h, строка 97 · function

```
uint32 FWmfMediaAudioSample::GetSampleRate() const
```

AST · строки 97–100

```
99 Возвращает SampleRate
```

<a id="sym-474098"></a>

## FWmfMediaAudioSample::GetTime

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaAudioSample.h, строка 102 · function

```
FMediaTimeStamp FWmfMediaAudioSample::GetTime() const
```

AST · строки 102–105

```
104 Возвращает Time
```

<a id="sym-474099"></a>

## FWmfMediaBinarySample::FWmfMediaBinarySample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaBinarySample.h, строка 21 · function

```
FWmfMediaBinarySample::FWmfMediaBinarySample()
```

AST · строки 21–24

```
22 Инициализирует — : Duration(FTimespan::Zero()) , Time(FTimespan::Zero())
24 Пустое тело функции.
```

<a id="sym-474100"></a>

## FWmfMediaBinarySample::~FWmfMediaBinarySample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaBinarySample.h, строка 27 · prototype

```
FWmfMediaBinarySample::~FWmfMediaBinarySample()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-474101"></a>

## FWmfMediaBinarySample::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaBinarySample.h, строка 39 · function

```
bool FWmfMediaBinarySample::Initialize(const void * InBuffer,uint32 InSize,FMediaTimeStamp InTime,FTimespan InDuration)
```

AST · строки 39–57

```
45 Если ((InBuffer == nullptr) || (InSize == 0))
47   Возвращает false
50 Вызывает Buffer.Reset(InSize)
51 Вызывает Buffer.Append((uint8*)InBuffer, InSize)
53 Записывает в Duration значение InDuration
54 Записывает в Time значение InTime
56 Возвращает true
```

<a id="sym-474102"></a>

## FWmfMediaBinarySample::GetData

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaBinarySample.h, строка 63 · function

```
const void * FWmfMediaBinarySample::GetData()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Buffer.GetData()
```

<a id="sym-474103"></a>

## FWmfMediaBinarySample::GetDuration

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaBinarySample.h, строка 68 · function

```
FTimespan FWmfMediaBinarySample::GetDuration() const
```

AST · строки 68–71

```
70 Возвращает Duration
```

<a id="sym-474104"></a>

## FWmfMediaBinarySample::GetSize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaBinarySample.h, строка 73 · function

```
uint32 FWmfMediaBinarySample::GetSize() const
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Buffer.Num()
```

<a id="sym-474105"></a>

## FWmfMediaBinarySample::GetTime

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaBinarySample.h, строка 78 · function

```
FMediaTimeStamp FWmfMediaBinarySample::GetTime() const
```

AST · строки 78–81

```
80 Возвращает Time
```

<a id="sym-474106"></a>

## FWmfMediaOverlaySample::FWmfMediaOverlaySample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaOverlaySample.h, строка 21 · function

```
FWmfMediaOverlaySample::FWmfMediaOverlaySample()
```

AST · строки 21–24

```
22 Инициализирует — : Duration(FTimespan::Zero()) , Time(FTimespan::Zero())
24 Пустое тело функции.
```

<a id="sym-474107"></a>

## FWmfMediaOverlaySample::~FWmfMediaOverlaySample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaOverlaySample.h, строка 27 · prototype

```
FWmfMediaOverlaySample::~FWmfMediaOverlaySample()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-474108"></a>

## FWmfMediaOverlaySample::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaOverlaySample.h, строка 38 · function

```
bool FWmfMediaOverlaySample::Initialize(const char * InBuffer,FMediaTimeStamp InTime,FTimespan InDuration)
```

AST · строки 38–79

```
43 Если (InBuffer == nullptr)
45   Возвращает false
49 Объявляет — FString StrippedText;
51 Объявляет — static const FRegexPattern StripHtmlPattern(TEXT("<(?:[^>=]|='[^']*'|=\"[^\"]*\"|=[^'\"][^\\s>]*)*>"));
53 Объявляет — const FString InputText = ANSI_TO_TCHAR(InBuffer);
54 Объявляет — FRegexMatcher Matcher(StripHtmlPattern, InputText);
56 Объявляет — int32 TextBegin = INDEX_NONE;
58 Цикл с условием — while (Matcher.FindNext())
60   Если (TextBegin != INDEX_NONE)
62     Обновляет StrippedText операцией += с InputText.Mid(TextBegin, Matcher.GetMatchBeginning() - TextBegin)
65   Записывает в TextBegin значение Matcher.GetMatchEnding()
68 Если (TextBegin > INDEX_NONE)
70   Обновляет StrippedText операцией += с InputText.Mid(TextBegin)
74 Записывает в Duration значение (InDuration < FTimespan::Zero()) ? FTimespan::MaxValue() : InDuration
75 Записывает в Text значение FText::FromString(StrippedText)
76 Записывает в Time значение InTime
78 Возвращает true
```

<a id="sym-474109"></a>

## FWmfMediaOverlaySample::GetDuration

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaOverlaySample.h, строка 85 · function

```
FTimespan FWmfMediaOverlaySample::GetDuration() const
```

AST · строки 85–88

```
87 Возвращает Duration
```

<a id="sym-474110"></a>

## FWmfMediaOverlaySample::GetPosition

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaOverlaySample.h, строка 90 · function

```
TOptional<FVector2D> FWmfMediaOverlaySample::GetPosition() const
```

AST · строки 90–93

```
92 Возвращает TOptional<FVector2D>()
```

<a id="sym-474111"></a>

## FWmfMediaOverlaySample::GetText

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaOverlaySample.h, строка 95 · function

```
FText FWmfMediaOverlaySample::GetText() const
```

AST · строки 95–98

```
97 Возвращает Text
```

<a id="sym-474112"></a>

## FWmfMediaOverlaySample::GetTime

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaOverlaySample.h, строка 100 · function

```
FMediaTimeStamp FWmfMediaOverlaySample::GetTime() const
```

AST · строки 100–103

```
102 Возвращает Time
```

<a id="sym-474113"></a>

## FWmfMediaOverlaySample::GetType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaOverlaySample.h, строка 105 · function

```
EMediaOverlaySampleType FWmfMediaOverlaySample::GetType() const
```

AST · строки 105–108

```
107 Возвращает EMediaOverlaySampleType::Caption
```

<a id="sym-474114"></a>

## FWmfMediaPlayer::FWmfMediaPlayer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 25 · function

```
FWmfMediaPlayer::FWmfMediaPlayer(IMediaEventSink & InEventSink)
```

AST · строки 25–35

```
26 Инициализирует — : Duration(0) , EventSink(InEventSink) , Session(new FWmfMediaSession) , Tracks(MakeShared<FWmfMediaTracks, ESPMode::ThreadSafe>())
31 Вызывает check(Session != NULL)
32 Вызывает check(Tracks.IsValid())
33 Вызывает Session->SetTracks(Tracks)
34 Вызывает Tracks->SetSession(Session)
```

<a id="sym-474115"></a>

## FWmfMediaPlayer::~FWmfMediaPlayer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 38 · function

```
FWmfMediaPlayer::~FWmfMediaPlayer()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Close()
```

<a id="sym-474116"></a>

## FWmfMediaPlayer::Close

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 47 · function

```
void FWmfMediaPlayer::Close()
```

AST · строки 47–64

```
49 Если ((Session->GetState() == EMediaState::Closed))
51   Завершает вызов без значения
54 Вызывает Session->Shutdown()
57 Записывает в Duration значение 0
58 Записывает в MediaUrl значение FString()
59 Вызывает Tracks->Shutdown()
62 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
63 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaClosed)
```

<a id="sym-474117"></a>

## FWmfMediaPlayer::GetCache

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 67 · function

```
IMediaCache & FWmfMediaPlayer::GetCache()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 67–70

```
69 Возвращает *this
```

<a id="sym-474118"></a>

## FWmfMediaPlayer::GetControls

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 73 · function

```
IMediaControls & FWmfMediaPlayer::GetControls()
```

Границы Ctags · строки 73–76

```
75 Возвращает *Session
```

<a id="sym-474119"></a>

## FWmfMediaPlayer::GetInfo

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 79 · function

```
FString FWmfMediaPlayer::GetInfo() const
```

Возвращает результат Tracks->GetInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Tracks->GetInfo()
```

<a id="sym-474120"></a>

## FWmfMediaPlayer::GetPlayerPluginGUID

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 85 · function

```
FGuid FWmfMediaPlayer::GetPlayerPluginGUID() const
```

AST · строки 85–89

```
87 Объявляет — static FGuid PlayerPluginGUID(0x82f2a4c0, 0x225448c6, 0x853ff0a3, 0x0a2b08b7);
88 Возвращает PlayerPluginGUID
```

<a id="sym-474121"></a>

## FWmfMediaPlayer::GetSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 91 · function

```
IMediaSamples & FWmfMediaPlayer::GetSamples()
```

Границы Ctags · строки 91–94

```
93 Возвращает *Tracks
```

<a id="sym-474122"></a>

## FWmfMediaPlayer::GetStats

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 97 · function

```
FString FWmfMediaPlayer::GetStats() const
```

AST · строки 97–103

```
99 Объявляет — FString Result;
100 Вызывает Tracks->AppendStats(Result)
102 Возвращает Result
```

<a id="sym-474123"></a>

## FWmfMediaPlayer::GetTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 106 · function

```
IMediaTracks & FWmfMediaPlayer::GetTracks()
```

Границы Ctags · строки 106–109

```
108 Возвращает *Tracks
```

<a id="sym-474124"></a>

## FWmfMediaPlayer::GetUrl

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 112 · function

```
FString FWmfMediaPlayer::GetUrl() const
```

AST · строки 112–115

```
114 Возвращает MediaUrl
```

<a id="sym-474125"></a>

## FWmfMediaPlayer::GetView

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 118 · function

```
IMediaView & FWmfMediaPlayer::GetView()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 118–121

```
120 Возвращает *this
```

<a id="sym-474126"></a>

## FWmfMediaPlayer::Open

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 124 · function

```
bool FWmfMediaPlayer::Open(const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions)
```

AST · строки 124–136

```
126 Вызывает Close()
128 Если (Url.IsEmpty())
130   Возвращает false
133 Объявляет — const bool Precache = (Options != nullptr) ? Options->GetMediaOption("PrecacheFile", false) : false;
135 Возвращает InitializePlayer(nullptr, Url, Precache, PlayerOptions)
```

<a id="sym-474127"></a>

## FWmfMediaPlayer::Open

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 139 · function

```
bool FWmfMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

Возвращает результат Open с аргументами Url, Options, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Open(Url, Options, nullptr)
```

<a id="sym-474128"></a>

## FWmfMediaPlayer::Open

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 145 · function

```
bool FWmfMediaPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions *)
```

AST · строки 145–162

```
147 Вызывает Close()
149 Если (Archive->TotalSize() == 0)
151   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Player %p: Cannot open media from archive (archive is empty)", this)
152   Возвращает false
155 Если (OriginalUrl.IsEmpty())
157   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Player %p: Cannot open media from archive (no original URL provided)", this)
158   Возвращает false
161 Возвращает InitializePlayer(Archive, OriginalUrl, false, nullptr)
```

<a id="sym-474129"></a>

## FWmfMediaPlayer::Tick

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 164 · function

```
void FWmfMediaPlayer::Tick()
```

AST · строки 164–214

```
166 Объявляет — bool MediaSourceChanged = false;
167 Объявляет — bool TrackSelectionChanged = false;
169 Вызывает Tracks->GetFlags(MediaSourceChanged, TrackSelectionChanged)
171 Если (MediaSourceChanged)
173   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
176 Если (TrackSelectionChanged)
180   Если (!FPlatformMisc::VerifyWindowsVersion(10, 0) /* Anything < Windows 10.0 */ || (GetDefault<UWmfMediaSettings>()->HardwareAcceleratedVideoDecoding && FHardwareInfo::GetHardwareInfo(NAME_RHI) == "D3D11") || GetDefault<UWmfMediaSettings>()->bAreHardwareAcceleratedCodecRegistered || Session->GetState() == EMediaState::Error)
185     Объявляет — const auto Settings = GetDefault<UWmfMediaSettings>();
186     Вызывает check(Settings != nullptr)
188     Вызывает Session->Initialize(Settings->LowLatency)
189     Вызывает Tracks->ReInitialize()
192   Объявляет — bool bOK = false;
193   Если (Tracks->IsInitialized())
195     Объявляет — auto Topo = Tracks->CreateTopology();
197     Если (Session->SetTopology(Topo, Tracks->GetDuration()))
199       Записывает в bOK значение true
203   Если (!bOK)
205     Вызывает Session->Shutdown()
206     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
210 Если (MediaSourceChanged || TrackSelectionChanged)
212   Вызывает Tracks->ClearFlags()
```

<a id="sym-474130"></a>

## FWmfMediaPlayer::TickInput

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 217 · function

```
void FWmfMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan)
```

AST · строки 217–229

```
219 Вызывает Tick()
222 Объявляет — TArray<EMediaEvent> OutEvents;
223 Вызывает Session->GetEvents(OutEvents)
225 Перебор — for (const auto& Event : OutEvents)
227   Вызывает EventSink.ReceiveMediaEvent(Event)
```

<a id="sym-474131"></a>

## FWmfMediaPlayer::FlushOnSeekStarted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 232 · function

```
bool FWmfMediaPlayer::FlushOnSeekStarted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 232–235

```
234 Возвращает true
```

<a id="sym-474132"></a>

## FWmfMediaPlayer::FlushOnSeekCompleted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 238 · function

```
bool FWmfMediaPlayer::FlushOnSeekCompleted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 238–241

```
240 Возвращает false
```

<a id="sym-474133"></a>

## FWmfMediaPlayer::GetPlayerFeatureFlag

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 244 · function

```
bool FWmfMediaPlayer::GetPlayerFeatureFlag(EFeatureFlag Flag) const
```

AST · строки 244–253

```
246 Выбор ветви — switch (Flag)
248   Ветка EFeatureFlag::UsePlaybackTimingV2
249   Ветка EFeatureFlag::PlayerUsesInternalFlushOnSeek
250     Возвращает true
252 Возвращает IMediaPlayer::GetPlayerFeatureFlag(Flag)
```

<a id="sym-474134"></a>

## FWmfMediaPlayer::InitializePlayer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 259 · function

```
bool FWmfMediaPlayer::InitializePlayer(const TSharedPtr<FArchive,ESPMode::ThreadSafe> & Archive,const FString & Url,bool Precache,const FMediaPlayerOptions * PlayerOptions)
```

AST · строки 259–295

```
261 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Player %llx: Initializing %ls (archive = %ls, precache = %ls)", this, *Url, Archive.IsValid() ? TEXT("yes") : TEXT("no"), Precache ? TEXT("yes") : TEXT("no"))
263 Объявляет — const auto Settings = GetDefault<UWmfMediaSettings>();
264 Вызывает check(Settings != nullptr)
266 Если (!Session->Initialize(Settings->LowLatency))
268   Возвращает false
271 Записывает в MediaUrl значение Url
273 Объявляет — FMediaPlayerOptions LocalPlayerOptions;
274 Если (PlayerOptions)
276   Записывает в LocalPlayerOptions значение *PlayerOptions
280 Объявляет — const EAsyncExecution Execution = Precache ? EAsyncExecution::Thread : EAsyncExecution::ThreadPool;
282 Вызывает Async(Execution, [Archive, Url, Precache, LocalPlayerOptions, TracksPtr = TWeakPtr<FWmfMediaTracks, ESPMode::ThreadSafe>(Tracks)]() { TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> PinnedTracks = TracksPtr.Pin(); if (PinnedTracks.IsValid()) { TComPtr<IMFMediaSource> MediaSource = WmfMedia::ResolveMediaSource(Archive, Url, Precache); PinnedTracks->Initialize(MediaSource, Url, &LocalPlayerOptions); } })
294 Возвращает true
```

<a id="sym-474135"></a>

## FWmfMediaPlayer::InitializePlayer::__anon557b3dc50102

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.cpp, строка 283 · function

```
FWmfMediaPlayer::InitializePlayer::__anon557b3dc50102()
```

Лямбда AST · строки 283–292

```
282 Захват лямбды — [Archive, Url, Precache, LocalPlayerOptions, TracksPtr = TWeakPtr<FWmfMediaTracks, ESPMode::ThreadSafe>(Tracks)]
284 Объявляет — TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> PinnedTracks = TracksPtr.Pin();
286 Если (PinnedTracks.IsValid())
288   Объявляет — TComPtr<IMFMediaSource> MediaSource = WmfMedia::ResolveMediaSource(Archive, Url, Precache);
290   Вызывает PinnedTracks->Initialize(MediaSource, Url, &LocalPlayerOptions)
```

<a id="sym-474136"></a>

## FWmfMediaPlayer::FWmfMediaPlayer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 38 · prototype

```
FWmfMediaPlayer::FWmfMediaPlayer(IMediaEventSink & InEventSink)
```

[Разбор связанной реализации](symbols-0475.md#sym-474114)

Комментарий исходника

```
Create and initialize a new instance.

@param InEventSink The object that receives media events from this player.
```

<a id="sym-474137"></a>

## FWmfMediaPlayer::~FWmfMediaPlayer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 41 · prototype

```
FWmfMediaPlayer::~FWmfMediaPlayer()
```

[Разбор связанной реализации](symbols-0475.md#sym-474115)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-474138"></a>

## FWmfMediaPlayer::Close

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 47 · prototype

```
void FWmfMediaPlayer::Close()
```

[Разбор связанной реализации](symbols-0475.md#sym-474116)

<a id="sym-474139"></a>

## FWmfMediaPlayer::GetCache

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 48 · prototype

```
IMediaCache & FWmfMediaPlayer::GetCache()
```

[Разбор связанной реализации](symbols-0475.md#sym-474117)

<a id="sym-474140"></a>

## FWmfMediaPlayer::GetControls

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 49 · prototype

```
IMediaControls & FWmfMediaPlayer::GetControls()
```

[Разбор связанной реализации](symbols-0475.md#sym-474118)

<a id="sym-474141"></a>

## FWmfMediaPlayer::GetInfo

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 50 · prototype

```
FString FWmfMediaPlayer::GetInfo() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474119)

<a id="sym-474142"></a>

## FWmfMediaPlayer::GetPlayerPluginGUID

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 51 · prototype

```
FGuid FWmfMediaPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474120)

<a id="sym-474143"></a>

## FWmfMediaPlayer::GetSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 52 · prototype

```
IMediaSamples & FWmfMediaPlayer::GetSamples()
```

[Разбор связанной реализации](symbols-0475.md#sym-474121)

<a id="sym-474144"></a>

## FWmfMediaPlayer::GetStats

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 53 · prototype

```
FString FWmfMediaPlayer::GetStats() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474122)

<a id="sym-474145"></a>

## FWmfMediaPlayer::GetTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 54 · prototype

```
IMediaTracks & FWmfMediaPlayer::GetTracks()
```

[Разбор связанной реализации](symbols-0475.md#sym-474123)

<a id="sym-474146"></a>

## FWmfMediaPlayer::GetUrl

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 55 · prototype

```
FString FWmfMediaPlayer::GetUrl() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474124)

<a id="sym-474147"></a>

## FWmfMediaPlayer::GetView

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 56 · prototype

```
IMediaView & FWmfMediaPlayer::GetView()
```

[Разбор связанной реализации](symbols-0475.md#sym-474125)

<a id="sym-474148"></a>

## FWmfMediaPlayer::Open

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 57 · prototype

```
bool FWmfMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0475.md#sym-474127)

<a id="sym-474149"></a>

## FWmfMediaPlayer::Open

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 58 · prototype

```
bool FWmfMediaPlayer::Open(const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions)
```

[Разбор связанной реализации](symbols-0475.md#sym-474126)

<a id="sym-474150"></a>

## FWmfMediaPlayer::Open

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 59 · prototype

```
bool FWmfMediaPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0475.md#sym-474128)

<a id="sym-474151"></a>

## FWmfMediaPlayer::TickInput

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 61 · prototype

```
void FWmfMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-0475.md#sym-474130)

<a id="sym-474152"></a>

## FWmfMediaPlayer::FlushOnSeekStarted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 63 · prototype

```
bool FWmfMediaPlayer::FlushOnSeekStarted() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474131)

<a id="sym-474153"></a>

## FWmfMediaPlayer::FlushOnSeekCompleted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 64 · prototype

```
bool FWmfMediaPlayer::FlushOnSeekCompleted() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474132)

<a id="sym-474154"></a>

## FWmfMediaPlayer::GetPlayerFeatureFlag

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 65 · prototype

```
bool FWmfMediaPlayer::GetPlayerFeatureFlag(EFeatureFlag flag) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474133)

<a id="sym-474155"></a>

## FWmfMediaPlayer::InitializePlayer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 77 · prototype

```
bool FWmfMediaPlayer::InitializePlayer(const TSharedPtr<FArchive,ESPMode::ThreadSafe> & Archive,const FString & Url,bool Precache,const FMediaPlayerOptions * PlayerOptions)
```

[Разбор связанной реализации](symbols-0475.md#sym-474134)

Комментарий исходника

```
Initialize the native AvPlayer instance.

@param Archive The archive being used as a media source (optional).
@param Url The media URL being opened.
@param Precache Whether to precache media into RAM if InURL is a local file.
@return true on success, false otherwise.
```

<a id="sym-474156"></a>

## FWmfMediaPlayer::Tick

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaPlayer.h, строка 81 · prototype

```
void FWmfMediaPlayer::Tick()
```

[Разбор связанной реализации](symbols-0475.md#sym-474129)

Комментарий исходника

```
Tick the player.
```

<a id="sym-474157"></a>

## FWmfMediaTextureSample::FWmfMediaTextureSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 24 · function

```
FWmfMediaTextureSample::FWmfMediaTextureSample()
```

AST · строки 24–32

```
25 Инициализирует — : Dim(FIntPoint::ZeroValue) , Duration(FTimespan::Zero()) , OutputDim(FIntPoint::ZeroValue) , SampleFormat(EMediaTextureSampleFormat::Undefined) , Time(FTimespan::Zero()) , bIsBufferExternal(false) , Stride(0)
32 Пустое тело функции.
```

<a id="sym-474158"></a>

## FWmfMediaTextureSample::~FWmfMediaTextureSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 35 · prototype

```
FWmfMediaTextureSample::~FWmfMediaTextureSample()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-474159"></a>

## FWmfMediaTextureSample::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 51 · function

```
bool FWmfMediaTextureSample::Initialize(const void * InBuffer,uint32 InSize,const FIntPoint & InDim,const FIntPoint & InOutputDim,EMediaTextureSampleFormat InSampleFormat,uint32 InStride,FMediaTimeStamp InTime,FTimespan InDuration)
```

AST · строки 51–82

```
61 Если ((InBuffer == nullptr) || (InSampleFormat == EMediaTextureSampleFormat::Undefined) || (InSize == 0) || (InStride == 0))
63   Возвращает false
66 Если ((InStride * InDim.Y) > InSize)
68   Возвращает false
71 Вызывает Buffer.Reset(InSize)
72 Вызывает Buffer.Append((uint8*)InBuffer, InSize)
74 Записывает в Duration значение InDuration
75 Записывает в Dim значение InDim
76 Записывает в OutputDim значение InOutputDim
77 Записывает в SampleFormat значение InSampleFormat
78 Записывает в Stride значение InStride
79 Записывает в Time значение InTime
81 Возвращает true
```

<a id="sym-474160"></a>

## FWmfMediaTextureSample::InitializeExternal

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 97 · function

```
bool FWmfMediaTextureSample::InitializeExternal(TArray<uint8> * InBuffer,const FIntPoint & InDim,const FIntPoint & InOutputDim,EMediaTextureSampleFormat InSampleFormat,uint32 InStride,FMediaTimeStamp InTime,FTimespan InDuration)
```

AST · строки 97–128

```
106 Если (InBuffer == nullptr)
108   Возвращает false
111 Объявляет — uint32 InSize = InBuffer->Num();
113 Если ((InSampleFormat == EMediaTextureSampleFormat::Undefined) || (InSize == 0) || (InStride == 0))
115   Возвращает false
118 Записывает в Buffer значение MoveTemp(*InBuffer)
120 Записывает в Duration значение InDuration
121 Записывает в Dim значение InDim
122 Записывает в OutputDim значение InOutputDim
123 Записывает в SampleFormat значение InSampleFormat
124 Записывает в Stride значение InStride
125 Записывает в Time значение InTime
126 Записывает в bIsBufferExternal значение true
127 Возвращает true
```

<a id="sym-474161"></a>

## FWmfMediaTextureSample::IsBufferExternal

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 135 · function

```
bool FWmfMediaTextureSample::IsBufferExternal() const
```

AST · строки 135–135

```
135 Возвращает bIsBufferExternal
```

<a id="sym-474162"></a>

## FWmfMediaTextureSample::GetBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 141 · function

```
const void * FWmfMediaTextureSample::GetBuffer()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает Buffer.GetData()
```

<a id="sym-474163"></a>

## FWmfMediaTextureSample::GetDim

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 146 · function

```
FIntPoint FWmfMediaTextureSample::GetDim() const
```

AST · строки 146–149

```
148 Возвращает Dim
```

<a id="sym-474164"></a>

## FWmfMediaTextureSample::GetDuration

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 151 · function

```
FTimespan FWmfMediaTextureSample::GetDuration() const
```

AST · строки 151–154

```
153 Возвращает Duration
```

<a id="sym-474165"></a>

## FWmfMediaTextureSample::GetFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 156 · function

```
EMediaTextureSampleFormat FWmfMediaTextureSample::GetFormat() const
```

AST · строки 156–159

```
158 Возвращает SampleFormat
```

<a id="sym-474166"></a>

## FWmfMediaTextureSample::GetOutputDim

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 161 · function

```
FIntPoint FWmfMediaTextureSample::GetOutputDim() const
```

AST · строки 161–164

```
163 Возвращает OutputDim
```

<a id="sym-474167"></a>

## FWmfMediaTextureSample::GetStride

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 166 · function

```
uint32 FWmfMediaTextureSample::GetStride() const
```

AST · строки 166–169

```
168 Возвращает Stride
```

<a id="sym-474168"></a>

## FWmfMediaTextureSample::GetTexture

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 172 · function

```
FRHITexture * FWmfMediaTextureSample::GetTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 172–175

```
174 Возвращает nullptr
```

<a id="sym-474169"></a>

## FWmfMediaTextureSample::GetTime

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 178 · function

```
FMediaTimeStamp FWmfMediaTextureSample::GetTime() const
```

AST · строки 178–181

```
180 Возвращает Time
```

<a id="sym-474170"></a>

## FWmfMediaTextureSample::IsCacheable

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 183 · function

```
bool FWmfMediaTextureSample::IsCacheable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 183–186

```
185 Возвращает true
```

<a id="sym-474171"></a>

## FWmfMediaTextureSample::IsOutputSrgb

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 188 · function

```
bool FWmfMediaTextureSample::IsOutputSrgb() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 188–191

```
190 Возвращает true
```

<a id="sym-474172"></a>

## FWmfMediaTextureSample::ShutdownPoolable

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTextureSample.h, строка 193 · function

```
void FWmfMediaTextureSample::ShutdownPoolable()
```

AST · строки 193–200

```
195 Если (bIsBufferExternal)
197   Вызывает WmfMediaDecoder::ReturnExternalBuffer(Buffer)
198   Записывает в bIsBufferExternal значение false
```

<a id="sym-474173"></a>

## FWmfMediaTracks::FWmfMediaTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 47 · function

```
FWmfMediaTracks::FWmfMediaTracks()
```

AST · строки 47–60

```
48 Инициализирует — : AudioSamplePool(new FWmfMediaAudioSamplePool) , MediaSourceChanged(false) , SelectedAudioTrack(INDEX_NONE) , SelectedCaptionTrack(INDEX_NONE) , SelectedMetadataTrack(INDEX_NONE) , SelectedVideoTrack(INDEX_NONE) , SelectionChanged(false) , bVideoTrackRequestedHardwareAcceleration(false) , VideoSamplePool(nullptr) , VideoHardwareVideoDecodingSamplePool(nullptr) , SessionState(EMediaState::Closed) , Session(nullptr)
60 Пустое тело функции.
```

<a id="sym-474174"></a>

## FWmfMediaTracks::~FWmfMediaTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 63 · function

```
FWmfMediaTracks::~FWmfMediaTracks()
```

AST · строки 63–72

```
65 Вызывает Shutdown()
67 Операция — delete AudioSamplePool
68 Записывает в AudioSamplePool значение nullptr
70 Операция — delete VideoSamplePool
71 Записывает в VideoSamplePool значение nullptr
```

<a id="sym-474175"></a>

## FWmfMediaTracks::AppendStats

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 78 · function

```
void FWmfMediaTracks::AppendStats(FString & OutStats) const
```

AST · строки 78–113

```
80 Объявляет — FScopeLock Lock(&CriticalSection);
83 Обновляет OutStats операцией += с TEXT("Audio Tracks\n")
85 Если (AudioTracks.Num() == 0)
87   Обновляет OutStats операцией += с TEXT("\tnone\n")
89 Иначе
91   Перебор — for (const FTrack& Track : AudioTracks)
93     Обновляет OutStats операцией += с FString::Printf(TEXT("\t%s\n"), *Track.DisplayName.ToString())
94     Обновляет OutStats операцией += с TEXT("\t\tNot implemented yet")
99 Обновляет OutStats операцией += с TEXT("Video Tracks\n")
101 Если (VideoTracks.Num() == 0)
103   Обновляет OutStats операцией += с TEXT("\tnone\n")
105 Иначе
107   Перебор — for (const FTrack& Track : VideoTracks)
109     Обновляет OutStats операцией += с FString::Printf(TEXT("\t%s\n"), *Track.DisplayName.ToString())
110     Обновляет OutStats операцией += с TEXT("\t\tNot implemented yet")
```

<a id="sym-474176"></a>

## FWmfMediaTracks::ClearFlags

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 116 · function

```
void FWmfMediaTracks::ClearFlags()
```

AST · строки 116–122

```
118 Объявляет — FScopeLock Lock(&CriticalSection);
120 Записывает в MediaSourceChanged значение false
121 Записывает в SelectionChanged значение false
```

<a id="sym-474177"></a>

## FWmfMediaTracks::CreateTopology

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 125 · function

```
TComPtr<IMFTopology> FWmfMediaTracks::CreateTopology()
```

AST · строки 125–198

```
127 Объявляет — FScopeLock Lock(&CriticalSection);
130 Если (MediaSource == NULL)
132   Возвращает NULL
135 Если ((SelectedAudioTrack == INDEX_NONE) && (SelectedCaptionTrack == INDEX_NONE) && (SelectedMetadataTrack == INDEX_NONE) && (SelectedVideoTrack == INDEX_NONE))
140   Возвращает NULL
144 Объявляет — TComPtr<IMFTopology> Topology;
146 Объявляет — const HRESULT Result = ::MFCreateTopology(&Topology);
148 Если (FAILED(Result))
150   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to create playback topology: %ls", this, *WmfMedia::ResultToString(Result))
151   Возвращает NULL
156 Объявляет — bool TracksAdded = false;
157 Записывает в bVideoTrackRequestedHardwareAcceleration значение false
159 Если (AudioTracks.IsValidIndex(SelectedAudioTrack))
161   Обновляет TracksAdded операцией |= с AddTrackToTopology(AudioTracks[SelectedAudioTrack], *Topology)
164 Если (CaptionTracks.IsValidIndex(SelectedCaptionTrack))
166   Обновляет TracksAdded операцией |= с AddTrackToTopology(CaptionTracks[SelectedCaptionTrack], *Topology)
169 Если (MetadataTracks.IsValidIndex(SelectedMetadataTrack))
171   Обновляет TracksAdded операцией |= с AddTrackToTopology(MetadataTracks[SelectedMetadataTrack], *Topology)
174 Если (VideoTracks.IsValidIndex(SelectedVideoTrack))
176   Обновляет TracksAdded операцией |= с AddTrackToTopology(VideoTracks[SelectedVideoTrack], *Topology)
179 Если (!TracksAdded)
181   Возвращает NULL
184 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Created playback topology %p (media source %p)", this, Topology.Get(), MediaSource.Get())
186 Объявляет — const UWmfMediaSettings* WmfMediaSettings = GetDefault<UWmfMediaSettings>();
187 Если (WmfMediaSettings->HardwareAcceleratedVideoDecoding || WmfMediaSettings->bAreHardwareAcceleratedCodecRegistered)
190   Объявляет — WmfMediaTopologyLoader MediaTopologyLoader;
191   Объявляет — bool bHardwareAccelerated = MediaTopologyLoader.EnableHardwareAcceleration(Topology) || bVideoTrackRequestedHardwareAcceleration;
193   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Video (media source %p) will be decoded on %ls", this, MediaSource.Get(), bHardwareAccelerated ? TEXT("GPU") : TEXT("CPU"))
194   Обновляет Info операцией += с FString::Printf(TEXT("Video decoded on %s\n"), bHardwareAccelerated ? TEXT("GPU") : TEXT("CPU"))
197 Возвращает Topology
```

<a id="sym-474178"></a>

## FWmfMediaTracks::GetDuration

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 201 · function

```
FTimespan FWmfMediaTracks::GetDuration() const
```

AST · строки 201–223

```
203 Объявляет — FScopeLock Lock(&CriticalSection);
205 Если (PresentationDescriptor == NULL)
207   Возвращает FTimespan::Zero()
210 Объявляет — UINT64 PresentationDuration = 0;
211 Объявляет — HRESULT Result = PresentationDescriptor->GetUINT64(MF_PD_DURATION, &PresentationDuration);
212 Если (SUCCEEDED(Result) == false)
216   Возвращает FTimespan::MaxValue()
220 Обновляет PresentationDuration операцией -= с 10000
222 Возвращает FTimespan(PresentationDuration)
```

<a id="sym-474179"></a>

## FWmfMediaTracks::GetFlags

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 226 · function

```
void FWmfMediaTracks::GetFlags(bool & OutMediaSourceChanged,bool & OutSelectionChanged) const
```

AST · строки 226–232

```
228 Объявляет — FScopeLock Lock(&CriticalSection);
230 Записывает в OutMediaSourceChanged значение MediaSourceChanged
231 Записывает в OutSelectionChanged значение SelectionChanged
```

<a id="sym-474180"></a>

## FWmfMediaTracks::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 235 · function

```
void FWmfMediaTracks::Initialize(IMFMediaSource * InMediaSource,const FString & Url,const FMediaPlayerOptions * PlayerOptions)
```

AST · строки 235–310

```
237 Вызывает Shutdown()
239 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks: %p: Initializing (media source %p)", this, InMediaSource)
241 Объявляет — FScopeLock Lock(&CriticalSection);
243 Записывает в MediaSourceChanged значение true
244 Записывает в SelectionChanged значение true
246 Если (InMediaSource == NULL)
248   Завершает вызов без значения
252 Объявляет — TComPtr<IMFPresentationDescriptor> NewPresentationDescriptor;
254 Объявляет — const HRESULT Result = InMediaSource->CreatePresentationDescriptor(&NewPresentationDescriptor);
256 Если (FAILED(Result))
258   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to create presentation descriptor: %ls", this, *WmfMedia::ResultToString(Result))
259   Завершает вызов без значения
264 Объявляет — DWORD StreamCount = 0;
266 Объявляет — const HRESULT Result = NewPresentationDescriptor->GetStreamDescriptorCount(&StreamCount);
268 Если (FAILED(Result))
270   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to get stream count: %ls", this, *WmfMedia::ResultToString(Result))
271   Завершает вызов без значения
274 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Found %i streams", this, StreamCount)
278 Записывает в MediaSource значение InMediaSource
279 Записывает в SourceUrl значение Url
281 Записывает в PresentationDescriptor значение NewPresentationDescriptor
282 Записывает в CachedDuration значение GetDuration()
285 Объявляет — bool IsVideoDevice = Url.StartsWith(TEXT("vidcap://"));
286 Объявляет — bool AllStreamsAdded = true;
288 Цикл — for (int32 StreamIndex = StreamCount - 1; StreamIndex >= 0; --StreamIndex)
290   Обновляет AllStreamsAdded операцией &= с AddStreamToTracks(StreamIndex, IsVideoDevice, Info)
291   Обновляет Info операцией += с TEXT("\n")
294 Если (!AllStreamsAdded)
296   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Not all available streams were added to the track collection", this)
300 Объявляет — FMediaPlayerTrackOptions TrackOptions;
301 Если (PlayerOptions && PlayerOptions->TrackSelection == EMediaPlayerOptionTrackSelectMode::UseTrackOptionIndices)
303   Записывает в TrackOptions значение PlayerOptions->Tracks
306 Вызывает SelectTrack(EMediaTrackType::Audio, TrackOptions.Audio)
307 Вызывает SelectTrack(EMediaTrackType::Caption, TrackOptions.Caption)
308 Вызывает SelectTrack(EMediaTrackType::Metadata, TrackOptions.Metadata)
309 Вызывает SelectTrack(EMediaTrackType::Video, TrackOptions.Video)
```

<a id="sym-474181"></a>

## FWmfMediaTracks::ReInitialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 312 · function

```
void FWmfMediaTracks::ReInitialize()
```

AST · строки 312–333

```
314 Если (MediaSource != NULL)
316   Объявляет — TComPtr<IMFMediaSource> lMediaSource = WmfMedia::ResolveMediaSource(nullptr, SourceUrl, false);
318   Объявляет — int32 lTrack = GetSelectedTrack(EMediaTrackType::Video);
319   Объявляет — int32 lFormat = GetTrackFormat(EMediaTrackType::Video, lTrack);
320   Объявляет — int32 aTrack = GetSelectedTrack(EMediaTrackType::Audio);
321   Объявляет — int32 aFormat = GetTrackFormat(EMediaTrackType::Audio, aTrack);
322   Объявляет — int32 cTrack = GetSelectedTrack(EMediaTrackType::Caption);
323   Объявляет — int32 cFormat = GetTrackFormat(EMediaTrackType::Caption, cTrack);
325   Вызывает Initialize(lMediaSource, SourceUrl, nullptr)
326   Вызывает SetTrackFormat(EMediaTrackType::Video, lTrack, lFormat)
327   Вызывает SelectTrack(EMediaTrackType::Video, lTrack)
328   Вызывает SetTrackFormat(EMediaTrackType::Audio, aTrack, aFormat)
329   Вызывает SelectTrack(EMediaTrackType::Audio, aTrack)
330   Вызывает SetTrackFormat(EMediaTrackType::Caption, cTrack, cFormat)
331   Вызывает SelectTrack(EMediaTrackType::Caption, cTrack)
```

<a id="sym-474182"></a>

## FWmfMediaTracks::Shutdown

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 335 · function

```
void FWmfMediaTracks::Shutdown()
```

AST · строки 335–377

```
337 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks: %p: Shutting down (media source %p)", this, MediaSource.Get())
339 Объявляет — FScopeLock Lock(&CriticalSection);
341 Вызывает AudioSamplePool->Reset()
342 Если (VideoSamplePool)
344   Вызывает VideoSamplePool->Reset()
346 Если (VideoHardwareVideoDecodingSamplePool)
348   Вызывает VideoHardwareVideoDecodingSamplePool->Reset()
350 Записывает в MediaStreamSink значение nullptr
352 Записывает в SelectedAudioTrack значение INDEX_NONE
353 Записывает в SelectedCaptionTrack значение INDEX_NONE
354 Записывает в SelectedMetadataTrack значение INDEX_NONE
355 Записывает в SelectedVideoTrack значение INDEX_NONE
357 Вызывает AudioTracks.Empty()
358 Вызывает MetadataTracks.Empty()
359 Вызывает CaptionTracks.Empty()
360 Вызывает VideoTracks.Empty()
362 Вызывает Info.Empty()
364 Если (MediaSource != NULL)
366   Вызывает MediaSource->Shutdown()
367   Вызывает MediaSource.Reset()
370 Вызывает PresentationDescriptor.Reset()
372 Записывает в MediaSourceChanged значение false
373 Записывает в SelectionChanged значение false
375 Записывает в SeekIndex значение 0
376 Записывает в LoopIndex значение 0
```

<a id="sym-474183"></a>

## FWmfMediaTracks::SetSessionState

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 379 · function

```
void FWmfMediaTracks::SetSessionState(EMediaState InState)
```

AST · строки 379–383

```
381 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "FWmfMediaTracks::SetSessionState %d", int(InState))
382 Записывает в SessionState значение InState
```

<a id="sym-474184"></a>

## FWmfMediaTracks::SeekStarted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 386 · function

```
void FWmfMediaTracks::SeekStarted(const FTimespan & InTime,int32 InNewSequenceIndex)
```

AST · строки 386–400

```
388 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "FWmfMediaTracks::SeekStarted %f", InTime.GetTotalSeconds())
391 Объявляет — FScopeLock Lock(&CriticalSection);
392 Записывает в SeekIndex значение InNewSequenceIndex
393 Записывает в LoopIndex значение 0
396 Если (MediaStreamSink)
398   Вызывает MediaStreamSink->OnSeekStarted()
```

<a id="sym-474185"></a>

## FWmfMediaTracks::LoopStarted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 402 · function

```
void FWmfMediaTracks::LoopStarted(float SessionRate)
```

AST · строки 402–421

```
404 Объявляет — FScopeLock Lock(&CriticalSection);
406 Если (SessionRate >= 0.0f)
408   Операция — ++LoopIndex
410 Иначе
412   Операция — --LoopIndex
416 Если (MediaStreamSink)
419   Вызывает MediaStreamSink->OnSeekStarted()
```

<a id="sym-474186"></a>

## FWmfMediaTracks::SessionEnded

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 424 · function

```
void FWmfMediaTracks::SessionEnded()
```

AST · строки 424–430

```
426 Если (MediaStreamSink)
428   Вызывает MediaStreamSink->OnSessionEnded()
```

<a id="sym-474187"></a>

## FWmfMediaTracks::RequestMoreVideoDataFromStreamSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 433 · function

```
void FWmfMediaTracks::RequestMoreVideoDataFromStreamSink()
```

AST · строки 433–439

```
435 Если (MediaStreamSink)
437   Вызывает MediaStreamSink->OnRequestMoreData()
```

<a id="sym-474188"></a>

## FWmfMediaTracks::ExecuteOnceMediaStreamSinkHasNoPendingRequests

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 442 · function

```
bool FWmfMediaTracks::ExecuteOnceMediaStreamSinkHasNoPendingRequests(TFunction<void ()> && ExecuteOnIdle)
```

AST · строки 442–449

```
444 Если (MediaStreamSink)
446   Возвращает MediaStreamSink->ExecuteOnceNoPendingRequests(MoveTemp(ExecuteOnIdle))
448 Возвращает false
```

<a id="sym-474189"></a>

## FWmfMediaTracks::FetchAudio

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 454 · function

```
bool FWmfMediaTracks::FetchAudio(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 454–478

```
456 Объявляет — TSharedPtr<IMediaAudioSample, ESPMode::ThreadSafe> Sample;
458 Если (!AudioSampleQueue.Peek(Sample))
460   Возвращает false
463 Объявляет — const FMediaTimeStamp SampleTime = Sample->GetTime();
465 Если (!TimeRange.Overlaps(TRange<FMediaTimeStamp>(SampleTime, SampleTime + Sample->GetDuration())))
467   Возвращает false
470 Если (!AudioSampleQueue.Dequeue(Sample))
472   Возвращает false
475 Записывает в OutSample значение Sample
477 Возвращает true
```

<a id="sym-474190"></a>

## FWmfMediaTracks::FetchCaption

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 481 · function

```
bool FWmfMediaTracks::FetchCaption(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 481–505

```
483 Объявляет — TSharedPtr<IMediaOverlaySample, ESPMode::ThreadSafe> Sample;
485 Если (!CaptionSampleQueue.Peek(Sample))
487   Возвращает false
490 Объявляет — const FMediaTimeStamp SampleTime = Sample->GetTime();
492 Если (!TimeRange.Overlaps(TRange<FMediaTimeStamp>(SampleTime, SampleTime + Sample->GetDuration())))
494   Возвращает false
497 Если (!CaptionSampleQueue.Dequeue(Sample))
499   Возвращает false
502 Записывает в OutSample значение Sample
504 Возвращает true
```

<a id="sym-474191"></a>

## FWmfMediaTracks::FetchMetadata

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 508 · function

```
bool FWmfMediaTracks::FetchMetadata(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 508–532

```
510 Объявляет — TSharedPtr<IMediaBinarySample, ESPMode::ThreadSafe> Sample;
512 Если (!MetadataSampleQueue.Peek(Sample))
514   Возвращает false
517 Объявляет — const FMediaTimeStamp SampleTime = Sample->GetTime();
519 Если (!TimeRange.Overlaps(TRange<FMediaTimeStamp>(SampleTime, SampleTime + Sample->GetDuration())))
521   Возвращает false
524 Если (!MetadataSampleQueue.Dequeue(Sample))
526   Возвращает false
529 Записывает в OutSample значение Sample
531 Возвращает true
```

<a id="sym-474192"></a>

## FWmfMediaTracks::FetchVideo

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 535 · function

```
bool FWmfMediaTracks::FetchVideo(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 535–561

```
537 Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> Sample;
539 Если (!VideoSampleQueue.Peek(Sample))
541   Возвращает false
544 Объявляет — const FMediaTimeStamp SampleTime = Sample->GetTime();
546 Если (!TimeRange.Overlaps(TRange<FMediaTimeStamp>(SampleTime, SampleTime + Sample->GetDuration())))
548   Возвращает false
551 Вызывает Session->RequestMoreVideoData()
553 Если (!VideoSampleQueue.Dequeue(Sample))
555   Возвращает false
558 Записывает в OutSample значение Sample
560 Возвращает true
```

<a id="sym-474193"></a>

## FWmfMediaTracks::FlushSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 564 · function

```
void FWmfMediaTracks::FlushSamples()
```

AST · строки 564–587

```
566 Вызывает Session->EnqueueWorkItem(FWmfMediaSession::FWorkItem([this](TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FWmfMediaSession::FBaseWorkItemState* BaseState) -> FWmfMediaSession::EWorkItemResult { { FScopeLock Lock(&CriticalSection); UE_LOGF(LogWmfMedia, VeryVerbose, "FWmfMediaTracks::FlushSamples"); AudioSampleQueue.RequestFlush(); CaptionSampleQueue.RequestFlush(); MetadataSampleQueue.RequestFlush(); VideoSampleQueue.RequestFlush(); SeekIndex = 0; LoopIndex = 0; NextMinSequenceIndex.Reset(); } Session->Flush(); return FWmfMediaSession::EWorkItemResult::Done; }))
```

<a id="sym-474194"></a>

## FWmfMediaTracks::FlushSamples::__anon911ffc000102

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 567 · function

```
FWmfMediaSession::EWorkItemResult FWmfMediaTracks::FlushSamples::__anon911ffc000102(TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FWmfMediaSession::FBaseWorkItemState* BaseState)
```

Лямбда AST · строки 567–586

```
566 Захват лямбды — [this]
569 Объявляет — FScopeLock Lock(&CriticalSection);
571 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "FWmfMediaTracks::FlushSamples")
573 Вызывает AudioSampleQueue.RequestFlush()
574 Вызывает CaptionSampleQueue.RequestFlush()
575 Вызывает MetadataSampleQueue.RequestFlush()
576 Вызывает VideoSampleQueue.RequestFlush()
578 Записывает в SeekIndex значение 0
579 Записывает в LoopIndex значение 0
580 Вызывает NextMinSequenceIndex.Reset()
583 Вызывает Session->Flush()
585 Возвращает FWmfMediaSession::EWorkItemResult::Done
```

<a id="sym-474195"></a>

## FWmfMediaTracks::FetchBestVideoSampleForTimeRange

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 590 · function

```
IMediaSamples::EFetchBestSampleResult FWmfMediaTracks::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bReverse,bool bConsistentResult)
```

AST · строки 590–599

```
592 Объявляет — EMediaSampleQueueFetchResult FetchRes = VideoSampleQueue.FetchBestSampleForTimeRange(TimeRange, OutSample, bReverse, bConsistentResult);
593 Объявляет — EFetchBestSampleResult Ret = FetchRes == EMediaSampleQueueFetchResult::Found ? EFetchBestSampleResult::Ok : FetchRes == EMediaSampleQueueFetchResult::None ? EFetchBestSampleResult::NoSample : EFetchBestSampleResult::PurgedToEmpty;
596 Вызывает Session->RequestMoreVideoData()
598 Возвращает Ret
```

<a id="sym-474196"></a>

## FWmfMediaTracks::SetMinExpectedNextSequenceIndex

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 601 · function

```
void FWmfMediaTracks::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

AST · строки 601–620

```
603 Объявляет — FScopeLock Lock(&CriticalSection);
604 Если (!InNextSequenceIndex.IsSet())
606   Вызывает NextMinSequenceIndex.Reset()
607   Завершает вызов без значения
609 Если (NextMinSequenceIndex == InNextSequenceIndex)
611   Завершает вызов без значения
613 Записывает в NextMinSequenceIndex значение InNextSequenceIndex
614 Объявляет — int32 nsi = InNextSequenceIndex.GetValue();
616 Вызывает AudioSampleQueue.PurgeUntilSequenceIndex(nsi)
617 Вызывает MetadataSampleQueue.PurgeUntilSequenceIndex(nsi)
618 Вызывает CaptionSampleQueue.PurgeUntilSequenceIndex(nsi)
619 Вызывает VideoSampleQueue.PurgeUntilSequenceIndex(nsi)
```

<a id="sym-474197"></a>

## FWmfMediaTracks::PeekVideoSampleTime

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 623 · function

```
bool FWmfMediaTracks::PeekVideoSampleTime(FMediaTimeStamp & TimeStamp)
```

AST · строки 623–636

```
625 Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> Sample;
627 Объявляет — bool Ret = VideoSampleQueue.Peek(Sample);
629 Вызывает Session->RequestMoreVideoData()
631 Если (Ret)
633   Записывает в TimeStamp значение Sample->GetTime()
635 Возвращает Ret
```

<a id="sym-474198"></a>

## FWmfMediaTracks::DiscardVideoSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 638 · function

```
bool FWmfMediaTracks::DiscardVideoSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Возвращает результат VideoSampleQueue.Discard с аргументами TimeRange, bReverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–641

```
640 Возвращает VideoSampleQueue.Discard(TimeRange, bReverse)
```

<a id="sym-474199"></a>

## FWmfMediaTracks::DiscardAudioSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 643 · function

```
bool FWmfMediaTracks::DiscardAudioSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Возвращает результат AudioSampleQueue.Discard с аргументами TimeRange, bReverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает AudioSampleQueue.Discard(TimeRange, bReverse)
```

<a id="sym-474200"></a>

## FWmfMediaTracks::DiscardCaptionSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 648 · function

```
bool FWmfMediaTracks::DiscardCaptionSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Возвращает результат CaptionSampleQueue.Discard с аргументами TimeRange, bReverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–651

```
650 Возвращает CaptionSampleQueue.Discard(TimeRange, bReverse)
```

<a id="sym-474201"></a>

## FWmfMediaTracks::DiscardMetadataSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 653 · function

```
bool FWmfMediaTracks::DiscardMetadataSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Возвращает результат MetadataSampleQueue.Discard с аргументами TimeRange, bReverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–656

```
655 Возвращает MetadataSampleQueue.Discard(TimeRange, bReverse)
```

<a id="sym-474202"></a>

## FWmfMediaTracks::GetAudioTrackFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 661 · function

```
bool FWmfMediaTracks::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

AST · строки 661–678

```
663 Объявляет — FScopeLock Lock(&CriticalSection);
665 Объявляет — const FFormat* Format = GetAudioFormat(TrackIndex, FormatIndex);
667 Если (Format == nullptr)
669   Возвращает false
672 Записывает в OutFormat.BitsPerSample значение Format->Audio.BitsPerSample
673 Записывает в OutFormat.NumChannels значение Format->Audio.NumChannels
674 Записывает в OutFormat.SampleRate значение Format->Audio.SampleRate
675 Записывает в OutFormat.TypeName значение Format->TypeName
677 Возвращает true
```

<a id="sym-474203"></a>

## FWmfMediaTracks::GetNumTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 681 · function

```
int32 FWmfMediaTracks::GetNumTracks(EMediaTrackType TrackType) const
```

AST · строки 681–704

```
683 Объявляет — FScopeLock Lock(&CriticalSection);
685 Выбор ветви — switch (TrackType)
687   Ветка EMediaTrackType::Audio
688     Возвращает AudioTracks.Num()
690   Ветка EMediaTrackType::Metadata
691     Возвращает MetadataTracks.Num()
693   Ветка EMediaTrackType::Caption
694     Возвращает CaptionTracks.Num()
696   Ветка EMediaTrackType::Video
697     Возвращает VideoTracks.Num()
699   Ветка default
700     Выходит из ближайшего цикла или switch — break;
703 Возвращает 0
```

<a id="sym-474204"></a>

## FWmfMediaTracks::GetNumTrackFormats

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 707 · function

```
int32 FWmfMediaTracks::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 707–746

```
709 Объявляет — FScopeLock Lock(&CriticalSection);
711 Выбор ветви — switch (TrackType)
713   Ветка EMediaTrackType::Audio
714     Если (AudioTracks.IsValidIndex(TrackIndex))
716       Возвращает AudioTracks[TrackIndex].Formats.Num()
718     Выходит из ближайшего цикла или switch — break;
720   Ветка EMediaTrackType::Metadata
721     Если (MetadataTracks.IsValidIndex(TrackIndex))
723       Возвращает 1
725     Выходит из ближайшего цикла или switch — break;
727   Ветка EMediaTrackType::Caption
728     Если (CaptionTracks.IsValidIndex(TrackIndex))
730       Возвращает 1
732     Выходит из ближайшего цикла или switch — break;
734   Ветка EMediaTrackType::Video
735     Если (VideoTracks.IsValidIndex(TrackIndex))
737       Возвращает VideoTracks[TrackIndex].Formats.Num()
739     Выходит из ближайшего цикла или switch — break;
741   Ветка default
742     Выходит из ближайшего цикла или switch — break;
745 Возвращает 0
```

<a id="sym-474205"></a>

## FWmfMediaTracks::GetSelectedTrack

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 749 · function

```
int32 FWmfMediaTracks::GetSelectedTrack(EMediaTrackType TrackType) const
```

AST · строки 749–770

```
751 Выбор ветви — switch (TrackType)
753   Ветка EMediaTrackType::Audio
754     Возвращает SelectedAudioTrack
756   Ветка EMediaTrackType::Caption
757     Возвращает SelectedCaptionTrack
759   Ветка EMediaTrackType::Metadata
760     Возвращает SelectedMetadataTrack
762   Ветка EMediaTrackType::Video
763     Возвращает SelectedVideoTrack
765   Ветка default
766     Выходит из ближайшего цикла или switch — break;
769 Возвращает INDEX_NONE
```

<a id="sym-474206"></a>

## FWmfMediaTracks::GetTrackDisplayName

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 773 · function

```
FText FWmfMediaTracks::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 773–812

```
775 Объявляет — FScopeLock Lock(&CriticalSection);
777 Выбор ветви — switch (TrackType)
779   Ветка EMediaTrackType::Audio
780     Если (AudioTracks.IsValidIndex(TrackIndex))
782       Возвращает AudioTracks[TrackIndex].DisplayName
784     Выходит из ближайшего цикла или switch — break;
786   Ветка EMediaTrackType::Metadata
787     Если (MetadataTracks.IsValidIndex(TrackIndex))
789       Возвращает MetadataTracks[TrackIndex].DisplayName
791     Выходит из ближайшего цикла или switch — break;
793   Ветка EMediaTrackType::Caption
794     Если (CaptionTracks.IsValidIndex(TrackIndex))
796       Возвращает CaptionTracks[TrackIndex].DisplayName
798     Выходит из ближайшего цикла или switch — break;
800   Ветка EMediaTrackType::Video
801     Если (VideoTracks.IsValidIndex(TrackIndex))
803       Возвращает VideoTracks[TrackIndex].DisplayName
805     Выходит из ближайшего цикла или switch — break;
807   Ветка default
808     Выходит из ближайшего цикла или switch — break;
811 Возвращает FText::GetEmpty()
```

<a id="sym-474207"></a>

## FWmfMediaTracks::GetTrackFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 815 · function

```
int32 FWmfMediaTracks::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 815–821

```
817 Объявляет — FScopeLock Lock(&CriticalSection);
819 Объявляет — const FTrack* Track = GetTrack(TrackType, TrackIndex);
820 Возвращает (Track != nullptr) ? Track->SelectedFormat : INDEX_NONE
```

<a id="sym-474208"></a>

## FWmfMediaTracks::GetTrackLanguage

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 824 · function

```
FString FWmfMediaTracks::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 824–863

```
826 Объявляет — FScopeLock Lock(&CriticalSection);
828 Выбор ветви — switch (TrackType)
830   Ветка EMediaTrackType::Audio
831     Если (AudioTracks.IsValidIndex(TrackIndex))
833       Возвращает AudioTracks[TrackIndex].Language
835     Выходит из ближайшего цикла или switch — break;
837   Ветка EMediaTrackType::Metadata
838     Если (MetadataTracks.IsValidIndex(TrackIndex))
840       Возвращает MetadataTracks[TrackIndex].Language
842     Выходит из ближайшего цикла или switch — break;
844   Ветка EMediaTrackType::Caption
845     Если (CaptionTracks.IsValidIndex(TrackIndex))
847       Возвращает CaptionTracks[TrackIndex].Language
849     Выходит из ближайшего цикла или switch — break;
851   Ветка EMediaTrackType::Video
852     Если (VideoTracks.IsValidIndex(TrackIndex))
854       Возвращает VideoTracks[TrackIndex].Language
856     Выходит из ближайшего цикла или switch — break;
858   Ветка default
859     Выходит из ближайшего цикла или switch — break;
862 Возвращает FString()
```

<a id="sym-474209"></a>

## FWmfMediaTracks::GetTrackName

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 866 · function

```
FString FWmfMediaTracks::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 866–905

```
868 Объявляет — FScopeLock Lock(&CriticalSection);
870 Выбор ветви — switch (TrackType)
872   Ветка EMediaTrackType::Audio
873     Если (AudioTracks.IsValidIndex(TrackIndex))
875       Возвращает AudioTracks[TrackIndex].Name
877     Выходит из ближайшего цикла или switch — break;
879   Ветка EMediaTrackType::Metadata
880     Если (MetadataTracks.IsValidIndex(TrackIndex))
882       Возвращает MetadataTracks[TrackIndex].Name
884     Выходит из ближайшего цикла или switch — break;
886   Ветка EMediaTrackType::Caption
887     Если (CaptionTracks.IsValidIndex(TrackIndex))
889       Возвращает CaptionTracks[TrackIndex].Name
891     Выходит из ближайшего цикла или switch — break;
893   Ветка EMediaTrackType::Video
894     Если (VideoTracks.IsValidIndex(TrackIndex))
896       Возвращает VideoTracks[TrackIndex].Name
898     Выходит из ближайшего цикла или switch — break;
900   Ветка default
901     Выходит из ближайшего цикла или switch — break;
904 Возвращает FString()
```

<a id="sym-474210"></a>

## FWmfMediaTracks::GetVideoTrackFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 908 · function

```
bool FWmfMediaTracks::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST · строки 908–925

```
910 Объявляет — FScopeLock Lock(&CriticalSection);
912 Объявляет — const FFormat* Format = GetVideoFormat(TrackIndex, FormatIndex);
914 Если (Format == nullptr)
916   Возвращает false
919 Записывает в OutFormat.Dim значение Format->Video.OutputDim
920 Записывает в OutFormat.FrameRate значение Format->Video.FrameRate
921 Записывает в OutFormat.FrameRates значение Format->Video.FrameRates
922 Записывает в OutFormat.TypeName значение Format->TypeName
924 Возвращает true
```

<a id="sym-474211"></a>

## FWmfMediaTracks::SelectTrack

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 928 · function

```
bool FWmfMediaTracks::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

AST · строки 928–1018

```
930 Если (PresentationDescriptor == NULL)
932   Возвращает false
935 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Selecting %ls track %i", this, *MediaUtils::TrackTypeToString(TrackType), TrackIndex)
937 Объявляет — FScopeLock Lock(&CriticalSection);
939 Объявляет — int32* SelectedTrack = nullptr;
940 Объявляет — TArray<FTrack>* Tracks = nullptr;
942 Выбор ветви — switch (TrackType)
944   Ветка EMediaTrackType::Audio
945     Записывает в SelectedTrack значение &SelectedAudioTrack
946     Записывает в Tracks значение &AudioTracks
947     Выходит из ближайшего цикла или switch — break;
949   Ветка EMediaTrackType::Caption
950     Записывает в SelectedTrack значение &SelectedCaptionTrack
951     Записывает в Tracks значение &CaptionTracks
952     Выходит из ближайшего цикла или switch — break;
954   Ветка EMediaTrackType::Metadata
955     Записывает в SelectedTrack значение &SelectedMetadataTrack
956     Записывает в Tracks значение &MetadataTracks
957     Выходит из ближайшего цикла или switch — break;
959   Ветка EMediaTrackType::Video
960     Записывает в SelectedTrack значение &SelectedVideoTrack
961     Записывает в Tracks значение &VideoTracks
962     Выходит из ближайшего цикла или switch — break;
964   Ветка default
965     Возвращает false
968 Вызывает check(SelectedTrack != nullptr)
969 Вызывает check(Tracks != nullptr)
971 Если (TrackIndex == *SelectedTrack)
973   Возвращает true
976 Если ((TrackIndex != INDEX_NONE) && !Tracks->IsValidIndex(TrackIndex))
978   Возвращает false
982 Если (*SelectedTrack != INDEX_NONE)
984   Объявляет — const DWORD StreamIndex = (*Tracks)[*SelectedTrack].StreamIndex;
985   Объявляет — const HRESULT Result = PresentationDescriptor->DeselectStream(StreamIndex);
987   Если (FAILED(Result))
989     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to deselect stream %i on presentation descriptor: %ls", this, StreamIndex, *WmfMedia::ResultToString(Result))
990     Возвращает false
993   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Disabled stream %i", this, StreamIndex)
995   Записывает в *SelectedTrack значение INDEX_NONE
996   Записывает в SelectionChanged значение true
1000 Если (TrackIndex != INDEX_NONE)
1002   Объявляет — const DWORD StreamIndex = (*Tracks)[TrackIndex].StreamIndex;
1003   Объявляет — const HRESULT Result = PresentationDescriptor->SelectStream(StreamIndex);
1005   Если (FAILED(Result))
1007     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to enable %ls track %i (stream %i): %ls", this, *MediaUtils::TrackTypeToString(TrackType), TrackIndex, StreamIndex, *WmfMedia::ResultToString(Result))
1008     Возвращает false
1011   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Enabled stream %i", this, StreamIndex)
1013   Записывает в *SelectedTrack значение TrackIndex
1014   Записывает в SelectionChanged значение true
1017 Возвращает true
```

<a id="sym-474212"></a>

## FWmfMediaTracks::SetTrackFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 1021 · function

```
bool FWmfMediaTracks::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

AST · строки 1021–1077

```
1023 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Setting format on %ls track %i to %i", this, *MediaUtils::TrackTypeToString(TrackType), TrackIndex, FormatIndex)
1025 Объявляет — FScopeLock Lock(&CriticalSection);
1027 Объявляет — TArray<FTrack>* Tracks = nullptr;
1029 Выбор ветви — switch (TrackType)
1031   Ветка EMediaTrackType::Audio
1032     Записывает в Tracks значение &AudioTracks
1033     Выходит из ближайшего цикла или switch — break;
1035   Ветка EMediaTrackType::Caption
1036     Записывает в Tracks значение &CaptionTracks
1037     Выходит из ближайшего цикла или switch — break;
1039   Ветка EMediaTrackType::Metadata
1040     Записывает в Tracks значение &MetadataTracks
1041     Выходит из ближайшего цикла или switch — break;
1043   Ветка EMediaTrackType::Video
1044     Записывает в Tracks значение &VideoTracks
1045     Выходит из ближайшего цикла или switch — break;
1047   Ветка default
1048     Возвращает false
1049 Операция — ;
1051 Вызывает check(Tracks != nullptr)
1053 Если (!Tracks->IsValidIndex(TrackIndex))
1055   Возвращает false
1058 Объявляет — FTrack& Track = (*Tracks)[TrackIndex];
1060 Если (Track.SelectedFormat == FormatIndex)
1062   Возвращает true
1065 Если (!Track.Formats.IsValidIndex(FormatIndex))
1067   Возвращает false
1071 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Set format %i instead of %i on %ls track %i (%i formats)", this, FormatIndex, Track.SelectedFormat, *MediaUtils::TrackTypeToString(TrackType), TrackIndex, Track.Formats.Num())
1073 Записывает в Track.SelectedFormat значение FormatIndex
1074 Записывает в SelectionChanged значение true
1076 Возвращает true
```

<a id="sym-474213"></a>

## FWmfMediaTracks::SetVideoTrackFrameRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 1080 · function

```
bool FWmfMediaTracks::SetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex,float FrameRate)
```

AST · строки 1080–1112

```
1082 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Setting frame rate on format %i of video track %i to %f", this, FormatIndex, TrackIndex, FrameRate)
1084 Объявляет — FScopeLock Lock(&CriticalSection);
1086 Объявляет — const FFormat* Format = GetVideoFormat(TrackIndex, FormatIndex);
1088 Если (Format == nullptr)
1090   Возвращает false
1093 Если (Format->Video.FrameRate == FrameRate)
1095   Возвращает true
1098 Если (!Format->Video.FrameRates.Contains(FrameRate))
1100   Возвращает false
1103 Объявляет — int32 Numerator;
1104 Объявляет — int32 Denominator;
1106 Если (!WmfMedia::FrameRateToRatio(FrameRate, Numerator, Denominator))
1108   Возвращает false
1111 Возвращает SUCCEEDED(::MFSetAttributeRatio(Format->InputType, MF_MT_FRAME_RATE, Numerator, Denominator))
```

<a id="sym-474214"></a>

## FWmfMediaTracks::AddTrackToTopology

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 1118 · function

```
bool FWmfMediaTracks::AddTrackToTopology(const FTrack & Track,IMFTopology & Topology)
```

AST с фрагментами · строки 1118–1392

```
1121 Если (!Track.Formats.IsValidIndex(Track.SelectedFormat))
1123   Возвращает false
1127 Объявляет — const FFormat& Format = Track.Formats[Track.SelectedFormat];
1129 Вызывает check(Format.InputType.IsValid())
1130 Вызывает check(Format.OutputType.IsValid())
1132 Ветка препроцессора — #if WMFMEDIATRACKS_TRACE_FORMATS
1133   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Adding stream %i to topology", this, Track.StreamIndex)
1134   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Input type:\n%ls", this, *WmfMedia::DumpAttributes(*Format.InputType.Get()))
1135   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Output type:\n%ls", this, *WmfMedia::DumpAttributes(*Format.OutputType.Get()))
1138 Объявляет — GUID MajorType;
1140 Объявляет — const HRESULT Result = Format.OutputType->GetGUID(MF_MT_MAJOR_TYPE, &MajorType);
1141 Вызывает check(SUCCEEDED(Result))
1145 Если (MajorType == MFMediaType_Audio)
1147   Если (::waveOutGetNumDevs() == 0)
1149     Возвращает false
1152   Ветка препроцессора — #if WITH_ENGINE
1153     Если ((GEngine != nullptr) && !GEngine->UseSound())
1155       Возвращает false
1158     Если ((GEngine == nullptr) && !GetDefault<UWmfMediaSettings>()->NativeAudioOut)
1160       Возвращает false
1162     Ветка препроцессора — #else
1163       Если (!GetDefault<UWmfMediaSettings>()->NativeAudioOut)
1165         Возвращает false
1171 Вызывает check(Track.Handler.IsValid())
1173 Объявляет — const HRESULT Result = Track.Handler->SetCurrentMediaType(Format.InputType);
1175 Если (FAILED(Result))
1177   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to set current media type for stream %i: %ls", this, Track.StreamIndex, *WmfMedia::ResultToString(Result))
1178   Возвращает false
1183 Объявляет — TComPtr<IMFActivate> OutputActivator;
1185 Если ((MajorType == MFMediaType_Audio) && GetDefault<UWmfMediaSettings>()->NativeAudioOut)
1188   Объявляет — HRESULT Result = MFCreateAudioRendererActivate(&OutputActivator);
1190   Если (FAILED(Result))
1192     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to create audio renderer for stream %i: %ls", this, Track.StreamIndex, *WmfMedia::ResultToString(Result))
1193     Возвращает false
1196   Ветка препроцессора — #if WITH_ENGINE
1198     Если (IHeadMountedDisplayModule::IsAvailable())
1200       Объявляет — FString AudioOutputDevice = IHeadMountedDisplayModule::Get().GetAudioOutputDevice();
1202       Если (!AudioOutputDevice.IsEmpty())
1204         Записывает в Result значение OutputActivator->SetString(MF_AUDIO_RENDERER_ATTRIBUTE_ENDPOINT_ID, *AudioOutputDevice)
1206         Если (FAILED(Result))
1208           Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to override HMD audio output device for stream %i: %ls", this, Track.StreamIndex, *WmfMedia::ResultToString(Result))
1209           Возвращает false
1215 Иначе
1218   Объявляет — TComPtr<FWmfMediaSampler> Sampler = new FWmfMediaSampler();
1220   Если (MajorType == MFMediaType_Audio)
1222     Вызывает Sampler->OnClock().AddRaw(this, &FWmfMediaTracks::HandleMediaSamplerClock, EMediaTrackType::Audio)
1223     Вызывает Sampler->OnSample().AddRaw(this, &FWmfMediaTracks::HandleMediaSamplerAudioSample)
1225   Иначе
1225     Если (MajorType == MFMediaType_SAMI)
1227       Вызывает Sampler->OnSample().AddRaw(this, &FWmfMediaTracks::HandleMediaSamplerCaptionSample)
1229     Иначе
1229       Если (MajorType == MFMediaType_Binary)
1231         Вызывает Sampler->OnSample().AddRaw(this, &FWmfMediaTracks::HandleMediaSamplerMetadataSample)
1233       Иначе
1233         Если (MajorType == MFMediaType_Video)
1235           Вызывает Sampler->OnSample().AddRaw(this, &FWmfMediaTracks::HandleMediaSamplerVideoSample)
1238   Объявляет — const HRESULT Result = ::MFCreateSampleGrabberSinkActivate(Format.OutputType, Sampler, &OutputActivator);
1240   Если (FAILED(Result))
1242     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to create sampler grabber sink for stream %i: %ls", this, Track.StreamIndex, *WmfMedia::ResultToString(Result))
1243     Возвращает false
1247 Если (!OutputActivator.IsValid())
1249   Возвращает false
1253 Объявляет — TComPtr<IMFTopologyNode> OutputNode;
1255 Объявляет — const UWmfMediaSettings* WmfMediaSettings = GetDefault<UWmfMediaSettings>();
1257 Если (VideoSamplePool)
1259   Операция — delete VideoSamplePool
1260   Записывает в VideoSamplePool значение nullptr
1263 Ветка препроцессора — #if WITH_ENGINE
1264   Если ((GEngine != nullptr) && (WmfMediaSettings->HardwareAcceleratedVideoDecoding || WmfMediaSettings->bAreHardwareAcceleratedCodecRegistered) && MajorType == MFMediaType_Video && FPlatformMisc::VerifyWindowsVersion(6, 2) && // Windows 8 FWmfMediaStreamSink::Create(MFMediaType_Video, MediaStreamSink))
1270     Записывает в VideoHardwareVideoDecodingSamplePool значение MakeShared<FWmfMediaHardwareVideoDecodingTextureSamplePool>()
1272     Вызывает MediaStreamSink->SetMediaSamplePoolAndQueue(VideoHardwareVideoDecodingSamplePool, &VideoSampleQueue, [this](FTimespan Time, EMediaTrackType TrackType) -> FMediaTimeStamp { return AdjustTimeStamp(Time, TrackType); }, [this]() -> bool { return IsSampleStillDesired(); } )
1283     Если (FAILED(::MFCreateTopologyNode(MF_TOPOLOGY_OUTPUT_NODE, &OutputNode)) || FAILED(OutputNode->SetObject((IMFStreamSink*)MediaStreamSink)) || FAILED(OutputNode->SetUINT32(MF_TOPONODE_STREAMID, 0)) || FAILED(OutputNode->SetUINT32(MF_TOPONODE_NOSHUTDOWN_ON_REMOVE, FALSE)) || FAILED(Topology.AddNode(OutputNode)))
1289       Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to configure output node for stream %i", this, Track.StreamIndex)
1290       Возвращает false
1292     Записывает в bVideoTrackRequestedHardwareAcceleration значение true
1294   Фрагмент с неоднозначным синтаксисом — else
1298 Записывает в VideoSamplePool значение new FWmfMediaTextureSamplePool()
1299 Если (!VideoSamplePool)
1301   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to configure output node for stream (no memory) %i", this, Track.StreamIndex)
1302   Возвращает false
1305 Если (FAILED(::MFCreateTopologyNode(MF_TOPOLOGY_OUTPUT_NODE, &OutputNode)) || FAILED(OutputNode->SetObject(OutputActivator)) || FAILED(OutputNode->SetUINT32(MF_TOPONODE_STREAMID, 0)) || FAILED(Topology.AddNode(OutputNode)))
1310   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to configure output node for stream %i", this, Track.StreamIndex)
1311   Возвращает false
1316 Объявляет — TComPtr<IMFTopologyNode> SourceNode;
1318 Если (FAILED(::MFCreateTopologyNode(MF_TOPOLOGY_SOURCESTREAM_NODE, &SourceNode)) || FAILED(SourceNode->SetUnknown(MF_TOPONODE_SOURCE, MediaSource)) || FAILED(SourceNode->SetUnknown(MF_TOPONODE_PRESENTATION_DESCRIPTOR, PresentationDescriptor)) || FAILED(SourceNode->SetUnknown(MF_TOPONODE_STREAM_DESCRIPTOR, Track.Descriptor)) || FAILED(Topology.AddNode(SourceNode)))
1324   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to configure source node for stream %i", this, Track.StreamIndex)
1325   Возвращает false
1329 Объявляет — GUID SubType;
1331 Если (FAILED(Format.InputType->GetGUID(MF_MT_SUBTYPE, &SubType)))
1333   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Unable to query MF_MT_SUBTYPE", this)
1334   Возвращает false
1337 Объявляет — HRESULT Result = S_OK;
1339 Объявляет — TComPtr<IMFTopologyNode> DecoderNode;
1340 Объявляет — TComPtr<IMFTransform> Transform;
1342 Объявляет — IWmfMediaModule* WmfMediaModule = IWmfMediaModule::Get();
1344 Если (WmfMediaModule && WmfMediaModule->GetCodecManager()->SetupDecoder(MajorType, SubType, DecoderNode, Transform) && DecoderNode && Transform)
1349   Если (FAILED(DecoderNode->SetObject(Transform)) || FAILED(DecoderNode->SetUINT32(MF_TOPONODE_STREAMID, 0)) || FAILED(Topology.AddNode(DecoderNode)) || FAILED(SourceNode->ConnectOutput(0, DecoderNode, 0)) || FAILED(DecoderNode->ConnectOutput(0, OutputNode, 0)) || FAILED(DecoderNode->SetUINT32(MF_TOPONODE_CONNECT_METHOD, MF_CONNECT_ALLOW_CONVERTER)) || FAILED(OutputNode->SetUINT32(MF_TOPONODE_CONNECT_METHOD, MF_CONNECT_ALLOW_CONVERTER)))
1357     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to configure decoder node for stream %i", this, Track.StreamIndex)
1358     Возвращает false
1362   Объявляет — WmfMediaDecoder* Decoder = (WmfMediaDecoder*)Transform.Get();
1363   Если (Decoder != nullptr)
1366     Если (Decoder->IsExternalBufferSupported())
1368       Вызывает Decoder->EnableExternalBuffer(true)
1370       Если (MediaStreamSink.IsValid())
1372         Вызывает MediaStreamSink->SetDecoder(Decoder)
1377 Иначе
1380   Записывает в Result значение SourceNode->ConnectOutput(0, OutputNode, 0)
1383 Если (FAILED(Result))
1385   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to connect topology nodes for stream %i: %ls", this, Track.StreamIndex, *WmfMedia::ResultToString(Result))
1386   Возвращает false
1389 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Added stream %i to topology", this, Track.StreamIndex)
1391 Возвращает true
```

<a id="sym-474215"></a>

## FWmfMediaTracks::AddTrackToTopology::__anon911ffc000202

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 1274 · function

```
FMediaTimeStamp FWmfMediaTracks::AddTrackToTopology::__anon911ffc000202(FTimespan Time, EMediaTrackType TrackType)
```

Лямбда AST · строки 1274–1276

```
1273 Захват лямбды — [this]
1275 Возвращает AdjustTimeStamp(Time, TrackType)
```

<a id="sym-474216"></a>

## FWmfMediaTracks::AddTrackToTopology::__anon911ffc000302

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 1278 · function

```
bool FWmfMediaTracks::AddTrackToTopology::__anon911ffc000302()
```

Лямбда AST · строки 1278–1280

```
1277 Захват лямбды — [this]
1279 Возвращает IsSampleStillDesired()
```

<a id="sym-474217"></a>

## FWmfMediaTracks::AddStreamToTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 1395 · function

```
bool FWmfMediaTracks::AddStreamToTracks(uint32 StreamIndex,bool IsVideoDevice,FString & OutInfo)
```

AST · строки 1395–1920

```
1397 Обновляет OutInfo операцией += с FString::Printf(TEXT("Stream %i\n"), StreamIndex)
1400 Объявляет — TComPtr<IMFStreamDescriptor> StreamDescriptor;
1402 Объявляет — BOOL Selected = FALSE;
1403 Объявляет — HRESULT Result = PresentationDescriptor->GetStreamDescriptorByIndex(StreamIndex, &Selected, &StreamDescriptor);
1405 Если (FAILED(Result))
1407   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to get stream descriptor for stream %i: %ls", this, StreamIndex, *WmfMedia::ResultToString(Result))
1408   Обновляет OutInfo операцией += с TEXT("\tmissing stream descriptor\n")
1410   Возвращает false
1413 Если (Selected == TRUE)
1415   Записывает в Result значение PresentationDescriptor->DeselectStream(StreamIndex)
1417   Если (FAILED(Result))
1419     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to deselect stream %i: %ls", this, StreamIndex, *WmfMedia::ResultToString(Result))
1425 Объявляет — TComPtr<IMFMediaTypeHandler> Handler;
1427 Объявляет — const HRESULT Result = StreamDescriptor->GetMediaTypeHandler(&Handler);
1429 Если (FAILED(Result))
1431   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to get media type handler for stream %i: %ls", this, StreamIndex, *WmfMedia::ResultToString(Result))
1432   Обновляет OutInfo операцией += с TEXT("\tno handler available\n")
1434   Возвращает false
1439 Объявляет — GUID MajorType;
1441 Объявляет — const HRESULT Result = Handler->GetMajorType(&MajorType);
1443 Если (FAILED(Result))
1445   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to determine major type of stream %i: %ls", this, StreamIndex, *WmfMedia::ResultToString(Result))
1446   Обновляет OutInfo операцией += с TEXT("\tfailed to determine MajorType\n")
1448   Возвращает false
1451 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Major type of stream %i is %ls", this, StreamIndex, *WmfMedia::MajorTypeToString(MajorType))
1452 Обновляет OutInfo операцией += с FString::Printf(TEXT("\tType: %s\n"), *WmfMedia::MajorTypeToString(MajorType))
1454 Если ((MajorType != MFMediaType_Audio) && (MajorType != MFMediaType_SAMI) && (MajorType != MFMediaType_Video))
1458   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Unsupported major type %ls of stream %i", this, *WmfMedia::MajorTypeToString(MajorType), StreamIndex)
1459   Обновляет OutInfo операцией += с TEXT("\tUnsupported stream type\n")
1461   Возвращает false
1466 Объявляет — const bool Protected = ::MFGetAttributeUINT32(StreamDescriptor, MF_SD_PROTECTED, FALSE) != 0;
1468 Если (Protected)
1470   Обновляет OutInfo операцией += с FString::Printf(TEXT("\tProtected content\n"))
1475 Объявляет — DWORD NumMediaTypes = 0;
1477 Объявляет — const HRESULT Result = Handler->GetMediaTypeCount(&NumMediaTypes);
1479 Если (FAILED(Result))
1481   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to get number of track formats in stream %i", this, StreamIndex)
1482   Обновляет OutInfo операцией += с TEXT("\tfailed to get track formats\n")
1484   Возвращает false
1489 Объявляет — FTrack* Track = nullptr;
1490 Объявляет — int32 TrackIndex = INDEX_NONE;
1491 Объявляет — int32* SelectedTrack = nullptr;
1493 Если (MajorType == MFMediaType_Audio)
1495   Записывает в SelectedTrack значение &SelectedAudioTrack
1496   Записывает в TrackIndex значение AudioTracks.AddDefaulted()
1497   Записывает в Track значение &AudioTracks[TrackIndex]
1499 Иначе
1499   Если (MajorType == MFMediaType_SAMI)
1501     Записывает в SelectedTrack значение &SelectedCaptionTrack
1502     Записывает в TrackIndex значение CaptionTracks.AddDefaulted()
1503     Записывает в Track значение &CaptionTracks[TrackIndex]
1505   Иначе
1505     Если (MajorType == MFMediaType_Binary)
1507       Записывает в SelectedTrack значение &SelectedMetadataTrack
1508       Записывает в TrackIndex значение MetadataTracks.AddDefaulted()
1509       Записывает в Track значение &MetadataTracks[TrackIndex]
1511     Иначе
1511       Если (MajorType == MFMediaType_Video)
1513         Записывает в SelectedTrack значение &SelectedVideoTrack
1514         Записывает в TrackIndex значение VideoTracks.AddDefaulted()
1515         Записывает в Track значение &VideoTracks[TrackIndex]
1518 Вызывает check(Track != nullptr)
1519 Вызывает check(TrackIndex != INDEX_NONE)
1520 Вызывает check(SelectedTrack != nullptr)
1523 Объявляет — TComPtr<IMFMediaType> CurrentMediaType;
1525 Объявляет — HRESULT Result = Handler->GetCurrentMediaType(&CurrentMediaType);
1527 Если (FAILED(Result))
1529   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to get current media type in stream %i: %ls", this, StreamIndex, *WmfMedia::ResultToString(Result))
1533 Записывает в Track->SelectedFormat значение INDEX_NONE
1536 Объявляет — const UWmfMediaSettings* WmfMediaSettings = GetDefault<UWmfMediaSettings>();
1537 Объявляет — const bool AllowNonStandardCodecs = WmfMediaSettings->AllowNonStandardCodecs || WmfMediaSettings->bAreHardwareAcceleratedCodecRegistered;
1540 Цикл — for (DWORD TypeIndex = 0; TypeIndex < NumMediaTypes; ++TypeIndex)
1542   Обновляет OutInfo операцией += с FString::Printf(TEXT("\tFormat %u\n"), (uint32)TypeIndex)
1545   Объявляет — TComPtr<IMFMediaType> MediaType;
1547   Если (FAILED(Handler->GetMediaTypeByIndex(TypeIndex, &MediaType)))
1549     Обновляет OutInfo операцией += с TEXT("\t\tfailed to get media type\n")
1551     Переходит к следующей итерации — continue;
1555   Объявляет — GUID SubType;
1557   Если (MajorType == MFMediaType_SAMI)
1559     Вызывает FMemory::Memzero(SubType)
1561   Иначе
1563     Объявляет — const HRESULT Result = MediaType->GetGUID(MF_MT_SUBTYPE, &SubType);
1565     Если (FAILED(Result))
1567       Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to get sub-type of format %i in stream %i: %ls", this, TypeIndex, StreamIndex, *WmfMedia::ResultToString(Result))
1568       Обновляет OutInfo операцией += с TEXT("\t\tfailed to get sub-type\n")
1570       Переходит к следующей итерации — continue;
1574   Объявляет — const FString TypeName = WmfMedia::SubTypeToString(SubType);
1575   Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tCodec: %s\n"), *TypeName)
1578   Объявляет — TComPtr<IMFMediaType> OutputType = WmfMedia::CreateOutputType(*MediaType, AllowNonStandardCodecs, IsVideoDevice);
1580   Если (!OutputType.IsValid())
1582     Обновляет OutInfo операцией += с TEXT("\t\tfailed to create output type\n")
1584     Переходит к следующей итерации — continue;
1588   Объявляет — int32 FormatIndex = INDEX_NONE;
1590   Если (MajorType == MFMediaType_Audio)
1592     Объявляет — const uint32 BitsPerSample = ::MFGetAttributeUINT32(MediaType, MF_MT_AUDIO_BITS_PER_SAMPLE, 16);
1593     Объявляет — const uint32 NumChannels = ::MFGetAttributeUINT32(MediaType, MF_MT_AUDIO_NUM_CHANNELS, 0);
1594     Объявляет — const uint32 SampleRate = ::MFGetAttributeUINT32(MediaType, MF_MT_AUDIO_SAMPLES_PER_SECOND, 0);
1596     Записывает в FormatIndex значение Track->Formats.Add({ MediaType, OutputType, TypeName, { BitsPerSample, NumChannels, SampleRate }, { 0 } })
1608     Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tChannels: %i\n"), NumChannels)
1609     Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tSample Rate: %i Hz\n"), SampleRate)
1610     Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tBits Per Sample: %i\n"), BitsPerSample)
1612   Иначе
1612     Если (MajorType == MFMediaType_SAMI)
1614       Записывает в FormatIndex значение Track->Formats.Add({ MediaType, OutputType, TypeName, { 0 }, { 0 } })
1622     Иначе
1622       Если (MajorType == MFMediaType_Binary)
1624         Записывает в FormatIndex значение Track->Formats.Add({ MediaType, OutputType, TypeName, { 0 }, { 0 } })
1632       Иначе
1632         Если (MajorType == MFMediaType_Video)
1634           Объявляет — GUID OutputSubType;
1636           Объявляет — const HRESULT Result = OutputType->GetGUID(MF_MT_SUBTYPE, &OutputSubType);
1638           Если (FAILED(Result))
1640             Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Failed to get video output sub-type for stream %i: %ls", this, StreamIndex, *WmfMedia::ResultToString(Result))
1641             Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tfailed to get sub-type"))
1643             Переходит к следующей итерации — continue;
1647           Объявляет — const uint32 BitRate = ::MFGetAttributeUINT32(MediaType, MF_MT_AVG_BITRATE, 0);
1649           Объявляет — float FrameRate;
1651           Объявляет — UINT32 Numerator = 0;
1652           Объявляет — UINT32 Denominator = 1;
1654           Если (SUCCEEDED(::MFGetAttributeRatio(MediaType, MF_MT_FRAME_RATE, &Numerator, &Denominator)))
1656             Записывает в FrameRate значение static_cast<float>(Numerator) / Denominator
1657             Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tFrame Rate: %g fps\n"), FrameRate)
1659           Иначе
1661             Записывает в FrameRate значение 0.0f
1662             Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tFrame Rate: n/a\n"))
1666           Объявляет — TRange<float> FrameRates;
1668           Объявляет — UINT32 Numerator = 0;
1669           Объявляет — UINT32 Denominator = 1;
1670           Объявляет — float Min = -1.0f;
1671           Объявляет — float Max = -1.0f;
1673           Если (SUCCEEDED(::MFGetAttributeRatio(MediaType, MF_MT_FRAME_RATE_RANGE_MIN, &Numerator, &Denominator)))
1675             Записывает в Min значение static_cast<float>(Numerator) / Denominator
1678           Если (SUCCEEDED(::MFGetAttributeRatio(MediaType, MF_MT_FRAME_RATE_RANGE_MAX, &Numerator, &Denominator)))
1680             Записывает в Max значение static_cast<float>(Numerator) / Denominator
1683           Если ((Min >= 0.0f) && (Max >= 0.0f))
1685             Записывает в FrameRates значение TRange<float>::Inclusive(Min, Max)
1687           Иначе
1689             Записывает в FrameRates значение TRange<float>(FrameRate)
1692           Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tFrame Rate Range: %g - %g fps\n"), FrameRates.GetLowerBoundValue(), FrameRates.GetUpperBoundValue())
1694           Если (FrameRates.IsDegenerate() && (FrameRates.GetLowerBoundValue() == 1.0f))
1696             Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tpossibly a still image stream (may not work)\n"))
1705           Если (IsVideoDevice && FrameRates.IsDegenerate() && (FrameRates.GetLowerBoundValue() == 1.0f))
1707             Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Skipping stream %i, because it is most likely a still image stream", this, StreamIndex)
1708             Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tlikely an unsupported still image stream\n"))
1710             Переходит к следующей итерации — continue;
1713           Объявляет — FIntPoint OutputDim;
1715           Если (SUCCEEDED(::MFGetAttributeSize(MediaType, MF_MT_FRAME_SIZE, (UINT32*)&OutputDim.X, (UINT32*)&OutputDim.Y)))
1717             Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tDimensions: %i x %i\n"), OutputDim.X, OutputDim.Y)
1719           Иначе
1721             Записывает в OutputDim значение FIntPoint::ZeroValue
1722             Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tDimensions: n/a\n"))
1726           Объявляет — FIntPoint BufferDim;
1727           Объявляет — uint32 BufferStride;
1728           Объявляет — EMediaTextureSampleFormat SampleFormat;
1730           Если (OutputSubType == MFVideoFormat_NV12)
1732             Если (IsVideoDevice)
1734               Записывает в BufferDim.X значение OutputDim.X
1735               Записывает в BufferDim.Y значение OutputDim.Y * 3 / 2
1737             Иначе
1739               Записывает в BufferDim.X значение Align(OutputDim.X, 16)
1741               Если ((SubType == MFVideoFormat_H264) || (SubType == MFVideoFormat_H264_ES))
1743                 Записывает в BufferDim.Y значение Align(OutputDim.Y, 16) * 3 / 2
1745               Иначе
1747                 Записывает в BufferDim.Y значение OutputDim.Y * 3 / 2
1751             Записывает в BufferStride значение BufferDim.X
1752             Записывает в SampleFormat значение EMediaTextureSampleFormat::CharNV12
1754           Иначе
1754             Если (OutputSubType == MFVideoFormat_RGB32)
1756               Записывает в BufferDim значение OutputDim
1757               Записывает в BufferStride значение OutputDim.X * 4
1758               Записывает в SampleFormat значение EMediaTextureSampleFormat::CharBMP
1760             Иначе
1762               Объявляет — int32 AlignedOutputX = OutputDim.X;
1764               Если ((SubType == MFVideoFormat_H264) || (SubType == MFVideoFormat_H264_ES))
1766                 Записывает в AlignedOutputX значение Align(AlignedOutputX, 16)
1769               Объявляет — int32 SampleStride = AlignedOutputX * 2;
1771               Если (SampleStride < 0)
1773                 Записывает в SampleStride значение -SampleStride
1776               Записывает в BufferDim значение FIntPoint(AlignedOutputX / 2, OutputDim.Y)
1777               Записывает в BufferStride значение SampleStride
1778               Записывает в SampleFormat значение EMediaTextureSampleFormat::CharYUY2
1782           Объявляет — GUID FormatType = GUID_NULL;
1787           Если (SUCCEEDED(MediaType->GetGUID(MF_MT_AM_FORMAT_TYPE, &FormatType)))
1789             Если (FormatType == FORMAT_VideoInfo)
1791               Цикл — for (int32 Index = Track->Formats.Num() - 1; Index >= 0; --Index)
1793                 Объявляет — const FFormat& Format = Track->Formats[Index];
1795                 Если ((Format.Video.FormatType == FORMAT_VideoInfo2) && (Format.Video.FrameRates == FrameRates) && (Format.Video.OutputDim == OutputDim) && (Format.TypeName == TypeName))
1800                   Записывает в FormatIndex значение Index
1802                   Выходит из ближайшего цикла или switch — break;
1806             Иначе
1806               Если (FormatType == FORMAT_VideoInfo2)
1808                 Цикл — for (int32 Index = Track->Formats.Num() - 1; Index >= 0; --Index)
1810                   Объявляет — FFormat& Format = Track->Formats[Index];
1812                   Если ((Format.Video.FormatType == FORMAT_VideoInfo) && (Format.Video.FrameRates == FrameRates) && (Format.Video.OutputDim == OutputDim) && (Format.TypeName == TypeName))
1817                     Записывает в Format.InputType значение MediaType
1818                     Записывает в FormatIndex значение Index
1820                     Выходит из ближайшего цикла или switch — break;
1826           Если (FormatIndex == INDEX_NONE)
1828             Записывает в FormatIndex значение Track->Formats.Add({ MediaType, OutputType, TypeName, { 0 }, { BitRate, BufferDim, BufferStride, FormatType, FrameRate, FrameRates, OutputDim, SampleFormat } })
1846         Иначе
1848           Вызывает check(false)
1851   Если (MediaType == CurrentMediaType)
1853     Записывает в Track->SelectedFormat значение FormatIndex
1858 Если (Track->SelectedFormat == INDEX_NONE)
1860   Цикл — for (int32 FormatIndex = 0; FormatIndex < Track->Formats.Num(); ++FormatIndex)
1862     Объявляет — const FFormat& Format = Track->Formats[FormatIndex];
1863     Объявляет — const HRESULT Result = Handler->SetCurrentMediaType(Format.InputType);
1865     Если (SUCCEEDED(Result))
1867       Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: Picked default format %i for stream %i", this, FormatIndex, StreamIndex)
1868       Записывает в Track->SelectedFormat значение FormatIndex
1869       Выходит из ближайшего цикла или switch — break;
1873   Если (Track->SelectedFormat == INDEX_NONE)
1875     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Tracks %p: No supported media types found in stream %i", this, StreamIndex)
1876     Обновляет OutInfo операцией += с TEXT("\tunsupported media type\n")
1881 Если ((*SelectedTrack == INDEX_NONE) && (Track->SelectedFormat != INDEX_NONE))
1883   Объявляет — const HRESULT Result = PresentationDescriptor->SelectStream(StreamIndex);
1885   Если (SUCCEEDED(Result))
1887     Записывает в *SelectedTrack значение TrackIndex
1892 Объявляет — PWSTR OutString = NULL;
1893 Объявляет — UINT32 OutLength = 0;
1895 Если (SUCCEEDED(StreamDescriptor->GetAllocatedString(MF_SD_LANGUAGE, &OutString, &OutLength)))
1897   Записывает в Track->Language значение OutString
1898   Вызывает ::CoTaskMemFree(OutString)
1901 Операция — #pragma warning(push)
1902 Операция — #pragma warning(disable: 6388) // CA Warning: OutLength may not be NULL - According to MS documentation the initial value does not matter & we are sure to query a string type
1903 Если (SUCCEEDED(StreamDescriptor->GetAllocatedString(MF_SD_STREAM_NAME, &OutString, &OutLength)))
1905   Записывает в Track->Name значение OutString
1906   Вызывает ::CoTaskMemFree(OutString)
1908 Операция — #pragma warning(pop)
1910 Записывает в Track->DisplayName значение (Track->Name.IsEmpty()) ? FText::Format(LOCTEXT("UnnamedStreamFormat", "Unnamed Track (Stream {0})"), FText::AsNumber((uint32)StreamIndex)) : FText::FromString(Track->Name)
1914 Записывает в Track->Descriptor значение StreamDescriptor
1915 Записывает в Track->Handler значение Handler
1916 Записывает в Track->Protected значение Protected
1917 Записывает в Track->StreamIndex значение StreamIndex
1919 Возвращает true
```

<a id="sym-474218"></a>

## FWmfMediaTracks::GetAudioFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 1923 · function

```
const FWmfMediaTracks::FFormat * FWmfMediaTracks::GetAudioFormat(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 1923–1936

```
1925 Если (AudioTracks.IsValidIndex(TrackIndex))
1927   Объявляет — const FTrack& Track = AudioTracks[TrackIndex];
1929   Если (Track.Formats.IsValidIndex(FormatIndex))
1931     Возвращает &Track.Formats[FormatIndex]
1935 Возвращает nullptr
```

<a id="sym-474219"></a>

## FWmfMediaTracks::GetTrack

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 1939 · function

```
const FWmfMediaTracks::FTrack * FWmfMediaTracks::GetTrack(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 1939–1972

```
1941 Выбор ветви — switch (TrackType)
1943   Ветка EMediaTrackType::Audio
1944     Если (AudioTracks.IsValidIndex(TrackIndex))
1946       Возвращает &AudioTracks[TrackIndex]
1949   Ветка EMediaTrackType::Metadata
1950     Если (MetadataTracks.IsValidIndex(TrackIndex))
1952       Возвращает &MetadataTracks[TrackIndex]
1955   Ветка EMediaTrackType::Caption
1956     Если (CaptionTracks.IsValidIndex(TrackIndex))
1958       Возвращает &CaptionTracks[TrackIndex]
1961   Ветка EMediaTrackType::Video
1962     Если (VideoTracks.IsValidIndex(TrackIndex))
1964       Возвращает &VideoTracks[TrackIndex]
1967   Ветка default
1968     Выходит из ближайшего цикла или switch — break;
1971 Возвращает nullptr
```

<a id="sym-474220"></a>

## FWmfMediaTracks::GetVideoFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 1975 · function

```
const FWmfMediaTracks::FFormat * FWmfMediaTracks::GetVideoFormat(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 1975–1988

```
1977 Если (VideoTracks.IsValidIndex(TrackIndex))
1979   Объявляет — const FTrack& Track = VideoTracks[TrackIndex];
1981   Если (Track.Formats.IsValidIndex(FormatIndex))
1983     Возвращает &Track.Formats[FormatIndex]
1987 Возвращает nullptr
```

<a id="sym-474221"></a>

## FWmfMediaTracks::HandleMediaSamplerClock

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 1994 · function

```
void FWmfMediaTracks::HandleMediaSamplerClock(EWmfMediaSamplerClockEvent Event,EMediaTrackType TrackType)
```

AST · строки 1994–1998

```
1995 Пустое тело функции.
```

<a id="sym-474222"></a>

## FWmfMediaTracks::AdjustTimeStamp

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 2001 · function

```
FMediaTimeStamp FWmfMediaTracks::AdjustTimeStamp(FTimespan Time,EMediaTrackType TrackType)
```

AST · строки 2001–2005

```
2003 Объявляет — FScopeLock Lock(&CriticalSection);
2004 Возвращает FMediaTimeStamp(Time, SeekIndex, LoopIndex)
```

<a id="sym-474223"></a>

## FWmfMediaTracks::IsSampleStillDesired

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 2007 · function

```
bool FWmfMediaTracks::IsSampleStillDesired()
```

AST · строки 2007–2011

```
2009 Объявляет — FScopeLock Lock(&CriticalSection);
2010 Возвращает SeekIndex >= NextMinSequenceIndex.Get(0)
```

<a id="sym-474224"></a>

## FWmfMediaTracks::HandleMediaSamplerAudioSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 2014 · function

```
void FWmfMediaTracks::HandleMediaSamplerAudioSample(const uint8 * Buffer,uint32 Size,FTimespan,FTimespan Time)
```

AST · строки 2014–2054

```
2016 Если (Buffer == nullptr)
2018   Завершает вызов без значения
2021 Объявляет — FScopeLock Lock(&CriticalSection);
2023 Если (!AudioTracks.IsValidIndex(SelectedAudioTrack))
2025   Завершает вызов без значения
2028 Объявляет — const FTrack& Track = AudioTracks[SelectedAudioTrack];
2029 Объявляет — const FFormat* Format = GetAudioFormat(SelectedAudioTrack, Track.SelectedFormat);
2031 Если (Format == nullptr)
2033   Завершает вызов без значения
2036 Если (AudioSampleQueue.Num() >= FMediaPlayerQueueDepths::MaxAudioSinkDepth)
2038   Завершает вызов без значения
2042 Объявляет — FTimespan Duration = (Size * ETimespan::TicksPerSecond) / (Format->Audio.NumChannels * Format->Audio.SampleRate * sizeof(int16));
2045 Объявляет — const TSharedRef<FWmfMediaAudioSample, ESPMode::ThreadSafe> AudioSample = AudioSamplePool->AcquireShared();
2047 Если (AudioSample->Initialize(Buffer, Size, Format->Audio.NumChannels, Format->Audio.SampleRate, AdjustTimeStamp(Time, EMediaTrackType::Audio), Duration))
2049   Если (AudioSample->GetTime().GetSequenceIndex() >= NextMinSequenceIndex.Get(0))
2051     Вызывает AudioSampleQueue.Enqueue(AudioSample)
```

<a id="sym-474225"></a>

## FWmfMediaTracks::HandleMediaSamplerCaptionSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 2057 · function

```
void FWmfMediaTracks::HandleMediaSamplerCaptionSample(const uint8 * Buffer,uint32 Size,FTimespan Duration,FTimespan Time)
```

AST · строки 2057–2087

```
2059 Если (Buffer == nullptr)
2061   Завершает вызов без значения
2064 Объявляет — FScopeLock Lock(&CriticalSection);
2066 Если (!CaptionTracks.IsValidIndex(SelectedCaptionTrack))
2068   Завершает вызов без значения
2071 Если (CaptionSampleQueue.Num() >= FMediaPlayerQueueDepths::MaxCaptionSinkDepth)
2073   Завершает вызов без значения
2077 Объявляет — const FTrack& Track = CaptionTracks[SelectedCaptionTrack];
2078 Объявляет — const auto CaptionSample = MakeShared<FWmfMediaOverlaySample, ESPMode::ThreadSafe>();
2080 Если (CaptionSample->Initialize((char*)Buffer, AdjustTimeStamp(Time, EMediaTrackType::Caption), Duration))
2082   Если (CaptionSample->GetTime().GetSequenceIndex() >= NextMinSequenceIndex.Get(0))
2084     Вызывает CaptionSampleQueue.Enqueue(CaptionSample)
```

<a id="sym-474226"></a>

## FWmfMediaTracks::HandleMediaSamplerMetadataSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 2090 · function

```
void FWmfMediaTracks::HandleMediaSamplerMetadataSample(const uint8 * Buffer,uint32 Size,FTimespan Duration,FTimespan Time)
```

AST · строки 2090–2120

```
2092 Если (Buffer == nullptr)
2094   Завершает вызов без значения
2097 Объявляет — FScopeLock Lock(&CriticalSection);
2099 Если (!MetadataTracks.IsValidIndex(SelectedMetadataTrack))
2101   Завершает вызов без значения
2104 Если (MetadataSampleQueue.Num() >= FMediaPlayerQueueDepths::MaxMetadataSinkDepth)
2106   Завершает вызов без значения
2110 Объявляет — const FTrack& Track = MetadataTracks[SelectedMetadataTrack];
2111 Объявляет — const auto BinarySample = MakeShared<FWmfMediaBinarySample, ESPMode::ThreadSafe>();
2113 Если (BinarySample->Initialize(Buffer, Size, AdjustTimeStamp(Time, EMediaTrackType::Metadata), Duration))
2115   Если (BinarySample->GetTime().GetSequenceIndex() >= NextMinSequenceIndex.Get(0))
2117     Вызывает MetadataSampleQueue.Enqueue(BinarySample)
```

<a id="sym-474227"></a>

## FWmfMediaTracks::HandleMediaSamplerVideoSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.cpp, строка 2123 · function

```
void FWmfMediaTracks::HandleMediaSamplerVideoSample(const uint8 * Buffer,uint32 Size,FTimespan Duration,FTimespan Time)
```

AST · строки 2123–2186

```
2125 Если (Buffer == nullptr)
2127   Завершает вызов без значения
2130 Объявляет — FScopeLock Lock(&CriticalSection);
2132 Если (!VideoTracks.IsValidIndex(SelectedVideoTrack))
2134   Завершает вызов без значения
2137 Объявляет — const FTrack& Track = VideoTracks[SelectedVideoTrack];
2138 Объявляет — const FFormat* Format = GetVideoFormat(SelectedVideoTrack, Track.SelectedFormat);
2140 Если (Format == nullptr)
2142   Завершает вызов без значения
2145 Если ((Format->Video.BufferStride * Format->Video.BufferDim.Y) > Size)
2147   Завершает вызов без значения
2150 Если (VideoSampleQueue.Num() >= FMediaPlayerQueueDepths::MaxVideoSinkDepth)
2152   Завершает вызов без значения
2156 Если (Duration.IsZero())
2158   Объявляет — float FrameRate = Format->Video.FrameRate;
2160   Если (FrameRate <= 0.0f)
2162     Записывает в FrameRate значение 30.0f
2165   Записывает в Duration значение FTimespan((int64)((float)ETimespan::TicksPerSecond / FrameRate))
2169 Объявляет — const TSharedRef<FWmfMediaTextureSample, ESPMode::ThreadSafe> TextureSample = VideoSamplePool->AcquireShared();
2171 Если (TextureSample->Initialize( Buffer, Size, Format->Video.BufferDim, Format->Video.OutputDim, Format->Video.SampleFormat, Format->Video.BufferStride, AdjustTimeStamp(Time, EMediaTrackType::Video), Duration))
2181   Если (TextureSample->GetTime().GetSequenceIndex() >= NextMinSequenceIndex.Get(0))
2183     Вызывает VideoSampleQueue.Enqueue(TextureSample)
```

<a id="sym-474228"></a>

## FWmfMediaTracks::FWmfMediaTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 96 · prototype

```
FWmfMediaTracks::FWmfMediaTracks()
```

[Разбор связанной реализации](symbols-0475.md#sym-474173)

Комментарий исходника

```
Default constructor.
```

<a id="sym-474229"></a>

## FWmfMediaTracks::~FWmfMediaTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 99 · prototype

```
FWmfMediaTracks::~FWmfMediaTracks()
```

[Разбор связанной реализации](symbols-0475.md#sym-474174)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-474230"></a>

## FWmfMediaTracks::AppendStats

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 108 · prototype

```
void FWmfMediaTracks::AppendStats(FString & OutStats) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474175)

Комментарий исходника

```
Append track statistics information to the given string.

@param OutStats The string to append the statistics to.
```

<a id="sym-474231"></a>

## FWmfMediaTracks::ClearFlags

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 115 · prototype

```
void FWmfMediaTracks::ClearFlags()
```

[Разбор связанной реализации](symbols-0475.md#sym-474176)

Комментарий исходника

```
Clear the streams flags.

@see GetFlags
```

<a id="sym-474232"></a>

## FWmfMediaTracks::CreateTopology

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 122 · prototype

```
TComPtr<IMFTopology> FWmfMediaTracks::CreateTopology()
```

[Разбор связанной реализации](symbols-0475.md#sym-474177)

Комментарий исходника

```
Create the playback topology for the current track selection.

@return The new topology.
```

<a id="sym-474233"></a>

## FWmfMediaTracks::GetDuration

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 130 · prototype

```
FTimespan FWmfMediaTracks::GetDuration() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474178)

Комментарий исходника

```
Get the total duration of the current media source.

@return Media duration.
@see GetInfo, GetSamples, Initialize
```

<a id="sym-474234"></a>

## FWmfMediaTracks::GetFlags

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 139 · prototype

```
void FWmfMediaTracks::GetFlags(bool & OutMediaSourceChanged,bool & OutSelectionChanged) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474179)

Комментарий исходника

```
Get the current flags.

@param OutMediaSourceChanged Will indicate whether the media source changed.
@param OutSelectionChanged Will indicate whether the track selection changed.
@see ClearFlags
```

<a id="sym-474235"></a>

## FWmfMediaTracks::GetInfo

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 147 · function

```
const FString & FWmfMediaTracks::GetInfo() const
```

Границы Ctags · строки 147–150

```
149 Возвращает Info
```

<a id="sym-474236"></a>

## FWmfMediaTracks::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 159 · prototype

```
void FWmfMediaTracks::Initialize(IMFMediaSource * InMediaSource,const FString & Url,const FMediaPlayerOptions * PlayerOptions)
```

[Разбор связанной реализации](symbols-0475.md#sym-474180)

Комментарий исходника

```
Initialize the track collection.

@param InMediaSource The media source object.
@param Url The media source URL.
@see IsInitialized, Shutdown
```

<a id="sym-474237"></a>

## FWmfMediaTracks::ReInitialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 166 · prototype

```
void FWmfMediaTracks::ReInitialize()
```

[Разбор связанной реализации](symbols-0475.md#sym-474181)

Комментарий исходника

```
Reinitialize the track collection

@see IsInitialized, Shutdown
```

<a id="sym-474238"></a>

## FWmfMediaTracks::IsInitialized

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 174 · function

```
bool FWmfMediaTracks::IsInitialized() const
```

AST · строки 174–177

```
176 Возвращает (MediaSource != NULL)
```

<a id="sym-474239"></a>

## FWmfMediaTracks::Shutdown

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 184 · prototype

```
void FWmfMediaTracks::Shutdown()
```

[Разбор связанной реализации](symbols-0475.md#sym-474182)

Комментарий исходника

```
Shut down the track collection.

@see Initialize, IsInitialized
```

<a id="sym-474240"></a>

## FWmfMediaTracks::SetSessionState

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 191 · prototype

```
void FWmfMediaTracks::SetSessionState(EMediaState InState)
```

[Разбор связанной реализации](symbols-0475.md#sym-474183)

Комментарий исходника

```
Call this to pass on the session state to us.

@param InState State of session.
```

<a id="sym-474241"></a>

## FWmfMediaTracks::SeekStarted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 198 · prototype

```
void FWmfMediaTracks::SeekStarted(const FTimespan & InTime,int32 InNewSequenceIndex)
```

[Разбор связанной реализации](symbols-0475.md#sym-474184)

Комментарий исходника

```
Notify track of triggered seek
```

<a id="sym-474242"></a>

## FWmfMediaTracks::LoopStarted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 203 · prototype

```
void FWmfMediaTracks::LoopStarted(float UnpausedSessionRate)
```

[Разбор связанной реализации](symbols-0475.md#sym-474185)

Комментарий исходника

```
Notify track of triggered loop
```

<a id="sym-474243"></a>

## FWmfMediaTracks::SetSession

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 205 · function

```
void FWmfMediaTracks::SetSession(FWmfMediaSession * InSession)
```

Выполняет присваивание Session из InSession. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–208

```
207 Записывает в Session значение InSession
```

<a id="sym-474244"></a>

## FWmfMediaTracks::SessionEnded

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 210 · prototype

```
void FWmfMediaTracks::SessionEnded()
```

[Разбор связанной реализации](symbols-0475.md#sym-474186)

<a id="sym-474245"></a>

## FWmfMediaTracks::RequestMoreVideoDataFromStreamSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 212 · prototype

```
void FWmfMediaTracks::RequestMoreVideoDataFromStreamSink()
```

[Разбор связанной реализации](symbols-0475.md#sym-474187)

<a id="sym-474246"></a>

## FWmfMediaTracks::ExecuteOnceMediaStreamSinkHasNoPendingRequests

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 214 · prototype

```
bool FWmfMediaTracks::ExecuteOnceMediaStreamSinkHasNoPendingRequests(TFunction<void ()> && ExecuteOnIdle)
```

[Разбор связанной реализации](symbols-0475.md#sym-474188)

<a id="sym-474247"></a>

## FWmfMediaTracks::FetchAudio

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 220 · function

```
bool FWmfMediaTracks::FetchAudio(TRange<FTimespan> TimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 220–220

```
220 Возвращает FetchAudio(TimeRange.GetLowerBound().IsOpen() ? TRange<FMediaTimeStamp>() : TRange<FMediaTimeStamp>(FMediaTimeStamp(TimeRange.GetLowerBoundValue(), 0), FMediaTimeStamp(TimeRange.GetUpperBoundValue(), 0)), OutSample)
```

<a id="sym-474248"></a>

## FWmfMediaTracks::FetchCaption

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 221 · function

```
bool FWmfMediaTracks::FetchCaption(TRange<FTimespan> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 221–221

```
221 Возвращает FetchCaption(TimeRange.GetLowerBound().IsOpen() ? TRange<FMediaTimeStamp>() : TRange<FMediaTimeStamp>(FMediaTimeStamp(TimeRange.GetLowerBoundValue(), 0), FMediaTimeStamp(TimeRange.GetUpperBoundValue(), 0)), OutSample)
```

<a id="sym-474249"></a>

## FWmfMediaTracks::FetchMetadata

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 222 · function

```
bool FWmfMediaTracks::FetchMetadata(TRange<FTimespan> TimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 222–222

```
222 Возвращает FetchMetadata(TimeRange.GetLowerBound().IsOpen() ? TRange<FMediaTimeStamp>() : TRange<FMediaTimeStamp>(FMediaTimeStamp(TimeRange.GetLowerBoundValue(), 0), FMediaTimeStamp(TimeRange.GetUpperBoundValue(), 0)), OutSample)
```

<a id="sym-474250"></a>

## FWmfMediaTracks::FetchVideo

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 223 · function

```
bool FWmfMediaTracks::FetchVideo(TRange<FTimespan> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 223–223

```
223 Возвращает FetchVideo(TimeRange.GetLowerBound().IsOpen() ? TRange<FMediaTimeStamp>() : TRange<FMediaTimeStamp>(FMediaTimeStamp(TimeRange.GetLowerBoundValue(), 0), FMediaTimeStamp(TimeRange.GetUpperBoundValue(), 0)), OutSample)
```

<a id="sym-474251"></a>

## FWmfMediaTracks::FetchAudio

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 225 · prototype

```
bool FWmfMediaTracks::FetchAudio(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0475.md#sym-474189)

<a id="sym-474252"></a>

## FWmfMediaTracks::FetchCaption

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 226 · prototype

```
bool FWmfMediaTracks::FetchCaption(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0475.md#sym-474190)

<a id="sym-474253"></a>

## FWmfMediaTracks::FetchMetadata

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 227 · prototype

```
bool FWmfMediaTracks::FetchMetadata(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0475.md#sym-474191)

<a id="sym-474254"></a>

## FWmfMediaTracks::FetchVideo

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 228 · prototype

```
bool FWmfMediaTracks::FetchVideo(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0475.md#sym-474192)

<a id="sym-474255"></a>

## FWmfMediaTracks::FlushSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 230 · prototype

```
void FWmfMediaTracks::FlushSamples()
```

[Разбор связанной реализации](symbols-0475.md#sym-474193)

<a id="sym-474256"></a>

## FWmfMediaTracks::FetchBestVideoSampleForTimeRange

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 232 · prototype

```
EFetchBestSampleResult FWmfMediaTracks::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bReverse,bool bConsistentResult)
```

[Разбор связанной реализации](symbols-0475.md#sym-474195)

<a id="sym-474257"></a>

## FWmfMediaTracks::SetMinExpectedNextSequenceIndex

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 233 · prototype

```
void FWmfMediaTracks::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

[Разбор связанной реализации](symbols-0475.md#sym-474196)

<a id="sym-474258"></a>

## FWmfMediaTracks::DiscardVideoSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 235 · prototype

```
bool FWmfMediaTracks::DiscardVideoSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

[Разбор связанной реализации](symbols-0475.md#sym-474198)

<a id="sym-474259"></a>

## FWmfMediaTracks::DiscardAudioSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 236 · prototype

```
bool FWmfMediaTracks::DiscardAudioSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

[Разбор связанной реализации](symbols-0475.md#sym-474199)

<a id="sym-474260"></a>

## FWmfMediaTracks::DiscardCaptionSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 237 · prototype

```
bool FWmfMediaTracks::DiscardCaptionSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

[Разбор связанной реализации](symbols-0475.md#sym-474200)

<a id="sym-474261"></a>

## FWmfMediaTracks::DiscardMetadataSamples

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 238 · prototype

```
bool FWmfMediaTracks::DiscardMetadataSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

[Разбор связанной реализации](symbols-0475.md#sym-474201)

<a id="sym-474262"></a>

## FWmfMediaTracks::PeekVideoSampleTime

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 239 · prototype

```
bool FWmfMediaTracks::PeekVideoSampleTime(FMediaTimeStamp & TimeStamp)
```

[Разбор связанной реализации](symbols-0475.md#sym-474197)

<a id="sym-474263"></a>

## FWmfMediaTracks::GetAudioTrackFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 245 · prototype

```
bool FWmfMediaTracks::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474202)

<a id="sym-474264"></a>

## FWmfMediaTracks::GetNumTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 246 · prototype

```
int32 FWmfMediaTracks::GetNumTracks(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474203)

<a id="sym-474265"></a>

## FWmfMediaTracks::GetNumTrackFormats

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 247 · prototype

```
int32 FWmfMediaTracks::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474204)

<a id="sym-474266"></a>

## FWmfMediaTracks::GetSelectedTrack

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 248 · prototype

```
int32 FWmfMediaTracks::GetSelectedTrack(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474205)

<a id="sym-474267"></a>

## FWmfMediaTracks::GetTrackDisplayName

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 249 · prototype

```
FText FWmfMediaTracks::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474206)

<a id="sym-474268"></a>

## FWmfMediaTracks::GetTrackFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 250 · prototype

```
int32 FWmfMediaTracks::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474207)

<a id="sym-474269"></a>

## FWmfMediaTracks::GetTrackLanguage

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 251 · prototype

```
FString FWmfMediaTracks::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474208)

<a id="sym-474270"></a>

## FWmfMediaTracks::GetTrackName

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 252 · prototype

```
FString FWmfMediaTracks::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474209)

<a id="sym-474271"></a>

## FWmfMediaTracks::GetVideoTrackFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 253 · prototype

```
bool FWmfMediaTracks::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474210)

<a id="sym-474272"></a>

## FWmfMediaTracks::SelectTrack

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 254 · prototype

```
bool FWmfMediaTracks::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0475.md#sym-474211)

<a id="sym-474273"></a>

## FWmfMediaTracks::SetTrackFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 255 · prototype

```
bool FWmfMediaTracks::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

[Разбор связанной реализации](symbols-0475.md#sym-474212)

<a id="sym-474274"></a>

## FWmfMediaTracks::SetVideoTrackFrameRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 256 · prototype

```
bool FWmfMediaTracks::SetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex,float FrameRate)
```

[Разбор связанной реализации](symbols-0475.md#sym-474213)

<a id="sym-474275"></a>

## FWmfMediaTracks::AddStreamToTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 269 · prototype

```
bool FWmfMediaTracks::AddStreamToTracks(uint32 StreamIndex,bool IsVideoDevice,FString & OutInfo)
```

[Разбор связанной реализации](symbols-0475.md#sym-474217)

Комментарий исходника

```
Add the specified stream to the track collection.

@param StreamIndex The index of the stream to add.
@param OutInfo Will contain appended debug information.
@param IsVideoDevice Whether the stream belongs to a video capture device.
@return true on success, false otherwise.
@see AddTrackToTopology
```

<a id="sym-474276"></a>

## FWmfMediaTracks::AddTrackToTopology

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 279 · prototype

```
bool FWmfMediaTracks::AddTrackToTopology(const FTrack & Track,IMFTopology & Topology)
```

[Разбор связанной реализации](symbols-0475.md#sym-474214)

Комментарий исходника

```
Add the given track to the specified playback topology.

@param Track The track to add.
@param Topology The playback topology.
@return true on success, false otherwise.
@see AddStreamToTracks
```

<a id="sym-474277"></a>

## FWmfMediaTracks::GetAudioFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 291 · prototype

```
const FFormat * FWmfMediaTracks::GetAudioFormat(int32 TrackIndex,int32 FormatIndex) const
```

Комментарий исходника

```
Get the specified audio format.

@param TrackIndex Index of the audio track that contains the format.
@param FormatIndex Index of the format to return.
@return Pointer to format, or nullptr if not found.
@see GetVideoFormat
```

<a id="sym-474278"></a>

## FWmfMediaTracks::GetTrack

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 300 · prototype

```
const FTrack * FWmfMediaTracks::GetTrack(EMediaTrackType TrackType,int32 TrackIndex) const
```

Комментарий исходника

```
Get the specified track information.

@param TrackType The type of track.
@param TrackIndex Index of the track to return.
@return Pointer to track, or nullptr if not found.
```

<a id="sym-474279"></a>

## FWmfMediaTracks::GetVideoFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 310 · prototype

```
const FFormat * FWmfMediaTracks::GetVideoFormat(int32 TrackIndex,int32 FormatIndex) const
```

Комментарий исходника

```
Get the specified video format.

@param TrackIndex Index of the video track that contains the format.
@param FormatIndex Index of the format to return.
@return Pointer to format, or nullptr if not found.
@see GetAudioFormat
```

<a id="sym-474280"></a>

## FWmfMediaTracks::HandleMediaSamplerClock

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 315 · prototype

```
void FWmfMediaTracks::HandleMediaSamplerClock(EWmfMediaSamplerClockEvent Event,EMediaTrackType TrackType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474221)

Комментарий исходника

```
Callback for handling media sampler pauses.
```

<a id="sym-474281"></a>

## FWmfMediaTracks::HandleMediaSamplerAudioSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 318 · prototype

```
void FWmfMediaTracks::HandleMediaSamplerAudioSample(const uint8 * Buffer,uint32 Size,FTimespan Duration,FTimespan Time)
```

[Разбор связанной реализации](symbols-0475.md#sym-474224)

Комментарий исходника

```
Callback for handling new samples from the streams' media sample buffers.
```

<a id="sym-474282"></a>

## FWmfMediaTracks::HandleMediaSamplerCaptionSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 321 · prototype

```
void FWmfMediaTracks::HandleMediaSamplerCaptionSample(const uint8 * Buffer,uint32 Size,FTimespan Duration,FTimespan Time)
```

[Разбор связанной реализации](symbols-0475.md#sym-474225)

Комментарий исходника

```
Callback for handling new caption samples.
```

<a id="sym-474283"></a>

## FWmfMediaTracks::HandleMediaSamplerMetadataSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 324 · prototype

```
void FWmfMediaTracks::HandleMediaSamplerMetadataSample(const uint8 * Buffer,uint32 Size,FTimespan Duration,FTimespan Time)
```

[Разбор связанной реализации](symbols-0475.md#sym-474226)

Комментарий исходника

```
Callback for handling new metadata samples.
```

<a id="sym-474284"></a>

## FWmfMediaTracks::HandleMediaSamplerVideoSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 327 · prototype

```
void FWmfMediaTracks::HandleMediaSamplerVideoSample(const uint8 * Buffer,uint32 Size,FTimespan Duration,FTimespan Time)
```

[Разбор связанной реализации](symbols-0475.md#sym-474227)

Комментарий исходника

```
Callback for handling new video samples.
```

<a id="sym-474285"></a>

## FWmfMediaTracks::AdjustTimeStamp

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 330 · prototype

```
FMediaTimeStamp FWmfMediaTracks::AdjustTimeStamp(FTimespan Time,EMediaTrackType TrackType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474222)

Комментарий исходника

```
Make sure sequence index is up to date and combine with given timestamp
```

<a id="sym-474286"></a>

## FWmfMediaTracks::IsSampleStillDesired

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Player/WmfMediaTracks.h, строка 333 · prototype

```
bool FWmfMediaTracks::IsSampleStillDesired()
```

[Разбор связанной реализации](symbols-0475.md#sym-474223)

Комментарий исходника

```
Check if the current sequence index to apply is still the one that is wanted.
```

<a id="sym-474287"></a>

## FWmfMediaByteStream::FWmfMediaByteStream

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 16 · function

```
FWmfMediaByteStream::FWmfMediaByteStream(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive)
```

AST · строки 16–20

```
17 Инициализирует — : AsyncReadInProgress(false) , Archive(InArchive) , RefCount(0)
20 Пустое тело функции.
```

<a id="sym-474288"></a>

## FWmfMediaByteStream::~FWmfMediaByteStream

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 23 · function

```
FWmfMediaByteStream::~FWmfMediaByteStream()
```

Передаёт управление check с аргументами RefCount == 0. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает check(RefCount == 0)
```

<a id="sym-474289"></a>

## STDMETHODIMP_

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 32 · function

```
STDMETHODIMP_(ULONG)
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–35

```
34 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-474290"></a>

## FWmfMediaByteStream::GetParameters

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 38 · function

```
STDMETHODIMP FWmfMediaByteStream::GetParameters(unsigned long *,unsigned long *)
```

AST · строки 38–41

```
40 Возвращает E_NOTIMPL
```

<a id="sym-474291"></a>

## FWmfMediaByteStream::Invoke

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 44 · function

```
STDMETHODIMP FWmfMediaByteStream::Invoke(IMFAsyncResult * AsyncResult)
```

AST · строки 44–99

```
47 Объявляет — IUnknown* State = NULL;
49 Если (FAILED(AsyncResult->GetState(&State)))
51   Возвращает S_OK
54 Объявляет — IMFAsyncResult* CallerResult = NULL;
56 Если (FAILED(State->QueryInterface(IID_PPV_ARGS(&CallerResult))))
58   Возвращает S_OK
61 Объявляет — IUnknown* Unknown = NULL;
63 Если ((CallerResult != NULL) && FAILED(CallerResult->GetObject(&Unknown)))
65   Возвращает S_OK
68 Объявляет — FWmfMediaReadState* ReadState = static_cast<FWmfMediaReadState*>(Unknown);
71 Объявляет — ULONG cbRead;
72 Вызывает Read(ReadState->GetReadBuffer(), ReadState->GetReadBufferSize() - ReadState->GetBytesRead(), &cbRead)
73 Вызывает ReadState->AddBytesRead(cbRead)
76 Если (CallerResult != NULL)
78   Вызывает CallerResult->SetStatus(S_OK)
79   Вызывает ::MFInvokeCallback(CallerResult)
83 Если (CallerResult != NULL)
85   Вызывает CallerResult->Release()
88 Если (Unknown != NULL)
90   Вызывает Unknown->Release()
93 Если (State != NULL)
95   Вызывает State->Release()
98 Возвращает S_OK
```

<a id="sym-474292"></a>

## FWmfMediaByteStream::QueryInterface

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 107 · function

```
STDMETHODIMP FWmfMediaByteStream::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 107–117

```
109 Объявляет — static const QITAB QITab[] = { QITABENT(FWmfMediaByteStream, IMFByteStream), QITABENT(FWmfMediaByteStream, IMFAsyncCallback), { 0 } };
116 Возвращает QISearch( this, QITab, RefID, Object )
```

<a id="sym-474293"></a>

## STDMETHODIMP_

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 124 · function

```
STDMETHODIMP_(ULONG)
```

Границы Ctags · строки 124–134

```
126 Объявляет — int32 CurrentRefCount = FPlatformAtomics::InterlockedDecrement(&RefCount);
128 Если (CurrentRefCount == 0)
130   Операция — delete this
133 Возвращает CurrentRefCount
```

<a id="sym-474294"></a>

## FWmfMediaByteStream::BeginRead

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 140 · function

```
STDMETHODIMP FWmfMediaByteStream::BeginRead(BYTE * pb,ULONG cb,IMFAsyncCallback * pCallback,IUnknown * punkState)
```

AST · строки 140–165

```
142 Если ((pCallback == NULL) || (pb == NULL))
144   Возвращает E_INVALIDARG
147 Объявляет — TComPtr<FWmfMediaReadState> ReadState = new FWmfMediaReadState(pb, cb);
149 Если (ReadState == NULL)
151   Возвращает E_OUTOFMEMORY
154 Объявляет — IMFAsyncResult* AsyncResult = NULL;
155 Объявляет — HRESULT Result = ::MFCreateAsyncResult(ReadState, pCallback, punkState, &AsyncResult);
157 Если (SUCCEEDED(Result))
159   Записывает в AsyncReadInProgress значение true
160   Записывает в Result значение ::MFPutWorkItem(MFASYNC_CALLBACK_QUEUE_STANDARD, this, AsyncResult)
161   Вызывает AsyncResult->Release()
164 Возвращает Result
```

<a id="sym-474295"></a>

## FWmfMediaByteStream::BeginWrite

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 168 · function

```
STDMETHODIMP FWmfMediaByteStream::BeginWrite(const BYTE * pb,ULONG cb,IMFAsyncCallback * pCallback,IUnknown * punkState)
```

AST · строки 168–171

```
170 Возвращает E_NOTIMPL
```

<a id="sym-474296"></a>

## FWmfMediaByteStream::Close

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 174 · function

```
STDMETHODIMP FWmfMediaByteStream::Close()
```

AST · строки 174–177

```
176 Возвращает S_OK
```

<a id="sym-474297"></a>

## FWmfMediaByteStream::EndRead

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 180 · function

```
STDMETHODIMP FWmfMediaByteStream::EndRead(IMFAsyncResult * pResult,ULONG * pcbRead)
```

AST · строки 180–199

```
182 Если (pcbRead == NULL)
184   Возвращает E_INVALIDARG
187 Объявляет — IUnknown* Unknown;
189 Вызывает pResult->GetObject(&Unknown)
190 Объявляет — FWmfMediaReadState* ReadState = static_cast<FWmfMediaReadState*>(Unknown);
191 Записывает в *pcbRead значение (ULONG)ReadState->GetBytesRead()
193 Вызывает Unknown->Release()
196 Записывает в AsyncReadInProgress значение false
198 Возвращает S_OK
```

<a id="sym-474298"></a>

## FWmfMediaByteStream::EndWrite

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 202 · function

```
STDMETHODIMP FWmfMediaByteStream::EndWrite(IMFAsyncResult * pResult,ULONG * pcbWritten)
```

AST · строки 202–205

```
204 Возвращает E_NOTIMPL
```

<a id="sym-474299"></a>

## FWmfMediaByteStream::Flush

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 208 · function

```
STDMETHODIMP FWmfMediaByteStream::Flush()
```

AST · строки 208–211

```
210 Возвращает E_NOTIMPL
```

<a id="sym-474300"></a>

## FWmfMediaByteStream::GetCapabilities

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 214 · function

```
STDMETHODIMP FWmfMediaByteStream::GetCapabilities(DWORD * pdwCapabilities)
```

AST · строки 214–220

```
216 Объявляет — FScopeLock ScopeLock(&CriticalSection);
217 Записывает в *pdwCapabilities значение MFBYTESTREAM_IS_READABLE | MFBYTESTREAM_IS_SEEKABLE
219 Возвращает S_OK
```

<a id="sym-474301"></a>

## FWmfMediaByteStream::GetCurrentPosition

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 223 · function

```
STDMETHODIMP FWmfMediaByteStream::GetCurrentPosition(QWORD * pqwPosition)
```

AST · строки 223–229

```
225 Объявляет — FScopeLock ScopeLock(&CriticalSection);
226 Записывает в *pqwPosition значение Archive->Tell()
228 Возвращает S_OK
```

<a id="sym-474302"></a>

## FWmfMediaByteStream::GetLength

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 232 · function

```
STDMETHODIMP FWmfMediaByteStream::GetLength(QWORD * pqwLength)
```

AST · строки 232–238

```
234 Объявляет — FScopeLock ScopeLock(&CriticalSection);
235 Записывает в *pqwLength значение (QWORD)Archive->TotalSize()
237 Возвращает S_OK
```

<a id="sym-474303"></a>

## FWmfMediaByteStream::IsEndOfStream

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 241 · function

```
STDMETHODIMP FWmfMediaByteStream::IsEndOfStream(BOOL * pfEndOfStream)
```

AST · строки 241–252

```
243 Если (pfEndOfStream == NULL)
245   Возвращает E_INVALIDARG
248 Объявляет — FScopeLock ScopeLock(&CriticalSection);
249 Записывает в *pfEndOfStream значение Archive->AtEnd() ? TRUE : FALSE
251 Возвращает S_OK
```

<a id="sym-474304"></a>

## FWmfMediaByteStream::Read

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 255 · function

```
STDMETHODIMP FWmfMediaByteStream::Read(BYTE * pb,ULONG cb,ULONG * pcbRead)
```

AST · строки 255–286

```
257 Объявляет — FScopeLock ScopeLock(&CriticalSection);
259 Объявляет — int64 Position = Archive->Tell();
260 Объявляет — int64 Size = Archive->TotalSize();
261 Объявляет — ULONG BytesToRead = cb;
263 Если (BytesToRead > (ULONG)Size)
265   Записывает в BytesToRead значение Size
268 Если ((Size - BytesToRead) < Archive->Tell())
270   Записывает в BytesToRead значение Size - Position
273 Если (BytesToRead > 0)
275   Вызывает Archive->Serialize(pb, BytesToRead)
278 Если (pcbRead != NULL)
280   Записывает в *pcbRead значение BytesToRead
283 Вызывает Archive->Seek(Position + BytesToRead)
285 Возвращает S_OK
```

<a id="sym-474305"></a>

## FWmfMediaByteStream::Seek

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 289 · function

```
STDMETHODIMP FWmfMediaByteStream::Seek(MFBYTESTREAM_SEEK_ORIGIN SeekOrigin,LONGLONG qwSeekOffset,DWORD dwSeekFlags,QWORD * pqwCurrentPosition)
```

AST · строки 289–313

```
291 Объявляет — FScopeLock ScopeLock(&CriticalSection);
293 Если (AsyncReadInProgress)
295   Возвращает S_FALSE
298 Если (SeekOrigin == msoCurrent)
300   Вызывает Archive->Seek(Archive->Tell() + qwSeekOffset)
302 Иначе
304   Вызывает Archive->Seek(qwSeekOffset)
307 Если (pqwCurrentPosition != NULL)
309   Записывает в *pqwCurrentPosition значение (QWORD)Archive->Tell()
312 Возвращает S_OK
```

<a id="sym-474306"></a>

## FWmfMediaByteStream::SetLength

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 316 · function

```
STDMETHODIMP FWmfMediaByteStream::SetLength(QWORD qwLength)
```

AST · строки 316–319

```
318 Возвращает E_NOTIMPL
```

<a id="sym-474307"></a>

## FWmfMediaByteStream::SetCurrentPosition

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 322 · function

```
STDMETHODIMP FWmfMediaByteStream::SetCurrentPosition(QWORD qwPosition)
```

AST · строки 322–340

```
324 Объявляет — FScopeLock ScopeLock(&CriticalSection);
326 Если (AsyncReadInProgress)
328   Возвращает S_FALSE
331 Если (qwPosition > (QWORD)Archive->TotalSize())
334   Записывает в qwPosition значение (QWORD)Archive->TotalSize()
337 Вызывает Archive->Seek((int64)qwPosition)
339 Возвращает S_OK
```

<a id="sym-474308"></a>

## FWmfMediaByteStream::Write

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.cpp, строка 343 · function

```
STDMETHODIMP FWmfMediaByteStream::Write(const BYTE * pb,ULONG cb,ULONG * pcbWritten)
```

AST · строки 343–346

```
345 Возвращает E_NOTIMPL
```

<a id="sym-474309"></a>

## FWmfMediaByteStream::FWmfMediaByteStream

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 26 · prototype

```
FWmfMediaByteStream::FWmfMediaByteStream(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive)
```

[Разбор связанной реализации](symbols-0475.md#sym-474287)

Комментарий исходника

```
Creates and initializes a new instance from the specified buffer.

@param InArchive The archive to stream from.
```

<a id="sym-474310"></a>

## FWmfMediaByteStream::AddRef

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 32 · prototype

```
ULONG FWmfMediaByteStream::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-474311"></a>

## FWmfMediaByteStream::GetParameters

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 33 · prototype

```
STDMETHODIMP FWmfMediaByteStream::GetParameters(unsigned long *,unsigned long *)
```

[Разбор связанной реализации](symbols-0475.md#sym-474290)

<a id="sym-474312"></a>

## FWmfMediaByteStream::Invoke

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 34 · prototype

```
STDMETHODIMP FWmfMediaByteStream::Invoke(IMFAsyncResult * AsyncResult)
```

[Разбор связанной реализации](symbols-0475.md#sym-474291)

<a id="sym-474313"></a>

## FWmfMediaByteStream::QueryInterface

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 35 · prototype

```
STDMETHODIMP FWmfMediaByteStream::QueryInterface(REFIID RefID,void ** Object)
```

[Разбор связанной реализации](symbols-0475.md#sym-474292)

<a id="sym-474314"></a>

## FWmfMediaByteStream::Release

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 36 · prototype

```
ULONG FWmfMediaByteStream::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-474315"></a>

## FWmfMediaByteStream::BeginRead

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 42 · prototype

```
STDMETHODIMP FWmfMediaByteStream::BeginRead(BYTE * pb,ULONG cb,IMFAsyncCallback * pCallback,IUnknown * punkState)
```

[Разбор связанной реализации](symbols-0475.md#sym-474294)

<a id="sym-474316"></a>

## FWmfMediaByteStream::BeginWrite

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 43 · prototype

```
STDMETHODIMP FWmfMediaByteStream::BeginWrite(const BYTE * pb,ULONG cb,IMFAsyncCallback * pCallback,IUnknown * punkState)
```

[Разбор связанной реализации](symbols-0475.md#sym-474295)

<a id="sym-474317"></a>

## FWmfMediaByteStream::Close

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 44 · prototype

```
STDMETHODIMP FWmfMediaByteStream::Close()
```

[Разбор связанной реализации](symbols-0475.md#sym-474296)

<a id="sym-474318"></a>

## FWmfMediaByteStream::EndRead

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 45 · prototype

```
STDMETHODIMP FWmfMediaByteStream::EndRead(IMFAsyncResult * pResult,ULONG * pcbRead)
```

[Разбор связанной реализации](symbols-0475.md#sym-474297)

<a id="sym-474319"></a>

## FWmfMediaByteStream::EndWrite

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 46 · prototype

```
STDMETHODIMP FWmfMediaByteStream::EndWrite(IMFAsyncResult * pResult,ULONG * pcbWritten)
```

[Разбор связанной реализации](symbols-0475.md#sym-474298)

<a id="sym-474320"></a>

## FWmfMediaByteStream::Flush

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 47 · prototype

```
STDMETHODIMP FWmfMediaByteStream::Flush()
```

[Разбор связанной реализации](symbols-0475.md#sym-474299)

<a id="sym-474321"></a>

## FWmfMediaByteStream::GetCapabilities

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 48 · prototype

```
STDMETHODIMP FWmfMediaByteStream::GetCapabilities(DWORD * pdwCapabilities)
```

[Разбор связанной реализации](symbols-0475.md#sym-474300)

<a id="sym-474322"></a>

## FWmfMediaByteStream::GetCurrentPosition

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 49 · prototype

```
STDMETHODIMP FWmfMediaByteStream::GetCurrentPosition(QWORD * pqwPosition)
```

[Разбор связанной реализации](symbols-0475.md#sym-474301)

<a id="sym-474323"></a>

## FWmfMediaByteStream::GetLength

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 50 · prototype

```
STDMETHODIMP FWmfMediaByteStream::GetLength(QWORD * pqwLength)
```

[Разбор связанной реализации](symbols-0475.md#sym-474302)

<a id="sym-474324"></a>

## FWmfMediaByteStream::IsEndOfStream

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 51 · prototype

```
STDMETHODIMP FWmfMediaByteStream::IsEndOfStream(BOOL * pfEndOfStream)
```

[Разбор связанной реализации](symbols-0475.md#sym-474303)

<a id="sym-474325"></a>

## FWmfMediaByteStream::Read

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 52 · prototype

```
STDMETHODIMP FWmfMediaByteStream::Read(BYTE * pb,ULONG cb,ULONG * pcbRead)
```

[Разбор связанной реализации](symbols-0475.md#sym-474304)

<a id="sym-474326"></a>

## FWmfMediaByteStream::Seek

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 53 · prototype

```
STDMETHODIMP FWmfMediaByteStream::Seek(MFBYTESTREAM_SEEK_ORIGIN SeekOrigin,LONGLONG qwSeekOffset,DWORD dwSeekFlags,QWORD * pqwCurrentPosition)
```

[Разбор связанной реализации](symbols-0475.md#sym-474305)

<a id="sym-474327"></a>

## FWmfMediaByteStream::SetLength

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 54 · prototype

```
STDMETHODIMP FWmfMediaByteStream::SetLength(QWORD qwLength)
```

[Разбор связанной реализации](symbols-0475.md#sym-474306)

<a id="sym-474328"></a>

## FWmfMediaByteStream::SetCurrentPosition

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 55 · prototype

```
STDMETHODIMP FWmfMediaByteStream::SetCurrentPosition(QWORD qwPosition)
```

[Разбор связанной реализации](symbols-0475.md#sym-474307)

<a id="sym-474329"></a>

## FWmfMediaByteStream::Write

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 56 · prototype

```
STDMETHODIMP FWmfMediaByteStream::Write(const BYTE * pb,ULONG cb,ULONG * pcbWritten)
```

[Разбор связанной реализации](symbols-0475.md#sym-474308)

<a id="sym-474330"></a>

## FWmfMediaByteStream::~FWmfMediaByteStream

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaByteStream.h, строка 61 · prototype

```
FWmfMediaByteStream::~FWmfMediaByteStream()
```

[Разбор связанной реализации](symbols-0475.md#sym-474288)

Комментарий исходника

```
Hidden destructor.
```

<a id="sym-474331"></a>

## FRHICommandCopyResource::FRHICommandCopyResource

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaHardwareVideoDecodingRendering.cpp, строка 41 · function

```
FRHICommandCopyResource::FRHICommandCopyResource(ID3D11Texture2D * InSampleTexture,FRHITexture * InSampleDestinationTexture)
```

AST · строки 41–45

```
42 Инициализирует — : SampleTexture(InSampleTexture) , SampleDestinationTexture(InSampleDestinationTexture)
44 Пустое тело функции.
```

<a id="sym-474332"></a>

## FRHICommandCopyResource::Execute

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaHardwareVideoDecodingRendering.cpp, строка 47 · function

```
void FRHICommandCopyResource::Execute(FRHICommandListBase & CmdList)
```

AST · строки 47–104

```
49 Вызывает LLM_SCOPE(ELLMTag::MediaStreaming)
50 Объявляет — ID3D11Device* D3D11Device = GetID3D11DynamicRHI()->RHIGetDevice();
51 Объявляет — ID3D11DeviceContext* D3D11DeviceContext = GetID3D11DynamicRHI()->RHIGetDeviceContext();
53 Если (D3D11DeviceContext)
55   Объявляет — ID3D11Resource* DestinationTexture = GetID3D11DynamicRHI()->RHIGetResource(SampleDestinationTexture);
56   Если (DestinationTexture)
58     Объявляет — TComPtr<IDXGIResource> OtherResource(nullptr);
59     Вызывает SampleTexture->QueryInterface(__uuidof(IDXGIResource), (void**)&OtherResource)
61     Если (OtherResource)
63       Объявляет — HANDLE SharedHandle = nullptr;
64       Если (OtherResource->GetSharedHandle(&SharedHandle) == S_OK)
66         Если (SharedHandle != 0)
68           Объявляет — TComPtr<ID3D11Resource> SharedResource;
69           Вызывает D3D11Device->OpenSharedResource(SharedHandle, __uuidof(ID3D11Texture2D), (void**)&SharedResource)
71           Если (SharedResource)
73             Объявляет — TComPtr<IDXGIKeyedMutex> KeyedMutex;
74             Вызывает SharedResource->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)&KeyedMutex)
76             Если (KeyedMutex)
81               Если (KeyedMutex->AcquireSync(1, 0) == S_OK)
84                 Вызывает D3D11DeviceContext->CopyResource(DestinationTexture, SharedResource)
85                 Вызывает KeyedMutex->ReleaseSync(2)
87               Иначе
92                 Если (KeyedMutex->AcquireSync(2, INFINITE) == S_OK)
94                   Вызывает KeyedMutex->ReleaseSync(2)
```

<a id="sym-474333"></a>

## FWmfMediaHardwareVideoDecodingParameters::ConvertTextureFormat_RenderThread

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaHardwareVideoDecodingRendering.cpp, строка 107 · function

```
bool FWmfMediaHardwareVideoDecodingParameters::ConvertTextureFormat_RenderThread(FRHICommandListImmediate & RHICmdList,FWmfMediaHardwareVideoDecodingTextureSample * InSample,FTextureRHIRef InDstTexture)
```

AST · строки 107–308

```
109 Вызывает LLM_SCOPE(ELLMTag::MediaStreaming)
111 Если (InSample == nullptr || !InDstTexture.IsValid())
113   Возвращает false
116 Вызывает check(InSample)
118 Объявляет — TComPtr<ID3D11Texture2D> SampleTexture = InSample->GetSourceTexture();
121 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, MediaTextureConversion, "FWmfMediaHardwareVideoDecodingParameters_Convert")
123 Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::SRVMask, ERHIAccess::RTV))
125 Объявляет — FRHIRenderPassInfo RPInfo(InDstTexture, ERenderTargetActions::DontLoad_Store);
126 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ConvertTextureFormat"))
129 Вызывает RHICmdList.SetViewport(0, 0, 0.f, InSample->GetDim().X, InSample->GetDim().Y, 1.f)
132 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
133 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
134 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
135 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
136 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
137 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
138 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
141 Объявляет — FTextureRHIRef SampleDestinationTexture = InSample->GetOrCreateDestinationTexture(RHICmdList);
142 Если (InSample->IsBufferExternal() || !SampleTexture.IsValid())
144   Объявляет — const uint8* Data = (const uint8*)InSample->GetBuffer();
146   Объявляет — uint32 Stride = InSample->GetStride();
147   Объявляет — uint32 Height = InSample->GetDim().Y;
148   Объявляет — FUpdateTextureRegion2D Region(0, 0, 0, 0, InSample->GetDim().X, Height);
149   Вызывает RHICmdList.UpdateTexture2D(SampleDestinationTexture, 0, Region, Stride, Data)
151 Иначе
153   Если (RHICmdList.Bypass())
155     Объявляет — FRHICommandCopyResource Cmd(SampleTexture, SampleDestinationTexture);
156     Вызывает Cmd.Execute(RHICmdList)
158   Иначе
160     Операция — new (RHICmdList.AllocCommand<FRHICommandCopyResource>()) FRHICommandCopyResource(SampleTexture, SampleDestinationTexture)
164 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
166 Если (InSample->GetFormat() == EMediaTextureSampleFormat::CharNV12)
168   Объявляет — TShaderMapRef< FHardwareVideoDecodingVS > VertexShader(GlobalShaderMap);
169   Объявляет — TShaderMapRef< FHardwareVideoDecodingPS > PixelShader(GlobalShaderMap);
170   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
171   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
173   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
175   Объявляет — FShaderResourceViewRHIRef Y_SRV = RHICmdList.CreateShaderResourceView( SampleDestinationTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(SampleDestinationTexture) .SetMipRange(0, 1) .SetFormat(PF_G8));
181   Объявляет — FShaderResourceViewRHIRef UV_SRV = RHICmdList.CreateShaderResourceView( SampleDestinationTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(SampleDestinationTexture) .SetMipRange(0, 1) .SetFormat(PF_R8G8));
188   Объявляет — const FHardwareVideoDecodingShaderParams Parameters = FWmfMediaHardwareVideoDecodingShader::GetParameters(Y_SRV, UV_SRV, InSample->IsOutputSrgb());
190   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Parameters)
191   Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Parameters)
193 Иначе
193   Если ((InSample->GetFormat() == EMediaTextureSampleFormat::CharBGRA) || (InSample->GetFormat() == EMediaTextureSampleFormat::DXT1) || (InSample->GetFormat() == EMediaTextureSampleFormat::DXT5))
197     Объявляет — TShaderMapRef< FHardwareVideoDecodingVS > VertexShader(GlobalShaderMap);
198     Объявляет — TShaderMapRef< FHardwareVideoDecodingPassThroughPS > PixelShader(GlobalShaderMap);
199     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
200     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
202     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
204     Объявляет — EPixelFormat PixelFormat = PF_B8G8R8A8;
205     Если (InSample->GetFormat() == EMediaTextureSampleFormat::DXT1)
207       Записывает в PixelFormat значение PF_DXT1
209     Иначе
209       Если (InSample->GetFormat() == EMediaTextureSampleFormat::DXT5)
211         Записывает в PixelFormat значение PF_DXT5
213     Объявляет — FShaderResourceViewRHIRef SRV = RHICmdList.CreateShaderResourceView( SampleDestinationTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(SampleDestinationTexture) .SetFormat(PixelFormat));
219     Объявляет — const FHardwareVideoDecodingShaderParams Parameters = FWmfMediaHardwareVideoDecodingShader::GetParameters(SRV, InSample->IsOutputSrgb());
221     Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Parameters)
222     Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Parameters)
224   Иначе
224     Если (InSample->GetFormat() == EMediaTextureSampleFormat::Y416)
226       Объявляет — TShaderMapRef< FHardwareVideoDecodingVS > VertexShader(GlobalShaderMap);
227       Объявляет — TShaderMapRef< FHardwareVideoDecodingY416PS > PixelShader(GlobalShaderMap);
228       Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
229       Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
231       Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
233       Объявляет — FShaderResourceViewRHIRef SRV = RHICmdList.CreateShaderResourceView( SampleDestinationTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(SampleDestinationTexture) .SetFormat(PF_A16B16G16R16));
239       Объявляет — const FHardwareVideoDecodingShaderParams Parameters = FWmfMediaHardwareVideoDecodingShader::GetParameters(SRV, InSample->IsOutputSrgb());
241       Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Parameters)
242       Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Parameters)
244     Иначе
244       Если (InSample->GetFormat() == EMediaTextureSampleFormat::YCoCg_DXT5)
246         Объявляет — TShaderMapRef< FHardwareVideoDecodingVS > VertexShader(GlobalShaderMap);
247         Объявляет — TShaderMapRef< FHardwareVideoDecodingYCoCgPS > PixelShader(GlobalShaderMap);
248         Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
249         Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
251         Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
253         Объявляет — FShaderResourceViewRHIRef SRV = RHICmdList.CreateShaderResourceView( SampleDestinationTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(SampleDestinationTexture) .SetFormat(PF_DXT5));
259         Объявляет — const FHardwareVideoDecodingShaderParams Parameters = FWmfMediaHardwareVideoDecodingShader::GetParameters(SRV, InSample->IsOutputSrgb());
261         Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Parameters)
262         Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Parameters)
264       Иначе
264         Если (InSample->GetFormat() == EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4)
267           Объявляет — FTextureRHIRef SampleDestinationAlphaTexture = InSample->GetOrCreateDestinationAlphaTexture(RHICmdList);
269           Объявляет — const uint8* Data = ((const uint8*)InSample->GetBuffer()) + InSample->GetDim().X * InSample->GetDim().Y;
271           Объявляет — uint32 Stride = InSample->GetDim().X * 2;
272           Объявляет — uint32 Height = InSample->GetDim().Y;
273           Объявляет — FUpdateTextureRegion2D Region(0, 0, 0, 0, InSample->GetDim().X, Height);
274           Вызывает RHICmdList.UpdateTexture2D(SampleDestinationAlphaTexture, 0, Region, Stride, Data)
277           Объявляет — TShaderMapRef< FHardwareVideoDecodingVS > VertexShader(GlobalShaderMap);
278           Объявляет — TShaderMapRef< FHardwareVideoDecodingYCoCgAlphaPS > PixelShader(GlobalShaderMap);
279           Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
280           Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
282           Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
284           Объявляет — FShaderResourceViewRHIRef SRV = RHICmdList.CreateShaderResourceView( SampleDestinationTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(SampleDestinationTexture) .SetFormat(PF_DXT5));
289           Объявляет — FShaderResourceViewRHIRef SRVAlpha = RHICmdList.CreateShaderResourceView( SampleDestinationAlphaTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(SampleDestinationAlphaTexture) .SetFormat(PF_BC4));
295           Объявляет — const FHardwareVideoDecodingShaderParams VsParameters = FWmfMediaHardwareVideoDecodingShader::GetParameters(SRV, InSample->IsOutputSrgb());
296           Объявляет — const FHardwareVideoDecodingShaderParams PsParameters = FWmfMediaHardwareVideoDecodingShader::GetParameters(SRV, SRVAlpha, InSample->IsOutputSrgb());
298           Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VsParameters)
299           Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PsParameters)
302 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
303 Вызывает RHICmdList.EndRenderPass()
304 Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::RTV, ERHIAccess::SRVMask))
307 Возвращает true
```

<a id="sym-474334"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::InitializeSourceTexture

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaHardwareVideoDecodingTextureSample.cpp, строка 9 · function

```
ID3D11Texture2D * FWmfMediaHardwareVideoDecodingTextureSample::InitializeSourceTexture(const TRefCountPtr<ID3D11Device> & InD3D11Device,FMediaTimeStamp InTime,FTimespan InDuration,const FIntPoint & InDim,EPixelFormat InFormat,EMediaTextureSampleFormat InMediaTextureSampleFormat)
```

AST · строки 9–52

```
11 Записывает в Time значение InTime
12 Записывает в Dim значение InDim
13 Записывает в OutputDim значение InDim
14 Записывает в Duration значение InDuration
15 Записывает в SampleFormat значение InMediaTextureSampleFormat
16 Записывает в Format значение InFormat
18 Если (SourceTexture.IsValid())
20   Объявляет — D3D11_TEXTURE2D_DESC Desc;
21   Вызывает SourceTexture->GetDesc(&Desc)
23   Если (Desc.Width == Dim.X && Desc.Height == Dim.Y)
25     Возвращает SourceTexture
29 Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
30 Записывает в TextureDesc.Width значение Dim.X
31 Записывает в TextureDesc.Height значение Dim.Y
32 Записывает в TextureDesc.MipLevels значение 1
33 Записывает в TextureDesc.ArraySize значение 1
34 Записывает в TextureDesc.Format значение (DXGI_FORMAT)GPixelFormats[InFormat].PlatformFormat
35 Записывает в TextureDesc.SampleDesc.Count значение 1
36 Записывает в TextureDesc.SampleDesc.Quality значение 0
37 Записывает в TextureDesc.Usage значение D3D11_USAGE_DEFAULT
38 Записывает в TextureDesc.BindFlags значение 0
39 Записывает в TextureDesc.CPUAccessFlags значение 0
40 Записывает в TextureDesc.MiscFlags значение D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX
42 Вызывает SourceTexture.Reset()
43 Объявляет — HRESULT res = InD3D11Device->CreateTexture2D(&TextureDesc, nullptr, &SourceTexture);
44 Если (res != S_OK)
46   Вызывает UE_LOGF(LogWmfMedia, Warning, "InD3D11Device->CreateTexture2D() for media source texture failed. (HR=%x)", res)
49 Записывает в D3D11Device значение InD3D11Device
51 Возвращает SourceTexture
```

<a id="sym-474335"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::ShutdownPoolable

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaHardwareVideoDecodingTextureSample.cpp, строка 55 · function

```
void FWmfMediaHardwareVideoDecodingTextureSample::ShutdownPoolable()
```

AST · строки 55–98

```
57 Вызывает FWmfMediaTextureSample::ShutdownPoolable()
60 Объявляет — TComPtr<IDXGIResource> OtherResource(nullptr);
61 Если (SourceTexture)
63   Вызывает SourceTexture->QueryInterface(__uuidof(IDXGIResource), (void**)&OtherResource)
66 Если (OtherResource)
68   Объявляет — HANDLE SharedHandle = nullptr;
69   Если (OtherResource->GetSharedHandle(&SharedHandle) == S_OK)
71     Объявляет — TComPtr<ID3D11Resource> SharedResource;
72     Вызывает D3D11Device->OpenSharedResource(SharedHandle, __uuidof(ID3D11Texture2D), (void**)&SharedResource)
73     Если (SharedResource)
75       Объявляет — TComPtr<IDXGIKeyedMutex> KeyedMutex;
76       Вызывает OtherResource->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)&KeyedMutex)
78       Если (KeyedMutex)
81         Если (KeyedMutex->AcquireSync(1, 0) == S_OK)
84           Вызывает KeyedMutex->ReleaseSync(0)
86         Иначе
86           Если (KeyedMutex->AcquireSync(2, 0) == S_OK)
89             Вызывает KeyedMutex->ReleaseSync(0)
96 Записывает в AlphaFormat значение PF_Unknown
97 Записывает в bIsDestinationTextureSRGB значение false
```

<a id="sym-474336"></a>

## FWmfMediaReadState::FWmfMediaReadState

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaReadState.h, строка 33 · function

```
FWmfMediaReadState::FWmfMediaReadState(BYTE * InReadBuffer,ULONG InReadBufferSize)
```

AST · строки 33–38

```
34 Инициализирует — : BytesRead(0) , ReadBuffer(InReadBuffer) , ReadBufferSize(InReadBufferSize) , RefCount(0)
38 Пустое тело функции.
```

<a id="sym-474337"></a>

## FWmfMediaReadState::AddBytesRead

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaReadState.h, строка 47 · function

```
void FWmfMediaReadState::AddBytesRead(uint64 BytesToAdd)
```

AST · строки 47–50

```
49 Обновляет BytesRead операцией += с BytesToAdd
```

<a id="sym-474338"></a>

## FWmfMediaReadState::GetReadBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaReadState.h, строка 57 · function

```
BYTE * FWmfMediaReadState::GetReadBuffer() const
```

AST · строки 57–60

```
59 Возвращает ReadBuffer
```

<a id="sym-474339"></a>

## FWmfMediaReadState::GetReadBufferSize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaReadState.h, строка 67 · function

```
ULONG FWmfMediaReadState::GetReadBufferSize() const
```

AST · строки 67–70

```
69 Возвращает ReadBufferSize
```

<a id="sym-474340"></a>

## FWmfMediaReadState::GetBytesRead

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaReadState.h, строка 77 · function

```
uint64 FWmfMediaReadState::GetBytesRead() const
```

AST · строки 77–80

```
79 Возвращает BytesRead
```

<a id="sym-474341"></a>

## FWmfMediaReadState::QueryInterface

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaReadState.h, строка 91 · function

```
STDMETHODIMP FWmfMediaReadState::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 91–100

```
93 Объявляет — static const QITAB QITab[] = { QITABENT(FWmfMediaReadState, IUnknown), { 0 } };
99 Возвращает QISearch( this, QITab, RefID, Object )
```

<a id="sym-474342"></a>

## FWmfMediaReadState::AddRef

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaReadState.h, строка 106 · function

```
ULONG FWmfMediaReadState::AddRef()
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-474343"></a>

## FWmfMediaReadState::Release

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaReadState.h, строка 111 · function

```
ULONG FWmfMediaReadState::Release()
```

AST · строки 111–121

```
113 Объявляет — int32 CurrentRefCount = FPlatformAtomics::InterlockedDecrement(&RefCount);
115 Если (CurrentRefCount == 0)
117   Операция — delete this
120 Возвращает CurrentRefCount
```

<a id="sym-474344"></a>

## FWmfMediaReadState::~FWmfMediaReadState

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaReadState.h, строка 126 · function

```
FWmfMediaReadState::~FWmfMediaReadState()
```

Передаёт управление check с аргументами RefCount == 0. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает check(RefCount == 0)
```

<a id="sym-474345"></a>

## FWmfMediaSampler::FWmfMediaSampler

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 38 · function

```
FWmfMediaSampler::FWmfMediaSampler()
```

AST · строки 38–40

```
39 Инициализирует — : RefCount(0)
40 Пустое тело функции.
```

<a id="sym-474346"></a>

## FWmfMediaSampler::DECLARE_EVENT_OneParam

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 45 · function

```
FWmfMediaSampler::DECLARE_EVENT_OneParam(FWmfMediaSampler,FOnClock,EWmfMediaSamplerClockEvent)
```

Границы Ctags · строки 45–49

```
48 Возвращает ClockEvent
```

<a id="sym-474347"></a>

## FWmfMediaSampler::DECLARE_EVENT_FourParams

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 52 · function

```
FWmfMediaSampler::DECLARE_EVENT_FourParams(FWmfMediaSampler,FOnSample,const uint8 *,uint32,FTimespan,FTimespan)
```

Границы Ctags · строки 52–56

```
55 Возвращает SampleEvent
```

<a id="sym-474348"></a>

## FWmfMediaSampler::OnClockPause

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 62 · function

```
STDMETHODIMP FWmfMediaSampler::OnClockPause(MFTIME SystemTime)
```

AST · строки 62–67

```
64 Вызывает ClockEvent.Broadcast(EWmfMediaSamplerClockEvent::Paused)
66 Возвращает S_OK
```

<a id="sym-474349"></a>

## FWmfMediaSampler::OnClockRestart

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 69 · function

```
STDMETHODIMP FWmfMediaSampler::OnClockRestart(MFTIME SystemTime)
```

AST · строки 69–74

```
71 Вызывает ClockEvent.Broadcast(EWmfMediaSamplerClockEvent::Restarted)
73 Возвращает S_OK
```

<a id="sym-474350"></a>

## FWmfMediaSampler::OnClockSetRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 76 · function

```
STDMETHODIMP FWmfMediaSampler::OnClockSetRate(MFTIME SystemTime,float flRate)
```

AST · строки 76–79

```
78 Возвращает S_OK
```

<a id="sym-474351"></a>

## FWmfMediaSampler::OnClockStart

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 81 · function

```
STDMETHODIMP FWmfMediaSampler::OnClockStart(MFTIME SystemTime,LONGLONG llClockStartOffset)
```

AST · строки 81–86

```
83 Вызывает ClockEvent.Broadcast(EWmfMediaSamplerClockEvent::Started)
85 Возвращает S_OK
```

<a id="sym-474352"></a>

## FWmfMediaSampler::OnClockStop

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 88 · function

```
STDMETHODIMP FWmfMediaSampler::OnClockStop(MFTIME SystemTime)
```

AST · строки 88–93

```
90 Вызывает ClockEvent.Broadcast(EWmfMediaSamplerClockEvent::Stopped)
92 Возвращает S_OK
```

<a id="sym-474353"></a>

## FWmfMediaSampler::OnProcessSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 95 · function

```
STDMETHODIMP FWmfMediaSampler::OnProcessSample(REFGUID MajorMediaType,DWORD SampleFlags,LONGLONG SampleTime,LONGLONG SampleDuration,const BYTE * SampleBuffer,DWORD SampleSize)
```

AST · строки 95–100

```
97 Вызывает SampleEvent.Broadcast((uint8*)SampleBuffer, (uint32)SampleSize, FTimespan(SampleDuration), FTimespan(SampleTime))
99 Возвращает S_OK
```

<a id="sym-474354"></a>

## FWmfMediaSampler::OnSetPresentationClock

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 102 · function

```
STDMETHODIMP FWmfMediaSampler::OnSetPresentationClock(IMFPresentationClock * Clock)
```

AST · строки 102–105

```
104 Возвращает S_OK
```

<a id="sym-474355"></a>

## FWmfMediaSampler::OnShutdown

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 107 · function

```
STDMETHODIMP FWmfMediaSampler::OnShutdown()
```

AST · строки 107–110

```
109 Возвращает S_OK
```

<a id="sym-474356"></a>

## FWmfMediaSampler::AddRef

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 116 · function

```
ULONG FWmfMediaSampler::AddRef()
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-474357"></a>

## FWmfMediaSampler::QueryInterface

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 126 · function

```
STDMETHODIMP FWmfMediaSampler::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 126–135

```
128 Объявляет — static const QITAB QITab[] = { QITABENT(FWmfMediaSampler, IMFSampleGrabberSinkCallback), { 0 } };
134 Возвращает QISearch(this, QITab, RefID, Object)
```

<a id="sym-474358"></a>

## FWmfMediaSampler::Release

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 141 · function

```
ULONG FWmfMediaSampler::Release()
```

AST · строки 141–151

```
143 Объявляет — int32 CurrentRefCount = FPlatformAtomics::InterlockedDecrement(&RefCount);
145 Если (CurrentRefCount == 0)
147   Операция — delete this
150 Возвращает CurrentRefCount
```

<a id="sym-474359"></a>

## FWmfMediaSampler::~FWmfMediaSampler

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSampler.h, строка 156 · function

```
FWmfMediaSampler::~FWmfMediaSampler()
```

Передаёт управление check с аргументами RefCount == 0. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает check(RefCount == 0)
```

<a id="sym-474360"></a>

## WmfMediaSession::StateToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 28 · function

```
const TCHAR * WmfMediaSession::StateToString(EMediaState State)
```

AST · строки 28–40

```
30 Выбор ветви — switch (State)
32   Ветка EMediaState::Closed
32     Возвращает TEXT("Closed")
33   Ветка EMediaState::Error
33     Возвращает TEXT("Error")
34   Ветка EMediaState::Paused
34     Возвращает TEXT("Paused")
35   Ветка EMediaState::Playing
35     Возвращает TEXT("Playing")
36   Ветка EMediaState::Preparing
36     Возвращает TEXT("Preparing")
37   Ветка EMediaState::Stopped
37     Возвращает TEXT("Stopped")
38   Ветка default
38     Возвращает TEXT("Unknown")
```

<a id="sym-474361"></a>

## FWmfMediaSession::FWmfMediaSession

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 47 · function

```
FWmfMediaSession::FWmfMediaSession()
```

AST · строки 47–69

```
48 Инициализирует — : CanScrub(false) , Capabilities(0) , CurrentDuration(FTimespan::Zero()) , MediaSessionCloseEvent(nullptr) , LastTime(FTimespan::Zero()) , RefCount(0) , bIsRequestedTimeLoop(false) , bIsRequestedTimeSeek(false) , LastSetRate(-1.0f) , SessionRate(0.0f) , SessionState(EMediaState::Closed) , ShouldLoop(false) , Status(EMediaStatus::None) , bShuttingDown(false) , bIsWaitingForEnd(false) , bSeekActive(false) , NumSeeksInWorkQueue(0)
66 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Created", this)
67 Записывает в MediaSessionCloseEvent значение FPlatformProcess::GetSynchEventFromPool()
68 Вызывает check(MediaSessionCloseEvent != nullptr)
```

<a id="sym-474362"></a>

## FWmfMediaSession::~FWmfMediaSession

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 72 · function

```
FWmfMediaSession::~FWmfMediaSession()
```

AST · строки 72–81

```
74 Вызывает check(RefCount == 0)
75 Вызывает Shutdown()
77 Вызывает FPlatformProcess::ReturnSynchEventToPool(MediaSessionCloseEvent)
78 Записывает в MediaSessionCloseEvent значение nullptr
80 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Destroyed", this)
```

<a id="sym-474363"></a>

## FWmfMediaSession::GetEvents

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 87 · function

```
void FWmfMediaSession::GetEvents(TArray<EMediaEvent> & OutEvents)
```

AST · строки 87–137

```
90 Если (bIsWaitingForEnd)
101   Ветка препроцессора — #if 0
103     Объявляет — TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> TracksPinned = Tracks.Pin();
104     Если (TracksPinned.IsValid())
106       Объявляет — FMediaTimeStamp TimeStamp;
107       Объявляет — bool bHaveSamples = TracksPinned->PeekVideoSampleTime(TimeStamp);
108       Если (bHaveSamples == false)
110         Записывает в bIsWaitingForEnd значение false
111         Вызывает TracksPinned->SetSessionState(GetState())
114     Иначе
116       Записывает в bIsWaitingForEnd значение false
120     Если (bIsWaitingForEnd == false)
122       Вызывает DeferredEvents.Enqueue(EMediaEvent::PlaybackEndReached)
124     Ветка препроцессора — #else
125       Записывает в bIsWaitingForEnd значение false
126       Вызывает DeferredEvents.Enqueue(EMediaEvent::PlaybackEndReached)
131 Объявляет — EMediaEvent Event;
133 Цикл с условием — while (DeferredEvents.Dequeue(Event))
135   Вызывает OutEvents.Add(Event)
```

<a id="sym-474364"></a>

## FWmfMediaSession::SetTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 140 · function

```
void FWmfMediaSession::SetTracks(TSharedPtr<FWmfMediaTracks,ESPMode::ThreadSafe> InTracks)
```

Выполняет присваивание Tracks из InTracks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в Tracks значение InTracks
```

<a id="sym-474365"></a>

## FWmfMediaSession::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 146 · function

```
bool FWmfMediaSession::Initialize(bool LowLatency)
```

AST · строки 146–204

```
148 Вызывает Shutdown()
150 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Initializing (LowLatency: %d)", this, LowLatency)
153 Объявляет — TComPtr<IMFAttributes> Attributes;
155 Объявляет — HRESULT Result = ::MFCreateAttributes(&Attributes, 2);
157 Если (FAILED(Result))
159   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to create media session attributes: %ls", this, *WmfMedia::ResultToString(Result))
160   Возвращает false
164 Если (LowLatency)
166   Если (FPlatformMisc::VerifyWindowsVersion(6, 2))
168     Объявляет — HRESULT Result = Attributes->SetUINT32(MF_LOW_LATENCY, TRUE);
170     Если (FAILED(Result))
172       Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to set low latency session attribute: %ls", this, *WmfMedia::ResultToString(Result))
175   Иначе
177     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Low latency media processing requires Windows 8 or newer", this)
181 Объявляет — FScopeLock Lock(&CriticalSection);
184 Объявляет — HRESULT Result = ::MFCreateMediaSession(Attributes, &MediaSession);
186 Если (FAILED(Result))
188   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to create media session: %ls", this, *WmfMedia::ResultToString(Result))
189   Возвращает false
193 Записывает в Result значение MediaSession->BeginGetEvent(this, NULL)
195 Если (FAILED(Result))
197   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to start media session event processing: %ls", this, *WmfMedia::ResultToString(Result))
198   Возвращает false
201 Записывает в SessionState значение EMediaState::Preparing
203 Возвращает true
```

<a id="sym-474366"></a>

## FWmfMediaSession::EnqueueWorkItem

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 207 · function

```
void FWmfMediaSession::EnqueueWorkItem(FWorkItem && WorkItem)
```

AST · строки 207–226

```
209 Объявляет — FScopeLock Lock(&CriticalSection);
212 Если (CurrentWorkItem.IsValid())
215   Вызывает WorkItemQueue.Push(MoveTemp(WorkItem))
217 Иначе
220   Выбор ветви — switch (WorkItem.WorkLoad(nullptr, MEUnknown, S_OK, WorkItem.State.Get()))
222     Ветка EWorkItemResult::Done
222       Выходит из ближайшего цикла или switch — break;
223     Ветка EWorkItemResult::RetryLater
223       Записывает в CurrentWorkItem значение WorkItem
223       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-474367"></a>

## FWmfMediaSession::JamWorkItem

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 229 · function

```
void FWmfMediaSession::JamWorkItem(FWorkItem && WorkItem)
```

AST · строки 229–248

```
231 Объявляет — FScopeLock Lock(&CriticalSection);
234 Если (CurrentWorkItem.IsValid())
237   Вызывает WorkItemQueue.Insert(MoveTemp(WorkItem), 0)
239 Иначе
242   Выбор ветви — switch (WorkItem.WorkLoad(nullptr, MEUnknown, S_OK, WorkItem.State.Get()))
244     Ветка EWorkItemResult::Done
244       Выходит из ближайшего цикла или switch — break;
245     Ветка EWorkItemResult::RetryLater
245       Записывает в CurrentWorkItem значение WorkItem
245       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-474368"></a>

## FWmfMediaSession::ExecuteNextWorkItems

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 251 · function

```
void FWmfMediaSession::ExecuteNextWorkItems(TComPtr<IMFMediaEvent> MediaEvent,MediaEventType EventType,HRESULT EventStatus)
```

AST · строки 251–275

```
253 Объявляет — FScopeLock Lock(&CriticalSection);
255 Тело цикла — do
257   Если (!CurrentWorkItem.IsValid())
259     Если (WorkItemQueue.IsEmpty())
261       Выходит из ближайшего цикла или switch — break;
264     Записывает в CurrentWorkItem значение WorkItemQueue[0]
265     Вызывает WorkItemQueue.RemoveAt(0)
268   Выбор ветви — switch (CurrentWorkItem.WorkLoad(MediaEvent, EventType, EventStatus, CurrentWorkItem.State.Get()))
270     Ветка EWorkItemResult::Done
270       Вызывает CurrentWorkItem.Reset()
270       Выходит из ближайшего цикла или switch — break;
271     Ветка EWorkItemResult::RetryLater
271       Выходит из ближайшего цикла или switch — break;
255 Условие продолжения — (!CurrentWorkItem.IsValid())
```

<a id="sym-474369"></a>

## FWmfMediaSession::ResetWorkItemQueue

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 278 · function

```
void FWmfMediaSession::ResetWorkItemQueue()
```

AST · строки 278–283

```
280 Вызывает WorkItemQueue.Empty()
281 Вызывает CurrentWorkItem.Reset()
282 Записывает в NumSeeksInWorkQueue значение 0
```

<a id="sym-474370"></a>

## FWmfMediaSession::SetTopology

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 286 · function

```
bool FWmfMediaSession::SetTopology(const TComPtr<IMFTopology> & InTopology,FTimespan InDuration)
```

AST · строки 286–343

```
288 Если (MediaSession == nullptr)
290   Возвращает false
293 Вызывает EnqueueWorkItem(FWorkItem([this, InTopology, InDuration](TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState) -> EWorkItemResult { UE_LOGF(LogWmfMedia, Verbose, "Session: %p: Setting new partial topology %p (duration = %ls)", this, InTopology.Get(), *InDuration.ToString()); EWorkItemResult Res = EWorkItemResult::Done; if (SessionState == EMediaState::Preparing) { // media source resolved if (InTopology != nullptr) { // at least one track selected HRESULT Result = MediaSession->SetTopology(MFSESSION_SETTOPOLOGY_IMMEDIATE, InTopology); if (FAILED(Result)) { UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to set partial topology %p: %ls", this, InTopology.Get(), *WmfMedia::ResultToString(Result)); SessionState = EMediaState::Error; DeferredEvents.Enqueue(EMediaEvent::MediaOpenFailed); } else { // do nothing (Preparing state will exit in MESessionTopologyStatus event) Res = EWorkItemResult::Done; } } else { // no tracks selected UpdateCharacteristics(); SessionState = EMediaState::Stopped; DeferredEvents.Enqueue(EMediaEvent::MediaOpened); } } else { // topology changed during playback, i.e. track switching Res = CommitTopology(InTopology, static_cast<FTopologyWorkItemState*>(BaseState), EventType); } if (Res != EWorkItemResult::RetryLater) { CurrentDuration = InDuration; } return Res; }, MakeShared<FTopologyWorkItemState>()))
342 Возвращает true
```

<a id="sym-474371"></a>

## FWmfMediaSession::SetTopology::__anon6e32a8790102

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 294 · function

```
EWorkItemResult FWmfMediaSession::SetTopology::__anon6e32a8790102(TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState)
```

Лямбда AST · строки 294–340

```
293 Захват лямбды — [this, InTopology, InDuration]
295 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session: %p: Setting new partial topology %p (duration = %ls)", this, InTopology.Get(), *InDuration.ToString())
297 Объявляет — EWorkItemResult Res = EWorkItemResult::Done;
299 Если (SessionState == EMediaState::Preparing)
302   Если (InTopology != nullptr)
305     Объявляет — HRESULT Result = MediaSession->SetTopology(MFSESSION_SETTOPOLOGY_IMMEDIATE, InTopology);
307     Если (FAILED(Result))
309       Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to set partial topology %p: %ls", this, InTopology.Get(), *WmfMedia::ResultToString(Result))
311       Записывает в SessionState значение EMediaState::Error
312       Вызывает DeferredEvents.Enqueue(EMediaEvent::MediaOpenFailed)
314     Иначе
317       Записывает в Res значение EWorkItemResult::Done
320   Иначе
323     Вызывает UpdateCharacteristics()
324     Записывает в SessionState значение EMediaState::Stopped
325     Вызывает DeferredEvents.Enqueue(EMediaEvent::MediaOpened)
328 Иначе
331   Записывает в Res значение CommitTopology(InTopology, static_cast<FTopologyWorkItemState*>(BaseState), EventType)
334 Если (Res != EWorkItemResult::RetryLater)
336   Записывает в CurrentDuration значение InDuration
339 Возвращает Res
```

<a id="sym-474372"></a>

## FWmfMediaSession::Shutdown

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 346 · function

```
void FWmfMediaSession::Shutdown()
```

AST · строки 346–408

```
348 Если (MediaSession == NULL)
350   Завершает вызов без значения
353 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session: %p: Shutting down", this)
357 Объявляет — FScopeLock Lock(&CriticalSection);
358 Вызывает ResetWorkItemQueue()
359 Записывает в bShuttingDown значение true
363 Если (SessionState != EMediaState::Error)
368   Объявляет — HRESULT hr = MediaSession->Close();
369   Если (hr == S_OK)
372     Вызывает MediaSessionCloseEvent->Wait()
374     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session: %p: Close", this)
376   Иначе
378     Вызывает UE_LOGF(LogWmfMedia, Warning, "Session: %p: Unable to close", this)
382 Объявляет — FScopeLock Lock(&CriticalSection);
384 Вызывает MediaSession->Shutdown()
385 Вызывает MediaSession.Reset()
387 Вызывает CurrentTopology.Reset()
388 Вызывает PresentationClock.Reset()
389 Вызывает RateControl.Reset()
390 Вызывает RateSupport.Reset()
392 Записывает в CanScrub значение false
393 Записывает в Capabilities значение 0
394 Записывает в CurrentDuration значение FTimespan::Zero()
395 Записывает в LastSetRate значение -1.0f
396 Записывает в SessionRate значение 0.0f
397 Записывает в UnpausedSessionRate значение 0.0f
398 Записывает в SessionState значение EMediaState::Closed
399 Записывает в LastTime значение FTimespan::Zero()
400 Вызывает RequestedRate.Reset()
401 Записывает в Status значение EMediaStatus::None
402 Вызывает ThinnedRates.Empty()
403 Вызывает UnthinnedRates.Empty()
405 Записывает в bSeekActive значение false
407 Записывает в bShuttingDown значение false
```

<a id="sym-474373"></a>

## FWmfMediaSession::CanControl

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 414 · function

```
bool FWmfMediaSession::CanControl(EMediaControl Control) const
```

AST · строки 414–444

```
416 Если (MediaSession == NULL)
418   Возвращает false
421 Объявляет — FScopeLock Lock(&CriticalSection);
423 Если (Control == EMediaControl::Pause)
425   Возвращает ((SessionState == EMediaState::Playing) && (((Capabilities & MFSESSIONCAP_PAUSE) != 0) || UnthinnedRates.Contains(0.0f)))
428 Если (Control == EMediaControl::Resume)
430   Возвращает ((SessionState != EMediaState::Playing) && UnthinnedRates.Contains(1.0f))
433 Если (Control == EMediaControl::Scrub)
435   Возвращает CanScrub
438 Если (Control == EMediaControl::Seek)
440   Возвращает (((Capabilities & MFSESSIONCAP_SEEK) != 0) && (CurrentDuration > FTimespan::Zero()))
443 Возвращает false
```

<a id="sym-474374"></a>

## FWmfMediaSession::GetDuration

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 447 · function

```
FTimespan FWmfMediaSession::GetDuration() const
```

AST · строки 447–451

```
449 Объявляет — FScopeLock Lock(&CriticalSection);
450 Возвращает CurrentDuration
```

<a id="sym-474375"></a>

## FWmfMediaSession::GetRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 454 · function

```
float FWmfMediaSession::GetRate() const
```

AST · строки 454–458

```
456 Объявляет — FScopeLock Lock(&CriticalSection);
457 Возвращает (SessionState == EMediaState::Playing) ? SessionRate : 0.0f
```

<a id="sym-474376"></a>

## FWmfMediaSession::GetState

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 461 · function

```
EMediaState FWmfMediaSession::GetState() const
```

AST · строки 461–476

```
463 Объявляет — FScopeLock Lock(&CriticalSection);
464 Если ((SessionState == EMediaState::Playing) && (SessionRate == 0.0f))
466   Возвращает EMediaState::Paused
470 Если (bIsWaitingForEnd)
472   Возвращает EMediaState::Playing
475 Возвращает SessionState
```

<a id="sym-474377"></a>

## FWmfMediaSession::GetStatus

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 479 · function

```
EMediaStatus FWmfMediaSession::GetStatus() const
```

AST · строки 479–483

```
481 Объявляет — FScopeLock Lock(&CriticalSection);
482 Возвращает Status
```

<a id="sym-474378"></a>

## FWmfMediaSession::GetSupportedRates

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 486 · function

```
TRangeSet<float> FWmfMediaSession::GetSupportedRates(EMediaRateThinning Thinning) const
```

AST · строки 486–490

```
488 Объявляет — FScopeLock Lock(&CriticalSection);
489 Возвращает (Thinning == EMediaRateThinning::Thinned) ? ThinnedRates : UnthinnedRates
```

<a id="sym-474379"></a>

## FWmfMediaSession::GetTime

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 493 · function

```
FTimespan FWmfMediaSession::GetTime() const
```

AST · строки 493–528

```
499 Объявляет — FScopeLock Lock(&CriticalSection);
501 Если (bShuttingDown)
504   Возвращает FTimespan::Zero()
507 Объявляет — MFCLOCK_STATE ClockState;
509 Если (!PresentationClock.IsValid() || FAILED(PresentationClock->GetState(0, &ClockState)) || (ClockState == MFCLOCK_STATE_INVALID))
511   Возвращает FTimespan::Zero()
514 Если (ClockState == MFCLOCK_STATE_STOPPED)
516   Возвращает LastTime
519 Объявляет — MFTIME ClockTime;
520 Объявляет — MFTIME SystemTime;
522 Если (FAILED(PresentationClock->GetCorrelatedTime(0, &ClockTime, &SystemTime)))
524   Возвращает FTimespan::Zero()
527 Возвращает FTimespan(ClockTime)
```

<a id="sym-474380"></a>

## FWmfMediaSession::IsLooping

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 531 · function

```
bool FWmfMediaSession::IsLooping() const
```

AST · строки 531–535

```
533 Объявляет — FScopeLock Lock(&CriticalSection);
534 Возвращает ShouldLoop
```

<a id="sym-474381"></a>

## FWmfMediaSession::Seek

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 538 · function

```
bool FWmfMediaSession::Seek(const FTimespan & Time,const FMediaSeekParams & InAdditionalParams)
```

AST · строки 538–599

```
540 Если (MediaSession == nullptr)
542   Возвращает false
545 Вызывает check(InAdditionalParams.NewSequenceIndex.IsSet())
546 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Seeking to %ls with sequence index %d", this, *Time.ToString(), InAdditionalParams.NewSequenceIndex.GetValue())
549 Если (!CanControl(EMediaControl::Seek))
551   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Media source doesn't support seeking", this)
552   Возвращает false
555 Если ((Time < FTimespan::Zero()) || (Time > CurrentDuration))
557   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Invalid seek time %ls (media duration is %ls)", this, *Time.ToString(), *CurrentDuration.ToString())
558   Возвращает false
561 Объявляет — FScopeLock Lock(&CriticalSection);
563 Если ((SessionState == EMediaState::Closed) || (SessionState == EMediaState::Error))
565   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Cannot seek while closed or in error state", this)
566   Возвращает false
569 Операция — ++NumSeeksInWorkQueue
570 Записывает в NextSequenceIndex значение InAdditionalParams.NewSequenceIndex
571 Вызывает EnqueueWorkItem(FWorkItem([this, Time](TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState) -> EWorkItemResult { auto State = static_cast<FTimeWorkItemState*>(BaseState); /* * We do not redo or cancel this due to a MESessionEnded being received, as triggering a "start" during this phase will * indeed start the session and interrupt the end of session events (including keeping requests alive etc.) */ if (State->State == FTimeWorkItemState::EState::WaitDone) { return (EventType == MESessionStarted) ? EWorkItemResult::Done : EWorkItemResult::RetryLater; } check(NumSeeksInWorkQueue > 0); if (--NumSeeksInWorkQueue == 0) { if (CommitTime(Time, true)) { State->State = FTimeWorkItemState::EState::WaitDone; return EWorkItemResult::RetryLater; } } return EWorkItemResult::Done; }, MakeShared<FTimeWorkItemState, ESPMode::ThreadSafe>()))
598 Возвращает true
```

<a id="sym-474382"></a>

## FWmfMediaSession::Seek::__anon6e32a8790202

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 572 · function

```
EWorkItemResult FWmfMediaSession::Seek::__anon6e32a8790202(TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState)
```

Лямбда AST · строки 572–596

```
571 Захват лямбды — [this, Time]
573 Объявляет — auto State = static_cast<FTimeWorkItemState*>(BaseState);
580 Если (State->State == FTimeWorkItemState::EState::WaitDone)
582   Возвращает (EventType == MESessionStarted) ? EWorkItemResult::Done : EWorkItemResult::RetryLater
585 Вызывает check(NumSeeksInWorkQueue > 0)
586 Если (--NumSeeksInWorkQueue == 0)
588   Если (CommitTime(Time, true))
590     Записывает в State->State значение FTimeWorkItemState::EState::WaitDone
591     Возвращает EWorkItemResult::RetryLater
595 Возвращает EWorkItemResult::Done
```

<a id="sym-474383"></a>

## FWmfMediaSession::SetLooping

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 602 · function

```
bool FWmfMediaSession::SetLooping(bool Looping)
```

AST · строки 602–607

```
604 Объявляет — FScopeLock Lock(&CriticalSection);
605 Записывает в ShouldLoop значение Looping
606 Возвращает true
```

<a id="sym-474384"></a>

## FWmfMediaSession::SetRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 610 · function

```
bool FWmfMediaSession::SetRate(float Rate)
```

AST · строки 610–641

```
612 Если (MediaSession == NULL)
614   Возвращает false
617 Объявляет — FScopeLock Lock(&CriticalSection);
620 Если (!ThinnedRates.Contains(Rate) && !UnthinnedRates.Contains(Rate))
622   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: The rate %f is not supported", this, Rate)
623   Возвращает false
626 Если (LastSetRate == Rate)
628   Возвращает true
631 Записывает в LastSetRate значение Rate
633 Вызывает EnqueueWorkItem(FWorkItem([this, Rate](TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState) -> EWorkItemResult { UE_LOGF(LogWmfMedia, Verbose, "Session %p: Setting rate to %f", this, Rate); return CommitRate(Rate, static_cast<FRateWorkItemState*>(BaseState), EventType); }, MakeShared<FRateWorkItemState>()))
640 Возвращает true
```

<a id="sym-474385"></a>

## FWmfMediaSession::SetRate::__anon6e32a8790302

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 634 · function

```
EWorkItemResult FWmfMediaSession::SetRate::__anon6e32a8790302(TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState)
```

Лямбда AST · строки 634–638

```
633 Захват лямбды — [this, Rate]
635 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Setting rate to %f", this, Rate)
637 Возвращает CommitRate(Rate, static_cast<FRateWorkItemState*>(BaseState), EventType)
```

<a id="sym-474386"></a>

## STDMETHODIMP_

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 647 · function

```
STDMETHODIMP_(ULONG)
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 647–650

```
649 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-474387"></a>

## FWmfMediaSession::GetParameters

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 653 · function

```
STDMETHODIMP FWmfMediaSession::GetParameters(unsigned long *,unsigned long *)
```

AST · строки 653–656

```
655 Возвращает E_NOTIMPL
```

<a id="sym-474388"></a>

## FWmfMediaSession::Invoke

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 659 · function

```
STDMETHODIMP FWmfMediaSession::Invoke(IMFAsyncResult * AsyncResult)
```

AST · строки 659–824

```
661 Объявляет — FScopeLock Lock(&CriticalSection);
663 Если (MediaSession == nullptr)
665   Возвращает S_OK
669 Объявляет — TComPtr<IMFMediaEvent> Event;
671 Объявляет — const HRESULT Result = MediaSession->EndGetEvent(AsyncResult, &Event);
673 Если (FAILED(Result))
675   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to get event: %ls", this, *WmfMedia::ResultToString(Result))
676   Возвращает S_OK
680 Объявляет — MediaEventType EventType = MEUnknown;
682 Объявляет — const HRESULT Result = Event->GetType(&EventType);
684 Если (FAILED(Result))
686   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to get session event type: %ls", this, *WmfMedia::ResultToString(Result))
687   Возвращает S_OK
691 Объявляет — HRESULT EventStatus = S_FALSE;
693 Объявляет — const HRESULT Result = Event->GetStatus(&EventStatus);
695 Если (FAILED(Result))
697   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to get event status: %ls", this, *WmfMedia::ResultToString(Result))
701 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Event [%ls]: %ls", this, *WmfMedia::MediaEventToString(EventType), *WmfMedia::ResultToString(EventStatus))
704 Выбор ветви — switch (EventType)
706   Ветка MEBufferingStarted
707     Обновляет Status операцией |= с EMediaStatus::Buffering
708     Вызывает DeferredEvents.Enqueue(EMediaEvent::MediaBuffering)
709     Выходит из ближайшего цикла или switch — break;
711   Ветка MEBufferingStopped
712     Обновляет Status операцией &= с ~EMediaStatus::Buffering
713     Вызывает DeferredEvents.Enqueue(EMediaEvent::MediaBufferingComplete)
714     Выходит из ближайшего цикла или switch — break;
716   Ветка MEError
717     Вызывает HandleError(EventStatus)
718     Выходит из ближайшего цикла или switch — break;
720   Ветка MEReconnectEnd
721     Обновляет Status операцией &= с ~EMediaStatus::Connecting
722     Выходит из ближайшего цикла или switch — break;
724   Ветка MEReconnectStart
725     Обновляет Status операцией |= с EMediaStatus::Connecting
726     Вызывает DeferredEvents.Enqueue(EMediaEvent::MediaConnecting)
727     Выходит из ближайшего цикла или switch — break;
729   Ветка MESessionCapabilitiesChanged
730     Записывает в Capabilities значение ::MFGetAttributeUINT32(Event, MF_EVENT_SESSIONCAPS, Capabilities)
731     Вызывает ExecuteNextWorkItems(Event, EventType, EventStatus)
732     Выходит из ближайшего цикла или switch — break;
734   Ветка MESessionClosed
735     Вызывает MediaSessionCloseEvent->Trigger()
736     Записывает в Capabilities значение 0
737     Записывает в LastTime значение FTimespan::Zero()
738     Вызывает ResetWorkItemQueue()
739     Выходит из ближайшего цикла или switch — break;
741   Ветка MEEndOfPresentation
742     Вызывает HandlePresentationEnded()
743     Вызывает ExecuteNextWorkItems(Event, EventType, EventStatus)
744     Выходит из ближайшего цикла или switch — break;
746   Ветка MESessionEnded
747     Вызывает HandleSessionEnded()
748     Вызывает ExecuteNextWorkItems(Event, EventType, EventStatus)
749     Выходит из ближайшего цикла или switch — break;
751   Ветка MESessionPaused
752     Вызывает HandleSessionPaused(EventStatus)
753     Вызывает ExecuteNextWorkItems(Event, EventType, EventStatus)
754     Выходит из ближайшего цикла или switch — break;
756   Ветка MESessionRateChanged
757     Вызывает HandleSessionRateChanged(EventStatus, *Event)
758     Вызывает ExecuteNextWorkItems(Event, EventType, EventStatus)
759     Выходит из ближайшего цикла или switch — break;
761   Ветка MESessionScrubSampleComplete
762     Вызывает ExecuteNextWorkItems(Event, EventType, EventStatus)
763     Выходит из ближайшего цикла или switch — break;
765   Ветка MESessionStarted
766     Вызывает HandleSessionStarted(EventStatus)
767     Вызывает ExecuteNextWorkItems(Event, EventType, EventStatus)
768     Выходит из ближайшего цикла или switch — break;
770   Ветка MESessionStopped
771     Вызывает HandleSessionStopped(EventStatus)
772     Вызывает ExecuteNextWorkItems(Event, EventType, EventStatus)
773     Выходит из ближайшего цикла или switch — break;
775   Ветка MESessionTopologySet
776     Вызывает HandleSessionTopologySet(EventStatus, *Event)
777     Вызывает ExecuteNextWorkItems(Event, EventType, EventStatus)
778     Выходит из ближайшего цикла или switch — break;
780   Ветка MESessionTopologyStatus
781     Вызывает HandleSessionTopologyStatus(EventStatus, *Event)
782     Вызывает ExecuteNextWorkItems(Event, EventType, EventStatus)
783     Выходит из ближайшего цикла или switch — break;
785   Ветка default
786     Выходит из ближайшего цикла или switch — break;
790 Если ((EventType != MESessionClosed) && (SessionState != EMediaState::Error) && (MediaSession != NULL))
792   Объявляет — const HRESULT Result = MediaSession->BeginGetEvent(this, NULL);
794   Если (FAILED(Result))
796     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to request next session event; aborting playback: %ls", this, *WmfMedia::ResultToString(Result))
798     Записывает в Capabilities значение 0
799     Записывает в SessionState значение EMediaState::Error
804 Объявляет — TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> TracksPinned = Tracks.Pin();
805 Если (TracksPinned.IsValid())
807   Вызывает TracksPinned->SetSessionState(GetState())
810 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "Session %p: CurrentState: %ls, CurrentRate: %f, CurrentTime: %ls, SessionState: %ls, SessionRate: %f", this, WmfMediaSession::StateToString(GetState()), GetRate(), *GetTime().ToString(), WmfMediaSession::StateToString(SessionState), SessionRate )
819 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "Session %p: WaitingForEnd:%d", this, bIsWaitingForEnd)
823 Возвращает S_OK
```

<a id="sym-474389"></a>

## FWmfMediaSession::QueryInterface

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 832 · function

```
STDMETHODIMP FWmfMediaSession::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 832–841

```
834 Объявляет — static const QITAB QITab[] = { QITABENT(FWmfMediaSession, IMFAsyncCallback), { 0 } };
840 Возвращает QISearch(this, QITab, RefID, Object)
```

<a id="sym-474390"></a>

## STDMETHODIMP_

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 848 · function

```
STDMETHODIMP_(ULONG)
```

Границы Ctags · строки 848–858

```
850 Объявляет — int32 CurrentRefCount = FPlatformAtomics::InterlockedDecrement(&RefCount);
852 Если (CurrentRefCount == 0)
854   Операция — delete this
857 Возвращает CurrentRefCount
```

<a id="sym-474391"></a>

## FWmfMediaSession::CommitRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 864 · function

```
FWmfMediaSession::EWorkItemResult FWmfMediaSession::CommitRate(float Rate,FRateWorkItemState * State,MediaEventType EventType)
```

AST · строки 864–1272

```
866 Вызывает check(MediaSession != nullptr)
868 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "Session %p: Committing rate %f [S=%d]", this, Rate, int(State->State))
871 Если (EventType == MESessionEnded && State->State != FRateWorkItemState::EState::Begin)
874   Записывает в State->State значение FRateWorkItemState::EState::Begin
877 Если (RateControl == nullptr)
886   Если (State->State == FRateWorkItemState::EState::Begin)
888     Если (Rate == 0.0f)
890       Если (SessionState == EMediaState::Playing)
892         Объявляет — const HRESULT Result = MediaSession->Pause();
894         Если (FAILED(Result))
896           Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to pause session: %ls", this, *WmfMedia::ResultToString(Result))
897           Возвращает EWorkItemResult::Done
900         Записывает в State->State значение FRateWorkItemState::EState::WaitForPause
901         Возвращает EWorkItemResult::RetryLater
904     Иначе
906       Если (SessionState != EMediaState::Playing)
908         Объявляет — PROPVARIANT StartPosition;
909         Вызывает PropVariantInit(&StartPosition)
911         Объявляет — const HRESULT Result = MediaSession->Start(NULL, &StartPosition);
913         Если (FAILED(Result))
915           Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to start session: %ls", this, *WmfMedia::ResultToString(Result))
916           Возвращает EWorkItemResult::Done
919         Записывает в State->State значение FRateWorkItemState::EState::WaitForStart
920         Возвращает EWorkItemResult::RetryLater
924   Иначе
924     Если (State->State == FRateWorkItemState::EState::WaitForPause)
926       Если (EventType != MESessionPaused)
928         Возвращает EWorkItemResult::RetryLater
931     Иначе
933       Вызывает check(State->State == FRateWorkItemState::EState::WaitForStart)
935       Если (EventType != MESessionStarted)
937         Возвращает EWorkItemResult::RetryLater
941   Возвращает EWorkItemResult::Done
951 Если (State->State == FRateWorkItemState::EState::Begin)
953   Записывает в State->State значение FRateWorkItemState::EState::Ready
954   Записывает в State->LastTime значение WmfMediaSession::RequestedTimeCurrent
956   Если (Rate != 0.0f && ((UnpausedSessionRate * Rate) < 0.0f))
965     Если (SessionState != EMediaState::Stopped)
970       Объявляет — TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> TracksPinned = Tracks.Pin();
971       Если (TracksPinned.IsValid())
974         Если (TracksPinned->ExecuteOnceMediaStreamSinkHasNoPendingRequests([this]() { // If we have pending sample requests, this will be executed by the sink once it detects all of them being done. // All we do is to pump our workitem queue once more to ensure that - no matter what internal async wakeups we get we at least get this one to continue! FScopeLock Lock(&CriticalSection); ExecuteNextWorkItems(nullptr, MEUnknown, S_OK); }))
983           Записывает в State->State значение FRateWorkItemState::EState::Begin
984           Возвращает EWorkItemResult::RetryLater
989       Объявляет — LONGLONG ClockTime;
990       Объявляет — MFTIME SystemTime;
991       Если (PresentationClock->GetCorrelatedTime(0, &ClockTime, &SystemTime) == S_OK)
993         Записывает в State->LastTime значение FTimespan(ClockTime)
997       Объявляет — const HRESULT Result = MediaSession->Stop();
998       Если (FAILED(Result))
1000         Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to stop for rate change: %ls", this, *WmfMedia::ResultToString(Result))
1001         Возвращает EWorkItemResult::Done
1005       Записывает в State->State значение FRateWorkItemState::EState::WaitForStopThenSetAndRestart
1006       Возвращает EWorkItemResult::RetryLater
1011   Иначе
1013     Если (Rate != 0.0f)
1015       Если (SessionState != EMediaState::Playing)
1022         Если (SessionState != EMediaState::Stopped)
1028           Если (CanScrub)
1035             Если (UnpausedSessionRate >= 0.0f)
1038               Объявляет — const HRESULT Result = MediaSession->Pause();
1039               Если (FAILED(Result))
1041                 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to pause for rate change: %ls", this, *WmfMedia::ResultToString(Result))
1042                 Возвращает EWorkItemResult::Done
1046               Записывает в State->State значение FRateWorkItemState::EState::WaitForPauseThenSetAndRestart
1048             Иначе
1053               Объявляет — LONGLONG ClockTime;
1054               Объявляет — MFTIME SystemTime;
1055               Если (PresentationClock->GetCorrelatedTime(0, &ClockTime, &SystemTime) == S_OK)
1057                 Записывает в State->LastTime значение FTimespan(ClockTime)
1061               Объявляет — const HRESULT Result = MediaSession->Stop();
1062               Если (FAILED(Result))
1064                 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to stop for rate change: %ls", this, *WmfMedia::ResultToString(Result))
1065                 Возвращает EWorkItemResult::Done
1069               Записывает в State->State значение FRateWorkItemState::EState::WaitForStopThenSetAndRestart
1072           Иначе
1077             Объявляет — PROPVARIANT StartPosition;
1078             Вызывает PropVariantInit(&StartPosition)
1080             Объявляет — const HRESULT Result = MediaSession->Start(NULL, &StartPosition);
1082             Если (FAILED(Result))
1084               Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to start session: %ls", this, *WmfMedia::ResultToString(Result))
1085               Возвращает EWorkItemResult::Done
1088             Записывает в State->State значение FRateWorkItemState::EState::WaitForStart
1091           Возвращает EWorkItemResult::RetryLater
1095         Записывает в State->State значение FRateWorkItemState::EState::ReadyNeedsRestart
1098     Иначе
1100       Если (SessionState == EMediaState::Playing)
1106         Если (CanScrub)
1113           Объявляет — TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> TracksPinned = Tracks.Pin();
1114           Если (TracksPinned.IsValid())
1117             Если (TracksPinned->ExecuteOnceMediaStreamSinkHasNoPendingRequests([this]() { // If we have pending sample requests, this will be executed by the sink once it detects all of them being done. // All we do is to pump our workitem queue once more to ensure that - no matter what internal async wakeups we get we at least get this one to continue! FScopeLock Lock(&CriticalSection); ExecuteNextWorkItems(nullptr, MEUnknown, S_OK); }))
1126               Записывает в State->State значение FRateWorkItemState::EState::Begin
1127               Возвращает EWorkItemResult::RetryLater
1133         Если (UnpausedSessionRate >= 0.0f || !CanScrub)
1136           Объявляет — const HRESULT Result = MediaSession->Pause();
1137           Если (FAILED(Result))
1139             Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to pause for rate change: %ls", this, *WmfMedia::ResultToString(Result))
1140             Возвращает EWorkItemResult::Done
1144           Записывает в State->State значение CanScrub ? FRateWorkItemState::EState::WaitForPauseThenSetAndRestart : FRateWorkItemState::EState::WaitForPause
1146         Иначе
1151           Объявляет — LONGLONG ClockTime;
1152           Объявляет — MFTIME SystemTime;
1153           Если (PresentationClock->GetCorrelatedTime(0, &ClockTime, &SystemTime) == S_OK)
1155             Записывает в State->LastTime значение FTimespan(ClockTime)
1159           Объявляет — const HRESULT Result = MediaSession->Stop();
1160           Если (FAILED(Result))
1162             Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to stop for rate change: %ls", this, *WmfMedia::ResultToString(Result))
1163             Возвращает EWorkItemResult::Done
1167           Записывает в State->State значение FRateWorkItemState::EState::WaitForStopThenSetAndRestart
1170         Возвращает EWorkItemResult::RetryLater
1177 Иначе
1177   Если (State->State == FRateWorkItemState::EState::WaitForStopThenSetAndRestart)
1180     Если (EventType != MESessionStopped)
1182       Возвращает EWorkItemResult::RetryLater
1184     Записывает в State->State значение FRateWorkItemState::EState::ReadyNeedsRestart
1186   Иначе
1186     Если (State->State == FRateWorkItemState::EState::WaitForPauseThenSetAndRestart)
1189       Если (EventType != MESessionPaused)
1191         Возвращает EWorkItemResult::RetryLater
1193       Записывает в State->State значение FRateWorkItemState::EState::ReadyNeedsRestart
1195     Иначе
1195       Если (State->State == FRateWorkItemState::EState::WaitForPause)
1198         Возвращает (EventType == MESessionPaused) ? EWorkItemResult::Done : EWorkItemResult::RetryLater
1200       Иначе
1200         Если (State->State == FRateWorkItemState::EState::WaitForSetAndRestart)
1203           Если (EventType != MESessionRateChanged)
1205             Возвращает EWorkItemResult::RetryLater
1209           Объявляет — PROPVARIANT StartPosition;
1210           Вызывает PropVariantInit(&StartPosition)
1211           Если (State->LastTime != WmfMediaSession::RequestedTimeCurrent)
1213             Записывает в StartPosition.vt значение VT_I8
1214             Записывает в StartPosition.hVal.QuadPart значение State->LastTime.GetTicks()
1217           Объявляет — const HRESULT Result = MediaSession->Start(NULL, &StartPosition);
1218           Если (FAILED(Result))
1220             Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to start session: %ls", this, *WmfMedia::ResultToString(Result))
1221             Возвращает EWorkItemResult::Done
1225           Записывает в State->State значение FRateWorkItemState::EState::WaitForRestart
1226           Возвращает EWorkItemResult::RetryLater
1228         Иначе
1228           Если (State->State == FRateWorkItemState::EState::WaitForSet)
1231             Если (EventType != MESessionRateChanged)
1233               Возвращает EWorkItemResult::RetryLater
1235             Возвращает EWorkItemResult::Done
1237           Иначе
1237             Если (State->State == FRateWorkItemState::EState::WaitForRestart)
1240               Возвращает (EventType == MESessionStarted) ? EWorkItemResult::Done : EWorkItemResult::RetryLater
1244 Объявляет — EMediaRateThinning Thinning;
1245 Если (UnthinnedRates.Contains(Rate))
1247   Записывает в Thinning значение EMediaRateThinning::Unthinned
1249 Иначе
1249   Если (ThinnedRates.Contains(Rate))
1251     Записывает в Thinning значение EMediaRateThinning::Thinned
1253   Иначе
1255     Возвращает EWorkItemResult::Done
1260 Объявляет — const HRESULT Result = RateControl->SetRate((Thinning == EMediaRateThinning::Thinned) ? TRUE : FALSE, Rate);
1261 Если (FAILED(Result))
1263   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to change rate: %ls", this, *WmfMedia::ResultToString(Result))
1264   Возвращает EWorkItemResult::Done
1269 Записывает в State->State значение (State->State == FRateWorkItemState::EState::ReadyNeedsRestart) ? FRateWorkItemState::EState::WaitForSetAndRestart : FRateWorkItemState::EState::WaitForSet
1271 Возвращает EWorkItemResult::RetryLater
```

<a id="sym-474392"></a>

## FWmfMediaSession::CommitRate::__anon6e32a8790402

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 975 · function

```
FWmfMediaSession::CommitRate::__anon6e32a8790402()
```

Лямбда AST · строки 975–980

```
974 Захват лямбды — [this]
978 Объявляет — FScopeLock Lock(&CriticalSection);
979 Вызывает ExecuteNextWorkItems(nullptr, MEUnknown, S_OK)
```

<a id="sym-474393"></a>

## FWmfMediaSession::CommitRate::__anon6e32a8790502

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1118 · function

```
FWmfMediaSession::CommitRate::__anon6e32a8790502()
```

Лямбда AST · строки 1118–1123

```
1117 Захват лямбды — [this]
1121 Объявляет — FScopeLock Lock(&CriticalSection);
1122 Вызывает ExecuteNextWorkItems(nullptr, MEUnknown, S_OK)
```

<a id="sym-474394"></a>

## FWmfMediaSession::CommitTime

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1275 · function

```
bool FWmfMediaSession::CommitTime(FTimespan Time,bool bIsSeek)
```

AST · строки 1275–1324

```
1277 Вызывает check(MediaSession != NULL)
1279 Объявляет — FTimespan OriginalTime = Time;
1280 Объявляет — const FString TimeString = (Time == WmfMediaSession::RequestedTimeCurrent) ? TEXT("<current>") : *Time.ToString();
1281 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Committing time %ls (Seek=%d)", this, *TimeString, bIsSeek)
1284 Объявляет — PROPVARIANT StartPosition;
1285 Объявляет — const bool bCanSeek = CanControl(EMediaControl::Seek);
1286 Если (!bCanSeek)
1288   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Starting from <current>, because media can't seek", this)
1289   Записывает в Time значение WmfMediaSession::RequestedTimeCurrent
1292 Если (Time == WmfMediaSession::RequestedTimeCurrent)
1294   Записывает в StartPosition.vt значение VT_EMPTY
1296 Иначе
1298   Записывает в StartPosition.vt значение VT_I8
1299   Записывает в StartPosition.hVal.QuadPart значение Time.GetTicks()
1302 Объявляет — HRESULT Result = MediaSession->Start(NULL, &StartPosition);
1304 Если (FAILED(Result))
1306   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to start session: %ls", this, *WmfMedia::ResultToString(Result))
1307   Возвращает false
1311 Если (bCanSeek && bIsSeek)
1313   Объявляет — TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> TracksPinned = Tracks.Pin();
1314   Если (TracksPinned.IsValid())
1316     Вызывает check(NextSequenceIndex.IsSet())
1317     Вызывает TracksPinned->SeekStarted(OriginalTime, NextSequenceIndex.GetValue())
1318     Вызывает NextSequenceIndex.Reset()
1320   Записывает в bSeekActive значение true
1323 Возвращает true
```

<a id="sym-474395"></a>

## FWmfMediaSession::CommitTopology

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1327 · function

```
FWmfMediaSession::EWorkItemResult FWmfMediaSession::CommitTopology(IMFTopology * Topology,FTopologyWorkItemState * State,MediaEventType EventType)
```

AST · строки 1327–1430

```
1329 Вызывает check(MediaSession != NULL)
1331 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Committing topology %p [S=%d]", this, Topology, int(State->State))
1334 Если (EventType == MESessionEnded && State->State != FTopologyWorkItemState::EState::Begin)
1337   Записывает в State->State значение FTopologyWorkItemState::EState::Begin
1340 Если (State->State == FTopologyWorkItemState::EState::Begin)
1343   Если (SessionState != EMediaState::Stopped)
1346     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Stopping session for topology change", this)
1349     Объявляет — HRESULT Result = MediaSession->Stop();
1350     Если (FAILED(Result))
1352       Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to stop for topology change: %ls", this, *WmfMedia::ResultToString(Result))
1353       Возвращает EWorkItemResult::Done
1356     Записывает в State->State значение FTopologyWorkItemState::EState::ReadyNeedsRestart
1359     Возвращает EWorkItemResult::RetryLater
1361   Иначе
1364     Записывает в State->State значение FTopologyWorkItemState::EState::Ready
1367 Иначе
1367   Если (State->State == FTopologyWorkItemState::EState::Ready)
1369     Возвращает (EventType != MESessionTopologySet) ? EWorkItemResult::RetryLater : EWorkItemResult::Done
1371   Иначе
1371     Если (State->State == FTopologyWorkItemState::EState::ReadyNeedsRestart)
1373       Если (EventType != MESessionTopologySet)
1375         Возвращает EWorkItemResult::RetryLater
1379       Объявляет — PROPVARIANT StartPosition;
1380       Вызывает PropVariantInit(&StartPosition)
1381       Объявляет — HRESULT Result = MediaSession->Start(NULL, &StartPosition);
1382       Если (FAILED(Result))
1384         Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to start after topology change: %ls", this, *WmfMedia::ResultToString(Result))
1385         Возвращает EWorkItemResult::Done
1388       Записывает в State->State значение FTopologyWorkItemState::EState::WaitRestart
1389       Возвращает EWorkItemResult::RetryLater
1391     Иначе
1391       Если (State->State == FTopologyWorkItemState::EState::WaitRestart)
1393         Возвращает (EventType != MESessionStarted) ? EWorkItemResult::RetryLater : EWorkItemResult::Done
1400 Объявляет — HRESULT Result = MediaSession->ClearTopologies();
1401 Если (FAILED(Result))
1403   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to clear queued topologies: %ls", this, *WmfMedia::ResultToString(Result))
1404   Возвращает EWorkItemResult::Done
1408 Если (Topology != nullptr)
1410   Записывает в Result значение MediaSession->SetTopology(MFSESSION_SETTOPOLOGY_IMMEDIATE, Topology)
1411   Если (FAILED(Result))
1413     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to set topology %p: %ls", Topology, this, *WmfMedia::ResultToString(Result))
1414     Возвращает EWorkItemResult::Done
1417 Иначе
1419   Записывает в Result значение MediaSession->SetTopology(MFSESSION_SETTOPOLOGY_CLEAR_CURRENT, Topology)
1420   Если (FAILED(Result))
1422     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to set topology %p: %ls", Topology, this, *WmfMedia::ResultToString(Result))
1423     Возвращает EWorkItemResult::Done
1427 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Committed topology %p", this, Topology)
1429 Возвращает EWorkItemResult::RetryLater
```

<a id="sym-474396"></a>

## FWmfMediaSession::UpdateCharacteristics

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1433 · function

```
void FWmfMediaSession::UpdateCharacteristics()
```

AST · строки 1433–1548

```
1436 Вызывает PresentationClock.Reset()
1437 Вызывает RateControl.Reset()
1438 Вызывает RateSupport.Reset()
1440 Вызывает ThinnedRates.Empty()
1441 Вызывает UnthinnedRates.Empty()
1443 Записывает в CanScrub значение false
1445 Если (MediaSession == NULL)
1447   Завершает вызов без значения
1451 Объявляет — TComPtr<IMFClock> Clock;
1453 Объявляет — HRESULT Result = MediaSession->GetClock(&Clock);
1455 Если (FAILED(Result))
1457   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Session clock unavailable: %ls", this, *WmfMedia::ResultToString(Result))
1459 Иначе
1461   Записывает в Result значение Clock->QueryInterface(IID_PPV_ARGS(&PresentationClock))
1463   Если (FAILED(Result))
1465     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Presentation clock unavailable: %ls", this, *WmfMedia::ResultToString(Result))
1467   Иначе
1469     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Presentation clock ready", this)
1474 Записывает в Result значение ::MFGetService(MediaSession, MF_RATE_CONTROL_SERVICE, IID_PPV_ARGS(&RateControl))
1476 Если (FAILED(Result))
1478   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Rate control service unavailable: %ls", this, *WmfMedia::ResultToString(Result))
1480 Иначе
1482   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Rate control ready", this)
1484   Объявляет — float NewRate;
1485   Если (FAILED(RateControl->GetRate(FALSE, &NewRate)))
1487     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to initialize current rate", this)
1488     Записывает в NewRate значение 1.0f
1491   Вызывает SetSessionRate(NewRate)
1494 Записывает в Result значение ::MFGetService(MediaSession, MF_RATE_CONTROL_SERVICE, IID_PPV_ARGS(&RateSupport))
1496 Если (FAILED(Result))
1498   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Rate support service unavailable: %ls", this, *WmfMedia::ResultToString(Result))
1500 Иначе
1502   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Rate support ready", this)
1506 Если (RateSupport.IsValid())
1508   Объявляет — float MaxRate = 0.0f;
1509   Объявляет — float MinRate = 0.0f;
1511   Если (SUCCEEDED(RateSupport->GetSlowestRate(MFRATE_FORWARD, TRUE, &MinRate)) && SUCCEEDED(RateSupport->GetFastestRate(MFRATE_FORWARD, TRUE, &MaxRate)))
1514     Вызывает ThinnedRates.Add(TRange<float>::Inclusive(MinRate, MaxRate))
1517   Если (SUCCEEDED(RateSupport->GetSlowestRate(MFRATE_REVERSE, TRUE, &MinRate)) && SUCCEEDED(RateSupport->GetFastestRate(MFRATE_REVERSE, TRUE, &MaxRate)))
1520     Вызывает ThinnedRates.Add(TRange<float>::Inclusive(MaxRate, MinRate))
1523   Если (SUCCEEDED(RateSupport->GetSlowestRate(MFRATE_FORWARD, FALSE, &MinRate)) && SUCCEEDED(RateSupport->GetFastestRate(MFRATE_FORWARD, FALSE, &MaxRate)))
1526     Вызывает UnthinnedRates.Add(TRange<float>::Inclusive(MinRate, MaxRate))
1529   Если (SUCCEEDED(RateSupport->GetSlowestRate(MFRATE_REVERSE, FALSE, &MinRate)) && SUCCEEDED(RateSupport->GetFastestRate(MFRATE_REVERSE, FALSE, &MaxRate)))
1532     Вызывает UnthinnedRates.Add(TRange<float>::Inclusive(MaxRate, MinRate))
1539   Записывает в CanScrub значение ThinnedRates.Contains(0.0f)
1542   Объявляет — bool SupportsUnthinnedPause = SUCCEEDED(RateSupport->IsRateSupported(FALSE, 0.0f, NULL));
1543   Если (SupportsUnthinnedPause && !ThinnedRates.Contains(0.0f) && !UnthinnedRates.Contains(0.0f))
1545     Вызывает UnthinnedRates.Add(TRange<float>::Inclusive(0.0f, 0.0f))
```

<a id="sym-474397"></a>

## FWmfMediaSession::SetSessionRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1551 · function

```
void FWmfMediaSession::SetSessionRate(float Rate)
```

AST · строки 1551–1561

```
1553 Если (SessionRate != Rate)
1555   Записывает в SessionRate значение Rate
1556   Если (Rate != 0.0f)
1558     Записывает в UnpausedSessionRate значение Rate
```

<a id="sym-474398"></a>

## FWmfMediaSession::Flush

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1564 · function

```
void:: FWmfMediaSession::Flush()
```

Границы Ctags · строки 1564–1568

```
1566 Объявляет — FScopeLock Lock(&CriticalSection);
1567 Вызывает NextSequenceIndex.Reset()
```

<a id="sym-474399"></a>

## FWmfMediaSession::RequestMoreVideoData

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1571 · function

```
void FWmfMediaSession::RequestMoreVideoData()
```

AST · строки 1571–1582

```
1573 Вызывает EnqueueWorkItem(FWorkItem([this](TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState) -> EWorkItemResult { TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> TracksPinned = Tracks.Pin(); if (TracksPinned.IsValid()) { TracksPinned->RequestMoreVideoDataFromStreamSink(); } return EWorkItemResult::Done; }))
```

<a id="sym-474400"></a>

## FWmfMediaSession::RequestMoreVideoData::__anon6e32a8790602

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1574 · function

```
EWorkItemResult FWmfMediaSession::RequestMoreVideoData::__anon6e32a8790602(TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState)
```

Лямбда AST · строки 1574–1581

```
1573 Захват лямбды — [this]
1575 Объявляет — TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> TracksPinned = Tracks.Pin();
1576 Если (TracksPinned.IsValid())
1578   Вызывает TracksPinned->RequestMoreVideoDataFromStreamSink()
1580 Возвращает EWorkItemResult::Done
```

<a id="sym-474401"></a>

## FWmfMediaSession::HandleError

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1587 · function

```
void FWmfMediaSession::HandleError(HRESULT EventStatus)
```

AST · строки 1587–1595

```
1589 Вызывает UE_LOGF(LogWmfMedia, Error, "An error occurred in the media session: %ls", *WmfMedia::ResultToString(EventStatus))
1591 Записывает в SessionState значение EMediaState::Error
1592 Вызывает MediaSession->Close()
1594 Вызывает ResetWorkItemQueue()
```

<a id="sym-474402"></a>

## FWmfMediaSession::HandlePresentationEnded

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1598 · function

```
void FWmfMediaSession::HandlePresentationEnded()
```

Выполняет присваивание SessionState из EMediaState::Stopped. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1598–1601

```
1600 Записывает в SessionState значение EMediaState::Stopped
```

<a id="sym-474403"></a>

## FWmfMediaSession::HandleSessionEnded

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1604 · function

```
void FWmfMediaSession::HandleSessionEnded()
```

AST · строки 1604–1653

```
1606 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "FWmfMediaSession::HandleSessionEnded ShouldLoop:%d", ShouldLoop)
1608 Записывает в SessionState значение EMediaState::Stopped
1610 Объявляет — TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> TracksPinned = Tracks.Pin();
1611 Если (TracksPinned.IsValid())
1613   Вызывает TracksPinned->SessionEnded()
1617 Если (!bSeekActive)
1619   Если (ShouldLoop)
1622     Вызывает JamWorkItem(FWorkItem([this](TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState) -> EWorkItemResult { auto State = static_cast<FTimeWorkItemState*>(BaseState); if (State->State == FTimeWorkItemState::EState::WaitDone) { return (EventType == MESessionStarted) ? EWorkItemResult::Done : EWorkItemResult::RetryLater; } if (CommitTime((UnpausedSessionRate < 0.0f) ? CurrentDuration : FTimespan::Zero(), false)) { TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> TracksPinned = Tracks.Pin(); if (TracksPinned.IsValid()) { TracksPinned->LoopStarted(UnpausedSessionRate); } State->State = FTimeWorkItemState::EState::WaitDone; return EWorkItemResult::RetryLater; } return EWorkItemResult::Done; }, MakeShared<FTimeWorkItemState, ESPMode::ThreadSafe>()))
1646   Иначе
1648     Записывает в LastTime значение FTimespan::Zero()
1649     Записывает в bIsWaitingForEnd значение true
1650     Вызывает ResetWorkItemQueue()
```

<a id="sym-474404"></a>

## FWmfMediaSession::HandleSessionEnded::__anon6e32a8790702

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1623 · function

```
EWorkItemResult FWmfMediaSession::HandleSessionEnded::__anon6e32a8790702(TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState)
```

Лямбда AST · строки 1623–1644

```
1622 Захват лямбды — [this]
1624 Объявляет — auto State = static_cast<FTimeWorkItemState*>(BaseState);
1626 Если (State->State == FTimeWorkItemState::EState::WaitDone)
1628   Возвращает (EventType == MESessionStarted) ? EWorkItemResult::Done : EWorkItemResult::RetryLater
1631 Если (CommitTime((UnpausedSessionRate < 0.0f) ? CurrentDuration : FTimespan::Zero(), false))
1633   Объявляет — TSharedPtr<FWmfMediaTracks, ESPMode::ThreadSafe> TracksPinned = Tracks.Pin();
1634   Если (TracksPinned.IsValid())
1636     Вызывает TracksPinned->LoopStarted(UnpausedSessionRate)
1639   Записывает в State->State значение FTimeWorkItemState::EState::WaitDone
1640   Возвращает EWorkItemResult::RetryLater
1643 Возвращает EWorkItemResult::Done
```

<a id="sym-474405"></a>

## FWmfMediaSession::HandleSessionPaused

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1656 · function

```
void FWmfMediaSession::HandleSessionPaused(HRESULT EventStatus)
```

AST · строки 1656–1663

```
1658 Если (RateControl == nullptr || !CanScrub)
1660   Вызывает DeferredEvents.Enqueue(EMediaEvent::PlaybackSuspended)
1661   Записывает в SessionState значение EMediaState::Paused
```

<a id="sym-474406"></a>

## FWmfMediaSession::HandleSessionRateChanged

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1666 · function

```
void FWmfMediaSession::HandleSessionRateChanged(HRESULT EventStatus,IMFMediaEvent & Event)
```

AST · строки 1666–1692

```
1668 Если (SUCCEEDED(EventStatus))
1671   Объявляет — PROPVARIANT Value;
1672   Вызывает ::PropVariantInit(&Value)
1674   Объявляет — const HRESULT Result = Event.GetValue(&Value);
1676   Если (SUCCEEDED(Result) && (Value.vt == VT_R4))
1678     Вызывает SetSessionRate(Value.fltVal)
1681 Иначе
1681   Если (RateControl != NULL)
1684     Объявляет — BOOL Thin = FALSE;
1685     Объявляет — float Rate = 0.0f;
1686     Если (RateControl->GetRate(&Thin, &Rate) != S_OK)
1688       Записывает в Rate значение 1.0f
1690     Вызывает SetSessionRate(Rate)
```

<a id="sym-474407"></a>

## FWmfMediaSession::HandleSessionStarted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1695 · function

```
void FWmfMediaSession::HandleSessionStarted(HRESULT EventStatus)
```

AST · строки 1695–1735

```
1697 Если (SUCCEEDED(EventStatus))
1699   Записывает в bIsWaitingForEnd значение false
1701   Если (RateControl == NULL)
1703     Вызывает SetSessionRate(1.0f)
1705   Иначе
1707     Объявляет — float Rate = 0.0f;
1708     Если (RateControl->GetRate(NULL, &Rate) != S_OK)
1710       Записывает в Rate значение 1.0f
1712     Вызывает SetSessionRate(Rate)
1715   Если (SessionRate != 0.0f)
1717     Записывает в SessionState значение EMediaState::Playing
1718     Вызывает DeferredEvents.Enqueue(EMediaEvent::PlaybackResumed)
1720   Иначе
1723     Записывает в SessionState значение EMediaState::Paused
1724     Вызывает DeferredEvents.Enqueue(EMediaEvent::PlaybackSuspended)
1727   Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "Session - Started: R=%f SState=%d", SessionRate, int(SessionState))
1729   Если (bSeekActive && (SessionState == EMediaState::Playing || SessionState == EMediaState::Paused))
1731     Вызывает DeferredEvents.Enqueue(EMediaEvent::SeekCompleted)
1733   Записывает в bSeekActive значение false
```

<a id="sym-474408"></a>

## FWmfMediaSession::HandleSessionStopped

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1738 · function

```
void FWmfMediaSession::HandleSessionStopped(HRESULT EventStatus)
```

AST · строки 1738–1745

```
1740 Если (SUCCEEDED(EventStatus))
1742   Записывает в SessionState значение EMediaState::Stopped
1743   Вызывает DeferredEvents.Enqueue(EMediaEvent::PlaybackSuspended)
```

<a id="sym-474409"></a>

## FWmfMediaSession::HandleSessionTopologySet

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1748 · function

```
void FWmfMediaSession::HandleSessionTopologySet(HRESULT EventStatus,IMFMediaEvent & Event)
```

AST · строки 1748–1771

```
1750 Если (SUCCEEDED(EventStatus))
1752   Объявляет — const HRESULT Result = WmfMedia::GetTopologyFromEvent(Event, CurrentTopology);
1754   Если (SUCCEEDED(Result))
1756     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Topology %p set as current", this, CurrentTopology.Get())
1757     Завершает вызов без значения
1760   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to get topology that was set: %ls", this, *WmfMedia::ResultToString(Result))
1763 Если (SessionState == EMediaState::Preparing)
1765   Вызывает UE_LOGF(LogWmfMedia, Error, "An error occurred in the media session: %ls", *WmfMedia::ResultToString(EventStatus))
1768   Записывает в SessionState значение EMediaState::Error
1769   Вызывает DeferredEvents.Enqueue(EMediaEvent::MediaOpenFailed)
```

<a id="sym-474410"></a>

## FWmfMediaSession::HandleSessionTopologyStatus

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1774 · function

```
void FWmfMediaSession::HandleSessionTopologyStatus(HRESULT EventStatus,IMFMediaEvent & Event)
```

AST · строки 1774–1890

```
1777 Объявляет — MF_TOPOSTATUS TopologyStatus = MF_TOPOSTATUS_INVALID;
1779 Объявляет — const HRESULT Result = Event.GetUINT32(MF_EVENT_TOPOLOGY_STATUS, (UINT32*)&TopologyStatus);
1781 Если (FAILED(Result))
1783   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to get topology status: %ls", this, *WmfMedia::ResultToString(Result))
1784   Завершает вызов без значения
1789 Объявляет — TComPtr<IMFTopology> Topology;
1791 Объявляет — const HRESULT Result = WmfMedia::GetTopologyFromEvent(Event, Topology);
1793 Если (FAILED(Result))
1795   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to get topology from topology status event: %ls", this, *WmfMedia::ResultToString(Result))
1796   Завершает вызов без значения
1800 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Topology %p changed status to %ls", this, Topology.Get(), *WmfMedia::TopologyStatusToString(TopologyStatus))
1805 Если (Topology != CurrentTopology)
1807   Завершает вызов без значения
1810 Если (SessionState == EMediaState::Error)
1812   Вызывает ResetWorkItemQueue()
1813   Завершает вызов без значения
1816 Если (FAILED(EventStatus))
1818   Если (SessionState == EMediaState::Preparing)
1820     Вызывает UE_LOGF(LogWmfMedia, Error, "An error occured when preparing the topology")
1823     Записывает в SessionState значение EMediaState::Error
1824     Вызывает DeferredEvents.Enqueue(EMediaEvent::MediaOpenFailed)
1827   Вызывает ResetWorkItemQueue()
1828   Завершает вызов без значения
1831 Если (TopologyStatus != MF_TOPOSTATUS_READY)
1833   Завершает вызов без значения
1836 Ветка препроцессора — #if 0
1837   Объявляет — TComPtr<IMFTopology> FullTopology;
1839   Объявляет — const HRESULT Result = MediaSession->GetFullTopology(MFSESSION_GETFULLTOPOLOGY_CURRENT, 0, &FullTopology);
1841   Если (SUCCEEDED(Result))
1843     Если (FullTopology != CurrentTopology)
1845       Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Full topology %p from media session doesn't match current topology %p", this, FullTopology.Get(), CurrentTopology.Get())
1848   Иначе
1850     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Failed to get full topology from media session", this, *WmfMedia::ResultToString(Result))
1856 Вызывает UpdateCharacteristics()
1859 Если (SessionState == EMediaState::Preparing)
1861   Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: Topology %p ready", this, CurrentTopology.Get())
1863   Записывает в SessionState значение EMediaState::Stopped
1864   Вызывает DeferredEvents.Enqueue(EMediaEvent::MediaOpened)
1866 Иначе
1866   Если (SessionState == EMediaState::Paused)
1870     Вызывает JamWorkItem(FWorkItem([this](TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState) -> EWorkItemResult { auto State = static_cast<FTimeWorkItemState*>(BaseState); UE_LOGF(LogWmfMedia, Verbose, "Session %p: 'Re-Scrubbing' after topology change [SState=%d X=%d E=%d]", this, int(State->State), EventType == MESessionStarted, int(EventType)); if (State->State == FTimeWorkItemState::EState::WaitDone) { return (EventType == MESessionStarted) ? EWorkItemResult::Done : EWorkItemResult::RetryLater; } if (CommitTime(WmfMediaSession::RequestedTimeCurrent, false)) { State->State = FTimeWorkItemState::EState::WaitDone; return EWorkItemResult::RetryLater; } return EWorkItemResult::Done; }, MakeShared<FTimeWorkItemState, ESPMode::ThreadSafe>()))
```

<a id="sym-474411"></a>

## FWmfMediaSession::HandleSessionTopologyStatus::__anon6e32a8790802

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.cpp, строка 1871 · function

```
EWorkItemResult FWmfMediaSession::HandleSessionTopologyStatus::__anon6e32a8790802(TComPtr<IMFMediaEvent> MediaEvent, MediaEventType EventType, HRESULT EventStatus, FBaseWorkItemState* BaseState)
```

Лямбда AST · строки 1871–1888

```
1870 Захват лямбды — [this]
1872 Объявляет — auto State = static_cast<FTimeWorkItemState*>(BaseState);
1874 Вызывает UE_LOGF(LogWmfMedia, Verbose, "Session %p: 'Re-Scrubbing' after topology change [SState=%d X=%d E=%d]", this, int(State->State), EventType == MESessionStarted, int(EventType))
1876 Если (State->State == FTimeWorkItemState::EState::WaitDone)
1878   Возвращает (EventType == MESessionStarted) ? EWorkItemResult::Done : EWorkItemResult::RetryLater
1881 Если (CommitTime(WmfMediaSession::RequestedTimeCurrent, false))
1883   Записывает в State->State значение FTimeWorkItemState::EState::WaitDone
1884   Возвращает EWorkItemResult::RetryLater
1887 Возвращает EWorkItemResult::Done
```

<a id="sym-474412"></a>

## FWmfMediaSession::FWmfMediaSession

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 43 · prototype

```
FWmfMediaSession::FWmfMediaSession()
```

[Разбор связанной реализации](symbols-0475.md#sym-474361)

Комментарий исходника

```
Default constructor.
```

<a id="sym-474413"></a>

## FWmfMediaSession::GetCapabilities

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 53 · function

```
DWORD FWmfMediaSession::GetCapabilities() const
```

AST · строки 53–56

```
55 Возвращает Capabilities
```

<a id="sym-474414"></a>

## FWmfMediaSession::GetEvents

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 64 · prototype

```
void FWmfMediaSession::GetEvents(TArray<EMediaEvent> & OutEvents)
```

[Разбор связанной реализации](symbols-0475.md#sym-474363)

Комментарий исходника

```
Gets all deferred player events.

@param OutEvents Will contain the events.
@see GetCapabilities
```

<a id="sym-474415"></a>

## FWmfMediaSession::SetTracks

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 71 · prototype

```
void FWmfMediaSession::SetTracks(TSharedPtr<FWmfMediaTracks,ESPMode::ThreadSafe> InTracks)
```

[Разбор связанной реализации](symbols-0475.md#sym-474364)

Комментарий исходника

```
Set which tracks object is being used by the player.

@param InTracks Tracks object.
```

<a id="sym-474416"></a>

## FWmfMediaSession::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 79 · prototype

```
bool FWmfMediaSession::Initialize(bool LowLatency)
```

[Разбор связанной реализации](symbols-0475.md#sym-474365)

Комментарий исходника

```
Initialize the media session.

@param LowLatency Whether to enable low latency processing.
@see SetTopolgy, Shutdown
```

<a id="sym-474417"></a>

## FWmfMediaSession::SetTopology

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 89 · prototype

```
bool FWmfMediaSession::SetTopology(const TComPtr<IMFTopology> & InTopology,FTimespan InDuration)
```

[Разбор связанной реализации](symbols-0475.md#sym-474370)

Комментарий исходника

```
Set the playback topology to be used by this session.

@param InTopology The topology to set.
@param InDuration Total duration of the media being played.
@return true on success, false otherwise.
@see Initialize, Shutdown
```

<a id="sym-474418"></a>

## FWmfMediaSession::Shutdown

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 96 · prototype

```
void FWmfMediaSession::Shutdown()
```

[Разбор связанной реализации](symbols-0475.md#sym-474372)

Комментарий исходника

```
Close the media session.

@see Initialize
```

<a id="sym-474419"></a>

## FWmfMediaSession::CanControl

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 102 · prototype

```
bool FWmfMediaSession::CanControl(EMediaControl Control) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474373)

<a id="sym-474420"></a>

## FWmfMediaSession::GetDuration

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 103 · prototype

```
FTimespan FWmfMediaSession::GetDuration() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474374)

<a id="sym-474421"></a>

## FWmfMediaSession::GetRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 104 · prototype

```
float FWmfMediaSession::GetRate() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474375)

<a id="sym-474422"></a>

## FWmfMediaSession::GetState

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 105 · prototype

```
EMediaState FWmfMediaSession::GetState() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474376)

<a id="sym-474423"></a>

## FWmfMediaSession::GetStatus

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 106 · prototype

```
EMediaStatus FWmfMediaSession::GetStatus() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474377)

<a id="sym-474424"></a>

## FWmfMediaSession::GetSupportedRates

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 107 · prototype

```
TRangeSet<float> FWmfMediaSession::GetSupportedRates(EMediaRateThinning Thinning) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474378)

<a id="sym-474425"></a>

## FWmfMediaSession::GetTime

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 108 · prototype

```
FTimespan FWmfMediaSession::GetTime() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474379)

<a id="sym-474426"></a>

## FWmfMediaSession::IsLooping

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 109 · prototype

```
bool FWmfMediaSession::IsLooping() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474380)

<a id="sym-474427"></a>

## FWmfMediaSession::Seek

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 110 · function

```
bool FWmfMediaSession::Seek(const FTimespan & Time)
```

AST · строки 110–111

```
111 Вызывает check(!"You have to call the override with additional options!")
111 Возвращает false
```

<a id="sym-474428"></a>

## FWmfMediaSession::Seek

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 112 · prototype

```
bool FWmfMediaSession::Seek(const FTimespan & InNewTime,const FMediaSeekParams & InAdditionalParams)
```

[Разбор связанной реализации](symbols-0475.md#sym-474381)

<a id="sym-474429"></a>

## FWmfMediaSession::SetLooping

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 113 · prototype

```
bool FWmfMediaSession::SetLooping(bool Looping)
```

[Разбор связанной реализации](symbols-0475.md#sym-474383)

<a id="sym-474430"></a>

## FWmfMediaSession::SetRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 114 · prototype

```
bool FWmfMediaSession::SetRate(float Rate)
```

[Разбор связанной реализации](symbols-0475.md#sym-474384)

<a id="sym-474431"></a>

## FWmfMediaSession::AddRef

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 120 · prototype

```
ULONG FWmfMediaSession::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-474432"></a>

## FWmfMediaSession::GetParameters

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 121 · prototype

```
STDMETHODIMP FWmfMediaSession::GetParameters(unsigned long * Flags,unsigned long * Queue)
```

[Разбор связанной реализации](symbols-0475.md#sym-474387)

<a id="sym-474433"></a>

## FWmfMediaSession::Invoke

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 122 · prototype

```
STDMETHODIMP FWmfMediaSession::Invoke(IMFAsyncResult * AsyncResult)
```

[Разбор связанной реализации](symbols-0475.md#sym-474388)

<a id="sym-474434"></a>

## FWmfMediaSession::QueryInterface

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 123 · prototype

```
STDMETHODIMP FWmfMediaSession::QueryInterface(REFIID RefID,void ** Object)
```

[Разбор связанной реализации](symbols-0475.md#sym-474389)

<a id="sym-474435"></a>

## FWmfMediaSession::Release

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 124 · prototype

```
ULONG FWmfMediaSession::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-474436"></a>

## FWmfMediaSession::Flush

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 127 · prototype

```
void FWmfMediaSession::Flush()
```

Реализация для этой записи пока не установлена.

<a id="sym-474437"></a>

## FWmfMediaSession::RequestMoreVideoData

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 129 · prototype

```
void FWmfMediaSession::RequestMoreVideoData()
```

[Разбор связанной реализации](symbols-0475.md#sym-474399)

<a id="sym-474438"></a>

## FWmfMediaSession::FBaseWorkItemState::~FBaseWorkItemState

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 139 · prototype

```
FWmfMediaSession::FBaseWorkItemState::~FBaseWorkItemState()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-474439"></a>

## FWmfMediaSession::FWorkItem::FWorkItem

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 147 · prototype

```
FWmfMediaSession::FWorkItem::FWorkItem()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-474440"></a>

## FWmfMediaSession::FWorkItem::FWorkItem

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 148 · function

```
FWmfMediaSession::FWorkItem::FWorkItem(FWorkLoadType && InWorkLoad,TSharedPtr<FBaseWorkItemState,ESPMode::ThreadSafe> InState=nullptr)
```

AST · строки 148–148

```
148 Инициализирует — : WorkLoad(MoveTemp(InWorkLoad)), State(InState)
148 Пустое тело функции.
```

<a id="sym-474441"></a>

## FWmfMediaSession::FWorkItem::IsValid

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 153 · function

```
bool FWmfMediaSession::FWorkItem::IsValid() const
```

AST · строки 153–156

```
155 Возвращает (bool)WorkLoad
```

<a id="sym-474442"></a>

## FWmfMediaSession::FWorkItem::Reset

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 158 · function

```
void FWmfMediaSession::FWorkItem::Reset()
```

AST · строки 158–162

```
160 Вызывает WorkLoad.Reset()
161 Вызывает State.Reset()
```

<a id="sym-474443"></a>

## FWmfMediaSession::EnqueueWorkItem

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 166 · prototype

```
void FWmfMediaSession::EnqueueWorkItem(FWorkItem && WorkItem)
```

[Разбор связанной реализации](symbols-0475.md#sym-474366)

<a id="sym-474444"></a>

## FWmfMediaSession::JamWorkItem

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 167 · prototype

```
void FWmfMediaSession::JamWorkItem(FWorkItem && WorkItem)
```

[Разбор связанной реализации](symbols-0475.md#sym-474367)

<a id="sym-474445"></a>

## FWmfMediaSession::CommitRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 222 · prototype

```
EWorkItemResult FWmfMediaSession::CommitRate(float Rate,FRateWorkItemState * State,MediaEventType EventType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474391)

Комментарий исходника

```
Commit the specified play rate.

The caller holds the lock to the critical section.

@param Rate The play rate to commit.
@see CommitTime, CommitTopology
```

<a id="sym-474446"></a>

## FWmfMediaSession::CommitTime

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 232 · prototype

```
bool FWmfMediaSession::CommitTime(FTimespan Time,bool bIsSeek)
```

[Разбор связанной реализации](symbols-0475.md#sym-474394)

Комментарий исходника

```
Commit the specified play position.

The caller holds the lock to the critical section.

@param Time The play position to commit.
@see CommitRate, CommitTopology
```

<a id="sym-474447"></a>

## FWmfMediaSession::CommitTopology

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 240 · prototype

```
EWorkItemResult FWmfMediaSession::CommitTopology(IMFTopology * Topology,FTopologyWorkItemState * State,MediaEventType EventType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474395)

Комментарий исходника

```
Commit the given playback topology.

@param Topology The topology to set.
@see CommitRate, CommitTime
```

<a id="sym-474448"></a>

## FWmfMediaSession::UpdateCharacteristics

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 243 · prototype

```
void FWmfMediaSession::UpdateCharacteristics()
```

[Разбор связанной реализации](symbols-0475.md#sym-474396)

Комментарий исходника

```
Get the latest characteristics from the current media source.
```

<a id="sym-474449"></a>

## FWmfMediaSession::ExecuteNextWorkItems

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 245 · prototype

```
void FWmfMediaSession::ExecuteNextWorkItems(TComPtr<IMFMediaEvent> MediaEvent,MediaEventType EventType,HRESULT EventStatus)
```

[Разбор связанной реализации](symbols-0475.md#sym-474368)

<a id="sym-474450"></a>

## FWmfMediaSession::ResetWorkItemQueue

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 246 · prototype

```
void FWmfMediaSession::ResetWorkItemQueue()
```

[Разбор связанной реализации](symbols-0475.md#sym-474369)

<a id="sym-474451"></a>

## FWmfMediaSession::SetSessionRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 248 · prototype

```
void FWmfMediaSession::SetSessionRate(float Rate)
```

[Разбор связанной реализации](symbols-0475.md#sym-474397)

<a id="sym-474452"></a>

## FWmfMediaSession::HandleError

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 253 · prototype

```
void FWmfMediaSession::HandleError(HRESULT EventStatus)
```

[Разбор связанной реализации](symbols-0475.md#sym-474401)

Комментарий исходника

```
Callback for the MEError event.
```

<a id="sym-474453"></a>

## FWmfMediaSession::HandleSessionEnded

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 256 · prototype

```
void FWmfMediaSession::HandleSessionEnded()
```

[Разбор связанной реализации](symbols-0475.md#sym-474403)

Комментарий исходника

```
Callback for the MESessionEnded event.
```

<a id="sym-474454"></a>

## FWmfMediaSession::HandlePresentationEnded

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 258 · prototype

```
void FWmfMediaSession::HandlePresentationEnded()
```

[Разбор связанной реализации](symbols-0475.md#sym-474402)

<a id="sym-474455"></a>

## FWmfMediaSession::HandleSessionPaused

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 261 · prototype

```
void FWmfMediaSession::HandleSessionPaused(HRESULT EventStatus)
```

[Разбор связанной реализации](symbols-0475.md#sym-474405)

Комментарий исходника

```
Callback for the MESessionPaused event.
```

<a id="sym-474456"></a>

## FWmfMediaSession::HandleSessionRateChanged

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 264 · prototype

```
void FWmfMediaSession::HandleSessionRateChanged(HRESULT EventStatus,IMFMediaEvent & Event)
```

[Разбор связанной реализации](symbols-0475.md#sym-474406)

Комментарий исходника

```
Callback for the MESessionRateChanged event.
```

<a id="sym-474457"></a>

## FWmfMediaSession::HandleSessionStarted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 267 · prototype

```
void FWmfMediaSession::HandleSessionStarted(HRESULT EventStatus)
```

[Разбор связанной реализации](symbols-0475.md#sym-474407)

Комментарий исходника

```
Callback for the MESessionStarted event.
```

<a id="sym-474458"></a>

## FWmfMediaSession::HandleSessionStopped

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 270 · prototype

```
void FWmfMediaSession::HandleSessionStopped(HRESULT EventStatus)
```

[Разбор связанной реализации](symbols-0475.md#sym-474408)

Комментарий исходника

```
Callback for the MESessionStopped event.
```

<a id="sym-474459"></a>

## FWmfMediaSession::HandleSessionTopologySet

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 273 · prototype

```
void FWmfMediaSession::HandleSessionTopologySet(HRESULT EventStatus,IMFMediaEvent & Event)
```

[Разбор связанной реализации](symbols-0475.md#sym-474409)

Комментарий исходника

```
Callback for the MESessionTopologySet event.
```

<a id="sym-474460"></a>

## FWmfMediaSession::HandleSessionTopologyStatus

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 276 · prototype

```
void FWmfMediaSession::HandleSessionTopologyStatus(HRESULT EventStatus,IMFMediaEvent & Event)
```

[Разбор связанной реализации](symbols-0475.md#sym-474410)

Комментарий исходника

```
Callback for the MESessionTopologyStatus event.
```

<a id="sym-474461"></a>

## FWmfMediaSession::~FWmfMediaSession

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSession.h, строка 281 · prototype

```
FWmfMediaSession::~FWmfMediaSession()
```

[Разбор связанной реализации](symbols-0475.md#sym-474362)

Комментарий исходника

```
Hidden destructor (this class is reference counted).
```

<a id="sym-474462"></a>

## FWmfMediaSink::FWmfMediaSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 29 · function

```
FWmfMediaSink::FWmfMediaSink()
```

AST · строки 29–34

```
30 Инициализирует — : RefCount(0) , DXGIManager(nullptr) , D3D11Device(nullptr) , D3DImmediateContext(nullptr)
34 Пустое тело функции.
```

<a id="sym-474463"></a>

## FWmfMediaSink::~FWmfMediaSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 37 · function

```
FWmfMediaSink::~FWmfMediaSink()
```

AST · строки 37–41

```
39 Вызывает StreamSink.Reset()
40 Вызывает check(RefCount == 0)
```

<a id="sym-474464"></a>

## FWmfMediaSink::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 47 · function

```
bool FWmfMediaSink::Initialize(TComPtr<FWmfMediaStreamSink> InStreamSink)
```

AST · строки 47–64

```
49 Объявляет — FScopeLock Lock(&CriticalSection);
51 Если (GDynamicRHI == nullptr)
53   Возвращает false
56 Если (!InStreamSink->Initialize(*this))
58   Возвращает false
61 Записывает в StreamSink значение InStreamSink
63 Возвращает CreateDXGIManagerAndDevice()
```

<a id="sym-474465"></a>

## FWmfMediaSink::OnClockPause

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 70 · function

```
STDMETHODIMP FWmfMediaSink::OnClockPause(MFTIME hnsSystemTime)
```

AST · строки 70–80

```
72 Объявляет — FScopeLock Lock(&CriticalSection);
74 Если (!StreamSink.IsValid())
76   Возвращает MF_E_SHUTDOWN
79 Возвращает StreamSink->Pause()
```

<a id="sym-474466"></a>

## FWmfMediaSink::OnClockRestart

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 83 · function

```
STDMETHODIMP FWmfMediaSink::OnClockRestart(MFTIME hnsSystemTime)
```

AST · строки 83–93

```
85 Объявляет — FScopeLock Lock(&CriticalSection);
87 Если (!StreamSink.IsValid())
89   Возвращает MF_E_SHUTDOWN
92 Возвращает StreamSink->Restart()
```

<a id="sym-474467"></a>

## FWmfMediaSink::OnClockSetRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 96 · function

```
STDMETHODIMP FWmfMediaSink::OnClockSetRate(MFTIME hnsSystemTime,float flRate)
```

AST · строки 96–108

```
98 Объявляет — FScopeLock Lock(&CriticalSection);
100 Если (!StreamSink.IsValid())
102   Возвращает MF_E_SHUTDOWN
105 Вызывает StreamSink->SetClockRate(flRate)
107 Возвращает S_OK
```

<a id="sym-474468"></a>

## FWmfMediaSink::OnClockStart

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 111 · function

```
STDMETHODIMP FWmfMediaSink::OnClockStart(MFTIME hnsSystemTime,LONGLONG llClockStartOffset)
```

AST · строки 111–121

```
113 Объявляет — FScopeLock Lock(&CriticalSection);
115 Если (!StreamSink.IsValid())
117   Возвращает MF_E_SHUTDOWN
120 Возвращает StreamSink->Start()
```

<a id="sym-474469"></a>

## FWmfMediaSink::OnClockStop

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 124 · function

```
STDMETHODIMP FWmfMediaSink::OnClockStop(MFTIME hnsSystemTime)
```

AST · строки 124–134

```
126 Объявляет — FScopeLock Lock(&CriticalSection);
128 Если (!StreamSink.IsValid())
130   Возвращает MF_E_SHUTDOWN
133 Возвращает StreamSink->Stop()
```

<a id="sym-474470"></a>

## FWmfMediaSink::GetService

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 140 · function

```
STDMETHODIMP FWmfMediaSink::GetService(__RPC__in REFGUID guidService,__RPC__in REFIID riid,__RPC__deref_out_opt LPVOID * ppvObject)
```

AST · строки 140–171

```
142 Если (guidService == MF_RATE_CONTROL_SERVICE)
144   Возвращает QueryInterface(riid, ppvObject)
147 Если (guidService == MR_VIDEO_ACCELERATION_SERVICE)
149   Объявляет — HRESULT Result = S_OK;
150   Если (riid == __uuidof(IMFDXGIDeviceManager))
152     Если (nullptr != DXGIManager)
154       Записывает в *ppvObject значение (void*) static_cast<IUnknown*>(DXGIManager)
155       Вызывает ((IUnknown*)*ppvObject)->AddRef()
157     Иначе
159       Записывает в Result значение E_NOINTERFACE
162   Иначе
164     Записывает в Result значение E_NOINTERFACE
167   Возвращает Result
170 Возвращает MF_E_UNSUPPORTED_SERVICE
```

<a id="sym-474471"></a>

## FWmfMediaSink::AddStreamSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 177 · function

```
STDMETHODIMP FWmfMediaSink::AddStreamSink(DWORD dwStreamSinkIdentifier,__RPC__in_opt IMFMediaType * pMediaType,__RPC__deref_out_opt IMFStreamSink ** ppStreamSink)
```

AST · строки 177–180

```
179 Возвращает MF_E_STREAMSINKS_FIXED
```

<a id="sym-474472"></a>

## FWmfMediaSink::GetCharacteristics

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 183 · function

```
STDMETHODIMP FWmfMediaSink::GetCharacteristics(__RPC__out DWORD * pdwCharacteristics)
```

AST · строки 183–198

```
185 Если (pdwCharacteristics == NULL)
187   Возвращает E_POINTER
190 Если (!StreamSink.IsValid())
192   Возвращает MF_E_SHUTDOWN
195 Записывает в *pdwCharacteristics значение MEDIASINK_FIXED_STREAMS | MEDIASINK_RATELESS
197 Возвращает S_OK
```

<a id="sym-474473"></a>

## FWmfMediaSink::GetPresentationClock

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 201 · function

```
STDMETHODIMP FWmfMediaSink::GetPresentationClock(__RPC__deref_out_opt IMFPresentationClock ** ppPresentationClock)
```

AST · строки 201–224

```
203 Если (ppPresentationClock == NULL)
205   Возвращает E_POINTER
208 Объявляет — FScopeLock Lock(&CriticalSection);
210 Если (!StreamSink.IsValid())
212   Возвращает MF_E_SHUTDOWN
215 Если (!PresentationClock.IsValid())
217   Возвращает MF_E_NO_CLOCK
220 Записывает в *ppPresentationClock значение PresentationClock
221 Вызывает (*ppPresentationClock)->AddRef()
223 Возвращает S_OK
```

<a id="sym-474474"></a>

## FWmfMediaSink::GetStreamSinkById

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 227 · function

```
STDMETHODIMP FWmfMediaSink::GetStreamSinkById(DWORD dwIdentifier,__RPC__deref_out_opt IMFStreamSink ** ppStreamSink)
```

AST · строки 227–252

```
229 Если (ppStreamSink == NULL)
231   Возвращает E_POINTER
234 Объявляет — FScopeLock Lock(&CriticalSection);
236 Если (!StreamSink.IsValid())
238   Возвращает MF_E_SHUTDOWN
241 Объявляет — DWORD Identifier = 0;
243 Если (FAILED(StreamSink->GetIdentifier(&Identifier)) || (Identifier != dwIdentifier))
245   Возвращает MF_E_INVALIDSTREAMNUMBER
248 Записывает в *ppStreamSink значение StreamSink
249 Вызывает (*ppStreamSink)->AddRef()
251 Возвращает S_OK
```

<a id="sym-474475"></a>

## FWmfMediaSink::GetStreamSinkByIndex

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 255 · function

```
STDMETHODIMP FWmfMediaSink::GetStreamSinkByIndex(DWORD dwIndex,__RPC__deref_out_opt IMFStreamSink ** ppStreamSink)
```

AST · строки 255–278

```
257 Если (ppStreamSink == NULL)
259   Возвращает E_POINTER
262 Если (dwIndex > 0)
264   Возвращает MF_E_INVALIDINDEX
267 Объявляет — FScopeLock Lock(&CriticalSection);
269 Если (!StreamSink.IsValid())
271   Возвращает MF_E_SHUTDOWN
274 Записывает в *ppStreamSink значение StreamSink
275 Вызывает (*ppStreamSink)->AddRef()
277 Возвращает S_OK
```

<a id="sym-474476"></a>

## FWmfMediaSink::GetStreamSinkCount

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 281 · function

```
STDMETHODIMP FWmfMediaSink::GetStreamSinkCount(__RPC__out DWORD * pcStreamSinkCount)
```

AST · строки 281–298

```
283 Если (pcStreamSinkCount == NULL)
285   Возвращает E_POINTER
288 Объявляет — FScopeLock Lock(&CriticalSection);
290 Если (!StreamSink.IsValid())
292   Возвращает MF_E_SHUTDOWN
295 Записывает в *pcStreamSinkCount значение 1
297 Возвращает S_OK
```

<a id="sym-474477"></a>

## FWmfMediaSink::RemoveStreamSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 301 · function

```
STDMETHODIMP FWmfMediaSink::RemoveStreamSink(DWORD dwStreamSinkIdentifier)
```

AST · строки 301–304

```
303 Возвращает MF_E_STREAMSINKS_FIXED
```

<a id="sym-474478"></a>

## FWmfMediaSink::SetPresentationClock

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 307 · function

```
STDMETHODIMP FWmfMediaSink::SetPresentationClock(__RPC__in_opt IMFPresentationClock * pPresentationClock)
```

AST · строки 307–366

```
309 Объявляет — FScopeLock Lock(&CriticalSection);
311 Если (!StreamSink.IsValid())
313   Возвращает MF_E_SHUTDOWN
317 Если (PresentationClock.IsValid())
319   Объявляет — const HRESULT Result = PresentationClock->RemoveClockStateSink(this);
321   Если (FAILED(Result))
323     Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to remove media sink from presentation clock: %ls", *WmfMedia::ResultToString(Result))
324     Возвращает Result
329 Если (pPresentationClock != NULL)
331   Объявляет — TComPtr<IMFRateControl> RateControl;
333   Объявляет — HRESULT Result = pPresentationClock->QueryInterface(IID_PPV_ARGS(&RateControl));
334   Если (FAILED(Result))
336     Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to retrieve rate interface from presentation clock: %ls", *WmfMedia::ResultToString(Result))
337     Возвращает Result
340   Объявляет — float Rate;
341   Записывает в Result значение RateControl->GetRate(NULL, &Rate)
342   Если (FAILED(Result))
344     Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to retrieve rate from presentation clock: %ls", *WmfMedia::ResultToString(Result))
345     Возвращает Result
349   Вызывает StreamSink->SetClockRate(Rate)
351   Записывает в Result значение pPresentationClock->AddClockStateSink(this)
352   Если (FAILED(Result))
354     Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to add media sink to presentation clock: %ls", *WmfMedia::ResultToString(Result))
355     Возвращает Result
358 Иначе
360   Вызывает StreamSink->SetClockRate(-1.0f)
363 Записывает в PresentationClock значение pPresentationClock
365 Возвращает S_OK
```

<a id="sym-474479"></a>

## FWmfMediaSink::Shutdown

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 369 · function

```
STDMETHODIMP FWmfMediaSink::Shutdown()
```

AST · строки 369–386

```
371 Объявляет — FScopeLock Lock(&CriticalSection);
373 Если (StreamSink.IsValid())
375   Вызывает StreamSink->Shutdown()
376   Вызывает StreamSink.Reset()
379 Если (PresentationClock.IsValid())
381   Вызывает PresentationClock->RemoveClockStateSink(this)
382   Вызывает PresentationClock.Reset()
385 Возвращает MF_E_SHUTDOWN
```

<a id="sym-474480"></a>

## FWmfMediaSink::GetFastestRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 392 · function

```
STDMETHODIMP FWmfMediaSink::GetFastestRate(MFRATE_DIRECTION eDirection,BOOL fThin,_Out_ float * pflRate)
```

AST · строки 392–409

```
394 Если (pflRate == NULL)
396   Возвращает E_POINTER
399 Объявляет — FScopeLock Lock(&CriticalSection);
401 Если (!StreamSink.IsValid())
403   Возвращает MF_E_SHUTDOWN
406 Записывает в *pflRate значение (eDirection == MFRATE_FORWARD) ? FLT_MAX : FLT_MIN
408 Возвращает S_OK
```

<a id="sym-474481"></a>

## FWmfMediaSink::GetSlowestRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 412 · function

```
STDMETHODIMP FWmfMediaSink::GetSlowestRate(MFRATE_DIRECTION eDirection,BOOL fThin,_Out_ float * pflRate)
```

AST · строки 412–429

```
414 Если (pflRate == NULL)
416   Возвращает E_POINTER
419 Объявляет — FScopeLock Lock(&CriticalSection);
421 Если (!StreamSink.IsValid())
423   Возвращает MF_E_SHUTDOWN
426 Записывает в *pflRate значение 0.0
428 Возвращает S_OK
```

<a id="sym-474482"></a>

## FWmfMediaSink::IsRateSupported

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 432 · function

```
STDMETHODIMP FWmfMediaSink::IsRateSupported(BOOL fThin,float flRate,__RPC__inout_opt float * pflNearestSupportedRate)
```

AST · строки 432–442

```
434 Объявляет — FScopeLock Lock(&CriticalSection);
436 Если (!StreamSink.IsValid())
438   Возвращает MF_E_SHUTDOWN
441 Возвращает S_OK
```

<a id="sym-474483"></a>

## STDMETHODIMP_

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 448 · function

```
STDMETHODIMP_(ULONG)
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 448–451

```
450 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-474484"></a>

## FWmfMediaSink::QueryInterface

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 459 · function

```
STDMETHODIMP FWmfMediaSink::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 459–472

```
461 Объявляет — static const QITAB QITab[] = { QITABENT(FWmfMediaSink, IMFClockStateSink), QITABENT(FWmfMediaSink, IMFGetService), QITABENT(FWmfMediaSink, IMFMediaSink), QITABENT(FWmfMediaSink, IMFMediaSinkPreroll), QITABENT(FWmfMediaSink, IMFRateSupport), { 0 } };
471 Возвращает QISearch(this, QITab, RefID, Object)
```

<a id="sym-474485"></a>

## STDMETHODIMP_

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 479 · function

```
STDMETHODIMP_(ULONG)
```

Границы Ctags · строки 479–489

```
481 Объявляет — int32 CurrentRefCount = FPlatformAtomics::InterlockedDecrement(&RefCount);
483 Если (CurrentRefCount == 0)
485   Операция — delete this
488 Возвращает CurrentRefCount
```

<a id="sym-474486"></a>

## FWmfMediaSink::CreateDXGIManagerAndDevice

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.cpp, строка 492 · function

```
bool FWmfMediaSink::CreateDXGIManagerAndDevice()
```

AST · строки 492–597

```
494 Объявляет — HRESULT Result = S_OK;
496 Объявляет — UINT resetToken = 0;
498 Если (nullptr == DXGIManager)
500   Если (GDynamicRHI == nullptr)
502     Вызывает UE_LOGF(LogWmfMedia, Error, "Invalid Dynamic RHI")
503     Возвращает false
506   Объявляет — TRefCountPtr<IDXGIAdapter> DXGIAdapter;
507   Объявляет — ERHIInterfaceType RHIType = RHIGetInterfaceType();
510   Если (RHIType == ERHIInterfaceType::D3D11)
512     Записывает в Result значение MFCreateDXGIDeviceManager(&resetToken, &DXGIManager)
513     Если (FAILED(Result))
515       Вызывает UE_LOGF(LogWmfMedia, Error, "Unable to Create DXGI Device Manager: %ls", *WmfMedia::ResultToString(Result))
516       Возвращает false
519     Объявляет — ID3D11Device* PreExistingD3D11Device = GetID3D11DynamicRHI()->RHIGetDevice();
521     Объявляет — TComPtr<IDXGIDevice> DXGIDevice;
522     Вызывает PreExistingD3D11Device->QueryInterface(__uuidof(IDXGIDevice), (void**)&DXGIDevice)
524     Вызывает DXGIDevice->GetAdapter((IDXGIAdapter**)DXGIAdapter.GetInitReference())
526   Иначе
528     Вызывает DXGIManager.Reset()
529     Вызывает D3D11Device.Reset()
530     Вызывает UE_LOGF(LogWmfMedia, Verbose, "Dynamic RHI is not D3D11, skipping DX11 device creation for AV decoding")
531     Возвращает true
535   Объявляет — D3D_FEATURE_LEVEL FeatureLevel;
537   Объявляет — uint32 DeviceCreationFlags = 0;
539   Если (FParse::Param(FCommandLine::Get(), TEXT("d3ddebug")))
541     Обновляет DeviceCreationFlags операцией |= с D3D11_CREATE_DEVICE_DEBUG
545   Записывает в Result значение D3D11CreateDevice( DXGIAdapter, D3D_DRIVER_TYPE_UNKNOWN, nullptr, DeviceCreationFlags, nullptr, 0, D3D11_SDK_VERSION, &D3D11Device, &FeatureLevel, &D3DImmediateContext)
557   Если (FAILED(Result))
559     Вызывает UE_LOGF(LogWmfMedia, Error, "Unable to Create D3D11 Device: %ls", *WmfMedia::ResultToString(Result))
560     Возвращает false
563   Если (FeatureLevel < D3D_FEATURE_LEVEL_9_3)
565     Вызывает UE_LOGF(LogWmfMedia, Error, "Unable to Create D3D11 Device with feature level 9.3 or above")
566     Возвращает false
569   Записывает в Result значение DXGIManager->ResetDevice(D3D11Device, resetToken)
570   Если (FAILED(Result))
572     Вызывает UE_LOGF(LogWmfMedia, Error, "Unable to Reset D3D11 Device: %ls", *WmfMedia::ResultToString(Result))
573     Возвращает false
576   Объявляет — ID3D10Multithread* MultiThread = nullptr;
578   Вызывает D3D11Device->QueryInterface(__uuidof(ID3D10Multithread), (void**)&MultiThread)
579   Если (MultiThread)
581     Вызывает MultiThread->SetMultithreadProtected(true)
582     Вызывает MultiThread->Release()
584   Иначе
586     Вызывает UE_LOGF(LogWmfMedia, Error, "Unable to activate multi-threading on device: %p", D3D11Device.Get())
587     Возвращает false
590   Вызывает UE_LOGF(LogWmfMedia, Verbose, "D3D11 Device Created: %p", D3D11Device.Get())
591   Возвращает true
593 Иначе
595   Возвращает true
```

<a id="sym-474487"></a>

## FWmfMediaSink::FWmfMediaSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 29 · prototype

```
FWmfMediaSink::FWmfMediaSink()
```

[Разбор связанной реализации](symbols-0475.md#sym-474462)

Комментарий исходника

```
Default constructor.
```

<a id="sym-474488"></a>

## FWmfMediaSink::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 39 · prototype

```
bool FWmfMediaSink::Initialize(TComPtr<FWmfMediaStreamSink> InStreamSink)
```

[Разбор связанной реализации](symbols-0475.md#sym-474464)

Комментарий исходника

```
Initialize this sink.

@param InStreamSink The stream sink to use for the fixed stream.
@return true on success, false otherwise.
```

<a id="sym-474489"></a>

## FWmfMediaSink::OnClockPause

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 45 · prototype

```
STDMETHODIMP FWmfMediaSink::OnClockPause(MFTIME hnsSystemTime)
```

[Разбор связанной реализации](symbols-0475.md#sym-474465)

<a id="sym-474490"></a>

## FWmfMediaSink::OnClockRestart

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 46 · prototype

```
STDMETHODIMP FWmfMediaSink::OnClockRestart(MFTIME hnsSystemTime)
```

[Разбор связанной реализации](symbols-0475.md#sym-474466)

<a id="sym-474491"></a>

## FWmfMediaSink::OnClockSetRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 47 · prototype

```
STDMETHODIMP FWmfMediaSink::OnClockSetRate(MFTIME hnsSystemTime,float flRate)
```

[Разбор связанной реализации](symbols-0475.md#sym-474467)

<a id="sym-474492"></a>

## FWmfMediaSink::OnClockStart

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 48 · prototype

```
STDMETHODIMP FWmfMediaSink::OnClockStart(MFTIME hnsSystemTime,LONGLONG llClockStartOffset)
```

[Разбор связанной реализации](symbols-0475.md#sym-474468)

<a id="sym-474493"></a>

## FWmfMediaSink::OnClockStop

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 49 · prototype

```
STDMETHODIMP FWmfMediaSink::OnClockStop(MFTIME hnsSystemTime)
```

[Разбор связанной реализации](symbols-0475.md#sym-474469)

<a id="sym-474494"></a>

## FWmfMediaSink::GetService

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 55 · prototype

```
STDMETHODIMP FWmfMediaSink::GetService(__RPC__in REFGUID guidService,__RPC__in REFIID riid,__RPC__deref_out_opt LPVOID * ppvObject)
```

[Разбор связанной реализации](symbols-0475.md#sym-474470)

<a id="sym-474495"></a>

## FWmfMediaSink::AddStreamSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 61 · prototype

```
STDMETHODIMP FWmfMediaSink::AddStreamSink(DWORD dwStreamSinkIdentifier,__RPC__in_opt IMFMediaType * pMediaType,__RPC__deref_out_opt IMFStreamSink ** ppStreamSink)
```

[Разбор связанной реализации](symbols-0475.md#sym-474471)

<a id="sym-474496"></a>

## FWmfMediaSink::GetCharacteristics

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 62 · prototype

```
STDMETHODIMP FWmfMediaSink::GetCharacteristics(__RPC__out DWORD * pdwCharacteristics)
```

[Разбор связанной реализации](symbols-0475.md#sym-474472)

<a id="sym-474497"></a>

## FWmfMediaSink::GetPresentationClock

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 63 · prototype

```
STDMETHODIMP FWmfMediaSink::GetPresentationClock(__RPC__deref_out_opt IMFPresentationClock ** ppPresentationClock)
```

[Разбор связанной реализации](symbols-0475.md#sym-474473)

<a id="sym-474498"></a>

## FWmfMediaSink::GetStreamSinkById

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 64 · prototype

```
STDMETHODIMP FWmfMediaSink::GetStreamSinkById(DWORD dwIdentifier,__RPC__deref_out_opt IMFStreamSink ** ppStreamSink)
```

[Разбор связанной реализации](symbols-0475.md#sym-474474)

<a id="sym-474499"></a>

## FWmfMediaSink::GetStreamSinkByIndex

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 65 · prototype

```
STDMETHODIMP FWmfMediaSink::GetStreamSinkByIndex(DWORD dwIndex,__RPC__deref_out_opt IMFStreamSink ** ppStreamSink)
```

[Разбор связанной реализации](symbols-0475.md#sym-474475)

<a id="sym-474500"></a>

## FWmfMediaSink::GetStreamSinkCount

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 66 · prototype

```
STDMETHODIMP FWmfMediaSink::GetStreamSinkCount(__RPC__out DWORD * pcStreamSinkCount)
```

[Разбор связанной реализации](symbols-0475.md#sym-474476)

<a id="sym-474501"></a>

## FWmfMediaSink::RemoveStreamSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 67 · prototype

```
STDMETHODIMP FWmfMediaSink::RemoveStreamSink(DWORD dwStreamSinkIdentifier)
```

[Разбор связанной реализации](symbols-0475.md#sym-474477)

<a id="sym-474502"></a>

## FWmfMediaSink::SetPresentationClock

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 68 · prototype

```
STDMETHODIMP FWmfMediaSink::SetPresentationClock(__RPC__in_opt IMFPresentationClock * pPresentationClock)
```

[Разбор связанной реализации](symbols-0475.md#sym-474478)

<a id="sym-474503"></a>

## FWmfMediaSink::Shutdown

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 69 · prototype

```
STDMETHODIMP FWmfMediaSink::Shutdown()
```

[Разбор связанной реализации](symbols-0475.md#sym-474479)

<a id="sym-474504"></a>

## FWmfMediaSink::GetFastestRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 75 · prototype

```
STDMETHODIMP FWmfMediaSink::GetFastestRate(MFRATE_DIRECTION eDirection,BOOL fThin,_Out_ float * pflRate)
```

[Разбор связанной реализации](symbols-0475.md#sym-474480)

<a id="sym-474505"></a>

## FWmfMediaSink::GetSlowestRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 76 · prototype

```
STDMETHODIMP FWmfMediaSink::GetSlowestRate(MFRATE_DIRECTION eDirection,BOOL fThin,_Out_ float * pflRate)
```

[Разбор связанной реализации](symbols-0475.md#sym-474481)

<a id="sym-474506"></a>

## FWmfMediaSink::IsRateSupported

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 77 · prototype

```
STDMETHODIMP FWmfMediaSink::IsRateSupported(BOOL fThin,float flRate,__RPC__inout_opt float * pflNearestSupportedRate)
```

[Разбор связанной реализации](symbols-0475.md#sym-474482)

<a id="sym-474507"></a>

## FWmfMediaSink::AddRef

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 83 · prototype

```
ULONG FWmfMediaSink::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-474508"></a>

## FWmfMediaSink::QueryInterface

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 84 · prototype

```
STDMETHODIMP FWmfMediaSink::QueryInterface(REFIID RefID,void ** Object)
```

[Разбор связанной реализации](symbols-0475.md#sym-474484)

<a id="sym-474509"></a>

## FWmfMediaSink::Release

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 85 · prototype

```
ULONG FWmfMediaSink::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-474510"></a>

## FWmfMediaSink::GetImmediateContext

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 87 · function

```
ID3D11DeviceContext * FWmfMediaSink::GetImmediateContext() const
```

AST · строки 87–87

```
87 Возвращает D3DImmediateContext
```

<a id="sym-474511"></a>

## FWmfMediaSink::GetDevice

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 88 · function

```
ID3D11Device * FWmfMediaSink::GetDevice() const
```

AST · строки 88–88

```
88 Возвращает D3D11Device
```

<a id="sym-474512"></a>

## FWmfMediaSink::~FWmfMediaSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 93 · prototype

```
FWmfMediaSink::~FWmfMediaSink()
```

[Разбор связанной реализации](symbols-0475.md#sym-474463)

Комментарий исходника

```
Hidden destructor (this class is reference counted).
```

<a id="sym-474513"></a>

## FWmfMediaSink::CreateDXGIManagerAndDevice

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaSink.h, строка 95 · prototype

```
bool FWmfMediaSink::CreateDXGIManagerAndDevice()
```

[Разбор связанной реализации](symbols-0475.md#sym-474486)

<a id="sym-474514"></a>

## FWmfMediaStreamSink::Create

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 24 · function

```
bool FWmfMediaStreamSink::Create(const GUID & MajorType,TComPtr<FWmfMediaStreamSink> & OutSink)
```

AST · строки 24–37

```
26 Объявляет — TComPtr<FWmfMediaStreamSink> StreamSink = new FWmfMediaStreamSink(MajorType, 1);
27 Объявляет — TComPtr<FWmfMediaSink> MediaSink = new FWmfMediaSink();
29 Если (!MediaSink->Initialize(StreamSink))
31   Возвращает false
34 Записывает в OutSink значение StreamSink
36 Возвращает true
```

<a id="sym-474515"></a>

## FWmfMediaStreamSink::FWmfMediaStreamSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 43 · function

```
FWmfMediaStreamSink::FWmfMediaStreamSink(const GUID & InMajorType,DWORD InStreamId)
```

AST · строки 43–61

```
44 Инициализирует — : Owner(nullptr) , Decoder(nullptr) , RefCount(0) , StreamId(InStreamId) , StreamType(InMajorType) , ClockRate(-1.0f) , VideoSamplePool(nullptr) , VideoSampleQueue(nullptr) , NumRequestsInFlight(0) , NumRequestsInFlightWithSystem(0) , bSeekInProgress(false) , bScrubbingInProgress(false) , bSystemIsScrubbing(false) , bSegmentEnded(true) , bShowSubTypeErrorMessage(true)
60 Вызывает UE_LOGF(LogWmfMedia, Verbose, "StreamSink %p: Created with stream type %ls", this, *WmfMedia::MajorTypeToString(StreamType))
```

<a id="sym-474516"></a>

## FWmfMediaStreamSink::~FWmfMediaStreamSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 64 · function

```
FWmfMediaStreamSink::~FWmfMediaStreamSink()
```

AST · строки 64–69

```
66 Вызывает check(RefCount == 0)
68 Вызывает UE_LOGF(LogWmfMedia, Verbose, "StreamSink %p: Destroyed", this)
```

<a id="sym-474517"></a>

## FWmfMediaStreamSink::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 75 · function

```
bool FWmfMediaStreamSink::Initialize(FWmfMediaSink & InOwner)
```

AST · строки 75–90

```
77 Объявляет — FScopeLock Lock(&CriticalSection);
79 Объявляет — const HRESULT Result = ::MFCreateEventQueue(&EventQueue);
81 Если (FAILED(Result))
83   Вызывает UE_LOGF(LogWmfMedia, Verbose, "StreamSink %p: Failed to create event queue for stream sink: %ls", this, *WmfMedia::ResultToString(Result))
84   Возвращает false
87 Записывает в Owner значение &InOwner
89 Возвращает true
```

<a id="sym-474518"></a>

## FWmfMediaStreamSink::SetDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 92 · function

```
void FWmfMediaStreamSink::SetDecoder(WmfMediaDecoder * InDecoder)
```

Выполняет присваивание Decoder из InDecoder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в Decoder значение InDecoder
```

<a id="sym-474519"></a>

## FWmfMediaStreamSink::Pause

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 98 · function

```
HRESULT FWmfMediaStreamSink::Pause()
```

AST · строки 98–103

```
100 Объявляет — FScopeLock Lock(&CriticalSection);
101 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink::Pause")
102 Возвращает QueueEvent(MEStreamSinkPaused, GUID_NULL, S_OK, NULL)
```

<a id="sym-474520"></a>

## FWmfMediaStreamSink::Restart

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 106 · function

```
HRESULT FWmfMediaStreamSink::Restart()
```

AST · строки 106–118

```
108 Объявляет — HRESULT Result = QueueEvent(MEStreamSinkStarted, GUID_NULL, S_OK, NULL);
110 Если (FAILED(Result))
112   Возвращает Result
115 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p:Restart Request Sample", this)
117 Возвращает S_OK
```

<a id="sym-474521"></a>

## FWmfMediaStreamSink::Shutdown

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 121 · function

```
void FWmfMediaStreamSink::Shutdown()
```

AST · строки 121–132

```
123 Объявляет — FScopeLock Lock(&CriticalSection);
125 Если (EventQueue.IsValid())
127   Вызывает EventQueue->Shutdown()
128   Вызывает EventQueue.Reset()
131 Вызывает CurrentMediaType.Reset()
```

<a id="sym-474522"></a>

## FWmfMediaStreamSink::Start

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 135 · function

```
HRESULT FWmfMediaStreamSink::Start()
```

AST · строки 135–155

```
137 Объявляет — FScopeLock Lock(&CriticalSection);
139 Записывает в bScrubbingInProgress значение (ClockRate == 0.0f)
140 Записывает в bSystemIsScrubbing значение bScrubbingInProgress
142 Объявляет — HRESULT Result = QueueEvent(MEStreamSinkStarted, GUID_NULL, S_OK, NULL);
144 Если (FAILED(Result))
146   Возвращает Result
149 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p:Start Request Sample", this)
151 Записывает в bSegmentEnded значение false
152 Записывает в bSeekInProgress значение false
154 Возвращает S_OK
```

<a id="sym-474523"></a>

## FWmfMediaStreamSink::Stop

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 158 · function

```
HRESULT FWmfMediaStreamSink::Stop()
```

AST · строки 158–184

```
160 Объявляет — HRESULT Res;
161 Объявляет — TFunction<void()> TempAction;
163 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink::Stop")
165 Объявляет — FScopeLock Lock(&CriticalSection);
167 Обновляет NumRequestsInFlight операцией -= с NumRequestsInFlightWithSystem
168 Записывает в NumRequestsInFlightWithSystem значение 0
170 Записывает в Res значение QueueEvent(MEStreamSinkStopped, GUID_NULL, S_OK, NULL)
172 Если ((NumRequestsInFlight == 0) && OnIdleAction)
174   Записывает в TempAction значение MoveTemp(OnIdleAction)
178 Если (TempAction)
180   Вызывает TempAction()
183 Возвращает Res
```

<a id="sym-474524"></a>

## FWmfMediaStreamSink::GetService

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 189 · function

```
STDMETHODIMP FWmfMediaStreamSink::GetService(__RPC__in REFGUID guidService,__RPC__in REFIID riid,__RPC__deref_out_opt LPVOID * ppvObject)
```

Возвращает результат Owner->GetService с аргументами guidService, riid, ppvObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает Owner->GetService(guidService, riid, ppvObject)
```

<a id="sym-474525"></a>

## FWmfMediaStreamSink::BeginGetEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 198 · function

```
STDMETHODIMP FWmfMediaStreamSink::BeginGetEvent(IMFAsyncCallback * pCallback,IUnknown * pState)
```

AST · строки 198–208

```
200 Объявляет — FScopeLock Lock(&CriticalSection);
202 Если (!EventQueue.IsValid())
204   Возвращает MF_E_SHUTDOWN
207 Возвращает EventQueue->BeginGetEvent(pCallback, pState)
```

<a id="sym-474526"></a>

## FWmfMediaStreamSink::EndGetEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 211 · function

```
STDMETHODIMP FWmfMediaStreamSink::EndGetEvent(IMFAsyncResult * pResult,IMFMediaEvent ** ppEvent)
```

AST · строки 211–233

```
213 Объявляет — FScopeLock Lock(&CriticalSection);
215 Если (!EventQueue.IsValid())
217   Возвращает MF_E_SHUTDOWN
220 Объявляет — HRESULT Result = EventQueue->EndGetEvent(pResult, ppEvent);
222 Если (Result == S_OK)
224   Объявляет — MediaEventType Type;
225   Вызывает (*ppEvent)->GetType(&Type)
226   Если (Type == MEStreamSinkRequestSample)
228     Операция — ++NumRequestsInFlightWithSystem
232 Возвращает Result
```

<a id="sym-474527"></a>

## FWmfMediaStreamSink::GetEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 236 · function

```
STDMETHODIMP FWmfMediaStreamSink::GetEvent(DWORD dwFlags,IMFMediaEvent ** ppEvent)
```

AST · строки 236–264

```
238 Объявляет — TComPtr<IMFMediaEventQueue> TempQueue;
240 Объявляет — FScopeLock Lock(&CriticalSection);
242 Если (!EventQueue.IsValid())
244   Возвращает MF_E_SHUTDOWN
247 Записывает в TempQueue значение EventQueue
250 Объявляет — HRESULT Result = TempQueue->GetEvent(dwFlags, ppEvent);
252 Если (Result == S_OK)
254   Объявляет — MediaEventType Type;
255   Вызывает (*ppEvent)->GetType(&Type)
256   Если (Type == MEStreamSinkRequestSample)
258     Объявляет — FScopeLock Lock(&CriticalSection);
259     Операция — ++NumRequestsInFlightWithSystem
263 Возвращает Result
```

<a id="sym-474528"></a>

## FWmfMediaStreamSink::QueueEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 267 · function

```
STDMETHODIMP FWmfMediaStreamSink::QueueEvent(MediaEventType met,REFGUID extendedType,HRESULT hrStatus,const PROPVARIANT * pvValue)
```

AST · строки 267–277

```
269 Объявляет — FScopeLock Lock(&CriticalSection);
271 Если (!EventQueue.IsValid())
273   Возвращает MF_E_SHUTDOWN
276 Возвращает EventQueue->QueueEventParamVar(met, extendedType, hrStatus, pvValue)
```

<a id="sym-474529"></a>

## FWmfMediaStreamSink::GetCurrentMediaType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 283 · function

```
STDMETHODIMP FWmfMediaStreamSink::GetCurrentMediaType(_Outptr_ IMFMediaType ** ppMediaType)
```

AST · строки 283–306

```
285 Объявляет — FScopeLock Lock(&CriticalSection);
287 Если (ppMediaType == NULL)
289   Возвращает E_POINTER
292 Если (!EventQueue.IsValid())
294   Возвращает MF_E_SHUTDOWN
297 Если (!CurrentMediaType.IsValid())
299   Возвращает MF_E_NOT_INITIALIZED
302 Записывает в *ppMediaType значение CurrentMediaType
303 Вызывает (*ppMediaType)->AddRef()
305 Возвращает S_OK
```

<a id="sym-474530"></a>

## FWmfMediaStreamSink::GetMajorType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 309 · function

```
STDMETHODIMP FWmfMediaStreamSink::GetMajorType(__RPC__out GUID * pguidMajorType)
```

AST · строки 309–329

```
311 Если (pguidMajorType == NULL)
313   Возвращает E_POINTER
316 Объявляет — FScopeLock Lock(&CriticalSection);
318 Если (!EventQueue.IsValid())
320   Возвращает MF_E_SHUTDOWN
323 Если (!CurrentMediaType.IsValid())
325   Возвращает MF_E_NOT_INITIALIZED
328 Возвращает CurrentMediaType->GetGUID(MF_MT_MAJOR_TYPE, pguidMajorType)
```

<a id="sym-474531"></a>

## FWmfMediaStreamSink::GetMediaTypeByIndex

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 332 · function

```
STDMETHODIMP FWmfMediaStreamSink::GetMediaTypeByIndex(DWORD dwIndex,_Outptr_ IMFMediaType ** ppType)
```

AST · строки 332–383

```
334 Если (ppType == NULL)
336   Возвращает E_POINTER
339 Объявляет — FScopeLock Lock(&CriticalSection);
341 Если (!EventQueue.IsValid())
343   Возвращает MF_E_SHUTDOWN
347 Объявляет — TArray<TComPtr<IMFMediaType>> SupportedTypes = WmfMedia::GetSupportedMediaTypes(StreamType);
349 Если (!SupportedTypes.IsValidIndex(dwIndex))
351   Возвращает MF_E_NO_MORE_TYPES
354 Объявляет — TComPtr<IMFMediaType> SupportedType = SupportedTypes[dwIndex];
356 Если (!SupportedType.IsValid())
358   Возвращает MF_E_INVALIDMEDIATYPE
362 Объявляет — TComPtr<IMFMediaType> MediaType;
364 Объявляет — HRESULT Result = ::MFCreateMediaType(&MediaType);
366 Если (FAILED(Result))
368   Возвращает Result
371 Записывает в Result значение SupportedType->CopyAllItems(MediaType)
373 Если (FAILED(Result))
375   Возвращает Result
379 Записывает в *ppType значение MediaType
380 Вызывает (*ppType)->AddRef()
382 Возвращает S_OK
```

<a id="sym-474532"></a>

## FWmfMediaStreamSink::GetMediaTypeCount

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 386 · function

```
STDMETHODIMP FWmfMediaStreamSink::GetMediaTypeCount(__RPC__out DWORD * pdwTypeCount)
```

AST · строки 386–403

```
388 Если (pdwTypeCount == NULL)
390   Возвращает E_POINTER
393 Объявляет — FScopeLock Lock(&CriticalSection);
395 Если (!EventQueue.IsValid())
397   Возвращает MF_E_SHUTDOWN
400 Записывает в *pdwTypeCount значение (DWORD)WmfMedia::GetSupportedMediaTypes(StreamType).Num()
402 Возвращает S_OK
```

<a id="sym-474533"></a>

## FWmfMediaStreamSink::IsMediaTypeSupported

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 406 · function

```
STDMETHODIMP FWmfMediaStreamSink::IsMediaTypeSupported(IMFMediaType * pMediaType,_Outptr_opt_result_maybenull_ IMFMediaType ** ppMediaType)
```

AST · строки 406–468

```
408 Если (ppMediaType != NULL)
410   Записывает в *ppMediaType значение NULL
413 Если (pMediaType == NULL)
415   Возвращает E_POINTER
418 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p: Checking if media type is supported:\n%ls", this, *WmfMedia::DumpAttributes(*pMediaType))
420 Объявляет — FScopeLock Lock(&CriticalSection);
422 Если (!EventQueue.IsValid())
424   Возвращает MF_E_SHUTDOWN
428 Объявляет — GUID MajorType;
430 Объявляет — const HRESULT Result = pMediaType->GetGUID(MF_MT_MAJOR_TYPE, &MajorType);
432 Если (FAILED(Result))
434   Возвращает Result
438 Если (MajorType != StreamType)
440   Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p: Media type doesn't match stream type %ls", this, *WmfMedia::MajorTypeToString(StreamType))
441   Возвращает MF_E_INVALIDMEDIATYPE
445 Объявляет — const DWORD CompareFlagsData = MF_MEDIATYPE_EQUAL_MAJOR_TYPES | MF_MEDIATYPE_EQUAL_FORMAT_TYPES | MF_MEDIATYPE_EQUAL_FORMAT_DATA;
446 Объявляет — const DWORD CompareFlagsUserData = MF_MEDIATYPE_EQUAL_MAJOR_TYPES | MF_MEDIATYPE_EQUAL_FORMAT_TYPES | MF_MEDIATYPE_EQUAL_FORMAT_USER_DATA;
448 Перебор — for (const TComPtr<IMFMediaType>& MediaType : WmfMedia::GetSupportedMediaTypes(StreamType))
450   Если (!MediaType.IsValid())
452     Переходит к следующей итерации — continue;
455   Объявляет — DWORD OutFlags = 0;
456   Объявляет — const HRESULT Result = MediaType->IsEqual(pMediaType, &OutFlags);
458   Если (SUCCEEDED(Result) && (((OutFlags & CompareFlagsData) == CompareFlagsData) || ((OutFlags & CompareFlagsUserData) == CompareFlagsUserData)))
460     Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p: Media type is supported", this)
461     Возвращает S_OK
465 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p: Media type is not supported", this)
467 Возвращает MF_E_INVALIDMEDIATYPE
```

<a id="sym-474534"></a>

## FWmfMediaStreamSink::SetCurrentMediaType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 471 · function

```
STDMETHODIMP FWmfMediaStreamSink::SetCurrentMediaType(IMFMediaType * pMediaType)
```

AST · строки 471–500

```
473 Если (pMediaType == NULL)
475   Возвращает E_POINTER
478 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p: Setting current media type:\n%ls", this, *WmfMedia::DumpAttributes(*pMediaType))
480 Объявляет — FScopeLock Lock(&CriticalSection);
482 Если (!EventQueue.IsValid())
484   Возвращает MF_E_SHUTDOWN
487 Объявляет — const HRESULT Result = IsMediaTypeSupported(pMediaType, NULL);
489 Если (FAILED(Result))
491   Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p: Tried to set unsupported media type", this)
492   Возвращает Result
495 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p: Current media type set", this)
497 Записывает в CurrentMediaType значение pMediaType
499 Возвращает S_OK
```

<a id="sym-474535"></a>

## FWmfMediaStreamSink::Flush

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 506 · function

```
STDMETHODIMP FWmfMediaStreamSink::Flush()
```

AST · строки 506–516

```
508 Если (!EventQueue.IsValid())
510   Возвращает MF_E_SHUTDOWN
513 Вызывает VideoSampleQueue->RequestFlush()
515 Возвращает S_OK
```

<a id="sym-474536"></a>

## FWmfMediaStreamSink::GetIdentifier

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 519 · function

```
STDMETHODIMP FWmfMediaStreamSink::GetIdentifier(__RPC__out DWORD * pdwIdentifier)
```

AST · строки 519–534

```
521 Если (pdwIdentifier == NULL)
523   Возвращает E_POINTER
526 Если (!EventQueue.IsValid())
528   Возвращает MF_E_SHUTDOWN
531 Записывает в *pdwIdentifier значение StreamId
533 Возвращает S_OK
```

<a id="sym-474537"></a>

## FWmfMediaStreamSink::GetMediaSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 537 · function

```
STDMETHODIMP FWmfMediaStreamSink::GetMediaSink(__RPC__deref_out_opt IMFMediaSink ** ppMediaSink)
```

AST · строки 537–553

```
539 Если (ppMediaSink == NULL)
541   Возвращает E_POINTER
544 Если (!EventQueue.IsValid())
546   Возвращает MF_E_SHUTDOWN
549 Записывает в *ppMediaSink значение Owner
550 Вызывает (*ppMediaSink)->AddRef()
552 Возвращает S_OK
```

<a id="sym-474538"></a>

## FWmfMediaStreamSink::GetMediaTypeHandler

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 556 · function

```
STDMETHODIMP FWmfMediaStreamSink::GetMediaTypeHandler(__RPC__deref_out_opt IMFMediaTypeHandler ** ppHandler)
```

AST · строки 556–569

```
558 Если (ppHandler == NULL)
560   Возвращает E_POINTER
563 Если (!EventQueue.IsValid())
565   Возвращает MF_E_SHUTDOWN
568 Возвращает QueryInterface(IID_IMFMediaTypeHandler, (void**)ppHandler)
```

<a id="sym-474539"></a>

## FWmfMediaStreamSink::PlaceMarker

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 572 · function

```
STDMETHODIMP FWmfMediaStreamSink::PlaceMarker(MFSTREAMSINK_MARKER_TYPE eMarkerType,__RPC__in const PROPVARIANT * pvarMarkerValue,__RPC__in const PROPVARIANT * pvarContextValue)
```

AST · строки 572–607

```
574 Объявляет — FScopeLock Lock(&CriticalSection);
576 Если (!EventQueue.IsValid())
578   Возвращает MF_E_SHUTDOWN
581 Если (eMarkerType == MFSTREAMSINK_MARKER_ENDOFSEGMENT)
583   Записывает в bSegmentEnded значение true
587 Объявляет — PROPVARIANT* MarkerContext = new PROPVARIANT;
589 Если (pvarContextValue != NULL)
591   Объявляет — HRESULT Result = ::PropVariantCopy(MarkerContext, pvarContextValue);
593   Если (FAILED(Result))
595     Вызывает UE_LOGF(LogWmfMedia, Verbose, "StreamSink %p: Failed to copy marker context: %ls", this, *WmfMedia::ResultToString(Result))
596     Операция — delete MarkerContext
598     Возвращает Result
602 Вызывает QueueEvent(MEStreamSinkMarker, GUID_NULL, S_OK, MarkerContext)
603 Вызывает PropVariantClear(MarkerContext)
604 Операция — delete MarkerContext
606 Возвращает S_OK
```

<a id="sym-474540"></a>

## FWmfMediaStreamSink::OnSeekStarted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 610 · function

```
void FWmfMediaStreamSink::OnSeekStarted()
```

Выполняет присваивание bSeekInProgress из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 610–613

```
612 Записывает в bSeekInProgress значение true
```

<a id="sym-474541"></a>

## FWmfMediaStreamSink::OnSessionEnded

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 616 · function

```
void FWmfMediaStreamSink::OnSessionEnded()
```

AST · строки 616–635

```
618 Объявляет — TFunction<void()> TempAction;
620 Объявляет — FScopeLock Lock(&CriticalSection);
622 Обновляет NumRequestsInFlight операцией -= с NumRequestsInFlightWithSystem
623 Записывает в NumRequestsInFlightWithSystem значение 0
625 Если ((NumRequestsInFlight == 0) && OnIdleAction)
627   Записывает в TempAction значение MoveTemp(OnIdleAction)
631 Если (TempAction)
633   Вызывает TempAction()
```

<a id="sym-474542"></a>

## FWmfMediaStreamSink::OnRequestMoreData

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 638 · function

```
void FWmfMediaStreamSink::OnRequestMoreData()
```

AST · строки 638–656

```
640 Объявляет — FScopeLock Lock(&CriticalSection);
642 Если (!OnIdleAction)
650   Если (EventQueue.IsValid() && !bSegmentEnded && !IsVideoSampleQueueFull() && (!bSystemIsScrubbing || (bScrubbingInProgress && NumRequestsInFlight == 0)))
652     Вызывает QueueEvent(MEStreamSinkRequestSample, GUID_NULL, S_OK, NULL)
653     Операция — ++NumRequestsInFlight
```

<a id="sym-474543"></a>

## FWmfMediaStreamSink::ExecuteOnceNoPendingRequests

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 659 · function

```
bool FWmfMediaStreamSink::ExecuteOnceNoPendingRequests(TFunction<void ()> && ExecuteOnIdle)
```

AST · строки 659–673

```
661 Объявляет — FScopeLock Lock(&CriticalSection);
663 Если (NumRequestsInFlight == 0)
665   Возвращает false
668 Если (!OnIdleAction)
670   Записывает в OnIdleAction значение MoveTemp(ExecuteOnIdle)
672 Возвращает true
```

<a id="sym-474544"></a>

## FWmfMediaStreamSink::ProcessSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 676 · function

```
STDMETHODIMP FWmfMediaStreamSink::ProcessSample(__RPC__in_opt IMFSample * pSample)
```

AST · строки 676–759

```
678 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p: Process Sample", this)
680 Если (pSample == nullptr)
682   Возвращает E_POINTER
685 Объявляет — TFunction<void()> TempAction;
688 Объявляет — FScopeLock Lock(&CriticalSection);
690 Если (!EventQueue.IsValid())
692   Возвращает MF_E_SHUTDOWN
695 Записывает в NumRequestsInFlight значение FMath::Max(NumRequestsInFlight-1, 0)
696 Записывает в NumRequestsInFlightWithSystem значение FMath::Max(NumRequestsInFlightWithSystem-1, 0)
698 Объявляет — bool bIdleWaitInProgress = !!OnIdleAction;
700 Если (bIdleWaitInProgress && NumRequestsInFlight == 0)
702   Записывает в TempAction значение MoveTemp(OnIdleAction)
705 Если (!CurrentMediaType.IsValid())
707   Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink %p: Stream received a sample while not having a valid media type set", this)
708   Возвращает MF_E_INVALIDMEDIATYPE
712 Объявляет — LONGLONG Time = 0;
714 Объявляет — const HRESULT Result = pSample->GetSampleTime(&Time);
716 Если (FAILED(Result))
718   Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "Failed to get time from sink sample: %ls", *WmfMedia::ResultToString(Result))
719   Возвращает Result
723 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink::ProcessSample Sample time %f", FTimespan::FromMicroseconds(Time / 10).GetTotalSeconds())
725 Если (!bSeekInProgress)
727   Если (bScrubbingInProgress)
729     Записывает в bScrubbingInProgress значение false
732     Вызывает QueueEvent(MEStreamSinkScrubSampleComplete, GUID_NULL, S_OK, NULL)
735   Если (IsVideoSampleQueueFull())
738     Возвращает MF_E_INVALID_STATE_TRANSITION
742   Вызывает CopyTextureAndEnqueueSample(pSample)
744   Если (!bIdleWaitInProgress && !IsVideoSampleQueueFull() && ClockRate != 0.0f)
746     Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink::ProcessSample Request Sample2")
747     Вызывает QueueEvent(MEStreamSinkRequestSample, GUID_NULL, S_OK, NULL)
748     Операция — ++NumRequestsInFlight
753 Если (TempAction)
755   Вызывает TempAction()
758 Возвращает S_OK
```

<a id="sym-474545"></a>

## STDMETHODIMP_

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 765 · function

```
STDMETHODIMP_(ULONG)
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 765–768

```
767 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-474546"></a>

## FWmfMediaStreamSink::QueryInterface

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 776 · function

```
STDMETHODIMP FWmfMediaStreamSink::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 776–787

```
778 Объявляет — static const QITAB QITab[] = { QITABENT(FWmfMediaStreamSink, IMFGetService), QITABENT(FWmfMediaStreamSink, IMFMediaTypeHandler), QITABENT(FWmfMediaStreamSink, IMFStreamSink), { 0 } };
786 Возвращает QISearch(this, QITab, RefID, Object)
```

<a id="sym-474547"></a>

## STDMETHODIMP_

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 794 · function

```
STDMETHODIMP_(ULONG)
```

Границы Ctags · строки 794–804

```
796 Объявляет — int32 CurrentRefCount = FPlatformAtomics::InterlockedDecrement(&RefCount);
798 Если (CurrentRefCount == 0)
800   Операция — delete this
803 Возвращает CurrentRefCount
```

<a id="sym-474548"></a>

## FWmfMediaStreamSink::IsVideoSampleQueueFull

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 807 · function

```
bool FWmfMediaStreamSink::IsVideoSampleQueueFull() const
```

AST · строки 807–812

```
809 Объявляет — const int32 NumberOfQueueFrames = kMaxFramesInOutputQueue;
810 Объявляет — const int32 MinNumberOfQueueFrames = FMath::Min(NumberOfQueueFrames, FMediaPlayerQueueDepths::MaxVideoSinkDepth);
811 Возвращает ((VideoSampleQueue->Num() + NumRequestsInFlight) >= MinNumberOfQueueFrames)
```

<a id="sym-474549"></a>

## FWmfMediaStreamSink::CopyTextureAndEnqueueSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 815 · function

```
void FWmfMediaStreamSink::CopyTextureAndEnqueueSample(IMFSample * pSample)
```

AST · строки 815–1094

```
818 Если (!CurrentMediaType.IsValid())
820   Завершает вызов без значения
823 Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "StreamSink::CopyTextureAndEnqueueSample Queue Size: %d", VideoSampleQueue->Num())
825 Если (!IsSampleStillDesired())
827   Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "Sample is from previous sequence, dropping sample")
828   Завершает вызов без значения
831 Если (IsVideoSampleQueueFull())
833   Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "Queue is full, dropping sample")
834   Завершает вызов без значения
837 Объявляет — DWORD cBuffers = 0;
838 Объявляет — TComPtr<IMFMediaBuffer> pBuffer;
839 Объявляет — TComPtr<IMFDXGIBuffer> pDXGIBuffer;
840 Объявляет — UINT dwViewIndex = 0;
841 Объявляет — TComPtr<ID3D11Texture2D> pTexture2D;
843 Объявляет — HRESULT Result = pSample->GetBufferCount(&cBuffers);
844 Если (FAILED(Result))
846   Завершает вызов без значения
848 Если (1 == cBuffers)
850   Записывает в Result значение pSample->GetBufferByIndex(0, &pBuffer)
851   Если (FAILED(Result))
853     Завершает вызов без значения
857 Объявляет — UINT32 DimX;
858 Объявляет — UINT32 DimY;
859 Вызывает MFGetAttributeSize(CurrentMediaType, MF_MT_FRAME_SIZE, &DimX, &DimY)
861 Объявляет — MFVideoArea videoArea = {};
862 Записывает в Result значение CurrentMediaType->GetBlob(MF_MT_MINIMUM_DISPLAY_APERTURE, (UINT8*)&videoArea, sizeof(MFVideoArea), nullptr)
863 Если (FAILED(Result))
865   Записывает в Result значение CurrentMediaType->GetBlob(MF_MT_GEOMETRIC_APERTURE, (UINT8*)&videoArea, sizeof(MFVideoArea), nullptr)
866   Если (FAILED(Result))
868     Записывает в videoArea.OffsetX.fract значение 0
869     Записывает в videoArea.OffsetX.value значение 0
870     Записывает в videoArea.OffsetY.fract значение 0
871     Записывает в videoArea.OffsetY.value значение 0
872     Записывает в videoArea.Area.cx значение DimX
873     Записывает в videoArea.Area.cy значение DimY
878 Объявляет — LONGLONG SampleTime = 0;
879 Объявляет — LONGLONG SampleDuration = 0;
881 Вызывает pSample->GetSampleTime(&SampleTime)
882 Вызывает pSample->GetSampleDuration(&SampleDuration)
884 Объявляет — GUID Guid;
885 Если (SUCCEEDED(CurrentMediaType->GetGUID(MF_MT_SUBTYPE, &Guid)))
887   Объявляет — const TSharedRef<FWmfMediaHardwareVideoDecodingTextureSample, ESPMode::ThreadSafe> TextureSample = VideoSamplePool->AcquireShared();
889   Объявляет — GUID WrappedFormatGuid;
890   Если (SUCCEEDED(CurrentMediaType->GetGUID(UE_WMF_PrivateFormatGUID, &WrappedFormatGuid)))
892     Записывает в Guid значение WrappedFormatGuid
895   Объявляет — EPixelFormat PixelFormat = PF_Unknown;
896   Объявляет — EPixelFormat AlphaPixelFormat = PF_Unknown;
897   Объявляет — EMediaTextureSampleFormat MediaTextureSampleFormat = EMediaTextureSampleFormat::Undefined;
898   Объявляет — bool bIsDestinationTextureSRGB = false;
900   Если (Guid == MFVideoFormat_NV12)
902     Записывает в PixelFormat значение PF_NV12
903     Записывает в MediaTextureSampleFormat значение EMediaTextureSampleFormat::CharNV12
905   Иначе
905     Если (Guid == MFVideoFormat_ARGB32)
907       Записывает в PixelFormat значение PF_B8G8R8A8
908       Записывает в MediaTextureSampleFormat значение EMediaTextureSampleFormat::CharBGRA
910     Иначе
910       Если (Guid == MFVideoFormat_L8)
913         Записывает в MediaTextureSampleFormat значение EMediaTextureSampleFormat::DXT1
914         Записывает в PixelFormat значение PF_DXT1
915         Записывает в bIsDestinationTextureSRGB значение true
917       Иначе
917         Если (Guid == MFVideoFormat_L16)
920           Записывает в MediaTextureSampleFormat значение EMediaTextureSampleFormat::DXT5
921           Записывает в PixelFormat значение PF_DXT5
922           Записывает в bIsDestinationTextureSRGB значение true
924         Иначе
924           Если (Guid == MFVideoFormat_RGB8)
927             Записывает в MediaTextureSampleFormat значение EMediaTextureSampleFormat::YCoCg_DXT5
928             Записывает в PixelFormat значение PF_DXT5
930           Иначе
930             Если (Guid == MFVideoFormat_D16)
933               Записывает в MediaTextureSampleFormat значение EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4
934               Записывает в PixelFormat значение PF_DXT5
935               Записывает в AlphaPixelFormat значение PF_BC4
937             Иначе
939               Записывает в PixelFormat значение PF_A16B16G16R16
940               Записывает в MediaTextureSampleFormat значение EMediaTextureSampleFormat::Y416
944   Если ((Decoder != nullptr) && (Decoder->IsExternalBufferEnabled()))
947     Объявляет — TArray<uint8> ExternalBuffer;
948     Если (Decoder->GetExternalBuffer(ExternalBuffer, SampleTime) == false)
950       Вызывает UE_LOGF(LogWmfMedia, Error, "External buffer not found for time %f", FTimespan::FromMicroseconds(SampleTime / 10).GetTotalSeconds())
952       Завершает вызов без значения
956     Объявляет — LONG Pitch = 0;
957     Если (MediaTextureSampleFormat == EMediaTextureSampleFormat::DXT1)
959       Записывает в Pitch значение DimX * 2
961     Иначе
961       Если ((MediaTextureSampleFormat == EMediaTextureSampleFormat::DXT5) || (MediaTextureSampleFormat == EMediaTextureSampleFormat::YCoCg_DXT5) || (MediaTextureSampleFormat == EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4))
965         Записывает в Pitch значение DimX * 4
967       Иначе
969         Записывает в Pitch значение ExternalBuffer.Num() / DimY
973     Вызывает TextureSample->InitializeExternal(&ExternalBuffer, FIntPoint(DimX, DimY), FIntPoint(DimX, DimY), MediaTextureSampleFormat, Pitch, AdjustTimeStamp(FTimespan::FromMicroseconds(SampleTime / 10), EMediaTrackType::Video), FTimespan::FromMicroseconds(SampleDuration / 10))
979     Вызывает TextureSample->SetPixelFormat(PixelFormat)
980     Вызывает TextureSample->SetIsDestinationTextureSRGB(bIsDestinationTextureSRGB)
981     Вызывает TextureSample->SetAlphaTexture(AlphaPixelFormat)
982     Вызывает VideoSampleQueue->Enqueue(TextureSample)
983     Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "Enqueued external buffer onto VideoSampleQueue.")
985   Иначе
988     Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D11)
990       Записывает в Result значение pBuffer->QueryInterface(__uuidof(IMFDXGIBuffer), (LPVOID*)&pDXGIBuffer)
991       Если (FAILED(Result))
993         Завершает вызов без значения
996       Записывает в Result значение pDXGIBuffer->GetResource(__uuidof(ID3D11Texture2D), (LPVOID*)&pTexture2D)
997       Если (FAILED(Result))
999         Завершает вызов без значения
1002       Записывает в Result значение pDXGIBuffer->GetSubresourceIndex(&dwViewIndex)
1003       Если (FAILED(Result))
1005         Завершает вызов без значения
1008       Объявляет — ID3D11Texture2D* SharedTexture = TextureSample->InitializeSourceTexture( Owner->GetDevice(), AdjustTimeStamp(FTimespan::FromMicroseconds(SampleTime / 10), EMediaTrackType::Video), FTimespan::FromMicroseconds(SampleDuration / 10), FIntPoint(videoArea.Area.cx, videoArea.Area.cy), PixelFormat, MediaTextureSampleFormat);
1016       Если (!SharedTexture)
1018         Завершает вызов без значения
1021       Объявляет — D3D11_BOX SrcBox;
1022       Записывает в SrcBox.left значение 0
1023       Записывает в SrcBox.top значение 0
1024       Записывает в SrcBox.front значение 0
1025       Записывает в SrcBox.right значение videoArea.Area.cx
1026       Записывает в SrcBox.bottom значение videoArea.Area.cy
1027       Записывает в SrcBox.back значение 1
1029       Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "CopySubresourceRegion() ViewIndex:%d Time:%f", dwViewIndex, FTimespan::FromMicroseconds(SampleTime / 10).GetTotalSeconds())
1031       Объявляет — TComPtr<IDXGIKeyedMutex> KeyedMutex;
1032       Вызывает SharedTexture->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)&KeyedMutex)
1034       Если (KeyedMutex)
1037         Если (KeyedMutex->AcquireSync(0, 0) == S_OK)
1039           Вызывает Owner->GetImmediateContext()->CopySubresourceRegion(SharedTexture, 0, 0, 0, 0, pTexture2D, dwViewIndex, &SrcBox)
1043           Вызывает KeyedMutex->ReleaseSync(1)
1044           Вызывает VideoSampleQueue->Enqueue(TextureSample)
1045           Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "Enqueued onto VideoSampleQueue.")
1049     Иначе
1053       Объявляет — DWORD BufferSize = 0;
1054       Если (pBuffer->GetCurrentLength(&BufferSize) != S_OK)
1056         Завершает вызов без значения
1059       Объявляет — uint8* Data = nullptr;
1060       Если (pBuffer->Lock(&Data, NULL, NULL) == S_OK)
1063         Объявляет — int SampleDimY;
1064         Если (PixelFormat == PF_NV12)
1066           Записывает в SampleDimY значение (DimY * 3) / 2
1068         Иначе
1070           Записывает в SampleDimY значение DimY
1073         Объявляет — uint32 Pitch = (DimX / GPixelFormats[PixelFormat].BlockSizeX) * GPixelFormats[PixelFormat].BlockBytes;
1074         Вызывает TextureSample->Initialize(Data, BufferSize, FIntPoint(DimX, SampleDimY), FIntPoint(videoArea.Area.cx, videoArea.Area.cy), MediaTextureSampleFormat, Pitch, AdjustTimeStamp(FTimespan::FromMicroseconds(SampleTime / 10), EMediaTrackType::Video), FTimespan::FromMicroseconds(SampleDuration / 10))
1075         Вызывает pBuffer->Unlock()
1077         Вызывает TextureSample->SetPixelFormat(PixelFormat)
1079         Вызывает VideoSampleQueue->Enqueue(TextureSample)
1080         Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "Enqueued onto VideoSampleQueue.")
1086 Иначе
1088   Если (bShowSubTypeErrorMessage)
1090     Вызывает UE_LOGF(LogWmfMedia, Log, "StreamSink %p: Unable to query MF_MT_SUBTYPE GUID of current media type", this)
1091     Записывает в bShowSubTypeErrorMessage значение false
```

<a id="sym-474550"></a>

## FWmfMediaStreamSink::SetMediaSamplePoolAndQueue

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 1097 · function

```
void FWmfMediaStreamSink::SetMediaSamplePoolAndQueue(TSharedPtr<FWmfMediaHardwareVideoDecodingTextureSamplePool> & InVideoSamplePool,TMediaSampleQueue<IMediaTextureSample> * InVideoSampleQueue,TFunction<FMediaTimeStamp (FTimespan,EMediaTrackType)> && InAdjustTimeStamp,TFunction<bool ()> && InIsSampleStillDesired)
```

AST · строки 1097–1108

```
1103 Объявляет — FScopeLock Lock(&CriticalSection);
1104 Записывает в VideoSamplePool значение InVideoSamplePool
1105 Записывает в VideoSampleQueue значение InVideoSampleQueue
1106 Записывает в AdjustTimeStamp значение MoveTemp(InAdjustTimeStamp)
1107 Записывает в IsSampleStillDesired значение MoveTemp(InIsSampleStillDesired)
```

<a id="sym-474551"></a>

## FWmfMediaStreamSink::SetClockRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.cpp, строка 1111 · function

```
void FWmfMediaStreamSink::SetClockRate(float InClockRate)
```

AST · строки 1111–1124

```
1113 Объявляет — FScopeLock Lock(&CriticalSection);
1115 Записывает в ClockRate значение InClockRate
1117 Если (ClockRate != 0.0f)
1119   Записывает в bScrubbingInProgress значение false
1120   Записывает в bSystemIsScrubbing значение false
1123 Вызывает QueueEvent(MEStreamSinkRateChanged, GUID_NULL, S_OK, NULL)
```

<a id="sym-474552"></a>

## FWmfMediaStreamSink::Create

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 43 · prototype

```
bool FWmfMediaStreamSink::Create(const GUID & MajorType,TComPtr<FWmfMediaStreamSink> & OutSink)
```

[Разбор связанной реализации](symbols-0475.md#sym-474514)

Комментарий исходника

```
Creates a stream sink for the specified major type.

@param MajorType The sink's major type.
@param OutSink Will contain the created sink.
@return true on success, false otherwise.
```

<a id="sym-474553"></a>

## FWmfMediaStreamSink::FWmfMediaStreamSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 53 · prototype

```
FWmfMediaStreamSink::FWmfMediaStreamSink(const GUID & InMajorType,DWORD InStreamId)
```

[Разбор связанной реализации](symbols-0475.md#sym-474515)

Комментарий исходника

```
Create and initialize a new instance.

@param InMajorType The sink's major media type, i.e. audio or video.
@param InStreamId The sink's identifier.
```

<a id="sym-474554"></a>

## FWmfMediaStreamSink::Initialize

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 64 · prototype

```
bool FWmfMediaStreamSink::Initialize(FWmfMediaSink & InOwner)
```

[Разбор связанной реализации](symbols-0475.md#sym-474517)

Комментарий исходника

```
Initialize this sink.

@param InOwner The media sink that owns this stream sink.
@return true on success, false otherwise.
@see Shutdown
```

<a id="sym-474555"></a>

## FWmfMediaStreamSink::SetDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 71 · prototype

```
void FWmfMediaStreamSink::SetDecoder(WmfMediaDecoder * InDecoder)
```

[Разбор связанной реализации](symbols-0475.md#sym-474518)

Комментарий исходника

```
Call this to set which decoder we belong to.

@param InDecoder
```

<a id="sym-474556"></a>

## FWmfMediaStreamSink::Pause

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 81 · prototype

```
HRESULT FWmfMediaStreamSink::Pause()
```

[Разбор связанной реализации](symbols-0475.md#sym-474519)

Комментарий исходника

```
Pause the stream.

This method is called by the owner media sink.

@return Result code.
@see Preroll, Restart, Start, Stop
```

<a id="sym-474557"></a>

## FWmfMediaStreamSink::Restart

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 91 · prototype

```
HRESULT FWmfMediaStreamSink::Restart()
```

[Разбор связанной реализации](symbols-0475.md#sym-474520)

Комментарий исходника

```
Restart the stream.

This method is called by the owner media sink.

@return Result code.
@see Pause, Preroll, Start, Stop
```

<a id="sym-474558"></a>

## FWmfMediaStreamSink::Shutdown

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 98 · prototype

```
void FWmfMediaStreamSink::Shutdown()
```

[Разбор связанной реализации](symbols-0475.md#sym-474521)

Комментарий исходника

```
Shut down this sink.

@see Initialize
```

<a id="sym-474559"></a>

## FWmfMediaStreamSink::Start

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 108 · prototype

```
HRESULT FWmfMediaStreamSink::Start()
```

[Разбор связанной реализации](symbols-0475.md#sym-474522)

Комментарий исходника

```
Start the sink.

This method is called by the owner media sink.

@return Result code.
@see Pause, Preroll, Restart, Stop
```

<a id="sym-474560"></a>

## FWmfMediaStreamSink::Stop

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 118 · prototype

```
HRESULT FWmfMediaStreamSink::Stop()
```

[Разбор связанной реализации](symbols-0475.md#sym-474523)

Комментарий исходника

```
Stop the stream.

This method is called by the owner media sink.

@return Result code.
@see Pause, Preroll, Restart, Start
```

<a id="sym-474561"></a>

## FWmfMediaStreamSink::GetService

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 124 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::GetService(__RPC__in REFGUID guidService,__RPC__in REFIID riid,__RPC__deref_out_opt LPVOID * ppvObject)
```

[Разбор связанной реализации](symbols-0475.md#sym-474524)

<a id="sym-474562"></a>

## FWmfMediaStreamSink::BeginGetEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 130 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::BeginGetEvent(IMFAsyncCallback * pCallback,IUnknown * pState)
```

[Разбор связанной реализации](symbols-0475.md#sym-474525)

<a id="sym-474563"></a>

## FWmfMediaStreamSink::EndGetEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 131 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::EndGetEvent(IMFAsyncResult * pResult,IMFMediaEvent ** ppEvent)
```

[Разбор связанной реализации](symbols-0475.md#sym-474526)

<a id="sym-474564"></a>

## FWmfMediaStreamSink::GetEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 132 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::GetEvent(DWORD dwFlags,IMFMediaEvent ** ppEvent)
```

[Разбор связанной реализации](symbols-0475.md#sym-474527)

<a id="sym-474565"></a>

## FWmfMediaStreamSink::QueueEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 133 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::QueueEvent(MediaEventType met,REFGUID extendedType,HRESULT hrStatus,const PROPVARIANT * pvValue)
```

[Разбор связанной реализации](symbols-0475.md#sym-474528)

<a id="sym-474566"></a>

## FWmfMediaStreamSink::GetCurrentMediaType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 139 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::GetCurrentMediaType(_Outptr_ IMFMediaType ** ppMediaType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474529)

<a id="sym-474567"></a>

## FWmfMediaStreamSink::GetMajorType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 140 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::GetMajorType(__RPC__out GUID * pguidMajorType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474530)

<a id="sym-474568"></a>

## FWmfMediaStreamSink::GetMediaTypeByIndex

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 141 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::GetMediaTypeByIndex(DWORD dwIndex,_Outptr_ IMFMediaType ** ppType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474531)

<a id="sym-474569"></a>

## FWmfMediaStreamSink::GetMediaTypeCount

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 142 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::GetMediaTypeCount(__RPC__out DWORD * pdwTypeCount)
```

[Разбор связанной реализации](symbols-0475.md#sym-474532)

<a id="sym-474570"></a>

## FWmfMediaStreamSink::IsMediaTypeSupported

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 143 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::IsMediaTypeSupported(IMFMediaType * pMediaType,_Outptr_opt_result_maybenull_ IMFMediaType ** ppMediaType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474533)

<a id="sym-474571"></a>

## FWmfMediaStreamSink::SetCurrentMediaType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 144 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::SetCurrentMediaType(IMFMediaType * pMediaType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474534)

<a id="sym-474572"></a>

## FWmfMediaStreamSink::Flush

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 150 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::Flush()
```

[Разбор связанной реализации](symbols-0475.md#sym-474535)

<a id="sym-474573"></a>

## FWmfMediaStreamSink::GetIdentifier

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 151 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::GetIdentifier(__RPC__out DWORD * pdwIdentifier)
```

[Разбор связанной реализации](symbols-0475.md#sym-474536)

<a id="sym-474574"></a>

## FWmfMediaStreamSink::GetMediaSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 152 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::GetMediaSink(__RPC__deref_out_opt IMFMediaSink ** ppMediaSink)
```

[Разбор связанной реализации](symbols-0475.md#sym-474537)

<a id="sym-474575"></a>

## FWmfMediaStreamSink::GetMediaTypeHandler

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 153 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::GetMediaTypeHandler(__RPC__deref_out_opt IMFMediaTypeHandler ** ppHandler)
```

[Разбор связанной реализации](symbols-0475.md#sym-474538)

<a id="sym-474576"></a>

## FWmfMediaStreamSink::PlaceMarker

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 154 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::PlaceMarker(MFSTREAMSINK_MARKER_TYPE eMarkerType,__RPC__in const PROPVARIANT * pvarMarkerValue,__RPC__in const PROPVARIANT * pvarContextValue)
```

[Разбор связанной реализации](symbols-0475.md#sym-474539)

<a id="sym-474577"></a>

## FWmfMediaStreamSink::ProcessSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 155 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::ProcessSample(__RPC__in_opt IMFSample * pSample)
```

[Разбор связанной реализации](symbols-0475.md#sym-474544)

<a id="sym-474578"></a>

## FWmfMediaStreamSink::AddRef

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 161 · prototype

```
ULONG FWmfMediaStreamSink::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-474579"></a>

## FWmfMediaStreamSink::QueryInterface

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 162 · prototype

```
STDMETHODIMP FWmfMediaStreamSink::QueryInterface(REFIID RefID,void ** Object)
```

[Разбор связанной реализации](symbols-0475.md#sym-474546)

<a id="sym-474580"></a>

## FWmfMediaStreamSink::Release

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 163 · prototype

```
ULONG FWmfMediaStreamSink::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-474581"></a>

## FWmfMediaStreamSink::SetClockRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 170 · prototype

```
void FWmfMediaStreamSink::SetClockRate(float InClockRate)
```

[Разбор связанной реализации](symbols-0475.md#sym-474551)

Комментарий исходника

```
Set current clock rate

@param InClockRate Clock Rate
```

<a id="sym-474582"></a>

## FWmfMediaStreamSink::SetMediaSamplePoolAndQueue

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 179 · prototype

```
void FWmfMediaStreamSink::SetMediaSamplePoolAndQueue(TSharedPtr<FWmfMediaHardwareVideoDecodingTextureSamplePool> & InVideoSamplePool,TMediaSampleQueue<IMediaTextureSample> * InVideoSampleQueue,TFunction<FMediaTimeStamp (FTimespan,EMediaTrackType)> && InAdjustTimeStamp,TFunction<bool ()> && InIsSampleStillDesired)
```

[Разбор связанной реализации](symbols-0475.md#sym-474550)

Комментарий исходника

```
Set media sample pool and queue

@param InVideoSamplePool sample pool to get sample from
@param InVideoSampleQueue Sample queue to fill
@param InSequenceIndex Pointer to current sequence index value
```

<a id="sym-474583"></a>

## FWmfMediaStreamSink::OnRequestMoreData

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 184 · prototype

```
void FWmfMediaStreamSink::OnRequestMoreData()
```

[Разбор связанной реализации](symbols-0475.md#sym-474542)

Комментарий исходника

```
Request more data being delivered to video output queue
```

<a id="sym-474584"></a>

## FWmfMediaStreamSink::OnSeekStarted

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 189 · prototype

```
void FWmfMediaStreamSink::OnSeekStarted()
```

[Разбор связанной реализации](symbols-0475.md#sym-474540)

Комментарий исходника

```
Notify instance that a seek logically started
```

<a id="sym-474585"></a>

## FWmfMediaStreamSink::OnSessionEnded

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 192 · prototype

```
void FWmfMediaStreamSink::OnSessionEnded()
```

[Разбор связанной реализации](symbols-0475.md#sym-474541)

<a id="sym-474586"></a>

## FWmfMediaStreamSink::ExecuteOnceNoPendingRequests

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 197 · prototype

```
bool FWmfMediaStreamSink::ExecuteOnceNoPendingRequests(TFunction<void ()> && ExecuteOnIdle)
```

[Разбор связанной реализации](symbols-0475.md#sym-474543)

Комментарий исходника

```
Register lambda to execute (once) as soon as any pending requests are done (if any are pending)
```

<a id="sym-474587"></a>

## FWmfMediaStreamSink::~FWmfMediaStreamSink

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 202 · prototype

```
FWmfMediaStreamSink::~FWmfMediaStreamSink()
```

[Разбор связанной реализации](symbols-0475.md#sym-474516)

Комментарий исходника

```
Hidden destructor (this class is reference counted).
```

<a id="sym-474588"></a>

## FWmfMediaStreamSink::CopyTextureAndEnqueueSample

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 209 · prototype

```
void FWmfMediaStreamSink::CopyTextureAndEnqueueSample(IMFSample * pSample)
```

[Разбор связанной реализации](symbols-0475.md#sym-474549)

Комментарий исходника

```
Copy decoder texture to shared texture and enqueue the sample

@param pSample Sample from decoder
```

<a id="sym-474589"></a>

## FWmfMediaStreamSink::IsVideoSampleQueueFull

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaStreamSink.h, строка 215 · prototype

```
bool FWmfMediaStreamSink::IsVideoSampleQueueFull() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474548)

Комментарий исходника

```
Check if video sample queue is full
@return true when Video Sample Queue is full.
```

<a id="sym-474590"></a>

## WmfMediaTopologyLoader::EnableHardwareAcceleration

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaTopologyLoader.cpp, строка 13 · function

```
bool WmfMediaTopologyLoader::EnableHardwareAcceleration(const TComPtr<IMFTopology> & InTopology) const
```

AST · строки 13–21

```
15 Если (ResolveActivationNode(InTopology) == false)
17   Возвращает false
20 Возвращает SetHardwareAccelerationOnTransformNode(InTopology)
```

<a id="sym-474591"></a>

## WmfMediaTopologyLoader::ResolveActivationNode

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaTopologyLoader.cpp, строка 23 · function

```
bool WmfMediaTopologyLoader::ResolveActivationNode(const TComPtr<IMFTopology> & InTopology) const
```

AST · строки 23–99

```
25 Объявляет — WORD NodeCount = 0;
26 Вызывает InTopology->GetNodeCount(&NodeCount)
28 Цикл — for (int NodeIndex = 0; NodeIndex < NodeCount; NodeIndex++)
30   Объявляет — TComPtr<IMFTopologyNode> Node;
31   Вызывает InTopology->GetNode(NodeIndex, &Node)
33   Объявляет — MF_TOPOLOGY_TYPE NodeType;
34   Вызывает Node->GetNodeType(&NodeType)
36   Если (NodeType != MF_TOPOLOGY_OUTPUT_NODE)
38     Переходит к следующей итерации — continue;
41   Объявляет — TComPtr<IUnknown> UnknownObject;
42   Вызывает Node->GetObject(&UnknownObject)
44   Объявляет — TComPtr<IMFStreamSink> ExistingStreamSink;
45   Вызывает UnknownObject->QueryInterface(_uuidof(IMFStreamSink), (void**)&ExistingStreamSink)
48   Если (ExistingStreamSink)
50     Переходит к следующей итерации — continue;
54   Объявляет — TComPtr<IMFActivate> Activate;
55   Вызывает UnknownObject->QueryInterface(_uuidof(IMFActivate), (void**)&Activate)
57   Если (Activate)
59     Объявляет — TComPtr<IMFMediaSink> MediaSink;
60     Вызывает Activate->ActivateObject(IID_IMFMediaSink, (void**)&MediaSink)
62     Если (MediaSink)
64       Объявляет — UINT32 StreamID;
65       Если (Node->GetUINT32(MF_TOPONODE_STREAMID, &StreamID) != S_OK)
67         Записывает в StreamID значение 0
70       Объявляет — TComPtr<IMFStreamSink> StreamSink;
71       Вызывает MediaSink->GetStreamSinkById(StreamID, &StreamSink)
73       Если (StreamSink)
75         Вызывает Node->SetObject(StreamSink)
77       Иначе
79         Вызывает MediaSink->AddStreamSink(StreamID, nullptr, &StreamSink)
80         Если (StreamSink)
82           Вызывает Node->SetObject(StreamSink)
84         Иначе
86           Вызывает UE_LOGF(LogWmfMedia, Error, "Output Node not configured correctly")
87           Возвращает false
92   Иначе
94     Вызывает UE_LOGF(LogWmfMedia, Error, "Output node not IMFStreamSink nor IMFActivate")
95     Возвращает false
98 Возвращает true
```

<a id="sym-474592"></a>

## WmfMediaTopologyLoader::SetHardwareAccelerationOnTransformNode

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaTopologyLoader.cpp, строка 102 · function

```
bool WmfMediaTopologyLoader::SetHardwareAccelerationOnTransformNode(const TComPtr<IMFTopology> & InTopology) const
```

AST · строки 102–123

```
104 Объявляет — TComPtr<IMFTopologyNode> D3DManagerNode;
105 Объявляет — TComPtr<IMFDXGIDeviceManager> D3DManager;
106 Объявляет — TComPtr<IMFTransform> Transform;
108 Если (FindDeviceManager(InTopology, D3DManager, D3DManagerNode, Transform))
110   Объявляет — ULONG_PTR ptr = (ULONG_PTR)((IMFDXGIDeviceManager*)D3DManager);
111   Объявляет — HRESULT hr = Transform->ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, ptr);
112   Если (SUCCEEDED(hr))
114     Возвращает true
116   Иначе
116     Если (hr == E_FAIL)
118       Возвращает false
122 Возвращает false
```

<a id="sym-474593"></a>

## WmfMediaTopologyLoader::FindDeviceManager

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaTopologyLoader.cpp, строка 125 · function

```
bool WmfMediaTopologyLoader::FindDeviceManager(const TComPtr<IMFTopology> & InTopology,TComPtr<IMFDXGIDeviceManager> & OutDeviceManager,TComPtr<IMFTopologyNode> & OutD3DManagerNode,TComPtr<IMFTransform> & OutTransformNode) const
```

AST · строки 125–196

```
127 Объявляет — WORD NodeCount = 0;
128 Вызывает InTopology->GetNodeCount(&NodeCount)
130 Цикл — for (int NodeIndex = 0; NodeIndex < NodeCount; NodeIndex++)
132   Объявляет — TComPtr<IMFTopologyNode> Node;
133   Вызывает InTopology->GetNode(NodeIndex, &Node)
135   Объявляет — MF_TOPOLOGY_TYPE NodeType;
136   Вызывает Node->GetNodeType(&NodeType)
138   Если (NodeType == MF_TOPOLOGY_TRANSFORM_NODE)
140     Объявляет — TComPtr<IUnknown> Unknown;
141     Вызывает Node->GetObject(&Unknown)
143     Если (Unknown)
145       Объявляет — TComPtr<IMFTransform> Transform;
146       Вызывает Unknown->QueryInterface(IID_IMFTransform, (void**)&Transform)
147       Если (Transform)
149         Объявляет — TComPtr<IMFAttributes> Attributes;
150         Вызывает Transform->GetAttributes(&Attributes)
151         Если (Attributes)
153           Объявляет — UINT32 D3D11_Aware = 0;
154           Ветка препроцессора — #if (WINVER < _WIN32_WINNT_WIN8)
155             Объявляет — const GUID MF_SA_D3D11_AWARE = { 0x206b4fc8, 0xfcf9, 0x4c51, { 0xaf, 0xe3, 0x97, 0x64, 0x36, 0x9e, 0x33, 0xa0 } };
157           Если (Attributes->GetUINT32(MF_SA_D3D11_AWARE, &D3D11_Aware) == S_OK)
159             Объявляет — DWORD OutputCount = 0;
160             Вызывает Node->GetOutputCount(&OutputCount)
162             Объявляет — TComPtr<IMFTopologyNode> DeviceManagerNode;
163             Объявляет — DWORD DeviceManagerIndex = 0;
164             Вызывает Node->GetOutput(0, &DeviceManagerNode, &DeviceManagerIndex)
166             Объявляет — TComPtr<IMFDXGIDeviceManager> DeviceManager;
168             Объявляет — TComPtr<IUnknown> DeviceManagerUnknown;
169             Вызывает DeviceManagerNode->GetObject(&DeviceManagerUnknown)
171             Объявляет — TComPtr<IMFStreamSink> DeviceManagerStreamSink;
172             Вызывает DeviceManagerUnknown->QueryInterface(__uuidof(IMFStreamSink), (void**)&DeviceManagerStreamSink)
174             Если (DeviceManagerStreamSink.IsValid())
176               Объявляет — HRESULT hr = MFGetService(DeviceManagerStreamSink, MR_VIDEO_ACCELERATION_SERVICE, IID_PPV_ARGS(&DeviceManager));
178               Объявляет — ULONG_PTR ptr = (ULONG_PTR)((IMFDXGIDeviceManager*)DeviceManager);
180               Если (DeviceManager.IsValid())
182                 Записывает в OutDeviceManager значение DeviceManager
183                 Записывает в OutD3DManagerNode значение Node
184                 Записывает в OutTransformNode значение Transform
185                 Возвращает true
195 Возвращает false
```

<a id="sym-474594"></a>

## WmfMediaTopologyLoader::EnableHardwareAcceleration

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaTopologyLoader.h, строка 17 · prototype

```
bool WmfMediaTopologyLoader::EnableHardwareAcceleration(const TComPtr<IMFTopology> & InTopology) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474590)

<a id="sym-474595"></a>

## WmfMediaTopologyLoader::ResolveActivationNode

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaTopologyLoader.h, строка 21 · prototype

```
bool WmfMediaTopologyLoader::ResolveActivationNode(const TComPtr<IMFTopology> & InTopology) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474591)

<a id="sym-474596"></a>

## WmfMediaTopologyLoader::SetHardwareAccelerationOnTransformNode

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaTopologyLoader.h, строка 22 · prototype

```
bool WmfMediaTopologyLoader::SetHardwareAccelerationOnTransformNode(const TComPtr<IMFTopology> & InTopology) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474592)

<a id="sym-474597"></a>

## WmfMediaTopologyLoader::FindDeviceManager

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaTopologyLoader.h, строка 23 · prototype

```
bool WmfMediaTopologyLoader::FindDeviceManager(const TComPtr<IMFTopology> & InTopology,TComPtr<IMFDXGIDeviceManager> & OutDeviceManager,TComPtr<IMFTopologyNode> & OutD3DManagerNode,TComPtr<IMFTransform> & OutTransformNode) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474593)

<a id="sym-474598"></a>

## WmfMedia::InitializeSupportedTypes

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 162 · function

```
void WmfMedia::InitializeSupportedTypes()
```

AST · строки 162–238

```
164 Объявляет — static bool Initialized = false;
166 Если (Initialized)
168   Завершает вызов без значения
171 Записывает в Initialized значение true
174 Перебор — for (const FAudioFormat& Format : SupportedAudioFormats)
176   Перебор — for (UINT32 NumChannels : SupportedAudioChannels)
178     Объявляет — TComPtr<IMFMediaType> MediaType;
180     Если (FAILED(::MFCreateMediaType(&MediaType)) || FAILED(MediaType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio)) || FAILED(MediaType->SetGUID(MF_MT_SUBTYPE, *Format.SubType)) || FAILED(MediaType->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, TRUE)) || FAILED(MediaType->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, Format.BitsPerSample)) || FAILED(MediaType->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS, NumChannels)))
187       Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to initialize supported audio type: %ls, %i bits/sample, %i channels", *SubTypeToString(*Format.SubType), Format.BitsPerSample, NumChannels)
190     Вызывает SupportedAudioTypes.Add(MediaType)
196 Объявляет — TComPtr<IMFMediaType> MediaType;
198 Если (FAILED(::MFCreateMediaType(&MediaType)) || FAILED(MediaType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Binary)) || FAILED(MediaType->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, TRUE)))
202   Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to initialize supported binary types")
205 Вызывает SupportedBinaryTypes.Add(MediaType)
210 Объявляет — TComPtr<IMFMediaType> MediaType;
212 Если (FAILED(::MFCreateMediaType(&MediaType)) || FAILED(MediaType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_SAMI)) || FAILED(MediaType->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, TRUE)))
216   Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to initialize supported SAMI types")
219 Вызывает SupportedSamiTypes.Add(MediaType)
223 Перебор — for (GUID const* const Format : SupportedVideoFormats)
225   Объявляет — TComPtr<IMFMediaType> MediaType;
227   Если (FAILED(::MFCreateMediaType(&MediaType)) || FAILED(MediaType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video)) || FAILED(MediaType->SetGUID(MF_MT_SUBTYPE, *Format)) || FAILED(MediaType->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, TRUE)) || FAILED(MediaType->SetUINT32(MF_MT_INTERLACE_MODE, (UINT32)MFVideoInterlace_Progressive)))
233     Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to initialize supported video type: %ls", *SubTypeToString(*Format))
236   Вызывает SupportedVideoTypes.Add(MediaType)
```

<a id="sym-474599"></a>

## WmfMedia::AttributeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 247 · function

```
FString WmfMedia::AttributeToString(const GUID & Guid)
```

AST · строки 247–322

```
249 Если (Guid == MF_MT_MAJOR_TYPE)
249   Возвращает TEXT("MF_MT_MAJOR_TYPE")
250 Если (Guid == MF_MT_MAJOR_TYPE)
250   Возвращает TEXT("MF_MT_MAJOR_TYPE")
251 Если (Guid == MF_MT_SUBTYPE)
251   Возвращает TEXT("MF_MT_SUBTYPE")
252 Если (Guid == MF_MT_ALL_SAMPLES_INDEPENDENT)
252   Возвращает TEXT("MF_MT_ALL_SAMPLES_INDEPENDENT")
253 Если (Guid == MF_MT_FIXED_SIZE_SAMPLES)
253   Возвращает TEXT("MF_MT_FIXED_SIZE_SAMPLES")
254 Если (Guid == MF_MT_COMPRESSED)
254   Возвращает TEXT("MF_MT_COMPRESSED")
255 Если (Guid == MF_MT_SAMPLE_SIZE)
255   Возвращает TEXT("MF_MT_SAMPLE_SIZE")
256 Если (Guid == MF_MT_WRAPPED_TYPE)
256   Возвращает TEXT("MF_MT_WRAPPED_TYPE")
257 Если (Guid == MF_MT_AUDIO_NUM_CHANNELS)
257   Возвращает TEXT("MF_MT_AUDIO_NUM_CHANNELS")
258 Если (Guid == MF_MT_AUDIO_SAMPLES_PER_SECOND)
258   Возвращает TEXT("MF_MT_AUDIO_SAMPLES_PER_SECOND")
259 Если (Guid == MF_MT_AUDIO_FLOAT_SAMPLES_PER_SECOND)
259   Возвращает TEXT("MF_MT_AUDIO_FLOAT_SAMPLES_PER_SECOND")
260 Если (Guid == MF_MT_AUDIO_AVG_BYTES_PER_SECOND)
260   Возвращает TEXT("MF_MT_AUDIO_AVG_BYTES_PER_SECOND")
261 Если (Guid == MF_MT_AUDIO_BLOCK_ALIGNMENT)
261   Возвращает TEXT("MF_MT_AUDIO_BLOCK_ALIGNMENT")
262 Если (Guid == MF_MT_AUDIO_BITS_PER_SAMPLE)
262   Возвращает TEXT("MF_MT_AUDIO_BITS_PER_SAMPLE")
263 Если (Guid == MF_MT_AUDIO_VALID_BITS_PER_SAMPLE)
263   Возвращает TEXT("MF_MT_AUDIO_VALID_BITS_PER_SAMPLE")
264 Если (Guid == MF_MT_AUDIO_SAMPLES_PER_BLOCK)
264   Возвращает TEXT("MF_MT_AUDIO_SAMPLES_PER_BLOCK")
265 Если (Guid == MF_MT_AUDIO_CHANNEL_MASK)
265   Возвращает TEXT("MF_MT_AUDIO_CHANNEL_MASK")
266 Если (Guid == MF_MT_AUDIO_FOLDDOWN_MATRIX)
266   Возвращает TEXT("MF_MT_AUDIO_FOLDDOWN_MATRIX")
267 Если (Guid == MF_MT_AUDIO_WMADRC_PEAKREF)
267   Возвращает TEXT("MF_MT_AUDIO_WMADRC_PEAKREF")
268 Если (Guid == MF_MT_AUDIO_WMADRC_PEAKTARGET)
268   Возвращает TEXT("MF_MT_AUDIO_WMADRC_PEAKTARGET")
269 Если (Guid == MF_MT_AUDIO_WMADRC_AVGREF)
269   Возвращает TEXT("MF_MT_AUDIO_WMADRC_AVGREF")
270 Если (Guid == MF_MT_AUDIO_WMADRC_AVGTARGET)
270   Возвращает TEXT("MF_MT_AUDIO_WMADRC_AVGTARGET")
271 Если (Guid == MF_MT_AUDIO_PREFER_WAVEFORMATEX)
271   Возвращает TEXT("MF_MT_AUDIO_PREFER_WAVEFORMATEX")
272 Если (Guid == MF_MT_AAC_PAYLOAD_TYPE)
272   Возвращает TEXT("MF_MT_AAC_PAYLOAD_TYPE")
273 Если (Guid == MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION)
273   Возвращает TEXT("MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION")
274 Если (Guid == MF_MT_FRAME_SIZE)
274   Возвращает TEXT("MF_MT_FRAME_SIZE")
275 Если (Guid == MF_MT_FRAME_RATE)
275   Возвращает TEXT("MF_MT_FRAME_RATE")
276 Если (Guid == MF_MT_FRAME_RATE_RANGE_MAX)
276   Возвращает TEXT("MF_MT_FRAME_RATE_RANGE_MAX")
277 Если (Guid == MF_MT_FRAME_RATE_RANGE_MIN)
277   Возвращает TEXT("MF_MT_FRAME_RATE_RANGE_MIN")
278 Если (Guid == MF_MT_PIXEL_ASPECT_RATIO)
278   Возвращает TEXT("MF_MT_PIXEL_ASPECT_RATIO")
279 Если (Guid == MF_MT_DRM_FLAGS)
279   Возвращает TEXT("MF_MT_DRM_FLAGS")
280 Если (Guid == MF_MT_PAD_CONTROL_FLAGS)
280   Возвращает TEXT("MF_MT_PAD_CONTROL_FLAGS")
281 Если (Guid == MF_MT_SOURCE_CONTENT_HINT)
281   Возвращает TEXT("MF_MT_SOURCE_CONTENT_HINT")
282 Если (Guid == MF_MT_VIDEO_CHROMA_SITING)
282   Возвращает TEXT("MF_MT_VIDEO_CHROMA_SITING")
283 Если (Guid == MF_MT_INTERLACE_MODE)
283   Возвращает TEXT("MF_MT_INTERLACE_MODE")
284 Если (Guid == MF_MT_TRANSFER_FUNCTION)
284   Возвращает TEXT("MF_MT_TRANSFER_FUNCTION")
285 Если (Guid == MF_MT_VIDEO_PRIMARIES)
285   Возвращает TEXT("MF_MT_VIDEO_PRIMARIES")
286 Если (Guid == MF_MT_CUSTOM_VIDEO_PRIMARIES)
286   Возвращает TEXT("MF_MT_CUSTOM_VIDEO_PRIMARIES")
287 Если (Guid == MF_MT_YUV_MATRIX)
287   Возвращает TEXT("MF_MT_YUV_MATRIX")
288 Если (Guid == MF_MT_VIDEO_LIGHTING)
288   Возвращает TEXT("MF_MT_VIDEO_LIGHTING")
289 Если (Guid == MF_MT_VIDEO_NOMINAL_RANGE)
289   Возвращает TEXT("MF_MT_VIDEO_NOMINAL_RANGE")
290 Если (Guid == MF_MT_GEOMETRIC_APERTURE)
290   Возвращает TEXT("MF_MT_GEOMETRIC_APERTURE")
291 Если (Guid == MF_MT_MINIMUM_DISPLAY_APERTURE)
291   Возвращает TEXT("MF_MT_MINIMUM_DISPLAY_APERTURE")
292 Если (Guid == MF_MT_PAN_SCAN_APERTURE)
292   Возвращает TEXT("MF_MT_PAN_SCAN_APERTURE")
293 Если (Guid == MF_MT_PAN_SCAN_ENABLED)
293   Возвращает TEXT("MF_MT_PAN_SCAN_ENABLED")
294 Если (Guid == MF_MT_AVG_BITRATE)
294   Возвращает TEXT("MF_MT_AVG_BITRATE")
295 Если (Guid == MF_MT_AVG_BIT_ERROR_RATE)
295   Возвращает TEXT("MF_MT_AVG_BIT_ERROR_RATE")
296 Если (Guid == MF_MT_MAX_KEYFRAME_SPACING)
296   Возвращает TEXT("MF_MT_MAX_KEYFRAME_SPACING")
297 Если (Guid == MF_MT_DEFAULT_STRIDE)
297   Возвращает TEXT("MF_MT_DEFAULT_STRIDE")
298 Если (Guid == MF_MT_PALETTE)
298   Возвращает TEXT("MF_MT_PALETTE")
299 Если (Guid == MF_MT_USER_DATA)
299   Возвращает TEXT("MF_MT_USER_DATA")
300 Если (Guid == MF_MT_AM_FORMAT_TYPE)
300   Возвращает TEXT("MF_MT_AM_FORMAT_TYPE")
301 Если (Guid == MF_MT_MPEG_START_TIME_CODE)
301   Возвращает TEXT("MF_MT_MPEG_START_TIME_CODE")
302 Если (Guid == MF_MT_MPEG2_PROFILE)
302   Возвращает TEXT("MF_MT_MPEG2_PROFILE")
303 Если (Guid == MF_MT_MPEG2_LEVEL)
303   Возвращает TEXT("MF_MT_MPEG2_LEVEL")
304 Если (Guid == MF_MT_MPEG2_FLAGS)
304   Возвращает TEXT("MF_MT_MPEG2_FLAGS")
305 Если (Guid == MF_MT_MPEG_SEQUENCE_HEADER)
305   Возвращает TEXT("MF_MT_MPEG_SEQUENCE_HEADER")
306 Если (Guid == MF_MT_DV_AAUX_SRC_PACK_0)
306   Возвращает TEXT("MF_MT_DV_AAUX_SRC_PACK_0")
307 Если (Guid == MF_MT_DV_AAUX_CTRL_PACK_0)
307   Возвращает TEXT("MF_MT_DV_AAUX_CTRL_PACK_0")
308 Если (Guid == MF_MT_DV_AAUX_SRC_PACK_1)
308   Возвращает TEXT("MF_MT_DV_AAUX_SRC_PACK_1")
309 Если (Guid == MF_MT_DV_AAUX_CTRL_PACK_1)
309   Возвращает TEXT("MF_MT_DV_AAUX_CTRL_PACK_1")
310 Если (Guid == MF_MT_DV_VAUX_SRC_PACK)
310   Возвращает TEXT("MF_MT_DV_VAUX_SRC_PACK")
311 Если (Guid == MF_MT_DV_VAUX_CTRL_PACK)
311   Возвращает TEXT("MF_MT_DV_VAUX_CTRL_PACK")
312 Если (Guid == MF_MT_ARBITRARY_HEADER)
312   Возвращает TEXT("MF_MT_ARBITRARY_HEADER")
313 Если (Guid == MF_MT_ARBITRARY_FORMAT)
313   Возвращает TEXT("MF_MT_ARBITRARY_FORMAT")
314 Если (Guid == MF_MT_IMAGE_LOSS_TOLERANT)
314   Возвращает TEXT("MF_MT_IMAGE_LOSS_TOLERANT")
315 Если (Guid == MF_MT_MPEG4_SAMPLE_DESCRIPTION)
315   Возвращает TEXT("MF_MT_MPEG4_SAMPLE_DESCRIPTION")
316 Если (Guid == MF_MT_MPEG4_CURRENT_SAMPLE_ENTRY)
316   Возвращает TEXT("MF_MT_MPEG4_CURRENT_SAMPLE_ENTRY")
317 Если (Guid == MF_MT_ORIGINAL_4CC)
317   Возвращает TEXT("MF_MT_ORIGINAL_4CC")
318 Если (Guid == MF_MT_ORIGINAL_WAVE_FORMAT_TAG)
318   Возвращает TEXT("MF_MT_ORIGINAL_WAVE_FORMAT_TAG")
321 Возвращает GuidToString(Guid)
```

<a id="sym-474600"></a>

## WmfMedia::CaptureDeviceRoleToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 325 · function

```
FString WmfMedia::CaptureDeviceRoleToString(ERole Role)
```

AST · строки 325–336

```
327 Выбор ветви — switch (Role)
329   Ветка eCommunications
329     Возвращает TEXT("Communications")
330   Ветка eConsole
330     Возвращает TEXT("Console")
331   Ветка eMultimedia
331     Возвращает TEXT("Multimedia")
333   Ветка default
334     Возвращает TEXT("Unknown")
```

<a id="sym-474601"></a>

## WmfMedia::CopyAttribute

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 339 · function

```
HRESULT WmfMedia::CopyAttribute(IMFAttributes * Src,IMFAttributes * Dest,const GUID & Key)
```

AST · строки 339–353

```
341 Объявляет — PROPVARIANT var;
342 Вызывает PropVariantInit(&var)
344 Объявляет — HRESULT Result = Src->GetItem(Key, &var);
346 Если (SUCCEEDED(Result))
348   Записывает в Result значение Dest->SetItem(Key, var)
349   Вызывает PropVariantClear(&var)
352 Возвращает Result
```

<a id="sym-474602"></a>

## WmfMedia::IsFormatFamily

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 356 · function

```
bool WmfMedia::IsFormatFamily(const GUID & lhs,const GUID & rhs)
```

AST · строки 356–359

```
358 Возвращает FMemory::Memcmp(&lhs.Data2, &rhs.Data2, 12) == 0
```

<a id="sym-474603"></a>

## WmfMedia::CreateOutputType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 361 · function

```
TComPtr<IMFMediaType> WmfMedia::CreateOutputType(IMFMediaType & InputType,bool AllowNonStandardCodecs,bool IsVideoDevice)
```

AST · строки 361–602

```
363 Объявляет — GUID MajorType;
365 Объявляет — const HRESULT Result = InputType.GetGUID(MF_MT_MAJOR_TYPE, &MajorType);
367 Если (FAILED(Result))
369   Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to get major type: %ls", *ResultToString(Result))
370   Возвращает NULL
374 Объявляет — GUID SubType;
376 Объявляет — const HRESULT Result = InputType.GetGUID(MF_MT_SUBTYPE, &SubType);
378 Если (FAILED(Result))
380   Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to get sub-type: %ls", *ResultToString(Result))
381   Возвращает NULL
385 Объявляет — TComPtr<IMFMediaType> OutputType;
387 Объявляет — HRESULT Result = ::MFCreateMediaType(&OutputType);
389 Если (FAILED(Result))
391   Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to create %ls output type: %ls", *MajorTypeToString(MajorType), *ResultToString(Result))
392   Возвращает NULL
395 Записывает в Result значение OutputType->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, TRUE)
397 Если (FAILED(Result))
399   Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to initialize %ls output type: %ls", *MajorTypeToString(MajorType), *ResultToString(Result))
400   Возвращает NULL
404 Если (MajorType == MFMediaType_Audio)
407   Если (IsFormatFamily(SubType, MFMPEG4Format_Base))
409     Если (AllowNonStandardCodecs)
411       Вызывает UE_LOGF(LogWmfMedia, Verbose, "Allowing non-standard MP4 audio type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
413     Иначе
415       Объявляет — const bool DocumentedFormat = (SubType.Data1 == WAVE_FORMAT_ADPCM) || (SubType.Data1 == WAVE_FORMAT_ALAW) || (SubType.Data1 == WAVE_FORMAT_MULAW) || (SubType.Data1 == WAVE_FORMAT_IMA_ADPCM) || (SubType.Data1 == MFAudioFormat_AAC.Data1) || (SubType.Data1 == MFAudioFormat_MP3.Data1) || (SubType.Data1 == MFAudioFormat_PCM.Data1);
424       Объявляет — const bool UndocumentedFormat = (SubType.Data1 == WAVE_FORMAT_WMAUDIO2) || (SubType.Data1 == WAVE_FORMAT_WMAUDIO3) || (SubType.Data1 == WAVE_FORMAT_WMAUDIO_LOSSLESS);
429       Если (!DocumentedFormat && !UndocumentedFormat)
431         Вызывает UE_LOGF(LogWmfMedia, Warning, "Skipping non-standard MP4 audio type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
432         Возвращает NULL
436   Иначе
436     Если (!IsFormatFamily(SubType, MFAudioFormat_Base))
438       Если (AllowNonStandardCodecs)
440         Вызывает UE_LOGF(LogWmfMedia, Verbose, "Allowing non-standard audio type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
442       Иначе
444         Вызывает UE_LOGF(LogWmfMedia, Warning, "Skipping non-standard audio type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
445         Возвращает NULL
450   Если (FAILED(OutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio)) || FAILED(OutputType->SetGUID(MF_MT_SUBTYPE, MFAudioFormat_PCM)) || FAILED(OutputType->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, 16u)))
454     Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to initialize audio output type")
455     Возвращает NULL
459   Если (FAILED(CopyAttribute(&InputType, OutputType, MF_MT_AUDIO_NUM_CHANNELS)) || FAILED(CopyAttribute(&InputType, OutputType, MF_MT_AUDIO_SAMPLES_PER_SECOND)))
462     Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to copy audio output type attributes")
463     Возвращает NULL
466 Иначе
466   Если (MajorType == MFMediaType_Binary)
468     Объявляет — const HRESULT Result = OutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Binary);
470     Если (FAILED(Result))
472       Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to initialize binary output type: %ls", *ResultToString(Result))
473       Возвращает NULL
476   Иначе
476     Если (MajorType == MFMediaType_SAMI)
479       Объявляет — const HRESULT Result = OutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_SAMI);
481       Если (FAILED(Result))
483         Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to initialize caption output type: %ls", *ResultToString(Result))
484         Возвращает NULL
487     Иначе
487       Если (MajorType == MFMediaType_Video)
490         Если (!IsFormatFamily(SubType, MFVideoFormat_Base))
492           Если (AllowNonStandardCodecs)
494             Вызывает UE_LOGF(LogWmfMedia, Verbose, "Allowing non-standard video type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
496           Иначе
498             Вызывает UE_LOGF(LogWmfMedia, Warning, "Skipping non-standard video type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
499             Возвращает NULL
503         Если ((SubType == MFVideoFormat_H264) || (SubType == MFVideoFormat_H264_ES))
505           Если (IsVideoDevice /*&& !FPlatformMisc::VerifyWindowsVersion(6, 2)*/ /*Win8*/)
507             Вызывает UE_LOGF(LogWmfMedia, Warning, "H264 video type requires Windows 8 or newer (your version is %ls)", *FPlatformMisc::GetOSVersion())
508             Возвращает NULL
512         Если ((SubType == MFVideoFormat_HEVC) || (SubType == MFVideoFormat_HEVC_ES))
514           Если (!FPlatformMisc::VerifyWindowsVersion(10, 0) /*Win10*/)
516             Если (!FPlatformMisc::VerifyWindowsVersion(6, 2) /*Win8*/)
518               Вызывает UE_LOGF(LogWmfMedia, Warning, "HEVC video type requires Windows 10 or newer (your version is %ls)", *FPlatformMisc::GetOSVersion())
519               Возвращает NULL
522             Вызывает UE_LOGF(LogWmfMedia, Warning, "HEVC video type requires Windows 10 or newer (your version is %ls), and game must be manifested for Windows 10", *FPlatformMisc::GetOSVersion())
527         Объявляет — HRESULT Result = OutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video);
529         Если (FAILED(Result))
531           Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to set video output type: %ls", *ResultToString(Result))
532           Возвращает NULL
535         Вызывает UE_LOGF(LogWmfMedia, Verbose, "SubType: { 0x%08X, 0x%04X, 0x%04X, { 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X } };", SubType.Data1, SubType.Data2, SubType.Data3, SubType.Data4[0], SubType.Data4[1], SubType.Data4[2], SubType.Data4[3], SubType.Data4[4], SubType.Data4[5], SubType.Data4[6], SubType.Data4[7])
549         Объявляет — IWmfMediaModule* WmfMediaModule = IWmfMediaModule::Get();
550         Если (WmfMediaModule && WmfMediaModule->GetCodecManager()->IsCodecSupported(MajorType, SubType))
552           Объявляет — GUID OutputSubType;
553           Вызывает WmfMediaModule->GetCodecManager()->SetVideoFormat(SubType, OutputSubType)
554           Вызывает OutputType->SetGUID(MF_MT_SUBTYPE, OutputSubType)
556         Иначе
556           Если ((SubType == MFVideoFormat_HEVC) || (SubType == MFVideoFormat_HEVC_ES) || (SubType == MFVideoFormat_NV12) || (SubType == MFVideoFormat_IYUV))
561             Записывает в Result значение OutputType->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_NV12)
563           Иначе
565             Объявляет — const bool Uncompressed = (SubType == MFVideoFormat_RGB555) || (SubType == MFVideoFormat_RGB565) || (SubType == MFVideoFormat_RGB24) || (SubType == MFVideoFormat_RGB32) || (SubType == MFVideoFormat_ARGB32);
572             Записывает в Result значение OutputType->SetGUID(MF_MT_SUBTYPE, Uncompressed ? MFVideoFormat_RGB32 : MFVideoFormat_YUY2)
575         Если (FAILED(Result))
577           Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to set video output sub-type: %ls", *ResultToString(Result))
578           Возвращает NULL
582         Если (IsVideoDevice)
588           Если (FAILED(CopyAttribute(&InputType, OutputType, MF_MT_FRAME_RATE)) || FAILED(CopyAttribute(&InputType, OutputType, MF_MT_FRAME_SIZE)))
591             Вызывает UE_LOGF(LogWmfMedia, Warning, "Failed to copy video output type attributes")
592             Возвращает NULL
596       Иначе
598         Возвращает NULL
601 Возвращает OutputType
```

<a id="sym-474604"></a>

## WmfMedia::DumpAttributes

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 605 · function

```
FString WmfMedia::DumpAttributes(IMFAttributes & Attributes)
```

AST · строки 605–735

```
607 Объявляет — FString Dump;
609 Объявляет — UINT32 NumAttributes = 0;
611 Объявляет — const HRESULT Result = Attributes.GetCount(&NumAttributes);
613 Если (FAILED(Result))
615   Обновляет Dump операцией += с FString::Printf(TEXT("\tFailed to get attribute count: %s\n"), *ResultToString(Result))
616   Возвращает Dump
620 Цикл — for (UINT32 AttributeIndex = 0; AttributeIndex < NumAttributes; ++AttributeIndex)
622   Объявляет — GUID Guid = { 0 };
623   Объявляет — PROPVARIANT Item;
625   Вызывает ::PropVariantInit(&Item)
627   Объявляет — const HRESULT Result = Attributes.GetItemByIndex(AttributeIndex, &Guid, &Item);
629   Если (FAILED(Result))
631     Обновляет Dump операцией += с FString::Printf(TEXT("\tFailed to get attribute %i: %s\n"), AttributeIndex, *ResultToString(Result))
635   Объявляет — const FString GuidName = AttributeToString(Guid);
637   Если (Guid == MF_MT_AM_FORMAT_TYPE)
639     Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %s (%s)\n"), *GuidName, *GuidToString(*Item.puuid), *FormatTypeToString(*Item.puuid))
641   Иначе
641     Если (Guid == MF_MT_MAJOR_TYPE)
643       Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %s (%s)\n"), *GuidName, *GuidToString(*Item.puuid), *MajorTypeToString(*Item.puuid))
645     Иначе
645       Если (Guid == MF_MT_SUBTYPE)
647         Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %s (%s)\n"), *GuidName, *GuidToString(*Item.puuid), *SubTypeToString(*Item.puuid))
649       Иначе
649         Если ((Guid == MF_MT_FRAME_RATE) || (Guid == MF_MT_FRAME_RATE_RANGE_MAX) || (Guid == MF_MT_FRAME_RATE_RANGE_MIN))
651           Объявляет — UINT32 High = 0;
652           Объявляет — UINT32 Low = 0;
654           Вызывает ::Unpack2UINT32AsUINT64(Item.uhVal.QuadPart, &High, &Low)
655           Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %d/%d\n"), *GuidName, High, Low)
657         Иначе
657           Если (Guid == MF_MT_FRAME_SIZE)
659             Объявляет — UINT32 High = 0;
660             Объявляет — UINT32 Low = 0;
662             Вызывает ::Unpack2UINT32AsUINT64(Item.uhVal.QuadPart, &High, &Low)
663             Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %d x %d\n"), *GuidName, High, Low)
665           Иначе
665             Если (Guid == MF_MT_INTERLACE_MODE)
667               Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %lu (%s)\n"), *GuidName, Item.ulVal, *InterlaceModeToString((MFVideoInterlaceMode)Item.ulVal))
669             Иначе
669               Если (Guid == MF_MT_PIXEL_ASPECT_RATIO)
671                 Объявляет — UINT32 High = 0;
672                 Объявляет — UINT32 Low = 0;
674                 Вызывает ::Unpack2UINT32AsUINT64(Item.uhVal.QuadPart, &High, &Low)
675                 Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %d:%d\n"), *GuidName, High, Low)
677               Иначе
677                 Если ((Guid == MF_MT_GEOMETRIC_APERTURE) || (Guid == MF_MT_MINIMUM_DISPLAY_APERTURE) || (Guid == MF_MT_PAN_SCAN_APERTURE))
679                   Если (Item.caub.cElems < sizeof(MFVideoArea))
681                     Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: failed to get value (buffer too small)\n"), *GuidName)
683                   Иначе
685                     Объявляет — MFVideoArea* Area = (MFVideoArea*)Item.caub.pElems;
687                     Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: (%f,%f) (%ld,%ld)\n"), *GuidName, Area->OffsetX.value + (static_cast<float>(Area->OffsetX.fract) / 65536.0f), Area->OffsetY.value + (static_cast<float>(Area->OffsetY.fract) / 65536.0f), Area->Area.cx, Area->Area.cy)
695                 Иначе
697                   Выбор ветви — switch (Item.vt)
699                     Ветка VT_UI4
700                       Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %lu\n"), *GuidName, Item.ulVal)
701                       Выходит из ближайшего цикла или switch — break;
703                     Ветка VT_UI8
704                       Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %llu\n"), *GuidName, Item.uhVal.QuadPart)
705                       Выходит из ближайшего цикла или switch — break;
707                     Ветка VT_R8
708                       Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %f\n"), *GuidName, Item.dblVal)
709                       Выходит из ближайшего цикла или switch — break;
711                     Ветка VT_CLSID
712                       Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %s\n"), *GuidName, *GuidToString(*Item.puuid))
713                       Выходит из ближайшего цикла или switch — break;
715                     Ветка VT_LPWSTR
716                       Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: %s\n"), *GuidName, Item.pwszVal)
717                       Выходит из ближайшего цикла или switch — break;
719                     Ветка VT_VECTOR | VT_UI1
720                       Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: <byte array>\n"), *GuidName)
721                       Выходит из ближайшего цикла или switch — break;
723                     Ветка VT_UNKNOWN
724                       Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: IUnknown\n"), *GuidName)
725                       Выходит из ближайшего цикла или switch — break;
727                     Ветка default
728                       Обновляет Dump операцией += с FString::Printf(TEXT("\t%s: Unknown value type %d\n"), *GuidName, Item.vt)
729                       Выходит из ближайшего цикла или switch — break;
734 Возвращает Dump
```

<a id="sym-474605"></a>

## WmfMedia::EnumerateCaptureDevices

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 738 · function

```
void WmfMedia::EnumerateCaptureDevices(GUID DeviceType,TArray<TComPtr<IMFActivate>> & OutDevices)
```

AST · строки 738–788

```
740 Если ((DeviceType != MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_GUID) && (DeviceType != MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID))
743   Завершает вызов без значения
747 Объявляет — TComPtr<IMFAttributes> Attributes;
749 Объявляет — const HRESULT Result = ::MFCreateAttributes(&Attributes, 1);
751 Если (FAILED(Result))
753   Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to create capture device enumeration attributes: %ls", *ResultToString(Result))
754   Завершает вызов без значения
760 Объявляет — const HRESULT Result = Attributes->SetGUID(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, DeviceType);
762 Если (FAILED(Result))
764   Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to set capture device enumeration type: %ls", *ResultToString(Result))
765   Завершает вызов без значения
769 Объявляет — IMFActivate** Devices = nullptr;
770 Объявляет — UINT32 DeviceCount = 0;
772 Объявляет — const HRESULT Result = ::MFEnumDeviceSources(Attributes, &Devices, &DeviceCount);
774 Если (DeviceCount == 0)
776   Завершает вызов без значения
780 Цикл — for (DWORD DeviceIndex = 0; DeviceIndex < DeviceCount; ++DeviceIndex)
782   Объявляет — TComPtr<IMFActivate> Device = Devices[DeviceIndex];
783   Вызывает OutDevices.Add(Device)
784   Вызывает Device->Release()
787 Вызывает ::CoTaskMemFree(Devices)
```

<a id="sym-474606"></a>

## WmfMedia::FourccToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 791 · function

```
FString WmfMedia::FourccToString(unsigned long Fourcc)
```

AST · строки 791–810

```
793 Объявляет — FString Result;
795 Цикл — for (int32 CharIndex = 0; CharIndex < 4; ++CharIndex)
797   Объявляет — const unsigned char C = Fourcc & 0xff;
798   Если (TChar<char>::IsPrint(C))
800     Обновляет Result операцией += с FString::Printf(TEXT("%c"), C)
802   Иначе
804     Обновляет Result операцией += с FString::Printf(TEXT("[%d]"), C)
806   Обновляет Fourcc операцией >>= с 8
809 Возвращает Result.Reverse()
```

<a id="sym-474607"></a>

## WmfMedia::FormatTypeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 813 · function

```
FString WmfMedia::FormatTypeToString(GUID FormatType)
```

AST · строки 813–827

```
815 Если (FormatType == FORMAT_DvInfo)
815   Возвращает TEXT("DVINFO")
816 Если (FormatType == FORMAT_MPEG2Video)
816   Возвращает TEXT("MPEG2VIDEOINFO")
817 Если (FormatType == FORMAT_MPEGStreams)
817   Возвращает TEXT("AM_MPEGSYSTEMTYPE")
818 Если (FormatType == FORMAT_MPEGVideo)
818   Возвращает TEXT("MPEG1VIDEOINFO")
819 Если (FormatType == FORMAT_None)
819   Возвращает TEXT("None")
820 Если (FormatType == FORMAT_VideoInfo)
820   Возвращает TEXT("VIDEOINFOHEADER")
821 Если (FormatType == FORMAT_VideoInfo2)
821   Возвращает TEXT("VIDEOINFOHEADER2")
822 Если (FormatType == FORMAT_WaveFormatEx)
822   Возвращает TEXT("WAVEFORMATEX")
823 Если (FormatType == FORMAT_525WSS)
823   Возвращает TEXT("525WSS")
824 Если (FormatType == GUID_NULL)
824   Возвращает TEXT("Null")
826 Возвращает FString::Printf(TEXT("Unknown format type %s"), *GuidToString(FormatType))
```

<a id="sym-474608"></a>

## WmfMedia::FrameRateToRatio

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 830 · function

```
bool WmfMedia::FrameRateToRatio(float FrameRate,int32 & OutNumerator,int32 & OutDenominator)
```

AST · строки 830–865

```
832 Если (FrameRate < 0.0f)
834   Возвращает false
840 Цикл — for (int32 LutIndex = 0; LutIndex < WMFMEDIA_FRAMERATELUT_SIZE; ++LutIndex)
842   Объявляет — const FFrameRateLut& Lut = FrameRateLut[LutIndex];
844   Если (Lut.FrameRate == FrameRate)
846     Записывает в OutNumerator значение Lut.Numerator
847     Записывает в OutDenominator значение Lut.Denominator
849     Возвращает true
854 Объявляет — const int32 NumeratorScale = 10000;
856 Если (FrameRate > (MAX_int32 / NumeratorScale))
858   Возвращает false
861 Записывает в OutNumerator значение (int32)(FrameRate * NumeratorScale)
862 Записывает в OutDenominator значение NumeratorScale
864 Возвращает true
```

<a id="sym-474609"></a>

## WmfMedia::GetCaptureDeviceInfo

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 868 · function

```
bool WmfMedia::GetCaptureDeviceInfo(IMFActivate & Device,FText & OutDisplayName,FString & OutInfo,bool & OutSoftwareDevice,FString & OutUrl)
```

AST · строки 868–944

```
870 Объявляет — GUID DeviceType;
872 Если (FAILED(Device.GetGUID(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, &DeviceType)))
874   Возвращает false
877 Если ((DeviceType != MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_GUID) && (DeviceType != MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID))
880   Возвращает false
884 Объявляет — const bool IsAudioDevice = (DeviceType == MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_GUID);
887 Объявляет — PWSTR OutString = NULL;
888 Объявляет — UINT32 OutLength = 0;
890 Если (SUCCEEDED(Device.GetAllocatedString(MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME, &OutString, &OutLength)))
892   Записывает в OutDisplayName значение FText::FromString(OutString)
893   Вызывает ::CoTaskMemFree(OutString)
895 Иначе
897   Записывает в OutDisplayName значение NSLOCTEXT("WmfMedia", "UnknownCaptureDeviceName", "Unknown")
901 Если (IsAudioDevice)
903   Объявляет — UINT32 Role = 0;
904   Если (SUCCEEDED(Device.GetUINT32(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_ROLE, &Role)))
906     Обновляет OutInfo операцией += с TEXT("Role: ") + CaptureDeviceRoleToString((ERole)Role) + TEXT("\n")
909 Иначе
911   Объявляет — UINT32 MaxBuffers = 0;
912   Если (SUCCEEDED(Device.GetUINT32(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_MAX_BUFFERS, &MaxBuffers)))
914     Обновляет OutInfo операцией += с FString::Printf(TEXT("Max Buffers: %i"), MaxBuffers)
919 Объявляет — UINT32 HwSource = 0;
921 Если (SUCCEEDED(Device.GetUINT32(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_HW_SOURCE, &HwSource)))
923   Записывает в OutSoftwareDevice значение (HwSource == 0)
925 Иначе
927   Записывает в OutSoftwareDevice значение false
931 Объявляет — const GUID SymbolicLinkAttribute = IsAudioDevice ? MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_ENDPOINT_ID : MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK;
932 Объявляет — const FString UrlScheme = IsAudioDevice ? TEXT("audcap://") : TEXT("vidcap://");
934 Операция — #pragma warning(push)
935 Операция — #pragma warning(disable: 6388) // CA Warning: OutLength may not be NULL - According to MS documentation the initial value does not matter & we are sure to query a string type
936 Если (SUCCEEDED(Device.GetAllocatedString(SymbolicLinkAttribute, &OutString, &OutLength)))
938   Записывает в OutUrl значение UrlScheme + OutString
939   Вызывает ::CoTaskMemFree(OutString)
941 Операция — #pragma warning(pop)
943 Возвращает true
```

<a id="sym-474610"></a>

## WmfMedia::GetSupportedMediaTypes

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 947 · function

```
const TArray<TComPtr<IMFMediaType>> & WmfMedia::GetSupportedMediaTypes(const GUID & MajorType)
```

Границы Ctags · строки 947–974

```
949 Вызывает InitializeSupportedTypes()
951 Если (MajorType == MFMediaType_Audio)
953   Возвращает SupportedAudioTypes
956 Если (MajorType == MFMediaType_Binary)
958   Возвращает SupportedBinaryTypes
961 Если (MajorType == MFMediaType_SAMI)
963   Возвращает SupportedSamiTypes
966 Если (MajorType == MFMediaType_Video)
968   Возвращает SupportedVideoTypes
971 Объявляет — static TArray<TComPtr<IMFMediaType>> Empty;
973 Возвращает Empty
```

<a id="sym-474611"></a>

## WmfMedia::GetTopologyFromEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 977 · function

```
HRESULT WmfMedia::GetTopologyFromEvent(IMFMediaEvent & Event,TComPtr<IMFTopology> & OutTopology)
```

AST · строки 977–1001

```
979 Объявляет — HRESULT Result = S_OK;
980 Объявляет — PROPVARIANT Variant;
982 Вызывает PropVariantInit(&Variant)
983 Записывает в Result значение Event.GetValue(&Variant)
985 Если (SUCCEEDED(Result))
987   Если (Variant.vt != VT_UNKNOWN)
989     Записывает в Result значение E_UNEXPECTED
993 Если (SUCCEEDED(Result))
995   Записывает в Result значение Variant.punkVal->QueryInterface(IID_PPV_ARGS(&OutTopology))
998 Вызывает PropVariantClear(&Variant)
1000 Возвращает Result
```

<a id="sym-474612"></a>

## WmfMedia::GuidToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1004 · function

```
FString WmfMedia::GuidToString(const GUID & Guid)
```

AST · строки 1004–1019

```
1006 Возвращает FString::Printf(TEXT("%08x-%04x-%04x-%02x%02x%02x%02x%02x%02x%02x%02x"), (uint32)Guid.Data1, (uint32)Guid.Data2, (uint32)Guid.Data3, (uint32)Guid.Data4[0], (uint32)Guid.Data4[1], (uint32)Guid.Data4[2], (uint32)Guid.Data4[3], (uint32)Guid.Data4[4], (uint32)Guid.Data4[5], (uint32)Guid.Data4[6], (uint32)Guid.Data4[7] )
```

<a id="sym-474613"></a>

## WmfMedia::InterlaceModeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1022 · function

```
FString WmfMedia::InterlaceModeToString(MFVideoInterlaceMode Mode)
```

AST · строки 1022–1037

```
1024 Выбор ветви — switch (Mode)
1026   Ветка MFVideoInterlace_Unknown
1026     Возвращает TEXT("Unknown")
1027   Ветка MFVideoInterlace_Progressive
1027     Возвращает TEXT("Progressive")
1028   Ветка MFVideoInterlace_FieldInterleavedUpperFirst
1028     Возвращает TEXT("Field Interleaved Upper First")
1029   Ветка MFVideoInterlace_FieldInterleavedLowerFirst
1029     Возвращает TEXT("Field Intereaved Lower First")
1030   Ветка MFVideoInterlace_FieldSingleUpper
1030     Возвращает TEXT("Field Single Upper")
1031   Ветка MFVideoInterlace_FieldSingleLower
1031     Возвращает TEXT("Field Single Lower")
1032   Ветка MFVideoInterlace_MixedInterlaceOrProgressive
1032     Возвращает TEXT("Mixed Interlace or Progressive")
1034   Ветка default
1035     Возвращает FString::Printf(TEXT("Unknown mode %i"), (int32)Mode)
```

<a id="sym-474614"></a>

## WmfMedia::IsSupportedMajorType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1040 · function

```
bool WmfMedia::IsSupportedMajorType(const GUID & MajorType)
```

AST · строки 1040–1051

```
1042 Перебор — for (GUID const* const Type : SupportedMajorTypes)
1044   Если (*Type == MajorType)
1046     Возвращает true
1050 Возвращает false
```

<a id="sym-474615"></a>

## WmfMedia::MajorTypeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1054 · function

```
FString WmfMedia::MajorTypeToString(const GUID & MajorType)
```

AST · строки 1054–1069

```
1056 Если (MajorType == MFMediaType_Default)
1056   Возвращает TEXT("Default")
1057 Если (MajorType == MFMediaType_Audio)
1057   Возвращает TEXT("Audio")
1058 Если (MajorType == MFMediaType_Video)
1058   Возвращает TEXT("Video")
1059 Если (MajorType == MFMediaType_Protected)
1059   Возвращает TEXT("Protected")
1060 Если (MajorType == MFMediaType_SAMI)
1060   Возвращает TEXT("SAMI")
1061 Если (MajorType == MFMediaType_Script)
1061   Возвращает TEXT("Script")
1062 Если (MajorType == MFMediaType_Image)
1062   Возвращает TEXT("Image")
1063 Если (MajorType == MFMediaType_HTML)
1063   Возвращает TEXT("HTML")
1064 Если (MajorType == MFMediaType_Binary)
1064   Возвращает TEXT("Binary")
1065 Если (MajorType == MFMediaType_FileTransfer)
1065   Возвращает TEXT("FileTransfer")
1066 Если (MajorType == MFMediaType_Stream)
1066   Возвращает TEXT("Stream")
1068 Возвращает GuidToString(MajorType)
```

<a id="sym-474616"></a>

## WmfMedia::MarkerTypeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1072 · function

```
FString WmfMedia::MarkerTypeToString(MFSTREAMSINK_MARKER_TYPE MarkerType)
```

AST · строки 1072–1084

```
1074 Выбор ветви — switch (MarkerType)
1076   Ветка MFSTREAMSINK_MARKER_DEFAULT
1076     Возвращает TEXT("Default")
1077   Ветка MFSTREAMSINK_MARKER_ENDOFSEGMENT
1077     Возвращает TEXT("End Of Segment")
1078   Ветка MFSTREAMSINK_MARKER_TICK
1078     Возвращает TEXT("Tick")
1079   Ветка MFSTREAMSINK_MARKER_EVENT
1079     Возвращает TEXT("Event")
1081   Ветка default
1082     Возвращает FString::Printf(TEXT("Unknown marker type %i"), (int32)MarkerType)
```

<a id="sym-474617"></a>

## WmfMedia::MediaEventToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1087 · function

```
FString WmfMedia::MediaEventToString(MediaEventType Event)
```

AST · строки 1087–1205

```
1089 Выбор ветви — switch (Event)
1091   Ветка MEUnknown
1091     Возвращает TEXT("Unknown")
1092   Ветка MEError
1092     Возвращает TEXT("Error")
1093   Ветка MEExtendedType
1093     Возвращает TEXT("Extended Type")
1094   Ветка MENonFatalError
1094     Возвращает TEXT("Non-fatal Error")
1095   Ветка MESessionUnknown
1095     Возвращает TEXT("Session Unknown")
1096   Ветка MESessionTopologySet
1096     Возвращает TEXT("Session Topology Set")
1097   Ветка MESessionTopologiesCleared
1097     Возвращает TEXT("Session Topologies Cleared")
1098   Ветка MESessionStarted
1098     Возвращает TEXT("Session Started")
1099   Ветка MESessionPaused
1099     Возвращает TEXT("Session Paused")
1100   Ветка MESessionStopped
1100     Возвращает TEXT("Session Stopped")
1101   Ветка MESessionClosed
1101     Возвращает TEXT("Session Closed")
1102   Ветка MESessionEnded
1102     Возвращает TEXT("Session Ended")
1103   Ветка MESessionRateChanged
1103     Возвращает TEXT("Session Rate Changed")
1104   Ветка MESessionScrubSampleComplete
1104     Возвращает TEXT("Session Scrub Sample Complete")
1105   Ветка MESessionCapabilitiesChanged
1105     Возвращает TEXT("Session Capabilities Changed")
1106   Ветка MESessionTopologyStatus
1106     Возвращает TEXT("Session Topology Status")
1107   Ветка MESessionNotifyPresentationTime
1107     Возвращает TEXT("Session Notify Presentation Time")
1108   Ветка MENewPresentation
1108     Возвращает TEXT("New Presentation")
1109   Ветка MELicenseAcquisitionStart
1109     Возвращает TEXT("License Acquisition Start")
1110   Ветка MELicenseAcquisitionCompleted
1110     Возвращает TEXT("License Acquisition Completed")
1111   Ветка MEIndividualizationStart
1111     Возвращает TEXT("Individualization Start")
1112   Ветка MEIndividualizationCompleted
1112     Возвращает TEXT("Individualization Completed")
1113   Ветка MEEnablerProgress
1113     Возвращает TEXT("Enabler Progress")
1114   Ветка MEEnablerCompleted
1114     Возвращает TEXT("Enabler Completed")
1115   Ветка MEPolicyError
1115     Возвращает TEXT("Policy Error")
1116   Ветка MEPolicyReport
1116     Возвращает TEXT("Policy Report")
1117   Ветка MEBufferingStarted
1117     Возвращает TEXT("Buffering Started")
1118   Ветка MEBufferingStopped
1118     Возвращает TEXT("Buffering Stopped")
1119   Ветка MEConnectStart
1119     Возвращает TEXT("Connect Start")
1120   Ветка MEConnectEnd
1120     Возвращает TEXT("Connect End")
1121   Ветка MEReconnectStart
1121     Возвращает TEXT("Reconnect Start")
1122   Ветка MEReconnectEnd
1122     Возвращает TEXT("Reconnect End")
1123   Ветка MERendererEvent
1123     Возвращает TEXT("Renderer Event")
1124   Ветка MESessionStreamSinkFormatChanged
1124     Возвращает TEXT("Session Stream Sink Format Changed")
1125   Ветка MESourceUnknown
1125     Возвращает TEXT("Source Unknown")
1126   Ветка MESourceStarted
1126     Возвращает TEXT("Source Started")
1127   Ветка MEStreamStarted
1127     Возвращает TEXT("Stream Started")
1128   Ветка MESourceSeeked
1128     Возвращает TEXT("Source Seeked")
1129   Ветка MEStreamSeeked
1129     Возвращает TEXT("Stream Seeked")
1130   Ветка MENewStream
1130     Возвращает TEXT("New Stream")
1131   Ветка MEUpdatedStream
1131     Возвращает TEXT("Updated Stream")
1132   Ветка MESourceStopped
1132     Возвращает TEXT("Source Stopped")
1133   Ветка MEStreamStopped
1133     Возвращает TEXT("Stream Stopped")
1134   Ветка MESourcePaused
1134     Возвращает TEXT("Source Paused")
1135   Ветка MEStreamPaused
1135     Возвращает TEXT("Stream Paused")
1136   Ветка MEEndOfPresentation
1136     Возвращает TEXT("End of Presentation")
1137   Ветка MEEndOfStream
1137     Возвращает TEXT("End of Stream")
1138   Ветка MEMediaSample
1138     Возвращает TEXT("Media Sample")
1139   Ветка MEStreamTick
1139     Возвращает TEXT("Stream Tick")
1140   Ветка MEStreamThinMode
1140     Возвращает TEXT("Stream Thin Mode")
1141   Ветка MEStreamFormatChanged
1141     Возвращает TEXT("Stream Format Changed")
1142   Ветка MESourceRateChanged
1142     Возвращает TEXT("Source Rate Changed")
1143   Ветка MEEndOfPresentationSegment
1143     Возвращает TEXT("End of Presentation Segment")
1144   Ветка MESourceCharacteristicsChanged
1144     Возвращает TEXT("Source Characteristics Changed")
1145   Ветка MESourceRateChangeRequested
1145     Возвращает TEXT("Source Rate Change Requested")
1146   Ветка MESourceMetadataChanged
1146     Возвращает TEXT("Source Metadata Changed")
1147   Ветка MESequencerSourceTopologyUpdated
1147     Возвращает TEXT("Sequencer Source Topology Updated")
1148   Ветка MESinkUnknown
1148     Возвращает TEXT("Sink Unknown")
1149   Ветка MEStreamSinkStarted
1149     Возвращает TEXT("Stream Sink Started")
1150   Ветка MEStreamSinkStopped
1150     Возвращает TEXT("Stream Sink Stopped")
1151   Ветка MEStreamSinkPaused
1151     Возвращает TEXT("Strema Sink Paused")
1152   Ветка MEStreamSinkRateChanged
1152     Возвращает TEXT("Stream Sink Rate Changed")
1153   Ветка MEStreamSinkRequestSample
1153     Возвращает TEXT("Stream Sink Request Sample")
1154   Ветка MEStreamSinkMarker
1154     Возвращает TEXT("Stream Sink Marker")
1155   Ветка MEStreamSinkPrerolled
1155     Возвращает TEXT("Stream Sink Prerolled")
1156   Ветка MEStreamSinkScrubSampleComplete
1156     Возвращает TEXT("Stream Sink Scrub Sample Complete")
1157   Ветка MEStreamSinkFormatChanged
1157     Возвращает TEXT("Stream Sink Format Changed")
1158   Ветка MEStreamSinkDeviceChanged
1158     Возвращает TEXT("Stream Sink Device Changed")
1159   Ветка MEQualityNotify
1159     Возвращает TEXT("Quality Notify")
1160   Ветка MESinkInvalidated
1160     Возвращает TEXT("Sink Invalidated")
1161   Ветка MEAudioSessionNameChanged
1161     Возвращает TEXT("Audio Session Name Changed")
1162   Ветка MEAudioSessionVolumeChanged
1162     Возвращает TEXT("Audio Session Volume Changed")
1163   Ветка MEAudioSessionDeviceRemoved
1163     Возвращает TEXT("Audio Session Device Removed")
1164   Ветка MEAudioSessionServerShutdown
1164     Возвращает TEXT("Audio Session Server Shutdown")
1165   Ветка MEAudioSessionGroupingParamChanged
1165     Возвращает TEXT("Audio Session Grouping Param Changed")
1166   Ветка MEAudioSessionIconChanged
1166     Возвращает TEXT("Audio Session Icion Changed")
1167   Ветка MEAudioSessionFormatChanged
1167     Возвращает TEXT("Audio Session Format Changed")
1168   Ветка MEAudioSessionDisconnected
1168     Возвращает TEXT("Audio Session Disconnected")
1169   Ветка MEAudioSessionExclusiveModeOverride
1169     Возвращает TEXT("Audio Session Exclusive Mode Override")
1170   Ветка MECaptureAudioSessionVolumeChanged
1170     Возвращает TEXT("Capture Audio Session Volume Changed")
1171   Ветка MECaptureAudioSessionDeviceRemoved
1171     Возвращает TEXT("Capture Audio Session Device Removed")
1172   Ветка MECaptureAudioSessionFormatChanged
1172     Возвращает TEXT("Capture Audio Session Format Changed")
1173   Ветка MECaptureAudioSessionDisconnected
1173     Возвращает TEXT("Capture Audio Session Disconnected")
1174   Ветка MECaptureAudioSessionExclusiveModeOverride
1174     Возвращает TEXT("Capture Audio Session Exclusive Mode Override")
1175   Ветка MECaptureAudioSessionServerShutdown
1175     Возвращает TEXT("Capture Audio Session Server Shutdown")
1176   Ветка METrustUnknown
1176     Возвращает TEXT("Trust Unknown")
1177   Ветка MEPolicyChanged
1177     Возвращает TEXT("Policy Changed")
1178   Ветка MEContentProtectionMessage
1178     Возвращает TEXT("Content Protection Message")
1179   Ветка MEPolicySet
1179     Возвращает TEXT("Policy Set")
1180   Ветка MEWMDRMLicenseBackupCompleted
1180     Возвращает TEXT("WM DRM License Backup Completed")
1181   Ветка MEWMDRMLicenseBackupProgress
1181     Возвращает TEXT("WM DRM License Backup Progress")
1182   Ветка MEWMDRMLicenseRestoreCompleted
1182     Возвращает TEXT("WM DRM License Restore Completed")
1183   Ветка MEWMDRMLicenseRestoreProgress
1183     Возвращает TEXT("WM DRM License Restore Progress")
1184   Ветка MEWMDRMLicenseAcquisitionCompleted
1184     Возвращает TEXT("WM DRM License Acquisition Completed")
1185   Ветка MEWMDRMIndividualizationCompleted
1185     Возвращает TEXT("WM DRM Individualization Completed")
1186   Ветка MEWMDRMIndividualizationProgress
1186     Возвращает TEXT("WM DRM Individualization Progress")
1187   Ветка MEWMDRMProximityCompleted
1187     Возвращает TEXT("WM DRM Proximity Completed")
1188   Ветка MEWMDRMLicenseStoreCleaned
1188     Возвращает TEXT("WM DRM License Store Cleaned")
1189   Ветка MEWMDRMRevocationDownloadCompleted
1189     Возвращает TEXT("WM DRM Revocation Download Completed")
1190   Ветка METransformUnknown
1190     Возвращает TEXT("Transform Unkonwn")
1191   Ветка METransformNeedInput
1191     Возвращает TEXT("Transform Need Input")
1192   Ветка METransformHaveOutput
1192     Возвращает TEXT("Transform Have Output")
1193   Ветка METransformDrainComplete
1193     Возвращает TEXT("Transform Drain Complete")
1194   Ветка METransformMarker
1194     Возвращает TEXT("Transform Marker")
1195   Ветка MEByteStreamCharacteristicsChanged
1195     Возвращает TEXT("Byte Stream Characteristics Changed")
1196   Ветка MEVideoCaptureDeviceRemoved
1196     Возвращает TEXT("Video Capture Device Removed")
1197   Ветка MEVideoCaptureDevicePreempted
1197     Возвращает TEXT("Video Capture Device Preempted")
1198   Ветка MEStreamSinkFormatInvalidated
1198     Возвращает TEXT("Stream Sink Format Invalidated")
1199   Ветка MEEncodingParameters
1199     Возвращает TEXT("Encoding Paramters")
1200   Ветка MEContentProtectionMetadata
1200     Возвращает TEXT("Content Protection Metadata")
1202   Ветка default
1203     Возвращает FString::Printf(TEXT("Unknown event %i"), (int32)Event)
```

<a id="sym-474618"></a>

## WmfMedia::RatioToFrameRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1208 · function

```
float WmfMedia::RatioToFrameRate(int32 Numerator,int32 Denominator)
```

AST · строки 1208–1229

```
1210 Если (Denominator == 0)
1212   Возвращает false
1218 Цикл — for (int32 LutIndex = 0; LutIndex < WMFMEDIA_FRAMERATELUT_SIZE; ++LutIndex)
1220   Объявляет — const FFrameRateLut& Lut = FrameRateLut[LutIndex];
1222   Если ((Lut.Numerator == Numerator) && (Lut.Denominator == Denominator))
1224     Возвращает Lut.FrameRate
1228 Возвращает ((float)Numerator / (float)Denominator)
```

<a id="sym-474619"></a>

## WmfMedia::ResolveMediaSource

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1232 · function

```
TComPtr<IMFMediaSource> WmfMedia::ResolveMediaSource(TSharedPtr<FArchive,ESPMode::ThreadSafe> Archive,const FString & Url,bool Precache)
```

AST · строки 1232–1374

```
1234 Если (!Archive.IsValid())
1236   Объявляет — const bool IsAudioDevice = Url.StartsWith(TEXT("audcap://"));
1239   Если (IsAudioDevice || Url.StartsWith(TEXT("vidcap://")))
1241     Объявляет — const TCHAR* EndpointOrSymlink = &Url[9];
1243     Объявляет — TComPtr<IMFAttributes> Attributes;
1245     Объявляет — HRESULT Result = ::MFCreateAttributes(&Attributes, 2);
1247     Если (FAILED(Result))
1249       Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to create capture device attributes: %ls", *ResultToString(Result))
1250       Возвращает NULL
1253     Записывает в Result значение Attributes->SetGUID(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, IsAudioDevice ? MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_GUID : MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID)
1255     Если (FAILED(Result))
1257       Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to set capture device source type attribute: %ls", *ResultToString(Result))
1258       Возвращает NULL
1261     Записывает в Result значение Attributes->SetString(IsAudioDevice ? MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_ENDPOINT_ID : MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK, EndpointOrSymlink)
1263     Если (FAILED(Result))
1265       Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to set capture device endpoint/symlink attribute: %ls", *ResultToString(Result))
1266       Возвращает NULL
1270     Объявляет — TComPtr<IMFMediaSource> MediaSource;
1272     Объявляет — const HRESULT Result = ::MFCreateDeviceSource(Attributes, &MediaSource);
1274     Если (FAILED(Result))
1276       Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to create capture device media source: %ls", *ResultToString(Result))
1277       Возвращает NULL
1281     Возвращает MediaSource
1285   Если (Url.StartsWith(TEXT("file://")))
1287     Объявляет — const TCHAR* FilePath = &Url[7];
1289     Если (Precache)
1291       Объявляет — FArrayReader* Reader = new FArrayReader;
1293       Если (FFileHelper::LoadFileToArray(*Reader, FilePath))
1295         Записывает в Archive значение MakeShareable(Reader)
1297       Иначе
1299         Операция — delete Reader
1302     Иначе
1304       Записывает в Archive значение MakeShareable(IFileManager::Get().CreateFileReader(FilePath))
1307     Если (!Archive.IsValid())
1309       Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to open or read media file %ls", FilePath)
1310       Возвращает NULL
1313     Если (Archive->TotalSize() == 0)
1315       Вызывает UE_LOGF(LogWmfMedia, Error, "Cannot open media from empty file %ls.", FilePath)
1316       Возвращает NULL
1322 Объявляет — TComPtr<IMFSourceResolver> SourceResolver;
1324 Объявляет — const HRESULT Result = ::MFCreateSourceResolver(&SourceResolver);
1326 Если (FAILED(Result))
1328   Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to create media source resolver: %ls", *ResultToString(Result))
1329   Возвращает NULL
1334 Объявляет — TComPtr<IUnknown> SourceObject;
1336 Объявляет — MF_OBJECT_TYPE ObjectType;
1338 Если (Archive.IsValid())
1340   Объявляет — TComPtr<FWmfMediaByteStream> ByteStream = new FWmfMediaByteStream(Archive.ToSharedRef());
1341   Объявляет — const HRESULT Result = SourceResolver->CreateObjectFromByteStream(ByteStream, *Url, MF_RESOLUTION_MEDIASOURCE, NULL, &ObjectType, &SourceObject);
1343   Если (FAILED(Result))
1345     Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to resolve byte stream %ls: %ls", *Url, *ResultToString(Result))
1346     Возвращает NULL
1349 Иначе
1351   Объявляет — const HRESULT Result = SourceResolver->CreateObjectFromURL(*Url, MF_RESOLUTION_MEDIASOURCE, NULL, &ObjectType, &SourceObject);
1353   Если (FAILED(Result))
1355     Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to resolve URL %ls: %ls", *Url, *ResultToString(Result))
1356     Возвращает NULL
1362 Объявляет — TComPtr<IMFMediaSource> MediaSource;
1364 Объявляет — const HRESULT Result = SourceObject->QueryInterface(IID_PPV_ARGS(&MediaSource));
1366 Если (FAILED(Result))
1368   Вызывает UE_LOGF(LogWmfMedia, Error, "Failed to query media source interface: %ls", *ResultToString(Result))
1369   Возвращает NULL
1373 Возвращает MediaSource
```

<a id="sym-474620"></a>

## WmfMedia::ResultToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1377 · function

```
FString WmfMedia::ResultToString(HRESULT Result)
```

AST · строки 1377–1449

```
1379 Объявляет — void* DllHandle = nullptr;
1382 Если (HRESULT_FACILITY(Result) == FACILITY_MF)
1384   Объявляет — const LONG Code = HRESULT_CODE(Result);
1386   Если (((Code >= 0) && (Code <= 1199)) || ((Code >= 3000) && (Code <= 13999)))
1388     Объявляет — static void* WmErrorDll = nullptr;
1390     Если (WmErrorDll == nullptr)
1392       Записывает в WmErrorDll значение FPlatformProcess::GetDllHandle(TEXT("wmerror.dll"))
1395     Записывает в DllHandle значение WmErrorDll
1397   Иначе
1397     Если ((Code >= 2000) && (Code <= 2999))
1399       Объявляет — static void* AsfErrorDll = nullptr;
1401       Если (AsfErrorDll == nullptr)
1403         Записывает в AsfErrorDll значение FPlatformProcess::GetDllHandle(TEXT("asferror.dll"))
1406       Записывает в DllHandle значение AsfErrorDll
1408     Иначе
1408       Если ((Code >= 14000) & (Code <= 44999))
1410         Объявляет — static void* MfErrorDll = nullptr;
1412         Если (MfErrorDll == nullptr)
1414           Записывает в MfErrorDll значение FPlatformProcess::GetDllHandle(TEXT("mferror.dll"))
1417         Записывает в DllHandle значение MfErrorDll
1421 Объявляет — TCHAR Buffer[1024];
1422 Записывает в Buffer[0] значение TEXT('\0')
1423 Объявляет — DWORD BufferLength = 0;
1426 Если (DllHandle != nullptr)
1428   Записывает в BufferLength значение FormatMessage(FORMAT_MESSAGE_FROM_HMODULE | FORMAT_MESSAGE_IGNORE_INSERTS, DllHandle, Result, MAKELANGID(LANG_NEUTRAL, SUBLANG_DEFAULT), Buffer, 1024, NULL)
1430 Иначе
1432   Записывает в BufferLength значение FormatMessage(FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS, NULL, Result, MAKELANGID(LANG_NEUTRAL, SUBLANG_DEFAULT), Buffer, 1024, NULL)
1435 Если (BufferLength == 0)
1437   Возвращает FString::Printf(TEXT("0x%08x"), (uint32)Result)
1441 Объявляет — TCHAR* NewLine = FCString::Strchr(Buffer, TEXT('\r'));
1443 Если (NewLine != nullptr)
1445   Записывает в *NewLine значение TEXT('\0')
1448 Возвращает Buffer
```

<a id="sym-474621"></a>

## WmfMedia::SubTypeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1452 · function

```
FString WmfMedia::SubTypeToString(const GUID & SubType)
```

AST · строки 1452–1816

```
1454 Если (SubType == GUID_NULL)
1454   Возвращает TEXT("Null")
1457 Если (SubType == MFImageFormat_JPEG)
1457   Возвращает TEXT("Jpeg")
1458 Если (SubType == MFImageFormat_RGB32)
1458   Возвращает TEXT("RGB32")
1461 Если (SubType == MFStreamFormat_MPEG2Transport)
1461   Возвращает TEXT("MPEG-2 Transport")
1462 Если (SubType == MFStreamFormat_MPEG2Program)
1462   Возвращает TEXT("MPEG-2 Program")
1465 Если (SubType == MFVideoFormat_RGB32)
1465   Возвращает TEXT("RGB32")
1466 Если (SubType == MFVideoFormat_ARGB32)
1466   Возвращает TEXT("ARGB32")
1467 Если (SubType == MFVideoFormat_RGB24)
1467   Возвращает TEXT("RGB24")
1468 Если (SubType == MFVideoFormat_RGB555)
1468   Возвращает TEXT("RGB525")
1469 Если (SubType == MFVideoFormat_RGB565)
1469   Возвращает TEXT("RGB565")
1470 Если (SubType == MFVideoFormat_RGB8)
1470   Возвращает TEXT("RGB8")
1471 Если (SubType == MFVideoFormat_AI44)
1471   Возвращает TEXT("AI44")
1472 Если (SubType == MFVideoFormat_AYUV)
1472   Возвращает TEXT("AYUV")
1473 Если (SubType == MFVideoFormat_YUY2)
1473   Возвращает TEXT("YUY2")
1474 Если (SubType == MFVideoFormat_YVYU)
1474   Возвращает TEXT("YVYU")
1475 Если (SubType == MFVideoFormat_YVU9)
1475   Возвращает TEXT("YVU9")
1476 Если (SubType == MFVideoFormat_UYVY)
1476   Возвращает TEXT("UYVY")
1477 Если (SubType == MFVideoFormat_NV11)
1477   Возвращает TEXT("NV11")
1478 Если (SubType == MFVideoFormat_NV12)
1478   Возвращает TEXT("NV12")
1479 Если (SubType == MFVideoFormat_YV12)
1479   Возвращает TEXT("YV12")
1480 Если (SubType == MFVideoFormat_I420)
1480   Возвращает TEXT("I420")
1481 Если (SubType == MFVideoFormat_IYUV)
1481   Возвращает TEXT("IYUV")
1482 Если (SubType == MFVideoFormat_Y210)
1482   Возвращает TEXT("Y210")
1483 Если (SubType == MFVideoFormat_Y216)
1483   Возвращает TEXT("Y216")
1484 Если (SubType == MFVideoFormat_Y410)
1484   Возвращает TEXT("Y410")
1485 Если (SubType == MFVideoFormat_Y416)
1485   Возвращает TEXT("Y416")
1486 Если (SubType == MFVideoFormat_Y41P)
1486   Возвращает TEXT("Y41P")
1487 Если (SubType == MFVideoFormat_Y41T)
1487   Возвращает TEXT("Y41T")
1488 Если (SubType == MFVideoFormat_Y42T)
1488   Возвращает TEXT("Y42T")
1489 Если (SubType == MFVideoFormat_P210)
1489   Возвращает TEXT("P210")
1490 Если (SubType == MFVideoFormat_P216)
1490   Возвращает TEXT("P216")
1491 Если (SubType == MFVideoFormat_P010)
1491   Возвращает TEXT("P010")
1492 Если (SubType == MFVideoFormat_P016)
1492   Возвращает TEXT("P016")
1493 Если (SubType == MFVideoFormat_v210)
1493   Возвращает TEXT("v210")
1494 Если (SubType == MFVideoFormat_v216)
1494   Возвращает TEXT("v216")
1495 Если (SubType == MFVideoFormat_v410)
1495   Возвращает TEXT("v410")
1496 Если (SubType == MFVideoFormat_MP43)
1496   Возвращает TEXT("MP43")
1497 Если (SubType == MFVideoFormat_MP4S)
1497   Возвращает TEXT("MP4S")
1498 Если (SubType == MFVideoFormat_M4S2)
1498   Возвращает TEXT("M4S2")
1499 Если (SubType == MFVideoFormat_MP4V)
1499   Возвращает TEXT("MP4V")
1500 Если (SubType == MFVideoFormat_WMV1)
1500   Возвращает TEXT("WMV1")
1501 Если (SubType == MFVideoFormat_WMV2)
1501   Возвращает TEXT("WMV2")
1502 Если (SubType == MFVideoFormat_WMV3)
1502   Возвращает TEXT("WMV3")
1503 Если (SubType == MFVideoFormat_WVC1)
1503   Возвращает TEXT("WVC1")
1504 Если (SubType == MFVideoFormat_MSS1)
1504   Возвращает TEXT("MSS1")
1505 Если (SubType == MFVideoFormat_MSS2)
1505   Возвращает TEXT("MSS2")
1506 Если (SubType == MFVideoFormat_MPG1)
1506   Возвращает TEXT("MPG1")
1507 Если (SubType == MFVideoFormat_DVSL)
1507   Возвращает TEXT("DVSL")
1508 Если (SubType == MFVideoFormat_DVSD)
1508   Возвращает TEXT("DVSD")
1509 Если (SubType == MFVideoFormat_DVHD)
1509   Возвращает TEXT("DVHD")
1510 Если (SubType == MFVideoFormat_DV25)
1510   Возвращает TEXT("DV25")
1511 Если (SubType == MFVideoFormat_DV50)
1511   Возвращает TEXT("DV50")
1512 Если (SubType == MFVideoFormat_DVH1)
1512   Возвращает TEXT("DVH1")
1513 Если (SubType == MFVideoFormat_DVC)
1513   Возвращает TEXT("DVC")
1514 Если (SubType == MFVideoFormat_H264)
1514   Возвращает TEXT("H264")
1515 Если (SubType == MFVideoFormat_MJPG)
1515   Возвращает TEXT("MJPG")
1516 Если (SubType == MFVideoFormat_420O)
1516   Возвращает TEXT("420O")
1517 Если (SubType == MFVideoFormat_HEVC)
1517   Возвращает TEXT("HEVC")
1518 Если (SubType == MFVideoFormat_HEVC_ES)
1518   Возвращает TEXT("HEVC ES")
1520 Ветка препроцессора — #if (WINVER >= _WIN32_WINNT_WIN8)
1521   Если (SubType == MFVideoFormat_H263)
1521     Возвращает TEXT("H263")
1524 Если (SubType == MFVideoFormat_H264_ES)
1524   Возвращает TEXT("H264 ES")
1525 Если (SubType == MFVideoFormat_MPEG2)
1525   Возвращает TEXT("MPEG-2")
1528 Если (SubType == OtherVideoFormat_LifeCam)
1528   Возвращает TEXT("LifeCam")
1529 Если (SubType == OtherVideoFormat_QuickTime)
1529   Возвращает TEXT("QuickTime")
1531 Если (IsFormatFamily(SubType, OtherFormatMpeg2_Base))
1533   Если (SubType.Data1 == OTHER_FORMAT_MPEG2_AC3)
1533     Возвращает TEXT("MPEG-2 AC3")
1534   Если (SubType.Data1 == OTHER_FORMAT_MPEG2_AUDIO)
1534     Возвращает TEXT("MPEG-2 Audio")
1535   Если (SubType.Data1 == OTHER_FORMAT_MPEG2_DOLBY_AC3)
1535     Возвращает TEXT("Dolby AC-3")
1536   Если (SubType.Data1 == OTHER_FORMAT_MPEG2_DTS)
1536     Возвращает TEXT("DTS")
1537   Если (SubType.Data1 == OTHER_FORMAT_MPEG2_LPCM_AUDIO)
1537     Возвращает TEXT("DVD LPCM")
1538   Если (SubType.Data1 == OTHER_FORMAT_MPEG2_SDDS)
1538     Возвращает TEXT("SDDS")
1540   Если (SubType.Data1 == OTHER_FORMAT_MPEG2_DVD_SUBPICTURE)
1540     Возвращает TEXT("DVD Subpicture")
1541   Если (SubType.Data1 == OTHER_FORMAT_MPEG2_VIDEO)
1541     Возвращает TEXT("MPEG-2 Video")
1545 Если (IsFormatFamily(SubType, MFAudioFormat_Base) || IsFormatFamily(SubType, MFMPEG4Format_Base))
1548   Если (SubType.Data1 == WAVE_FORMAT_UNKNOWN)
1548     Возвращает TEXT("Unknown Audio Format")
1549   Если (SubType.Data1 == WAVE_FORMAT_PCM)
1549     Возвращает TEXT("PCM")
1550   Если (SubType.Data1 == WAVE_FORMAT_ADPCM)
1550     Возвращает TEXT("ADPCM")
1551   Если (SubType.Data1 == WAVE_FORMAT_IEEE_FLOAT)
1551     Возвращает TEXT("IEEE Float")
1552   Если (SubType.Data1 == WAVE_FORMAT_VSELP)
1552     Возвращает TEXT("VSELP")
1553   Если (SubType.Data1 == WAVE_FORMAT_IBM_CVSD)
1553     Возвращает TEXT("IBM CVSD")
1554   Если (SubType.Data1 == WAVE_FORMAT_ALAW)
1554     Возвращает TEXT("aLaw")
1555   Если (SubType.Data1 == WAVE_FORMAT_MULAW)
1555     Возвращает TEXT("uLaw")
1556   Если (SubType.Data1 == WAVE_FORMAT_DTS)
1556     Возвращает TEXT("DTS")
1557   Если (SubType.Data1 == WAVE_FORMAT_DRM)
1557     Возвращает TEXT("DRM")
1558   Если (SubType.Data1 == WAVE_FORMAT_WMAVOICE9)
1558     Возвращает TEXT("WMA Voice 9")
1559   Если (SubType.Data1 == WAVE_FORMAT_WMAVOICE10)
1559     Возвращает TEXT("WMA Voice 10")
1560   Если (SubType.Data1 == WAVE_FORMAT_OKI_ADPCM)
1560     Возвращает TEXT("OKI ADPCM")
1561   Если (SubType.Data1 == WAVE_FORMAT_DVI_ADPCM)
1561     Возвращает TEXT("Intel DVI ADPCM")
1562   Если (SubType.Data1 == WAVE_FORMAT_IMA_ADPCM)
1562     Возвращает TEXT("Intel IMA ADPCM")
1563   Если (SubType.Data1 == WAVE_FORMAT_MEDIASPACE_ADPCM)
1563     Возвращает TEXT("Videologic ADPCM")
1564   Если (SubType.Data1 == WAVE_FORMAT_SIERRA_ADPCM)
1564     Возвращает TEXT("Sierra ADPCM")
1565   Если (SubType.Data1 == WAVE_FORMAT_G723_ADPCM)
1565     Возвращает TEXT("G723 ADPCM")
1566   Если (SubType.Data1 == WAVE_FORMAT_DIGISTD)
1566     Возвращает TEXT("DIGISTD")
1567   Если (SubType.Data1 == WAVE_FORMAT_DIGIFIX)
1567     Возвращает TEXT("DIGIFIX")
1568   Если (SubType.Data1 == WAVE_FORMAT_DIALOGIC_OKI_ADPCM)
1568     Возвращает TEXT("Dialogic ADPCM")
1569   Если (SubType.Data1 == WAVE_FORMAT_MEDIAVISION_ADPCM)
1569     Возвращает TEXT("Media Vision ADPCM")
1570   Если (SubType.Data1 == WAVE_FORMAT_CU_CODEC)
1570     Возвращает TEXT("HP CU Codec")
1571   Если (SubType.Data1 == WAVE_FORMAT_HP_DYN_VOICE)
1571     Возвращает TEXT("HP DynVoice")
1572   Если (SubType.Data1 == WAVE_FORMAT_YAMAHA_ADPCM)
1572     Возвращает TEXT("Yamaha ADPCM")
1573   Если (SubType.Data1 == WAVE_FORMAT_SONARC)
1573     Возвращает TEXT("Sonarc")
1574   Если (SubType.Data1 == WAVE_FORMAT_DSPGROUP_TRUESPEECH)
1574     Возвращает TEXT("DPS Group TrueSpeech")
1575   Если (SubType.Data1 == WAVE_FORMAT_ECHOSC1)
1575     Возвращает TEXT("Echo Speech 1")
1576   Если (SubType.Data1 == WAVE_FORMAT_AUDIOFILE_AF36)
1576     Возвращает TEXT("AF36")
1577   Если (SubType.Data1 == WAVE_FORMAT_APTX)
1577     Возвращает TEXT("APTX")
1578   Если (SubType.Data1 == WAVE_FORMAT_AUDIOFILE_AF10)
1578     Возвращает TEXT("AF10")
1579   Если (SubType.Data1 == WAVE_FORMAT_PROSODY_1612)
1579     Возвращает TEXT("Prosody 1622")
1580   Если (SubType.Data1 == WAVE_FORMAT_LRC)
1580     Возвращает TEXT("LRC")
1581   Если (SubType.Data1 == WAVE_FORMAT_DOLBY_AC2)
1581     Возвращает TEXT("Dolby AC2")
1582   Если (SubType.Data1 == WAVE_FORMAT_GSM610)
1582     Возвращает TEXT("GSM 610")
1583   Если (SubType.Data1 == WAVE_FORMAT_MSNAUDIO)
1583     Возвращает TEXT("MSN Audio")
1584   Если (SubType.Data1 == WAVE_FORMAT_ANTEX_ADPCME)
1584     Возвращает TEXT("Antex ADPCME")
1585   Если (SubType.Data1 == WAVE_FORMAT_CONTROL_RES_VQLPC)
1585     Возвращает TEXT("Control Resources VQLPC")
1586   Если (SubType.Data1 == WAVE_FORMAT_DIGIREAL)
1586     Возвращает TEXT("DigiReal")
1587   Если (SubType.Data1 == WAVE_FORMAT_DIGIADPCM)
1587     Возвращает TEXT("DigiADPCM")
1588   Если (SubType.Data1 == WAVE_FORMAT_CONTROL_RES_CR10)
1588     Возвращает TEXT("Control Resources CR10")
1589   Если (SubType.Data1 == WAVE_FORMAT_NMS_VBXADPCM)
1589     Возвращает TEXT("VBX ADPCM")
1590   Если (SubType.Data1 == WAVE_FORMAT_CS_IMAADPCM)
1590     Возвращает TEXT("Crystal IMA ADPCM")
1591   Если (SubType.Data1 == WAVE_FORMAT_ECHOSC3)
1591     Возвращает TEXT("Echo Speech 3")
1592   Если (SubType.Data1 == WAVE_FORMAT_ROCKWELL_ADPCM)
1592     Возвращает TEXT("Rockwell ADPCM")
1593   Если (SubType.Data1 == WAVE_FORMAT_ROCKWELL_DIGITALK)
1593     Возвращает TEXT("Rockwell DigiTalk")
1594   Если (SubType.Data1 == WAVE_FORMAT_XEBEC)
1594     Возвращает TEXT("Xebec")
1595   Если (SubType.Data1 == WAVE_FORMAT_G721_ADPCM)
1595     Возвращает TEXT("G721 ADPCM")
1596   Если (SubType.Data1 == WAVE_FORMAT_G728_CELP)
1596     Возвращает TEXT("G728 CELP")
1597   Если (SubType.Data1 == WAVE_FORMAT_MSG723)
1597     Возвращает TEXT("MSG723")
1598   Если (SubType.Data1 == WAVE_FORMAT_INTEL_G723_1)
1598     Возвращает TEXT("Intel G723.1")
1599   Если (SubType.Data1 == WAVE_FORMAT_INTEL_G729)
1599     Возвращает TEXT("Intel G729")
1600   Если (SubType.Data1 == WAVE_FORMAT_SHARP_G726)
1600     Возвращает TEXT("Sharp G726")
1601   Если (SubType.Data1 == WAVE_FORMAT_MPEG)
1601     Возвращает TEXT("MPEG")
1602   Если (SubType.Data1 == WAVE_FORMAT_RT24)
1602     Возвращает TEXT("InSoft RT24")
1603   Если (SubType.Data1 == WAVE_FORMAT_PAC)
1603     Возвращает TEXT("InSoft PAC")
1604   Если (SubType.Data1 == WAVE_FORMAT_MPEGLAYER3)
1604     Возвращает TEXT("MPEG Layer 3")
1605   Если (SubType.Data1 == WAVE_FORMAT_LUCENT_G723)
1605     Возвращает TEXT("Lucent G723")
1606   Если (SubType.Data1 == WAVE_FORMAT_CIRRUS)
1606     Возвращает TEXT("Cirrus Logic")
1607   Если (SubType.Data1 == WAVE_FORMAT_ESPCM)
1607     Возвращает TEXT("ESS PCM")
1608   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE)
1608     Возвращает TEXT("Voxware")
1609   Если (SubType.Data1 == WAVE_FORMAT_CANOPUS_ATRAC)
1609     Возвращает TEXT("Canopus ATRAC")
1610   Если (SubType.Data1 == WAVE_FORMAT_G726_ADPCM)
1610     Возвращает TEXT("APICOM G726")
1611   Если (SubType.Data1 == WAVE_FORMAT_G722_ADPCM)
1611     Возвращает TEXT("APICOM G722")
1612   Если (SubType.Data1 == WAVE_FORMAT_DSAT)
1612     Возвращает TEXT("DSAT")
1613   Если (SubType.Data1 == WAVE_FORMAT_DSAT_DISPLAY)
1613     Возвращает TEXT("DSAT Display")
1614   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_BYTE_ALIGNED)
1614     Возвращает TEXT("Voxware Byte Aligned")
1615   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_AC8)
1615     Возвращает TEXT("Voxware AC8")
1616   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_AC10)
1616     Возвращает TEXT("Voxware AC10")
1617   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_AC16)
1617     Возвращает TEXT("Voxware AC16")
1618   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_AC20)
1618     Возвращает TEXT("Voxware AC20")
1619   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_RT24)
1619     Возвращает TEXT("Voxware RT24")
1620   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_RT29)
1620     Возвращает TEXT("Voxware RT29")
1621   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_RT29HW)
1621     Возвращает TEXT("Voxware RT29HW")
1622   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_VR12)
1622     Возвращает TEXT("Voxware VR12")
1623   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_VR18)
1623     Возвращает TEXT("Voxware VR18")
1624   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_TQ40)
1624     Возвращает TEXT("Voxware TQ40")
1625   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_SC3)
1625     Возвращает TEXT("Voxware SC3")
1626   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_SC3_1)
1626     Возвращает TEXT("Voxware SC3.1")
1627   Если (SubType.Data1 == WAVE_FORMAT_SOFTSOUND)
1627     Возвращает TEXT("Softsound")
1628   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_TQ60)
1628     Возвращает TEXT("Voxware TQ60")
1629   Если (SubType.Data1 == WAVE_FORMAT_MSRT24)
1629     Возвращает TEXT("MSRT24")
1630   Если (SubType.Data1 == WAVE_FORMAT_G729A)
1630     Возвращает TEXT("AT&T G729A")
1631   Если (SubType.Data1 == WAVE_FORMAT_MVI_MVI2)
1631     Возвращает TEXT("NVI2")
1632   Если (SubType.Data1 == WAVE_FORMAT_DF_G726)
1632     Возвращает TEXT("DataFusion G726")
1633   Если (SubType.Data1 == WAVE_FORMAT_DF_GSM610)
1633     Возвращает TEXT("DataFusion GSM610")
1634   Если (SubType.Data1 == WAVE_FORMAT_ISIAUDIO)
1634     Возвращает TEXT("Iterated Systems")
1635   Если (SubType.Data1 == WAVE_FORMAT_ONLIVE)
1635     Возвращает TEXT("OnLive!")
1636   Если (SubType.Data1 == WAVE_FORMAT_MULTITUDE_FT_SX20)
1636     Возвращает TEXT("Multitude FT SX20")
1637   Если (SubType.Data1 == WAVE_FORMAT_INFOCOM_ITS_G721_ADPCM)
1637     Возвращает TEXT("Infocom ITS G721 ADPCM")
1638   Если (SubType.Data1 == WAVE_FORMAT_CONVEDIA_G729)
1638     Возвращает TEXT("Convedia G729")
1639   Если (SubType.Data1 == WAVE_FORMAT_CONGRUENCY)
1639     Возвращает TEXT("Congruency")
1640   Если (SubType.Data1 == WAVE_FORMAT_SBC24)
1640     Возвращает TEXT("SBC24")
1641   Если (SubType.Data1 == WAVE_FORMAT_DOLBY_AC3_SPDIF)
1641     Возвращает TEXT("Dolby AC3 SPDIF")
1642   Если (SubType.Data1 == WAVE_FORMAT_MEDIASONIC_G723)
1642     Возвращает TEXT("MediaSonic G723")
1643   Если (SubType.Data1 == WAVE_FORMAT_PROSODY_8KBPS)
1643     Возвращает TEXT("Prosody 8kps")
1644   Если (SubType.Data1 == WAVE_FORMAT_ZYXEL_ADPCM)
1644     Возвращает TEXT("ZyXEL ADPCM")
1645   Если (SubType.Data1 == WAVE_FORMAT_PHILIPS_LPCBB)
1645     Возвращает TEXT("Philips LPCBB")
1646   Если (SubType.Data1 == WAVE_FORMAT_PACKED)
1646     Возвращает TEXT("Studer Packed")
1647   Если (SubType.Data1 == WAVE_FORMAT_MALDEN_PHONYTALK)
1647     Возвращает TEXT("Malden PhonyTalk")
1648   Если (SubType.Data1 == WAVE_FORMAT_RACAL_RECORDER_GSM)
1648     Возвращает TEXT("Racal GSM")
1649   Если (SubType.Data1 == WAVE_FORMAT_RACAL_RECORDER_G720_A)
1649     Возвращает TEXT("Racal G720.A")
1650   Если (SubType.Data1 == WAVE_FORMAT_RACAL_RECORDER_G723_1)
1650     Возвращает TEXT("Racal G723.1")
1651   Если (SubType.Data1 == WAVE_FORMAT_RACAL_RECORDER_TETRA_ACELP)
1651     Возвращает TEXT("Racal Tetra ACELP")
1652   Если (SubType.Data1 == WAVE_FORMAT_NEC_AAC)
1652     Возвращает TEXT("NEC AAC")
1653   Если (SubType.Data1 == WAVE_FORMAT_RAW_AAC1)
1653     Возвращает TEXT("Raw AAC-1")
1654   Если (SubType.Data1 == WAVE_FORMAT_RHETOREX_ADPCM)
1654     Возвращает TEXT("Rhetorex ADPCM")
1655   Если (SubType.Data1 == WAVE_FORMAT_IRAT)
1655     Возвращает TEXT("BeCubed IRAT")
1656   Если (SubType.Data1 == WAVE_FORMAT_VIVO_G723)
1656     Возвращает TEXT("Vivo G723")
1657   Если (SubType.Data1 == WAVE_FORMAT_VIVO_SIREN)
1657     Возвращает TEXT("vivo Siren")
1658   Если (SubType.Data1 == WAVE_FORMAT_PHILIPS_CELP)
1658     Возвращает TEXT("Philips Celp")
1659   Если (SubType.Data1 == WAVE_FORMAT_PHILIPS_GRUNDIG)
1659     Возвращает TEXT("Philips Grundig")
1660   Если (SubType.Data1 == WAVE_FORMAT_DIGITAL_G723)
1660     Возвращает TEXT("DEC G723")
1661   Если (SubType.Data1 == WAVE_FORMAT_SANYO_LD_ADPCM)
1661     Возвращает TEXT("Sanyo ADPCM")
1662   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_ACEPLNET)
1662     Возвращает TEXT("Sipro Lab ACEPLNET")
1663   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_ACELP4800)
1663     Возвращает TEXT("Sipro Lab ACELP4800")
1664   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_ACELP8V3)
1664     Возвращает TEXT("Sipro Lab ACELP8v3")
1665   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_G729)
1665     Возвращает TEXT("Spiro Lab G729")
1666   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_G729A)
1666     Возвращает TEXT("Spiro Lab G729A")
1667   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_KELVIN)
1667     Возвращает TEXT("Spiro Lab Kelvin")
1668   Если (SubType.Data1 == WAVE_FORMAT_VOICEAGE_AMR)
1668     Возвращает TEXT("VoiceAge AMR")
1669   Если (SubType.Data1 == WAVE_FORMAT_G726ADPCM)
1669     Возвращает TEXT("Dictaphone G726 ADPCM")
1670   Если (SubType.Data1 == WAVE_FORMAT_DICTAPHONE_CELP68)
1670     Возвращает TEXT("Dictaphone CELP68")
1671   Если (SubType.Data1 == WAVE_FORMAT_DICTAPHONE_CELP54)
1671     Возвращает TEXT("Dictaphone CELP54")
1672   Если (SubType.Data1 == WAVE_FORMAT_QUALCOMM_PUREVOICE)
1672     Возвращает TEXT("Qualcomm PureVoice")
1673   Если (SubType.Data1 == WAVE_FORMAT_QUALCOMM_HALFRATE)
1673     Возвращает TEXT("Qualcomm Half-Rate")
1674   Если (SubType.Data1 == WAVE_FORMAT_TUBGSM)
1674     Возвращает TEXT("Ring Zero Systems TUBGSM")
1675   Если (SubType.Data1 == WAVE_FORMAT_MSAUDIO1)
1675     Возвращает TEXT("Microsoft Audio 1")
1676   Если (SubType.Data1 == WAVE_FORMAT_WMAUDIO2)
1676     Возвращает TEXT("Windows Media Audio 2")
1677   Если (SubType.Data1 == WAVE_FORMAT_WMAUDIO3)
1677     Возвращает TEXT("Windows Media Audio 3")
1678   Если (SubType.Data1 == WAVE_FORMAT_WMAUDIO_LOSSLESS)
1678     Возвращает TEXT("Window Media Audio Lossless")
1679   Если (SubType.Data1 == WAVE_FORMAT_WMASPDIF)
1679     Возвращает TEXT("Windows Media Audio SPDIF")
1680   Если (SubType.Data1 == WAVE_FORMAT_UNISYS_NAP_ADPCM)
1680     Возвращает TEXT("Unisys ADPCM")
1681   Если (SubType.Data1 == WAVE_FORMAT_UNISYS_NAP_ULAW)
1681     Возвращает TEXT("Unisys uLaw")
1682   Если (SubType.Data1 == WAVE_FORMAT_UNISYS_NAP_ALAW)
1682     Возвращает TEXT("Unisys aLaw")
1683   Если (SubType.Data1 == WAVE_FORMAT_UNISYS_NAP_16K)
1683     Возвращает TEXT("Unisys 16k")
1684   Если (SubType.Data1 == WAVE_FORMAT_SYCOM_ACM_SYC008)
1684     Возвращает TEXT("SyCom ACM SYC008")
1685   Если (SubType.Data1 == WAVE_FORMAT_SYCOM_ACM_SYC701_G726L)
1685     Возвращает TEXT("SyCom ACM SYC701 G726L")
1686   Если (SubType.Data1 == WAVE_FORMAT_SYCOM_ACM_SYC701_CELP54)
1686     Возвращает TEXT("SyCom ACM SYC701 CELP54")
1687   Если (SubType.Data1 == WAVE_FORMAT_SYCOM_ACM_SYC701_CELP68)
1687     Возвращает TEXT("SyCom ACM SYC701 CELP68")
1688   Если (SubType.Data1 == WAVE_FORMAT_KNOWLEDGE_ADVENTURE_ADPCM)
1688     Возвращает TEXT("Knowledge Adventure ADPCM")
1689   Если (SubType.Data1 == WAVE_FORMAT_FRAUNHOFER_IIS_MPEG2_AAC)
1689     Возвращает TEXT("Fraunhofer MPEG-2 AAC")
1690   Если (SubType.Data1 == WAVE_FORMAT_DTS_DS)
1690     Возвращает TEXT("DTS DS")
1691   Если (SubType.Data1 == WAVE_FORMAT_CREATIVE_ADPCM)
1691     Возвращает TEXT("Creative Labs ADPCM")
1692   Если (SubType.Data1 == WAVE_FORMAT_CREATIVE_FASTSPEECH8)
1692     Возвращает TEXT("Creative Labs FastSpeech 8")
1693   Если (SubType.Data1 == WAVE_FORMAT_CREATIVE_FASTSPEECH10)
1693     Возвращает TEXT("Creative Labs FastSpeech 10")
1694   Если (SubType.Data1 == WAVE_FORMAT_UHER_ADPCM)
1694     Возвращает TEXT("UHER ADPCM")
1695   Если (SubType.Data1 == WAVE_FORMAT_ULEAD_DV_AUDIO)
1695     Возвращает TEXT("Ulead DV Audio")
1696   Если (SubType.Data1 == WAVE_FORMAT_ULEAD_DV_AUDIO_1)
1696     Возвращает TEXT("Ulead DV Audio.1")
1697   Если (SubType.Data1 == WAVE_FORMAT_QUARTERDECK)
1697     Возвращает TEXT("Quarterdeck")
1698   Если (SubType.Data1 == WAVE_FORMAT_ILINK_VC)
1698     Возвращает TEXT("I-link VC")
1699   Если (SubType.Data1 == WAVE_FORMAT_RAW_SPORT)
1699     Возвращает TEXT("RAW SPORT")
1700   Если (SubType.Data1 == WAVE_FORMAT_ESST_AC3)
1700     Возвращает TEXT("ESS Technology AC3")
1701   Если (SubType.Data1 == WAVE_FORMAT_GENERIC_PASSTHRU)
1701     Возвращает TEXT("Generic Passthrough")
1702   Если (SubType.Data1 == WAVE_FORMAT_IPI_HSX)
1702     Возвращает TEXT("IPI HSX")
1703   Если (SubType.Data1 == WAVE_FORMAT_IPI_RPELP)
1703     Возвращает TEXT("IPI RPELP")
1704   Если (SubType.Data1 == WAVE_FORMAT_CS2)
1704     Возвращает TEXT("Consistent Software 2")
1705   Если (SubType.Data1 == WAVE_FORMAT_SONY_SCX)
1705     Возвращает TEXT("Sony SCX")
1706   Если (SubType.Data1 == WAVE_FORMAT_SONY_SCY)
1706     Возвращает TEXT("Sony SCY")
1707   Если (SubType.Data1 == WAVE_FORMAT_SONY_ATRAC3)
1707     Возвращает TEXT("Sony ATRAC3")
1708   Если (SubType.Data1 == WAVE_FORMAT_SONY_SPC)
1708     Возвращает TEXT("Sony SPC")
1709   Если (SubType.Data1 == WAVE_FORMAT_TELUM_AUDIO)
1709     Возвращает TEXT("Telum Audio")
1710   Если (SubType.Data1 == WAVE_FORMAT_TELUM_IA_AUDIO)
1710     Возвращает TEXT("Telum IA Audio")
1711   Если (SubType.Data1 == WAVE_FORMAT_NORCOM_VOICE_SYSTEMS_ADPCM)
1711     Возвращает TEXT("Norcom ADPCM")
1712   Если (SubType.Data1 == WAVE_FORMAT_FM_TOWNS_SND)
1712     Возвращает TEXT("Fujitsu Towns Sound")
1713   Если (SubType.Data1 == WAVE_FORMAT_MICRONAS)
1713     Возвращает TEXT("Micronas")
1714   Если (SubType.Data1 == WAVE_FORMAT_MICRONAS_CELP833)
1714     Возвращает TEXT("Micronas CELP833")
1715   Если (SubType.Data1 == WAVE_FORMAT_BTV_DIGITAL)
1715     Возвращает TEXT("Brooktree Digital")
1716   Если (SubType.Data1 == WAVE_FORMAT_INTEL_MUSIC_CODER)
1716     Возвращает TEXT("Intel Music Coder")
1717   Если (SubType.Data1 == WAVE_FORMAT_INDEO_AUDIO)
1717     Возвращает TEXT("Indeo Audio")
1718   Если (SubType.Data1 == WAVE_FORMAT_QDESIGN_MUSIC)
1718     Возвращает TEXT("QDesign Music")
1719   Если (SubType.Data1 == WAVE_FORMAT_ON2_VP7_AUDIO)
1719     Возвращает TEXT("On2 VP7")
1720   Если (SubType.Data1 == WAVE_FORMAT_ON2_VP6_AUDIO)
1720     Возвращает TEXT("On2 VP6")
1721   Если (SubType.Data1 == WAVE_FORMAT_VME_VMPCM)
1721     Возвращает TEXT("AT&T VME VMPCM")
1722   Если (SubType.Data1 == WAVE_FORMAT_TPC)
1722     Возвращает TEXT("AT&T TPC")
1723   Если (SubType.Data1 == WAVE_FORMAT_LIGHTWAVE_LOSSLESS)
1723     Возвращает TEXT("Lightwave Lossless")
1724   Если (SubType.Data1 == WAVE_FORMAT_OLIGSM)
1724     Возвращает TEXT("Olivetti GSM")
1725   Если (SubType.Data1 == WAVE_FORMAT_OLIADPCM)
1725     Возвращает TEXT("Olivetti ADPCM")
1726   Если (SubType.Data1 == WAVE_FORMAT_OLICELP)
1726     Возвращает TEXT("Olivetti CELP")
1727   Если (SubType.Data1 == WAVE_FORMAT_OLISBC)
1727     Возвращает TEXT("Olivetti SBC")
1728   Если (SubType.Data1 == WAVE_FORMAT_OLIOPR)
1728     Возвращает TEXT("Olivetti OPR")
1729   Если (SubType.Data1 == WAVE_FORMAT_LH_CODEC)
1729     Возвращает TEXT("Lernout & Hauspie")
1730   Если (SubType.Data1 == WAVE_FORMAT_LH_CODEC_CELP)
1730     Возвращает TEXT("Lernout & Hauspie CELP")
1731   Если (SubType.Data1 == WAVE_FORMAT_LH_CODEC_SBC8)
1731     Возвращает TEXT("Lernout & Hauspie SBC8")
1732   Если (SubType.Data1 == WAVE_FORMAT_LH_CODEC_SBC12)
1732     Возвращает TEXT("Lernout & Hauspie SBC12")
1733   Если (SubType.Data1 == WAVE_FORMAT_LH_CODEC_SBC16)
1733     Возвращает TEXT("Lernout & Hauspie SBC16")
1734   Если (SubType.Data1 == WAVE_FORMAT_NORRIS)
1734     Возвращает TEXT("Norris")
1735   Если (SubType.Data1 == WAVE_FORMAT_ISIAUDIO_2)
1735     Возвращает TEXT("ISIAudio 2")
1736   Если (SubType.Data1 == WAVE_FORMAT_SOUNDSPACE_MUSICOMPRESS)
1736     Возвращает TEXT("AT&T SoundSpace Musicompress")
1737   Если (SubType.Data1 == WAVE_FORMAT_MPEG_ADTS_AAC)
1737     Возвращает TEXT("MPEG ADT5 AAC")
1738   Если (SubType.Data1 == WAVE_FORMAT_MPEG_RAW_AAC)
1738     Возвращает TEXT("MPEG RAW AAC")
1739   Если (SubType.Data1 == WAVE_FORMAT_MPEG_LOAS)
1739     Возвращает TEXT("MPEG LOAS")
1740   Если (SubType.Data1 == WAVE_FORMAT_NOKIA_MPEG_ADTS_AAC)
1740     Возвращает TEXT("Nokia MPEG ADT5 AAC")
1741   Если (SubType.Data1 == WAVE_FORMAT_NOKIA_MPEG_RAW_AAC)
1741     Возвращает TEXT("Nokia MPEG RAW AAC")
1742   Если (SubType.Data1 == WAVE_FORMAT_VODAFONE_MPEG_ADTS_AAC)
1742     Возвращает TEXT("Vodafone MPEG ADTS AAC")
1743   Если (SubType.Data1 == WAVE_FORMAT_VODAFONE_MPEG_RAW_AAC)
1743     Возвращает TEXT("Vodafone MPEG RAW AAC")
1744   Если (SubType.Data1 == WAVE_FORMAT_MPEG_HEAAC)
1744     Возвращает TEXT("MPEG HEAAC")
1745   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_RT24_SPEECH)
1745     Возвращает TEXT("voxware RT24 Speech")
1746   Если (SubType.Data1 == WAVE_FORMAT_SONICFOUNDRY_LOSSLESS)
1746     Возвращает TEXT("Sonic Foundry Lossless")
1747   Если (SubType.Data1 == WAVE_FORMAT_INNINGS_TELECOM_ADPCM)
1747     Возвращает TEXT("Innings ADPCM")
1748   Если (SubType.Data1 == WAVE_FORMAT_LUCENT_SX8300P)
1748     Возвращает TEXT("Lucent SX8300P")
1749   Если (SubType.Data1 == WAVE_FORMAT_LUCENT_SX5363S)
1749     Возвращает TEXT("Lucent SX5363S")
1750   Если (SubType.Data1 == WAVE_FORMAT_CUSEEME)
1750     Возвращает TEXT("CUSeeMe")
1751   Если (SubType.Data1 == WAVE_FORMAT_NTCSOFT_ALF2CM_ACM)
1751     Возвращает TEXT("NTCSoft ALF2CM ACM")
1752   Если (SubType.Data1 == WAVE_FORMAT_DVM)
1752     Возвращает TEXT("FAST Multimedia DVM")
1753   Если (SubType.Data1 == WAVE_FORMAT_DTS2)
1753     Возвращает TEXT("DTS2")
1754   Если (SubType.Data1 == WAVE_FORMAT_MAKEAVIS)
1754     Возвращает TEXT("MAKEAVIS")
1755   Если (SubType.Data1 == WAVE_FORMAT_DIVIO_MPEG4_AAC)
1755     Возвращает TEXT("Divio MPEG-4 AAC")
1756   Если (SubType.Data1 == WAVE_FORMAT_NOKIA_ADAPTIVE_MULTIRATE)
1756     Возвращает TEXT("Nokia Adaptive Multirate")
1757   Если (SubType.Data1 == WAVE_FORMAT_DIVIO_G726)
1757     Возвращает TEXT("Divio G726")
1758   Если (SubType.Data1 == WAVE_FORMAT_LEAD_SPEECH)
1758     Возвращает TEXT("LEAD Speech")
1759   Если (SubType.Data1 == WAVE_FORMAT_LEAD_VORBIS)
1759     Возвращает TEXT("LEAD Vorbis")
1760   Если (SubType.Data1 == WAVE_FORMAT_WAVPACK_AUDIO)
1760     Возвращает TEXT("xiph.org WavPack")
1761   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_1)
1761     Возвращает TEXT("Ogg Vorbis Mode 1")
1762   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_2)
1762     Возвращает TEXT("Ogg Vorbis Mode 2")
1763   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_3)
1763     Возвращает TEXT("Ogg Vorbis Mode 3")
1764   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_1_PLUS)
1764     Возвращает TEXT("Ogg Vorbis Mode 1 Plus")
1765   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_2_PLUS)
1765     Возвращает TEXT("Ogg Vorbis Mode 2 Plus")
1766   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_3_PLUS)
1766     Возвращает TEXT("Ogg Vorbis Mode 3 Plus")
1767   Если (SubType.Data1 == WAVE_FORMAT_3COM_NBX)
1767     Возвращает TEXT("3COM NBX")
1768   Если (SubType.Data1 == WAVE_FORMAT_FAAD_AAC)
1768     Возвращает TEXT("FAAD AAC")
1769   Если (SubType.Data1 == WAVE_FORMAT_AMR_NB)
1769     Возвращает TEXT("AMR Narrowband")
1770   Если (SubType.Data1 == WAVE_FORMAT_AMR_WB)
1770     Возвращает TEXT("AMR Wideband")
1771   Если (SubType.Data1 == WAVE_FORMAT_AMR_WP)
1771     Возвращает TEXT("AMR Wideband Plus")
1772   Если (SubType.Data1 == WAVE_FORMAT_GSM_AMR_CBR)
1772     Возвращает TEXT("GSMA/3GPP CBR")
1773   Если (SubType.Data1 == WAVE_FORMAT_GSM_AMR_VBR_SID)
1773     Возвращает TEXT("GSMA/3GPP VBR SID")
1774   Если (SubType.Data1 == WAVE_FORMAT_COMVERSE_INFOSYS_G723_1)
1774     Возвращает TEXT("Converse Infosys G723.1")
1775   Если (SubType.Data1 == WAVE_FORMAT_COMVERSE_INFOSYS_AVQSBC)
1775     Возвращает TEXT("Converse Infosys AVQSBC")
1776   Если (SubType.Data1 == WAVE_FORMAT_COMVERSE_INFOSYS_SBC)
1776     Возвращает TEXT("Converse Infosys SBC")
1777   Если (SubType.Data1 == WAVE_FORMAT_SYMBOL_G729_A)
1777     Возвращает TEXT("Symbol Technologies G729.A")
1778   Если (SubType.Data1 == WAVE_FORMAT_VOICEAGE_AMR_WB)
1778     Возвращает TEXT("VoiceAge AMR Wideband")
1779   Если (SubType.Data1 == WAVE_FORMAT_INGENIENT_G726)
1779     Возвращает TEXT("Ingenient G726")
1780   Если (SubType.Data1 == WAVE_FORMAT_MPEG4_AAC)
1780     Возвращает TEXT("MPEG-4 AAC")
1781   Если (SubType.Data1 == WAVE_FORMAT_ENCORE_G726)
1781     Возвращает TEXT("Encore G726")
1782   Если (SubType.Data1 == WAVE_FORMAT_ZOLL_ASAO)
1782     Возвращает TEXT("ZOLL Medical ASAO")
1783   Если (SubType.Data1 == WAVE_FORMAT_SPEEX_VOICE)
1783     Возвращает TEXT("xiph.org Speex Voice")
1784   Если (SubType.Data1 == WAVE_FORMAT_VIANIX_MASC)
1784     Возвращает TEXT("Vianix MASC")
1785   Если (SubType.Data1 == WAVE_FORMAT_WM9_SPECTRUM_ANALYZER)
1785     Возвращает TEXT("Windows Media 9 Spectrum Analyzer")
1786   Если (SubType.Data1 == WAVE_FORMAT_WMF_SPECTRUM_ANAYZER)
1786     Возвращает TEXT("Windows Media Foundation Spectrum Analyzer")
1787   Если (SubType.Data1 == WAVE_FORMAT_GSM_610)
1787     Возвращает TEXT("GSM 610")
1788   Если (SubType.Data1 == WAVE_FORMAT_GSM_620)
1788     Возвращает TEXT("GSM 620")
1789   Если (SubType.Data1 == WAVE_FORMAT_GSM_660)
1789     Возвращает TEXT("GSM 660")
1790   Если (SubType.Data1 == WAVE_FORMAT_GSM_690)
1790     Возвращает TEXT("GSM 690")
1791   Если (SubType.Data1 == WAVE_FORMAT_GSM_ADAPTIVE_MULTIRATE_WB)
1791     Возвращает TEXT("GSM Adaptive Multirate Wideband")
1792   Если (SubType.Data1 == WAVE_FORMAT_POLYCOM_G722)
1792     Возвращает TEXT("Polycom G722")
1793   Если (SubType.Data1 == WAVE_FORMAT_POLYCOM_G728)
1793     Возвращает TEXT("Polycom G728")
1794   Если (SubType.Data1 == WAVE_FORMAT_POLYCOM_G729_A)
1794     Возвращает TEXT("Polycom G729.A")
1795   Если (SubType.Data1 == WAVE_FORMAT_POLYCOM_SIREN)
1795     Возвращает TEXT("Polycom Siren")
1796   Если (SubType.Data1 == WAVE_FORMAT_GLOBAL_IP_ILBC)
1796     Возвращает TEXT("Global IP ILBC")
1797   Если (SubType.Data1 == WAVE_FORMAT_RADIOTIME_TIME_SHIFT_RADIO)
1797     Возвращает TEXT("RadioTime")
1798   Если (SubType.Data1 == WAVE_FORMAT_NICE_ACA)
1798     Возвращает TEXT("Nice Systems ACA")
1799   Если (SubType.Data1 == WAVE_FORMAT_NICE_ADPCM)
1799     Возвращает TEXT("Nice Systems ADPCM")
1800   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G721)
1800     Возвращает TEXT("Vocord G721")
1801   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G726)
1801     Возвращает TEXT("Vocord G726")
1802   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G722_1)
1802     Возвращает TEXT("Vocord G722.1")
1803   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G728)
1803     Возвращает TEXT("Vocord G728")
1804   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G729)
1804     Возвращает TEXT("Vocord G729")
1805   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G729_A)
1805     Возвращает TEXT("Vocord G729.A")
1806   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G723_1)
1806     Возвращает TEXT("Vocord G723.1")
1807   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_LBC)
1807     Возвращает TEXT("Vocord LBC")
1808   Если (SubType.Data1 == WAVE_FORMAT_NICE_G728)
1808     Возвращает TEXT("Nice Systems G728")
1809   Если (SubType.Data1 == WAVE_FORMAT_FRACE_TELECOM_G729)
1809     Возвращает TEXT("France Telecom G729")
1810   Если (SubType.Data1 == WAVE_FORMAT_CODIAN)
1810     Возвращает TEXT("CODIAN")
1811   Если (SubType.Data1 == WAVE_FORMAT_FLAC)
1811     Возвращает TEXT("flac.sourceforge.net")
1815 Возвращает FString::Printf(TEXT("%s (%s)"), *GuidToString(SubType), *FourccToString(SubType.Data1))
```

<a id="sym-474622"></a>

## WmfMedia::TopologyStatusToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.cpp, строка 1819 · function

```
FString WmfMedia::TopologyStatusToString(MF_TOPOSTATUS Status)
```

AST · строки 1819–1833

```
1821 Выбор ветви — switch (Status)
1823   Ветка MF_TOPOSTATUS_ENDED
1823     Возвращает TEXT("Ended")
1824   Ветка MF_TOPOSTATUS_INVALID
1824     Возвращает TEXT("Invalid")
1825   Ветка MF_TOPOSTATUS_READY
1825     Возвращает TEXT("Ready")
1826   Ветка MF_TOPOSTATUS_SINK_SWITCHED
1826     Возвращает TEXT("Sink Switched")
1827   Ветка MF_TOPOSTATUS_STARTED_SOURCE
1827     Возвращает TEXT("Started Source")
1828   Ветка MF_TOPOSTATUS_DYNAMIC_CHANGED
1828     Возвращает TEXT("Dynamic Changed")
1830   Ветка default
1831     Возвращает FString::Printf(TEXT("Unknown status %i"), (int32)Status)
```

<a id="sym-474623"></a>

## WmfMedia::AttributeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 23 · prototype

```
FString WmfMedia::AttributeToString(const GUID & Guid)
```

[Разбор связанной реализации](symbols-0475.md#sym-474599)

Комментарий исходника

```
Convert a media attribute identifier to string.

@param Guid The unique identifier of the attribute.
@return The corresponding name string.
```

<a id="sym-474624"></a>

## WmfMedia::CaptureDeviceRoleToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 32 · prototype

```
FString WmfMedia::CaptureDeviceRoleToString(ERole Role)
```

[Разбор связанной реализации](symbols-0475.md#sym-474600)

Комментарий исходника

```
Convert a capture device role to string.

@param Role The device role to convert.
@return The corresponding string.
@see CaptureDeviceRoleToString, GuidToString, MajorTypeToString, MarkerTypeToString, MediaEventToString, ResultToString, SubTypeToString, TopologyStatusToString
```

<a id="sym-474625"></a>

## WmfMedia::CopyAttribute

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 42 · prototype

```
HRESULT WmfMedia::CopyAttribute(IMFAttributes * Src,IMFAttributes * Dest,const GUID & Key)
```

[Разбор связанной реализации](symbols-0475.md#sym-474601)

Комментарий исходника

```
Copy an attribute from one attribute collection to another.

@param Src The attribute collection to copy from.
@param Dest The attribute collection to copy to.
@param Key The key of the attribute to copy.
@return Result code.
```

<a id="sym-474626"></a>

## WmfMedia::CreateOutputType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 52 · prototype

```
TComPtr<IMFMediaType> WmfMedia::CreateOutputType(IMFMediaType & InputType,bool AllowNonStandardCodecs,bool IsVideoDevice)
```

[Разбор связанной реализации](symbols-0475.md#sym-474603)

Комментарий исходника

```
Create an output media type for the given input media type.

@param InputType The input type to create the output type for.
@param AllowNonStandardCodecs Whether non-standard codecs should be allowed.
@param Whether the media source is a video capture device (there are some limitations with those).
@return The output type, or NULL on error.
```

<a id="sym-474627"></a>

## WmfMedia::DumpAttributes

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 59 · prototype

```
FString WmfMedia::DumpAttributes(IMFAttributes & Attributes)
```

[Разбор связанной реализации](symbols-0475.md#sym-474604)

Комментарий исходника

```
Dump information about the given media type to the output log.

@param MediaType The media type.
```

<a id="sym-474628"></a>

## WmfMedia::EnumerateCaptureDevices

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 70 · prototype

```
void WmfMedia::EnumerateCaptureDevices(GUID DeviceType,TArray<TComPtr<IMFActivate>> & OutDevices)
```

[Разбор связанной реализации](symbols-0475.md#sym-474605)

Комментарий исходника

```
Enumerate the available capture devices.

The supported device types are MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_GUID for audio
capture devices and MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID for video capture devices.

@param DeviceType The type of devices to enumerate.
@param OutDevices Will contain the collection of found device source activators.
```

<a id="sym-474629"></a>

## WmfMedia::FormatTypeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 78 · prototype

```
FString WmfMedia::FormatTypeToString(GUID FormatType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474607)

Комментарий исходника

```
Convert an MF_MT_AM_FORMAT_TYPE value to string.

@param FormatType The unique identifier of the format type.
@return The corresponding string.
```

<a id="sym-474630"></a>

## WmfMedia::FrameRateToRatio

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 88 · prototype

```
bool WmfMedia::FrameRateToRatio(float FrameRate,int32 & OutNumerator,int32 & OutDenominator)
```

[Разбор связанной реализации](symbols-0475.md#sym-474608)

Комментарий исходника

```
Convert a floating point frame rate to an integer ratio.

@param OutNumerator Will contain the ratio's numerator.
@param OutDenominator Will contain the ratio's denominator.
@return true on success, false if the frame rate cannot be represented as a ratio.
@see RatioToFrameRate
```

<a id="sym-474631"></a>

## WmfMedia::FourccToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 97 · prototype

```
FString WmfMedia::FourccToString(unsigned long Fourcc)
```

[Разбор связанной реализации](symbols-0475.md#sym-474606)

Комментарий исходника

```
Convert a FOURCC code to string.

@param Fourcc The code to convert.
@return The corresponding string.
@see CaptureDeviceRoleToString, GuidToString, MajorTypeToString, MarkerTypeToString, MediaEventToString, ResultToString, SubTypeToString, TopologyStatusToString
```

<a id="sym-474632"></a>

## WmfMedia::GetCaptureDeviceInfo

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 109 · prototype

```
bool WmfMedia::GetCaptureDeviceInfo(IMFActivate & Device,FText & OutDisplayName,FString & OutInfo,bool & OutSoftwareDevice,FString & OutUrl)
```

[Разбор связанной реализации](symbols-0475.md#sym-474609)

Комментарий исходника

```
Get information about the given capture device.

@param Device The device.
@param OutDisplayName Will contain the device's human readable name.
@param OutInfo Will contain a device specific information string.
@param OutSoftwareDevice Will contain a flag indicating whether the device is software.
@param OutUrl Will contain the device's media URL string.
@return true on success, false otherwise.
```

<a id="sym-474633"></a>

## WmfMedia::GetSupportedMediaTypes

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 118 · prototype

```
const TArray<TComPtr<IMFMediaType>> & WmfMedia::GetSupportedMediaTypes(const GUID & MajorType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474610)

Комментарий исходника

```
Get the list of supported media types for the specified major type.

@param MajorType The major type to query, i.e. audio or video.
@return Media type collection.
@see IsSupportedMajorType
```

<a id="sym-474634"></a>

## WmfMedia::GetTopologyFromEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 127 · prototype

```
HRESULT WmfMedia::GetTopologyFromEvent(IMFMediaEvent & Event,TComPtr<IMFTopology> & OutTopology)
```

[Разбор связанной реализации](symbols-0475.md#sym-474611)

Комментарий исходника

```
Get the playback topology object from the given media event.

@param Event The event object.
@param OutTopology Will contain the topology.
@return Result code.
```

<a id="sym-474635"></a>

## WmfMedia::GuidToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 136 · prototype

```
FString WmfMedia::GuidToString(const GUID & Guid)
```

[Разбор связанной реализации](symbols-0475.md#sym-474612)

Комментарий исходника

```
Convert a Windows GUID to string.

@param Guid The GUID to convert.
@return The corresponding string.
@see CaptureDeviceRoleToString, FourccToString, MajorTypeToString, MarkerTypeToString, MediaEventToString, ResultToString, SubTypeToString, TopologyStatusToString
```

<a id="sym-474636"></a>

## WmfMedia::InterlaceModeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 144 · prototype

```
FString WmfMedia::InterlaceModeToString(MFVideoInterlaceMode Mode)
```

[Разбор связанной реализации](symbols-0475.md#sym-474613)

Комментарий исходника

```
Convert a video interlace mode to string.

@param Mode The interlace mode to convert.
@return The corresponding string.
```

<a id="sym-474637"></a>

## WmfMedia::IsSupportedMajorType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 153 · prototype

```
bool WmfMedia::IsSupportedMajorType(const GUID & MajorType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474614)

Комментарий исходника

```
Check whether the given major media type is supported.

@param Type The major type to check.
@return true if the type is supported, false otherwise.
@see GetSupportedMediaTypes
```

<a id="sym-474638"></a>

## WmfMedia::MajorTypeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 162 · prototype

```
FString WmfMedia::MajorTypeToString(const GUID & MajorType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474615)

Комментарий исходника

```
Convert a media major type to string.

@param MajorType The major type GUID to convert.
@return The corresponding string.
@see CaptureDeviceRoleToString, FourccToString, GuidToString, MarkerTypeToString, MediaEventToString, ResultToString, SubTypeToString, TopologyStatusToString
```

<a id="sym-474639"></a>

## WmfMedia::MarkerTypeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 171 · prototype

```
FString WmfMedia::MarkerTypeToString(MFSTREAMSINK_MARKER_TYPE MarkerType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474616)

Комментарий исходника

```
Convert a stream sink marker type to string.

@param MarkerType The marker type to convert.
@return The corresponding string.
@see CaptureDeviceRoleToString, FourccToString, GuidToString, MajorTypeToString, MediaEventToString, ResultToString, SubTypeToString, TopologyStatusToString
```

<a id="sym-474640"></a>

## WmfMedia::MediaEventToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 180 · prototype

```
FString WmfMedia::MediaEventToString(MediaEventType Event)
```

[Разбор связанной реализации](symbols-0475.md#sym-474617)

Комментарий исходника

```
Convert a media event to string.

@param Event The event code to convert.
@return The corresponding string.
@see CaptureDeviceRoleToString, FourccToString, GuidToString, MajorTypeToString, MarkerTypeToString, ResultToString, SubTypeToString, TopologyStatusToString
```

<a id="sym-474641"></a>

## WmfMedia::RatioToFrameRate

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 190 · prototype

```
float WmfMedia::RatioToFrameRate(int32 Numerator,int32 Denominator)
```

[Разбор связанной реализации](symbols-0475.md#sym-474618)

Комментарий исходника

```
Convert an integer ratio to a floating point frame rate.

@param Numerator The ratio's numerator.
@param Denominator The ratio's denominator.
@return The corresponding floating point value.
@see FrameRateToRatio
```

<a id="sym-474642"></a>

## WmfMedia::ResolveMediaSource

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 200 · prototype

```
TComPtr<IMFMediaSource> WmfMedia::ResolveMediaSource(TSharedPtr<FArchive,ESPMode::ThreadSafe> Archive,const FString & Url,bool Precache)
```

[Разбор связанной реализации](symbols-0475.md#sym-474619)

Комментарий исходника

```
Resolve a media source from an archive or URL.

@param Archive The archive to read media data from (optional).
@param Url The media source URL.
@param Precache Whether to precache media into RAM if URL is a local file.
@return The media source object, or NULL if it couldn't be resolved.
```

<a id="sym-474643"></a>

## WmfMedia::ResultToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 209 · prototype

```
FString WmfMedia::ResultToString(HRESULT Result)
```

[Разбор связанной реализации](symbols-0475.md#sym-474620)

Комментарий исходника

```
Convert an WMF HRESULT code to string.

@param Result The result code to convert.
@return The corresponding string.
@see CaptureDeviceRoleToString, FourccToString, GuidToString, MajorTypeToString, MarkerTypeToString, MediaEventToString, SubTypeToString, TopologyStatusToString
```

<a id="sym-474644"></a>

## WmfMedia::SubTypeToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 218 · prototype

```
FString WmfMedia::SubTypeToString(const GUID & SubType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474621)

Комментарий исходника

```
Convert a media sub-type to string.

@param SubType The sub-type GUID to convert.
@return The corresponding string.
@see CaptureDeviceRoleToString, FourccToString, GuidToString, MajorTypeToString, MarkerTypeToString, MediaEventToString, ResultToString, TopologyStatusToString
```

<a id="sym-474645"></a>

## WmfMedia::TopologyStatusToString

Plugins/Media/WmfMedia/Source/WmfMedia/Private/Wmf/WmfMediaUtils.h, строка 227 · prototype

```
FString WmfMedia::TopologyStatusToString(MF_TOPOSTATUS Status)
```

[Разбор связанной реализации](symbols-0475.md#sym-474622)

Комментарий исходника

```
Convert a WMF topology status to string.

@param Status The status to convert.
@return The corresponding string.
@see CaptureDeviceRoleToString, FourccToString, GuidToString, MajorTypeToString, MarkerTypeToString, MediaEventToString, ResultToString, SubTypeToString
```

<a id="sym-474646"></a>

## WmfMediaCodecManager::IsCodecSupported

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaCodecManager.cpp, строка 9 · function

```
bool WmfMediaCodecManager::IsCodecSupported(const GUID & InMajorType,const GUID & InSubType) const
```

AST · строки 9–19

```
11 Перебор — for (const TUniquePtr<IWmfMediaCodec>& Codec : RegisteredCodec)
13   Если (Codec->IsCodecSupported(InMajorType, InSubType))
15     Возвращает true
18 Возвращает false
```

<a id="sym-474647"></a>

## WmfMediaCodecManager::SetVideoFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaCodecManager.cpp, строка 21 · function

```
bool WmfMediaCodecManager::SetVideoFormat(const GUID & InSubType,GUID & OutVideoFormat) const
```

AST · строки 21–31

```
23 Перебор — for (const TUniquePtr<IWmfMediaCodec>& Codec : RegisteredCodec)
25   Если (Codec->SetVideoFormat(InSubType, OutVideoFormat))
27     Возвращает true
30 Возвращает false
```

<a id="sym-474648"></a>

## WmfMediaCodecManager::SetupDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaCodecManager.cpp, строка 33 · function

```
bool WmfMediaCodecManager::SetupDecoder(const GUID & InMajorType,const GUID & InSubType,TComPtr<IMFTopologyNode> & InDecoderNode,TComPtr<IMFTransform> & InTransform)
```

AST · строки 33–47

```
39 Перебор — for (const TUniquePtr<IWmfMediaCodec>& Codec : RegisteredCodec)
41   Если (Codec->SetupDecoder(InMajorType, InSubType, InDecoderNode, InTransform))
43     Возвращает true
46 Возвращает false
```

<a id="sym-474649"></a>

## WmfMediaCodecManager::AddCodec

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaCodecManager.cpp, строка 49 · function

```
void WmfMediaCodecManager::AddCodec(TUniquePtr<IWmfMediaCodec> InCodec)
```

AST · строки 49–57

```
51 Вызывает check(InCodec.IsValid())
52 Если (InCodec->IsHardwareAccelerated())
54   Вызывает GetMutableDefault<UWmfMediaSettings>()->EnableHardwareAcceleratedCodecRegistered()
56 Вызывает RegisteredCodec.Add(MoveTemp(InCodec))
```

<a id="sym-474650"></a>

## WmfMediaDecoder::WmfMediaDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 12 · function

```
WmfMediaDecoder::WmfMediaDecoder()
```

AST · строки 12–25

```
13 Инициализирует — : RefCount(0), InputType(NULL), OutputType(NULL), ImageWidthInPixels(0), ImageHeightInPixels(0), FrameRate{ 0 }, InputImageSize(0), OutputImageSize(0), InternalTimeStamp(0), SampleDuration(0), bIsExternalBufferEnabled(false)
24 Пустое тело функции.
```

<a id="sym-474651"></a>

## WmfMediaDecoder::~WmfMediaDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 27 · function

```
WmfMediaDecoder::~WmfMediaDecoder()
```

AST · строки 27–41

```
29 Вызывает RemoveDecoderFromMap()
32 Перебор — for (TArray<uint8>*& pBuffer : ExternalBufferPool)
34   Если (pBuffer != nullptr)
36     Операция — delete pBuffer
37     Записывает в pBuffer значение nullptr
```

<a id="sym-474652"></a>

## WmfMediaDecoder::AddRef

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 43 · function

```
ULONG WmfMediaDecoder::AddRef()
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-474653"></a>

## WmfMediaDecoder::Release

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 49 · function

```
ULONG WmfMediaDecoder::Release()
```

AST · строки 49–57

```
51 Объявляет — ULONG Count = FPlatformAtomics::InterlockedDecrement(&RefCount);
52 Если (Count == 0)
54   Операция — delete this
56 Возвращает Count
```

<a id="sym-474654"></a>

## WmfMediaDecoder::GetStreamLimits

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 60 · function

```
HRESULT WmfMediaDecoder::GetStreamLimits(DWORD * pdwInputMinimum,DWORD * pdwInputMaximum,DWORD * pdwOutputMinimum,DWORD * pdwOutputMaximum)
```

AST · строки 60–76

```
62 Если ((pdwInputMinimum == NULL) || (pdwInputMaximum == NULL) || (pdwOutputMinimum == NULL) || (pdwOutputMaximum == NULL))
67   Возвращает E_POINTER
70 Записывает в *pdwInputMinimum значение 1
71 Записывает в *pdwInputMaximum значение 1
72 Записывает в *pdwOutputMinimum значение 1
73 Записывает в *pdwOutputMaximum значение 1
75 Возвращает S_OK
```

<a id="sym-474655"></a>

## WmfMediaDecoder::GetStreamCount

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 78 · function

```
HRESULT WmfMediaDecoder::GetStreamCount(DWORD * pcInputStreams,DWORD * pcOutputStreams)
```

AST · строки 78–90

```
80 Если ((pcInputStreams == NULL) || (pcOutputStreams == NULL))
83   Возвращает E_POINTER
86 Записывает в *pcInputStreams значение 1
87 Записывает в *pcOutputStreams значение 1
89 Возвращает S_OK
```

<a id="sym-474656"></a>

## WmfMediaDecoder::GetStreamIDs

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 93 · function

```
HRESULT WmfMediaDecoder::GetStreamIDs(DWORD,DWORD *,DWORD,DWORD *)
```

AST · строки 93–96

```
95 Возвращает E_NOTIMPL
```

<a id="sym-474657"></a>

## WmfMediaDecoder::GetInputStreamInfo

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 99 · function

```
HRESULT WmfMediaDecoder::GetInputStreamInfo(DWORD dwInputStreamID,MFT_INPUT_STREAM_INFO * pStreamInfo)
```

AST · строки 99–118

```
101 Если (pStreamInfo == NULL)
103   Возвращает E_POINTER
106 Если (dwInputStreamID != 0)
108   Возвращает MF_E_INVALIDSTREAMNUMBER
111 Записывает в pStreamInfo->hnsMaxLatency значение 0
112 Записывает в pStreamInfo->dwFlags значение 0
113 Записывает в pStreamInfo->cbSize значение 1
114 Записывает в pStreamInfo->cbMaxLookahead значение 0
115 Записывает в pStreamInfo->cbAlignment значение 1
117 Возвращает S_OK
```

<a id="sym-474658"></a>

## WmfMediaDecoder::GetOutputStreamInfo

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 122 · function

```
HRESULT WmfMediaDecoder::GetOutputStreamInfo(DWORD dwOutputStreamID,MFT_OUTPUT_STREAM_INFO * pStreamInfo)
```

AST · строки 122–146

```
124 Если (pStreamInfo == NULL)
126   Возвращает E_POINTER
129 Если (dwOutputStreamID != 0)
131   Возвращает MF_E_INVALIDSTREAMNUMBER
134 Объявляет — FScopeLock Lock(&CriticalSection);
136 Записывает в pStreamInfo->dwFlags значение MFT_OUTPUT_STREAM_PROVIDES_SAMPLES | MFT_OUTPUT_STREAM_WHOLE_SAMPLES | MFT_OUTPUT_STREAM_SINGLE_SAMPLE_PER_BUFFER | MFT_OUTPUT_STREAM_FIXED_SAMPLE_SIZE
142 Записывает в pStreamInfo->cbSize значение 0
143 Записывает в pStreamInfo->cbAlignment значение 0
145 Возвращает S_OK
```

<a id="sym-474659"></a>

## WmfMediaDecoder::GetAttributes

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 149 · function

```
HRESULT WmfMediaDecoder::GetAttributes(IMFAttributes ** ppAttributes)
```

AST · строки 149–167

```
151 Объявляет — TComPtr<IMFAttributes> Attributes;
152 Объявляет — HRESULT hr = MFCreateAttributes(&Attributes, 1);
154 Если (SUCCEEDED(hr))
157   Объявляет — const GUID UE_MF_SA_D3D11_AWARE = { 0x206b4fc8, 0xfcf9, 0x4c51, { 0xaf, 0xe3, 0x97, 0x64, 0x36, 0x9e, 0x33, 0xa0 } };
158   Вызывает Attributes->SetUINT32(UE_MF_SA_D3D11_AWARE, TRUE)
159   Записывает в *ppAttributes значение Attributes
160   Вызывает (*ppAttributes)->AddRef()
161   Возвращает S_OK
163 Иначе
165   Возвращает E_NOTIMPL
```

<a id="sym-474660"></a>

## WmfMediaDecoder::GetInputStreamAttributes

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 171 · function

```
HRESULT WmfMediaDecoder::GetInputStreamAttributes(DWORD,IMFAttributes **)
```

AST · строки 171–174

```
173 Возвращает E_NOTIMPL
```

<a id="sym-474661"></a>

## WmfMediaDecoder::GetOutputStreamAttributes

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 177 · function

```
HRESULT WmfMediaDecoder::GetOutputStreamAttributes(DWORD,IMFAttributes **)
```

AST · строки 177–180

```
179 Возвращает E_NOTIMPL
```

<a id="sym-474662"></a>

## WmfMediaDecoder::DeleteInputStream

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 183 · function

```
HRESULT WmfMediaDecoder::DeleteInputStream(DWORD)
```

AST · строки 183–186

```
185 Возвращает E_NOTIMPL
```

<a id="sym-474663"></a>

## WmfMediaDecoder::AddInputStreams

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 189 · function

```
HRESULT WmfMediaDecoder::AddInputStreams(DWORD,DWORD *)
```

AST · строки 189–192

```
191 Возвращает E_NOTIMPL
```

<a id="sym-474664"></a>

## WmfMediaDecoder::GetInputAvailableType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 195 · function

```
HRESULT WmfMediaDecoder::GetInputAvailableType(DWORD,DWORD,IMFMediaType **)
```

AST · строки 195–198

```
197 Возвращает MF_E_NO_MORE_TYPES
```

<a id="sym-474665"></a>

## WmfMediaDecoder::SetInputType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 201 · function

```
HRESULT WmfMediaDecoder::SetInputType(DWORD dwInputStreamID,IMFMediaType * pType,DWORD dwFlags)
```

AST · строки 201–241

```
203 Если (dwInputStreamID != 0)
205   Возвращает MF_E_INVALIDSTREAMNUMBER
208 Если (dwFlags & ~MFT_SET_TYPE_TEST_ONLY)
210   Возвращает E_INVALIDARG
213 Объявляет — HRESULT hr = S_OK;
215 Объявляет — FScopeLock Lock(&CriticalSection);
217 Объявляет — BOOL bReallySet = ((dwFlags & MFT_SET_TYPE_TEST_ONLY) == 0);
219 Если (HasPendingOutput())
221   Записывает в hr значение MF_E_TRANSFORM_CANNOT_CHANGE_MEDIATYPE_WHILE_PROCESSING
224 Если (SUCCEEDED(hr))
226   Если (pType)
228     Записывает в hr значение OnCheckInputType(pType)
232 Если (SUCCEEDED(hr))
234   Если (bReallySet)
236     Записывает в hr значение OnSetInputType(pType)
240 Возвращает hr
```

<a id="sym-474666"></a>

## WmfMediaDecoder::SetOutputType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 244 · function

```
HRESULT WmfMediaDecoder::SetOutputType(DWORD dwOutputStreamID,IMFMediaType * pType,DWORD dwFlags)
```

AST · строки 244–284

```
246 Если (dwOutputStreamID != 0)
248   Возвращает MF_E_INVALIDSTREAMNUMBER
251 Если (dwFlags & ~MFT_SET_TYPE_TEST_ONLY)
253   Возвращает E_INVALIDARG
256 Объявляет — HRESULT hr = S_OK;
258 Объявляет — FScopeLock Lock(&CriticalSection);
260 Объявляет — BOOL bReallySet = ((dwFlags & MFT_SET_TYPE_TEST_ONLY) == 0);
262 Если (HasPendingOutput())
264   Записывает в hr значение MF_E_TRANSFORM_CANNOT_CHANGE_MEDIATYPE_WHILE_PROCESSING
267 Если (SUCCEEDED(hr))
269   Если (pType)
271     Записывает в hr значение OnCheckOutputType(pType)
275 Если (SUCCEEDED(hr))
277   Если (bReallySet)
279     Записывает в hr значение OnSetOutputType(pType)
283 Возвращает hr
```

<a id="sym-474667"></a>

## WmfMediaDecoder::GetInputCurrentType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 287 · function

```
HRESULT WmfMediaDecoder::GetInputCurrentType(DWORD dwInputStreamID,IMFMediaType ** ppType)
```

AST · строки 287–315

```
289 Если (ppType == NULL)
291   Возвращает E_POINTER
294 Если (dwInputStreamID != 0)
296   Возвращает MF_E_INVALIDSTREAMNUMBER
299 Объявляет — FScopeLock Lock(&CriticalSection);
301 Объявляет — HRESULT hr = S_OK;
303 Если (!InputType)
305   Записывает в hr значение MF_E_TRANSFORM_TYPE_NOT_SET
308 Если (SUCCEEDED(hr))
310   Записывает в *ppType значение InputType
311   Вызывает (*ppType)->AddRef()
314 Возвращает hr
```

<a id="sym-474668"></a>

## WmfMediaDecoder::GetOutputCurrentType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 318 · function

```
HRESULT WmfMediaDecoder::GetOutputCurrentType(DWORD dwOutputStreamID,IMFMediaType ** ppType)
```

AST · строки 318–346

```
320 Если (ppType == NULL)
322   Возвращает E_POINTER
325 Если (dwOutputStreamID != 0)
327   Возвращает MF_E_INVALIDSTREAMNUMBER
330 Объявляет — FScopeLock Lock(&CriticalSection);
332 Объявляет — HRESULT hr = S_OK;
334 Если (!OutputType)
336   Записывает в hr значение MF_E_TRANSFORM_TYPE_NOT_SET
339 Если (SUCCEEDED(hr))
341   Записывает в *ppType значение OutputType
342   Вызывает (*ppType)->AddRef()
345 Возвращает hr
```

<a id="sym-474669"></a>

## WmfMediaDecoder::GetInputStatus

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 349 · function

```
HRESULT WmfMediaDecoder::GetInputStatus(DWORD dwInputStreamID,DWORD * pdwFlags)
```

AST · строки 349–373

```
351 Если (pdwFlags == NULL)
353   Возвращает E_POINTER
356 Если (dwInputStreamID != 0)
358   Возвращает MF_E_INVALIDSTREAMNUMBER
361 Объявляет — FScopeLock Lock(&CriticalSection);
363 Если (HasPendingOutput())
365   Записывает в *pdwFlags значение MFT_INPUT_STATUS_ACCEPT_DATA
367 Иначе
369   Записывает в *pdwFlags значение 0
372 Возвращает S_OK
```

<a id="sym-474670"></a>

## WmfMediaDecoder::GetOutputStatus

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 376 · function

```
HRESULT WmfMediaDecoder::GetOutputStatus(DWORD * pdwFlags)
```

AST · строки 376–395

```
378 Если (pdwFlags == NULL)
380   Возвращает E_POINTER
383 Объявляет — FScopeLock Lock(&CriticalSection);
385 Если (HasPendingOutput())
387   Записывает в *pdwFlags значение MFT_OUTPUT_STATUS_SAMPLE_READY
389 Иначе
391   Записывает в *pdwFlags значение 0
394 Возвращает S_OK
```

<a id="sym-474671"></a>

## WmfMediaDecoder::SetOutputBounds

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 398 · function

```
HRESULT WmfMediaDecoder::SetOutputBounds(LONGLONG,LONGLONG)
```

AST · строки 398–401

```
400 Возвращает E_NOTIMPL
```

<a id="sym-474672"></a>

## WmfMediaDecoder::ProcessEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 404 · function

```
HRESULT WmfMediaDecoder::ProcessEvent(DWORD,IMFMediaEvent * pEvent)
```

AST · строки 404–419

```
406 Объявляет — MediaEventType EventType = MEUnknown;
407 Вызывает pEvent->GetType(&EventType)
409 Если (EventType == MEStreamThinMode)
411   Объявляет — PROPVARIANT Value;
412   Вызывает pEvent->GetValue(&Value)
413   Возвращает S_OK
415 Иначе
417   Возвращает E_NOTIMPL
```

<a id="sym-474673"></a>

## WmfMediaDecoder::OnCheckOutputType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 422 · function

```
HRESULT WmfMediaDecoder::OnCheckOutputType(IMFMediaType * InMediaType)
```

AST · строки 422–463

```
424 Если (OutputType)
426   Объявляет — DWORD dwFlags = 0;
427   Если (S_OK == OutputType->IsEqual(InMediaType, &dwFlags))
429     Возвращает S_OK
431   Иначе
433     Возвращает MF_E_INVALIDTYPE
437 Если (InputType == NULL)
439   Возвращает MF_E_TRANSFORM_TYPE_NOT_SET
442 Объявляет — HRESULT hr = S_OK;
443 Объявляет — BOOL bMatch = FALSE;
445 Объявляет — TComPtr<IMFMediaType> OurType;
447 Записывает в hr значение GetOutputAvailableType(0, 0, &OurType)
449 Если (SUCCEEDED(hr))
451   Записывает в hr значение OurType->Compare(InMediaType, MF_ATTRIBUTES_MATCH_OUR_ITEMS, &bMatch)
454 Если (SUCCEEDED(hr))
456   Если (!bMatch)
458     Записывает в hr значение MF_E_INVALIDTYPE
462 Возвращает hr
```

<a id="sym-474674"></a>

## WmfMediaDecoder::OnSetOutputType

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 466 · function

```
HRESULT WmfMediaDecoder::OnSetOutputType(IMFMediaType * InMediaType)
```

AST · строки 466–472

```
468 Записывает в OutputType значение InMediaType
469 Вызывает OutputType->AddRef()
471 Возвращает S_OK
```

<a id="sym-474675"></a>

## WmfMediaDecoder::OnDiscontinuity

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 475 · function

```
HRESULT WmfMediaDecoder::OnDiscontinuity()
```

AST · строки 475–480

```
477 Записывает в InternalTimeStamp значение 0
478 Вызывает EmplyQueues()
479 Возвращает S_OK
```

<a id="sym-474676"></a>

## WmfMediaDecoder::OnFlush

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 483 · function

```
HRESULT WmfMediaDecoder::OnFlush()
```

AST · строки 483–487

```
485 Вызывает OnDiscontinuity()
486 Возвращает S_OK
```

<a id="sym-474677"></a>

## WmfMediaDecoder::AllocateExternalBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 489 · function

```
TArray<uint8> * WmfMediaDecoder::AllocateExternalBuffer(uint64 InTimeStamp,int32 InSize)
```

AST · строки 489–553

```
491 Объявляет — FScopeLock Lock(&BufferCriticalSection);
494 Объявляет — TArray<uint8>** ppArray = MapTimeStampToExternalBuffer.Find(InTimeStamp);
495 Объявляет — TArray<uint8>* pBuffer = (ppArray != nullptr) ? (*ppArray) : nullptr;
496 Если (pBuffer == nullptr)
499   Если (ExternalBufferPool.Num() > 0)
502     Объявляет — int32 Index = 0;
503     Цикл — for (Index = 0; Index < ExternalBufferPool.Num(); ++Index)
505       Записывает в pBuffer значение ExternalBufferPool[Index]
506       Если (pBuffer->Num() == InSize)
508         Выходит из ближайшего цикла или switch — break;
513     Если (Index >= ExternalBufferPool.Num())
515       Записывает в Index значение 0
516       Записывает в pBuffer значение ExternalBufferPool[Index]
520     Вызывает ExternalBufferPool.RemoveAtSwap(Index)
522   Иначе
525     Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "WmfMediaDecoder::AllocateExternalBuffer new array.")
526     Записывает в pBuffer значение new TArray<uint8>()
530   Вызывает MapTimeStampToExternalBuffer.Emplace(InTimeStamp, pBuffer)
534 Если (pBuffer->Num() != InSize)
538   Объявляет — uint8* pData = pBuffer->GetData();
539   Объявляет — FScopeLock MapLock(&GetMapBufferCriticalSection());
540   Объявляет — TMap<uint8*, WmfMediaDecoder*>& Map = GetMapBufferToDecoder();
541   Вызывает Map.Remove(pData)
544   Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "WmfMediaDecoder::AllocateExternalBuffer new buffer size:%d old:%d", InSize, pBuffer->Num())
545   Вызывает pBuffer->SetNum(InSize)
548   Записывает в pData значение pBuffer->GetData()
549   Вызывает Map.Add(pData, this)
552 Возвращает pBuffer
```

<a id="sym-474678"></a>

## WmfMediaDecoder::IsExternalBufferSupported

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 555 · function

```
bool WmfMediaDecoder::IsExternalBufferSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 555–558

```
557 Возвращает false
```

<a id="sym-474679"></a>

## WmfMediaDecoder::EnableExternalBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 560 · function

```
void WmfMediaDecoder::EnableExternalBuffer(bool bInEnable)
```

Выполняет присваивание bIsExternalBufferEnabled из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–563

```
562 Записывает в bIsExternalBufferEnabled значение bInEnable
```

<a id="sym-474680"></a>

## WmfMediaDecoder::GetExternalBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 565 · function

```
bool WmfMediaDecoder::GetExternalBuffer(TArray<uint8> & InBuffer,uint64 TimeStamp)
```

AST · строки 565–583

```
567 Объявляет — FScopeLock Lock(&BufferCriticalSection);
569 Объявляет — TArray<uint8>* pBuffer = nullptr;
570 Вызывает MapTimeStampToExternalBuffer.RemoveAndCopyValue(TimeStamp, pBuffer)
572 Если (pBuffer != nullptr)
575   Записывает в InBuffer значение MoveTemp(*pBuffer)
578   Вызывает ExternalBufferPool.Add(pBuffer)
579   Возвращает true
582 Возвращает false
```

<a id="sym-474681"></a>

## WmfMediaDecoder::ReturnExternalBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 585 · function

```
void WmfMediaDecoder::ReturnExternalBuffer(TArray<uint8> & InBuffer)
```

AST · строки 585–597

```
588 Объявляет — FScopeLock Lock(&GetMapBufferCriticalSection());
589 Объявляет — TMap<uint8*, WmfMediaDecoder*>& Map = GetMapBufferToDecoder();
590 Объявляет — WmfMediaDecoder** ppDecoder = Map.Find(InBuffer.GetData());
593 Если ((ppDecoder != nullptr) && ((*ppDecoder)!= nullptr))
595   Вызывает (*ppDecoder)->ReturnExternalBufferInternal(InBuffer)
```

<a id="sym-474682"></a>

## WmfMediaDecoder::ReturnExternalBufferInternal

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 599 · function

```
void WmfMediaDecoder::ReturnExternalBufferInternal(TArray<uint8> & InBuffer)
```

AST · строки 599–624

```
601 Объявляет — FScopeLock Lock(&BufferCriticalSection);
604 Объявляет — TArray<uint8>* pEmptyBuffer = nullptr;
605 Перебор — for (TArray<uint8>* pBuffer : ExternalBufferPool)
607   Если (pBuffer->Num() == 0)
609     Записывает в pEmptyBuffer значение pBuffer
610     Выходит из ближайшего цикла или switch — break;
615 Если (pEmptyBuffer == nullptr)
617   Записывает в pEmptyBuffer значение new TArray<uint8>()
618   Вызывает ExternalBufferPool.Add(pEmptyBuffer)
619   Вызывает UE_LOGF(LogWmfMedia, VeryVerbose, "WmfMediaDecoder::ReturnExternalBufferInternal new array.")
623 Записывает в *pEmptyBuffer значение MoveTemp(InBuffer)
```

<a id="sym-474683"></a>

## WmfMediaDecoder::RemoveDecoderFromMap

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 626 · function

```
void WmfMediaDecoder::RemoveDecoderFromMap()
```

AST · строки 626–640

```
628 Если (bIsExternalBufferEnabled)
630   Объявляет — FScopeLock Lock(&GetMapBufferCriticalSection());
631   Объявляет — TMap<uint8*, WmfMediaDecoder*>& Map = GetMapBufferToDecoder();
632   Цикл — for (TMap<uint8*, WmfMediaDecoder*>::TIterator It = Map.CreateIterator(); It; ++It)
634     Если (It.Value() == this)
636       Вызывает It.RemoveCurrent()
```

<a id="sym-474684"></a>

## WmfMediaDecoder::GetMapBufferCriticalSection

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 642 · function

```
FCriticalSection & WmfMediaDecoder::GetMapBufferCriticalSection()
```

Границы Ctags · строки 642–646

```
644 Объявляет — static FCriticalSection MapbufferCriticalSection;
645 Возвращает MapbufferCriticalSection
```

<a id="sym-474685"></a>

## WmfMediaDecoder::GetMapBufferToDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 648 · function

```
TMap<uint8 *,WmfMediaDecoder * > & WmfMediaDecoder::GetMapBufferToDecoder()
```

Границы Ctags · строки 648–652

```
650 Объявляет — static TMap<uint8*, WmfMediaDecoder*> Map;
651 Возвращает Map
```

<a id="sym-474686"></a>

## WmfMediaDecoder::EmplyQueues

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 654 · function

```
void WmfMediaDecoder::EmplyQueues()
```

AST · строки 654–658

```
656 Вызывает InputQueue.Empty()
657 Вызывает OutputQueue.Empty()
```

<a id="sym-474687"></a>

## WmfMediaDecoder::ProcessInput

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaCodec/WmfMediaDecoder.cpp, строка 661 · function

```
HRESULT WmfMediaDecoder::ProcessInput(DWORD dwInputStreamID,IMFSample * pSample,DWORD dwFlags)
```

AST · строки 661–722

```
663 Если (pSample == NULL)
665   Возвращает E_POINTER
668 Если (dwInputStreamID != 0)
670   Возвращает MF_E_INVALIDSTREAMNUMBER
673 Если (dwFlags != 0)
675   Возвращает E_INVALIDARG
678 Объявляет — FScopeLock Lock(&CriticalSection);
680 Объявляет — HRESULT hr = S_OK;
682 Если (!InputType || !OutputType)
684   Записывает в hr значение MF_E_NOTACCEPTING
686 Иначе
686   Если (!OutputQueue.IsEmpty())
688     Записывает в hr значение MF_E_NOTACCEPTING
691 Объявляет — TComPtr<IMFMediaBuffer> MediaBuffer;
693 Если (SUCCEEDED(hr))
695   Записывает в hr значение pSample->ConvertToContiguousBuffer(&MediaBuffer)
698 Объявляет — BYTE *Data = nullptr;
699 Объявляет — DWORD DataSize = 0;
701 Если (SUCCEEDED(hr))
703   Записывает в hr значение MediaBuffer->Lock(&Data, NULL, &DataSize)
706 Если (SUCCEEDED(hr))
708   Объявляет — LONGLONG SampleTimeStamp = 0;
709   Если (FAILED(pSample->GetSampleTime(&SampleTimeStamp)))
711     Записывает в SampleTimeStamp значение InternalTimeStamp
714   Записывает в hr значение InternalProcessInput(SampleTimeStamp, Data, DataSize)
716   Обновляет InternalTimeStamp операцией += с SampleDuration
719 Вызывает MediaBuffer->Unlock()
721 Возвращает hr
```

<a id="sym-474688"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY(LogWmfMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-474689"></a>

## IWmfMediaModule::~IWmfMediaModule

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 38 · function

```
IWmfMediaModule::~IWmfMediaModule()
```

AST · строки 38–41

```
39 Пустое тело функции.
```

<a id="sym-474690"></a>

## FWmfMediaModule::FWmfMediaModule

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 53 · function

```
FWmfMediaModule::FWmfMediaModule()
```

AST · строки 53–55

```
54 Инициализирует — : Initialized(false)
55 Пустое тело функции.
```

<a id="sym-474691"></a>

## FWmfMediaModule::EnumerateAudioCaptureDevices

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 61 · function

```
void FWmfMediaModule::EnumerateAudioCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

AST · строки 61–66

```
63 Ветка препроцессора — #if WMFMEDIA_SUPPORTED_PLATFORM
64   Вызывает EnumerateCaptureDevices(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_GUID, OutDeviceInfos)
```

<a id="sym-474692"></a>

## FWmfMediaModule::EnumerateVideoCaptureDevices

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 68 · function

```
void FWmfMediaModule::EnumerateVideoCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

AST · строки 68–73

```
70 Ветка препроцессора — #if WMFMEDIA_SUPPORTED_PLATFORM
71   Вызывает EnumerateCaptureDevices(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID, OutDeviceInfos)
```

<a id="sym-474693"></a>

## FWmfMediaModule::IsInitialized

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 79 · function

```
bool FWmfMediaModule::IsInitialized() const
```

AST · строки 79–82

```
81 Возвращает Initialized
```

<a id="sym-474694"></a>

## FWmfMediaModule::CreatePlayer

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 84 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FWmfMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 84–96

```
86 Ветка препроцессора — #if WMFMEDIA_SUPPORTED_PLATFORM
87   Если (!Initialized)
89     Возвращает nullptr
92   Возвращает MakeShareable(new FWmfMediaPlayer(EventSink))
93   Ветка препроцессора — #else
94     Возвращает nullptr
```

<a id="sym-474695"></a>

## FWmfMediaModule::StartupModule

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 102 · function

```
void FWmfMediaModule::StartupModule()
```

AST · строки 102–141

```
104 Ветка препроцессора — #if WMFMEDIA_SUPPORTED_PLATFORM
107   Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("WmfMedia"))->GetBaseDir(), TEXT("Shaders"));
108   Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/WmfMedia"), PluginShaderDir)
111   Если (!LoadRequiredLibraries())
113     Вызывает UE_LOGF(LogWmfMedia, Log, "Failed to load required Windows Media Foundation libraries")
115     Завершает вызов без значения
119   Объявляет — HRESULT Result = MFStartup(MF_VERSION);
121   Если (FAILED(Result))
123     Вызывает UE_LOGF(LogWmfMedia, Log, "Failed to initialize Windows Media Foundation, Error %i", Result)
125     Завершает вызов без значения
129   Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
131   Если (MediaModule != nullptr)
133     Вызывает MediaModule->RegisterCaptureSupport(*this)
136   Записывает в CodecManager значение MakeUnique<WmfMediaCodecManager>()
138   Записывает в Initialized значение true
```

<a id="sym-474696"></a>

## FWmfMediaModule::ShutdownModule

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 143 · function

```
void FWmfMediaModule::ShutdownModule()
```

AST · строки 143–165

```
145 Ветка препроцессора — #if WMFMEDIA_SUPPORTED_PLATFORM
146   Если (!Initialized)
148     Завершает вызов без значения
152   Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
154   Если (MediaModule != nullptr)
156     Вызывает MediaModule->UnregisterCaptureSupport(*this)
160   Вызывает MFShutdown()
162   Записывает в Initialized значение false
```

<a id="sym-474697"></a>

## FWmfMediaModule::EnumerateCaptureDevices

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 178 · function

```
void FWmfMediaModule::EnumerateCaptureDevices(GUID DeviceType,TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

AST · строки 178–204

```
180 Объявляет — TArray<TComPtr<IMFActivate>> Devices;
181 Вызывает WmfMedia::EnumerateCaptureDevices(DeviceType, Devices)
183 Перебор — for (auto& Device : Devices)
185   Объявляет — FMediaCaptureDeviceInfo DeviceInfo;
186   Объявляет — bool SoftwareDevice = false;
188   Если (!WmfMedia::GetCaptureDeviceInfo(*Device, DeviceInfo.DisplayName, DeviceInfo.Info, SoftwareDevice, DeviceInfo.Url))
190     Переходит к следующей итерации — continue;
193   Если (DeviceType == MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID)
195     Записывает в DeviceInfo.Type значение SoftwareDevice ? EMediaCaptureDeviceType::VideoSoftware : EMediaCaptureDeviceType::Video
197   Иначе
199     Записывает в DeviceInfo.Type значение EMediaCaptureDeviceType::Audio
202   Вызывает OutDeviceInfos.Add(MoveTemp(DeviceInfo))
```

<a id="sym-474698"></a>

## FWmfMediaModule::LoadRequiredLibraries

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 211 · function

```
bool FWmfMediaModule::LoadRequiredLibraries()
```

AST · строки 211–242

```
213 Если (LoadLibraryW(TEXT("shlwapi.dll")) == nullptr)
215   Вызывает UE_LOGF(LogWmfMedia, Log, "Failed to load shlwapi.dll")
217   Возвращает false
220 Если (LoadLibraryW(TEXT("mf.dll")) == nullptr)
222   Вызывает UE_LOGF(LogWmfMedia, Log, "Failed to load mf.dll")
224   Возвращает false
227 Если (LoadLibraryW(TEXT("mfplat.dll")) == nullptr)
229   Вызывает UE_LOGF(LogWmfMedia, Log, "Failed to load mfplat.dll")
231   Возвращает false
234 Если (LoadLibraryW(TEXT("mfplay.dll")) == nullptr)
236   Вызывает UE_LOGF(LogWmfMedia, Log, "Failed to load mfplay.dll")
238   Возвращает false
241 Возвращает true
```

<a id="sym-474699"></a>

## IMPLEMENT_MODULE

Plugins/Media/WmfMedia/Source/WmfMedia/Private/WmfMediaModule.cpp, строка 253 · prototype

```
IMPLEMENT_MODULE(FWmfMediaModule,WmfMedia)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-474700"></a>

## IWmfMediaCodec::~IWmfMediaCodec

Plugins/Media/WmfMedia/Source/WmfMedia/Public/IWmfMediaCodec.h, строка 15 · prototype

```
IWmfMediaCodec::~IWmfMediaCodec()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-474701"></a>

## IWmfMediaCodec::IsCodecSupported

Plugins/Media/WmfMedia/Source/WmfMedia/Public/IWmfMediaCodec.h, строка 16 · function

```
bool IWmfMediaCodec::IsCodecSupported(const GUID & InMajorType,const GUID & InSubType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-474702"></a>

## IWmfMediaCodec::SetVideoFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Public/IWmfMediaCodec.h, строка 17 · function

```
bool IWmfMediaCodec::SetVideoFormat(const GUID & InSubType,GUID & OutVideoFormat) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-474703"></a>

## IWmfMediaCodec::SetupDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Public/IWmfMediaCodec.h, строка 18 · function

```
bool IWmfMediaCodec::SetupDecoder(const GUID & InMajorType,const GUID & InSubType,TComPtr<IMFTopologyNode> & InDecoderNode,TComPtr<IMFTransform> & InTransform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–25

```
24 Возвращает false
```

<a id="sym-474704"></a>

## IWmfMediaCodec::IsHardwareAccelerated

Plugins/Media/WmfMedia/Source/WmfMedia/Public/IWmfMediaCodec.h, строка 26 · function

```
bool IWmfMediaCodec::IsHardwareAccelerated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-474705"></a>

## IWmfMediaModule::IsInitialized

Plugins/Media/WmfMedia/Source/WmfMedia/Public/IWmfMediaModule.h, строка 26 · prototype

```
bool IWmfMediaModule::IsInitialized() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474706"></a>

## IWmfMediaModule::Get

Plugins/Media/WmfMedia/Source/WmfMedia/Public/IWmfMediaModule.h, строка 29 · function

```
IWmfMediaModule * IWmfMediaModule::Get()
```

AST · строки 29–33

```
31 Объявляет — static const FName ModuleName = "WmfMedia";
32 Возвращает FModuleManager::GetModulePtr<IWmfMediaModule>(ModuleName)
```

<a id="sym-474707"></a>

## IWmfMediaModule::CreatePlayer

Plugins/Media/WmfMedia/Source/WmfMedia/Public/IWmfMediaModule.h, строка 41 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> IWmfMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474708"></a>

## IWmfMediaModule::GetCodecManager

Plugins/Media/WmfMedia/Source/WmfMedia/Public/IWmfMediaModule.h, строка 42 · function

```
WmfMediaCodecManager * IWmfMediaModule::GetCodecManager()
```

Возвращает результат CodecManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает CodecManager.Get()
```

<a id="sym-474709"></a>

## IWmfMediaModule::~IWmfMediaModule

Plugins/Media/WmfMedia/Source/WmfMedia/Public/IWmfMediaModule.h, строка 47 · prototype

```
IWmfMediaModule::~IWmfMediaModule()
```

[Разбор связанной реализации](symbols-0475.md#sym-474689)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-474710"></a>

## WmfMediaCodecGenerator::WmfMediaCodecGenerator

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecGenerator.h, строка 13 · function

```
WmfMediaCodecGenerator::WmfMediaCodecGenerator(bool bInIsHardwareAccelerated)
```

Выполняет присваивание bIsHardwareAccelerated из bInIsHardwareAccelerated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в bIsHardwareAccelerated значение bInIsHardwareAccelerated
```

<a id="sym-474711"></a>

## WmfMediaCodecGenerator::~WmfMediaCodecGenerator

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecGenerator.h, строка 18 · prototype

```
WmfMediaCodecGenerator::~WmfMediaCodecGenerator()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-474712"></a>

## WmfMediaCodecGenerator::IsCodecSupported

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecGenerator.h, строка 20 · function

```
bool WmfMediaCodecGenerator::IsCodecSupported(const GUID & InMajorType,const GUID & InSubType) const
```

AST · строки 20–28

```
22 Если (InMajorType != T::GetMajorType())
24   Возвращает false
27 Возвращает T::IsSupported(InSubType)
```

<a id="sym-474713"></a>

## WmfMediaCodecGenerator::SetVideoFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecGenerator.h, строка 30 · function

```
bool WmfMediaCodecGenerator::SetVideoFormat(const GUID & InSubType,GUID & OutVideoFormat) const
```

Возвращает результат T::SetOutputFormat с аргументами InSubType, OutVideoFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает T::SetOutputFormat(InSubType, OutVideoFormat)
```

<a id="sym-474714"></a>

## WmfMediaCodecGenerator::SetupDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecGenerator.h, строка 35 · function

```
bool WmfMediaCodecGenerator::SetupDecoder(const GUID & InMajorType,const GUID & InSubType,TComPtr<IMFTopologyNode> & InDecoderNode,TComPtr<IMFTransform> & InTransform)
```

AST · строки 35–55

```
41 Если (!IsCodecSupported(InMajorType, InSubType))
43   Возвращает false
46 Объявляет — HRESULT Result = ::MFCreateTopologyNode(MF_TOPOLOGY_TRANSFORM_NODE, &InDecoderNode);
48 Если (FAILED(Result))
50   Возвращает false
53 Записывает в InTransform значение new T()
54 Возвращает true
```

<a id="sym-474715"></a>

## WmfMediaCodecGenerator::IsHardwareAccelerated

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecGenerator.h, строка 57 · function

```
bool WmfMediaCodecGenerator::IsHardwareAccelerated() const
```

AST · строки 57–60

```
59 Возвращает bIsHardwareAccelerated
```

<a id="sym-474716"></a>

## WmfMediaCodecManager::WmfMediaCodecManager

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecManager.h, строка 19 · prototype

```
WmfMediaCodecManager::WmfMediaCodecManager()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-474717"></a>

## WmfMediaCodecManager::WmfMediaCodecManager

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecManager.h, строка 20 · prototype

```
WmfMediaCodecManager::WmfMediaCodecManager(const WmfMediaCodecManager &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-474718"></a>

## WmfMediaCodecManager::WmfMediaCodecManager

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecManager.h, строка 21 · prototype

```
WmfMediaCodecManager::WmfMediaCodecManager(WmfMediaCodecManager &&)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-474719"></a>

## WmfMediaCodecManager::operator =

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecManager.h, строка 22 · prototype

```
WmfMediaCodecManager & WmfMediaCodecManager::operator =(const WmfMediaCodecManager &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-474720"></a>

## WmfMediaCodecManager::IsCodecSupported

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecManager.h, строка 24 · prototype

```
UE_API bool WmfMediaCodecManager::IsCodecSupported(const GUID & InMajorType,const GUID & InSubType) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474646)

<a id="sym-474721"></a>

## WmfMediaCodecManager::SetVideoFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecManager.h, строка 25 · prototype

```
UE_API bool WmfMediaCodecManager::SetVideoFormat(const GUID & InSubType,GUID & OutVideoFormat) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474647)

<a id="sym-474722"></a>

## WmfMediaCodecManager::SetupDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecManager.h, строка 26 · prototype

```
UE_API bool WmfMediaCodecManager::SetupDecoder(const GUID & InMajorType,const GUID & InSubType,TComPtr<IMFTopologyNode> & InDecoderNode,TComPtr<IMFTransform> & InTransform)
```

[Разбор связанной реализации](symbols-0475.md#sym-474648)

<a id="sym-474723"></a>

## WmfMediaCodecManager::AddCodec

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaCodecManager.h, строка 32 · prototype

```
UE_API void WmfMediaCodecManager::AddCodec(TUniquePtr<IWmfMediaCodec> InCodec)
```

[Разбор связанной реализации](symbols-0475.md#sym-474649)

<a id="sym-474724"></a>

## WmfMediaDecoder::WmfMediaDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 31 · prototype

```
UE_API WmfMediaDecoder::WmfMediaDecoder()
```

[Разбор связанной реализации](symbols-0475.md#sym-474650)

<a id="sym-474725"></a>

## WmfMediaDecoder::~WmfMediaDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 32 · prototype

```
UE_API WmfMediaDecoder::~WmfMediaDecoder()
```

[Разбор связанной реализации](symbols-0475.md#sym-474651)

<a id="sym-474726"></a>

## WmfMediaDecoder::GetMajorType

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 34 · function

```
GUID WmfMediaDecoder::GetMajorType()
```

AST · строки 34–34

```
34 Возвращает MFMediaType_Video
```

<a id="sym-474727"></a>

## WmfMediaDecoder::AddRef

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 36 · prototype

```
UE_API ULONG STDMETHODCALLTYPE WmfMediaDecoder::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-474728"></a>

## WmfMediaDecoder::Release

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 37 · prototype

```
UE_API ULONG STDMETHODCALLTYPE WmfMediaDecoder::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-474729"></a>

## WmfMediaDecoder::GetStreamLimits

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 38 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetStreamLimits(DWORD * pdwInputMinimum,DWORD * pdwInputMaximum,DWORD * pdwOutputMinimum,DWORD * pdwOutputMaximum)
```

Реализация для этой записи пока не установлена.

<a id="sym-474730"></a>

## WmfMediaDecoder::GetStreamCount

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 39 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetStreamCount(DWORD * pcInputStreams,DWORD * pcOutputStreams)
```

Реализация для этой записи пока не установлена.

<a id="sym-474731"></a>

## WmfMediaDecoder::GetStreamIDs

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 40 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetStreamIDs(DWORD dwInputIDArraySize,DWORD * pdwInputIDs,DWORD dwOutputIDArraySize,DWORD * pdwOutputIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-474732"></a>

## WmfMediaDecoder::GetInputStreamInfo

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 41 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetInputStreamInfo(DWORD dwInputStreamID,MFT_INPUT_STREAM_INFO * pStreamInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-474733"></a>

## WmfMediaDecoder::GetOutputStreamInfo

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 42 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetOutputStreamInfo(DWORD dwOutputStreamID,MFT_OUTPUT_STREAM_INFO * pStreamInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-474734"></a>

## WmfMediaDecoder::GetAttributes

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 43 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetAttributes(IMFAttributes ** pAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-474735"></a>

## WmfMediaDecoder::GetInputStreamAttributes

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 44 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetInputStreamAttributes(DWORD dwInputStreamID,IMFAttributes ** ppAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-474736"></a>

## WmfMediaDecoder::GetOutputStreamAttributes

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 45 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetOutputStreamAttributes(DWORD dwOutputStreamID,IMFAttributes ** ppAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-474737"></a>

## WmfMediaDecoder::DeleteInputStream

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 46 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::DeleteInputStream(DWORD dwStreamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-474738"></a>

## WmfMediaDecoder::AddInputStreams

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 47 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::AddInputStreams(DWORD cStreams,DWORD * adwStreamIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-474739"></a>

## WmfMediaDecoder::GetInputAvailableType

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 48 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetInputAvailableType(DWORD dwInputStreamID,DWORD dwTypeIndex,IMFMediaType ** ppType)
```

Реализация для этой записи пока не установлена.

<a id="sym-474740"></a>

## WmfMediaDecoder::SetInputType

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 49 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::SetInputType(DWORD dwInputStreamID,IMFMediaType * pType,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-474741"></a>

## WmfMediaDecoder::SetOutputType

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 50 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::SetOutputType(DWORD dwOutputStreamID,IMFMediaType * pType,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-474742"></a>

## WmfMediaDecoder::GetInputCurrentType

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 51 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetInputCurrentType(DWORD dwInputStreamID,IMFMediaType ** ppType)
```

Реализация для этой записи пока не установлена.

<a id="sym-474743"></a>

## WmfMediaDecoder::GetOutputCurrentType

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 52 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetOutputCurrentType(DWORD dwOutputStreamID,IMFMediaType ** ppType)
```

Реализация для этой записи пока не установлена.

<a id="sym-474744"></a>

## WmfMediaDecoder::GetInputStatus

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 53 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetInputStatus(DWORD dwInputStreamID,DWORD * pdwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-474745"></a>

## WmfMediaDecoder::GetOutputStatus

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 54 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::GetOutputStatus(DWORD * pdwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-474746"></a>

## WmfMediaDecoder::SetOutputBounds

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 55 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::SetOutputBounds(LONGLONG hnsLowerBound,LONGLONG hnsUpperBound)
```

Реализация для этой записи пока не установлена.

<a id="sym-474747"></a>

## WmfMediaDecoder::ProcessEvent

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 56 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::ProcessEvent(DWORD dwInputStreamID,IMFMediaEvent * pEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-474748"></a>

## WmfMediaDecoder::ProcessInput

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 57 · prototype

```
UE_API HRESULT STDMETHODCALLTYPE WmfMediaDecoder::ProcessInput(DWORD dwInputStreamID,IMFSample * pSample,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-474749"></a>

## WmfMediaDecoder::OnSetOutputType

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 59 · prototype

```
UE_API HRESULT WmfMediaDecoder::OnSetOutputType(IMFMediaType * InMediaType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474674)

<a id="sym-474750"></a>

## WmfMediaDecoder::OnFlush

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 60 · prototype

```
UE_API HRESULT WmfMediaDecoder::OnFlush()
```

[Разбор связанной реализации](symbols-0475.md#sym-474676)

<a id="sym-474751"></a>

## WmfMediaDecoder::OnDiscontinuity

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 61 · prototype

```
UE_API HRESULT WmfMediaDecoder::OnDiscontinuity()
```

[Разбор связанной реализации](symbols-0475.md#sym-474675)

<a id="sym-474752"></a>

## WmfMediaDecoder::IsExternalBufferSupported

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 68 · prototype

```
UE_API bool WmfMediaDecoder::IsExternalBufferSupported() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474678)

Комментарий исходника

```
See if this decoder supports external buffers.

@return True if so.
```

<a id="sym-474753"></a>

## WmfMediaDecoder::EnableExternalBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 75 · prototype

```
UE_API void WmfMediaDecoder::EnableExternalBuffer(bool bInEnable)
```

[Разбор связанной реализации](symbols-0475.md#sym-474679)

Комментарий исходника

```
Call this to use our external buffers and not Windows.

@param bInEnable True to use external.
```

<a id="sym-474754"></a>

## WmfMediaDecoder::IsExternalBufferEnabled

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 82 · function

```
bool WmfMediaDecoder::IsExternalBufferEnabled() const
```

AST · строки 82–82

```
82 Возвращает bIsExternalBufferEnabled
```

<a id="sym-474755"></a>

## WmfMediaDecoder::GetExternalBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 93 · prototype

```
UE_API bool WmfMediaDecoder::GetExternalBuffer(TArray<uint8> & InBuffer,uint64 TimeStamp)
```

[Разбор связанной реализации](symbols-0475.md#sym-474680)

Комментарий исходника

```
Call this to get a decoded external buffer from the decoder.
InBuffer does not need to have any space.
This will move the data to InBuffer.

@return True if a buffer was found.
@param InBuffer This will be updated with the data of the buffer.
@param TimeStamp TimeStamp of the requested buffer.
```

<a id="sym-474756"></a>

## WmfMediaDecoder::ReturnExternalBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 101 · prototype

```
UE_API void WmfMediaDecoder::ReturnExternalBuffer(TArray<uint8> & InBuffer)
```

[Разбор связанной реализации](symbols-0475.md#sym-474681)

Комментарий исходника

```
Call this to return an external buffer to the decoder.
The data in InBuffer will be moved out.

@param InBuffer Buffer to return.
```

<a id="sym-474757"></a>

## WmfMediaDecoder::AllocateExternalBuffer

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 111 · prototype

```
UE_API TArray<uint8> * WmfMediaDecoder::AllocateExternalBuffer(uint64 InTimeStamp,int32 InSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474677)

Комментарий исходника

```
Call this to get an external buffer to decode into.

@param InTimeStamp TimeStamp for the buffer.
@param InSize Desired size of this buffer.
```

<a id="sym-474758"></a>

## WmfMediaDecoder::OnCheckInputType

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 115 · prototype

```
HRESULT WmfMediaDecoder::OnCheckInputType(IMFMediaType * InMediaType)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474759"></a>

## WmfMediaDecoder::OnSetInputType

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 116 · prototype

```
HRESULT WmfMediaDecoder::OnSetInputType(IMFMediaType * InMediaType)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474760"></a>

## WmfMediaDecoder::HasPendingOutput

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 117 · prototype

```
bool WmfMediaDecoder::HasPendingOutput() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474761"></a>

## WmfMediaDecoder::InternalProcessInput

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 118 · prototype

```
HRESULT WmfMediaDecoder::InternalProcessInput(LONGLONG InTimeStamp,BYTE * InData,DWORD InDataSize)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474762"></a>

## WmfMediaDecoder::EmplyQueues

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 120 · prototype

```
UE_API void WmfMediaDecoder::EmplyQueues()
```

[Разбор связанной реализации](symbols-0475.md#sym-474686)

<a id="sym-474763"></a>

## WmfMediaDecoder::OnCheckOutputType

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 121 · prototype

```
UE_API HRESULT WmfMediaDecoder::OnCheckOutputType(IMFMediaType * InMediaType)
```

[Разбор связанной реализации](symbols-0475.md#sym-474673)

<a id="sym-474764"></a>

## WmfMediaDecoder::ReturnExternalBufferInternal

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 128 · prototype

```
UE_API void WmfMediaDecoder::ReturnExternalBufferInternal(TArray<uint8> & InBuffer)
```

[Разбор связанной реализации](symbols-0475.md#sym-474682)

Комментарий исходника

```
Call this to return an external buffer to the decoder.

@param InBuffer Buffer to return.
```

<a id="sym-474765"></a>

## WmfMediaDecoder::RemoveDecoderFromMap

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 133 · prototype

```
UE_API void WmfMediaDecoder::RemoveDecoderFromMap()
```

[Разбор связанной реализации](symbols-0475.md#sym-474683)

Комментарий исходника

```
Removes this decoder from the map from GetMapBufferToDecoder.
```

<a id="sym-474766"></a>

## WmfMediaDecoder::GetMapBufferCriticalSection

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 138 · prototype

```
UE_API FCriticalSection & WmfMediaDecoder::GetMapBufferCriticalSection()
```

[Разбор связанной реализации](symbols-0475.md#sym-474684)

Комментарий исходника

```
Access to the map from GetMapBufferToDecoder should be guarded with this.
```

<a id="sym-474767"></a>

## WmfMediaDecoder::GetMapBufferToDecoder

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCodec/WmfMediaDecoder.h, строка 144 · prototype

```
UE_API TMap<uint8 *,WmfMediaDecoder * > & WmfMediaDecoder::GetMapBufferToDecoder()
```

[Разбор связанной реализации](symbols-0475.md#sym-474685)

Комментарий исходника

```
Returns a map that lets you find which decoder a buffer is using.
Lock GetMapBufferCriticalSection before using this.
```

<a id="sym-474768"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaCommon.h, строка 59 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWmfMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the WmfMedia module.
```

<a id="sym-474769"></a>

## FWmfMediaHardwareVideoDecodingParameters::ConvertTextureFormat_RenderThread

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingRendering.h, строка 12 · prototype

```
bool FWmfMediaHardwareVideoDecodingParameters::ConvertTextureFormat_RenderThread(FRHICommandListImmediate & RHICmdList,FWmfMediaHardwareVideoDecodingTextureSample * InSample,FTextureRHIRef InDstTexture)
```

[Разбор связанной реализации](symbols-0475.md#sym-474333)

<a id="sym-474770"></a>

## FWmfMediaHardwareVideoDecodingShader::FWmfMediaHardwareVideoDecodingShader

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 33 · prototype

```
FWmfMediaHardwareVideoDecodingShader::FWmfMediaHardwareVideoDecodingShader()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-474771"></a>

## FWmfMediaHardwareVideoDecodingShader::FWmfMediaHardwareVideoDecodingShader

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 34 · function

```
FWmfMediaHardwareVideoDecodingShader::FWmfMediaHardwareVideoDecodingShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 34–37

```
35 Инициализирует — : FGlobalShader(Initializer)
36 Пустое тело функции.
```

<a id="sym-474772"></a>

## FWmfMediaHardwareVideoDecodingShader::ShouldCompilePermutation

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 39 · function

```
bool FWmfMediaHardwareVideoDecodingShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 39–43

```
41 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) || (IsPCPlatform(Parameters.Platform) && !IsOpenGLPlatform(Parameters.Platform))
```

<a id="sym-474773"></a>

## FWmfMediaHardwareVideoDecodingShader::ModifyCompilationEnvironment

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 45 · function

```
void FWmfMediaHardwareVideoDecodingShader::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-474774"></a>

## FWmfMediaHardwareVideoDecodingShader::GetCommonParameters

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 50 · function

```
FHardwareVideoDecodingShaderParams FWmfMediaHardwareVideoDecodingShader::GetCommonParameters(bool InIsOutputSrgb)
```

AST · строки 50–61

```
52 Объявляет — FHardwareVideoDecodingShaderParams Parameters{};
54 Записывает в Parameters.PointClampedSamplerY значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
56 Записывает в Parameters.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(MediaShaders::YuvToRgbRec709Scaled, MediaShaders::YUVOffset8bits)
59 Записывает в Parameters.SrgbToLinear значение InIsOutputSrgb ? 1 : 0
60 Возвращает Parameters
```

<a id="sym-474775"></a>

## FWmfMediaHardwareVideoDecodingShader::GetParameters

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 63 · function

```
FHardwareVideoDecodingShaderParams FWmfMediaHardwareVideoDecodingShader::GetParameters(FRHIShaderResourceView * InTextureY,FRHIShaderResourceView * InTextureUV,bool InIsOutputSrgb,bool InFilterUV=true)
```

AST · строки 63–81

```
65 Объявляет — FHardwareVideoDecodingShaderParams Parameters = GetCommonParameters(InIsOutputSrgb);
67 Записывает в Parameters.TextureY значение InTextureY
68 Записывает в Parameters.TextureUV значение InTextureUV
70 Если (InFilterUV)
72   Записывает в Parameters.BilinearClampedSamplerUV значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
73   Записывает в Parameters.BilinearClampedSamplerUVAlpha значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
75 Иначе
77   Записывает в Parameters.BilinearClampedSamplerUV значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
78   Записывает в Parameters.BilinearClampedSamplerUVAlpha значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
80 Возвращает Parameters
```

<a id="sym-474776"></a>

## FWmfMediaHardwareVideoDecodingShader::GetParameters

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 83 · function

```
FHardwareVideoDecodingShaderParams FWmfMediaHardwareVideoDecodingShader::GetParameters(FRHIShaderResourceView * InTextureRGBA,bool InIsOutputSrgb)
```

AST · строки 83–89

```
85 Объявляет — FHardwareVideoDecodingShaderParams Parameters = GetCommonParameters(InIsOutputSrgb);
86 Записывает в Parameters.TextureY значение InTextureRGBA
87 Записывает в Parameters.BilinearClampedSamplerUV значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
88 Возвращает Parameters
```

<a id="sym-474777"></a>

## FHardwareVideoDecodingVS::DECLARE_GLOBAL_SHADER

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 95 · prototype

```
FHardwareVideoDecodingVS::DECLARE_GLOBAL_SHADER(FHardwareVideoDecodingVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-474778"></a>

## FHardwareVideoDecodingVS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 96 · prototype

```
FHardwareVideoDecodingVS::SHADER_USE_PARAMETER_STRUCT(FHardwareVideoDecodingVS,FWmfMediaHardwareVideoDecodingShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-474779"></a>

## FHardwareVideoDecodingPS::DECLARE_GLOBAL_SHADER

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 102 · prototype

```
FHardwareVideoDecodingPS::DECLARE_GLOBAL_SHADER(FHardwareVideoDecodingPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-474780"></a>

## FHardwareVideoDecodingPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 103 · prototype

```
FHardwareVideoDecodingPS::SHADER_USE_PARAMETER_STRUCT(FHardwareVideoDecodingPS,FWmfMediaHardwareVideoDecodingShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-474781"></a>

## FHardwareVideoDecodingPassThroughPS::DECLARE_GLOBAL_SHADER

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 109 · prototype

```
FHardwareVideoDecodingPassThroughPS::DECLARE_GLOBAL_SHADER(FHardwareVideoDecodingPassThroughPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-474782"></a>

## FHardwareVideoDecodingPassThroughPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 110 · prototype

```
FHardwareVideoDecodingPassThroughPS::SHADER_USE_PARAMETER_STRUCT(FHardwareVideoDecodingPassThroughPS,FWmfMediaHardwareVideoDecodingShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-474783"></a>

## FHardwareVideoDecodingY416PS::DECLARE_GLOBAL_SHADER

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 116 · prototype

```
FHardwareVideoDecodingY416PS::DECLARE_GLOBAL_SHADER(FHardwareVideoDecodingY416PS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-474784"></a>

## FHardwareVideoDecodingY416PS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 117 · prototype

```
FHardwareVideoDecodingY416PS::SHADER_USE_PARAMETER_STRUCT(FHardwareVideoDecodingY416PS,FWmfMediaHardwareVideoDecodingShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-474785"></a>

## FHardwareVideoDecodingYCoCgPS::DECLARE_GLOBAL_SHADER

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 124 · prototype

```
FHardwareVideoDecodingYCoCgPS::DECLARE_GLOBAL_SHADER(FHardwareVideoDecodingYCoCgPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-474786"></a>

## FHardwareVideoDecodingYCoCgPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 125 · prototype

```
FHardwareVideoDecodingYCoCgPS::SHADER_USE_PARAMETER_STRUCT(FHardwareVideoDecodingYCoCgPS,FWmfMediaHardwareVideoDecodingShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-474787"></a>

## FHardwareVideoDecodingYCoCgAlphaPS::DECLARE_GLOBAL_SHADER

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 132 · prototype

```
FHardwareVideoDecodingYCoCgAlphaPS::DECLARE_GLOBAL_SHADER(FHardwareVideoDecodingYCoCgAlphaPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-474788"></a>

## FHardwareVideoDecodingYCoCgAlphaPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingShaders.h, строка 133 · prototype

```
FHardwareVideoDecodingYCoCgAlphaPS::SHADER_USE_PARAMETER_STRUCT(FHardwareVideoDecodingYCoCgAlphaPS,FWmfMediaHardwareVideoDecodingShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-474789"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::FWmfMediaHardwareVideoDecodingTextureSample

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 32 · function

```
FWmfMediaHardwareVideoDecodingTextureSample::FWmfMediaHardwareVideoDecodingTextureSample()
```

AST · строки 32–37

```
33 Инициализирует — : FWmfMediaTextureSample() , Format(PF_Unknown) , AlphaFormat(PF_Unknown) , bIsDestinationTextureSRGB(false)
37 Пустое тело функции.
```

<a id="sym-474790"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::InitializeSourceTexture

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 53 · prototype

```
ID3D11Texture2D * FWmfMediaHardwareVideoDecodingTextureSample::InitializeSourceTexture(const TRefCountPtr<ID3D11Device> & InD3D11Device,FMediaTimeStamp InTime,FTimespan InDuration,const FIntPoint & InDim,EPixelFormat InFormat,EMediaTextureSampleFormat InMediaTextureSampleFormat)
```

[Разбор связанной реализации](symbols-0475.md#sym-474334)

Комментарий исходника

```
Initialize shared texture from Wmf device

@param InD3D11Device WMF device to create shared texture from
@param InTime The sample time (in the player's local clock).
@param InDuration The sample duration
@param InDim texture dimension to create
@param InFormat texture format to create
@param InMediaTextureSampleFormat Media texture sample format
@param InCreateFlags texture create flag
@return The texture resource object that will hold the sample data.
```

<a id="sym-474791"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::SetPixelFormat

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 63 · function

```
void FWmfMediaHardwareVideoDecodingTextureSample::SetPixelFormat(EPixelFormat InFormat)
```

Выполняет присваивание Format из InFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в Format значение InFormat
```

<a id="sym-474792"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::SetIsDestinationTextureSRGB

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 70 · function

```
void FWmfMediaHardwareVideoDecodingTextureSample::SetIsDestinationTextureSRGB(bool bIsSRGB)
```

Выполняет присваивание bIsDestinationTextureSRGB из bIsSRGB. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в bIsDestinationTextureSRGB значение bIsSRGB
```

<a id="sym-474793"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::SetAlphaTexture

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 77 · function

```
void FWmfMediaHardwareVideoDecodingTextureSample::SetAlphaTexture(EPixelFormat InFormat)
```

Выполняет присваивание AlphaFormat из InFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в AlphaFormat значение InFormat
```

<a id="sym-474794"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::GetMediaTextureSampleConverter

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 84 · function

```
IMediaTextureSampleConverter * FWmfMediaHardwareVideoDecodingTextureSample::GetMediaTextureSampleConverter()
```

AST · строки 84–92

```
87 Если (FPlatformMisc::VerifyWindowsVersion(6, 2))
89   Возвращает (SourceTexture.IsValid() || DestinationTexture.IsValid() || IsBufferExternal()) ? this : nullptr
91 Возвращает nullptr
```

<a id="sym-474795"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::Convert

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 97 · function

```
bool FWmfMediaHardwareVideoDecodingTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

AST · строки 97–101

```
99 Вызывает FWmfMediaHardwareVideoDecodingParameters::ConvertTextureFormat_RenderThread(RHICmdList, this, InDstTexture)
100 Возвращает true
```

<a id="sym-474796"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::GetSourceTexture

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 108 · function

```
TComPtr<ID3D11Texture2D> FWmfMediaHardwareVideoDecodingTextureSample::GetSourceTexture() const
```

AST · строки 108–111

```
110 Возвращает SourceTexture
```

<a id="sym-474797"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::GetOrCreateDestinationTexture

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 119 · function

```
FTextureRHIRef FWmfMediaHardwareVideoDecodingTextureSample::GetOrCreateDestinationTexture(FRHICommandListBase & RHICmdList)
```

AST · строки 119–143

```
121 Если (DestinationTexture.IsValid() && DestinationTexture->GetSizeX() == Dim.X && DestinationTexture->GetSizeY() == Dim.Y)
123   Объявляет — ETextureCreateFlags CurrentFlags = DestinationTexture->GetFlags();
124   Объявляет — bool bIsCurrentSRGB = EnumHasAnyFlags(CurrentFlags, ETextureCreateFlags::SRGB);
125   Если (bIsCurrentSRGB == bIsDestinationTextureSRGB)
127     Возвращает DestinationTexture
131 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FWmfMediaHardwareVideoDecodingTextureSample_DestinationTexture"), Dim, Format) .SetFlags(ETextureCreateFlags::DisableSRVCreation);
135 Если (bIsDestinationTextureSRGB)
137   Вызывает Desc.AddFlags(ETextureCreateFlags::SRGB)
140 Записывает в DestinationTexture значение RHICmdList.CreateTexture(Desc)
142 Возвращает DestinationTexture
```

<a id="sym-474798"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::GetOrCreateDestinationAlphaTexture

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 151 · function

```
FTextureRHIRef FWmfMediaHardwareVideoDecodingTextureSample::GetOrCreateDestinationAlphaTexture(FRHICommandListBase & RHICmdList)
```

AST · строки 151–165

```
153 Если (DestinationAlphaTexture.IsValid() && DestinationAlphaTexture->GetSizeX() == Dim.X && DestinationAlphaTexture->GetSizeY() == Dim.Y)
155   Возвращает DestinationAlphaTexture
158 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FWmfMediaHardwareVideoDecodingTextureSample_DestinationAlphaTexture"), Dim, AlphaFormat) .SetFlags(ETextureCreateFlags::DisableSRVCreation);
162 Записывает в DestinationAlphaTexture значение RHICmdList.CreateTexture(Desc)
164 Возвращает DestinationAlphaTexture
```

<a id="sym-474799"></a>

## FWmfMediaHardwareVideoDecodingTextureSample::ShutdownPoolable

Plugins/Media/WmfMedia/Source/WmfMedia/Public/WmfMediaHardwareVideoDecodingTextureSample.h, строка 172 · prototype

```
void FWmfMediaHardwareVideoDecodingTextureSample::ShutdownPoolable()
```

[Разбор связанной реализации](symbols-0475.md#sym-474335)

<a id="sym-474800"></a>

## UWmfFileMediaSourceFactory::UWmfFileMediaSourceFactory

Plugins/Media/WmfMedia/Source/WmfMediaEditor/Private/WmfFileMediaSourceFactory.cpp, строка 14 · function

```
UWmfFileMediaSourceFactory::UWmfFileMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–37

```
15 Инициализирует — : Super(ObjectInitializer)
17 Вызывает Formats.Add(TEXT("3g2;3G2 Multimedia Stream"))
18 Вызывает Formats.Add(TEXT("3gp;3GP Video Stream"))
19 Вызывает Formats.Add(TEXT("3gp2;3GPP2 Multimedia File"))
20 Вызывает Formats.Add(TEXT("3gpp;3GPP Multimedia File"))
21 Вызывает Formats.Add(TEXT("aac;MPEG-2 Advanced Audio Coding File"))
22 Вызывает Formats.Add(TEXT("adts;Audio Data Transport Stream"))
23 Вызывает Formats.Add(TEXT("asf;ASF Media File"))
24 Вызывает Formats.Add(TEXT("avi;Audio Video Interleave File"))
25 Вызывает Formats.Add(TEXT("m4a;Apple MPEG-4 Audio"))
26 Вызывает Formats.Add(TEXT("m4v;Apple MPEG-4 Video"))
27 Вызывает Formats.Add(TEXT("mov;Apple QuickTime Movie"))
28 Вызывает Formats.Add(TEXT("mp4;MPEG-4 Movie"))
29 Вызывает Formats.Add(TEXT("sami;Synchronized Accessible Media Interchange (SAMI) File"))
30 Вызывает Formats.Add(TEXT("smi;Synchronized Multimedia Integration (SMIL) File"))
31 Вызывает Formats.Add(TEXT("wav;Wave Audio File"))
32 Вызывает Formats.Add(TEXT("wma;Windows Media Audio"))
33 Вызывает Formats.Add(TEXT("wmv;Windows Media Video"))
35 Записывает в SupportedClass значение UFileMediaSource::StaticClass()
36 Записывает в bEditorImport значение true
```

<a id="sym-474801"></a>

## UWmfFileMediaSourceFactory::FactoryCanImport

Plugins/Media/WmfMedia/Source/WmfMediaEditor/Private/WmfFileMediaSourceFactory.cpp, строка 43 · function

```
bool UWmfFileMediaSourceFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 43–50

```
47 Объявляет — const FString FileExtension = FPaths::GetExtension(Filename);
49 Возвращает (FileExtension.ToUpper() != FString("WAV"))
```

<a id="sym-474802"></a>

## UWmfFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/WmfMedia/Source/WmfMediaEditor/Private/WmfFileMediaSourceFactory.cpp, строка 53 · function

```
UObject * UWmfFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 53–59

```
55 Объявляет — UFileMediaSource* MediaSource = NewObject<UFileMediaSource>(InParent, InClass, InName, Flags);
56 Вызывает MediaSource->SetFilePath(CurrentFilename)
58 Возвращает MediaSource
```

<a id="sym-474803"></a>

## UWmfFileMediaSourceFactory::FactoryCanImport

Plugins/Media/WmfMedia/Source/WmfMediaEditor/Private/WmfFileMediaSourceFactory.h, строка 23 · prototype

```
bool UWmfFileMediaSourceFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0475.md#sym-474801)

<a id="sym-474804"></a>

## UWmfFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/WmfMedia/Source/WmfMediaEditor/Private/WmfFileMediaSourceFactory.h, строка 24 · prototype

```
UObject * UWmfFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0475.md#sym-474802)

<a id="sym-474805"></a>

## FWmfMediaEditorModule::StartupModule

Plugins/Media/WmfMedia/Source/WmfMediaEditor/Private/WmfMediaEditorModule.cpp, строка 16 · function

```
void FWmfMediaEditorModule::StartupModule()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-474806"></a>

## FWmfMediaEditorModule::ShutdownModule

Plugins/Media/WmfMedia/Source/WmfMediaEditor/Private/WmfMediaEditorModule.cpp, строка 17 · function

```
void FWmfMediaEditorModule::ShutdownModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-474807"></a>

## IMPLEMENT_MODULE

Plugins/Media/WmfMedia/Source/WmfMediaEditor/Private/WmfMediaEditorModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FWmfMediaEditorModule,WmfMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-474808"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogWmfMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-474809"></a>

## FWmfMediaFactoryModule::FWmfMediaFactoryModule

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 41 · function

```
FWmfMediaFactoryModule::FWmfMediaFactoryModule()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-474810"></a>

## FWmfMediaFactoryModule::CanPlayUrl

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 47 · function

```
bool FWmfMediaFactoryModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 47–50

```
49 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-474811"></a>

## FWmfMediaFactoryModule::GetPlayabilityConfidenceScore

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 52 · function

```
int32 FWmfMediaFactoryModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 52–104

```
54 Объявляет — FString Scheme;
55 Объявляет — FString Location;
58 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
60   Если (OutErrors != nullptr)
62     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
65   Возвращает 0
68 Если (!SupportedUriSchemes.Contains(Scheme))
70   Если (OutErrors != nullptr)
72     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
75   Возвращает 0
79 Если (Scheme == TEXT("file"))
81   Объявляет — const FString Extension = FPaths::GetExtension(Location, false);
83   Если (!SupportedFileExtensions.Contains(Extension))
85     Если (OutErrors != nullptr)
87       Вызывает OutErrors->Add(FText::Format(LOCTEXT("ExtensionNotSupported", "The file extension '{0}' is not supported"), FText::FromString(Extension)))
90     Возвращает 0
95 Если ((OutWarnings != nullptr) && (Options != nullptr))
97   Если (Options->GetMediaOption("PrecacheFile", false) && (Scheme != TEXT("file")))
99     Вызывает OutWarnings->Add(LOCTEXT("PrecachingNotSupported", "Precaching is supported for local files only"))
103 Возвращает 80
```

<a id="sym-474812"></a>

## FWmfMediaFactoryModule::CreatePlayer

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 106 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FWmfMediaFactoryModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 106–110

```
108 Объявляет — auto WmfMediaModule = FModuleManager::LoadModulePtr<IWmfMediaModule>("WmfMedia");
109 Возвращает (WmfMediaModule != nullptr) ? WmfMediaModule->CreatePlayer(EventSink) : nullptr
```

<a id="sym-474813"></a>

## FWmfMediaFactoryModule::GetDisplayName

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 112 · function

```
FText FWmfMediaFactoryModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerDisplayName", "Windows Media Foundation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает LOCTEXT("MediaPlayerDisplayName", "Windows Media Foundation")
```

<a id="sym-474814"></a>

## FWmfMediaFactoryModule::GetPlayerName

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 117 · function

```
FName FWmfMediaFactoryModule::GetPlayerName() const
```

AST · строки 117–121

```
119 Объявляет — static FName PlayerName(TEXT("WmfMedia"));
120 Возвращает PlayerName
```

<a id="sym-474815"></a>

## FWmfMediaFactoryModule::GetPlayerPluginGUID

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 123 · function

```
FGuid FWmfMediaFactoryModule::GetPlayerPluginGUID() const
```

AST · строки 123–127

```
125 Объявляет — static FGuid PlayerPluginGUID(0x82f2a4c0, 0x225448c6, 0x853ff0a3, 0x0a2b08b7);
126 Возвращает PlayerPluginGUID
```

<a id="sym-474816"></a>

## FWmfMediaFactoryModule::GetSupportedPlatforms

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 129 · function

```
const TArray<FString> & FWmfMediaFactoryModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 129–132

```
131 Возвращает SupportedPlatforms
```

<a id="sym-474817"></a>

## FWmfMediaFactoryModule::SupportsFeature

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 134 · function

```
bool FWmfMediaFactoryModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 134–144

```
136 Возвращает ((Feature == EMediaFeature::AudioSamples) || (Feature == EMediaFeature::AudioTracks) || (Feature == EMediaFeature::CaptionTracks) || (Feature == EMediaFeature::MetadataTracks) || (Feature == EMediaFeature::OverlaySamples) || (Feature == EMediaFeature::SubtitleTracks) || (Feature == EMediaFeature::VideoSamples) || (Feature == EMediaFeature::VideoTracks))
```

<a id="sym-474818"></a>

## FWmfMediaFactoryModule::StartupModule

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 150 · function

```
void FWmfMediaFactoryModule::StartupModule()
```

AST · строки 150–209

```
153 Вызывает SupportedFileExtensions.Add(TEXT("3g2"))
154 Вызывает SupportedFileExtensions.Add(TEXT("3gp"))
155 Вызывает SupportedFileExtensions.Add(TEXT("3gp2"))
156 Вызывает SupportedFileExtensions.Add(TEXT("3gpp"))
157 Вызывает SupportedFileExtensions.Add(TEXT("aac"))
158 Вызывает SupportedFileExtensions.Add(TEXT("adts"))
159 Вызывает SupportedFileExtensions.Add(TEXT("asf"))
160 Вызывает SupportedFileExtensions.Add(TEXT("avi"))
161 Вызывает SupportedFileExtensions.Add(TEXT("m2ts"))
162 Вызывает SupportedFileExtensions.Add(TEXT("m4a"))
163 Вызывает SupportedFileExtensions.Add(TEXT("m4v"))
164 Вызывает SupportedFileExtensions.Add(TEXT("mov"))
165 Вызывает SupportedFileExtensions.Add(TEXT("mp4"))
166 Вызывает SupportedFileExtensions.Add(TEXT("sami"))
167 Вызывает SupportedFileExtensions.Add(TEXT("smi"))
168 Вызывает SupportedFileExtensions.Add(TEXT("wav"))
169 Вызывает SupportedFileExtensions.Add(TEXT("wma"))
170 Вызывает SupportedFileExtensions.Add(TEXT("wmv"))
173 Вызывает SupportedPlatforms.Add(TEXT("Windows"))
174 Вызывает AddSupportedPlatform(FGuid(0x5636fbc1, 0xd2b54f62, 0xac8e7d4f, 0xb184b45a))
177 Вызывает SupportedUriSchemes.Add(TEXT("audcap"))
178 Вызывает SupportedUriSchemes.Add(TEXT("file"))
179 Вызывает SupportedUriSchemes.Add(TEXT("http"))
180 Вызывает SupportedUriSchemes.Add(TEXT("httpd"))
181 Вызывает SupportedUriSchemes.Add(TEXT("https"))
182 Вызывает SupportedUriSchemes.Add(TEXT("mms"))
183 Вызывает SupportedUriSchemes.Add(TEXT("rtsp"))
184 Вызывает SupportedUriSchemes.Add(TEXT("rtspt"))
185 Вызывает SupportedUriSchemes.Add(TEXT("rtspu"))
186 Вызывает SupportedUriSchemes.Add(TEXT("vidcap"))
188 Ветка препроцессора — #if WITH_EDITOR
190   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
192   Если (SettingsModule != nullptr)
194     Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "WmfMedia", LOCTEXT("WmfMediaSettingsName", "WMF Media"), LOCTEXT("WmfMediaSettingsDescription", "Configure the WMF Media plug-in."), GetMutableDefault<UWmfMediaSettings>() )
203 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
205 Если (MediaModule != nullptr)
207   Вызывает MediaModule->RegisterPlayerFactory(*this)
```

<a id="sym-474819"></a>

## FWmfMediaFactoryModule::ShutdownModule

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 211 · function

```
void FWmfMediaFactoryModule::ShutdownModule()
```

AST · строки 211–230

```
214 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
216 Если (MediaModule != nullptr)
218   Вызывает MediaModule->UnregisterPlayerFactory(*this)
221 Ветка препроцессора — #if WITH_EDITOR
223   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
225   Если (SettingsModule != nullptr)
227     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "WmfMedia")
```

<a id="sym-474820"></a>

## FWmfMediaFactoryModule::AddSupportedPlatform

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 233 · function

```
void FWmfMediaFactoryModule::AddSupportedPlatform(const FGuid & PlatformGuid)
```

AST · строки 233–244

```
235 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
236 Если (MediaModule)
238   Объявляет — FName PlatformName = MediaModule->GetPlatformName(PlatformGuid);
239   Если (!PlatformName.IsNone())
241     Вызывает SupportedPlatforms.Add(PlatformName.ToString())
```

<a id="sym-474821"></a>

## IMPLEMENT_MODULE

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryModule.cpp, строка 259 · prototype

```
IMPLEMENT_MODULE(FWmfMediaFactoryModule,WmfMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-474822"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Private/WmfMediaFactoryPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWmfMediaFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the WmfMediaFactory module.
```

<a id="sym-474823"></a>

## UWmfMediaSettings::UWmfMediaSettings

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Public/WmfMediaSettings.cpp, строка 7 · function

```
UWmfMediaSettings::UWmfMediaSettings()
```

AST · строки 7–13

```
8 Инициализирует — : AllowNonStandardCodecs(false) , LowLatency(false) , NativeAudioOut(false) , HardwareAcceleratedVideoDecoding(false) , bAreHardwareAcceleratedCodecRegistered(false)
13 Пустое тело функции.
```

<a id="sym-474824"></a>

## UWmfMediaSettings::EnableHardwareAcceleratedCodecRegistered

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Public/WmfMediaSettings.cpp, строка 15 · function

```
void UWmfMediaSettings::EnableHardwareAcceleratedCodecRegistered()
```

Выполняет присваивание bAreHardwareAcceleratedCodecRegistered из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в bAreHardwareAcceleratedCodecRegistered значение true
```

<a id="sym-474825"></a>

## UWmfMediaSettings::UWmfMediaSettings

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Public/WmfMediaSettings.h, строка 23 · prototype

```
UE_API UWmfMediaSettings::UWmfMediaSettings()
```

[Разбор связанной реализации](symbols-0475.md#sym-474823)

Комментарий исходника

```
Default constructor.
```

<a id="sym-474826"></a>

## UWmfMediaSettings::EnableHardwareAcceleratedCodecRegistered

Plugins/Media/WmfMedia/Source/WmfMediaFactory/Public/WmfMediaSettings.h, строка 63 · prototype

```
UE_API void UWmfMediaSettings::EnableHardwareAcceleratedCodecRegistered()
```

[Разбор связанной реализации](symbols-0475.md#sym-474824)

<a id="sym-474827"></a>

## IMemoryUsageInfoProvider::GetAssetMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProvider.cpp, строка 5 · function

```
uint64 IMemoryUsageInfoProvider::GetAssetMemoryUsage(FName Asset,FOutputDevice * ErrorOutput) const
```

AST · строки 5–9

```
7 Вызывает ErrorOutput->Logf(TEXT("MemoryUsageInfoProvider Error: No provider is available."))
8 Возвращает 0U
```

<a id="sym-474828"></a>

## IMemoryUsageInfoProvider::GetAssetsMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProvider.cpp, строка 10 · function

```
uint64 IMemoryUsageInfoProvider::GetAssetsMemoryUsage(const TSet<FName> & Assets,FOutputDevice * ErrorOutput) const
```

AST · строки 10–14

```
12 Вызывает ErrorOutput->Logf(TEXT("MemoryUsageInfoProvider Error: No provider is available."))
13 Возвращает 0U
```

<a id="sym-474829"></a>

## IMemoryUsageInfoProvider::GetAssetsMemoryUsageWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProvider.cpp, строка 15 · function

```
uint64 IMemoryUsageInfoProvider::GetAssetsMemoryUsageWithSize(const TSet<FName> & Assets,TMap<FName,uint64> & OutSizes,FOutputDevice * ErrorOutput) const
```

AST · строки 15–19

```
17 Вызывает ErrorOutput->Logf(TEXT("MemoryUsageInfoProvider Error: No provider is available."))
18 Возвращает 0U
```

<a id="sym-474830"></a>

## IMemoryUsageInfoProvider::GetAllAssetsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProvider.cpp, строка 20 · function

```
void IMemoryUsageInfoProvider::GetAllAssetsWithSize(TMap<FName,uint64> & OutAssets,FOutputDevice * ErrorOutput) const
```

AST · строки 20–23

```
22 Вызывает ErrorOutput->Logf(TEXT("MemoryUsageInfoProvider Error: No provider is available."))
```

<a id="sym-474831"></a>

## FMemoryUsageInfoProviderLLM::IsProviderAvailable

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 10 · function

```
bool FMemoryUsageInfoProviderLLM::IsProviderAvailable() const
```

Возвращает результат FLowLevelMemTracker::IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FLowLevelMemTracker::IsEnabled()
```

<a id="sym-474832"></a>

## FMemoryUsageInfoProviderLLM::GetAssetMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 15 · function

```
uint64 FMemoryUsageInfoProviderLLM::GetAssetMemoryUsage(FName Asset) const
```

AST · строки 15–23

```
17 Если (FLowLevelMemTracker::IsEnabled())
19   Возвращает FLowLevelMemTracker::Get().GetTagAmountForTracker(ELLMTracker::Default, Asset, ELLMTagSet::Assets, UE::LLM::ESizeParams::Default)
22 Возвращает 0U
```

<a id="sym-474833"></a>

## FMemoryUsageInfoProviderLLM::GetAssetsMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 25 · function

```
uint64 FMemoryUsageInfoProviderLLM::GetAssetsMemoryUsage(const TSet<FName> & Assets) const
```

AST · строки 25–38

```
27 Если (FLowLevelMemTracker::IsEnabled())
29   Объявляет — uint64 TotalSize = 0;
30   Перебор — for (const FName& Asset : Assets)
32     Обновляет TotalSize операцией += с FLowLevelMemTracker::Get().GetTagAmountForTracker(ELLMTracker::Default, Asset, ELLMTagSet::Assets, UE::LLM::ESizeParams::Default)
34   Возвращает TotalSize
37 Возвращает 0U
```

<a id="sym-474834"></a>

## FMemoryUsageInfoProviderLLM::GetAssetsMemoryUsageWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 40 · function

```
uint64 FMemoryUsageInfoProviderLLM::GetAssetsMemoryUsageWithSize(const TSet<FName> & Assets,TMap<FName,uint64> & OutSizes) const
```

AST · строки 40–55

```
42 Если (FLowLevelMemTracker::IsEnabled())
44   Объявляет — uint64 TotalSize = 0;
45   Перебор — for (const FName& Asset : Assets)
47     Объявляет — int64 AssetSize = FLowLevelMemTracker::Get().GetTagAmountForTracker(ELLMTracker::Default, Asset, ELLMTagSet::Assets, UE::LLM::ESizeParams::Default);
48     Вызывает OutSizes.Add(Asset, AssetSize)
49     Обновляет TotalSize операцией += с AssetSize
51   Возвращает TotalSize
54 Возвращает 0U
```

<a id="sym-474835"></a>

## FMemoryUsageInfoProviderLLM::GetAllAssetsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 57 · function

```
void FMemoryUsageInfoProviderLLM::GetAllAssetsWithSize(TMap<FName,uint64> & OutAssets) const
```

AST · строки 57–64

```
59 Вызывает OutAssets.Reset()
60 Если (FLowLevelMemTracker::IsEnabled())
62   Вызывает FLowLevelMemTracker::Get().GetTrackedTagsNamesWithAmount(OutAssets, ELLMTracker::Default, ELLMTagSet::Assets)
```

<a id="sym-474836"></a>

## FMemoryUsageInfoProviderLLM::GetFilteredTagsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 66 · function

```
void FMemoryUsageInfoProviderLLM::GetFilteredTagsWithSize(TMap<FName,uint64> & OutTags,ELLMTracker Tracker,ELLMTagSet TagSet,TArray<FLLMTagSetAllocationFilter> & Filters) const
```

AST · строки 66–74

```
68 Вызывает OutTags.Reset()
69 Если (FLowLevelMemTracker::IsEnabled())
71   Вызывает FLowLevelMemTracker::Get().GetTrackedTagsNamesWithAmountFiltered(OutTags, Tracker, TagSet, Filters)
72   Завершает вызов без значения
```

<a id="sym-474837"></a>

## MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 84 · function

```
IMemoryUsageInfoProvider * MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider()
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
```

Применяет унарный оператор & к Internal::GMemoryUsageInfoProviderLLM и возвращает результат.

AST · строки 84–87

```
86 Возвращает &Internal::GMemoryUsageInfoProviderLLM
```

<a id="sym-474838"></a>

## MemoryUsageQueries::GetFilteredPackagesWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 89 · function

```
bool MemoryUsageQueries::GetFilteredPackagesWithSize(TMap<FName,uint64> & OutPackagesWithSize,FName GroupName,FString AssetSubstring,FName ClassName,FOutputDevice * ErrorOutput)
```

AST · строки 89–124

```
91 Объявляет — TArray<FLLMTagSetAllocationFilter> Filters;
93 Объявляет — FName LongName = NAME_None;
94 Если (!AssetSubstring.IsEmpty())
96   Вызывает Internal::GetLongName(AssetSubstring, LongName, ErrorOutput)
99 Если (LongName != NAME_None)
101   Вызывает Filters.Add({ LongName, ELLMTagSet::Assets })
104 Если (GroupName != NAME_None)
106   Вызывает Filters.Add({GroupName, ELLMTagSet::None})
109 Если (ClassName != NAME_None)
111   Вызывает Filters.Add({ClassName, ELLMTagSet::AssetClasses})
114 Вызывает Internal::GMemoryUsageInfoProviderLLM.GetFilteredTagsWithSize(OutPackagesWithSize, ELLMTracker::Default, ELLMTagSet::Assets, Filters)
116 Если (AssetSubstring.Len() > 0)
118   Вызывает Internal::RemoveFilteredPackages(OutPackagesWithSize, AssetSubstring)
121 Вызывает OutPackagesWithSize.ValueSort(TGreater<uint64>())
123 Возвращает true
```

<a id="sym-474839"></a>

## MemoryUsageQueries::GetFilteredPackagesCategorizedWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 126 · function

```
bool MemoryUsageQueries::GetFilteredPackagesCategorizedWithSize(TMap<FName,uint64> & OutPackagesWithSize,FName GroupName,FString AssetSubstring,FName ClassName,FName CategoryName,FOutputDevice * ErrorOutput)
```

AST · строки 126–171

```
128 Объявляет — TArray<FLLMTagSetAllocationFilter> Filters;
130 Объявляет — FName LongName = NAME_None;
131 Если (!AssetSubstring.IsEmpty())
133   Вызывает Internal::GetLongName(AssetSubstring, LongName, ErrorOutput)
136 Если (LongName != NAME_None)
138   Вызывает Filters.Add({ LongName, ELLMTagSet::Assets })
141 Если (GroupName != NAME_None)
143   Вызывает Filters.Add({ GroupName, ELLMTagSet::None })
146 Если (ClassName != NAME_None)
148   Вызывает Filters.Add({ ClassName, ELLMTagSet::AssetClasses })
151 Объявляет — ELLMTagSet TagSetCategory = ELLMTagSet::None;
152 Если (CategoryName == FName("Assets"))
154   Записывает в TagSetCategory значение ELLMTagSet::Assets
156 Иначе
156   Если (CategoryName == FName("AssetClasses"))
158     Записывает в TagSetCategory значение ELLMTagSet::AssetClasses
161 Вызывает Internal::GMemoryUsageInfoProviderLLM.GetFilteredTagsWithSize(OutPackagesWithSize, ELLMTracker::Default, TagSetCategory, Filters)
163 Если (AssetSubstring.Len() > 0)
165   Вызывает Internal::RemoveFilteredPackages(OutPackagesWithSize, AssetSubstring)
168 Вызывает OutPackagesWithSize.ValueSort(TGreater<uint64>())
170 Возвращает true
```

<a id="sym-474840"></a>

## MemoryUsageQueries::GetFilteredClassesWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 173 · function

```
bool MemoryUsageQueries::GetFilteredClassesWithSize(TMap<FName,uint64> & OutClassesWithSize,FName GroupName,FString AssetName,FOutputDevice * ErrorOutput)
```

AST · строки 173–198

```
175 Объявляет — TArray<FLLMTagSetAllocationFilter> Filters;
177 Объявляет — FName LongName = NAME_None;
178 Если (!AssetName.IsEmpty() && !Internal::GetLongName(AssetName, LongName, ErrorOutput))
180   Возвращает false
183 Если (LongName != NAME_None)
185   Вызывает Filters.Add({LongName, ELLMTagSet::Assets})
188 Если (GroupName != NAME_None)
190   Вызывает Filters.Add({GroupName, ELLMTagSet::None})
193 Вызывает Internal::GMemoryUsageInfoProviderLLM.GetFilteredTagsWithSize(OutClassesWithSize, ELLMTracker::Default, ELLMTagSet::AssetClasses, Filters)
195 Вызывает OutClassesWithSize.ValueSort(TGreater<uint64>())
197 Возвращает true
```

<a id="sym-474841"></a>

## MemoryUsageQueries::GetFilteredGroupsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 200 · function

```
bool MemoryUsageQueries::GetFilteredGroupsWithSize(TMap<FName,uint64> & OutGroupsWithSize,FString AssetName,FName ClassName,FOutputDevice * ErrorOutput)
```

AST · строки 200–225

```
202 Объявляет — TArray<FLLMTagSetAllocationFilter> Filters;
204 Объявляет — FName LongName = NAME_None;
205 Если (!AssetName.IsEmpty() && !Internal::GetLongName(AssetName, LongName, ErrorOutput))
207   Возвращает false
210 Если (LongName != NAME_None)
212   Вызывает Filters.Add({LongName, ELLMTagSet::Assets})
215 Если (ClassName != NAME_None)
217   Вызывает Filters.Add({ClassName, ELLMTagSet::AssetClasses})
220 Вызывает Internal::GMemoryUsageInfoProviderLLM.GetFilteredTagsWithSize(OutGroupsWithSize, ELLMTracker::Default, ELLMTagSet::None, Filters)
222 Вызывает OutGroupsWithSize.ValueSort(TGreater<uint64>())
224 Возвращает true
```

<a id="sym-474842"></a>

## MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.cpp, строка 232 · function

```
IMemoryUsageInfoProvider * MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider()
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER → #else // ENABLE_LOW_LEVEL_MEM_TRACKER
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 232–235

```
234 Возвращает nullptr
```

<a id="sym-474843"></a>

## FMemoryUsageInfoProviderLLM::IsProviderAvailable

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.h, строка 17 · prototype

```
UE_API bool FMemoryUsageInfoProviderLLM::IsProviderAvailable() const
```

[Разбор связанной реализации](symbols-0475.md#sym-474831)

<a id="sym-474844"></a>

## FMemoryUsageInfoProviderLLM::GetAssetMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.h, строка 18 · prototype

```
UE_API uint64 FMemoryUsageInfoProviderLLM::GetAssetMemoryUsage(FName Asset) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474832)

<a id="sym-474845"></a>

## FMemoryUsageInfoProviderLLM::GetAssetsMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.h, строка 19 · prototype

```
UE_API uint64 FMemoryUsageInfoProviderLLM::GetAssetsMemoryUsage(const TSet<FName> & Assets) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474833)

<a id="sym-474846"></a>

## FMemoryUsageInfoProviderLLM::GetAllAssetsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.h, строка 20 · prototype

```
UE_API void FMemoryUsageInfoProviderLLM::GetAllAssetsWithSize(TMap<FName,uint64> & OutAssets) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474835)

<a id="sym-474847"></a>

## FMemoryUsageInfoProviderLLM::GetAssetsMemoryUsageWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.h, строка 21 · prototype

```
UE_API uint64 FMemoryUsageInfoProviderLLM::GetAssetsMemoryUsageWithSize(const TSet<FName> & Assets,TMap<FName,uint64> & OutSizes) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474834)

<a id="sym-474848"></a>

## FMemoryUsageInfoProviderLLM::GetFilteredTagsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageInfoProviderLLM.h, строка 22 · prototype

```
UE_API void FMemoryUsageInfoProviderLLM::GetFilteredTagsWithSize(TMap<FName,uint64> & OutTags,ELLMTracker Tracker,ELLMTagSet TagSet,TArray<FLLMTagSetAllocationFilter> & Filters) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474836)

<a id="sym-474849"></a>

## MemoryUsageQueries::GetMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 26 · function

```
void MemoryUsageQueries::GetMemoryUsage(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const FName & PackageName,uint64 & OutExclusiveSize,uint64 & OutInclusiveSize)
```

AST · строки 26–33

```
28 Объявляет — TSet<FName> Dependencies;
29 Вызывает Internal::GetTransitiveDependencies(PackageName, Dependencies)
30 Вызывает Dependencies.Add(PackageName)
31 Записывает в OutExclusiveSize значение MemoryUsageInfoProvider->GetAssetMemoryUsage(PackageName)
32 Записывает в OutInclusiveSize значение MemoryUsageInfoProvider->GetAssetsMemoryUsage(Dependencies)
```

<a id="sym-474850"></a>

## MemoryUsageQueries::GetMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 34 · function

```
bool MemoryUsageQueries::GetMemoryUsage(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const FString & PackageName,uint64 & OutExclusiveSize,uint64 & OutInclusiveSize,FOutputDevice * ErrorOutput)
```

AST · строки 34–52

```
36 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
38   Если (ErrorOutput)
40     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
42   Возвращает false
44 Объявляет — FName LongPackageName;
45 Если (!Internal::GetLongName(PackageName, LongPackageName, ErrorOutput))
47   Возвращает false
50 Вызывает GetMemoryUsage(MemoryUsageInfoProvider, LongPackageName, OutExclusiveSize, OutInclusiveSize)
51 Возвращает true
```

<a id="sym-474851"></a>

## MemoryUsageQueries::GetMemoryUsageCombined

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 54 · function

```
void MemoryUsageQueries::GetMemoryUsageCombined(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,uint64 & OutTotalSize)
```

AST · строки 54–59

```
56 Объявляет — TSet<FName> Dependencies;
57 Вызывает Internal::GetDependenciesCombined(PackageNames, Dependencies)
58 Записывает в OutTotalSize значение MemoryUsageInfoProvider->GetAssetsMemoryUsage(Dependencies)
```

<a id="sym-474852"></a>

## MemoryUsageQueries::GetMemoryUsageCombined

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 60 · function

```
bool MemoryUsageQueries::GetMemoryUsageCombined(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,uint64 & OutTotalSize,FOutputDevice * ErrorOutput)
```

AST · строки 60–78

```
62 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
64   Если (ErrorOutput)
66     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
68   Возвращает false
70 Объявляет — TSet<FName> LongPackageNames;
71 Если (!Internal::GetLongNames(PackageNames, LongPackageNames, ErrorOutput))
73   Возвращает false
76 Вызывает GetMemoryUsageCombined(MemoryUsageInfoProvider, LongPackageNames.Array(), OutTotalSize)
77 Возвращает true
```

<a id="sym-474853"></a>

## MemoryUsageQueries::GetMemoryUsageShared

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 80 · function

```
void MemoryUsageQueries::GetMemoryUsageShared(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,uint64 & OutTotalSize)
```

AST · строки 80–85

```
82 Объявляет — TSet<FName> Dependencies;
83 Вызывает Internal::GetDependenciesShared(PackageNames, Dependencies)
84 Записывает в OutTotalSize значение MemoryUsageInfoProvider->GetAssetsMemoryUsage(Dependencies)
```

<a id="sym-474854"></a>

## MemoryUsageQueries::GetMemoryUsageShared

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 86 · function

```
bool MemoryUsageQueries::GetMemoryUsageShared(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,uint64 & OutTotalSize,FOutputDevice * ErrorOutput)
```

AST · строки 86–104

```
88 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
90   Если (ErrorOutput)
92     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
94   Возвращает false
96 Объявляет — TSet<FName> LongPackageNames;
97 Если (!Internal::GetLongNames(PackageNames, LongPackageNames, ErrorOutput))
99   Возвращает false
102 Вызывает GetMemoryUsageShared(MemoryUsageInfoProvider, LongPackageNames.Array(), OutTotalSize)
103 Возвращает true
```

<a id="sym-474855"></a>

## MemoryUsageQueries::GetMemoryUsageUnique

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 106 · function

```
void MemoryUsageQueries::GetMemoryUsageUnique(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,uint64 & OutUniqueSize)
```

AST · строки 106–111

```
108 Объявляет — TSet<FName> RemovablePackages;
109 Вызывает Internal::GetRemovablePackages(PackageNames, RemovablePackages)
110 Записывает в OutUniqueSize значение MemoryUsageInfoProvider->GetAssetsMemoryUsage(RemovablePackages)
```

<a id="sym-474856"></a>

## MemoryUsageQueries::GetMemoryUsageUnique

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 112 · function

```
bool MemoryUsageQueries::GetMemoryUsageUnique(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,uint64 & OutUniqueSize,FOutputDevice * ErrorOutput)
```

AST · строки 112–130

```
114 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
116   Если (ErrorOutput)
118     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
120   Возвращает false
122 Объявляет — TSet<FName> LongPackageNames;
123 Если (!Internal::GetLongNames(PackageNames, LongPackageNames, ErrorOutput))
125   Возвращает false
128 Вызывает GetMemoryUsageUnique(MemoryUsageInfoProvider, LongPackageNames.Array(), OutUniqueSize)
129 Возвращает true
```

<a id="sym-474857"></a>

## MemoryUsageQueries::GetMemoryUsageCommon

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 132 · function

```
void MemoryUsageQueries::GetMemoryUsageCommon(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,uint64 & OutCommonSize)
```

AST · строки 132–137

```
134 Объявляет — TSet<FName> UnremovablePackages;
135 Вызывает Internal::GetUnremovablePackages(PackageNames, UnremovablePackages)
136 Записывает в OutCommonSize значение MemoryUsageInfoProvider->GetAssetsMemoryUsage(UnremovablePackages)
```

<a id="sym-474858"></a>

## MemoryUsageQueries::GetMemoryUsageCommon

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 138 · function

```
bool MemoryUsageQueries::GetMemoryUsageCommon(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,uint64 & OutCommonSize,FOutputDevice * ErrorOutput)
```

AST · строки 138–156

```
140 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
142   Если (ErrorOutput)
144     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
146   Возвращает false
148 Объявляет — TSet<FName> LongPackageNames;
149 Если (!Internal::GetLongNames(PackageNames, LongPackageNames, ErrorOutput))
151   Возвращает false
154 Вызывает GetMemoryUsageCommon(MemoryUsageInfoProvider, LongPackageNames.Array(), OutCommonSize)
155 Возвращает true
```

<a id="sym-474859"></a>

## MemoryUsageQueries::GatherDependenciesForPackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 158 · function

```
void MemoryUsageQueries::GatherDependenciesForPackages(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,TMap<FName,uint64> & OutInternalDeps,TMap<FName,uint64> & OutExternalDeps,MemoryUsageQueries::EDependencyType DependencyType)
```

AST · строки 158–177

```
161 Объявляет — const bool bFindRemovable = (DependencyType == MemoryUsageQueries::EDependencyType::EDep_All || DependencyType == MemoryUsageQueries::EDependencyType::EDep_Removable);
162 Объявляет — const bool bFindNonRemovable = (DependencyType == MemoryUsageQueries::EDependencyType::EDep_All || DependencyType == MemoryUsageQueries::EDependencyType::EDep_NonRemovable);
164 Если (bFindRemovable)
166   Объявляет — TSet<FName> RemovablePackages;
167   Вызывает Internal::GetRemovablePackages(PackageNames, RemovablePackages)
168   Вызывает MemoryUsageInfoProvider->GetAssetsMemoryUsageWithSize(RemovablePackages, OutInternalDeps)
170 Если (bFindNonRemovable)
172   Объявляет — TSet<FName> UnremovablePackages;
173   Вызывает Internal::GetUnremovablePackages(PackageNames, UnremovablePackages)
174   Вызывает MemoryUsageInfoProvider->GetAssetsMemoryUsageWithSize(UnremovablePackages, OutExternalDeps)
```

<a id="sym-474860"></a>

## MemoryUsageQueries::GatherDependenciesForPackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 178 · function

```
bool MemoryUsageQueries::GatherDependenciesForPackages(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,TMap<FName,uint64> & OutInternalDeps,TMap<FName,uint64> & OutExternalDeps,MemoryUsageQueries::EDependencyType DependencyType,FOutputDevice * ErrorOutput)
```

AST · строки 178–196

```
181 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
183   Если (ErrorOutput)
185     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
187   Возвращает false
189 Объявляет — TSet<FName> LongPackageNames;
190 Если (!Internal::GetLongNames(PackageNames, LongPackageNames, ErrorOutput))
192   Возвращает false
194 Вызывает GatherDependenciesForPackages(MemoryUsageInfoProvider, LongPackageNames.Array(), OutInternalDeps, OutExternalDeps, DependencyType)
195 Возвращает true
```

<a id="sym-474861"></a>

## MemoryUsageQueries::GetDependenciesWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 198 · function

```
void MemoryUsageQueries::GetDependenciesWithSize(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const FName & PackageName,TMap<FName,uint64> & OutDependenciesWithSize)
```

AST · строки 198–205

```
200 Объявляет — TSet<FName> Dependencies;
201 Вызывает Internal::GetTransitiveDependencies(PackageName, Dependencies)
202 Вызывает Dependencies.Add(PackageName)
203 Вызывает OutDependenciesWithSize.Empty()
204 Вызывает Internal::SortPackagesBySize(MemoryUsageInfoProvider, Dependencies, OutDependenciesWithSize)
```

<a id="sym-474862"></a>

## MemoryUsageQueries::GetDependenciesWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 206 · function

```
bool MemoryUsageQueries::GetDependenciesWithSize(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const FString & PackageName,TMap<FName,uint64> & OutDependenciesWithSize,FOutputDevice * ErrorOutput)
```

AST · строки 206–224

```
208 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
210   Если (ErrorOutput)
212     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
214   Возвращает false
216 Объявляет — FName LongPackageName;
217 Если (!Internal::GetLongName(PackageName, LongPackageName, ErrorOutput))
219   Возвращает false
222 Вызывает GetDependenciesWithSize(MemoryUsageInfoProvider, LongPackageName, OutDependenciesWithSize)
223 Возвращает true
```

<a id="sym-474863"></a>

## MemoryUsageQueries::GetDependenciesWithSizeCombined

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 226 · function

```
void MemoryUsageQueries::GetDependenciesWithSizeCombined(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize)
```

AST · строки 226–232

```
228 Объявляет — TSet<FName> Dependencies;
229 Вызывает Internal::GetDependenciesCombined(PackageNames, Dependencies)
230 Вызывает OutDependenciesWithSize.Empty()
231 Вызывает Internal::SortPackagesBySize(MemoryUsageInfoProvider, Dependencies, OutDependenciesWithSize)
```

<a id="sym-474864"></a>

## MemoryUsageQueries::GetDependenciesWithSizeCombined

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 233 · function

```
bool MemoryUsageQueries::GetDependenciesWithSizeCombined(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize,FOutputDevice * ErrorOutput)
```

AST · строки 233–251

```
235 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
237   Если (ErrorOutput)
239     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
241   Возвращает false
243 Объявляет — TSet<FName> LongPackageNames;
244 Если (!Internal::GetLongNames(PackageNames, LongPackageNames, ErrorOutput))
246   Возвращает false
249 Вызывает GetDependenciesWithSizeCombined(MemoryUsageInfoProvider, LongPackageNames.Array(), OutDependenciesWithSize)
250 Возвращает true
```

<a id="sym-474865"></a>

## MemoryUsageQueries::GetDependenciesWithSizeShared

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 252 · function

```
void MemoryUsageQueries::GetDependenciesWithSizeShared(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize)
```

AST · строки 252–258

```
254 Объявляет — TSet<FName> Dependencies;
255 Вызывает Internal::GetDependenciesShared(PackageNames, Dependencies)
256 Вызывает OutDependenciesWithSize.Empty()
257 Вызывает Internal::SortPackagesBySize(MemoryUsageInfoProvider, Dependencies, OutDependenciesWithSize)
```

<a id="sym-474866"></a>

## MemoryUsageQueries::GetDependenciesWithSizeShared

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 259 · function

```
bool MemoryUsageQueries::GetDependenciesWithSizeShared(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize,FOutputDevice * ErrorOutput)
```

AST · строки 259–277

```
261 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
263   Если (ErrorOutput)
265     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
267   Возвращает false
269 Объявляет — TSet<FName> LongPackageNames;
270 Если (!Internal::GetLongNames(PackageNames, LongPackageNames, ErrorOutput))
272   Возвращает false
275 Вызывает GetDependenciesWithSizeShared(MemoryUsageInfoProvider, LongPackageNames.Array(), OutDependenciesWithSize)
276 Возвращает true
```

<a id="sym-474867"></a>

## MemoryUsageQueries::GetDependenciesWithSizeUnique

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 279 · function

```
void MemoryUsageQueries::GetDependenciesWithSizeUnique(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize)
```

AST · строки 279–285

```
281 Объявляет — TSet<FName> RemovablePackages;
282 Вызывает Internal::GetRemovablePackages(PackageNames, RemovablePackages)
283 Вызывает OutDependenciesWithSize.Empty()
284 Вызывает Internal::SortPackagesBySize(MemoryUsageInfoProvider, RemovablePackages, OutDependenciesWithSize)
```

<a id="sym-474868"></a>

## MemoryUsageQueries::GetDependenciesWithSizeUnique

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 286 · function

```
bool MemoryUsageQueries::GetDependenciesWithSizeUnique(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize,FOutputDevice * ErrorOutput)
```

AST · строки 286–304

```
288 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
290   Если (ErrorOutput)
292     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
294   Возвращает false
296 Объявляет — TSet<FName> LongPackageNames;
297 Если (!Internal::GetLongNames(PackageNames, LongPackageNames, ErrorOutput))
299   Возвращает false
302 Вызывает GetDependenciesWithSizeUnique(MemoryUsageInfoProvider, LongPackageNames.Array(), OutDependenciesWithSize)
303 Возвращает true
```

<a id="sym-474869"></a>

## MemoryUsageQueries::GetDependenciesWithSizeCommon

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 306 · function

```
void MemoryUsageQueries::GetDependenciesWithSizeCommon(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize)
```

AST · строки 306–312

```
308 Объявляет — TSet<FName> UnremovablePackages;
309 Вызывает Internal::GetUnremovablePackages(PackageNames, UnremovablePackages)
310 Вызывает OutDependenciesWithSize.Empty()
311 Вызывает Internal::SortPackagesBySize(MemoryUsageInfoProvider, UnremovablePackages, OutDependenciesWithSize)
```

<a id="sym-474870"></a>

## MemoryUsageQueries::GetDependenciesWithSizeCommon

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 313 · function

```
bool MemoryUsageQueries::GetDependenciesWithSizeCommon(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize,FOutputDevice * ErrorOutput)
```

AST · строки 313–331

```
315 Если (!MemoryUsageInfoProvider->IsProviderAvailable())
317   Если (ErrorOutput)
319     Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
321   Возвращает false
323 Объявляет — TSet<FName> LongPackageNames;
324 Если (!Internal::GetLongNames(PackageNames, LongPackageNames, ErrorOutput))
326   Возвращает false
329 Вызывает GetDependenciesWithSizeCommon(MemoryUsageInfoProvider, LongPackageNames.Array(), OutDependenciesWithSize)
330 Возвращает true
```

<a id="sym-474871"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::FMemoryUsageReferenceProcessor

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 335 · function

```
MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::FMemoryUsageReferenceProcessor()
```

AST · строки 335–342

```
337 Объявляет — int32 Num = GUObjectArray.GetObjectArrayNum();
339 Вызывает Excluded.Init(false, Num)
340 Вызывает ReachableFull.Init(false, Num)
341 Вызывает ReachableExcluded.Init(false, Num)
```

<a id="sym-474872"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::Init

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 344 · function

```
void MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::Init(const TArray<FName> & PackageNames)
```

AST · строки 344–409

```
346 Цикл — for (FRawObjectIterator It(true); It; ++It)
348   Объявляет — FUObjectItem* ObjectItem = *It;
349   Объявляет — UObject* Object = (UObject*)ObjectItem->GetObject();
351   Если (ObjectItem->IsUnreachable())
353     Переходит к следующей итерации — continue;
356   Если (ObjectItem->IsRootSet())
358     Вызывает RootSetPackages.Add(Object)
361   Если (UClass* Class = dynamic_cast<UClass*>(Object))
363     Если (!Class->HasAnyClassFlags(CLASS_TokenStreamAssembled))
365       Вызывает Class->AssembleReferenceTokenStream()
366       Вызывает check(Class->HasAnyClassFlags(CLASS_TokenStreamAssembled))
371 Если (FPlatformProperties::RequiresCookedData() && FGCObject::GGCObjectReferencer && GUObjectArray.IsDisregardForGC(FGCObject::GGCObjectReferencer))
373   Вызывает RootSetPackages.Add(FGCObject::GGCObjectReferencer)
376 Перебор — for (const auto& PackageName : PackageNames)
378   Объявляет — UPackage* Package = Cast<UPackage>(StaticFindObjectFast(UPackage::StaticClass(), nullptr, PackageName, EFindObjectFlags::ExactClass));
379   Если (Package)
381     Объявляет — auto ExcludeObject = [&](UObject* ObjectToExclude) { if (ObjectToExclude && GUObjectArray.ObjectToIndex(ObjectToExclude) < Excluded.Num()) { Excluded[GUObjectArray.ObjectToIndex(ObjectToExclude)] = true; } };
388     Объявляет — auto ExcludeObjectOfClass = [&](UObject* ObjectOfClass) { if (ObjectOfClass) { ForEachObjectWithOuter(ObjectOfClass, ExcludeObject); } ExcludeObject(ObjectOfClass); };
396     Объявляет — auto ExcludeObjectInPackage = [&](UObject* ObjectInPackage) { if (ObjectInPackage->IsA<UClass>()) { UClass* Class = static_cast<UClass*>(ObjectInPackage); ForEachObjectOfClass(Class, ExcludeObjectOfClass); } ExcludeObject(ObjectInPackage); };
405     Вызывает ForEachObjectWithOuter(Package, ExcludeObjectInPackage)
406     Вызывает ExcludeObject(Package)
```

<a id="sym-474873"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::Init::__anon3c63bf130102

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 381 · function

```
MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::Init::__anon3c63bf130102(UObject* ObjectToExclude)
```

Лямбда AST · строки 381–386

```
381 Захват лямбды — [&]
382 Если (ObjectToExclude && GUObjectArray.ObjectToIndex(ObjectToExclude) < Excluded.Num())
384   Записывает в Excluded[GUObjectArray.ObjectToIndex(ObjectToExclude)] значение true
```

<a id="sym-474874"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::Init::__anon3c63bf130202

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 388 · function

```
MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::Init::__anon3c63bf130202(UObject* ObjectOfClass)
```

Лямбда AST · строки 388–394

```
388 Захват лямбды — [&]
389 Если (ObjectOfClass)
391   Вызывает ForEachObjectWithOuter(ObjectOfClass, ExcludeObject)
393 Вызывает ExcludeObject(ObjectOfClass)
```

<a id="sym-474875"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::Init::__anon3c63bf130302

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 396 · function

```
MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::Init::__anon3c63bf130302(UObject* ObjectInPackage)
```

Лямбда AST · строки 396–403

```
396 Захват лямбды — [&]
397 Если (ObjectInPackage->IsA<UClass>())
399   Объявляет — UClass* Class = static_cast<UClass*>(ObjectInPackage);
400   Вызывает ForEachObjectOfClass(Class, ExcludeObjectOfClass)
402 Вызывает ExcludeObject(ObjectInPackage)
```

<a id="sym-474876"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::GetRootSet

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 411 · function

```
TArray<UObject * > & MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::GetRootSet()
```

Границы Ctags · строки 411–414

```
413 Возвращает RootSetPackages
```

<a id="sym-474877"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::HandleTokenStreamObjectReference

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 416 · function

```
void MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::HandleTokenStreamObjectReference(UE::GC::FWorkerContext & Context,const UObject * ReferencingObject,UObject * & Object,UE::GC::FTokenId TokenIndex,const EGCTokenType TokenType,bool bAllowReferenceElimination)
```

AST · строки 416–442

```
418 Объявляет — FPermanentObjectPoolExtents PermanentPool;
419 Если (Object == nullptr || GUObjectArray.ObjectToIndex(Object) >= ReachableFull.Num() || PermanentPool.Contains(Object) || GUObjectArray.IsDisregardForGC(Object))
421   Завершает вызов без значения
424 Объявляет — int32 ObjectIndex = GUObjectArray.ObjectToIndex(Object);
426 Если (Mode == EMode::Full)
428   Если (!ReachableFull[ObjectIndex])
430     Записывает в ReachableFull[ObjectIndex] значение true
431     Вызывает Context.ObjectsToSerialize.Add<Options>(Object)
434 Иначе
434   Если (Mode == EMode::Excluding)
436     Если (!ReachableExcluded[ObjectIndex] && !Excluded[ObjectIndex])
438       Записывает в ReachableExcluded[ObjectIndex] значение true
439       Вызывает Context.ObjectsToSerialize.Add<Options>(Object)
```

<a id="sym-474878"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::GetUnreachablePackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 444 · function

```
void MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::GetUnreachablePackages(TSet<FName> & OutUnreachablePackages)
```

AST · строки 444–457

```
446 Цикл — for (int i = 0; i < ReachableFull.Num(); i++)
448   Если (ReachableFull[i] && !ReachableExcluded[i])
450     Объявляет — UObject* Obj = static_cast<UObject*>(GUObjectArray.IndexToObjectUnsafeForGC(i)->GetObject());
451     Если (Obj && Obj->IsA<UPackage>())
453       Вызывает OutUnreachablePackages.Add(Obj->GetFName())
```

<a id="sym-474879"></a>

## MemoryUsageQueries::Internal::GetAssetRegistryModule

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 464 · function

```
FAssetRegistryModule & MemoryUsageQueries::Internal::GetAssetRegistryModule()
```

Границы Ctags · строки 464–474

```
466 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
468 Если (IsInGameThread())
470   Вызывает AssetRegistryModule.Get().WaitForCompletion()
473 Возвращает AssetRegistryModule
```

<a id="sym-474880"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::FPackageStoreLazyDatabase

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 478 · function

```
MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::FPackageStoreLazyDatabase()
```

AST · строки 478–482

```
480 Вызывает FPackageName::OnContentPathMounted().AddRaw(this, &FPackageStoreLazyDatabase::OnContentPathMounted)
481 Вызывает FPackageName::OnContentPathDismounted().AddRaw(this, &FPackageStoreLazyDatabase::OnContentPathDismounted)
```

<a id="sym-474881"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::~FPackageStoreLazyDatabase

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 484 · function

```
MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::~FPackageStoreLazyDatabase()
```

AST · строки 484–488

```
486 Вызывает FPackageName::OnContentPathMounted().RemoveAll(this)
487 Вызывает FPackageName::OnContentPathDismounted().RemoveAll(this)
```

<a id="sym-474882"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::ResetDatabase

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 490 · function

```
void MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::ResetDatabase()
```

AST · строки 490–496

```
492 Записывает в bIsAssetDatabaseSearched значение false
493 Записывает в bIsDirectoryIndexSearched значение false
494 Вызывает Names.Empty()
495 Вызывает Database.Empty()
```

<a id="sym-474883"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::OnContentPathMounted

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 498 · function

```
void MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::OnContentPathMounted(const FString &,const FString &)
```

Передаёт управление ResetDatabase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 498–498

```
498 Вызывает ResetDatabase()
```

<a id="sym-474884"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::OnContentPathDismounted

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 499 · function

```
void MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::OnContentPathDismounted(const FString &,const FString &)
```

Передаёт управление ResetDatabase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 499–499

```
499 Вызывает ResetDatabase()
```

<a id="sym-474885"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::BuildDatabaseWhile

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 501 · function

```
bool MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::BuildDatabaseWhile(TFunctionRef<bool (const FPackageId & PackageId,const FName & PackageName)> Predicate)
```

AST · строки 501–566

```
503 Объявляет — bool bIterationBrokeEarly = false;
505 Если (!bIsAssetDatabaseSearched)
507   Объявляет — const FAssetRegistryModule& AssetRegistryModule = GetAssetRegistryModule();
508   Вызывает AssetRegistryModule.Get().EnumerateAllAssets( [&](const FAssetData& Data) { FPackageId PackageId = FPackageId::FromName(Data.PackageName); { LLM_SCOPE_BYNAME("MemoryUsageQueries"); Database.FindOrAdd(PackageId, Data.PackageName); Names.Add(Data.PackageName); } if (!Invoke(Predicate, PackageId, Data.PackageName)) { bIterationBrokeEarly = true; return false; } return true; }, UE::AssetRegistry::EEnumerateAssetsFlags::OnlyOnDiskAssets)
528   Если (bIterationBrokeEarly)
530     Возвращает false
533   Записывает в bIsAssetDatabaseSearched значение true
536 Если (!bIsDirectoryIndexSearched)
538   Вызывает FPakPlatformFile::ForeachPackageInIostoreWhile( [&](FName PackageName) { FPackageId PackageId = FPackageId::FromName(PackageName); { LLM_SCOPE_BYNAME("MemoryUsageQueries"); Database.FindOrAdd(PackageId, PackageName); Names.Add(PackageName); } if (!Invoke(Predicate, PackageId, PackageName)) { bIterationBrokeEarly = true; return false; } return true; })
557   Если (bIterationBrokeEarly)
559     Возвращает false
562   Записывает в bIsDirectoryIndexSearched значение true
565 Возвращает true
```

<a id="sym-474886"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::BuildDatabaseWhile::__anon3c63bf130402

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 510 · function

```
MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::BuildDatabaseWhile::__anon3c63bf130402(const FAssetData& Data)
```

Лямбда AST · строки 510–525

```
509 Захват лямбды — [&]
511 Объявляет — FPackageId PackageId = FPackageId::FromName(Data.PackageName);
513 Вызывает LLM_SCOPE_BYNAME("MemoryUsageQueries")
514 Вызывает Database.FindOrAdd(PackageId, Data.PackageName)
515 Вызывает Names.Add(Data.PackageName)
518 Если (!Invoke(Predicate, PackageId, Data.PackageName))
520   Записывает в bIterationBrokeEarly значение true
521   Возвращает false
524 Возвращает true
```

<a id="sym-474887"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::BuildDatabaseWhile::__anon3c63bf130502

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 540 · function

```
MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::BuildDatabaseWhile::__anon3c63bf130502(FName PackageName)
```

Лямбда AST · строки 540–555

```
539 Захват лямбды — [&]
541 Объявляет — FPackageId PackageId = FPackageId::FromName(PackageName);
543 Вызывает LLM_SCOPE_BYNAME("MemoryUsageQueries")
544 Вызывает Database.FindOrAdd(PackageId, PackageName)
545 Вызывает Names.Add(PackageName)
548 Если (!Invoke(Predicate, PackageId, PackageName))
550   Записывает в bIterationBrokeEarly значение true
551   Возвращает false
554 Возвращает true
```

<a id="sym-474888"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::Get

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 574 · function

```
FPackageStoreLazyDatabase & MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::Get()
```

Границы Ctags · строки 574–578

```
576 Объявляет — static FPackageStoreLazyDatabase Instance{};
577 Возвращает Instance
```

<a id="sym-474889"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::IterateAllPackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 581 · function

```
void MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::IterateAllPackages(TFunctionRef<void (const FPackageId &)> Visitor)
```

AST · строки 581–589

```
583 Вызывает BuildDatabaseWhile([](const auto&, const auto&) { return true; })
585 Перебор — for (const TTuple<FPackageId, FName>& Pair : Database)
587   Вызывает Invoke(Visitor, Pair.Key)
```

<a id="sym-474890"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::IterateAllPackages::__anon3c63bf130602

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 583 · function

```
MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::IterateAllPackages::__anon3c63bf130602(const auto&, const auto&)
```

Лямбда AST · строки 583–583

```
583 Захват лямбды — []
583 Возвращает true
```

<a id="sym-474891"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::GetPackageNameFromId

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 592 · function

```
bool MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::GetPackageNameFromId(FPackageId InPackageId,FName & OutFullName)
```

AST · строки 592–613

```
594 Если (const FName* Found = Database.Find(InPackageId))
596   Записывает в OutFullName значение *Found
597   Возвращает true
600 Объявляет — const bool bIterationCompletedWithoutBreak = BuildDatabaseWhile( [&](const FPackageId& PackageId, const FName& PackageName) { if (PackageId == InPackageId) { OutFullName = PackageName; return false; } return true; });
612 Возвращает !bIterationCompletedWithoutBreak
```

<a id="sym-474892"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::GetPackageNameFromId::__anon3c63bf130702

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 602 · function

```
MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::GetPackageNameFromId::__anon3c63bf130702(const FPackageId& PackageId, const FName& PackageName)
```

Лямбда AST · строки 602–610

```
601 Захват лямбды — [&]
603 Если (PackageId == InPackageId)
605   Записывает в OutFullName значение PackageName
606   Возвращает false
609 Возвращает true
```

<a id="sym-474893"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::GetFirstPackageNameFromPartialName

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 615 · function

```
bool MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::GetFirstPackageNameFromPartialName(FStringView InPartialName,FName & OutPackageName)
```

AST · строки 615–643

```
617 Объявляет — auto SearchCriteria = [InPartialName](const FName& PackageName) -> bool { TCHAR Storage[FName::StringBufferSize]; PackageName.ToString(Storage); return UE::String::FindFirst(Storage, InPartialName, ESearchCase::IgnoreCase) != INDEX_NONE; };
624 Если (const FName* Found = Names.FindByPredicate(SearchCriteria))
626   Записывает в OutPackageName значение *Found
627   Возвращает true
630 Объявляет — const bool bIterationCompletedWithoutBreak = BuildDatabaseWhile( [&](const FPackageId&, const FName& PackageName) { if (SearchCriteria(PackageName)) { OutPackageName = PackageName; return false; } return true; });
642 Возвращает !bIterationCompletedWithoutBreak
```

<a id="sym-474894"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::GetFirstPackageNameFromPartialName::__anon3c63bf130802

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 618 · function

```
bool MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::GetFirstPackageNameFromPartialName::__anon3c63bf130802(const FName& PackageName)
```

Лямбда AST · строки 618–622

```
617 Захват лямбды — [InPartialName]
619 Объявляет — TCHAR Storage[FName::StringBufferSize];
620 Вызывает PackageName.ToString(Storage)
621 Возвращает UE::String::FindFirst(Storage, InPartialName, ESearchCase::IgnoreCase) != INDEX_NONE
```

<a id="sym-474895"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::GetFirstPackageNameFromPartialName::__anon3c63bf130902

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 632 · function

```
MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::GetFirstPackageNameFromPartialName::__anon3c63bf130902(const FPackageId&, const FName& PackageName)
```

Лямбда AST · строки 632–640

```
631 Захват лямбды — [&]
633 Если (SearchCriteria(PackageName))
635   Записывает в OutPackageName значение PackageName
636   Возвращает false
639 Возвращает true
```

<a id="sym-474896"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::DoesPackageExists

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 645 · function

```
bool MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::DoesPackageExists(const FName & PackageName)
```

AST · строки 645–649

```
647 Вызывает BuildDatabaseWhile([](const auto&, const auto&) { return true; })
648 Возвращает Names.Contains(PackageName)
```

<a id="sym-474897"></a>

## MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::DoesPackageExists::__anon3c63bf130a02

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 647 · function

```
MemoryUsageQueries::Internal::FPackageStoreLazyDatabase::DoesPackageExists::__anon3c63bf130a02(const auto&, const auto&)
```

Лямбда AST · строки 647–647

```
647 Захват лямбды — []
647 Возвращает true
```

<a id="sym-474898"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::FPackageDependenciesLazyDatabase

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 654 · function

```
MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::FPackageDependenciesLazyDatabase()
```

AST · строки 654–658

```
656 Вызывает FPackageName::OnContentPathMounted().AddRaw(this, &FPackageDependenciesLazyDatabase::OnContentPathMounted)
657 Вызывает FPackageName::OnContentPathDismounted().AddRaw(this, &FPackageDependenciesLazyDatabase::OnContentPathDismounted)
```

<a id="sym-474899"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::~FPackageDependenciesLazyDatabase

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 660 · function

```
MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::~FPackageDependenciesLazyDatabase()
```

AST · строки 660–664

```
662 Вызывает FPackageName::OnContentPathMounted().RemoveAll(this)
663 Вызывает FPackageName::OnContentPathDismounted().RemoveAll(this)
```

<a id="sym-474900"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::ResetDatabase

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 666 · function

```
void MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::ResetDatabase()
```

AST · строки 666–672

```
668 Вызывает Dependencies.Empty()
669 Вызывает Referencers.Empty()
670 Вызывает Leafs.Empty()
671 Вызывает Roots.Empty()
```

<a id="sym-474901"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::OnContentPathMounted

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 674 · function

```
void MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::OnContentPathMounted(const FString &,const FString &)
```

Передаёт управление ResetDatabase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 674–674

```
674 Вызывает ResetDatabase()
```

<a id="sym-474902"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::OnContentPathDismounted

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 675 · function

```
void MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::OnContentPathDismounted(const FString &,const FString &)
```

Передаёт управление ResetDatabase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 675–675

```
675 Вызывает ResetDatabase()
```

<a id="sym-474903"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::InsertPackage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 677 · function

```
bool MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::InsertPackage(const FPackageId RootPackageId)
```

AST с фрагментами · строки 677–738

```
679 Вызывает LLM_SCOPE_BYNAME("MemoryUsageQueries")
681 Объявляет — TArray<FPackageId, TInlineAllocator<2048>> Stack;
683 Вызывает Stack.Add(RootPackageId)
684 Объявляет — bool bAddedSuccessfully = false;
686 Цикл с условием — while (!Stack.IsEmpty())
688   Объявляет — const FPackageId PackageId = Stack.Pop(EAllowShrinking::No);
690   Если (Dependencies.Contains(PackageId) || Leafs.Contains(PackageId))
692     Записывает в bAddedSuccessfully значение true
693     Переходит к следующей итерации — continue;
696   Объявляет — FPackageStoreEntry PackageEntry;
697   Объявляет — const EPackageStoreEntryStatus Status = FPackageStore::Get().GetPackageStoreEntry(PackageId, NAME_None, PackageEntry);
699   Если (Status == EPackageStoreEntryStatus::Ok)
702     Объявляет — const TArrayView<const FPackageId> ImportedPackageIds = PackageEntry.ImportedPackageIds;
703     Перебор — for (FPackageId DependentId : ImportedPackageIds)
705       Вызывает Dependencies.FindOrAdd(PackageId).Add(DependentId)
706       Вызывает Referencers.FindOrAdd(DependentId).Add(PackageId)
707       Записывает в bAddedSuccessfully значение true
709     Вызывает Stack.Append(ImportedPackageIds)
711     Ветка препроцессора — #if WITH_EDITOR
713       Объявляет — const TArrayView<const FPackageId> OptionalImportedPackageIds = PackageEntry.OptionalSegmentImportedPackageIds;
714       Перебор — for (FPackageId DependentId : OptionalImportedPackageIds)
716         Вызывает Dependencies.FindOrAdd(PackageId).Add(DependentId)
717         Вызывает Referencers.FindOrAdd(DependentId).Add(PackageId)
718         Записывает в bAddedSuccessfully значение true
720       Вызывает Stack.Append(OptionalImportedPackageIds)
725     Если (ImportedPackageIds.IsEmpty() #if WITH_EDITOR && OptionalImportedPackageIds.IsEmpty() #endif )
731       Вызывает Leafs.Add(PackageId)
732       Записывает в bAddedSuccessfully значение true
737 Возвращает bAddedSuccessfully
```

<a id="sym-474904"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::Get

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 746 · function

```
FPackageDependenciesLazyDatabase & MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::Get()
```

Границы Ctags · строки 746–750

```
748 Объявляет — static FPackageDependenciesLazyDatabase Instance{};
749 Возвращает Instance
```

<a id="sym-474905"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::GetDependencies

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 752 · function

```
bool MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::GetDependencies(const FPackageId PackageId,TSet<FPackageId> & OutDependencies)
```

AST · строки 752–790

```
754 Если (Leafs.Contains(PackageId))
756   Возвращает true
759 Объявляет — const TSet<FPackageId>* ChildrenSet = Dependencies.Find(PackageId);
760 Если (ChildrenSet == nullptr)
762   Объявляет — FPackageStoreReadScope _(FPackageStore::Get());
763   Если (!InsertPackage(PackageId))
765     Возвращает false
767   Записывает в ChildrenSet значение Dependencies.Find(PackageId)
769 Если (ChildrenSet == nullptr)
771   Возвращает false
774 Объявляет — TArray<FPackageId, TInlineAllocator<2048>> Stack(ChildrenSet->Array());
775 Цикл с условием — while (!Stack.IsEmpty())
777   Объявляет — FPackageId Child = Stack.Pop(EAllowShrinking::No);
779   Если (!OutDependencies.Contains(Child))
781     Вызывает OutDependencies.Add(Child)
782     Если (const TSet<FPackageId>* GrandChildrenSet = Dependencies.Find(Child))
784       Вызывает Stack.Append(GrandChildrenSet->Array())
789 Возвращает true
```

<a id="sym-474906"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::GetReferencers

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 792 · function

```
bool MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::GetReferencers(const FPackageId InPackageId,TSet<FPackageId> & OutReferencers)
```

AST · строки 792–821

```
794 Если (Roots.Contains(InPackageId))
796   Возвращает true
799 Объявляет — TSet<FPackageId>* ParentsSet = Referencers.Find(InPackageId);
800 Если (ParentsSet == nullptr)
802   Объявляет — FPackageStoreReadScope _(FPackageStore::Get());
804   Вызывает FPackageStoreLazyDatabase::Get().IterateAllPackages([this](const FPackageId& PackageId) { InsertPackage(PackageId); })
806   Вызывает FPackageStoreLazyDatabase::Get().IterateAllPackages( [this](const FPackageId& PackageId) { if (!Referencers.Contains(PackageId)) { Roots.Add(PackageId); } })
815   Записывает в ParentsSet значение Referencers.Find(InPackageId)
818 Записывает в OutReferencers значение MoveTemp(*ParentsSet)
820 Возвращает true
```

<a id="sym-474907"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::GetReferencers::__anon3c63bf130b02

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 804 · function

```
MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::GetReferencers::__anon3c63bf130b02(const FPackageId& PackageId)
```

Лямбда AST · строки 804–804

```
804 Захват лямбды — [this]
804 Вызывает InsertPackage(PackageId)
```

<a id="sym-474908"></a>

## MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::GetReferencers::__anon3c63bf130c02

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 808 · function

```
MemoryUsageQueries::Internal::FPackageDependenciesLazyDatabase::GetReferencers::__anon3c63bf130c02(const FPackageId& PackageId)
```

Лямбда AST · строки 808–813

```
807 Захват лямбды — [this]
809 Если (!Referencers.Contains(PackageId))
811   Вызывает Roots.Add(PackageId)
```

<a id="sym-474909"></a>

## MemoryUsageQueries::Internal::GetLongNamePackageStore

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 824 · function

```
bool MemoryUsageQueries::Internal::GetLongNamePackageStore(FStringView InShortPackageName,FName & OutLongPackageName)
```

AST · строки 824–827

```
826 Возвращает FPackageStoreLazyDatabase::Get().GetFirstPackageNameFromPartialName(InShortPackageName, OutLongPackageName)
```

<a id="sym-474910"></a>

## MemoryUsageQueries::Internal::GetLongNameAssetRegistry

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 829 · function

```
bool MemoryUsageQueries::Internal::GetLongNameAssetRegistry(FStringView InShortPackageName,FName & OutLongPackageName)
```

AST · строки 829–840

```
831 Объявляет — const FAssetRegistryModule& AssetRegistryModule = GetAssetRegistryModule();
833 Записывает в OutLongPackageName значение AssetRegistryModule.Get().GetFirstPackageByName(InShortPackageName)
834 Если (OutLongPackageName == NAME_None)
836   Возвращает false
839 Возвращает true
```

<a id="sym-474911"></a>

## MemoryUsageQueries::Internal::GetLongName

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 842 · function

```
bool MemoryUsageQueries::Internal::GetLongName(FStringView ShortPackageName,FName & OutLongPackageName,FOutputDevice * ErrorOutput)
```

AST · строки 842–860

```
844 Если (FPackageName::IsValidLongPackageName(ShortPackageName))
846   Записывает в OutLongPackageName значение FName(ShortPackageName)
847   Возвращает true
850 Объявляет — const bool Result = CVarMemQueryUsePackageStore->GetBool() && FPackageStore::Get().HasAnyBackendsMounted() ? GetLongNamePackageStore(ShortPackageName, OutLongPackageName) : GetLongNameAssetRegistry(ShortPackageName, OutLongPackageName);
855 Если (!Result && ErrorOutput)
857   Вызывает ErrorOutput->Logf(ELogVerbosity::Error, TEXT("MemQuery Error: Package not found: %.*s"), ShortPackageName.Len(), ShortPackageName.GetData())
859 Возвращает Result
```

<a id="sym-474912"></a>

## MemoryUsageQueries::Internal::GetLongNames

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 862 · function

```
bool MemoryUsageQueries::Internal::GetLongNames(const TArray<FString> & PackageNames,TSet<FName> & OutLongPackageNames,FOutputDevice * ErrorOutput)
```

AST · строки 862–875

```
864 Перебор — for (const auto& Package : PackageNames)
866   Объявляет — FName LongName;
867   Если (!GetLongName(Package, LongName, ErrorOutput))
869     Возвращает false
871   Вызывает OutLongPackageNames.Add(LongName)
874 Возвращает true
```

<a id="sym-474913"></a>

## MemoryUsageQueries::Internal::GetDependenciesCombined

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 877 · function

```
void MemoryUsageQueries::Internal::GetDependenciesCombined(const TArray<FName> & PackageNames,TSet<FName> & OutDependencies)
```

AST · строки 877–887

```
879 Объявляет — TSet<FName> Dependencies;
880 Перебор — for (const auto& PackageName : PackageNames)
882   Вызывает Dependencies.Empty()
883   Вызывает Internal::GetTransitiveDependencies(PackageName, Dependencies)
884   Вызывает OutDependencies.Append(Dependencies)
886 Вызывает OutDependencies.Append(PackageNames)
```

<a id="sym-474914"></a>

## MemoryUsageQueries::Internal::GetDependenciesShared

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 889 · function

```
void MemoryUsageQueries::Internal::GetDependenciesShared(const TArray<FName> & PackageNames,TSet<FName> & OutDependencies)
```

AST · строки 889–907

```
891 Объявляет — TSet<FName> Dependencies;
893 Цикл — for (int i = 0; i < PackageNames.Num(); i++)
895   Вызывает Dependencies.Empty()
896   Вызывает Internal::GetTransitiveDependencies(PackageNames[i], Dependencies)
897   Вызывает Dependencies.Add(PackageNames[i])
899   Если (i == 0)
901     Вызывает OutDependencies.Append(Dependencies)
902     Переходит к следующей итерации — continue;
905   Записывает в OutDependencies значение OutDependencies.Intersect(Dependencies)
```

<a id="sym-474915"></a>

## MemoryUsageQueries::Internal::PerformReachabilityAnalysis

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 909 · function

```
void MemoryUsageQueries::Internal::PerformReachabilityAnalysis(FMemoryUsageReferenceProcessor & ReferenceProcessor)
```

AST · строки 909–924

```
912 Объявляет — FGCArrayStruct ArrayStruct;
913 Вызывает ArrayStruct.SetInitialObjectsUnpadded(ReferenceProcessor.GetRootSet())
914 Вызывает ReferenceProcessor.SetMode(FMemoryUsageReferenceProcessor::Full)
915 Вызывает CollectReferences<FMemoryUsageReferenceCollector, FMemoryUsageReferenceProcessor>(ReferenceProcessor, ArrayStruct)
919 Объявляет — FGCArrayStruct ArrayStruct;
920 Вызывает ArrayStruct.SetInitialObjectsUnpadded(ReferenceProcessor.GetRootSet())
921 Вызывает ReferenceProcessor.SetMode(FMemoryUsageReferenceProcessor::Excluding)
922 Вызывает CollectReferences<FMemoryUsageReferenceCollector, FMemoryUsageReferenceProcessor>(ReferenceProcessor, ArrayStruct)
```

<a id="sym-474916"></a>

## MemoryUsageQueries::Internal::GetRemovablePackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 926 · function

```
void MemoryUsageQueries::Internal::GetRemovablePackages(const TArray<FName> & PackagesToUnload,TSet<FName> & OutRemovablePackages)
```

AST · строки 926–932

```
928 Объявляет — FMemoryUsageReferenceProcessor ReferenceProcessor;
929 Вызывает ReferenceProcessor.Init(PackagesToUnload)
930 Вызывает PerformReachabilityAnalysis(ReferenceProcessor)
931 Вызывает ReferenceProcessor.GetUnreachablePackages(OutRemovablePackages)
```

<a id="sym-474917"></a>

## MemoryUsageQueries::Internal::GetUnremovablePackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 934 · function

```
void MemoryUsageQueries::Internal::GetUnremovablePackages(const TArray<FName> & PackagesToUnload,TSet<FName> & OutUnremovablePackages)
```

AST · строки 934–952

```
936 Объявляет — FMemoryUsageReferenceProcessor ReferenceProcessor;
937 Вызывает ReferenceProcessor.Init(PackagesToUnload)
938 Вызывает PerformReachabilityAnalysis(ReferenceProcessor)
939 Объявляет — TSet<FName> UnreachablePackages;
940 Вызывает ReferenceProcessor.GetUnreachablePackages(UnreachablePackages)
942 Объявляет — TSet<FName> Dependencies;
943 Вызывает Internal::GetDependenciesCombined(PackagesToUnload, Dependencies)
945 Перебор — for (const auto& Package : Dependencies)
947   Если (!UnreachablePackages.Contains(Package) && StaticFindObjectFast(UPackage::StaticClass(), nullptr, Package, EFindObjectFlags::ExactClass) != nullptr)
949     Вызывает OutUnremovablePackages.Add(Package)
```

<a id="sym-474918"></a>

## MemoryUsageQueries::Internal::GetTransitiveDependenciesAssetRegistry

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 954 · function

```
void MemoryUsageQueries::Internal::GetTransitiveDependenciesAssetRegistry(FName PackageName,TSet<FName> & OutDependencies)
```

AST · строки 954–991

```
956 Объявляет — FAssetRegistryModule& AssetRegistryModule = GetAssetRegistryModule();
958 Объявляет — TArray<FName> PackageQueue;
959 Объявляет — TSet<FName> ExaminedPackages;
960 Объявляет — TArray<FName> PackageDependencies;
961 Вызывает OutDependencies.Empty()
963 Вызывает PackageQueue.Push(PackageName)
965 Цикл с условием — while (PackageQueue.Num() > 0)
967   Объявляет — const FName& CurrentPackage = PackageQueue.Pop();
968   Если (ExaminedPackages.Contains(CurrentPackage))
970     Переходит к следующей итерации — continue;
973   Вызывает ExaminedPackages.Add(CurrentPackage)
975   Если (CurrentPackage != PackageName && !OutDependencies.Contains(CurrentPackage))
977     Вызывает OutDependencies.Add(CurrentPackage)
980   Вызывает PackageDependencies.Empty()
981   Вызывает AssetRegistryModule.Get().GetDependencies(CurrentPackage, PackageDependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
983   Перебор — for (const auto& Package : PackageDependencies)
985     Если (!ExaminedPackages.Contains(Package))
987       Вызывает PackageQueue.Push(Package)
```

<a id="sym-474919"></a>

## MemoryUsageQueries::Internal::GetTransitiveDependenciesPackageStore

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 993 · function

```
void MemoryUsageQueries::Internal::GetTransitiveDependenciesPackageStore(FName PackageName,TSet<FName> & OutDependencies)
```

AST · строки 993–1016

```
995 Объявляет — const FPackageId PackageId = FPackageId::FromName(PackageName);
996 Объявляет — TSet<FPackageId> TransitiveDependencies;
997 Если (!FPackageDependenciesLazyDatabase::Get().GetDependencies(PackageId, TransitiveDependencies))
999   Завершает вызов без значения
1002 Вызывает OutDependencies.Empty()
1004 Перебор — for (const FPackageId DependencyId : TransitiveDependencies)
1006   Объявляет — FName Name;
1007   Если (FPackageStoreLazyDatabase::Get().GetPackageNameFromId(DependencyId, Name))
1009     Вызывает OutDependencies.Add(Name)
1011   Иначе
1013     Вызывает OutDependencies.Add(FName(EName::Package, DependencyId.Value()))
```

<a id="sym-474920"></a>

## MemoryUsageQueries::Internal::GetTransitiveDependencies

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 1018 · function

```
void MemoryUsageQueries::Internal::GetTransitiveDependencies(FName PackageName,TSet<FName> & OutDependencies)
```

AST · строки 1018–1028

```
1020 Если (CVarMemQueryUsePackageStore->GetBool() && FPackageStore::Get().HasAnyBackendsMounted())
1022   Вызывает GetTransitiveDependenciesPackageStore(PackageName, OutDependencies)
1024 Иначе
1026   Вызывает GetTransitiveDependenciesAssetRegistry(PackageName, OutDependencies)
```

<a id="sym-474921"></a>

## MemoryUsageQueries::Internal::SortPackagesBySize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 1030 · function

```
void MemoryUsageQueries::Internal::SortPackagesBySize(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TSet<FName> & Packages,TMap<FName,uint64> & OutPackagesWithSize)
```

AST · строки 1030–1034

```
1032 Вызывает GetPackagesSize(MemoryUsageInfoProvider, Packages, OutPackagesWithSize)
1033 Вызывает OutPackagesWithSize.ValueSort([&](const uint64& A, const uint64& B) { return A > B; })
```

<a id="sym-474922"></a>

## MemoryUsageQueries::Internal::SortPackagesBySize::__anon3c63bf130d02

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 1033 · function

```
MemoryUsageQueries::Internal::SortPackagesBySize::__anon3c63bf130d02(const uint64& A, const uint64& B)
```

Лямбда AST · строки 1033–1033

```
1033 Захват лямбды — [&]
1033 Возвращает A > B
```

<a id="sym-474923"></a>

## MemoryUsageQueries::Internal::GetPackagesSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 1036 · function

```
void MemoryUsageQueries::Internal::GetPackagesSize(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TSet<FName> & Packages,TMap<FName,uint64> & OutPackagesWithSize)
```

AST · строки 1036–1043

```
1038 Перебор — for (const auto& Package : Packages)
1040   Объявляет — uint64 Size = MemoryUsageInfoProvider->GetAssetMemoryUsage(Package);
1041   Вызывает OutPackagesWithSize.Add(Package, Size)
```

<a id="sym-474924"></a>

## MemoryUsageQueries::Internal::RemoveNonExistentPackagesAssetRegistry

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 1045 · function

```
void MemoryUsageQueries::Internal::RemoveNonExistentPackagesAssetRegistry(TMap<FName,uint64> & OutPackagesWithSize)
```

AST · строки 1045–1056

```
1047 Объявляет — FAssetRegistryModule& AssetRegistryModule = GetAssetRegistryModule();
1049 Цикл — for (auto It = OutPackagesWithSize.CreateIterator(); It; ++It)
1051   Если (!AssetRegistryModule.Get().DoesPackageExistOnDisk(It.Key()))
1053     Вызывает It.RemoveCurrent()
```

<a id="sym-474925"></a>

## MemoryUsageQueries::Internal::RemoveNonExistentPackagesPackageStore

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 1058 · function

```
void MemoryUsageQueries::Internal::RemoveNonExistentPackagesPackageStore(TMap<FName,uint64> & OutPackagesWithSize)
```

AST · строки 1058–1067

```
1060 Цикл — for (auto It = OutPackagesWithSize.CreateIterator(); It; ++It)
1062   Если (!FPackageStoreLazyDatabase::Get().DoesPackageExists(It.Key()))
1064     Вызывает It.RemoveCurrent()
```

<a id="sym-474926"></a>

## MemoryUsageQueries::Internal::RemoveNonExistentPackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 1069 · function

```
void MemoryUsageQueries::Internal::RemoveNonExistentPackages(TMap<FName,uint64> & OutPackagesWithSize)
```

AST · строки 1069–1079

```
1071 Если (CVarMemQueryUsePackageStore->GetBool() && FPackageStore::Get().HasAnyBackendsMounted())
1073   Вызывает RemoveNonExistentPackagesPackageStore(OutPackagesWithSize)
1075 Иначе
1077   Вызывает RemoveNonExistentPackagesAssetRegistry(OutPackagesWithSize)
```

<a id="sym-474927"></a>

## MemoryUsageQueries::Internal::RemoveFilteredPackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 1081 · function

```
void MemoryUsageQueries::Internal::RemoveFilteredPackages(TMap<FName,uint64> & OutPackagesWithSize,const FString & AssetSubstring)
```

AST · строки 1081–1091

```
1083 Цикл — for (auto It = OutPackagesWithSize.CreateIterator(); It; ++It)
1085   Объявляет — FString KeyString = It.Key().ToString();
1086   Если (!KeyString.Contains(AssetSubstring))
1088     Вызывает It.RemoveCurrent()
```

<a id="sym-474928"></a>

## MemoryUsageQueries::Internal::PrintTagsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueries.cpp, строка 1095 · function

```
void MemoryUsageQueries::Internal::PrintTagsWithSize(FOutputDevice & Ar,const TMap<FName,uint64> & TagsWithSize,const TCHAR * Name,bool bTruncate,int32 Limit,bool bCSV)
```

AST · строки 1095–1154

```
1097 Объявляет — uint64 TotalSize = 0U;
1098 Объявляет — static const FString NoScopeString(TEXT("No scope"));
1100 Если (Limit < 0)
1102   Записывает в Limit значение DefaultResultLimit
1105 Объявляет — int32 Num = TagsWithSize.Num();
1106 Объявляет — int32 TagsToDisplay = bTruncate ? FMath::Min(Num, Limit) : Num;
1107 Объявляет — int It = 0;
1109 Если (bCSV)
1111   Вызывает Ar.Logf(TEXT(",Name,SizeMB,SizeKB"))
1114 Перебор — for (auto& Elem : TagsWithSize)
1116   Если (It++ >= TagsToDisplay)
1118     Выходит из ближайшего цикла или switch — break;
1121   Обновляет TotalSize операцией += с Elem.Value
1122   Объявляет — const FString KeyName = Elem.Key.IsValid() ? Elem.Key.ToString() : NoScopeString;
1124   Объявляет — const float SizeMB = Elem.Value / (1024.0f * 1024.0f);
1125   Объявляет — const float SizeKB = Elem.Value / 1024.0f;
1127   Если (bCSV)
1129     Вызывает Ar.Logf(TEXT(",%s,%.2f,%.2f"), *KeyName, SizeMB, SizeKB)
1131   Иначе
1133     Вызывает Ar.Logf(TEXT("%s - %.2f MB (%.2f KB)"), *KeyName, SizeMB, SizeKB)
1137 Если (TagsToDisplay < Num && !bCSV)
1139   Вызывает Ar.Logf(TEXT("----------------------------------------------------------"))
1140   Вызывает Ar.Logf(TEXT("<<truncated>> - displayed %d out of %d %s."), TagsToDisplay, Num, Name)
1143 Объявляет — const float TotalSizeMB = TotalSize / (1024.0f * 1024.0f);
1144 Объявляет — const float TotalSizeKB = TotalSize / 1024.0f;
1146 Если (bCSV)
1148   Вызывает Ar.Logf(TEXT(",TOTAL,%.2f,%.2f"), TotalSizeMB, TotalSizeKB)
1150 Иначе
1152   Вызывает Ar.Logf(TEXT("TOTAL: %.2f MB (%.2f KB)"), TotalSizeMB, TotalSizeKB)
```

<a id="sym-474929"></a>

## FAssetMemoryBreakdown::FAssetMemoryBreakdown

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 16 · function

```
FAssetMemoryBreakdown::FAssetMemoryBreakdown()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-474930"></a>

## FAssetMemoryDetails::FAssetMemoryDetails

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 28 · function

```
FAssetMemoryDetails::FAssetMemoryDetails()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-474931"></a>

## FScopedOutputDevice::FScopedOutputDevice

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 54 · function

```
FScopedOutputDevice::FScopedOutputDevice(FOutputDevice * InDefaultOutputDevice)
```

AST · строки 54–58

```
54 Инициализирует — : CurrentOutputDevice(InDefaultOutputDevice)
57 Пустое тело функции.
```

<a id="sym-474932"></a>

## FScopedOutputDevice::~FScopedOutputDevice

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 60 · function

```
FScopedOutputDevice::~FScopedOutputDevice()
```

AST · строки 60–69

```
62 Если (FileArWrapper != nullptr)
64   Вызывает FileArWrapper->TearDown()
67 Операция — delete FileArWrapper
68 Операция — delete FileAr
```

<a id="sym-474933"></a>

## FScopedOutputDevice::GetOutputDevice

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 71 · function

```
FOutputDevice & FScopedOutputDevice::GetOutputDevice() const
```

Границы Ctags · строки 71–74

```
73 Возвращает *CurrentOutputDevice
```

<a id="sym-474934"></a>

## FScopedOutputDevice::OpenLogFile

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 76 · function

```
void FScopedOutputDevice::OpenLogFile(const FString & LogFileName,bool bCSV)
```

AST · строки 76–110

```
78 Если (FileArWrapper != nullptr || LogFileName.IsEmpty())
81   Завершает вызов без значения
84 Ветка препроцессора — #if ALLOW_DEBUG_FILES
86   Объявляет — const FString OutputDir = FPaths::ProfilingDir() / TEXT("MemQuery");
87   Вызывает IFileManager::Get().MakeDirectory(*OutputDir, true)
89   Объявляет — FString FileTimeString = FString::Printf(TEXT("_%s"), *FDateTime::Now().ToString(TEXT("%H%M%S")));
90   Объявляет — const FString FileExtension = (bCSV ? TEXT(".csv") : TEXT(".memquery"));
91   Объявляет — const FString LogFilename = OutputDir / (LogFileName + FileTimeString + FileExtension);
93   Записывает в FileAr значение IFileManager::Get().CreateDebugFileWriter(*LogFilename)
95   Если (FileAr != nullptr)
97     Записывает в FileArWrapper значение new FOutputDeviceArchiveWrapper(FileAr)
99     Если (FileArWrapper != nullptr)
101       Записывает в CurrentOutputDevice значение FileArWrapper
103     Иначе
105       Операция — delete FileAr
106       Записывает в FileAr значение nullptr
```

<a id="sym-474935"></a>

## FScopedOutputDevice::FScopedOutputDevice

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 113 · prototype

```
FScopedOutputDevice::FScopedOutputDevice()
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-474936"></a>

## FCommonParameters::FCommonParameters

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 133 · function

```
FCommonParameters::FCommonParameters(const TCHAR * Args)
```

AST · строки 133–161

```
135 Записывает в bTruncate значение !FParse::Param(Args, TEXT("notrunc"))
136 Записывает в bCSV значение FParse::Param(Args, TEXT("csv"))
138 Вызывает FParse::Value(Args, TEXT("Name="), Name)
139 Вызывает FParse::Value(Args, TEXT("Names="), Names)
140 Вызывает FParse::Value(Args, TEXT("Limit="), Limit)
141 Вызывает FParse::Value(Args, TEXT("Log="), LogFileName)
142 Вызывает FParse::Value(Args, TEXT("Asset="), AssetName)
144 Объявляет — FString GroupName;
145 Если (FParse::Value(Args, TEXT("Group="), GroupName))
147   Записывает в Group значение FName(*GroupName)
150 Объявляет — FString ClassName;
151 Если (FParse::Value(Args, TEXT("Class="), ClassName))
153   Записывает в Class значение FName(*ClassName)
156 Объявляет — FString CategoryName;
157 Если (FParse::Value(Args, TEXT("Category="), CategoryName))
159   Записывает в Category значение FName(*CategoryName)
```

<a id="sym-474937"></a>

## FCommonParameters::FCommonParameters

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 163 · prototype

```
FCommonParameters::FCommonParameters()
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-474938"></a>

## __anond1a0d6250102

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 171 · function

```
__anond1a0d6250102(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 171–198

```
170 Захват лямбды — []
172 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
173 Если (!MemQueryInfoProvider)
175   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
176   Завершает вызов без значения
178 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
180 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
181 Объявляет — FCommonParameters CommonArgs(*Cmd);
183 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
185 Объявляет — FName LongPackageName;
186 Если (MemoryUsageQueries::Internal::GetLongName(CommonArgs.Name, LongPackageName, &Ar))
188   Объявляет — uint64 ExclusiveSize = 0U;
189   Объявляет — uint64 InclusiveSize = 0U;
191   Вызывает MemoryUsageQueries::GetMemoryUsage(MemQueryInfoProvider, LongPackageName, ExclusiveSize, InclusiveSize)
192   Вызывает ScopedOutputDevice.GetOutputDevice().Logf(TEXT("MemoryUsage: ExclusiveSize: %.2f MiB (%.2f KiB); InclusiveSize: %.2f MiB (%.2f KiB)"), ExclusiveSize / (1024.f * 1024.f), ExclusiveSize / 1024.f, InclusiveSize / (1024.f * 1024.f), InclusiveSize / 1024.f)
```

<a id="sym-474939"></a>

## __anond1a0d6250202

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 205 · function

```
__anond1a0d6250202(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 205–233

```
204 Захват лямбды — []
206 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
207 Если (!MemQueryInfoProvider)
209   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
210   Завершает вызов без значения
212 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
214 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
215 Объявляет — FCommonParameters CommonArgs(*Cmd);
217 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
219 Если (!CommonArgs.Names.IsEmpty())
221   Объявляет — TArray<FString> Packages;
222   Вызывает CommonArgs.Names.ParseIntoArrayWS(Packages)
223   Объявляет — uint64 TotalSize;
224   Объявляет — TSet<FName> LongPackageNames;
225   Если (!MemoryUsageQueries::Internal::GetLongNames(Packages, LongPackageNames, &Ar))
227     Завершает вызов без значения
230   Вызывает MemoryUsageQueries::GetMemoryUsageCombined(MemQueryInfoProvider, LongPackageNames.Array(), TotalSize)
231   Вызывает ScopedOutputDevice.GetOutputDevice().Logf(TEXT("MemoryUsageCombined: TotalSize: %.2f MiB (%.2f KiB)"), TotalSize / (1024.f * 1024.f), TotalSize / 1024.f)
```

<a id="sym-474940"></a>

## __anond1a0d6250302

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 240 · function

```
__anond1a0d6250302(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 240–268

```
239 Захват лямбды — []
241 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
242 Если (!MemQueryInfoProvider)
244   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
245   Завершает вызов без значения
247 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
249 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
250 Объявляет — FCommonParameters CommonArgs(*Cmd);
252 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
254 Если (!CommonArgs.Names.IsEmpty())
256   Объявляет — TArray<FString> Packages;
257   Вызывает CommonArgs.Names.ParseIntoArrayWS(Packages)
258   Объявляет — uint64 SharedSize;
259   Объявляет — TSet<FName> LongPackageNames;
260   Если (!MemoryUsageQueries::Internal::GetLongNames(Packages, LongPackageNames, &Ar))
262     Завершает вызов без значения
265   Вызывает MemoryUsageQueries::GetMemoryUsageShared(MemQueryInfoProvider, LongPackageNames.Array(), SharedSize)
266   Вызывает ScopedOutputDevice.GetOutputDevice().Logf(TEXT("MemoryUsageShared: SharedSize: %.2f MiB (%.2f KiB)"), SharedSize / (1024.f * 1024.f), SharedSize / 1024.f)
```

<a id="sym-474941"></a>

## __anond1a0d6250402

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 275 · function

```
__anond1a0d6250402(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 275–303

```
274 Захват лямбды — []
276 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
277 Если (!MemQueryInfoProvider)
279   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
280   Завершает вызов без значения
282 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
284 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
285 Объявляет — FCommonParameters CommonArgs(*Cmd);
287 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
289 Если (!CommonArgs.Names.IsEmpty())
291   Объявляет — TArray<FString> Packages;
292   Вызывает CommonArgs.Names.ParseIntoArrayWS(Packages)
293   Объявляет — uint64 UniqueSize = 0U;
294   Объявляет — TSet<FName> LongPackageNames;
295   Если (!MemoryUsageQueries::Internal::GetLongNames(Packages, LongPackageNames, &Ar))
297     Завершает вызов без значения
300   Вызывает MemoryUsageQueries::GetMemoryUsageUnique(MemQueryInfoProvider, LongPackageNames.Array(), UniqueSize)
301   Вызывает ScopedOutputDevice.GetOutputDevice().Logf(TEXT("MemoryUsageUnique: UniqueSize: %.2f MiB (%.2f KiB)"), UniqueSize / (1024.f * 1024.f), UniqueSize / 1024.f)
```

<a id="sym-474942"></a>

## __anond1a0d6250502

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 310 · function

```
__anond1a0d6250502(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 310–338

```
309 Захват лямбды — []
311 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
312 Если (!MemQueryInfoProvider)
314   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
315   Завершает вызов без значения
317 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
319 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
320 Объявляет — FCommonParameters CommonArgs(*Cmd);
322 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
324 Если (!CommonArgs.Names.IsEmpty())
326   Объявляет — TArray<FString> Packages;
327   Вызывает CommonArgs.Names.ParseIntoArrayWS(Packages)
328   Объявляет — uint64 CommonSize = 0U;
329   Объявляет — TSet<FName> LongPackageNames;
330   Если (!MemoryUsageQueries::Internal::GetLongNames(Packages, LongPackageNames, &Ar))
332     Завершает вызов без значения
335   Вызывает MemoryUsageQueries::GetMemoryUsageCommon(MemQueryInfoProvider, LongPackageNames.Array(), CommonSize)
336   Вызывает ScopedOutputDevice.GetOutputDevice().Logf(TEXT("MemoryUsageCommon: CommonSize: %.2f MiB (%.2f KiB)"), CommonSize / (1024.f * 1024.f), CommonSize / 1024.f)
```

<a id="sym-474943"></a>

## __anond1a0d6250602

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 345 · function

```
__anond1a0d6250602(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 345–367

```
344 Захват лямбды — []
346 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
347 Если (!MemQueryInfoProvider)
349   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
350   Завершает вызов без значения
352 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
354 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
355 Объявляет — FCommonParameters CommonArgs(*Cmd);
357 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
359 Объявляет — FName LongPackageName;
360 Если (MemoryUsageQueries::Internal::GetLongName(CommonArgs.Name, LongPackageName, &Ar))
362   Объявляет — TMap<FName, uint64> DependenciesWithSize;
364   Вызывает MemoryUsageQueries::GetDependenciesWithSize(MemQueryInfoProvider, LongPackageName, DependenciesWithSize)
365   Вызывает MemoryUsageQueries::Internal::PrintTagsWithSize(ScopedOutputDevice.GetOutputDevice(), DependenciesWithSize, TEXT("Dependencies"), CommonArgs.bTruncate, CommonArgs.Limit, CommonArgs.bCSV)
```

<a id="sym-474944"></a>

## __anond1a0d6250702

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 374 · function

```
__anond1a0d6250702(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 374–402

```
373 Захват лямбды — []
375 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
376 Если (!MemQueryInfoProvider)
378   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
379   Завершает вызов без значения
381 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
383 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
384 Объявляет — FCommonParameters CommonArgs(*Cmd);
386 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
388 Если (!CommonArgs.Names.IsEmpty())
390   Объявляет — TArray<FString> Packages;
391   Вызывает CommonArgs.Names.ParseIntoArrayWS(Packages)
392   Объявляет — TMap<FName, uint64> CombinedDependenciesWithSize;
393   Объявляет — TSet<FName> LongPackageNames;
394   Если (!MemoryUsageQueries::Internal::GetLongNames(Packages, LongPackageNames, &Ar))
396     Завершает вызов без значения
399   Вызывает MemoryUsageQueries::GetDependenciesWithSizeCombined(MemQueryInfoProvider, LongPackageNames.Array(), CombinedDependenciesWithSize)
400   Вызывает MemoryUsageQueries::Internal::PrintTagsWithSize(ScopedOutputDevice.GetOutputDevice(), CombinedDependenciesWithSize, TEXT("Combined Dependencies"), CommonArgs.bTruncate, CommonArgs.Limit, CommonArgs.bCSV)
```

<a id="sym-474945"></a>

## __anond1a0d6250802

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 409 · function

```
__anond1a0d6250802(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 409–437

```
408 Захват лямбды — []
410 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
411 Если (!MemQueryInfoProvider)
413   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
414   Завершает вызов без значения
416 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
418 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
419 Объявляет — FCommonParameters CommonArgs(*Cmd);
421 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
423 Если (!CommonArgs.Names.IsEmpty())
425   Объявляет — TArray<FString> Packages;
426   Вызывает CommonArgs.Names.ParseIntoArrayWS(Packages)
427   Объявляет — TMap<FName, uint64> SharedDependenciesWithSize;
428   Объявляет — TSet<FName> LongPackageNames;
429   Если (!MemoryUsageQueries::Internal::GetLongNames(Packages, LongPackageNames, &Ar))
431     Завершает вызов без значения
434   Вызывает MemoryUsageQueries::GetDependenciesWithSizeShared(MemQueryInfoProvider, LongPackageNames.Array(), SharedDependenciesWithSize)
435   Вызывает MemoryUsageQueries::Internal::PrintTagsWithSize(ScopedOutputDevice.GetOutputDevice(), SharedDependenciesWithSize, TEXT("Shared Dependencies"), CommonArgs.bTruncate, CommonArgs.Limit, CommonArgs.bCSV)
```

<a id="sym-474946"></a>

## __anond1a0d6250902

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 444 · function

```
__anond1a0d6250902(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 444–472

```
443 Захват лямбды — []
445 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
446 Если (!MemQueryInfoProvider)
448   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
449   Завершает вызов без значения
451 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
453 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
454 Объявляет — FCommonParameters CommonArgs(*Cmd);
456 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
458 Если (!CommonArgs.Names.IsEmpty())
460   Объявляет — TArray<FString> Packages;
461   Вызывает CommonArgs.Names.ParseIntoArrayWS(Packages)
462   Объявляет — TMap<FName, uint64> UniqueDependenciesWithSize;
463   Объявляет — TSet<FName> LongPackageNames;
464   Если (!MemoryUsageQueries::Internal::GetLongNames(Packages, LongPackageNames, &Ar))
466     Завершает вызов без значения
469   Вызывает MemoryUsageQueries::GetDependenciesWithSizeUnique(MemQueryInfoProvider, LongPackageNames.Array(), UniqueDependenciesWithSize)
470   Вызывает MemoryUsageQueries::Internal::PrintTagsWithSize(ScopedOutputDevice.GetOutputDevice(), UniqueDependenciesWithSize, TEXT("Unique Dependencies"), CommonArgs.bTruncate, CommonArgs.Limit, CommonArgs.bCSV)
```

<a id="sym-474947"></a>

## __anond1a0d6250a02

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 479 · function

```
__anond1a0d6250a02(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 479–507

```
478 Захват лямбды — []
480 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
481 Если (!MemQueryInfoProvider)
483   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
484   Завершает вызов без значения
486 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
488 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
489 Объявляет — FCommonParameters CommonArgs(*Cmd);
491 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
493 Если (!CommonArgs.Names.IsEmpty())
495   Объявляет — TArray<FString> Packages;
496   Вызывает CommonArgs.Names.ParseIntoArrayWS(Packages)
497   Объявляет — TMap<FName, uint64> CommonDependenciesWithSize;
498   Объявляет — TSet<FName> LongPackageNames;
499   Если (!MemoryUsageQueries::Internal::GetLongNames(Packages, LongPackageNames, &Ar))
501     Завершает вызов без значения
504   Вызывает MemoryUsageQueries::GetDependenciesWithSizeCommon(MemQueryInfoProvider, LongPackageNames.Array(), CommonDependenciesWithSize)
505   Вызывает MemoryUsageQueries::Internal::PrintTagsWithSize(ScopedOutputDevice.GetOutputDevice(), CommonDependenciesWithSize, TEXT("Common Dependencies"), CommonArgs.bTruncate, CommonArgs.Limit, CommonArgs.bCSV)
```

<a id="sym-474948"></a>

## __anond1a0d6250b02

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 514 · function

```
__anond1a0d6250b02(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 514–576

```
513 Захват лямбды — []
515 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
516 Если (!MemQueryInfoProvider)
518   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
519   Завершает вызов без значения
521 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
523 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
524 Объявляет — FCommonParameters CommonArgs(*Cmd);
526 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
528 Объявляет — const UMemoryUsageQueriesConfig* Config = GetDefault<UMemoryUsageQueriesConfig>();
531 Объявляет — const TCHAR* Command = *Cmd;
533 Цикл — for (auto It = Config->SavingsPresets.CreateConstIterator(); It; ++It)
535   Если (!FParse::Command(&Command, *It.Key()))
537     Переходит к следующей итерации — continue;
540   Объявляет — TMap<FName, uint64> PresetSavings;
541   Объявляет — TSet<FName> Packages;
543   Объявляет — UClass* SavingsClass = FindObject<UClass>(nullptr, *It.Value());
544   Если (SavingsClass != nullptr)
546     Объявляет — TArray<UClass*> DerivedClasses;
547     Объявляет — TArray<UClass*> DerivedResults;
549     Вызывает GetDerivedClasses(SavingsClass, DerivedClasses, true)
551     Перебор — for (UClass* DerivedClass : DerivedClasses)
553       Объявляет — UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(DerivedClass);
554       Если (BPClass != nullptr)
556         Вызывает DerivedResults.Reset()
557         Вызывает GetDerivedClasses(BPClass, DerivedResults, false)
558         Если (DerivedResults.Num() == 0)
560           Вызывает Packages.Add(DerivedClass->GetPackage()->GetFName())
566   Перебор — for (const auto& Package : Packages)
568     Объявляет — uint64 Size = 0;
569     Вызывает MemoryUsageQueries::GetMemoryUsageUnique(MemQueryInfoProvider, TArray{Package}, Size)
570     Вызывает PresetSavings.Add(Package, Size)
573   Вызывает PresetSavings.ValueSort(TGreater<uint64>())
574   Вызывает MemoryUsageQueries::Internal::PrintTagsWithSize(ScopedOutputDevice.GetOutputDevice(), PresetSavings, *FString::Printf(TEXT("possible savings")), CommonArgs.bTruncate, CommonArgs.bCSV)
```

<a id="sym-474949"></a>

## __anond1a0d6250c02

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 585 · function

```
__anond1a0d6250c02(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 585–616

```
584 Захват лямбды — []
586 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
587 Если (!MemQueryInfoProvider)
589   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
590   Завершает вызов без значения
592 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
594 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
595 Объявляет — FCommonParameters CommonArgs(*Cmd);
597 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
599 Объявляет — bool bSuccess;
600 Объявляет — TMap<FName, uint64> AssetsWithSize;
602 Если (CommonArgs.Group != NAME_None || CommonArgs.Class != NAME_None)
604   Записывает в bSuccess значение MemoryUsageQueries::GetFilteredPackagesWithSize(AssetsWithSize, CommonArgs.Group, CommonArgs.AssetName, CommonArgs.Class)
606 Иначе
609   Записывает в bSuccess значение MemoryUsageQueries::GetFilteredPackagesWithSize(AssetsWithSize, CommonArgs.Group, CommonArgs.AssetName, CommonArgs.Class)
612 Если (bSuccess)
614   Вызывает MemoryUsageQueries::Internal::PrintTagsWithSize(ScopedOutputDevice.GetOutputDevice(), AssetsWithSize, TEXT("largest assets"), CommonArgs.bTruncate, CommonArgs.Limit, CommonArgs.bCSV)
```

<a id="sym-474950"></a>

## __anond1a0d6250d02

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 623 · function

```
__anond1a0d6250d02(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 623–645

```
622 Захват лямбды — []
624 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
625 Если (!MemQueryInfoProvider)
627   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
628   Завершает вызов без значения
630 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
632 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
633 Объявляет — FCommonParameters CommonArgs(*Cmd);
635 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
637 Объявляет — bool bSuccess;
638 Объявляет — TMap<FName, uint64> AssetsWithSize;
639 Записывает в bSuccess значение MemoryUsageQueries::GetFilteredPackagesCategorizedWithSize(AssetsWithSize, CommonArgs.Group, CommonArgs.AssetName, CommonArgs.Class, CommonArgs.Category, &ScopedOutputDevice.GetOutputDevice())
641 Если (bSuccess)
643   Вызывает MemoryUsageQueries::Internal::PrintTagsWithSize(ScopedOutputDevice.GetOutputDevice(), AssetsWithSize, TEXT("largest assets"), CommonArgs.bTruncate, CommonArgs.Limit, CommonArgs.bCSV)
```

<a id="sym-474951"></a>

## __anond1a0d6250e02

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 652 · function

```
__anond1a0d6250e02(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 652–671

```
651 Захват лямбды — []
653 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
654 Если (!MemQueryInfoProvider)
656   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
657   Завершает вызов без значения
659 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
661 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
662 Объявляет — FCommonParameters CommonArgs(*Cmd);
664 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
666 Объявляет — TMap<FName, uint64> ClassesWithSize;
667 Если (MemoryUsageQueries::GetFilteredClassesWithSize(ClassesWithSize, CommonArgs.Group, CommonArgs.AssetName, &Ar))
669   Вызывает MemoryUsageQueries::Internal::PrintTagsWithSize(ScopedOutputDevice.GetOutputDevice(), ClassesWithSize, *FString::Printf(TEXT("Largest Classes")), CommonArgs.bTruncate, CommonArgs.Limit, CommonArgs.bCSV)
```

<a id="sym-474952"></a>

## __anond1a0d6250f02

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 678 · function

```
__anond1a0d6250f02(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 678–697

```
677 Захват лямбды — []
679 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
680 Если (!MemQueryInfoProvider)
682   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
683   Завершает вызов без значения
685 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
687 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
688 Объявляет — FCommonParameters CommonArgs(*Cmd);
690 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
692 Объявляет — TMap<FName, uint64> GroupsWithSize;
693 Если (MemoryUsageQueries::GetFilteredGroupsWithSize(GroupsWithSize, CommonArgs.AssetName, CommonArgs.Class, &Ar))
695   Вызывает MemoryUsageQueries::Internal::PrintTagsWithSize(ScopedOutputDevice.GetOutputDevice(), GroupsWithSize, *FString::Printf(TEXT("Largest Groups")), CommonArgs.bTruncate, CommonArgs.Limit, CommonArgs.bCSV)
```

<a id="sym-474953"></a>

## PackageNameMatches

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 700 · function

```
bool PackageNameMatches(const FString & PackageName,const TArray<FString> & Conditions)
```

AST · строки 700–711

```
702 Перебор — for (const FString& Condition : Conditions)
704   Если ((FWildcardString::ContainsWildcards(*Condition) && FWildcardString::IsMatch(*Condition, *PackageName)) || (PackageName.Contains(Condition)))
706     Возвращает true
710 Возвращает false
```

<a id="sym-474954"></a>

## __anond1a0d6251002

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 718 · function

```
__anond1a0d6251002(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 718–948

```
717 Захват лямбды — []
719 Объявляет — const IMemoryUsageInfoProvider* MemQueryInfoProvider = MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider();
720 Если (!MemQueryInfoProvider)
722   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("MemoryUsageInfoProvider Error: Provider is not available. Please run with -LLM"))
723   Завершает вызов без значения
725 Объявляет — const FString Cmd = FString::Join(Args, TEXT(" "));
727 Объявляет — FScopedOutputDevice ScopedOutputDevice(&Ar);
728 Объявляет — FCommonParameters CommonArgs(*Cmd);
730 Вызывает ScopedOutputDevice.OpenLogFile(CommonArgs.LogFileName, CommonArgs.bCSV)
732 Объявляет — const bool bShowDependencies = FParse::Param(*Cmd, TEXT("ShowDeps"));
735 Объявляет — const TCHAR* Command = *Cmd;
737 Объявляет — FOutputDevice* CurrentOutputDevice = &ScopedOutputDevice.GetOutputDevice();
739 Объявляет — const UMemoryUsageQueriesConfig* Config = GetDefault<UMemoryUsageQueriesConfig>();
740 Цикл — for (auto It = Config->Collections.CreateConstIterator(); It; ++It)
742   Объявляет — const FCollectionInfo& CollectionInfo = *It;
744   Если (!FParse::Command(&Command, *CollectionInfo.Name))
746     Переходит к следующей итерации — continue;
750   Объявляет — TMap<FName, uint64> AssetsWithSize;
751   Объявляет — bool bSuccess = MemoryUsageQueries::GetFilteredPackagesWithSize(AssetsWithSize, NAME_None, "", NAME_None);
753   Если (!bSuccess)
755     Вызывает Ar.Logf(TEXT("Failed to gather assets for Collection %s"), *CollectionInfo.Name)
756     Выходит из ближайшего цикла или switch — break;
760   Объявляет — TArray<FName> PackageNames;
762   Объявляет — TMap<FName, FAssetMemoryDetails> AssetMemoryMap;
763   Перебор — for (const TPair<FName, uint64>& AssetSizePair : AssetsWithSize)
765     Объявляет — const FString& PackageName = AssetSizePair.Key.ToString();
767     Если (!FPackageName::IsValidLongPackageName(PackageName))
769       Переходит к следующей итерации — continue;
773     Если (PackageNameMatches(PackageName, CollectionInfo.Includes) && !PackageNameMatches(PackageName, CollectionInfo.Excludes))
775       Объявляет — FAssetMemoryDetails& AssetMemory = AssetMemoryMap.Add(AssetSizePair.Key);
776       Записывает в AssetMemory.MemoryBreakdown.ExclusiveSize значение AssetSizePair.Value
778       Объявляет — FName LongPackageName;
779       Если (!MemoryUsageQueries::Internal::GetLongName(PackageName, LongPackageName, &Ar))
781         Вызывает Ar.Logf(TEXT("Failed to get long package name for Asset %s"), *PackageName)
783       Вызывает MemoryUsageQueries::Internal::GetTransitiveDependencies(LongPackageName, AssetMemory.Dependencies)
784       Вызывает AssetMemory.Dependencies.Add(LongPackageName)
786       Вызывает PackageNames.Add(LongPackageName)
792   Объявляет — TMap<FName, uint64> InternalDependencies;
793   Объявляет — TMap<FName, uint64> ExternalDependencies;
794   Вызывает MemoryUsageQueries::GatherDependenciesForPackages(MemQueryInfoProvider, PackageNames, InternalDependencies, ExternalDependencies)
796   Объявляет — uint64 TotalCollectionSize = 0;
799   Перебор — for (TPair<FName, FAssetMemoryDetails>& Asset : AssetMemoryMap)
801     Объявляет — FAssetMemoryDetails& AssetMemory = Asset.Value;
802     Объявляет — FAssetMemoryBreakdown& AssetMemoryDetails = AssetMemory.MemoryBreakdown;
804     Перебор — for (FName& Dep : Asset.Value.Dependencies)
807       Если (AssetMemoryMap.Contains(Dep))
809         Переходит к следующей итерации — continue;
812       Объявляет — FAssetMemoryBreakdown DependencyMemory;
813       Объявляет — uint64* UniqueMemory = InternalDependencies.Find(Dep);
814       Объявляет — uint64* SharedMemory = ExternalDependencies.Find(Dep);
815       Объявляет — bool bRecordDependency = false;
817       Если (UniqueMemory != nullptr && *UniqueMemory != 0)
819         Записывает в DependencyMemory.UniqueSize значение *UniqueMemory
820         Обновляет AssetMemoryDetails.UniqueSize операцией += с DependencyMemory.UniqueSize
821         Операция — AssetMemory.UniqueRefCount++
822         Записывает в bRecordDependency значение true
825       Если (SharedMemory != nullptr && *SharedMemory != 0)
827         Записывает в DependencyMemory.SharedSize значение *SharedMemory
828         Обновляет AssetMemoryDetails.SharedSize операцией += с DependencyMemory.SharedSize
829         Операция — AssetMemory.SharedRefCount++
830         Записывает в bRecordDependency значение true
833       Если (bRecordDependency)
835         Вызывает AssetMemory.DependenciesToMemoryMap.Add(Dep, DependencyMemory)
839     Записывает в AssetMemoryDetails.TotalSize значение AssetMemoryDetails.ExclusiveSize + AssetMemoryDetails.UniqueSize
840     Обновляет TotalCollectionSize операцией += с AssetMemoryDetails.TotalSize
844   Вызывает AssetMemoryMap.ValueSort([](const FAssetMemoryDetails& A, const FAssetMemoryDetails& B) { return A.MemoryBreakdown.TotalSize > B.MemoryBreakdown.TotalSize; })
848   Если (CommonArgs.bCSV)
850     Вызывает CurrentOutputDevice->Logf(TEXT(",Asset,Exclusive KiB,Unique Refs KiB,Unique Ref Count,Shared Refs KiB,Shared Ref Count,Total KiB"))
852   Иначе
854     Вызывает CurrentOutputDevice->Logf( TEXT(" %100s %20s %20s %15s %20s %15s %25s"), TEXT("Asset"), TEXT("Exclusive KiB"), TEXT("Unique Refs KiB"), TEXT("Unique Ref Count"), TEXT("Shared Refs KiB"), TEXT("Shared Ref Count"), TEXT("Total KiB") )
867   Перебор — for (TPair<FName, FAssetMemoryDetails>& Asset : AssetMemoryMap)
869     Объявляет — FAssetMemoryDetails& AssetMemory = Asset.Value;
870     Объявляет — FAssetMemoryBreakdown& AssetMemoryDetails = AssetMemory.MemoryBreakdown;
872     Если (CommonArgs.bCSV)
874       Вызывает CurrentOutputDevice->Logf(TEXT(",%s,%.2f,%.2f,%d,%.2f,%d,%.2f"), *Asset.Key.ToString(), AssetMemoryDetails.ExclusiveSize / 1024.f, AssetMemoryDetails.UniqueSize / 1024.f, AssetMemory.UniqueRefCount, AssetMemoryDetails.SharedSize / 1024.f, AssetMemory.SharedRefCount, AssetMemoryDetails.TotalSize / 1024.f)
882     Иначе
884       Вызывает CurrentOutputDevice->Logf( TEXT(" %100s %20.2f %20.2f %15d %20.2f %15d %25.2f"), *Asset.Key.ToString(), AssetMemoryDetails.ExclusiveSize / 1024.f, AssetMemoryDetails.SharedSize / 1024.f, AssetMemory.SharedRefCount, AssetMemoryDetails.UniqueSize / 1024.f, AssetMemory.UniqueRefCount, AssetMemoryDetails.TotalSize / 1024.f )
898   Если (bShowDependencies)
900     Если (CommonArgs.bCSV)
902       Вызывает CurrentOutputDevice->Logf(TEXT(",Asset,Dependency,Unique KiB,Shared KiB"))
904     Иначе
906       Вызывает CurrentOutputDevice->Logf(TEXT(" %100s %100s %20s %20s"), TEXT("Asset"), TEXT("Dependency"), TEXT("Unique KiB"), TEXT("Shared KiB") )
914     Перебор — for (TPair<FName, FAssetMemoryDetails>& Asset : AssetMemoryMap)
916       Перебор — for (TPair<FName, FAssetMemoryBreakdown>& Dep : Asset.Value.DependenciesToMemoryMap)
918         Объявляет — const FString DependencyAssetName = Dep.Key.ToString();
919         Объявляет — const FAssetMemoryBreakdown& DepedencyMemoryDetails = Dep.Value;
921         Если (CommonArgs.bCSV)
923           Вызывает CurrentOutputDevice->Logf(TEXT(",%s,%s,%.2f,%.2f"), *Asset.Key.ToString(), *DependencyAssetName, DepedencyMemoryDetails.UniqueSize / 1024.f, DepedencyMemoryDetails.SharedSize / 1024.f)
926         Иначе
928           Вызывает CurrentOutputDevice->Logf(TEXT(" %100s %100s %20.2f %20.2f"), *Asset.Key.ToString(), *DependencyAssetName, DepedencyMemoryDetails.UniqueSize / 1024.f, DepedencyMemoryDetails.SharedSize / 1024.f )
939   Если (CommonArgs.bCSV)
941     Вызывает CurrentOutputDevice->Logf(TEXT(",TOTAL KiB,%.2f"), TotalCollectionSize / 1024.f)
943   Иначе
945     Вызывает CurrentOutputDevice->Logf(TEXT("TOTAL KiB: %.2f"), TotalCollectionSize / 1024.f)
```

<a id="sym-474955"></a>

## __anond1a0d6251002::__anond1a0d6251102

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesCommands.cpp, строка 844 · function

```
__anond1a0d6251002::__anond1a0d6251102(const FAssetMemoryDetails& A, const FAssetMemoryDetails& B)
```

Лямбда AST · строки 844–846

```
844 Захват лямбды — []
845 Возвращает A.MemoryBreakdown.TotalSize > B.MemoryBreakdown.TotalSize
```

<a id="sym-474956"></a>

## FMemoryUsageQueriesModule::StartupModule

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesModule.cpp, строка 9 · function

```
void FMemoryUsageQueriesModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-474957"></a>

## FMemoryUsageQueriesModule::ShutdownModule

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesModule.cpp, строка 13 · function

```
void FMemoryUsageQueriesModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-474958"></a>

## IMPLEMENT_MODULE

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FMemoryUsageQueriesModule,MemoryUsageQueries)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-474959"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::FMemoryUsageReferenceProcessor

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 31 · prototype

```
MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::FMemoryUsageReferenceProcessor()
```

[Разбор связанной реализации](symbols-0475.md#sym-474871)

<a id="sym-474960"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::Init

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 33 · prototype

```
void MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::Init(const TArray<FName> & PackageNames)
```

[Разбор связанной реализации](symbols-0475.md#sym-474872)

<a id="sym-474961"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::GetRootSet

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 34 · prototype

```
TArray<UObject * > & MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::GetRootSet()
```

[Разбор связанной реализации](symbols-0475.md#sym-474876)

<a id="sym-474962"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::HandleTokenStreamObjectReference

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 35 · prototype

```
void MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::HandleTokenStreamObjectReference(UE::GC::FWorkerContext & Context,const UObject * ReferencingObject,UObject * & Object,UE::GC::FTokenId TokenIndex,const EGCTokenType TokenType,bool bAllowReferenceElimination)
```

[Разбор связанной реализации](symbols-0475.md#sym-474877)

<a id="sym-474963"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::GetUnreachablePackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 36 · prototype

```
void MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::GetUnreachablePackages(TSet<FName> & OutUnreachablePackages)
```

[Разбор связанной реализации](symbols-0475.md#sym-474878)

<a id="sym-474964"></a>

## MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::SetMode

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 38 · function

```
void MemoryUsageQueries::Internal::FMemoryUsageReferenceProcessor::SetMode(EMode InMode)
```

Выполняет присваивание Mode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в Mode значение InMode
```

<a id="sym-474965"></a>

## MemoryUsageQueries::Internal::GetLongName

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 43 · prototype

```
bool MemoryUsageQueries::Internal::GetLongName(FStringView ShortPackageName,FName & OutLongPackageName,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474911)

<a id="sym-474966"></a>

## MemoryUsageQueries::Internal::GetLongNames

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 44 · prototype

```
bool MemoryUsageQueries::Internal::GetLongNames(const TArray<FString> & PackageNames,TSet<FName> & OutLongPackageNames,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474912)

<a id="sym-474967"></a>

## MemoryUsageQueries::Internal::GetDependenciesCombined

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 46 · prototype

```
void MemoryUsageQueries::Internal::GetDependenciesCombined(const TArray<FName> & PackageNames,TSet<FName> & OutDependencies)
```

[Разбор связанной реализации](symbols-0475.md#sym-474913)

<a id="sym-474968"></a>

## MemoryUsageQueries::Internal::GetDependenciesShared

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 47 · prototype

```
void MemoryUsageQueries::Internal::GetDependenciesShared(const TArray<FName> & PackageNames,TSet<FName> & OutDependencies)
```

[Разбор связанной реализации](symbols-0475.md#sym-474914)

<a id="sym-474969"></a>

## MemoryUsageQueries::Internal::GetRemovablePackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 50 · prototype

```
void MemoryUsageQueries::Internal::GetRemovablePackages(const TArray<FName> & PackagesToUnload,TSet<FName> & OutRemovablePackages)
```

[Разбор связанной реализации](symbols-0475.md#sym-474916)

Комментарий исходника

```
Get Packages that would be GC'd if PackagesToUnload were unloaded
```

<a id="sym-474970"></a>

## MemoryUsageQueries::Internal::GetUnremovablePackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 53 · prototype

```
void MemoryUsageQueries::Internal::GetUnremovablePackages(const TArray<FName> & PackagesToUnload,TSet<FName> & OutUnremovablePackages)
```

[Разбор связанной реализации](symbols-0475.md#sym-474917)

Комментарий исходника

```
Get Packages that would not be GC'd if PackagesToUnload were unloaded
```

<a id="sym-474971"></a>

## MemoryUsageQueries::Internal::GetTransitiveDependencies

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 55 · prototype

```
void MemoryUsageQueries::Internal::GetTransitiveDependencies(FName PackageName,TSet<FName> & OutDependencies)
```

[Разбор связанной реализации](symbols-0475.md#sym-474920)

<a id="sym-474972"></a>

## MemoryUsageQueries::Internal::SortPackagesBySize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 57 · prototype

```
void MemoryUsageQueries::Internal::SortPackagesBySize(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TSet<FName> & Packages,TMap<FName,uint64> & OutPackagesWithSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474921)

<a id="sym-474973"></a>

## MemoryUsageQueries::Internal::GetPackagesSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 58 · prototype

```
void MemoryUsageQueries::Internal::GetPackagesSize(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TSet<FName> & Packages,TMap<FName,uint64> & OutPackagesWithSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474923)

<a id="sym-474974"></a>

## MemoryUsageQueries::Internal::RemoveNonExistentPackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 60 · prototype

```
void MemoryUsageQueries::Internal::RemoveNonExistentPackages(TMap<FName,uint64> & OutPackagesWithSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474926)

<a id="sym-474975"></a>

## MemoryUsageQueries::Internal::RemoveFilteredPackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 61 · prototype

```
void MemoryUsageQueries::Internal::RemoveFilteredPackages(TMap<FName,uint64> & OutPackagesWithSize,const FString & AssetSubstring)
```

[Разбор связанной реализации](symbols-0475.md#sym-474927)

<a id="sym-474976"></a>

## MemoryUsageQueries::Internal::PrintTagsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Private/MemoryUsageQueriesPrivate.h, строка 63 · prototype

```
void MemoryUsageQueries::Internal::PrintTagsWithSize(FOutputDevice & Ar,const TMap<FName,uint64> & TagsWithSize,const TCHAR * Name,bool bTruncate=false,int32 Limit=-1,bool bCSV=false)
```

[Разбор связанной реализации](symbols-0475.md#sym-474928)

<a id="sym-474977"></a>

## IMemoryUsageInfoProvider::GetAssetMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageInfoProvider.h, строка 15 · prototype

```
UE_API uint64 IMemoryUsageInfoProvider::GetAssetMemoryUsage(FName Asset,FOutputDevice * ErrorOutput) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474827)

<a id="sym-474978"></a>

## IMemoryUsageInfoProvider::GetAssetsMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageInfoProvider.h, строка 17 · prototype

```
UE_API uint64 IMemoryUsageInfoProvider::GetAssetsMemoryUsage(const TSet<FName> & Assets,FOutputDevice * ErrorOutput) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474828)

<a id="sym-474979"></a>

## IMemoryUsageInfoProvider::GetAllAssetsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageInfoProvider.h, строка 19 · prototype

```
UE_API void IMemoryUsageInfoProvider::GetAllAssetsWithSize(TMap<FName,uint64> & OutAssets,FOutputDevice * ErrorOutput) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474830)

<a id="sym-474980"></a>

## IMemoryUsageInfoProvider::GetAssetsMemoryUsageWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageInfoProvider.h, строка 21 · prototype

```
UE_API uint64 IMemoryUsageInfoProvider::GetAssetsMemoryUsageWithSize(const TSet<FName> & Assets,TMap<FName,uint64> & OutSizes,FOutputDevice * ErrorOutput) const
```

[Разбор связанной реализации](symbols-0475.md#sym-474829)

<a id="sym-474981"></a>

## IMemoryUsageInfoProvider::IsProviderAvailable

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageInfoProvider.h, строка 23 · prototype

```
bool IMemoryUsageInfoProvider::IsProviderAvailable() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474982"></a>

## IMemoryUsageInfoProvider::GetAssetMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageInfoProvider.h, строка 24 · prototype

```
uint64 IMemoryUsageInfoProvider::GetAssetMemoryUsage(FName Asset) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474983"></a>

## IMemoryUsageInfoProvider::GetAssetsMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageInfoProvider.h, строка 25 · prototype

```
uint64 IMemoryUsageInfoProvider::GetAssetsMemoryUsage(const TSet<FName> & Assets) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474984"></a>

## IMemoryUsageInfoProvider::GetAllAssetsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageInfoProvider.h, строка 26 · prototype

```
void IMemoryUsageInfoProvider::GetAllAssetsWithSize(TMap<FName,uint64> & OutAssets) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474985"></a>

## IMemoryUsageInfoProvider::GetAssetsMemoryUsageWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageInfoProvider.h, строка 27 · prototype

```
uint64 IMemoryUsageInfoProvider::GetAssetsMemoryUsageWithSize(const TSet<FName> & Assets,TMap<FName,uint64> & OutSizes) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-474986"></a>

## MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 21 · prototype

```
IMemoryUsageInfoProvider * MemoryUsageQueries::GetCurrentMemoryUsageInfoProvider()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0475.md#sym-474837) · [вариант 2](symbols-0475.md#sym-474842)

<a id="sym-474987"></a>

## MemoryUsageQueries::GetMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 23 · prototype

```
bool MemoryUsageQueries::GetMemoryUsage(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const FString & PackageName,uint64 & OutExclusiveSize,uint64 & OutInclusiveSize,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474850)

<a id="sym-474988"></a>

## MemoryUsageQueries::GetMemoryUsageCombined

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 25 · prototype

```
bool MemoryUsageQueries::GetMemoryUsageCombined(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,uint64 & OutTotalSize,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474852)

<a id="sym-474989"></a>

## MemoryUsageQueries::GetMemoryUsageShared

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 27 · prototype

```
bool MemoryUsageQueries::GetMemoryUsageShared(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,uint64 & OutTotalSize,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474854)

<a id="sym-474990"></a>

## MemoryUsageQueries::GetMemoryUsageUnique

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 29 · prototype

```
bool MemoryUsageQueries::GetMemoryUsageUnique(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,uint64 & OutUniqueSize,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474856)

<a id="sym-474991"></a>

## MemoryUsageQueries::GetMemoryUsageCommon

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 31 · prototype

```
bool MemoryUsageQueries::GetMemoryUsageCommon(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,uint64 & OutCommonSize,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474858)

<a id="sym-474992"></a>

## MemoryUsageQueries::GetDependenciesWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 34 · prototype

```
bool MemoryUsageQueries::GetDependenciesWithSize(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const FString & PackageName,TMap<FName,uint64> & OutDependenciesWithSize,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474862)

<a id="sym-474993"></a>

## MemoryUsageQueries::GetDependenciesWithSizeCombined

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 36 · prototype

```
bool MemoryUsageQueries::GetDependenciesWithSizeCombined(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474864)

<a id="sym-474994"></a>

## MemoryUsageQueries::GetDependenciesWithSizeShared

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 38 · prototype

```
bool MemoryUsageQueries::GetDependenciesWithSizeShared(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474866)

<a id="sym-474995"></a>

## MemoryUsageQueries::GetDependenciesWithSizeUnique

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 40 · prototype

```
bool MemoryUsageQueries::GetDependenciesWithSizeUnique(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474868)

<a id="sym-474996"></a>

## MemoryUsageQueries::GetDependenciesWithSizeCommon

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 42 · prototype

```
bool MemoryUsageQueries::GetDependenciesWithSizeCommon(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474870)

<a id="sym-474997"></a>

## MemoryUsageQueries::GetMemoryUsage

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 44 · prototype

```
void MemoryUsageQueries::GetMemoryUsage(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const FName & PackageName,uint64 & OutExclusiveSize,uint64 & OutInclusiveSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474849)

<a id="sym-474998"></a>

## MemoryUsageQueries::GetMemoryUsageCombined

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 45 · prototype

```
void MemoryUsageQueries::GetMemoryUsageCombined(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,uint64 & OutTotalSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474851)

<a id="sym-474999"></a>

## MemoryUsageQueries::GetMemoryUsageShared

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 46 · prototype

```
void MemoryUsageQueries::GetMemoryUsageShared(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,uint64 & OutTotalSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474853)

<a id="sym-475000"></a>

## MemoryUsageQueries::GetMemoryUsageUnique

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 47 · prototype

```
void MemoryUsageQueries::GetMemoryUsageUnique(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,uint64 & OutUniqueSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474855)

