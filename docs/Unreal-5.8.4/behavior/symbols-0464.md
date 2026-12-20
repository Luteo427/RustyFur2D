# Записи 463001–464000

[По модулям](README.md) · [Предыдущий том](symbols-0463.md) · [Следующий том](symbols-0465.md)

<a id="sym-463001"></a>

## UE::PixelStreaming::WebRTCI420BufferWrapper::WebRTCI420BufferWrapper

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 16 · function

```
UE::PixelStreaming::WebRTCI420BufferWrapper::WebRTCI420BufferWrapper(TSharedPtr<FPixelCaptureBufferI420> InCaptureBuffer)
```

AST · строки 16–17

```
17 Инициализирует — : CaptureBuffer(InCaptureBuffer)
17 Пустое тело функции.
```

<a id="sym-463002"></a>

## UE::PixelStreaming::WebRTCI420BufferWrapper::~WebRTCI420BufferWrapper

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 18 · prototype

```
UE::PixelStreaming::WebRTCI420BufferWrapper::~WebRTCI420BufferWrapper()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463003"></a>

## UE::PixelStreaming::WebRTCI420BufferWrapper::width

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 19 · function

```
int UE::PixelStreaming::WebRTCI420BufferWrapper::width() const
```

Возвращает результат CaptureBuffer->GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает CaptureBuffer->GetWidth()
```

<a id="sym-463004"></a>

## UE::PixelStreaming::WebRTCI420BufferWrapper::height

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 20 · function

```
int UE::PixelStreaming::WebRTCI420BufferWrapper::height() const
```

Возвращает результат CaptureBuffer->GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает CaptureBuffer->GetHeight()
```

<a id="sym-463005"></a>

## UE::PixelStreaming::WebRTCI420BufferWrapper::DataY

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 21 · function

```
const uint8_t * UE::PixelStreaming::WebRTCI420BufferWrapper::DataY() const
```

Возвращает результат CaptureBuffer->GetDataY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает CaptureBuffer->GetDataY()
```

<a id="sym-463006"></a>

## UE::PixelStreaming::WebRTCI420BufferWrapper::DataU

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 22 · function

```
const uint8_t * UE::PixelStreaming::WebRTCI420BufferWrapper::DataU() const
```

Возвращает результат CaptureBuffer->GetDataU без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает CaptureBuffer->GetDataU()
```

<a id="sym-463007"></a>

## UE::PixelStreaming::WebRTCI420BufferWrapper::DataV

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 23 · function

```
const uint8_t * UE::PixelStreaming::WebRTCI420BufferWrapper::DataV() const
```

Возвращает результат CaptureBuffer->GetDataV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает CaptureBuffer->GetDataV()
```

<a id="sym-463008"></a>

## UE::PixelStreaming::WebRTCI420BufferWrapper::StrideY

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 24 · function

```
int UE::PixelStreaming::WebRTCI420BufferWrapper::StrideY() const
```

Возвращает результат CaptureBuffer->GetStrideY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает CaptureBuffer->GetStrideY()
```

<a id="sym-463009"></a>

## UE::PixelStreaming::WebRTCI420BufferWrapper::StrideU

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 25 · function

```
int UE::PixelStreaming::WebRTCI420BufferWrapper::StrideU() const
```

Возвращает результат CaptureBuffer->GetStrideUV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает CaptureBuffer->GetStrideUV()
```

<a id="sym-463010"></a>

## UE::PixelStreaming::WebRTCI420BufferWrapper::StrideV

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 26 · function

```
int UE::PixelStreaming::WebRTCI420BufferWrapper::StrideV() const
```

Возвращает результат CaptureBuffer->GetStrideUV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает CaptureBuffer->GetStrideUV()
```

<a id="sym-463011"></a>

## UE::PixelStreaming::FFrameBufferI420::FFrameBufferI420

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 38 · function

```
UE::PixelStreaming::FFrameBufferI420::FFrameBufferI420(TSharedPtr<FPixelCaptureBufferI420> Buffer)
```

AST · строки 38–39

```
39 Инициализирует — : I420BufferWrapper(new rtc::RefCountedObject<WebRTCI420BufferWrapper>(Buffer))
39 Пустое тело функции.
```

<a id="sym-463012"></a>

## UE::PixelStreaming::FFrameBufferI420::~FFrameBufferI420

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 41 · prototype

```
UE::PixelStreaming::FFrameBufferI420::~FFrameBufferI420()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463013"></a>

## UE::PixelStreaming::FFrameBufferI420::type

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 43 · function

```
webrtc::VideoFrameBuffer::Type UE::PixelStreaming::FFrameBufferI420::type() const
```

AST · строки 43–43

```
43 Возвращает webrtc::VideoFrameBuffer::Type::kNative
```

<a id="sym-463014"></a>

## UE::PixelStreaming::FFrameBufferI420::width

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 44 · function

```
int UE::PixelStreaming::FFrameBufferI420::width() const
```

Возвращает результат I420BufferWrapper->width без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает I420BufferWrapper->width()
```

<a id="sym-463015"></a>

## UE::PixelStreaming::FFrameBufferI420::height

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 45 · function

```
int UE::PixelStreaming::FFrameBufferI420::height() const
```

Возвращает результат I420BufferWrapper->height без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает I420BufferWrapper->height()
```

<a id="sym-463016"></a>

## UE::PixelStreaming::FFrameBufferI420::ToI420

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 47 · function

```
rtc::scoped_refptr<webrtc::I420BufferInterface> UE::PixelStreaming::FFrameBufferI420::ToI420()
```

AST · строки 47–47

```
47 Возвращает I420BufferWrapper
```

<a id="sym-463017"></a>

## UE::PixelStreaming::FFrameBufferI420::GetI420

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferI420.h, строка 48 · function

```
const webrtc::I420BufferInterface * UE::PixelStreaming::FFrameBufferI420::GetI420() const
```

Возвращает результат I420BufferWrapper.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает I420BufferWrapper.get()
```

<a id="sym-463018"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatBase::FFrameBufferMultiFormatBase

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.cpp, строка 7 · function

```
UE::PixelStreaming::FFrameBufferMultiFormatBase::FFrameBufferMultiFormatBase(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer,uint32 InStreamId)
```

AST · строки 7–11

```
8 Инициализирует — : FrameCapturer(InFrameCapturer) , StreamId(InStreamId)
10 Пустое тело функции.
```

<a id="sym-463019"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatLayered::FFrameBufferMultiFormatLayered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.cpp, строка 13 · function

```
UE::PixelStreaming::FFrameBufferMultiFormatLayered::FFrameBufferMultiFormatLayered(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer,uint32 InStreamId,FIntPoint SourceResolution)
```

AST · строки 13–17

```
14 Инициализирует — : FFrameBufferMultiFormatBase(InFrameCapturer, InStreamId) , SourceResolution(SourceResolution)
16 Пустое тело функции.
```

<a id="sym-463020"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatLayered::width

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.cpp, строка 19 · function

```
int UE::PixelStreaming::FFrameBufferMultiFormatLayered::width() const
```

AST · строки 19–22

```
21 Возвращает SourceResolution.X
```

<a id="sym-463021"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatLayered::height

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.cpp, строка 24 · function

```
int UE::PixelStreaming::FFrameBufferMultiFormatLayered::height() const
```

AST · строки 24–27

```
26 Возвращает SourceResolution.Y
```

<a id="sym-463022"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatLayered::GetLayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.cpp, строка 29 · function

```
rtc::scoped_refptr<FFrameBufferMultiFormat> UE::PixelStreaming::FFrameBufferMultiFormatLayered::GetLayer(FIntPoint Resolution) const
```

AST · строки 29–36

```
31 Ветка препроцессора — #if WEBRTC_5414
32   Возвращает rtc::make_ref_counted<FFrameBufferMultiFormat>(FrameCapturer, StreamId, Resolution)
33   Ветка препроцессора — #else
34     Возвращает new rtc::RefCountedObject<FFrameBufferMultiFormat>(FrameCapturer, StreamId, Resolution)
```

<a id="sym-463023"></a>

## UE::PixelStreaming::FFrameBufferMultiFormat::FFrameBufferMultiFormat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.cpp, строка 38 · function

```
UE::PixelStreaming::FFrameBufferMultiFormat::FFrameBufferMultiFormat(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer,uint32 InStreamId,FIntPoint Resolution)
```

AST · строки 38–42

```
39 Инициализирует — : FFrameBufferMultiFormatBase(InFrameCapturer, InStreamId) , Resolution(Resolution)
41 Пустое тело функции.
```

<a id="sym-463024"></a>

## UE::PixelStreaming::FFrameBufferMultiFormat::width

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.cpp, строка 44 · function

```
int UE::PixelStreaming::FFrameBufferMultiFormat::width() const
```

AST · строки 44–47

```
46 Возвращает Resolution.X
```

<a id="sym-463025"></a>

## UE::PixelStreaming::FFrameBufferMultiFormat::height

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.cpp, строка 49 · function

```
int UE::PixelStreaming::FFrameBufferMultiFormat::height() const
```

AST · строки 49–52

```
51 Возвращает Resolution.Y
```

<a id="sym-463026"></a>

## UE::PixelStreaming::FFrameBufferMultiFormat::RequestFormat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.cpp, строка 54 · function

```
IPixelCaptureOutputFrame * UE::PixelStreaming::FFrameBufferMultiFormat::RequestFormat(int32 Format) const
```

AST · строки 54–70

```
57 Если (TSharedPtr<IPixelCaptureOutputFrame>* CachedFrame = CachedFormat.Find(Format))
59   Возвращает CachedFrame->Get()
62 Если (!FrameCapturer)
64   Возвращает nullptr
67 Объявляет — TSharedPtr<IPixelCaptureOutputFrame> Frame = FrameCapturer->WaitForFormat(Format, Resolution);
68 Вызывает CachedFormat.Add(Format, Frame)
69 Возвращает Frame.Get()
```

<a id="sym-463027"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatBase::FFrameBufferMultiFormatBase

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 18 · prototype

```
UE::PixelStreaming::FFrameBufferMultiFormatBase::FFrameBufferMultiFormatBase(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer,uint32 InStreamId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463018)

<a id="sym-463028"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatBase::~FFrameBufferMultiFormatBase

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 19 · prototype

```
UE::PixelStreaming::FFrameBufferMultiFormatBase::~FFrameBufferMultiFormatBase()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463029"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatBase::type

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 21 · function

```
webrtc::VideoFrameBuffer::Type UE::PixelStreaming::FFrameBufferMultiFormatBase::type() const
```

AST · строки 21–21

```
21 Возвращает webrtc::VideoFrameBuffer::Type::kNative
```

<a id="sym-463030"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatBase::ToI420

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 23 · function

```
rtc::scoped_refptr<webrtc::I420BufferInterface> UE::PixelStreaming::FFrameBufferMultiFormatBase::ToI420()
```

AST · строки 23–27

```
25 Вызывает unimplemented()
26 Возвращает nullptr
```

<a id="sym-463031"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatBase::GetI420

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 29 · function

```
const webrtc::I420BufferInterface * UE::PixelStreaming::FFrameBufferMultiFormatBase::GetI420() const
```

AST · строки 29–33

```
31 Вызывает unimplemented()
32 Возвращает nullptr
```

<a id="sym-463032"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatBase::SetSourceStreamId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 35 · function

```
void UE::PixelStreaming::FFrameBufferMultiFormatBase::SetSourceStreamId(uint32 InStreamId)
```

Выполняет присваивание StreamId из InStreamId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в StreamId значение InStreamId
```

<a id="sym-463033"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatLayered::FFrameBufferMultiFormatLayered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 48 · prototype

```
UE::PixelStreaming::FFrameBufferMultiFormatLayered::FFrameBufferMultiFormatLayered(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer,uint32 InStreamId,FIntPoint SourceResolution)
```

[Разбор связанной реализации](symbols-0464.md#sym-463019)

<a id="sym-463034"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatLayered::~FFrameBufferMultiFormatLayered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 49 · prototype

```
UE::PixelStreaming::FFrameBufferMultiFormatLayered::~FFrameBufferMultiFormatLayered()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463035"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatLayered::width

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 51 · prototype

```
int UE::PixelStreaming::FFrameBufferMultiFormatLayered::width() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463020)

<a id="sym-463036"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatLayered::height

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 52 · prototype

```
int UE::PixelStreaming::FFrameBufferMultiFormatLayered::height() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463021)

<a id="sym-463037"></a>

## UE::PixelStreaming::FFrameBufferMultiFormatLayered::GetLayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 54 · prototype

```
rtc::scoped_refptr<FFrameBufferMultiFormat> UE::PixelStreaming::FFrameBufferMultiFormatLayered::GetLayer(FIntPoint Resolution) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463022)

<a id="sym-463038"></a>

## UE::PixelStreaming::FFrameBufferMultiFormat::FFrameBufferMultiFormat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 66 · prototype

```
UE::PixelStreaming::FFrameBufferMultiFormat::FFrameBufferMultiFormat(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer,uint32 StreamId,FIntPoint InResolution)
```

[Разбор связанной реализации](symbols-0464.md#sym-463023)

<a id="sym-463039"></a>

## UE::PixelStreaming::FFrameBufferMultiFormat::~FFrameBufferMultiFormat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 67 · prototype

```
UE::PixelStreaming::FFrameBufferMultiFormat::~FFrameBufferMultiFormat()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463040"></a>

## UE::PixelStreaming::FFrameBufferMultiFormat::width

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 69 · prototype

```
int UE::PixelStreaming::FFrameBufferMultiFormat::width() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463024)

<a id="sym-463041"></a>

## UE::PixelStreaming::FFrameBufferMultiFormat::height

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 70 · prototype

```
int UE::PixelStreaming::FFrameBufferMultiFormat::height() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463025)

<a id="sym-463042"></a>

## UE::PixelStreaming::FFrameBufferMultiFormat::RequestFormat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 72 · prototype

```
IPixelCaptureOutputFrame * UE::PixelStreaming::FFrameBufferMultiFormat::RequestFormat(int32 Format) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463026)

<a id="sym-463043"></a>

## UE::PixelStreaming::FFrameBufferMultiFormat::GetSourceStreamId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferMultiFormat.h, строка 74 · function

```
uint32 UE::PixelStreaming::FFrameBufferMultiFormat::GetSourceStreamId() const
```

AST · строки 74–74

```
74 Возвращает StreamId
```

<a id="sym-463044"></a>

## UE::PixelStreaming::FFrameBufferRHI::FFrameBufferRHI

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferRHI.h, строка 16 · function

```
UE::PixelStreaming::FFrameBufferRHI::FFrameBufferRHI(TSharedPtr<FVideoResourceRHI> VideoResourceRHI)
```

AST · строки 16–16

```
16 Инициализирует — : VideoResourceRHI(VideoResourceRHI)
16 Пустое тело функции.
```

<a id="sym-463045"></a>

## UE::PixelStreaming::FFrameBufferRHI::~FFrameBufferRHI

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferRHI.h, строка 19 · prototype

```
UE::PixelStreaming::FFrameBufferRHI::~FFrameBufferRHI()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463046"></a>

## UE::PixelStreaming::FFrameBufferRHI::type

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferRHI.h, строка 21 · function

```
webrtc::VideoFrameBuffer::Type UE::PixelStreaming::FFrameBufferRHI::type() const
```

AST · строки 21–21

```
21 Возвращает webrtc::VideoFrameBuffer::Type::kNative
```

<a id="sym-463047"></a>

## UE::PixelStreaming::FFrameBufferRHI::width

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferRHI.h, строка 22 · function

```
int UE::PixelStreaming::FFrameBufferRHI::width() const
```

AST · строки 22–22

```
22 Возвращает VideoResourceRHI->GetDescriptor().Width
```

<a id="sym-463048"></a>

## UE::PixelStreaming::FFrameBufferRHI::height

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferRHI.h, строка 23 · function

```
int UE::PixelStreaming::FFrameBufferRHI::height() const
```

AST · строки 23–23

```
23 Возвращает VideoResourceRHI->GetDescriptor().Height
```

<a id="sym-463049"></a>

## UE::PixelStreaming::FFrameBufferRHI::ToI420

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferRHI.h, строка 25 · function

```
rtc::scoped_refptr<webrtc::I420BufferInterface> UE::PixelStreaming::FFrameBufferRHI::ToI420()
```

AST · строки 25–29

```
27 Вызывает unimplemented()
28 Возвращает nullptr
```

<a id="sym-463050"></a>

## UE::PixelStreaming::FFrameBufferRHI::GetI420

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferRHI.h, строка 31 · function

```
const webrtc::I420BufferInterface * UE::PixelStreaming::FFrameBufferRHI::GetI420() const
```

AST · строки 31–35

```
33 Вызывает unimplemented()
34 Возвращает nullptr
```

<a id="sym-463051"></a>

## UE::PixelStreaming::FFrameBufferRHI::GetVideoResource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FrameBufferRHI.h, строка 37 · function

```
TSharedPtr<FVideoResourceRHI> UE::PixelStreaming::FFrameBufferRHI::GetVideoResource()
```

AST · строки 37–37

```
37 Возвращает VideoResourceRHI
```

<a id="sym-463052"></a>

## UE::PixelStreaming::FFreezeFrame::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 30 · function

```
TSharedPtr<FFreezeFrame> UE::PixelStreaming::FFreezeFrame::Create(TWeakPtr<TThreadSafeMap<FPixelStreamingPlayerId,FPlayerContext>> InPlayers)
```

AST · строки 30–35

```
32 Объявляет — TSharedPtr<FFreezeFrame> FF = TSharedPtr<FFreezeFrame>(new FFreezeFrame());
33 Вызывает FF->SetPlayers(InPlayers)
34 Возвращает FF
```

<a id="sym-463053"></a>

## UE::PixelStreaming::FFreezeFrame::~FFreezeFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 37 · function

```
UE::PixelStreaming::FFreezeFrame::~FFreezeFrame()
```

Передаёт управление RemoveFreezeFrameBinding без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает RemoveFreezeFrameBinding()
```

<a id="sym-463054"></a>

## UE::PixelStreaming::FFreezeFrame::SetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 42 · function

```
void UE::PixelStreaming::FFreezeFrame::SetVideoInput(TWeakPtr<FPixelStreamingVideoInput> InVideoInput)
```

AST · строки 42–46

```
44 Записывает в VideoInput значение InVideoInput
45 Вызывает RemoveFreezeFrameBinding()
```

<a id="sym-463055"></a>

## UE::PixelStreaming::FFreezeFrame::SetPlayers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 48 · function

```
void UE::PixelStreaming::FFreezeFrame::SetPlayers(TWeakPtr<TThreadSafeMap<FPixelStreamingPlayerId,FPlayerContext>> InPlayers)
```

Выполняет присваивание WeakPlayers из InPlayers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в WeakPlayers значение InPlayers
```

<a id="sym-463056"></a>

## UE::PixelStreaming::CopyTexture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 57 · function

```
void UE::PixelStreaming::CopyTexture(FRHICommandList & RHICmdList,FTextureRHIRef SourceTexture,FTextureRHIRef DestTexture)
```

AST · строки 57–116

```
59 Если (SourceTexture->GetDesc().Format == DestTexture->GetDesc().Format && SourceTexture->GetDesc().Extent.X == DestTexture->GetDesc().Extent.X && SourceTexture->GetDesc().Extent.Y == DestTexture->GetDesc().Extent.Y)
64   Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::Unknown, ERHIAccess::CopySrc))
65   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::Unknown, ERHIAccess::CopyDest))
68   Вызывает RHICmdList.CopyTexture(SourceTexture, DestTexture, {})
70 Иначе
72   Объявляет — IRendererModule* RendererModule = &FModuleManager::GetModuleChecked<IRendererModule>("Renderer");
74   Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
75   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
78   Объявляет — FRHIRenderPassInfo RPInfo(DestTexture, ERenderTargetActions::Load_Store);
79   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("PixelStreaming::CopyTexture"))
81   Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
82   Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
83   Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
85   Вызывает RHICmdList.SetViewport(0, 0, 0.0f, DestTexture->GetDesc().Extent.X, DestTexture->GetDesc().Extent.Y, 1.0f)
87   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
88   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
89   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
90   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
91   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
92   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
93   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
94   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
95   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
96   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
98   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Point>::GetRHI(), SourceTexture)
100   Объявляет — FIntPoint TargetBufferSize(DestTexture->GetDesc().Extent.X, DestTexture->GetDesc().Extent.Y);
101   Вызывает RendererModule->DrawRectangle(RHICmdList, 0, 0, // Dest X, Y DestTexture->GetDesc().Extent.X, // Dest Width DestTexture->GetDesc().Extent.Y, // Dest Height 0, 0, // Source U, V 1, 1, // Source USize, VSize TargetBufferSize, // Target buffer size FIntPoint(1, 1), // Source texture size VertexShader, EDRF_Default)
111   Вызывает RHICmdList.EndRenderPass()
113   Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::SRVMask, ERHIAccess::CopySrc))
114   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::RTV, ERHIAccess::CopyDest))
```

<a id="sym-463057"></a>

## UE::PixelStreaming::FFreezeFrame::StartFreeze

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 118 · function

```
void UE::PixelStreaming::FFreezeFrame::StartFreeze(UTexture2D * Texture)
```

AST · строки 118–160

```
120 Если (Texture)
122   Вызывает ENQUEUE_RENDER_COMMAND(ReadSurfaceCommand) ([this, Texture](FRHICommandListImmediate& RHICmdList) { // A frame is supplied so immediately read its data and send as a JPEG. FTextureRHIRef TextureRHI = Texture->GetResource() ? Texture->GetResource()->TextureRHI : nullptr; if (!TextureRHI) { UE_LOGF(LogPixelStreaming, Error, "Attempting freeze frame with texture %ls with no texture RHI", *Texture->GetName()); return; } uint32 Width = TextureRHI->GetDesc().Extent.X; uint32 Height = TextureRHI->GetDesc().Extent.Y; FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("PixelStreamingBlankTexture"), Width, Height, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::RenderTargetable) .SetInitialState(ERHIAccess::Present) .DetermineInititialState(); FTextureRHIRef DestTexture = RHICmdList.CreateTexture(TextureDesc); // Copy freeze frame texture to empty texture CopyTexture(RHICmdList, TextureRHI, DestTexture); TArray<FColor> Data; FIntRect Rect(0, 0, Width, Height); // This `ReadSurfaceData` makes a blocking call from CPU -> GPU -> CPU // WHich is how on the very next line we are able to copy the data out and send it. RHICmdList.ReadSurfaceData(DestTexture, Rect, Data, FReadSurfaceDataFlags()); SendFreezeFrame(MoveTemp(Data), Rect); })
154 Иначе
158   Вызывает SetupFreezeFrameCapture()
```

<a id="sym-463058"></a>

## UE::PixelStreaming::FFreezeFrame::StartFreeze::__anon45b3e6220102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 123 · function

```
UE::PixelStreaming::FFreezeFrame::StartFreeze::__anon45b3e6220102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 123–152

```
123 Захват лямбды — [this, Texture]
125 Объявляет — FTextureRHIRef TextureRHI = Texture->GetResource() ? Texture->GetResource()->TextureRHI : nullptr;
126 Если (!TextureRHI)
128   Вызывает UE_LOGF(LogPixelStreaming, Error, "Attempting freeze frame with texture %ls with no texture RHI", *Texture->GetName())
129   Завершает вызов без значения
131 Объявляет — uint32 Width = TextureRHI->GetDesc().Extent.X;
132 Объявляет — uint32 Height = TextureRHI->GetDesc().Extent.Y;
134 Объявляет — FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("PixelStreamingBlankTexture"), Width, Height, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::RenderTargetable) .SetInitialState(ERHIAccess::Present) .DetermineInititialState();
141 Объявляет — FTextureRHIRef DestTexture = RHICmdList.CreateTexture(TextureDesc);
144 Вызывает CopyTexture(RHICmdList, TextureRHI, DestTexture)
146 Объявляет — TArray<FColor> Data;
147 Объявляет — FIntRect Rect(0, 0, Width, Height);
150 Вызывает RHICmdList.ReadSurfaceData(DestTexture, Rect, Data, FReadSurfaceDataFlags())
151 Вызывает SendFreezeFrame(MoveTemp(Data), Rect)
```

<a id="sym-463059"></a>

## UE::PixelStreaming::FFreezeFrame::StopFreeze

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 162 · function

```
void UE::PixelStreaming::FFreezeFrame::StopFreeze()
```

AST · строки 162–179

```
164 Объявляет — TSharedPtr<TThreadSafeMap<FPixelStreamingPlayerId, FPlayerContext>> Players = WeakPlayers.Pin();
166 Если (!Players)
168   Завершает вызов без значения
171 Вызывает Players->Apply([this](FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.DataChannel) { PlayerContext.DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("UnfreezeFrame")->GetID()); } })
178 Вызывает CachedJpegBytes.Empty()
```

<a id="sym-463060"></a>

## UE::PixelStreaming::FFreezeFrame::StopFreeze::__anon45b3e6220202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 171 · function

```
UE::PixelStreaming::FFreezeFrame::StopFreeze::__anon45b3e6220202(FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 171–176

```
171 Захват лямбды — [this]
172 Если (PlayerContext.DataChannel)
174   Вызывает PlayerContext.DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("UnfreezeFrame")->GetID())
```

<a id="sym-463061"></a>

## UE::PixelStreaming::FFreezeFrame::SendCachedFreezeFrameTo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 181 · function

```
void UE::PixelStreaming::FFreezeFrame::SendCachedFreezeFrameTo(FPixelStreamingPlayerId PlayerId) const
```

AST · строки 181–200

```
183 Объявляет — TSharedPtr<TThreadSafeMap<FPixelStreamingPlayerId, FPlayerContext>> Players = WeakPlayers.Pin();
185 Если (!Players)
187   Завершает вызов без значения
190 Если (CachedJpegBytes.Num() > 0)
192   Если (const FPlayerContext* PlayerContext = Players->Find(PlayerId))
194     Если (PlayerContext->DataChannel)
196       Вызывает PlayerContext->DataChannel->SendArbitraryData(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("FreezeFrame")->GetID(), CachedJpegBytes)
```

<a id="sym-463062"></a>

## UE::PixelStreaming::FFreezeFrame::SendFreezeFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 202 · function

```
void UE::PixelStreaming::FFreezeFrame::SendFreezeFrame(TArray<FColor> RawData,const FIntRect & Rect)
```

AST · строки 202–239

```
204 Объявляет — TSharedPtr<TThreadSafeMap<FPixelStreamingPlayerId, FPlayerContext>> Players = WeakPlayers.Pin();
206 Если (!Players)
208   Завершает вызов без значения
211 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::GetModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
212 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::JPEG);
213 Объявляет — bool bSuccess = ImageWrapper->SetRaw(RawData.GetData(), RawData.Num() * sizeof(FColor), Rect.Width(), Rect.Height(), ERGBFormat::BGRA, 8);
214 Если (bSuccess)
217   Объявляет — int32 Quality = Settings::CVarPixelStreamingFreezeFrameQuality.GetValueOnAnyThread();
218   Объявляет — const TArray64<uint8>& JpegBytes = ImageWrapper->GetCompressed(Quality);
219   Вызывает Players->Apply([&JpegBytes, this](FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.DataChannel) { FPixelStreamingInputMessage* Message = FPixelStreamingInputProtocol::FromStreamerProtocol.Find("FreezeFrame"); if(Message != nullptr) { PlayerContext.DataChannel->SendArbitraryData(Message->GetID(), JpegBytes); } else { UE_LOGF(LogPixelStreaming, Error, "Could not find datachannel message with ID FreezeFrame."); } } })
233   Записывает в CachedJpegBytes значение JpegBytes
235 Иначе
237   Вызывает UE_LOGF(LogPixelStreaming, Error, "JPEG image wrapper failed to accept frame data")
```

<a id="sym-463063"></a>

## UE::PixelStreaming::FFreezeFrame::SendFreezeFrame::__anon45b3e6220302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 219 · function

```
UE::PixelStreaming::FFreezeFrame::SendFreezeFrame::__anon45b3e6220302(FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 219–232

```
219 Захват лямбды — [&JpegBytes, this]
220 Если (PlayerContext.DataChannel)
222   Объявляет — FPixelStreamingInputMessage* Message = FPixelStreamingInputProtocol::FromStreamerProtocol.Find("FreezeFrame");
223   Если (Message != nullptr)
225     Вызывает PlayerContext.DataChannel->SendArbitraryData(Message->GetID(), JpegBytes)
227   Иначе
229     Вызывает UE_LOGF(LogPixelStreaming, Error, "Could not find datachannel message with ID FreezeFrame.")
```

<a id="sym-463064"></a>

## UE::PixelStreaming::FFreezeFrame::SetupFreezeFrameCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 241 · function

```
void UE::PixelStreaming::FFreezeFrame::SetupFreezeFrameCapture()
```

AST · строки 241–250

```
244 Вызывает RemoveFreezeFrameBinding()
246 Если (TSharedPtr<FPixelStreamingVideoInput> ConcreteVideoInput = VideoInput.Pin())
248   Записывает в OnFrameCapturedForFreezeFrameHandle значение ConcreteVideoInput->OnFrameCaptured.AddSP(this, &FFreezeFrame::FreezeFrameCapture)
```

<a id="sym-463065"></a>

## UE::PixelStreaming::FFreezeFrame::RemoveFreezeFrameBinding

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 252 · function

```
void UE::PixelStreaming::FFreezeFrame::RemoveFreezeFrameBinding()
```

AST · строки 252–264

```
254 Если (!OnFrameCapturedForFreezeFrameHandle)
256   Завершает вызов без значения
259 Если (TSharedPtr<FPixelStreamingVideoInput> ConcreteVideoInput = VideoInput.Pin())
261   Вызывает ConcreteVideoInput->OnFrameCaptured.Remove(OnFrameCapturedForFreezeFrameHandle.GetValue())
262   Вызывает OnFrameCapturedForFreezeFrameHandle.Reset()
```

<a id="sym-463066"></a>

## UE::PixelStreaming::FFreezeFrame::FreezeFrameCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 266 · function

```
void UE::PixelStreaming::FFreezeFrame::FreezeFrameCapture()
```

AST · строки 266–333

```
268 Объявляет — TSharedPtr<FPixelStreamingVideoInput> Input = VideoInput.Pin();
270 Если (!Input)
272   Завершает вызов без значения
275 Если (Settings::IsCodecVPX())
278   Объявляет — TSharedPtr<IPixelCaptureOutputFrame> OutputFrame = Input->RequestFormat(PixelCaptureBufferFormat::FORMAT_I420);
279   Если (OutputFrame)
282     Вызывает RemoveFreezeFrameBinding()
284     Объявляет — FPixelCaptureOutputFrameI420* I420Frame = StaticCast<FPixelCaptureOutputFrameI420*>(OutputFrame.Get());
285     Объявляет — TSharedPtr<FPixelCaptureBufferI420> I420Buffer = I420Frame->GetI420Buffer();
287     Объявляет — const uint32_t NumBytes = webrtc::CalcBufferSize(webrtc::VideoType::kARGB, I420Frame->GetWidth(), I420Frame->GetHeight());
288     Объявляет — const uint32_t NumPixels = I420Frame->GetWidth() * I420Frame->GetHeight();
289     Объявляет — uint8_t* ARGBBuffer = new uint8_t[NumBytes];
292     Вызывает libyuv::ConvertFromI420( I420Buffer->GetDataY(), I420Buffer->GetStrideY(), I420Buffer->GetDataU(), I420Buffer->GetStrideUV(), I420Buffer->GetDataV(), I420Buffer->GetStrideUV(), ARGBBuffer, 0, I420Buffer->GetWidth(), I420Buffer->GetHeight(), libyuv::FOURCC_ARGB)
301     Объявляет — TArray<FColor> PixelArr((FColor*)ARGBBuffer, NumPixels);
302     Объявляет — FIntRect Rect(0, 0, I420Frame->GetWidth(), I420Frame->GetHeight());
303     Вызывает SendFreezeFrame(MoveTemp(PixelArr), Rect)
306 Иначе
308   Объявляет — TSharedPtr<IPixelCaptureOutputFrame> OutputFrame = Input->RequestFormat(PixelCaptureBufferFormat::FORMAT_RHI);
309   Если (OutputFrame)
312     Вызывает RemoveFreezeFrameBinding()
314     Объявляет — TWeakPtr<FFreezeFrame> WeakSelf = AsShared();
316     Вызывает ENQUEUE_RENDER_COMMAND(ReadSurfaceCommand) ([WeakSelf, OutputFrame](FRHICommandListImmediate& RHICmdList) { if (auto ThisPtr = WeakSelf.Pin()) { FPixelCaptureOutputFrameRHI* RHISourceFrame = StaticCast<FPixelCaptureOutputFrameRHI*>(OutputFrame.Get()); // Read the data out of the back buffer and send as a JPEG. FIntRect Rect(0, 0, RHISourceFrame->GetWidth(), RHISourceFrame->GetHeight()); TArray<FColor> Data; RHICmdList.ReadSurfaceData(RHISourceFrame->GetFrameTexture(), Rect, Data, FReadSurfaceDataFlags()); ThisPtr->SendFreezeFrame(MoveTemp(Data), Rect); } })
```

<a id="sym-463067"></a>

## UE::PixelStreaming::FFreezeFrame::FreezeFrameCapture::__anon45b3e6220402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.cpp, строка 317 · function

```
UE::PixelStreaming::FFreezeFrame::FreezeFrameCapture::__anon45b3e6220402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 317–329

```
317 Захват лямбды — [WeakSelf, OutputFrame]
318 Если (auto ThisPtr = WeakSelf.Pin())
320   Объявляет — FPixelCaptureOutputFrameRHI* RHISourceFrame = StaticCast<FPixelCaptureOutputFrameRHI*>(OutputFrame.Get());
323   Объявляет — FIntRect Rect(0, 0, RHISourceFrame->GetWidth(), RHISourceFrame->GetHeight());
324   Объявляет — TArray<FColor> Data;
326   Вызывает RHICmdList.ReadSurfaceData(RHISourceFrame->GetFrameTexture(), Rect, Data, FReadSurfaceDataFlags())
327   Вызывает ThisPtr->SendFreezeFrame(MoveTemp(Data), Rect)
```

<a id="sym-463068"></a>

## UE::PixelStreaming::FFreezeFrame::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 30 · prototype

```
TSharedPtr<FFreezeFrame> UE::PixelStreaming::FFreezeFrame::Create(TWeakPtr<TThreadSafeMap<FPixelStreamingPlayerId,FPlayerContext>> InPlayers)
```

[Разбор связанной реализации](symbols-0464.md#sym-463052)

<a id="sym-463069"></a>

## UE::PixelStreaming::FFreezeFrame::~FFreezeFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 31 · prototype

```
UE::PixelStreaming::FFreezeFrame::~FFreezeFrame()
```

[Разбор связанной реализации](symbols-0464.md#sym-463053)

<a id="sym-463070"></a>

## UE::PixelStreaming::FFreezeFrame::SetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 32 · prototype

```
void UE::PixelStreaming::FFreezeFrame::SetVideoInput(TWeakPtr<FPixelStreamingVideoInput> VideoInput)
```

[Разбор связанной реализации](symbols-0464.md#sym-463054)

<a id="sym-463071"></a>

## UE::PixelStreaming::FFreezeFrame::SetPlayers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 33 · prototype

```
void UE::PixelStreaming::FFreezeFrame::SetPlayers(TWeakPtr<TThreadSafeMap<FPixelStreamingPlayerId,FPlayerContext>> InPlayers)
```

[Разбор связанной реализации](symbols-0464.md#sym-463055)

<a id="sym-463072"></a>

## UE::PixelStreaming::FFreezeFrame::StartFreeze

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 39 · prototype

```
void UE::PixelStreaming::FFreezeFrame::StartFreeze(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0464.md#sym-463057)

Комментарий исходника

```
@brief Start the freeze frame process, either mode 1 or 2 depending on if a texture is passed.
@param Texture - The still image to send as a freeze frame, pass nullptr to use send the backbuffer instead.
```

<a id="sym-463073"></a>

## UE::PixelStreaming::FFreezeFrame::StopFreeze

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 40 · prototype

```
void UE::PixelStreaming::FFreezeFrame::StopFreeze()
```

[Разбор связанной реализации](symbols-0464.md#sym-463059)

<a id="sym-463074"></a>

## UE::PixelStreaming::FFreezeFrame::SendCachedFreezeFrameTo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 41 · prototype

```
void UE::PixelStreaming::FFreezeFrame::SendCachedFreezeFrameTo(FPixelStreamingPlayerId PlayerId) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463061)

<a id="sym-463075"></a>

## UE::PixelStreaming::FFreezeFrame::FFreezeFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 44 · prototype

```
UE::PixelStreaming::FFreezeFrame::FFreezeFrame()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463076"></a>

## UE::PixelStreaming::FFreezeFrame::SendFreezeFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 47 · prototype

```
void UE::PixelStreaming::FFreezeFrame::SendFreezeFrame(TArray<FColor> RawData,const FIntRect & Rect)
```

[Разбор связанной реализации](symbols-0464.md#sym-463062)

<a id="sym-463077"></a>

## UE::PixelStreaming::FFreezeFrame::SetupFreezeFrameCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 48 · prototype

```
void UE::PixelStreaming::FFreezeFrame::SetupFreezeFrameCapture()
```

[Разбор связанной реализации](symbols-0464.md#sym-463064)

<a id="sym-463078"></a>

## UE::PixelStreaming::FFreezeFrame::RemoveFreezeFrameBinding

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 49 · prototype

```
void UE::PixelStreaming::FFreezeFrame::RemoveFreezeFrameBinding()
```

[Разбор связанной реализации](symbols-0464.md#sym-463065)

<a id="sym-463079"></a>

## UE::PixelStreaming::FFreezeFrame::FreezeFrameCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/FreezeFrame.h, строка 50 · prototype

```
void UE::PixelStreaming::FFreezeFrame::FreezeFrameCapture()
```

[Разбор связанной реализации](symbols-0464.md#sym-463066)

<a id="sym-463080"></a>

## UPixelStreamingAudioComponent::UPixelStreamingAudioComponent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 13 · function

```
UPixelStreamingAudioComponent::UPixelStreamingAudioComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–25

```
14 Инициализирует — : Super(ObjectInitializer) , PlayerToHear(FPixelStreamingPlayerId()) , bAutoFindPeer(true) , AudioSink(nullptr) , SoundGenerator(MakeShared<FWebRTCSoundGenerator, ESPMode::ThreadSafe>())
20 Записывает в PreferredBufferLength значение 512u
21 Записывает в NumChannels значение 2
22 Записывает в PrimaryComponentTick.bCanEverTick значение true
23 Вызывает SetComponentTickEnabled(true)
24 Записывает в bAutoActivate значение true
```

<a id="sym-463081"></a>

## UPixelStreamingAudioComponent::CreateSoundGenerator

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 27 · function

```
ISoundGeneratorPtr UPixelStreamingAudioComponent::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

AST · строки 27–32

```
29 Вызывает SoundGenerator->SetParameters(InParams)
30 Вызывает Initialize(InParams.SampleRate)
31 Возвращает SoundGenerator
```

<a id="sym-463082"></a>

## UPixelStreamingAudioComponent::OnBeginGenerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 34 · function

```
void UPixelStreamingAudioComponent::OnBeginGenerate()
```

Выполняет присваивание SoundGenerator->bGeneratingAudio из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в SoundGenerator->bGeneratingAudio значение true
```

<a id="sym-463083"></a>

## UPixelStreamingAudioComponent::OnEndGenerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 39 · function

```
void UPixelStreamingAudioComponent::OnEndGenerate()
```

Выполняет присваивание SoundGenerator->bGeneratingAudio из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в SoundGenerator->bGeneratingAudio значение false
```

<a id="sym-463084"></a>

## UPixelStreamingAudioComponent::BeginDestroy

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 44 · function

```
void UPixelStreamingAudioComponent::BeginDestroy()
```

AST · строки 44–48

```
46 Вызывает Super::BeginDestroy()
47 Вызывает Reset()
```

<a id="sym-463085"></a>

## UPixelStreamingAudioComponent::ListenTo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 50 · function

```
bool UPixelStreamingAudioComponent::ListenTo(FString PlayerToListenTo)
```

AST · строки 50–58

```
52 Объявляет — IPixelStreamingModule& PixelStreamingModule = IPixelStreamingModule::Get();
53 Если (!PixelStreamingModule.IsReady())
55   Возвращает false
57 Возвращает StreamerListenTo(PixelStreamingModule.GetDefaultStreamerID(), PlayerToListenTo)
```

<a id="sym-463086"></a>

## UPixelStreamingAudioComponent::StreamerListenTo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 60 · function

```
bool UPixelStreamingAudioComponent::StreamerListenTo(FString StreamerId,FString PlayerToListenTo)
```

AST · строки 60–109

```
62 Если (!IPixelStreamingModule::IsAvailable())
64   Вызывает UE_LOGF(LogPixelStreaming, Verbose, "Pixel Streaming audio component could not listen to anything because Pixel Streaming module is not loaded. This is expected on dedicated servers.")
65   Возвращает false
68 Объявляет — IPixelStreamingModule& PixelStreamingModule = IPixelStreamingModule::Get();
69 Если (!PixelStreamingModule.IsReady())
71   Возвращает false
74 Записывает в PlayerToHear значение PlayerToListenTo
76 Если (StreamerId == FString())
78   Объявляет — TArray<FString> StreamerIds = PixelStreamingModule.GetStreamerIds();
79   Если (StreamerIds.Num() > 0)
81     Записывает в StreamerToHear значение StreamerIds[0]
83   Иначе
85     Записывает в StreamerToHear значение PixelStreamingModule.GetDefaultStreamerID()
88 Иначе
90   Записывает в StreamerToHear значение StreamerId
93 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = PixelStreamingModule.FindStreamer(StreamerToHear);
94 Если (!Streamer)
96   Возвращает false
98 Объявляет — IPixelStreamingAudioSink* CandidateSink = WillListenToAnyPlayer() ? Streamer->GetUnlistenedAudioSink() : Streamer->GetPeerAudioSink(FPixelStreamingPlayerId(PlayerToHear));
100 Если (CandidateSink == nullptr)
102   Возвращает false
105 Записывает в AudioSink значение CandidateSink
106 Вызывает AudioSink->AddAudioConsumer(this)
108 Возвращает true
```

<a id="sym-463087"></a>

## UPixelStreamingAudioComponent::Reset

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 111 · function

```
void UPixelStreamingAudioComponent::Reset()
```

AST · строки 111–127

```
113 Записывает в PlayerToHear значение FString()
114 Записывает в StreamerToHear значение FString()
116 Если (AudioSink)
118   Вызывает AudioSink->RemoveAudioConsumer(this)
120 Записывает в AudioSink значение nullptr
122 Если (SoundGenerator)
124   Записывает в SoundGenerator->bShouldGenerateAudio значение false
125   Вызывает SoundGenerator->EmptyBuffers()
```

<a id="sym-463088"></a>

## UPixelStreamingAudioComponent::IsListeningToPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 129 · function

```
bool UPixelStreamingAudioComponent::IsListeningToPlayer()
```

AST · строки 129–132

```
131 Возвращает SoundGenerator->bShouldGenerateAudio
```

<a id="sym-463089"></a>

## UPixelStreamingAudioComponent::WillListenToAnyPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 134 · function

```
bool UPixelStreamingAudioComponent::WillListenToAnyPlayer()
```

AST · строки 134–137

```
136 Возвращает PlayerToHear == FString()
```

<a id="sym-463090"></a>

## UPixelStreamingAudioComponent::ConsumeRawPCM

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 139 · function

```
void UPixelStreamingAudioComponent::ConsumeRawPCM(const int16_t * AudioData,int InSampleRate,size_t NChannels,size_t NFrames)
```

AST · строки 139–158

```
142 Если (SoundGenerator->GetSampleRate() == 0 || GetAudioComponent() == nullptr)
144   Завершает вызов без значения
148 Если (InSampleRate != SoundGenerator->GetSampleRate())
150   Вызывает GetAudioComponent()->SetPitchMultiplier((float)InSampleRate / SoundGenerator->GetSampleRate())
152 Иначе
152   Если (GetAudioComponent()->PitchMultiplier != 1.0f)
154     Вызывает GetAudioComponent()->SetPitchMultiplier(1.0f)
157 Вызывает SoundGenerator->AddAudio(AudioData, InSampleRate, NChannels, NFrames)
```

<a id="sym-463091"></a>

## UPixelStreamingAudioComponent::OnConsumerAdded

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 160 · function

```
void UPixelStreamingAudioComponent::OnConsumerAdded()
```

AST · строки 160–164

```
162 Записывает в SoundGenerator->bShouldGenerateAudio значение true
163 Вызывает Start()
```

<a id="sym-463092"></a>

## UPixelStreamingAudioComponent::OnConsumerRemoved

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 166 · function

```
void UPixelStreamingAudioComponent::OnConsumerRemoved()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает Reset()
```

<a id="sym-463093"></a>

## UPixelStreamingAudioComponent::TickComponent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 171 · function

```
void UPixelStreamingAudioComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 171–198

```
174 Объявляет — bool bPixelStreamingLoaded = IPixelStreamingModule::IsAvailable();
177 Если (IsRunningCommandlet())
179   Завершает вызов без значения
183 Если (!bAutoFindPeer)
185   Завершает вызов без значения
189 Если (IsListeningToPlayer())
191   Завершает вызов без значения
194 Если (StreamerListenTo(StreamerToHear, PlayerToHear))
196   Вызывает UE_LOGF(LogPixelStreaming, Log, "PixelStreaming audio component found a WebRTC peer to listen to.")
```

<a id="sym-463094"></a>

## FWebRTCSoundGenerator::FWebRTCSoundGenerator

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 204 · function

```
FWebRTCSoundGenerator::FWebRTCSoundGenerator()
```

AST · строки 204–209

```
205 Инициализирует — : Params() , Buffer() , CriticalSection()
208 Пустое тело функции.
```

<a id="sym-463095"></a>

## FWebRTCSoundGenerator::SetParameters

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 211 · function

```
void FWebRTCSoundGenerator::SetParameters(const FSoundGeneratorInitParams & InitParams)
```

Выполняет присваивание Params из InitParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в Params значение InitParams
```

<a id="sym-463096"></a>

## FWebRTCSoundGenerator::GetDesiredNumSamplesToRenderPerCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 216 · function

```
int32 FWebRTCSoundGenerator::GetDesiredNumSamplesToRenderPerCallback() const
```

AST · строки 216–219

```
218 Возвращает Params.NumFramesPerCallback * Params.NumChannels
```

<a id="sym-463097"></a>

## FWebRTCSoundGenerator::EmptyBuffers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 221 · function

```
void FWebRTCSoundGenerator::EmptyBuffers()
```

AST · строки 221–225

```
223 Объявляет — FScopeLock Lock(&CriticalSection);
224 Вызывает Buffer.Empty()
```

<a id="sym-463098"></a>

## FWebRTCSoundGenerator::AddAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 227 · function

```
void FWebRTCSoundGenerator::AddAudio(const int16_t * AudioData,int InSampleRate,size_t NChannels,size_t NFrames)
```

AST · строки 227–240

```
229 Если (!bGeneratingAudio)
231   Завершает вызов без значения
234 Объявляет — int NSamples = NFrames * NChannels;
237 Объявляет — FScopeLock Lock(&CriticalSection);
239 Вызывает Buffer.Append(AudioData, NSamples)
```

<a id="sym-463099"></a>

## FWebRTCSoundGenerator::OnGenerateAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioComponent.cpp, строка 243 · function

```
int32 FWebRTCSoundGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 243–273

```
246 Если (!bShouldGenerateAudio || Buffer.Num() == 0)
248   Вызывает FMemory::Memzero(OutAudio, NumSamples * sizeof(float))
249   Возвращает NumSamples
252 Объявляет — int32 NumSamplesToCopy = NumSamples;
256 Объявляет — FScopeLock Lock(&CriticalSection);
258 Записывает в NumSamplesToCopy значение FGenericPlatformMath::Min(NumSamples, Buffer.Num())
261 Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(Buffer.GetData(), NumSamplesToCopy), MakeArrayView(OutAudio, NumSamplesToCopy))
264 Вызывает Buffer.RemoveAt(0, NumSamplesToCopy, EAllowShrinking::No)
267 Если (NumSamplesToCopy < NumSamples)
269   Вызывает FMemory::Memzero(&OutAudio[NumSamplesToCopy], (NumSamples - NumSamplesToCopy) * sizeof(float))
272 Возвращает NumSamplesToCopy
```

<a id="sym-463100"></a>

## UE::PixelStreaming::FAudioDeviceModule::FAudioDeviceModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 29 · function

```
UE::PixelStreaming::FAudioDeviceModule::FAudioDeviceModule()
```

AST · строки 29–32

```
30 Инициализирует — : FAudioDeviceModule(nullptr)
31 Пустое тело функции.
```

<a id="sym-463101"></a>

## UE::PixelStreaming::FAudioDeviceModule::FAudioDeviceModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 34 · function

```
UE::PixelStreaming::FAudioDeviceModule::FAudioDeviceModule(TSharedPtr<UE::PixelStreaming::FAudioInputMixer> InMixer)
```

AST · строки 34–45

```
35 Инициализирует — : bInitialized(false) , Capturer(MakeShared<UE::PixelStreaming::FAudioSubmixCapturer, ESPMode::ThreadSafe>()) , Requester(MakeUnique<UE::PixelStreaming::FAudioPlayoutRequester>()) , InputMixer(InMixer)
40 Если (InputMixer.IsValid())
42   Объявляет — TSharedPtr<UE::PixelStreaming::FAudioInput> SubmixInput = InputMixer->CreateInput();
43   Вызывает Capturer->SetAudioInputMixerPatch(SubmixInput)
```

<a id="sym-463102"></a>

## UE::PixelStreaming::FAudioDeviceModule::ActiveAudioLayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 47 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::ActiveAudioLayer(AudioLayer * audioLayer) const
```

AST · строки 47–51

```
49 Записывает в *audioLayer значение AudioDeviceModule::kDummyAudio
50 Возвращает 0
```

<a id="sym-463103"></a>

## UE::PixelStreaming::FAudioDeviceModule::RegisterAudioCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 53 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::RegisterAudioCallback(webrtc::AudioTransport * audioCallback)
```

AST · строки 53–63

```
55 Вызывает Requester->RegisterAudioCallback(audioCallback)
56 Вызывает Capturer->RegisterAudioCallback(audioCallback)
58 Если (InputMixer.IsValid())
60   Вызывает InputMixer->RegisterAudioCallback(audioCallback)
62 Возвращает 0
```

<a id="sym-463104"></a>

## UE::PixelStreaming::FAudioDeviceModule::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 65 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::Init()
```

AST · строки 65–72

```
67 Вызывает InitRecording()
69 Вызывает UE_LOGF(LogPixelStreaming, Verbose, "Init PixelStreamingAudioDeviceModule")
70 Записывает в bInitialized значение true
71 Возвращает 0
```

<a id="sym-463105"></a>

## UE::PixelStreaming::FAudioDeviceModule::Terminate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 74 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::Terminate()
```

AST · строки 74–87

```
76 Если (!bInitialized)
78   Возвращает 0
81 Вызывает Requester->Uninitialise()
82 Вызывает Capturer->Uninitialise()
84 Вызывает UE_LOGF(LogPixelStreaming, Verbose, "Terminate")
86 Возвращает 0
```

<a id="sym-463106"></a>

## UE::PixelStreaming::FAudioDeviceModule::Initialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 89 · function

```
bool UE::PixelStreaming::FAudioDeviceModule::Initialized() const
```

AST · строки 89–92

```
91 Возвращает bInitialized
```

<a id="sym-463107"></a>

## UE::PixelStreaming::FAudioDeviceModule::PlayoutDevices

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 94 · function

```
int16 UE::PixelStreaming::FAudioDeviceModule::PlayoutDevices()
```

AST · строки 94–98

```
96 Вызывает CHECKinitialized_()
97 Возвращает -1
```

<a id="sym-463108"></a>

## UE::PixelStreaming::FAudioDeviceModule::RecordingDevices

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 100 · function

```
int16 UE::PixelStreaming::FAudioDeviceModule::RecordingDevices()
```

AST · строки 100–104

```
102 Вызывает CHECKinitialized_()
103 Возвращает -1
```

<a id="sym-463109"></a>

## UE::PixelStreaming::FAudioDeviceModule::PlayoutDeviceName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 106 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::PlayoutDeviceName(uint16 index,char name[webrtc::kAdmMaxDeviceNameSize],char guid[webrtc::kAdmMaxGuidSize])
```

AST · строки 106–110

```
108 Вызывает CHECKinitialized_()
109 Возвращает -1
```

<a id="sym-463110"></a>

## UE::PixelStreaming::FAudioDeviceModule::RecordingDeviceName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 112 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::RecordingDeviceName(uint16 index,char name[webrtc::kAdmMaxDeviceNameSize],char guid[webrtc::kAdmMaxGuidSize])
```

AST · строки 112–116

```
114 Вызывает CHECKinitialized_()
115 Возвращает -1
```

<a id="sym-463111"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetPlayoutDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 118 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetPlayoutDevice(uint16 index)
```

AST · строки 118–122

```
120 Вызывает CHECKinitialized_()
121 Возвращает 0
```

<a id="sym-463112"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetPlayoutDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 124 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetPlayoutDevice(WindowsDeviceType device)
```

AST · строки 124–128

```
126 Вызывает CHECKinitialized_()
127 Возвращает 0
```

<a id="sym-463113"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetRecordingDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 130 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetRecordingDevice(uint16 index)
```

AST · строки 130–134

```
132 Вызывает CHECKinitialized_()
133 Возвращает 0
```

<a id="sym-463114"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetRecordingDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 136 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetRecordingDevice(WindowsDeviceType device)
```

AST · строки 136–140

```
138 Вызывает CHECKinitialized_()
139 Возвращает 0
```

<a id="sym-463115"></a>

## UE::PixelStreaming::FAudioDeviceModule::PlayoutIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 142 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::PlayoutIsAvailable(bool * available)
```

AST · строки 142–147

```
144 Вызывает CHECKinitialized_()
145 Записывает в *available значение !UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCDisableReceiveAudio.GetValueOnAnyThread()
146 Возвращает 0
```

<a id="sym-463116"></a>

## UE::PixelStreaming::FAudioDeviceModule::InitPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 149 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::InitPlayout()
```

AST · строки 149–161

```
151 Вызывает CHECKinitialized_()
152 Объявляет — bool bIsPlayoutAvailable = false;
153 Вызывает PlayoutIsAvailable(&bIsPlayoutAvailable)
154 Если (!bIsPlayoutAvailable)
156   Возвращает -1
159 Вызывает Requester->InitPlayout()
160 Возвращает 0
```

<a id="sym-463117"></a>

## UE::PixelStreaming::FAudioDeviceModule::PlayoutIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 163 · function

```
bool UE::PixelStreaming::FAudioDeviceModule::PlayoutIsInitialized() const
```

AST · строки 163–167

```
165 Вызывает CHECKinitialized__BOOL()
166 Возвращает Requester->PlayoutIsInitialized()
```

<a id="sym-463118"></a>

## UE::PixelStreaming::FAudioDeviceModule::StartPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 169 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::StartPlayout()
```

AST · строки 169–180

```
171 Вызывает CHECKinitialized_()
173 Если (!Requester->PlayoutIsInitialized())
175   Возвращает -1
178 Вызывает Requester->StartPlayout()
179 Возвращает 0
```

<a id="sym-463119"></a>

## UE::PixelStreaming::FAudioDeviceModule::StopPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 182 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::StopPlayout()
```

AST · строки 182–192

```
184 Вызывает CHECKinitialized_()
185 Если (!Requester->PlayoutIsInitialized())
187   Возвращает -1
190 Вызывает Requester->StopPlayout()
191 Возвращает 0
```

<a id="sym-463120"></a>

## UE::PixelStreaming::FAudioDeviceModule::Playing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 194 · function

```
bool UE::PixelStreaming::FAudioDeviceModule::Playing() const
```

AST · строки 194–198

```
196 Вызывает CHECKinitialized__BOOL()
197 Возвращает Requester->Playing()
```

<a id="sym-463121"></a>

## UE::PixelStreaming::FAudioDeviceModule::RecordingIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 200 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::RecordingIsAvailable(bool * available)
```

AST · строки 200–205

```
202 Вызывает CHECKinitialized_()
203 Записывает в *available значение !UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCDisableTransmitAudio.GetValueOnAnyThread()
204 Возвращает 0
```

<a id="sym-463122"></a>

## UE::PixelStreaming::FAudioDeviceModule::InitRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 207 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::InitRecording()
```

AST · строки 207–224

```
209 Вызывает CHECKinitialized_()
211 Объявляет — bool bIsRecordingAvailable = false;
212 Вызывает RecordingIsAvailable(&bIsRecordingAvailable)
213 Если (!bIsRecordingAvailable)
215   Возвращает -1
218 Если (!Capturer->IsInitialised())
220   Вызывает Capturer->Init()
223 Возвращает 0
```

<a id="sym-463123"></a>

## UE::PixelStreaming::FAudioDeviceModule::RecordingIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 226 · function

```
bool UE::PixelStreaming::FAudioDeviceModule::RecordingIsInitialized() const
```

AST · строки 226–230

```
228 Вызывает CHECKinitialized__BOOL()
229 Возвращает Capturer->IsInitialised()
```

<a id="sym-463124"></a>

## UE::PixelStreaming::FAudioDeviceModule::StartRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 232 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::StartRecording()
```

AST · строки 232–244

```
234 Вызывает CHECKinitialized_()
235 Если (!Capturer->IsCapturing())
237   Вызывает Capturer->StartCapturing()
239 Если (InputMixer.IsValid())
241   Вызывает InputMixer->StartMixing()
243 Возвращает 0
```

<a id="sym-463125"></a>

## UE::PixelStreaming::FAudioDeviceModule::StopRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 246 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::StopRecording()
```

AST · строки 246–258

```
248 Вызывает CHECKinitialized_()
249 Если (Capturer->IsCapturing())
251   Вызывает Capturer->EndCapturing()
253 Если (InputMixer.IsValid())
255   Вызывает InputMixer->StopMixing()
257 Возвращает 0
```

<a id="sym-463126"></a>

## UE::PixelStreaming::FAudioDeviceModule::Recording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 260 · function

```
bool UE::PixelStreaming::FAudioDeviceModule::Recording() const
```

AST · строки 260–264

```
262 Вызывает CHECKinitialized__BOOL()
263 Возвращает Capturer->IsCapturing()
```

<a id="sym-463127"></a>

## UE::PixelStreaming::FAudioDeviceModule::InitSpeaker

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 266 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::InitSpeaker()
```

AST · строки 266–270

```
268 Вызывает CHECKinitialized_()
269 Возвращает -1
```

<a id="sym-463128"></a>

## UE::PixelStreaming::FAudioDeviceModule::SpeakerIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 272 · function

```
bool UE::PixelStreaming::FAudioDeviceModule::SpeakerIsInitialized() const
```

AST · строки 272–276

```
274 Вызывает CHECKinitialized__BOOL()
275 Возвращает false
```

<a id="sym-463129"></a>

## UE::PixelStreaming::FAudioDeviceModule::InitMicrophone

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 278 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::InitMicrophone()
```

AST · строки 278–282

```
280 Вызывает CHECKinitialized_()
281 Возвращает 0
```

<a id="sym-463130"></a>

## UE::PixelStreaming::FAudioDeviceModule::MicrophoneIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 284 · function

```
bool UE::PixelStreaming::FAudioDeviceModule::MicrophoneIsInitialized() const
```

AST · строки 284–288

```
286 Вызывает CHECKinitialized__BOOL()
287 Возвращает true
```

<a id="sym-463131"></a>

## UE::PixelStreaming::FAudioDeviceModule::SpeakerVolumeIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 290 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SpeakerVolumeIsAvailable(bool * available)
```

AST · строки 290–293

```
292 Возвращает -1
```

<a id="sym-463132"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetSpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 294 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetSpeakerVolume(uint32 volume)
```

AST · строки 294–297

```
296 Возвращает -1
```

<a id="sym-463133"></a>

## UE::PixelStreaming::FAudioDeviceModule::SpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 298 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SpeakerVolume(uint32 * volume) const
```

AST · строки 298–301

```
300 Возвращает -1
```

<a id="sym-463134"></a>

## UE::PixelStreaming::FAudioDeviceModule::MaxSpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 302 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::MaxSpeakerVolume(uint32 * maxVolume) const
```

AST · строки 302–305

```
304 Возвращает -1
```

<a id="sym-463135"></a>

## UE::PixelStreaming::FAudioDeviceModule::MinSpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 306 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::MinSpeakerVolume(uint32 * minVolume) const
```

AST · строки 306–309

```
308 Возвращает -1
```

<a id="sym-463136"></a>

## UE::PixelStreaming::FAudioDeviceModule::MicrophoneVolumeIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 311 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::MicrophoneVolumeIsAvailable(bool * available)
```

AST · строки 311–314

```
313 Возвращает 0
```

<a id="sym-463137"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetMicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 315 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetMicrophoneVolume(uint32 volume)
```

AST · строки 315–318

```
317 Возвращает 0
```

<a id="sym-463138"></a>

## UE::PixelStreaming::FAudioDeviceModule::MicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 319 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::MicrophoneVolume(uint32 * volume) const
```

AST · строки 319–322

```
321 Возвращает 0
```

<a id="sym-463139"></a>

## UE::PixelStreaming::FAudioDeviceModule::MaxMicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 323 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::MaxMicrophoneVolume(uint32 * maxVolume) const
```

AST · строки 323–327

```
325 Записывает в *maxVolume значение UE::PixelStreaming::FAudioSubmixCapturer::MaxVolumeLevel
326 Возвращает 0
```

<a id="sym-463140"></a>

## UE::PixelStreaming::FAudioDeviceModule::MinMicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 328 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::MinMicrophoneVolume(uint32 * minVolume) const
```

AST · строки 328–331

```
330 Возвращает 0
```

<a id="sym-463141"></a>

## UE::PixelStreaming::FAudioDeviceModule::SpeakerMuteIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 333 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SpeakerMuteIsAvailable(bool * available)
```

AST · строки 333–336

```
335 Возвращает -1
```

<a id="sym-463142"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetSpeakerMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 337 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetSpeakerMute(bool enable)
```

AST · строки 337–340

```
339 Возвращает -1
```

<a id="sym-463143"></a>

## UE::PixelStreaming::FAudioDeviceModule::SpeakerMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 341 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SpeakerMute(bool * enabled) const
```

AST · строки 341–344

```
343 Возвращает -1
```

<a id="sym-463144"></a>

## UE::PixelStreaming::FAudioDeviceModule::MicrophoneMuteIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 346 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::MicrophoneMuteIsAvailable(bool * available)
```

AST · строки 346–350

```
348 Записывает в *available значение false
349 Возвращает -1
```

<a id="sym-463145"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetMicrophoneMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 351 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetMicrophoneMute(bool enable)
```

AST · строки 351–354

```
353 Возвращает -1
```

<a id="sym-463146"></a>

## UE::PixelStreaming::FAudioDeviceModule::MicrophoneMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 355 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::MicrophoneMute(bool * enabled) const
```

AST · строки 355–358

```
357 Возвращает -1
```

<a id="sym-463147"></a>

## UE::PixelStreaming::FAudioDeviceModule::StereoPlayoutIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 360 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::StereoPlayoutIsAvailable(bool * available) const
```

AST · строки 360–365

```
362 Вызывает CHECKinitialized_()
363 Записывает в *available значение true
364 Возвращает 0
```

<a id="sym-463148"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetStereoPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 367 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetStereoPlayout(bool enable)
```

AST · строки 367–373

```
369 Вызывает CHECKinitialized_()
370 Объявляет — FString AudioChannelStr = enable ? TEXT("stereo") : TEXT("mono");
371 Вызывает UE_LOGF(LogPixelStreaming, Log, "WebRTC has requested audio playout in UE be: %ls", *AudioChannelStr)
372 Возвращает 0
```

<a id="sym-463149"></a>

## UE::PixelStreaming::FAudioDeviceModule::StereoPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 375 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::StereoPlayout(bool * enabled) const
```

AST · строки 375–380

```
377 Вызывает CHECKinitialized_()
378 Записывает в *enabled значение true
379 Возвращает 0
```

<a id="sym-463150"></a>

## UE::PixelStreaming::FAudioDeviceModule::StereoRecordingIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 382 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::StereoRecordingIsAvailable(bool * available) const
```

AST · строки 382–387

```
384 Вызывает CHECKinitialized_()
385 Записывает в *available значение true
386 Возвращает 0
```

<a id="sym-463151"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetStereoRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 389 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetStereoRecording(bool enable)
```

AST · строки 389–393

```
391 Вызывает CHECKinitialized_()
392 Возвращает 0
```

<a id="sym-463152"></a>

## UE::PixelStreaming::FAudioDeviceModule::StereoRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 395 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::StereoRecording(bool * enabled) const
```

AST · строки 395–400

```
397 Вызывает CHECKinitialized_()
398 Записывает в *enabled значение true
399 Возвращает 0
```

<a id="sym-463153"></a>

## UE::PixelStreaming::FAudioDeviceModule::PlayoutDelay

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 402 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::PlayoutDelay(uint16 * delayMS) const
```

AST · строки 402–406

```
404 Записывает в *delayMS значение 0
405 Возвращает 0
```

<a id="sym-463154"></a>

## UE::PixelStreaming::FAudioDeviceModule::BuiltInAECIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 408 · function

```
bool UE::PixelStreaming::FAudioDeviceModule::BuiltInAECIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 408–411

```
410 Возвращает false
```

<a id="sym-463155"></a>

## UE::PixelStreaming::FAudioDeviceModule::BuiltInAGCIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 412 · function

```
bool UE::PixelStreaming::FAudioDeviceModule::BuiltInAGCIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 412–415

```
414 Возвращает false
```

<a id="sym-463156"></a>

## UE::PixelStreaming::FAudioDeviceModule::BuiltInNSIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 416 · function

```
bool UE::PixelStreaming::FAudioDeviceModule::BuiltInNSIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 416–419

```
418 Возвращает false
```

<a id="sym-463157"></a>

## UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInAEC

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 421 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInAEC(bool enable)
```

AST · строки 421–424

```
423 Возвращает -1
```

<a id="sym-463158"></a>

## UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInAGC

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 425 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInAGC(bool enable)
```

AST · строки 425–428

```
427 Возвращает -1
```

<a id="sym-463159"></a>

## UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInNS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.cpp, строка 429 · function

```
int32 UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInNS(bool enable)
```

AST · строки 429–432

```
431 Возвращает -1
```

<a id="sym-463160"></a>

## UE::PixelStreaming::FAudioDeviceModule::FAudioDeviceModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 21 · prototype

```
UE::PixelStreaming::FAudioDeviceModule::FAudioDeviceModule()
```

[Разбор связанной реализации](symbols-0464.md#sym-463100)

Комментарий исходника

```
Use this constructor if the only audio source we want is the UE submix
```

<a id="sym-463161"></a>

## UE::PixelStreaming::FAudioDeviceModule::FAudioDeviceModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 24 · prototype

```
UE::PixelStreaming::FAudioDeviceModule::FAudioDeviceModule(TSharedPtr<UE::PixelStreaming::FAudioInputMixer> InMixer)
```

[Разбор связанной реализации](symbols-0464.md#sym-463101)

Комментарий исходника

```
Use this constructor if we want to mix the submix with our audio sources.
```

<a id="sym-463162"></a>

## UE::PixelStreaming::FAudioDeviceModule::~FAudioDeviceModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 25 · prototype

```
UE::PixelStreaming::FAudioDeviceModule::~FAudioDeviceModule()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463163"></a>

## UE::PixelStreaming::FAudioDeviceModule::ActiveAudioLayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 37 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::ActiveAudioLayer(AudioLayer * audioLayer) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463102)

Комментарий исходника

```

webrtc::AudioDeviceModule interface
```

<a id="sym-463164"></a>

## UE::PixelStreaming::FAudioDeviceModule::RegisterAudioCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 38 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::RegisterAudioCallback(webrtc::AudioTransport * audioCallback)
```

[Разбор связанной реализации](symbols-0464.md#sym-463103)

<a id="sym-463165"></a>

## UE::PixelStreaming::FAudioDeviceModule::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 41 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::Init()
```

[Разбор связанной реализации](symbols-0464.md#sym-463104)

Комментарий исходника

```
Main initialization and termination
```

<a id="sym-463166"></a>

## UE::PixelStreaming::FAudioDeviceModule::Terminate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 42 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::Terminate()
```

[Разбор связанной реализации](symbols-0464.md#sym-463105)

<a id="sym-463167"></a>

## UE::PixelStreaming::FAudioDeviceModule::Initialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 43 · prototype

```
bool UE::PixelStreaming::FAudioDeviceModule::Initialized() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463106)

<a id="sym-463168"></a>

## UE::PixelStreaming::FAudioDeviceModule::PlayoutDevices

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 46 · prototype

```
int16 UE::PixelStreaming::FAudioDeviceModule::PlayoutDevices()
```

[Разбор связанной реализации](symbols-0464.md#sym-463107)

Комментарий исходника

```
Device enumeration
```

<a id="sym-463169"></a>

## UE::PixelStreaming::FAudioDeviceModule::RecordingDevices

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 47 · prototype

```
int16 UE::PixelStreaming::FAudioDeviceModule::RecordingDevices()
```

[Разбор связанной реализации](symbols-0464.md#sym-463108)

<a id="sym-463170"></a>

## UE::PixelStreaming::FAudioDeviceModule::PlayoutDeviceName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 48 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::PlayoutDeviceName(uint16 index,char name[webrtc::kAdmMaxDeviceNameSize],char guid[webrtc::kAdmMaxGuidSize])
```

[Разбор связанной реализации](symbols-0464.md#sym-463109)

<a id="sym-463171"></a>

## UE::PixelStreaming::FAudioDeviceModule::RecordingDeviceName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 49 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::RecordingDeviceName(uint16 index,char name[webrtc::kAdmMaxDeviceNameSize],char guid[webrtc::kAdmMaxGuidSize])
```

[Разбор связанной реализации](symbols-0464.md#sym-463110)

<a id="sym-463172"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetPlayoutDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 52 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetPlayoutDevice(uint16 index)
```

[Разбор связанной реализации](symbols-0464.md#sym-463111)

Комментарий исходника

```
Device selection
```

<a id="sym-463173"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetPlayoutDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 53 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetPlayoutDevice(WindowsDeviceType device)
```

[Разбор связанной реализации](symbols-0464.md#sym-463112)

<a id="sym-463174"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetRecordingDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 54 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetRecordingDevice(uint16 index)
```

[Разбор связанной реализации](symbols-0464.md#sym-463113)

<a id="sym-463175"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetRecordingDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 55 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetRecordingDevice(WindowsDeviceType device)
```

[Разбор связанной реализации](symbols-0464.md#sym-463114)

<a id="sym-463176"></a>

## UE::PixelStreaming::FAudioDeviceModule::PlayoutIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 58 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::PlayoutIsAvailable(bool * available)
```

[Разбор связанной реализации](symbols-0464.md#sym-463115)

Комментарий исходника

```
Audio transport initialization
```

<a id="sym-463177"></a>

## UE::PixelStreaming::FAudioDeviceModule::InitPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 59 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::InitPlayout()
```

[Разбор связанной реализации](symbols-0464.md#sym-463116)

<a id="sym-463178"></a>

## UE::PixelStreaming::FAudioDeviceModule::PlayoutIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 60 · prototype

```
bool UE::PixelStreaming::FAudioDeviceModule::PlayoutIsInitialized() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463117)

<a id="sym-463179"></a>

## UE::PixelStreaming::FAudioDeviceModule::RecordingIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 61 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::RecordingIsAvailable(bool * available)
```

[Разбор связанной реализации](symbols-0464.md#sym-463121)

<a id="sym-463180"></a>

## UE::PixelStreaming::FAudioDeviceModule::InitRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 62 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::InitRecording()
```

[Разбор связанной реализации](symbols-0464.md#sym-463122)

<a id="sym-463181"></a>

## UE::PixelStreaming::FAudioDeviceModule::RecordingIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 63 · prototype

```
bool UE::PixelStreaming::FAudioDeviceModule::RecordingIsInitialized() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463123)

<a id="sym-463182"></a>

## UE::PixelStreaming::FAudioDeviceModule::StartPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 66 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::StartPlayout()
```

[Разбор связанной реализации](symbols-0464.md#sym-463118)

Комментарий исходника

```
Audio transport control
```

<a id="sym-463183"></a>

## UE::PixelStreaming::FAudioDeviceModule::StopPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 67 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::StopPlayout()
```

[Разбор связанной реализации](symbols-0464.md#sym-463119)

<a id="sym-463184"></a>

## UE::PixelStreaming::FAudioDeviceModule::Playing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 70 · prototype

```
bool UE::PixelStreaming::FAudioDeviceModule::Playing() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463120)

Комментарий исходника

```
True when audio is being pulled by the instance.
```

<a id="sym-463185"></a>

## UE::PixelStreaming::FAudioDeviceModule::StartRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 72 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::StartRecording()
```

[Разбор связанной реализации](symbols-0464.md#sym-463124)

<a id="sym-463186"></a>

## UE::PixelStreaming::FAudioDeviceModule::StopRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 73 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::StopRecording()
```

[Разбор связанной реализации](symbols-0464.md#sym-463125)

<a id="sym-463187"></a>

## UE::PixelStreaming::FAudioDeviceModule::Recording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 74 · prototype

```
bool UE::PixelStreaming::FAudioDeviceModule::Recording() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463126)

<a id="sym-463188"></a>

## UE::PixelStreaming::FAudioDeviceModule::InitSpeaker

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 77 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::InitSpeaker()
```

[Разбор связанной реализации](symbols-0464.md#sym-463127)

Комментарий исходника

```
Audio mixer initialization
```

<a id="sym-463189"></a>

## UE::PixelStreaming::FAudioDeviceModule::SpeakerIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 78 · prototype

```
bool UE::PixelStreaming::FAudioDeviceModule::SpeakerIsInitialized() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463128)

<a id="sym-463190"></a>

## UE::PixelStreaming::FAudioDeviceModule::InitMicrophone

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 79 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::InitMicrophone()
```

[Разбор связанной реализации](symbols-0464.md#sym-463129)

<a id="sym-463191"></a>

## UE::PixelStreaming::FAudioDeviceModule::MicrophoneIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 80 · prototype

```
bool UE::PixelStreaming::FAudioDeviceModule::MicrophoneIsInitialized() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463130)

<a id="sym-463192"></a>

## UE::PixelStreaming::FAudioDeviceModule::SpeakerVolumeIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 83 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SpeakerVolumeIsAvailable(bool * available)
```

[Разбор связанной реализации](symbols-0464.md#sym-463131)

Комментарий исходника

```
Speaker volume controls
```

<a id="sym-463193"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetSpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 84 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetSpeakerVolume(uint32 volume)
```

[Разбор связанной реализации](symbols-0464.md#sym-463132)

<a id="sym-463194"></a>

## UE::PixelStreaming::FAudioDeviceModule::SpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 85 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SpeakerVolume(uint32 * volume) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463133)

<a id="sym-463195"></a>

## UE::PixelStreaming::FAudioDeviceModule::MaxSpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 86 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::MaxSpeakerVolume(uint32 * maxVolume) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463134)

<a id="sym-463196"></a>

## UE::PixelStreaming::FAudioDeviceModule::MinSpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 87 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::MinSpeakerVolume(uint32 * minVolume) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463135)

<a id="sym-463197"></a>

## UE::PixelStreaming::FAudioDeviceModule::MicrophoneVolumeIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 90 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::MicrophoneVolumeIsAvailable(bool * available)
```

[Разбор связанной реализации](symbols-0464.md#sym-463136)

Комментарий исходника

```
Microphone volume controls
```

<a id="sym-463198"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetMicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 91 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetMicrophoneVolume(uint32 volume)
```

[Разбор связанной реализации](symbols-0464.md#sym-463137)

<a id="sym-463199"></a>

## UE::PixelStreaming::FAudioDeviceModule::MicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 92 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::MicrophoneVolume(uint32 * volume) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463138)

<a id="sym-463200"></a>

## UE::PixelStreaming::FAudioDeviceModule::MaxMicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 93 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::MaxMicrophoneVolume(uint32 * maxVolume) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463139)

<a id="sym-463201"></a>

## UE::PixelStreaming::FAudioDeviceModule::MinMicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 94 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::MinMicrophoneVolume(uint32 * minVolume) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463140)

<a id="sym-463202"></a>

## UE::PixelStreaming::FAudioDeviceModule::SpeakerMuteIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 97 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SpeakerMuteIsAvailable(bool * available)
```

[Разбор связанной реализации](symbols-0464.md#sym-463141)

Комментарий исходника

```
Speaker mute control
```

<a id="sym-463203"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetSpeakerMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 98 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetSpeakerMute(bool enable)
```

[Разбор связанной реализации](symbols-0464.md#sym-463142)

<a id="sym-463204"></a>

## UE::PixelStreaming::FAudioDeviceModule::SpeakerMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 99 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SpeakerMute(bool * enabled) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463143)

<a id="sym-463205"></a>

## UE::PixelStreaming::FAudioDeviceModule::MicrophoneMuteIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 102 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::MicrophoneMuteIsAvailable(bool * available)
```

[Разбор связанной реализации](symbols-0464.md#sym-463144)

Комментарий исходника

```
Microphone mute control
```

<a id="sym-463206"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetMicrophoneMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 103 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetMicrophoneMute(bool enable)
```

[Разбор связанной реализации](symbols-0464.md#sym-463145)

<a id="sym-463207"></a>

## UE::PixelStreaming::FAudioDeviceModule::MicrophoneMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 104 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::MicrophoneMute(bool * enabled) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463146)

<a id="sym-463208"></a>

## UE::PixelStreaming::FAudioDeviceModule::StereoPlayoutIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 107 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::StereoPlayoutIsAvailable(bool * available) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463147)

Комментарий исходника

```
Stereo support
```

<a id="sym-463209"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetStereoPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 108 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetStereoPlayout(bool enable)
```

[Разбор связанной реализации](symbols-0464.md#sym-463148)

<a id="sym-463210"></a>

## UE::PixelStreaming::FAudioDeviceModule::StereoPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 109 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::StereoPlayout(bool * enabled) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463149)

<a id="sym-463211"></a>

## UE::PixelStreaming::FAudioDeviceModule::StereoRecordingIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 110 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::StereoRecordingIsAvailable(bool * available) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463150)

<a id="sym-463212"></a>

## UE::PixelStreaming::FAudioDeviceModule::SetStereoRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 111 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::SetStereoRecording(bool enable)
```

[Разбор связанной реализации](symbols-0464.md#sym-463151)

<a id="sym-463213"></a>

## UE::PixelStreaming::FAudioDeviceModule::StereoRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 112 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::StereoRecording(bool * enabled) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463152)

<a id="sym-463214"></a>

## UE::PixelStreaming::FAudioDeviceModule::PlayoutDelay

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 115 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::PlayoutDelay(uint16 * delayMS) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463153)

Комментарий исходника

```
Playout delay
```

<a id="sym-463215"></a>

## UE::PixelStreaming::FAudioDeviceModule::BuiltInAECIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 116 · prototype

```
bool UE::PixelStreaming::FAudioDeviceModule::BuiltInAECIsAvailable() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463154)

<a id="sym-463216"></a>

## UE::PixelStreaming::FAudioDeviceModule::BuiltInAGCIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 117 · prototype

```
bool UE::PixelStreaming::FAudioDeviceModule::BuiltInAGCIsAvailable() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463155)

<a id="sym-463217"></a>

## UE::PixelStreaming::FAudioDeviceModule::BuiltInNSIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 118 · prototype

```
bool UE::PixelStreaming::FAudioDeviceModule::BuiltInNSIsAvailable() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463156)

<a id="sym-463218"></a>

## UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInAEC

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 121 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInAEC(bool enable)
```

[Разбор связанной реализации](symbols-0464.md#sym-463157)

Комментарий исходника

```
Enables the built-in audio effects. Only supported on Android.
```

<a id="sym-463219"></a>

## UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInAGC

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 122 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInAGC(bool enable)
```

[Разбор связанной реализации](symbols-0464.md#sym-463158)

<a id="sym-463220"></a>

## UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInNS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingAudioDeviceModule.h, строка 123 · prototype

```
int32 UE::PixelStreaming::FAudioDeviceModule::EnableBuiltInNS(bool enable)
```

[Разбор связанной реализации](symbols-0464.md#sym-463159)

<a id="sym-463221"></a>

## UPixelStreamingBlueprints::SendFileAsByteArray

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 11 · function

```
void UPixelStreamingBlueprints::SendFileAsByteArray(TArray<uint8> ByteArray,FString MimeType,FString FileExtension)
```

AST · строки 11–25

```
13 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
14 Если (!Module)
16   Завершает вызов без значения
18 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(Module->GetDefaultStreamerID());
19 Если (!Streamer)
21   Завершает вызов без значения
23 Объявляет — const TArray64<uint8> LargeByteArray(ByteArray);
24 Вызывает Streamer->SendFileData(LargeByteArray, MimeType, FileExtension)
```

<a id="sym-463222"></a>

## UPixelStreamingBlueprints::StreamerSendFileAsByteArray

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 27 · function

```
void UPixelStreamingBlueprints::StreamerSendFileAsByteArray(FString StreamerId,TArray<uint8> ByteArray,FString MimeType,FString FileExtension)
```

AST · строки 27–41

```
29 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
30 Если (!Module)
32   Завершает вызов без значения
34 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(StreamerId);
35 Если (!Streamer)
37   Завершает вызов без значения
39 Объявляет — const TArray64<uint8> LargeByteArray(ByteArray);
40 Вызывает Streamer->SendFileData(LargeByteArray, MimeType, FileExtension)
```

<a id="sym-463223"></a>

## UPixelStreamingBlueprints::SendFile

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 43 · function

```
void UPixelStreamingBlueprints::SendFile(FString FilePath,FString MimeType,FString FileExtension)
```

AST · строки 43–66

```
45 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
46 Если (!Module)
48   Завершает вызов без значения
50 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(Module->GetDefaultStreamerID());
51 Если (!Streamer)
53   Завершает вызов без значения
56 Объявляет — TArray64<uint8> ByteData;
57 Объявляет — bool bSuccess = FFileHelper::LoadFileToArray(ByteData, *FilePath);
58 Если (bSuccess)
60   Вызывает Streamer->SendFileData(ByteData, MimeType, FileExtension)
62 Иначе
64   Вызывает UE_LOGF(LogPixelStreaming, Error, "FileHelper failed to load file data")
```

<a id="sym-463224"></a>

## UPixelStreamingBlueprints::StreamerSendFile

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 68 · function

```
void UPixelStreamingBlueprints::StreamerSendFile(FString StreamerId,FString FilePath,FString MimeType,FString FileExtension)
```

AST · строки 68–91

```
70 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
71 Если (!Module)
73   Завершает вызов без значения
75 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(StreamerId);
76 Если (!Streamer)
78   Завершает вызов без значения
81 Объявляет — TArray64<uint8> ByteData;
82 Объявляет — bool bSuccess = FFileHelper::LoadFileToArray(ByteData, *FilePath);
83 Если (bSuccess)
85   Вызывает Streamer->SendFileData(ByteData, MimeType, FileExtension)
87 Иначе
89   Вызывает UE_LOGF(LogPixelStreaming, Error, "FileHelper failed to load file data")
```

<a id="sym-463225"></a>

## UPixelStreamingBlueprints::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 93 · function

```
void UPixelStreamingBlueprints::ForceKeyFrame()
```

AST · строки 93–106

```
95 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
96 Если (!Module)
98   Завершает вызов без значения
100 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(Module->GetDefaultStreamerID());
101 Если (!Streamer)
103   Завершает вызов без значения
105 Вызывает Streamer->ForceKeyFrame()
```

<a id="sym-463226"></a>

## UPixelStreamingBlueprints::FreezeFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 108 · function

```
void UPixelStreamingBlueprints::FreezeFrame(UTexture2D * Texture)
```

AST · строки 108–121

```
110 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
111 Если (!Module)
113   Завершает вызов без значения
115 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(Module->GetDefaultStreamerID());
116 Если (!Streamer)
118   Завершает вызов без значения
120 Вызывает Streamer->FreezeStream(Texture)
```

<a id="sym-463227"></a>

## UPixelStreamingBlueprints::StreamerFreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 123 · function

```
void UPixelStreamingBlueprints::StreamerFreezeStream(FString StreamerId,UTexture2D * Texture)
```

AST · строки 123–136

```
125 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
126 Если (!Module)
128   Завершает вызов без значения
130 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(StreamerId);
131 Если (!Streamer)
133   Завершает вызов без значения
135 Вызывает Streamer->FreezeStream(Texture)
```

<a id="sym-463228"></a>

## UPixelStreamingBlueprints::UnfreezeFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 138 · function

```
void UPixelStreamingBlueprints::UnfreezeFrame()
```

AST · строки 138–151

```
140 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
141 Если (!Module)
143   Завершает вызов без значения
145 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(Module->GetDefaultStreamerID());
146 Если (!Streamer)
148   Завершает вызов без значения
150 Вызывает Streamer->UnfreezeStream()
```

<a id="sym-463229"></a>

## UPixelStreamingBlueprints::StreamerUnfreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 153 · function

```
void UPixelStreamingBlueprints::StreamerUnfreezeStream(FString StreamerId)
```

AST · строки 153–166

```
155 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
156 Если (!Module)
158   Завершает вызов без значения
160 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(StreamerId);
161 Если (!Streamer)
163   Завершает вызов без значения
165 Вызывает Streamer->UnfreezeStream()
```

<a id="sym-463230"></a>

## UPixelStreamingBlueprints::KickPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 168 · function

```
void UPixelStreamingBlueprints::KickPlayer(FString PlayerId)
```

AST · строки 168–181

```
170 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
171 Если (!Module)
173   Завершает вызов без значения
175 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(Module->GetDefaultStreamerID());
176 Если (!Streamer)
178   Завершает вызов без значения
180 Вызывает Streamer->KickPlayer(ToPlayerId(PlayerId))
```

<a id="sym-463231"></a>

## UPixelStreamingBlueprints::StreamerKickPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 183 · function

```
void UPixelStreamingBlueprints::StreamerKickPlayer(FString StreamerId,FString PlayerId)
```

AST · строки 183–196

```
185 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
186 Если (!Module)
188   Завершает вызов без значения
190 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(StreamerId);
191 Если (!Streamer)
193   Завершает вызов без значения
195 Вызывает Streamer->KickPlayer(ToPlayerId(PlayerId))
```

<a id="sym-463232"></a>

## UPixelStreamingBlueprints::SetPlayerLayerPreference

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 198 · function

```
void UPixelStreamingBlueprints::SetPlayerLayerPreference(FString PlayerId,int SpatialLayerId,int TemporalLayerId)
```

AST · строки 198–211

```
200 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
201 Если (!Module)
203   Завершает вызов без значения
205 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(Module->GetDefaultStreamerID());
206 Если (!Streamer)
208   Завершает вызов без значения
210 Вызывает Streamer->SetPlayerLayerPreference(ToPlayerId(PlayerId), SpatialLayerId, TemporalLayerId)
```

<a id="sym-463233"></a>

## UPixelStreamingBlueprints::StreamerSetPlayerLayerPreference

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 213 · function

```
void UPixelStreamingBlueprints::StreamerSetPlayerLayerPreference(FString StreamerId,FString PlayerId,int SpatialLayerId,int TemporalLayerId)
```

AST · строки 213–226

```
215 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
216 Если (!Module)
218   Завершает вызов без значения
220 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(StreamerId);
221 Если (!Streamer)
223   Завершает вызов без значения
225 Вызывает Streamer->SetPlayerLayerPreference(ToPlayerId(PlayerId), SpatialLayerId, TemporalLayerId)
```

<a id="sym-463234"></a>

## UPixelStreamingBlueprints::GetConnectedPlayers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 228 · function

```
TArray<FString> UPixelStreamingBlueprints::GetConnectedPlayers()
```

AST · строки 228–241

```
230 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
231 Если (!Module)
233   Возвращает {}
235 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(Module->GetDefaultStreamerID());
236 Если (!Streamer)
238   Возвращает {}
240 Возвращает Streamer->GetConnectedPlayers()
```

<a id="sym-463235"></a>

## UPixelStreamingBlueprints::StreamerGetConnectedPlayers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 243 · function

```
TArray<FString> UPixelStreamingBlueprints::StreamerGetConnectedPlayers(FString StreamerId)
```

AST · строки 243–256

```
245 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
246 Если (!Module)
248   Возвращает {}
250 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = Module->FindStreamer(StreamerId);
251 Если (!Streamer)
253   Возвращает {}
255 Возвращает Streamer->GetConnectedPlayers()
```

<a id="sym-463236"></a>

## UPixelStreamingBlueprints::GetDefaultStreamerID

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 258 · function

```
FString UPixelStreamingBlueprints::GetDefaultStreamerID()
```

AST · строки 258–266

```
260 Объявляет — IPixelStreamingModule* Module = UE::PixelStreaming::FPixelStreamingModule::GetModule();
261 Если (!Module)
263   Возвращает FString()
265 Возвращает Module->GetDefaultStreamerID()
```

<a id="sym-463237"></a>

## UPixelStreamingBlueprints::GetPixelStreamingDelegates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.cpp, строка 268 · function

```
UPixelStreamingDelegates * UPixelStreamingBlueprints::GetPixelStreamingDelegates()
```

Возвращает результат UPixelStreamingDelegates::GetPixelStreamingDelegates без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает UPixelStreamingDelegates::GetPixelStreamingDelegates()
```

<a id="sym-463238"></a>

## UPixelStreamingBlueprints::SendFileAsByteArray

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 26 · prototype

```
void UPixelStreamingBlueprints::SendFileAsByteArray(TArray<uint8> ByteArray,FString MimeType,FString FileExtension)
```

[Разбор связанной реализации](symbols-0464.md#sym-463221)

Комментарий исходника

```
Send a specified byte array over the WebRTC peer connection data channel. The extension and mime type are used for file reconstruction on the front end

@param   ByteArray       The raw data that will be sent over the data channel
@param   MimeType        The mime type of the file. Used for reconstruction on the front end
@param   FileExtension   The file extension. Used for file reconstruction on the front end
```

<a id="sym-463239"></a>

## UPixelStreamingBlueprints::StreamerSendFileAsByteArray

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 37 · prototype

```
void UPixelStreamingBlueprints::StreamerSendFileAsByteArray(FString StreamerId,TArray<uint8> ByteArray,FString MimeType,FString FileExtension)
```

[Разбор связанной реализации](symbols-0464.md#sym-463222)

Комментарий исходника

```
Send a specified byte array over the WebRTC peer connection data channel. The extension and mime type are used for file reconstruction on the front end

@param	StreamerId		The streamer use when sending the data
@param   ByteArray       The raw data that will be sent over the data channel
@param   MimeType        The mime type of the file. Used for reconstruction on the front end
@param   FileExtension   The file extension. Used for file reconstruction on the front end
```

<a id="sym-463240"></a>

## UPixelStreamingBlueprints::SendFile

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 47 · prototype

```
void UPixelStreamingBlueprints::SendFile(FString Filepath,FString MimeType,FString FileExtension)
```

[Разбор связанной реализации](symbols-0464.md#sym-463223)

Комментарий исходника

```
Send a specified file over the WebRTC peer connection data channel. The extension and mime type are used for file reconstruction on the front end

@param   FilePath        The path to the file that will be sent
@param   MimeType        The mime type of the file. Used for file reconstruction on the front end
@param   FileExtension   The file extension. Used for file reconstruction on the front end
```

<a id="sym-463241"></a>

## UPixelStreamingBlueprints::StreamerSendFile

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 58 · prototype

```
void UPixelStreamingBlueprints::StreamerSendFile(FString StreamerId,FString Filepath,FString MimeType,FString FileExtension)
```

[Разбор связанной реализации](symbols-0464.md#sym-463224)

Комментарий исходника

```
Send a specified file over the WebRTC peer connection data channel. The extension and mime type are used for file reconstruction on the front end

@param	StreamerId		The streamer use when sending the data
@param   FilePath        The path to the file that will be sent
@param   MimeType        The mime type of the file. Used for file reconstruction on the front end
@param   FileExtension   The file extension. Used for file reconstruction on the front end
```

<a id="sym-463242"></a>

## UPixelStreamingBlueprints::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 64 · prototype

```
void UPixelStreamingBlueprints::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-0464.md#sym-463225)

Комментарий исходника

```
Force a key frame to be sent.
```

<a id="sym-463243"></a>

## UPixelStreamingBlueprints::FreezeFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 77 · prototype

```
void UPixelStreamingBlueprints::FreezeFrame(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0464.md#sym-463226)

Комментарий исходника

```
Freeze Pixel Streaming.
@param   Texture         The freeze frame to display. If null then the back buffer is captured.
```

<a id="sym-463244"></a>

## UPixelStreamingBlueprints::UnfreezeFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 83 · prototype

```
void UPixelStreamingBlueprints::UnfreezeFrame()
```

[Разбор связанной реализации](symbols-0464.md#sym-463228)

Комментарий исходника

```
Unfreeze Pixel Streaming.
```

<a id="sym-463245"></a>

## UPixelStreamingBlueprints::StreamerFreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 91 · prototype

```
void UPixelStreamingBlueprints::StreamerFreezeStream(FString StreamerId,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0464.md#sym-463227)

Комментарий исходника

```
Freeze Pixel Streaming.
@param	StreamerId		The id of the streamer to freeze.
@param   Texture         The freeze frame to display. If null then the back buffer is captured.
```

<a id="sym-463246"></a>

## UPixelStreamingBlueprints::StreamerUnfreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 98 · prototype

```
void UPixelStreamingBlueprints::StreamerUnfreezeStream(FString StreamerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463229)

Комментарий исходника

```
Unfreeze Pixel Streaming.
@param StreamerId		The id of the streamer to unfreeze.
```

<a id="sym-463247"></a>

## UPixelStreamingBlueprints::KickPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 105 · prototype

```
void UPixelStreamingBlueprints::KickPlayer(FString PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463230)

Комментарий исходника

```
Kick a player.
@param   PlayerId         The ID of the player to kick.
```

<a id="sym-463248"></a>

## UPixelStreamingBlueprints::StreamerKickPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 113 · prototype

```
void UPixelStreamingBlueprints::StreamerKickPlayer(FString StreamerId,FString PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463231)

Комментарий исходника

```
Kick a player.
@param	StreamerId		The streamer which the player belongs
@param   PlayerId        The ID of the player to kick.
```

<a id="sym-463249"></a>

## UPixelStreamingBlueprints::SetPlayerLayerPreference

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 122 · prototype

```
void UPixelStreamingBlueprints::SetPlayerLayerPreference(FString PlayerId,int SpatialLayerId,int TemporalLayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463232)

Комментарий исходника

```
Set the layer preference for a specific player
@param PlayerId			The ID of the player to set the layer preference for.
@param SpatialLayerId	The spatial layer ID
@param TemporalLayerId	The temporal layer ID
```

<a id="sym-463250"></a>

## UPixelStreamingBlueprints::StreamerSetPlayerLayerPreference

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 132 · prototype

```
void UPixelStreamingBlueprints::StreamerSetPlayerLayerPreference(FString StreamerId,FString PlayerId,int SpatialLayerId,int TemporalLayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463233)

Комментарий исходника

```
Set the layer preference for a specific player
@param StreamerId 		The streamer which the player belongs
@param PlayerId			The ID of the player to set the layer preference for.
@param SpatialLayerId	The spatial layer ID
@param TemporalLayerId	The temporal layer ID
```

<a id="sym-463251"></a>

## UPixelStreamingBlueprints::GetConnectedPlayers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 140 · prototype

```
TArray<FString> UPixelStreamingBlueprints::GetConnectedPlayers()
```

[Разбор связанной реализации](symbols-0464.md#sym-463234)

Комментарий исходника

```
@brief Get the connected players

@return TArray<FString> The connected players
```

<a id="sym-463252"></a>

## UPixelStreamingBlueprints::StreamerGetConnectedPlayers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 149 · prototype

```
TArray<FString> UPixelStreamingBlueprints::StreamerGetConnectedPlayers(FString StreamerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463235)

Комментарий исходника

```
@brief Get the connected players

@param StreamerId	The streamer whose list of players you wish to get
@return TArray<FString> The connected players
```

<a id="sym-463253"></a>

## UPixelStreamingBlueprints::GetDefaultStreamerID

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 155 · prototype

```
FString UPixelStreamingBlueprints::GetDefaultStreamerID()
```

[Разбор связанной реализации](symbols-0464.md#sym-463236)

Комментарий исходника

```
Get the default Streamer ID
```

<a id="sym-463254"></a>

## UPixelStreamingBlueprints::GetPixelStreamingDelegates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingBlueprints.h, строка 163 · prototype

```
UPixelStreamingDelegates * UPixelStreamingBlueprints::GetPixelStreamingDelegates()
```

[Разбор связанной реализации](symbols-0464.md#sym-463237)

Комментарий исходника

```
Get the singleton. This allows application-specific blueprints to bind
to delegates of interest.
```

<a id="sym-463255"></a>

## FPixelStreamingDataChannel::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDataChannel.cpp, строка 8 · function

```
TSharedPtr<FPixelStreamingDataChannel> FPixelStreamingDataChannel::Create(rtc::scoped_refptr<webrtc::DataChannelInterface> InChannel)
```

AST · строки 8–11

```
10 Возвращает TSharedPtr<FPixelStreamingDataChannel>(new FPixelStreamingDataChannel(InChannel))
```

<a id="sym-463256"></a>

## FPixelStreamingDataChannel::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDataChannel.cpp, строка 13 · function

```
TSharedPtr<FPixelStreamingDataChannel> FPixelStreamingDataChannel::Create(FPixelStreamingPeerConnection & Connection,int32 SendStreamId,int32 RecvStreamId)
```

AST · строки 13–16

```
15 Возвращает TSharedPtr<FPixelStreamingDataChannel>(new FPixelStreamingDataChannel(Connection, SendStreamId, RecvStreamId))
```

<a id="sym-463257"></a>

## FPixelStreamingDataChannel::FPixelStreamingDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDataChannel.cpp, строка 18 · function

```
FPixelStreamingDataChannel::FPixelStreamingDataChannel(rtc::scoped_refptr<webrtc::DataChannelInterface> InChannel)
```

AST · строки 18–24

```
19 Инициализирует — : SendChannel(InChannel) , RecvChannel(InChannel)
22 Вызывает checkf(RecvChannel, TEXT("Channel cannot be null"))
23 Вызывает RecvChannel->RegisterObserver(this)
```

<a id="sym-463258"></a>

## FPixelStreamingDataChannel::FPixelStreamingDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDataChannel.cpp, строка 26 · function

```
FPixelStreamingDataChannel::FPixelStreamingDataChannel(FPixelStreamingPeerConnection & Connection,int32 SendStreamId,int32 RecvStreamId)
```

AST · строки 26–52

```
28 Объявляет — rtc::scoped_refptr<webrtc::PeerConnectionInterface> PeerConnection = Connection.PeerConnection;
30 Объявляет — webrtc::DataChannelInit SendConfig;
31 Записывает в SendConfig.negotiated значение true
32 Записывает в SendConfig.id значение SendStreamId
34 Объявляет — webrtc::RTCErrorOr<rtc::scoped_refptr<webrtc::DataChannelInterface>> SendRecvResult = PeerConnection->CreateDataChannelOrError((SendStreamId == RecvStreamId) ? "datachannel" : "senddatachannel", &SendConfig);
35 Вызывает checkf(SendRecvResult.ok(), TEXT("Failed to create Data Channel. Msg=%s"), *FString(SendRecvResult.error().message()))
36 Записывает в RecvChannel значение SendChannel = SendRecvResult.MoveValue()
38 Если (SendStreamId != RecvStreamId)
40   Объявляет — webrtc::DataChannelInit RecvConfig;
41   Записывает в RecvConfig.negotiated значение true
42   Записывает в RecvConfig.id значение RecvStreamId
44   Объявляет — webrtc::RTCErrorOr<rtc::scoped_refptr<webrtc::DataChannelInterface>> RecvResult = PeerConnection->CreateDataChannelOrError("recvdatachannel", &RecvConfig);
45   Вызывает checkf(RecvResult.ok(), TEXT("Failed to create Data Channel. Msg=%s"), *FString(RecvResult.error().message()))
46   Записывает в RecvChannel значение RecvResult.MoveValue()
49 Вызывает checkf(SendChannel, TEXT("Send channel cannot be null"))
50 Вызывает checkf(RecvChannel, TEXT("Recv channel cannot be null"))
51 Вызывает RecvChannel->RegisterObserver(this)
```

<a id="sym-463259"></a>

## FPixelStreamingDataChannel::~FPixelStreamingDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDataChannel.cpp, строка 54 · function

```
FPixelStreamingDataChannel::~FPixelStreamingDataChannel()
```

Передаёт управление RecvChannel->UnregisterObserver без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает RecvChannel->UnregisterObserver()
```

<a id="sym-463260"></a>

## FPixelStreamingDataChannel::SendArbitraryData

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDataChannel.cpp, строка 59 · function

```
bool FPixelStreamingDataChannel::SendArbitraryData(uint8 Type,const TArray64<uint8> & DataBytes) const
```

AST · строки 59–115

```
61 Объявляет — using namespace UE::PixelStreaming;
63 Если (!SendChannel)
65   Вызывает UE_LOGF(LogPixelStreaming, Error, "Cannot send arbitrary data when data channel is null.")
66   Возвращает false
70 Объявляет — const int32 DataSize = DataBytes.Num();
73 Объявляет — const int32 MaxBufferBytes = 16 * 1024;
74 Объявляет — const int32 MessageHeader = sizeof(Type) + sizeof(DataSize);
75 Объявляет — const int32 MaxDataBytesPerMsg = MaxBufferBytes - MessageHeader;
77 Объявляет — int32 BytesTransmitted = 0;
79 Цикл с условием — while (BytesTransmitted < DataSize)
81   Объявляет — int32 RemainingBytes = DataSize - BytesTransmitted;
82   Объявляет — int32 BytesToTransmit = FGenericPlatformMath::Min(MaxDataBytesPerMsg, RemainingBytes);
84   Объявляет — rtc::CopyOnWriteBuffer Buffer(MessageHeader + BytesToTransmit);
86   Объявляет — size_t Pos = 0;
89   Записывает в Pos значение SerializeToBuffer(Buffer, Pos, &Type, sizeof(Type))
92   Записывает в Pos значение SerializeToBuffer(Buffer, Pos, &DataSize, sizeof(DataSize))
95   Записывает в Pos значение SerializeToBuffer(Buffer, Pos, DataBytes.GetData() + BytesTransmitted, BytesToTransmit)
97   Объявляет — uint64_t BufferBefore = SendChannel->buffered_amount();
98   Цикл с условием — while (BufferBefore + BytesToTransmit >= 16 * 1024 * 1024) // 16MB (WebRTC Data Channel buffer size)
101     Вызывает FPlatformProcess::Sleep(0.0)
102     Записывает в BufferBefore значение SendChannel->buffered_amount()
105   Если (!SendChannel->Send(webrtc::DataBuffer(Buffer, true)))
107     Вызывает UE_LOGF(LogPixelStreaming, Error, "Failed to send data channel packet")
108     Возвращает false
112   Обновляет BytesTransmitted операцией += с BytesToTransmit
114 Возвращает true
```

<a id="sym-463261"></a>

## FPixelStreamingDataChannel::OnStateChange

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDataChannel.cpp, строка 117 · function

```
void FPixelStreamingDataChannel::OnStateChange()
```

AST · строки 117–159

```
127 Если (DoesSharedInstanceExist())
130   Если (TSharedPtr<FPixelStreamingDataChannel> SharedThis = AsShared())
134     Объявляет — TWeakPtr<FPixelStreamingDataChannel> WeakChannel = SharedThis;
135     Объявляет — webrtc::DataChannelInterface::DataState NewState = RecvChannel->state();
136     Вызывает AsyncTask(ENamedThreads::GameThread, [WeakChannel, NewState]() { if (TSharedPtr<FPixelStreamingDataChannel> DataChannel = WeakChannel.Pin()) { switch (NewState) { case webrtc::DataChannelInterface::DataState::kOpen: { DataChannel->OnOpen.Broadcast(*DataChannel); break; } case webrtc::DataChannelInterface::DataState::kConnecting: case webrtc::DataChannelInterface::DataState::kClosing: break; case webrtc::DataChannelInterface::DataState::kClosed: { DataChannel->OnClosed.Broadcast(*DataChannel); break; } } } })
```

<a id="sym-463262"></a>

## FPixelStreamingDataChannel::OnStateChange::__anonf48079f50102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDataChannel.cpp, строка 136 · function

```
FPixelStreamingDataChannel::OnStateChange::__anonf48079f50102()
```

Лямбда AST · строки 136–156

```
136 Захват лямбды — [WeakChannel, NewState]
137 Если (TSharedPtr<FPixelStreamingDataChannel> DataChannel = WeakChannel.Pin())
139   Выбор ветви — switch (NewState)
141     Ветка webrtc::DataChannelInterface::DataState::kOpen
143       Вызывает DataChannel->OnOpen.Broadcast(*DataChannel)
144       Выходит из ближайшего цикла или switch — break;
146     Ветка webrtc::DataChannelInterface::DataState::kConnecting
147     Ветка webrtc::DataChannelInterface::DataState::kClosing
148       Выходит из ближайшего цикла или switch — break;
149     Ветка webrtc::DataChannelInterface::DataState::kClosed
151       Вызывает DataChannel->OnClosed.Broadcast(*DataChannel)
152       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-463263"></a>

## FPixelStreamingDataChannel::OnMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDataChannel.cpp, строка 161 · function

```
void FPixelStreamingDataChannel::OnMessage(const webrtc::DataBuffer & Buffer)
```

AST · строки 161–185

```
164 Если (DoesSharedInstanceExist())
166   Если (TSharedPtr<FPixelStreamingDataChannel> SharedThis = AsShared())
170     Объявляет — TWeakPtr<FPixelStreamingDataChannel> WeakChannel = SharedThis;
174     Объявляет — ENamedThreads::Type TargetThread = (GFirstFrameIntraFrameDebugging || GIntraFrameDebuggingGameThread) ? ENamedThreads::MainQueue : ENamedThreads::GameThread;
175     Вызывает AsyncTask(TargetThread, [WeakChannel, Buffer = Buffer]() { if (TSharedPtr<FPixelStreamingDataChannel> DataChannel = WeakChannel.Pin()) { const uint8 MsgType = static_cast<uint8>(Buffer.data.data()[0]); DataChannel->OnMessageReceived.Broadcast(MsgType, Buffer); } })
```

<a id="sym-463264"></a>

## FPixelStreamingDataChannel::OnMessage::__anonf48079f50202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDataChannel.cpp, строка 176 · function

```
FPixelStreamingDataChannel::OnMessage::__anonf48079f50202()
```

Лямбда AST · строки 176–182

```
175 Захват лямбды — [WeakChannel, Buffer = Buffer]
177 Если (TSharedPtr<FPixelStreamingDataChannel> DataChannel = WeakChannel.Pin())
179   Объявляет — const uint8 MsgType = static_cast<uint8>(Buffer.data.data()[0]);
180   Вызывает DataChannel->OnMessageReceived.Broadcast(MsgType, Buffer)
```

<a id="sym-463265"></a>

## UPixelStreamingDelegates::CreateInstance

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingDelegates.cpp, строка 8 · function

```
UPixelStreamingDelegates * UPixelStreamingDelegates::CreateInstance()
```

AST · строки 8–17

```
10 Если (Singleton == nullptr && !bIsExiting)
12   Записывает в Singleton значение NewObject<UPixelStreamingDelegates>()
13   Вызывает Singleton->AddToRoot()
14   Возвращает Singleton
16 Возвращает Singleton
```

<a id="sym-463266"></a>

## UPixelStreamingInput::UPixelStreamingInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingInputComponent.cpp, строка 18 · function

```
UPixelStreamingInput::UPixelStreamingInput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–25

```
19 Инициализирует — : Super(ObjectInitializer) , PixelStreamingModule(UE::PixelStreaming::FPixelStreamingModule::GetModule())
22 Записывает в bAutoActivate значение true
23 Записывает в PrimaryComponentTick.bCanEverTick значение true
24 Вызывает SetComponentTickEnabled(true)
```

<a id="sym-463267"></a>

## UPixelStreamingInput::BeginPlay

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingInputComponent.cpp, строка 27 · function

```
void UPixelStreamingInput::BeginPlay()
```

AST · строки 27–40

```
29 Вызывает Super::BeginPlay()
31 Если (PixelStreamingModule)
34   Вызывает PixelStreamingModule->AddInputComponent(this)
36 Иначе
38   Вызывает UE_LOGF(LogPixelStreaming, Warning, "Pixel Streaming input component not added because Pixel Streaming module is not loaded. This is expected on dedicated servers.")
```

<a id="sym-463268"></a>

## UPixelStreamingInput::EndPlay

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingInputComponent.cpp, строка 42 · function

```
void UPixelStreamingInput::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 42–55

```
44 Вызывает Super::EndPlay(EndPlayReason)
46 Если (PixelStreamingModule)
49   Вызывает PixelStreamingModule->RemoveInputComponent(this)
51 Иначе
53   Вызывает UE_LOGF(LogPixelStreaming, Warning, "Pixel Streaming input component not removed because Pixel Streaming module is not loaded. This is expected on dedicated servers.")
```

<a id="sym-463269"></a>

## UPixelStreamingInput::SendPixelStreamingResponse

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingInputComponent.cpp, строка 57 · function

```
void UPixelStreamingInput::SendPixelStreamingResponse(const FString & Descriptor)
```

AST · строки 57–69

```
59 Если (PixelStreamingModule)
61   Вызывает PixelStreamingModule->ForEachStreamer([&Descriptor, this](TSharedPtr<IPixelStreamingStreamer> Streamer) { Streamer->SendPlayerMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("Response")->GetID(), Descriptor); })
65 Иначе
67   Вызывает UE_LOGF(LogPixelStreaming, Warning, "Pixel Streaming input component skipped sending response. This is expected on dedicated servers.")
```

<a id="sym-463270"></a>

## UPixelStreamingInput::SendPixelStreamingResponse::__anonab2747c50102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingInputComponent.cpp, строка 61 · function

```
UPixelStreamingInput::SendPixelStreamingResponse::__anonab2747c50102(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 61–63

```
61 Захват лямбды — [&Descriptor, this]
62 Вызывает Streamer->SendPlayerMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("Response")->GetID(), Descriptor)
```

<a id="sym-463271"></a>

## UPixelStreamingInput::GetJsonStringValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingInputComponent.cpp, строка 71 · function

```
void UPixelStreamingInput::GetJsonStringValue(FString Descriptor,FString FieldName,FString & StringValue,bool & Success)
```

Передаёт управление UE::PixelStreaming::ExtractJsonFromDescriptor с аргументами Descriptor, FieldName, StringValue, Success. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает UE::PixelStreaming::ExtractJsonFromDescriptor(Descriptor, FieldName, StringValue, Success)
```

<a id="sym-463272"></a>

## UPixelStreamingInput::AddJsonStringValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingInputComponent.cpp, строка 76 · function

```
void UPixelStreamingInput::AddJsonStringValue(const FString & Descriptor,FString FieldName,FString StringValue,FString & NewDescriptor,bool & Success)
```

Передаёт управление UE::PixelStreaming::ExtendJsonWithField с аргументами Descriptor, FieldName, StringValue, NewDescriptor, Success. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает UE::PixelStreaming::ExtendJsonWithField(Descriptor, FieldName, StringValue, NewDescriptor, Success)
```

<a id="sym-463273"></a>

## UPixelStreamingMediaIOCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 17 · function

```
void UPixelStreamingMediaIOCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate &,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

Передаёт управление HandleCapturedFrame с аргументами InTexture. Сам вызов записан как отдельная инструкция.

AST · строки 17–24

```
23 Вызывает HandleCapturedFrame(InTexture)
```

<a id="sym-463274"></a>

## UPixelStreamingMediaIOCapture::OnRHIResourceCaptured_AnyThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 26 · function

```
void UPixelStreamingMediaIOCapture::OnRHIResourceCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

Передаёт управление HandleCapturedFrame с аргументами InTexture. Сам вызов записан как отдельная инструкция.

AST · строки 26–32

```
31 Вызывает HandleCapturedFrame(InTexture)
```

<a id="sym-463275"></a>

## UPixelStreamingMediaIOCapture::OnFrameCaptured_RenderingThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 34 · function

```
void UPixelStreamingMediaIOCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

Передаёт управление UpdateCaptureResolution с аргументами Width, Height. Сам вызов записан как отдельная инструкция.

AST · строки 34–44

```
42 Вызывает UpdateCaptureResolution(Width, Height)
```

<a id="sym-463276"></a>

## UPixelStreamingMediaIOCapture::OnCustomCapture_RenderingThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 46 · function

```
void UPixelStreamingMediaIOCapture::OnCustomCapture_RenderingThread(FRDGBuilder & GraphBuilder,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FRDGTextureRef InSourceTexture,FRDGTextureRef OutputTexture,const FRHICopyTextureInfo & CopyInfo,FVector2D CropU,FVector2D CropV)
```

AST с фрагментами · строки 46–143

```
56 Объявляет — FGPUFenceRHIRef Fence = GDynamicRHI->RHICreateGPUFence(TEXT("UPixelStreamingMediaIOCapture Fence"));
57 Если (UseExperimentalScheduling() && ShouldCaptureRHIResource())
59   Вызывает Fences.Add(reinterpret_cast<uintptr_t>(OutputTexture->GetRHI()), Fence)
62 Объявляет — bool bRequiresFormatConversion = InSourceTexture->Desc.Format != OutputTexture->Desc.Format;
63 Если (InSourceTexture->Desc.Format == OutputTexture->Desc.Format && InSourceTexture->Desc.Extent.X == OutputTexture->Desc.Extent.X && InSourceTexture->Desc.Extent.Y == OutputTexture->Desc.Extent.Y)
66   Вызывает AddDrawTexturePass( GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), InSourceTexture, OutputTexture, FRDGDrawTextureInfo())
73 Иначе
75   Ветка препроцессора — #if PLATFORM_MAC
77     Объявляет — FRDGTextureRef StagingTexture = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(FIntPoint(OutputTexture->Desc.Extent.X, OutputTexture->Desc.Extent.Y), OutputTexture->Desc.Format, OutputTexture->Desc.ClearValue, ETextureCreateFlags::RenderTargetable), TEXT("PixelStreamingMediaIOCapture Staging"));
78     Объявляет — FScreenPassTextureViewport StagingViewport(StagingTexture);
81   Объявляет — FScreenPassTextureViewport InputViewport(InSourceTexture);
82   Объявляет — FScreenPassTextureViewport OutputViewport(OutputTexture);
84   Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
85   Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
88   Объявляет — int32 MediaConversionOperation = 0;
89   Объявляет — FModifyAlphaSwizzleRgbaPS::FPermutationDomain PermutationVector;
90   Вызывает PermutationVector.Set<FModifyAlphaSwizzleRgbaPS::FConversionOp>(MediaConversionOperation)
93   Объявляет — const FIntRect ViewRect(FIntPoint(0, 0), InSourceTexture->Desc.Extent);
95   Объявляет — TShaderMapRef<FModifyAlphaSwizzleRgbaPS> PixelShader(GlobalShaderMap, PermutationVector);
96   Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters* PixelShaderParameters = PixelShader->AllocateAndSetParameters( GraphBuilder, InSourceTexture, #if PLATFORM_MAC StagingTexture #else OutputTexture #endif );
106   Объявляет — FRHIBlendState* BlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
107   Объявляет — FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI();
109   Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("PixelStreamingMediaIOCapture Swizzle"), FScreenPassViewInfo(), #if PLATFORM_MAC StagingViewport, #else OutputViewport, #endif InputViewport, VertexShader, PixelShader, PixelShaderParameters)
124   Ветка препроцессора — #if PLATFORM_MAC
126     Вызывает AddDrawTexturePass( GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), StagingTexture, OutputTexture, FRDGDrawTextureInfo())
136 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("UPixelStreamingMediaIOCapture WriteFence"), ERDGPassFlags::NeverCull, [Fence](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.WriteGPUFence(Fence); })
```

<a id="sym-463277"></a>

## UPixelStreamingMediaIOCapture::OnCustomCapture_RenderingThread::__anon1026684e0102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 139 · function

```
UPixelStreamingMediaIOCapture::OnCustomCapture_RenderingThread::__anon1026684e0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 139–141

```
139 Захват лямбды — [Fence]
140 Вызывает RHICmdList.WriteGPUFence(Fence)
```

<a id="sym-463278"></a>

## UPixelStreamingMediaIOCapture::InitializeCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 145 · function

```
bool UPixelStreamingMediaIOCapture::InitializeCapture()
```

AST · строки 145–154

```
147 Вызывает UE_LOGF(LogPixelStreaming, Log, "Initializing media capture for Pixel Streaming VCam.")
148 Записывает в bViewportResized значение false
149 Записывает в bDoGPUCopy значение true
151 Вызывает SetState(EMediaCaptureState::Capturing)
153 Возвращает true
```

<a id="sym-463279"></a>

## UPixelStreamingMediaIOCapture::StopCaptureImpl

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 156 · function

```
void UPixelStreamingMediaIOCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

AST · строки 156–159

```
157 Пустое тело функции.
```

<a id="sym-463280"></a>

## UPixelStreamingMediaIOCapture::SupportsAnyThreadCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 162 · function

```
bool UPixelStreamingMediaIOCapture::SupportsAnyThreadCapture() const
```

AST · строки 162–168

```
164 Объявляет — EPixelStreamingCodec SelectedCodec = IPixelStreamingModule::Get().GetCodec();
166 Объявляет — bool bForceRenderThread = SelectedCodec == EPixelStreamingCodec::VP8 || SelectedCodec == EPixelStreamingCodec::VP9;
167 Возвращает bForceRenderThread == false
```

<a id="sym-463281"></a>

## UPixelStreamingMediaIOCapture::GetOutputTextureFlags

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 170 · function

```
ETextureCreateFlags UPixelStreamingMediaIOCapture::GetOutputTextureFlags() const
```

AST · строки 170–188

```
172 Ветка препроцессора — #if PLATFORM_MAC
173   Возвращает TexCreate_CPUReadback
174   Ветка препроцессора — #else
175     Объявляет — ETextureCreateFlags Flags = TexCreate_RenderTargetable | TexCreate_UAV;
177     Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
179       Обновляет Flags операцией |= с TexCreate_External
181     Иначе
181       Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D11 || RHIGetInterfaceType() == ERHIInterfaceType::D3D12)
183         Обновляет Flags операцией |= с TexCreate_Shared
186     Возвращает Flags
```

<a id="sym-463282"></a>

## UPixelStreamingMediaIOCapture::WaitForGPU

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 190 · function

```
void UPixelStreamingMediaIOCapture::WaitForGPU(FRHITexture * InRHITexture)
```

AST · строки 190–211

```
192 Объявляет — FGPUFenceRHIRef Fence;
193 Если (!Fences.RemoveAndCopyValue(reinterpret_cast<uintptr_t>(InRHITexture), Fence))
195   Вызывает UE_LOGF(LogPixelStreaming, Error, "UPixelStreamingMediaIOCapture::WaitForGPU: No associating fence!")
196   Завершает вызов без значения
199 Цикл с условием — while (!Fence->Poll())
204   Если (GetState() != EMediaCaptureState::Capturing)
206     Выходит из ближайшего цикла или switch — break;
208   Объявляет — constexpr float SleepTimeSeconds = 50 * 1E-6f;
209   Вызывает FPlatformProcess::SleepNoStats(SleepTimeSeconds)
```

<a id="sym-463283"></a>

## UPixelStreamingMediaIOCapture::PostInitializeCaptureViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 213 · function

```
bool UPixelStreamingMediaIOCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

AST · строки 213–222

```
215 Записывает в SceneViewport значение TWeakPtr<FSceneViewport>(InSceneViewport)
216 Вызывает OnCaptureViewportInitialized.Broadcast()
219 Вызывает InSceneViewport->ViewportResizedEvent.AddUObject(this, &UPixelStreamingMediaIOCapture::ViewportResized)
221 Возвращает true
```

<a id="sym-463284"></a>

## UPixelStreamingMediaIOCapture::ViewportResized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 224 · function

```
void UPixelStreamingMediaIOCapture::ViewportResized(FViewport * Viewport,uint32 ResizeCode)
```

AST · строки 224–245

```
226 Записывает в bViewportResized значение true
229 Если (!CaptureResolution)
231   Завершает вызов без значения
235 Если (Viewport->GetSizeXY() == *CaptureResolution)
237   Завершает вызов без значения
240 Если (GetState() == EMediaCaptureState::Capturing)
242   Вызывает UE_LOGF(LogPixelStreaming, Warning, "Stopping PixelStreaming MediaIO capture because viewport was resized.")
243   Вызывает StopCapture(false)
```

<a id="sym-463285"></a>

## UPixelStreamingMediaIOCapture::HandleCapturedFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 247 · function

```
void UPixelStreamingMediaIOCapture::HandleCapturedFrame(FTextureRHIRef InTexture)
```

AST · строки 247–255

```
249 Объявляет — TSharedPtr<FPixelStreamingVideoInput> VideoInputPtr = VideoInput.Pin();
250 Если (VideoInputPtr)
252   Вызывает UpdateCaptureResolution(InTexture->GetDesc().Extent.X, InTexture->GetDesc().Extent.Y)
253   Вызывает VideoInputPtr->OnFrame(FPixelCaptureInputFrameRHI(InTexture))
```

<a id="sym-463286"></a>

## UPixelStreamingMediaIOCapture::UpdateCaptureResolution

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingMediaIOCapture.cpp, строка 257 · function

```
void UPixelStreamingMediaIOCapture::UpdateCaptureResolution(int32 Width,int32 Height)
```

AST · строки 257–265

```
259 Если (!CaptureResolution)
261   Записывает в CaptureResolution значение MakeUnique<FIntPoint>()
263 Записывает в CaptureResolution->X значение Width
264 Записывает в CaptureResolution->Y значение Height
```

<a id="sym-463287"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 64 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY(LogPixelStreaming)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-463288"></a>

## UE::PixelStreaming::FPixelStreamingModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 76 · function

```
void UE::PixelStreaming::FPixelStreamingModule::StartupModule()
```

AST · строки 76–161

```
78 Ветка препроцессора — #if UE_SERVER
80   Завершает вызов без значения
81   Ветка препроцессора — #else
84     Вызывает Settings::InitialiseSettings()
87     Если (IsRunningCommandlet() && !IsAllowCommandletRendering())
89       Завершает вызов без значения
92     Если (!FSlateApplication::IsInitialized())
94       Завершает вызов без значения
97     Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? RHIGetInterfaceType() : ERHIInterfaceType::Hidden;
99     Если (!(RHIType == ERHIInterfaceType::D3D11 || RHIType == ERHIInterfaceType::D3D12 || RHIType == ERHIInterfaceType::Vulkan || RHIType == ERHIInterfaceType::Metal))
101       Ветка препроцессора — #if !WITH_DEV_AUTOMATION_TESTS
102         Вызывает UE_LOGF(LogPixelStreaming, Warning, "Only D3D11/D3D12/Vulkan/Metal Dynamic RHI is supported. Detected %ls", GDynamicRHI != nullptr ? GDynamicRHI->GetName() : TEXT("[null]"))
104       Завершает вызов без значения
108     Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([this, RHIType]() { // Check to see if we can use the Pixel Streaming plugin on this platform. // If not then we avoid setting up our delegates to prevent access to the plugin. if (!IsPlatformCompatible()) { return; } if (!ensure(GEngine != nullptr)) { return; } // HACK (Luke): Until or if we ever find a workaround for fencing, we need to ensure capture always uses a fence // if we don't then we get frequent and intermittent stuttering as textures are rendered to while being encoded.
			// From testing NVENC + CUDA pathway seems acceptable without a fence in most cases so we use the faster, unsafer path there.
			if (RHIType == ERHIInterfaceType::D3D11 || IsRHIDeviceAMD())
			{
				Settings::CVarPixelStreamingCaptureUseFence.AsVariable()->Set(true);
			}

			FApp::SetUnfocusedVolumeMultiplier(1.0f);

			// Allow Pixel Streaming to broadcast to various delegates bound in the application-specific blueprint.
			UPixelStreamingDelegates::CreateInstance();

			// Ensure we have ImageWrapper loaded, used in Freezeframes
			verify(FModuleManager::Get().LoadModule(FName("ImageWrapper")));

			// We don't want to start immediately streaming in editor if (!GIsEditor) { InitDefaultStreamer(); StartStreaming(); } bModuleReady = true; ReadyEvent.Broadcast(*this); })
148     Вызывает rtc::InitializeSSL()
149     Вызывает RedirectWebRtcLogsToUnreal(rtc::LoggingSeverity::LS_VERBOSE)
150     Вызывает FModuleManager::LoadModuleChecked<FWebSocketsModule>("WebSockets")
153     Записывает в ExternalVideoSourceGroup значение FVideoSourceGroup::Create()
158     Вызывает FStats::Get()
159     Записывает в bStartupCompleted значение true
```

<a id="sym-463289"></a>

## UE::PixelStreaming::FPixelStreamingModule::ShutdownModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 163 · function

```
void UE::PixelStreaming::FPixelStreamingModule::ShutdownModule()
```

AST · строки 163–182

```
165 Если (!bStartupCompleted)
167   Завершает вызов без значения
173 Вызывает Streamers.Empty()
174 Вызывает DefaultStreamer.Reset()
175 Вызывает ExternalVideoSourceGroup->Stop()
177 Вызывает FPixelStreamingPeerConnection::Shutdown()
179 Вызывает rtc::CleanupSSL()
181 Записывает в bStartupCompleted значение false
```

<a id="sym-463290"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 191 · function

```
IPixelStreamingModule * UE::PixelStreaming::FPixelStreamingModule::GetModule()
```

AST · строки 191–203

```
193 Если (PixelStreamingModule)
195   Возвращает PixelStreamingModule
197 Объявляет — IPixelStreamingModule* Module = FModuleManager::Get().LoadModulePtr<IPixelStreamingModule>("PixelStreaming");
198 Если (Module)
200   Записывает в PixelStreamingModule значение Module
202 Возвращает PixelStreamingModule
```

<a id="sym-463291"></a>

## UE::PixelStreaming::FPixelStreamingModule::SetCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 205 · function

```
void UE::PixelStreaming::FPixelStreamingModule::SetCodec(EPixelStreamingCodec Codec)
```

Передаёт управление Settings::SetCodec с аргументами Codec. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает Settings::SetCodec(Codec)
```

<a id="sym-463292"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 210 · function

```
EPixelStreamingCodec UE::PixelStreaming::FPixelStreamingModule::GetCodec() const
```

Возвращает результат Settings::GetSelectedCodec без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает Settings::GetSelectedCodec()
```

<a id="sym-463293"></a>

## UE::PixelStreaming::FPixelStreamingModule::OnReady

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 215 · function

```
IPixelStreamingModule::FReadyEvent & UE::PixelStreaming::FPixelStreamingModule::OnReady()
```

Границы Ctags · строки 215–218

```
217 Возвращает ReadyEvent
```

<a id="sym-463294"></a>

## UE::PixelStreaming::FPixelStreamingModule::IsReady

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 220 · function

```
bool UE::PixelStreaming::FPixelStreamingModule::IsReady()
```

AST · строки 220–223

```
222 Возвращает bModuleReady
```

<a id="sym-463295"></a>

## UE::PixelStreaming::FPixelStreamingModule::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 225 · function

```
bool UE::PixelStreaming::FPixelStreamingModule::StartStreaming()
```

AST · строки 225–234

```
227 Если (DefaultStreamer.IsValid())
229   Вызывает DefaultStreamer->StartStreaming()
230   Возвращает true
233 Возвращает false
```

<a id="sym-463296"></a>

## UE::PixelStreaming::FPixelStreamingModule::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 236 · function

```
void UE::PixelStreaming::FPixelStreamingModule::StopStreaming()
```

AST · строки 236–242

```
238 Если (DefaultStreamer.IsValid())
240   Вызывает DefaultStreamer->StopStreaming()
```

<a id="sym-463297"></a>

## UE::PixelStreaming::FPixelStreamingModule::CreateStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 244 · function

```
TSharedPtr<IPixelStreamingStreamer> UE::PixelStreaming::FPixelStreamingModule::CreateStreamer(const FString & StreamerId)
```

AST · строки 244–278

```
246 Объявляет — TSharedPtr<IPixelStreamingStreamer> ExistingStreamer = FindStreamer(StreamerId);
247 Если (ExistingStreamer)
249   Возвращает ExistingStreamer
252 Объявляет — TSharedPtr<FStreamer> NewStreamer = FStreamer::Create(StreamerId);
254 Объявляет — FScopeLock Lock(&StreamersCS);
255 Вызывает Streamers.Add(StreamerId, NewStreamer)
259 Объявляет — FString SignallingServerURL;
260 Если (!Settings::GetSignallingServerUrl(SignallingServerURL))
263   Объявляет — FString SignallingServerIP;
264   Объявляет — uint16 SignallingServerPort;
265   Если (Settings::GetSignallingServerIP(SignallingServerIP) && Settings::GetSignallingServerPort(SignallingServerPort))
268     Вызывает UE_LOGF(LogPixelStreaming, Warning, "PixelStreamingIP and PixelStreamingPort are deprecated flags. Use PixelStreamingURL instead. eg. -PixelStreamingURL=ws://%ls:%d", *SignallingServerIP, SignallingServerPort)
269     Записывает в SignallingServerURL значение FString::Printf(TEXT("ws://%s:%d"), *SignallingServerIP, SignallingServerPort)
272 Вызывает NewStreamer->SetSignallingServerURL(SignallingServerURL)
275 Вызывает RegisterCustomHandlers(NewStreamer)
277 Возвращает NewStreamer
```

<a id="sym-463298"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetStreamerIds

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 280 · function

```
TArray<FString> UE::PixelStreaming::FPixelStreamingModule::GetStreamerIds()
```

AST · строки 280–286

```
282 Объявляет — TArray<FString> StreamerKeys;
283 Объявляет — FScopeLock Lock(&StreamersCS);
284 Вызывает Streamers.GenerateKeyArray(StreamerKeys)
285 Возвращает StreamerKeys
```

<a id="sym-463299"></a>

## UE::PixelStreaming::FPixelStreamingModule::FindStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 288 · function

```
TSharedPtr<IPixelStreamingStreamer> UE::PixelStreaming::FPixelStreamingModule::FindStreamer(const FString & StreamerId)
```

AST · строки 288–296

```
290 Объявляет — FScopeLock Lock(&StreamersCS);
291 Если (Streamers.Contains(StreamerId))
293   Возвращает Streamers[StreamerId].Pin()
295 Возвращает nullptr
```

<a id="sym-463300"></a>

## UE::PixelStreaming::FPixelStreamingModule::DeleteStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 298 · function

```
TSharedPtr<IPixelStreamingStreamer> UE::PixelStreaming::FPixelStreamingModule::DeleteStreamer(const FString & StreamerId)
```

AST · строки 298–308

```
300 Объявляет — TSharedPtr<IPixelStreamingStreamer> ToBeDeleted;
301 Объявляет — FScopeLock Lock(&StreamersCS);
302 Если (Streamers.Contains(StreamerId))
304   Записывает в ToBeDeleted значение Streamers[StreamerId].Pin()
305   Вызывает Streamers.Remove(StreamerId)
307 Возвращает ToBeDeleted
```

<a id="sym-463301"></a>

## UE::PixelStreaming::FPixelStreamingModule::DeleteStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 310 · function

```
void UE::PixelStreaming::FPixelStreamingModule::DeleteStreamer(TSharedPtr<IPixelStreamingStreamer> ToBeDeleted)
```

AST · строки 310–321

```
312 Объявляет — FScopeLock Lock(&StreamersCS);
313 Перебор — for (auto& [Id, Streamer] : Streamers)
315   Если (Streamer == ToBeDeleted)
317     Вызывает Streamers.Remove(Id)
318     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-463302"></a>

## UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 323 · function

```
void UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceFPS(uint32 InFPS)
```

Передаёт управление ExternalVideoSourceGroup->SetFPS с аргументами InFPS. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает ExternalVideoSourceGroup->SetFPS(InFPS)
```

<a id="sym-463303"></a>

## UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceCoupleFramerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 328 · function

```
void UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceCoupleFramerate(bool bShouldCoupleFPS)
```

Передаёт управление ExternalVideoSourceGroup->SetCoupleFramerate с аргументами bShouldCoupleFPS. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает ExternalVideoSourceGroup->SetCoupleFramerate(bShouldCoupleFPS)
```

<a id="sym-463304"></a>

## UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 333 · function

```
void UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceInput(TSharedPtr<FPixelStreamingVideoInput> InVideoInput)
```

AST · строки 333–337

```
335 Вызывает ExternalVideoSourceGroup->SetVideoInput(InVideoInput)
336 Вызывает ExternalVideoSourceGroup->Start()
```

<a id="sym-463305"></a>

## UE::PixelStreaming::FPixelStreamingModule::CreateExternalVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 339 · function

```
rtc::scoped_refptr<webrtc::VideoTrackSourceInterface> UE::PixelStreaming::FPixelStreamingModule::CreateExternalVideoSource()
```

AST · строки 339–343

```
342 Возвращает ExternalVideoSourceGroup->CreateVideoSource(true, []() { return true; })
```

<a id="sym-463306"></a>

## UE::PixelStreaming::FPixelStreamingModule::CreateExternalVideoSource::__anonabb8d2c80102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 342 · function

```
UE::PixelStreaming::FPixelStreamingModule::CreateExternalVideoSource::__anonabb8d2c80102()
```

Лямбда AST · строки 342–342

```
342 Захват лямбды — []
342 Возвращает true
```

<a id="sym-463307"></a>

## UE::PixelStreaming::FPixelStreamingModule::ReleaseExternalVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 345 · function

```
void UE::PixelStreaming::FPixelStreamingModule::ReleaseExternalVideoSource(const webrtc::VideoTrackSourceInterface * InVideoSource)
```

Передаёт управление ExternalVideoSourceGroup->RemoveVideoSource с аргументами InVideoSource. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает ExternalVideoSourceGroup->RemoveVideoSource(InVideoSource)
```

<a id="sym-463308"></a>

## UE::PixelStreaming::FPixelStreamingModule::AddInputComponent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 350 · function

```
void UE::PixelStreaming::FPixelStreamingModule::AddInputComponent(UPixelStreamingInput * InInputComponent)
```

Передаёт управление InputComponents.Add с аргументами InInputComponent. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает InputComponents.Add(InInputComponent)
```

<a id="sym-463309"></a>

## UE::PixelStreaming::FPixelStreamingModule::RemoveInputComponent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 355 · function

```
void UE::PixelStreaming::FPixelStreamingModule::RemoveInputComponent(UPixelStreamingInput * InInputComponent)
```

Передаёт управление InputComponents.Remove с аргументами InInputComponent. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает InputComponents.Remove(InInputComponent)
```

<a id="sym-463310"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetInputComponents

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 360 · function

```
const TArray<UPixelStreamingInput * > UE::PixelStreaming::FPixelStreamingModule::GetInputComponents()
```

AST · строки 360–363

```
362 Возвращает InputComponents
```

<a id="sym-463311"></a>

## UE::PixelStreaming::FPixelStreamingModule::CreateVideoEncoderFactory

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 365 · function

```
TUniquePtr<webrtc::VideoEncoderFactory> UE::PixelStreaming::FPixelStreamingModule::CreateVideoEncoderFactory()
```

AST · строки 365–368

```
367 Возвращает MakeUnique<FVideoEncoderFactoryLayered>()
```

<a id="sym-463312"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetDefaultStreamerID

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 370 · function

```
FString UE::PixelStreaming::FPixelStreamingModule::GetDefaultStreamerID()
```

Возвращает результат Settings::GetDefaultStreamerID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает Settings::GetDefaultStreamerID()
```

<a id="sym-463313"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetDefaultSignallingURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 375 · function

```
FString UE::PixelStreaming::FPixelStreamingModule::GetDefaultSignallingURL()
```

Возвращает результат Settings::GetDefaultSignallingURL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает Settings::GetDefaultSignallingURL()
```

<a id="sym-463314"></a>

## UE::PixelStreaming::FPixelStreamingModule::ForEachStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 380 · function

```
void UE::PixelStreaming::FPixelStreamingModule::ForEachStreamer(const TFunction<void (TSharedPtr<IPixelStreamingStreamer>)> & Func)
```

AST · строки 380–394

```
382 Объявляет — TSet<FString> KeySet;
384 Объявляет — FScopeLock Lock(&StreamersCS);
385 Вызывает Streamers.GetKeys(KeySet)
387 Перебор — for (auto&& StreamerId : KeySet)
389   Если (TSharedPtr<IPixelStreamingStreamer> Streamer = FindStreamer(StreamerId))
391     Вызывает Func(Streamer)
```

<a id="sym-463315"></a>

## UE::PixelStreaming::FPixelStreamingModule::InitDefaultStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 400 · function

```
void UE::PixelStreaming::FPixelStreamingModule::InitDefaultStreamer()
```

AST · строки 400–446

```
402 Вызывает UE_LOGF(LogPixelStreaming, Log, "PixelStreaming streamer ID: %ls", *Settings::GetDefaultStreamerID())
404 Записывает в DefaultStreamer значение CreateStreamer(Settings::GetDefaultStreamerID())
406 Если (!GIsEditor)
409   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine); GameEngine != nullptr)
411     Объявляет — TSharedPtr<SWindow> TargetWindow = GameEngine->GameViewport ? GameEngine->GameViewport->GetWindow() : nullptr;
412     Если (!TargetWindow.IsValid())
414       Записывает в TargetWindow значение GameEngine->GameViewportWindow.Pin()
417     Если (TargetWindow.IsValid())
419       Вызывает DefaultStreamer->SetTargetWindow(TargetWindow)
421     Иначе
423       Вызывает UE_LOGF(LogPixelStreaming, Error, "Cannot set target window - target window is not valid.")
427   Иначе
429     Вызывает UE_LOGF(LogPixelStreaming, Error, "Cannot set target window - GEngine is not valid.")
433 Если (!DefaultStreamer->GetSignallingServerURL().IsEmpty())
437   Если (Settings::CVarPixelStreamingUseMediaCapture.GetValueOnAnyThread())
439     Вызывает DefaultStreamer->SetVideoInput(FPixelStreamingVideoInputMediaCapture::CreateActiveViewportCapture())
441   Иначе
443     Вызывает DefaultStreamer->SetVideoInput(FPixelStreamingVideoInputBackBuffer::Create())
```

<a id="sym-463316"></a>

## UE::PixelStreaming::FPixelStreamingModule::IsPlatformCompatible

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 448 · function

```
bool UE::PixelStreaming::FPixelStreamingModule::IsPlatformCompatible() const
```

AST · строки 448–474

```
450 Объявляет — bool bCompatible = true;
452 Ветка препроцессора — #if PLATFORM_WINDOWS
453   Объявляет — bool bWin8OrHigher = IsWindows8OrGreater();
454   Если (!bWin8OrHigher)
456     Объявляет — FString ErrorString(TEXT("Failed to initialize Pixel Streaming plugin because minimum requirement is Windows 8"));
457     Объявляет — FText ErrorText = FText::FromString(ErrorString);
458     Объявляет — FText TitleText = FText::FromString(TEXT("Pixel Streaming Plugin"));
459     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorText, TitleText)
460     Вызывает UE_LOGF(LogPixelStreaming, Error, "%ls", *ErrorString)
461     Записывает в bCompatible значение false
465 Если ((Settings::CVarPixelStreamingEncoderCodec.GetValueOnAnyThread() == "H264" && !IsEncoderSupported<FVideoEncoderConfigH264>()) || (Settings::CVarPixelStreamingEncoderCodec.GetValueOnAnyThread() == "AV1" && !IsEncoderSupported<FVideoEncoderConfigAV1>()))
468   Вызывает UE_LOGF(LogPixelStreaming, Warning, "Could not setup hardware encoder. This is usually a driver issue or hardware limitation, try reinstalling your drivers.")
469   Вызывает UE_LOGF(LogPixelStreaming, Warning, "Falling back to VP8 software video encoding.")
470   Вызывает Settings::CVarPixelStreamingEncoderCodec.AsVariable()->Set(TEXT("VP8"), ECVF_SetByCommandline)
473 Возвращает bCompatible
```

<a id="sym-463317"></a>

## UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 476 · function

```
void UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

AST · строки 476–530

```
478 Если (TSharedPtr<IPixelStreamingInputHandler> InputHandler = Streamer->GetInputHandler().Pin())
481   Вызывает InputHandler->SetCommandHandler(TEXT("Encoder.MinQP"), [](FString PlayerId, FString Descriptor, FString MinQPString) { int MinQP = FCString::Atoi(*MinQPString); UE::PixelStreaming::Settings::CVarPixelStreamingEncoderMinQP->Set(MinQP, ECVF_SetByCommandline); })
487   Вызывает InputHandler->SetCommandHandler(TEXT("Encoder.MaxQP"), [](FString PlayerId, FString Descriptor, FString MaxQPString) { int MaxQP = FCString::Atoi(*MaxQPString); UE::PixelStreaming::Settings::CVarPixelStreamingEncoderMaxQP->Set(MaxQP, ECVF_SetByCommandline); })
493   Вызывает InputHandler->SetCommandHandler(TEXT("WebRTC.Fps"), [](FString PlayerId, FString Descriptor, FString FPSString) { int FPS = FCString::Atoi(*FPSString); UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCFps->Set(FPS, ECVF_SetByCommandline); })
499   Вызывает InputHandler->SetCommandHandler(TEXT("WebRTC.MinBitrate"), [InputHandler](FString PlayerId, FString Descriptor, FString MinBitrateString) { if (InputHandler->IsElevated(PlayerId)) { int MinBitrate = FCString::Atoi(*MinBitrateString); UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCMinBitrate->Set(MinBitrate, ECVF_SetByCommandline); } })
508   Вызывает InputHandler->SetCommandHandler(TEXT("WebRTC.MaxBitrate"), [InputHandler](FString PlayerId, FString Descriptor, FString MaxBitrateString) { if (InputHandler->IsElevated(PlayerId)) { int MaxBitrate = FCString::Atoi(*MaxBitrateString); UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCMaxBitrate->Set(MaxBitrate, ECVF_SetByCommandline); } })
516   Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("UIInteraction", FPixelStreamingInputMessage(50))
517   Вызывает InputHandler->RegisterMessageHandler("UIInteraction", [this](FString PlayerId, FMemoryReader Ar) { HandleUIInteraction(Ar); })
520   Объявляет — TWeakPtr<IPixelStreamingStreamer> WeakStreamer = Streamer;
521   Вызывает InputHandler->OnSendMessage.AddLambda([WeakStreamer](FString MessageName, FMemoryReader Ar) { if (TSharedPtr<IPixelStreamingStreamer> Streamer = WeakStreamer.Pin()) { FString Descriptor; Ar << Descriptor; Streamer->SendPlayerMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find(MessageName)->GetID(), Descriptor); } })
```

<a id="sym-463318"></a>

## UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 481 · function

```
UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80202(FString PlayerId, FString Descriptor, FString MinQPString)
```

Лямбда AST · строки 481–484

```
481 Захват лямбды — []
482 Объявляет — int MinQP = FCString::Atoi(*MinQPString);
483 Вызывает UE::PixelStreaming::Settings::CVarPixelStreamingEncoderMinQP->Set(MinQP, ECVF_SetByCommandline)
```

<a id="sym-463319"></a>

## UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 487 · function

```
UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80302(FString PlayerId, FString Descriptor, FString MaxQPString)
```

Лямбда AST · строки 487–490

```
487 Захват лямбды — []
488 Объявляет — int MaxQP = FCString::Atoi(*MaxQPString);
489 Вызывает UE::PixelStreaming::Settings::CVarPixelStreamingEncoderMaxQP->Set(MaxQP, ECVF_SetByCommandline)
```

<a id="sym-463320"></a>

## UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 493 · function

```
UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80402(FString PlayerId, FString Descriptor, FString FPSString)
```

Лямбда AST · строки 493–496

```
493 Захват лямбды — []
494 Объявляет — int FPS = FCString::Atoi(*FPSString);
495 Вызывает UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCFps->Set(FPS, ECVF_SetByCommandline)
```

<a id="sym-463321"></a>

## UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 499 · function

```
UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80502(FString PlayerId, FString Descriptor, FString MinBitrateString)
```

Лямбда AST · строки 499–505

```
499 Захват лямбды — [InputHandler]
500 Если (InputHandler->IsElevated(PlayerId))
502   Объявляет — int MinBitrate = FCString::Atoi(*MinBitrateString);
503   Вызывает UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCMinBitrate->Set(MinBitrate, ECVF_SetByCommandline)
```

<a id="sym-463322"></a>

## UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80602

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 508 · function

```
UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80602(FString PlayerId, FString Descriptor, FString MaxBitrateString)
```

Лямбда AST · строки 508–514

```
508 Захват лямбды — [InputHandler]
509 Если (InputHandler->IsElevated(PlayerId))
511   Объявляет — int MaxBitrate = FCString::Atoi(*MaxBitrateString);
512   Вызывает UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCMaxBitrate->Set(MaxBitrate, ECVF_SetByCommandline)
```

<a id="sym-463323"></a>

## UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80702

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 517 · function

```
UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80702(FString PlayerId, FMemoryReader Ar)
```

Лямбда AST · строки 517–517

```
517 Захват лямбды — [this]
517 Вызывает HandleUIInteraction(Ar)
```

<a id="sym-463324"></a>

## UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80802

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 521 · function

```
UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers::__anonabb8d2c80802(FString MessageName, FMemoryReader Ar)
```

Лямбда AST · строки 521–528

```
521 Захват лямбды — [WeakStreamer]
522 Если (TSharedPtr<IPixelStreamingStreamer> Streamer = WeakStreamer.Pin())
524   Объявляет — FString Descriptor;
525   Операция — Ar << Descriptor
526   Вызывает Streamer->SendPlayerMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find(MessageName)->GetID(), Descriptor)
```

<a id="sym-463325"></a>

## UE::PixelStreaming::FPixelStreamingModule::HandleUIInteraction

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.cpp, строка 532 · function

```
void UE::PixelStreaming::FPixelStreamingModule::HandleUIInteraction(FMemoryReader Ar)
```

AST · строки 532–545

```
534 Объявляет — FString Res;
535 Вызывает Res.GetCharArray().SetNumUninitialized(Ar.TotalSize() / 2 + 1)
536 Вызывает Ar.Serialize(Res.GetCharArray().GetData(), Ar.TotalSize())
538 Объявляет — FString Descriptor = Res.Mid(1);
540 Вызывает UE_LOGF(LogPixelStreaming, Verbose, "UIInteraction: %ls", *Descriptor)
541 Перебор — for (UPixelStreamingInput* InputComponent : InputComponents)
543   Вызывает InputComponent->OnInputEvent.Broadcast(Descriptor)
```

<a id="sym-463326"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 25 · prototype

```
IPixelStreamingModule * UE::PixelStreaming::FPixelStreamingModule::GetModule()
```

[Разбор связанной реализации](symbols-0464.md#sym-463290)

<a id="sym-463327"></a>

## UE::PixelStreaming::FPixelStreamingModule::SetCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 28 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::SetCodec(EPixelStreamingCodec Codec)
```

[Разбор связанной реализации](symbols-0464.md#sym-463291)

Комментарий исходника

```
IPixelStreamingModule implementation
```

<a id="sym-463328"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 29 · prototype

```
EPixelStreamingCodec UE::PixelStreaming::FPixelStreamingModule::GetCodec() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463292)

<a id="sym-463329"></a>

## UE::PixelStreaming::FPixelStreamingModule::OnReady

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 30 · prototype

```
FReadyEvent & UE::PixelStreaming::FPixelStreamingModule::OnReady()
```

[Разбор связанной реализации](symbols-0464.md#sym-463293)

<a id="sym-463330"></a>

## UE::PixelStreaming::FPixelStreamingModule::IsReady

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 31 · prototype

```
bool UE::PixelStreaming::FPixelStreamingModule::IsReady()
```

[Разбор связанной реализации](symbols-0464.md#sym-463294)

<a id="sym-463331"></a>

## UE::PixelStreaming::FPixelStreamingModule::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 32 · prototype

```
bool UE::PixelStreaming::FPixelStreamingModule::StartStreaming()
```

[Разбор связанной реализации](symbols-0464.md#sym-463295)

<a id="sym-463332"></a>

## UE::PixelStreaming::FPixelStreamingModule::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 33 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::StopStreaming()
```

[Разбор связанной реализации](symbols-0464.md#sym-463296)

<a id="sym-463333"></a>

## UE::PixelStreaming::FPixelStreamingModule::CreateStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 34 · prototype

```
TSharedPtr<IPixelStreamingStreamer> UE::PixelStreaming::FPixelStreamingModule::CreateStreamer(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463297)

<a id="sym-463334"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetStreamerIds

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 35 · prototype

```
TArray<FString> UE::PixelStreaming::FPixelStreamingModule::GetStreamerIds()
```

[Разбор связанной реализации](symbols-0464.md#sym-463298)

<a id="sym-463335"></a>

## UE::PixelStreaming::FPixelStreamingModule::FindStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 36 · prototype

```
TSharedPtr<IPixelStreamingStreamer> UE::PixelStreaming::FPixelStreamingModule::FindStreamer(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463299)

<a id="sym-463336"></a>

## UE::PixelStreaming::FPixelStreamingModule::DeleteStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 37 · prototype

```
TSharedPtr<IPixelStreamingStreamer> UE::PixelStreaming::FPixelStreamingModule::DeleteStreamer(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463300)

<a id="sym-463337"></a>

## UE::PixelStreaming::FPixelStreamingModule::DeleteStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 38 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::DeleteStreamer(TSharedPtr<IPixelStreamingStreamer> ToBeDeleted)
```

[Разбор связанной реализации](symbols-0464.md#sym-463301)

<a id="sym-463338"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetDefaultStreamerID

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 39 · prototype

```
FString UE::PixelStreaming::FPixelStreamingModule::GetDefaultStreamerID()
```

[Разбор связанной реализации](symbols-0464.md#sym-463312)

<a id="sym-463339"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetDefaultSignallingURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 40 · prototype

```
FString UE::PixelStreaming::FPixelStreamingModule::GetDefaultSignallingURL()
```

[Разбор связанной реализации](symbols-0464.md#sym-463313)

<a id="sym-463340"></a>

## UE::PixelStreaming::FPixelStreamingModule::AddInputComponent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 43 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::AddInputComponent(UPixelStreamingInput * InInputComponent)
```

[Разбор связанной реализации](symbols-0464.md#sym-463308)

Комментарий исходника

```
These are staying on the module at the moment as theres no way of the BPs knowing which streamer they are relevant to
```

<a id="sym-463341"></a>

## UE::PixelStreaming::FPixelStreamingModule::RemoveInputComponent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 44 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::RemoveInputComponent(UPixelStreamingInput * InInputComponent)
```

[Разбор связанной реализации](symbols-0464.md#sym-463309)

<a id="sym-463342"></a>

## UE::PixelStreaming::FPixelStreamingModule::GetInputComponents

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 45 · prototype

```
const TArray<UPixelStreamingInput * > UE::PixelStreaming::FPixelStreamingModule::GetInputComponents()
```

[Разбор связанной реализации](symbols-0464.md#sym-463310)

<a id="sym-463343"></a>

## UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 47 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceFPS(uint32 InFPS)
```

[Разбор связанной реализации](symbols-0464.md#sym-463302)

Комментарий исходника

```
Don't delete, is used externally to PS
```

<a id="sym-463344"></a>

## UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceCoupleFramerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 48 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceCoupleFramerate(bool bShouldCoupleFPS)
```

[Разбор связанной реализации](symbols-0464.md#sym-463303)

<a id="sym-463345"></a>

## UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 49 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::SetExternalVideoSourceInput(TSharedPtr<FPixelStreamingVideoInput> InVideoInput)
```

[Разбор связанной реализации](symbols-0464.md#sym-463304)

<a id="sym-463346"></a>

## UE::PixelStreaming::FPixelStreamingModule::CreateExternalVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 50 · prototype

```
rtc::scoped_refptr<webrtc::VideoTrackSourceInterface> UE::PixelStreaming::FPixelStreamingModule::CreateExternalVideoSource()
```

[Разбор связанной реализации](symbols-0464.md#sym-463305)

<a id="sym-463347"></a>

## UE::PixelStreaming::FPixelStreamingModule::ReleaseExternalVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 51 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::ReleaseExternalVideoSource(const webrtc::VideoTrackSourceInterface * InVideoSource)
```

[Разбор связанной реализации](symbols-0464.md#sym-463307)

<a id="sym-463348"></a>

## UE::PixelStreaming::FPixelStreamingModule::CreateVideoEncoderFactory

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 52 · prototype

```
TUniquePtr<webrtc::VideoEncoderFactory> UE::PixelStreaming::FPixelStreamingModule::CreateVideoEncoderFactory()
```

[Разбор связанной реализации](symbols-0464.md#sym-463311)

<a id="sym-463349"></a>

## UE::PixelStreaming::FPixelStreamingModule::ForEachStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 53 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::ForEachStreamer(const TFunction<void (TSharedPtr<IPixelStreamingStreamer>)> & Func)
```

[Разбор связанной реализации](symbols-0464.md#sym-463314)

<a id="sym-463350"></a>

## UE::PixelStreaming::FPixelStreamingModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 58 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0464.md#sym-463288)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-463351"></a>

## UE::PixelStreaming::FPixelStreamingModule::ShutdownModule

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 59 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0464.md#sym-463289)

<a id="sym-463352"></a>

## UE::PixelStreaming::FPixelStreamingModule::InitDefaultStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 63 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::InitDefaultStreamer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463315)

Комментарий исходника

```
Own methods
```

<a id="sym-463353"></a>

## UE::PixelStreaming::FPixelStreamingModule::IsPlatformCompatible

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 64 · prototype

```
bool UE::PixelStreaming::FPixelStreamingModule::IsPlatformCompatible() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463316)

<a id="sym-463354"></a>

## UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 65 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::RegisterCustomHandlers(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

[Разбор связанной реализации](symbols-0464.md#sym-463317)

<a id="sym-463355"></a>

## UE::PixelStreaming::FPixelStreamingModule::HandleUIInteraction

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingModule.h, строка 66 · prototype

```
void UE::PixelStreaming::FPixelStreamingModule::HandleUIInteraction(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0464.md#sym-463325)

<a id="sym-463356"></a>

## __anon52814a5e0111::CreateRTPEncodingParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 28 · function

```
std::vector<webrtc::RtpEncodingParameters> __anon52814a5e0111::CreateRTPEncodingParams(bool IsSFU)
```

AST · строки 28–90

```
30 Объявляет — std::vector<webrtc::RtpEncodingParameters> EncodingParams;
32 Если (IsSFU && Settings::SimulcastParameters.Layers.Num() > 0)
34   Операция — using FLayer = FPixelStreamingSimulcastParameters::FPixelStreamingSimulcastLayer;
37   Объявляет — TArray<FLayer*> SortedLayers;
38   Перебор — for (FLayer& Layer : Settings::SimulcastParameters.Layers)
40     Вызывает SortedLayers.Add(&Layer)
43   Вызывает SortedLayers.Sort([](const FLayer& LayerA, const FLayer& LayerB) { return LayerA.Scaling > LayerB.Scaling; })
45   Объявляет — const int LayerCount = SortedLayers.Num();
46   Цикл — for (int i = 0; i < LayerCount; ++i)
48     Объявляет — const FLayer* SimulcastLayer = SortedLayers[i];
49     Объявляет — webrtc::RtpEncodingParameters LayerEncoding{};
50     Записывает в LayerEncoding.rid значение TCHAR_TO_UTF8(*(FString("simulcast") + FString::FromInt(LayerCount - i)))
51     Объявляет — int minBps, maxBps;
52     Записывает в minBps значение SimulcastLayer->MinBitrate
53     Записывает в maxBps значение FMath::Max(minBps, SimulcastLayer->MaxBitrate)
54     Записывает в LayerEncoding.min_bitrate_bps значение minBps
55     Записывает в LayerEncoding.max_bitrate_bps значение maxBps
56     Записывает в LayerEncoding.scale_resolution_down_by значение SimulcastLayer->Scaling
62     Записывает в LayerEncoding.max_framerate значение Settings::CVarPixelStreamingWebRTCFps.GetValueOnAnyThread()
63     Вызывает EncodingParams.push_back(LayerEncoding)
66 Иначе
68   Объявляет — webrtc::RtpEncodingParameters Encoding{};
69   Записывает в Encoding.rid значение "base"
71   Объявляет — int MinBps, MaxBps;
72   Записывает в MinBps значение Settings::CVarPixelStreamingWebRTCMinBitrate.GetValueOnAnyThread()
73   Записывает в MaxBps значение Settings::CVarPixelStreamingWebRTCMaxBitrate.GetValueOnAnyThread()
74   Если (MinBps > MaxBps)
76     Записывает в MaxBps значение MinBps
78     Вызывает Settings::CVarPixelStreamingWebRTCMinBitrate->Set(MinBps, ECVF_SetByCode)
79     Вызывает Settings::CVarPixelStreamingWebRTCMaxBitrate->Set(MaxBps, ECVF_SetByCode)
81   Записывает в Encoding.max_bitrate_bps значение MaxBps
82   Записывает в Encoding.min_bitrate_bps значение MinBps
83   Записывает в Encoding.max_framerate значение Settings::CVarPixelStreamingWebRTCFps.GetValueOnAnyThread()
84   Вызывает Encoding.scale_resolution_down_by.reset()
85   Записывает в Encoding.network_priority значение webrtc::Priority::kHigh
86   Вызывает EncodingParams.push_back(Encoding)
89 Возвращает EncodingParams
```

<a id="sym-463357"></a>

## __anon52814a5e0111::CreateRTPEncodingParams::__anon52814a5e0202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 43 · function

```
__anon52814a5e0111::CreateRTPEncodingParams::__anon52814a5e0202(const FLayer& LayerA, const FLayer& LayerB)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Возвращает LayerA.Scaling > LayerB.Scaling
```

<a id="sym-463358"></a>

## __anon52814a5e0111::GetAudioStreamID

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 92 · function

```
std::string __anon52814a5e0111::GetAudioStreamID()
```

AST · строки 92–96

```
94 Объявляет — const bool bSyncVideoAndAudio = !Settings::CVarPixelStreamingWebRTCDisableAudioSync.GetValueOnAnyThread();
95 Возвращает bSyncVideoAndAudio ? "pixelstreaming_av_stream_id" : "pixelstreaming_audio_stream_id"
```

<a id="sym-463359"></a>

## __anon52814a5e0111::GetVideoStreamID

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 98 · function

```
std::string __anon52814a5e0111::GetVideoStreamID()
```

AST · строки 98–102

```
100 Объявляет — const bool bSyncVideoAndAudio = !Settings::CVarPixelStreamingWebRTCDisableAudioSync.GetValueOnAnyThread();
101 Возвращает bSyncVideoAndAudio ? "pixelstreaming_av_stream_id" : "pixelstreaming_video_stream_id"
```

<a id="sym-463360"></a>

## __anon52814a5e0111::ExtractVideoCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 104 · function

```
EPixelStreamingCodec __anon52814a5e0111::ExtractVideoCodec(cricket::SessionDescription * SessionDescription)
```

AST · строки 104–138

```
106 Объявляет — std::vector<cricket::ContentInfo>& ContentInfos = SessionDescription->contents();
107 Перебор — for (cricket::ContentInfo& ContentInfo : ContentInfos)
109   Объявляет — cricket::MediaContentDescription* MediaDescription = ContentInfo.media_description();
110   Объявляет — cricket::MediaType MediaType = MediaDescription->type();
112   Если (MediaDescription->type() == cricket::MediaType::MEDIA_TYPE_VIDEO)
114     Объявляет — cricket::VideoContentDescription* VideoDescription = MediaDescription->as_video();
115     Объявляет — std::vector<cricket::VideoCodec> CodecsCopy = VideoDescription->codecs();
116     Перебор — for (cricket::VideoCodec& Codec : CodecsCopy)
118       Если (absl::EqualsIgnoreCase(Codec.name, cricket::kVp8CodecName))
120         Возвращает EPixelStreamingCodec::VP8
122       Иначе
122         Если (absl::EqualsIgnoreCase(Codec.name, cricket::kVp9CodecName))
124           Возвращает EPixelStreamingCodec::VP9
126         Иначе
126           Если (absl::EqualsIgnoreCase(Codec.name, cricket::kAv1CodecName))
128             Возвращает EPixelStreamingCodec::AV1
130           Иначе
130             Если (absl::EqualsIgnoreCase(Codec.name, cricket::kH264CodecName))
132               Возвращает EPixelStreamingCodec::H264
137 Возвращает EPixelStreamingCodec::Invalid
```

<a id="sym-463361"></a>

## __anon52814a5e0111::MungeLocalSDP

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 140 · function

```
void __anon52814a5e0111::MungeLocalSDP(cricket::SessionDescription * SessionDescription)
```

AST · строки 140–178

```
142 Объявляет — std::vector<cricket::ContentInfo>& ContentInfos = SessionDescription->contents();
143 Перебор — for (cricket::ContentInfo& ContentInfo : ContentInfos)
145   Объявляет — cricket::MediaContentDescription* MediaDescription = ContentInfo.media_description();
146   Объявляет — cricket::MediaType MediaType = MediaDescription->type();
148   Если (MediaDescription->type() == cricket::MediaType::MEDIA_TYPE_VIDEO)
152   Иначе
152     Если (MediaDescription->type() == cricket::MediaType::MEDIA_TYPE_AUDIO)
154       Объявляет — cricket::AudioContentDescription* AudioDescription = MediaDescription->as_audio();
155       Если (AudioDescription == nullptr)
157         Переходит к следующей итерации — continue;
159       Объявляет — std::vector<cricket::AudioCodec> CodecsCopy = AudioDescription->codecs();
160       Перебор — for (cricket::AudioCodec& Codec : CodecsCopy)
162         Если (Codec.name == "opus")
164           Вызывает Codec.SetParam(cricket::kCodecParamPTime, "20")
165           Вызывает Codec.SetParam(cricket::kCodecParamMaxPTime, "120")
166           Вызывает Codec.SetParam(cricket::kCodecParamMinPTime, "3")
167           Вызывает Codec.SetParam(cricket::kCodecParamSPropStereo, "1")
168           Вызывает Codec.SetParam(cricket::kCodecParamStereo, "1")
169           Вызывает Codec.SetParam(cricket::kCodecParamUseInbandFec, "1")
170           Вызывает Codec.SetParam(cricket::kCodecParamUseDtx, "0")
171           Вызывает Codec.SetParam(cricket::kCodecParamMaxAverageBitrate, "510000")
172           Вызывает Codec.SetParam(cricket::kCodecParamMaxPlaybackRate, "48000")
175       Вызывает AudioDescription->set_codecs(CodecsCopy)
```

<a id="sym-463362"></a>

## __anon52814a5e0111::MungeRemoteSDP

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 180 · function

```
void __anon52814a5e0111::MungeRemoteSDP(cricket::SessionDescription * RemoteDescription)
```

AST · строки 180–202

```
183 Объявляет — std::vector<cricket::ContentInfo>& ContentInfos = RemoteDescription->contents();
184 Перебор — for (cricket::ContentInfo& Content : ContentInfos)
186   Объявляет — cricket::MediaContentDescription* MediaDescription = Content.media_description();
187   Если (MediaDescription->type() == cricket::MediaType::MEDIA_TYPE_VIDEO)
189     Объявляет — cricket::VideoContentDescription* VideoDescription = MediaDescription->as_video();
191     Объявляет — std::vector<cricket::VideoCodec> CodecsCopy = VideoDescription->codecs();
192     Перебор — for (cricket::VideoCodec& Codec : CodecsCopy)
195       Вызывает Codec.SetParam(cricket::kCodecParamMinBitrate, Settings::CVarPixelStreamingWebRTCMinBitrate.GetValueOnAnyThread() / 1000)
196       Вызывает Codec.SetParam(cricket::kCodecParamStartBitrate, Settings::CVarPixelStreamingWebRTCStartBitrate.GetValueOnAnyThread() / 1000)
197       Вызывает Codec.SetParam(cricket::kCodecParamMaxBitrate, Settings::CVarPixelStreamingWebRTCMaxBitrate.GetValueOnAnyThread() / 1000)
199     Вызывает VideoDescription->set_codecs(CodecsCopy)
```

<a id="sym-463363"></a>

## __anon52814a5e0111::SetTransceiverDirection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 204 · function

```
void __anon52814a5e0111::SetTransceiverDirection(webrtc::RtpTransceiverInterface & InTransceiver,webrtc::RtpTransceiverDirection InDirection)
```

AST · строки 204–208

```
206 Объявляет — webrtc::RTCError Result = InTransceiver.SetDirectionWithError(InDirection);
207 Вызывает checkf(Result.ok(), TEXT("Failed to add Video transceiver to PeerConnection. Msg=%s"), *FString(Result.message()))
```

<a id="sym-463364"></a>

## FPeerWebRTCStatsSource::FPeerWebRTCStatsSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 215 · function

```
FPeerWebRTCStatsSource::FPeerWebRTCStatsSource(rtc::scoped_refptr<webrtc::PeerConnectionInterface> InPC,rtc::scoped_refptr<webrtc::RTCStatsCollectorCallback> InCallback)
```

AST · строки 215–219

```
216 Инициализирует — : PeerConnection(InPC) , WebRTCStatsCallback(InCallback)
218 Пустое тело функции.
```

<a id="sym-463365"></a>

## FPeerWebRTCStatsSource::BindToStatsPollEvent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 221 · function

```
void FPeerWebRTCStatsSource::BindToStatsPollEvent()
```

AST · строки 221–227

```
223 Если (UE::PixelStreaming::FStats* PSStats = UE::PixelStreaming::FStats::Get())
225   Записывает в Handle значение PSStats->OnStatsPolled.AddSP(this, &FPeerWebRTCStatsSource::PollStats)
```

<a id="sym-463366"></a>

## FPeerWebRTCStatsSource::~FPeerWebRTCStatsSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 229 · function

```
FPeerWebRTCStatsSource::~FPeerWebRTCStatsSource()
```

AST · строки 229–235

```
231 Если (UE::PixelStreaming::FStats* PSStats = UE::PixelStreaming::FStats::Get())
233   Вызывает PSStats->OnStatsPolled.Remove(Handle)
```

<a id="sym-463367"></a>

## FPeerWebRTCStatsSource::PollStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 237 · function

```
void FPeerWebRTCStatsSource::PollStats() const
```

AST · строки 237–246

```
239 Если (PeerConnection && WebRTCStatsCallback)
244   Вызывает PeerConnection->GetStats(WebRTCStatsCallback.get())
```

<a id="sym-463368"></a>

## FPixelStreamingPeerConnection::FPixelStreamingPeerConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 261 · prototype

```
FPixelStreamingPeerConnection::FPixelStreamingPeerConnection()
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463369"></a>

## FPixelStreamingPeerConnection::~FPixelStreamingPeerConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 263 · function

```
FPixelStreamingPeerConnection::~FPixelStreamingPeerConnection()
```

AST · строки 263–297

```
266 Записывает в bIsDestroying значение true
269 Если (PeerConnection)
271   Перебор — for (auto& Transceiver : PeerConnection->GetTransceivers())
273     Если (AudioSink && Transceiver->media_type() == cricket::MediaType::MEDIA_TYPE_AUDIO)
275       Если (rtc::scoped_refptr<webrtc::RtpReceiverInterface> Receiver = Transceiver->receiver())
277         Если (rtc::scoped_refptr<webrtc::MediaStreamTrackInterface> Track = Receiver->track())
279           Объявляет — webrtc::AudioTrackInterface* AudioTrack = static_cast<webrtc::AudioTrackInterface*>(Track.get());
280           Вызывает AudioTrack->RemoveSink(AudioSink.Get())
284     Иначе
284       Если (VideoSink && Transceiver->media_type() == cricket::MediaType::MEDIA_TYPE_VIDEO)
286         Если (rtc::scoped_refptr<webrtc::RtpReceiverInterface> Receiver = Transceiver->receiver())
288           Если (rtc::scoped_refptr<webrtc::MediaStreamTrackInterface> Track = Receiver->track())
290             Объявляет — webrtc::VideoTrackInterface* VideoTrack = static_cast<webrtc::VideoTrackInterface*>(Track.get());
291             Вызывает VideoTrack->RemoveSink(VideoSink)
```

<a id="sym-463370"></a>

## FPixelStreamingPeerConnection::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 299 · function

```
TUniquePtr<FPixelStreamingPeerConnection> FPixelStreamingPeerConnection::Create(const FRTCConfig & RTCConfig,bool IsSFU)
```

AST · строки 299–321

```
301 Если (!PeerConnectionFactory)
303   Вызывает CreatePeerConnectionFactory()
306 Объявляет — TUniquePtr<FPixelStreamingPeerConnection> NewPeerConnection = TUniquePtr<FPixelStreamingPeerConnection>(new FPixelStreamingPeerConnection());
307 Записывает в NewPeerConnection->IsSFU значение IsSFU
309 Объявляет — webrtc::RTCErrorOr<rtc::scoped_refptr<webrtc::PeerConnectionInterface>> Result = PeerConnectionFactory->CreatePeerConnectionOrError(RTCConfig, webrtc::PeerConnectionDependencies(NewPeerConnection.Get()));
310 Вызывает checkf(Result.ok(), TEXT("Failed to create Peer Connection. Msg=%s"), *FString(Result.error().message()))
311 Записывает в NewPeerConnection->PeerConnection значение Result.MoveValue()
314 Объявляет — webrtc::BitrateSettings BitrateSettings;
315 Записывает в BitrateSettings.min_bitrate_bps значение Settings::CVarPixelStreamingWebRTCMinBitrate.GetValueOnAnyThread()
316 Записывает в BitrateSettings.max_bitrate_bps значение Settings::CVarPixelStreamingWebRTCMaxBitrate.GetValueOnAnyThread()
317 Записывает в BitrateSettings.start_bitrate_bps значение Settings::CVarPixelStreamingWebRTCStartBitrate.GetValueOnAnyThread()
318 Вызывает NewPeerConnection->PeerConnection->SetBitrate(BitrateSettings)
320 Возвращает NewPeerConnection
```

<a id="sym-463371"></a>

## FPixelStreamingPeerConnection::Shutdown

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 323 · function

```
void FPixelStreamingPeerConnection::Shutdown()
```

AST · строки 323–337

```
325 Записывает в PeerConnectionFactory значение nullptr
326 Если (SignallingThread)
328   Вызывает SignallingThread->Stop()
330 Записывает в SignallingThread значение nullptr
332 Если (AudioMixer)
334   Вызывает AudioMixer->StopMixing()
336 Записывает в AudioMixer значение nullptr
```

<a id="sym-463372"></a>

## FPixelStreamingPeerConnection::CreateOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 339 · function

```
void FPixelStreamingPeerConnection::CreateOffer(EReceiveMediaOption ReceiveOption,const SDPCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

Передаёт управление CreateSDP с аргументами ESDPType::Offer, ReceiveOption, SuccessCallback, ErrorCallback. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает CreateSDP(ESDPType::Offer, ReceiveOption, SuccessCallback, ErrorCallback)
```

<a id="sym-463373"></a>

## FPixelStreamingPeerConnection::CreateAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 344 · function

```
void FPixelStreamingPeerConnection::CreateAnswer(EReceiveMediaOption ReceiveOption,const SDPCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

Передаёт управление CreateSDP с аргументами ESDPType::Answer, ReceiveOption, SuccessCallback, ErrorCallback. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает CreateSDP(ESDPType::Answer, ReceiveOption, SuccessCallback, ErrorCallback)
```

<a id="sym-463374"></a>

## FPixelStreamingPeerConnection::ReceiveOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 349 · function

```
void FPixelStreamingPeerConnection::ReceiveOffer(const FString & Sdp,const VoidCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

AST · строки 349–367

```
351 Вызывает RefreshStreamBitrate()
353 Объявляет — webrtc::SdpParseError Error;
354 Объявляет — std::unique_ptr<webrtc::SessionDescriptionInterface> SessionDesc = webrtc::CreateSessionDescription(webrtc::SdpType::kOffer, UE::PixelStreaming::ToString(Sdp), &Error);
355 Если (SessionDesc)
357   Вызывает SetRemoteDescription(SessionDesc.release(), SuccessCallback, ErrorCallback)
359 Иначе
361   Вызывает UE_LOGF(LogPixelStreaming, Error, "Failed to parse offer: %s", Error.description.c_str())
362   Если (ErrorCallback)
364     Вызывает ErrorCallback(ToString(Error.description))
```

<a id="sym-463375"></a>

## FPixelStreamingPeerConnection::ReceiveAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 369 · function

```
void FPixelStreamingPeerConnection::ReceiveAnswer(const FString & Sdp,const VoidCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

AST · строки 369–387

```
371 Вызывает RefreshStreamBitrate()
373 Объявляет — webrtc::SdpParseError Error;
374 Объявляет — std::unique_ptr<webrtc::SessionDescriptionInterface> SessionDesc = webrtc::CreateSessionDescription(webrtc::SdpType::kAnswer, ToString(Sdp), &Error);
375 Если (SessionDesc)
377   Вызывает SetRemoteDescription(SessionDesc.release(), SuccessCallback, ErrorCallback)
379 Иначе
381   Вызывает UE_LOGF(LogPixelStreaming, Error, "Failed to parse answer: %s", Error.description.c_str())
382   Если (ErrorCallback)
384     Вызывает ErrorCallback(ToString(Error.description))
```

<a id="sym-463376"></a>

## FPixelStreamingPeerConnection::SetLocalDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 389 · function

```
void FPixelStreamingPeerConnection::SetLocalDescription(webrtc::SessionDescriptionInterface * SDP,const VoidCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

AST · строки 389–412

```
391 Объявляет — auto OnSetLocalDescriptionSuccess = [SuccessCallback]() { if (SuccessCallback) { SuccessCallback(); } };
397 Объявляет — auto OnSetLocalDescriptionFail = [ErrorCallback](const FString& Error) { UE_LOGF(LogPixelStreaming, Error, "Failed to set local description: %ls", *Error); if (ErrorCallback) { ErrorCallback(Error); } };
405 Объявляет — FPixelStreamingSetSessionDescriptionObserver* SetLocalDescriptionObserver = FPixelStreamingSetSessionDescriptionObserver::Create(OnSetLocalDescriptionSuccess, OnSetLocalDescriptionFail);
406 Вызывает MungeLocalSDP(SDP->description())
409 Записывает в NegotiatedVideoCodec значение ExtractVideoCodec(SDP->description())
411 Вызывает PeerConnection->SetLocalDescription(SetLocalDescriptionObserver, SDP)
```

<a id="sym-463377"></a>

## FPixelStreamingPeerConnection::SetLocalDescription::__anon52814a5e0302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 391 · function

```
FPixelStreamingPeerConnection::SetLocalDescription::__anon52814a5e0302()
```

Лямбда AST · строки 391–396

```
391 Захват лямбды — [SuccessCallback]
392 Если (SuccessCallback)
394   Вызывает SuccessCallback()
```

<a id="sym-463378"></a>

## FPixelStreamingPeerConnection::SetLocalDescription::__anon52814a5e0402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 397 · function

```
FPixelStreamingPeerConnection::SetLocalDescription::__anon52814a5e0402(const FString& Error)
```

Лямбда AST · строки 397–403

```
397 Захват лямбды — [ErrorCallback]
398 Вызывает UE_LOGF(LogPixelStreaming, Error, "Failed to set local description: %ls", *Error)
399 Если (ErrorCallback)
401   Вызывает ErrorCallback(Error)
```

<a id="sym-463379"></a>

## FPixelStreamingPeerConnection::SetRemoteDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 414 · function

```
void FPixelStreamingPeerConnection::SetRemoteDescription(webrtc::SessionDescriptionInterface * SDP,const VoidCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

AST · строки 414–438

```
416 Объявляет — auto OnSetRemoteDescriptionSuccess = [SuccessCallback]() { if (SuccessCallback) { SuccessCallback(); } };
423 Объявляет — auto OnSetRemoteDescriptionFail = [ErrorCallback](const FString& Error) { UE_LOGF(LogPixelStreaming, Error, "Failed to set remote description: %ls", *Error); if (ErrorCallback) { ErrorCallback(Error); } };
431 Объявляет — FPixelStreamingSetSessionDescriptionObserver* SetRemoteDescriptionObserver = FPixelStreamingSetSessionDescriptionObserver::Create(OnSetRemoteDescriptionSuccess, OnSetRemoteDescriptionFail);
432 Вызывает MungeRemoteSDP(SDP->description())
435 Записывает в NegotiatedVideoCodec значение ExtractVideoCodec(SDP->description())
437 Вызывает PeerConnection->SetRemoteDescription(SetRemoteDescriptionObserver, SDP)
```

<a id="sym-463380"></a>

## FPixelStreamingPeerConnection::SetRemoteDescription::__anon52814a5e0502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 416 · function

```
FPixelStreamingPeerConnection::SetRemoteDescription::__anon52814a5e0502()
```

Лямбда AST · строки 416–421

```
416 Захват лямбды — [SuccessCallback]
417 Если (SuccessCallback)
419   Вызывает SuccessCallback()
```

<a id="sym-463381"></a>

## FPixelStreamingPeerConnection::SetRemoteDescription::__anon52814a5e0602

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 423 · function

```
FPixelStreamingPeerConnection::SetRemoteDescription::__anon52814a5e0602(const FString& Error)
```

Лямбда AST · строки 423–429

```
423 Захват лямбды — [ErrorCallback]
424 Вызывает UE_LOGF(LogPixelStreaming, Error, "Failed to set remote description: %ls", *Error)
425 Если (ErrorCallback)
427   Вызывает ErrorCallback(Error)
```

<a id="sym-463382"></a>

## FPixelStreamingPeerConnection::GetLocalDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 440 · function

```
const webrtc::SessionDescriptionInterface * FPixelStreamingPeerConnection::GetLocalDescription() const
```

Возвращает результат PeerConnection->local_description без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает PeerConnection->local_description()
```

<a id="sym-463383"></a>

## FPixelStreamingPeerConnection::GetRemoteDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 445 · function

```
const webrtc::SessionDescriptionInterface * FPixelStreamingPeerConnection::GetRemoteDescription() const
```

Возвращает результат PeerConnection->remote_description без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает PeerConnection->remote_description()
```

<a id="sym-463384"></a>

## FPixelStreamingPeerConnection::GetNegotiatedVideoCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 450 · function

```
EPixelStreamingCodec FPixelStreamingPeerConnection::GetNegotiatedVideoCodec() const
```

AST · строки 450–453

```
452 Возвращает NegotiatedVideoCodec
```

<a id="sym-463385"></a>

## FPixelStreamingPeerConnection::SetVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 455 · function

```
void FPixelStreamingPeerConnection::SetVideoSource(rtc::scoped_refptr<webrtc::VideoTrackSourceInterface> InVideoSource)
```

AST · строки 455–524

```
457 Объявляет — const static FString VideoTrackLabel = TEXT("pixelstreaming_video_track_label");
459 Записывает в VideoSource значение InVideoSource
461 Объявляет — const bool bTransmitUEVideo = !Settings::CVarPixelStreamingWebRTCDisableTransmitVideo.GetValueOnAnyThread();
463 Объявляет — webrtc::RtpTransceiverDirection VideoTransceiverDirection;
464 Если (bTransmitUEVideo)
466   Записывает в VideoTransceiverDirection значение webrtc::RtpTransceiverDirection::kSendOnly
468 Иначе
470   Записывает в VideoTransceiverDirection значение webrtc::RtpTransceiverDirection::kInactive
474 Объявляет — rtc::scoped_refptr<webrtc::VideoTrackInterface> VideoTrack = PeerConnectionFactory->CreateVideoTrack(ToString(VideoTrackLabel), VideoSource.get());
475 Вызывает VideoTrack->set_enabled(true)
478 Объявляет — webrtc::DegradationPreference DegradationPref = Settings::GetDegradationPreference();
479 Выбор ветви — switch (DegradationPref)
481   Ветка webrtc::DegradationPreference::MAINTAIN_FRAMERATE
482     Вызывает VideoTrack->set_content_hint(webrtc::VideoTrackInterface::ContentHint::kFluid)
483     Выходит из ближайшего цикла или switch — break;
484   Ветка webrtc::DegradationPreference::MAINTAIN_RESOLUTION
485     Вызывает VideoTrack->set_content_hint(webrtc::VideoTrackInterface::ContentHint::kDetailed)
486     Выходит из ближайшего цикла или switch — break;
487   Ветка default
488     Выходит из ближайшего цикла или switch — break;
491 Объявляет — bool bHasVideoTransceiver = false;
492 Перебор — for (auto& Transceiver : PeerConnection->GetTransceivers())
494   Объявляет — rtc::scoped_refptr<webrtc::RtpSenderInterface> Sender = Transceiver->sender();
495   Если (Transceiver->media_type() == cricket::MediaType::MEDIA_TYPE_VIDEO)
497     Записывает в bHasVideoTransceiver значение true
498     Ветка препроцессора — #if WEBRTC_5414
499       Вызывает Sender->SetTrack(VideoTrack.get())
500       Ветка препроцессора — #else
501         Вызывает Sender->SetTrack(VideoTrack)
503     Вызывает Sender->SetStreams({ GetVideoStreamID() })
504     Вызывает SetTransceiverDirection(*Transceiver, VideoTransceiverDirection)
505     Объявляет — webrtc::RtpParameters ExistingParams = Sender->GetParameters();
506     Записывает в ExistingParams.degradation_preference значение Settings::GetDegradationPreference()
511 Если (!bHasVideoTransceiver)
513   Объявляет — webrtc::RtpTransceiverInit TransceiverOptions;
514   Записывает в TransceiverOptions.stream_ids значение { GetVideoStreamID() }
515   Записывает в TransceiverOptions.direction значение VideoTransceiverDirection
516   Записывает в TransceiverOptions.send_encodings значение CreateRTPEncodingParams(IsSFU)
518   Объявляет — webrtc::RTCErrorOr<rtc::scoped_refptr<webrtc::RtpTransceiverInterface>> Result = PeerConnection->AddTransceiver(VideoTrack, TransceiverOptions);
519   Вызывает checkf(Result.ok(), TEXT("Failed to add Video transceiver to PeerConnection. Msg=%s"), *FString(Result.error().message()))
520   Вызывает SetTransceiverDirection(*Result.value(), VideoTransceiverDirection)
521   Объявляет — webrtc::RtpParameters ExistingParams = Result.value()->sender()->GetParameters();
522   Записывает в ExistingParams.degradation_preference значение Settings::GetDegradationPreference()
```

<a id="sym-463386"></a>

## FPixelStreamingPeerConnection::RefreshStreamBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 526 · function

```
void FPixelStreamingPeerConnection::RefreshStreamBitrate()
```

AST · строки 526–532

```
528 Объявляет — webrtc::BitrateSettings bitrateSettings;
529 Записывает в bitrateSettings.min_bitrate_bps значение Settings::CVarPixelStreamingWebRTCMinBitrate.GetValueOnAnyThread()
530 Записывает в bitrateSettings.max_bitrate_bps значение Settings::CVarPixelStreamingWebRTCMaxBitrate.GetValueOnAnyThread()
531 Вызывает PeerConnection->SetBitrate(bitrateSettings)
```

<a id="sym-463387"></a>

## FPixelStreamingPeerConnection::SetAudioSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 534 · function

```
void FPixelStreamingPeerConnection::SetAudioSource(rtc::scoped_refptr<webrtc::AudioSourceInterface> InAudioSource)
```

AST · строки 534–598

```
536 Объявляет — const static FString AudioTrackLabel = TEXT("pixelstreaming_audio_track_label");
538 Записывает в AudioSource значение InAudioSource
540 Объявляет — const bool bTransmitUEAudio = !Settings::CVarPixelStreamingWebRTCDisableTransmitAudio.GetValueOnAnyThread();
541 Объявляет — const bool bReceiveBrowserAudio = !IsSFU && !Settings::CVarPixelStreamingWebRTCDisableReceiveAudio.GetValueOnAnyThread();
543 Объявляет — webrtc::RtpTransceiverDirection AudioTransceiverDirection;
544 Если (bTransmitUEAudio && bReceiveBrowserAudio)
546   Записывает в AudioTransceiverDirection значение webrtc::RtpTransceiverDirection::kSendRecv
548 Иначе
548   Если (bTransmitUEAudio)
550     Записывает в AudioTransceiverDirection значение webrtc::RtpTransceiverDirection::kSendOnly
552   Иначе
552     Если (bReceiveBrowserAudio)
554       Записывает в AudioTransceiverDirection значение webrtc::RtpTransceiverDirection::kRecvOnly
556     Иначе
558       Записывает в AudioTransceiverDirection значение webrtc::RtpTransceiverDirection::kInactive
561 Ветка препроцессора — #if WEBRTC_5414
562   Объявляет — rtc::scoped_refptr<webrtc::AudioTrackInterface> AudioTrack = PeerConnectionFactory->CreateAudioTrack(ToString(AudioTrackLabel), InAudioSource.get());
563   Ветка препроцессора — #else
564     Объявляет — rtc::scoped_refptr<webrtc::AudioTrackInterface> AudioTrack = PeerConnectionFactory->CreateAudioTrack(ToString(AudioTrackLabel), InAudioSource);
566 Объявляет — bool bHasAudioTransceiver = false;
567 Перебор — for (auto& Transceiver : PeerConnection->GetTransceivers())
569   Объявляет — rtc::scoped_refptr<webrtc::RtpSenderInterface> Sender = Transceiver->sender();
570   Если (Transceiver->media_type() == cricket::MediaType::MEDIA_TYPE_AUDIO)
572     Записывает в bHasAudioTransceiver значение true
573     Ветка препроцессора — #if WEBRTC_5414
574       Вызывает Sender->SetTrack(AudioTrack.get())
575       Ветка препроцессора — #else
576         Вызывает Sender->SetTrack(AudioTrack)
578     Вызывает Sender->SetStreams({ GetAudioStreamID() })
579     Вызывает SetTransceiverDirection(*Transceiver, AudioTransceiverDirection)
583 Если (!bHasAudioTransceiver)
586   Объявляет — webrtc::RTCErrorOr<rtc::scoped_refptr<webrtc::RtpSenderInterface>> Result = PeerConnection->AddTrack(AudioTrack, { GetAudioStreamID() });
587   Вызывает checkf(Result.ok(), TEXT("Failed to add audio track to PeerConnection. Msg=%s"), *FString(Result.error().message()))
589   Перебор — for (auto& Transceiver : PeerConnection->GetTransceivers())
591     Объявляет — rtc::scoped_refptr<webrtc::RtpSenderInterface> Sender = Transceiver->sender();
592     Если (Transceiver->media_type() == cricket::MediaType::MEDIA_TYPE_AUDIO)
594       Вызывает SetTransceiverDirection(*Transceiver, AudioTransceiverDirection)
```

<a id="sym-463388"></a>

## FPixelStreamingPeerConnection::SetVideoSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 600 · function

```
void FPixelStreamingPeerConnection::SetVideoSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * InSink)
```

AST · строки 600–622

```
602 Записывает в VideoSink значение InSink
605 Если (PeerConnection)
607   Перебор — for (auto& Transceiver : PeerConnection->GetTransceivers())
609     Если (Transceiver->media_type() == cricket::MediaType::MEDIA_TYPE_VIDEO)
611       Если (rtc::scoped_refptr<webrtc::RtpReceiverInterface> Receiver = Transceiver->receiver())
613         Если (rtc::scoped_refptr<webrtc::MediaStreamTrackInterface> Track = Receiver->track())
615           Объявляет — webrtc::VideoTrackInterface* VideoTrack = static_cast<webrtc::VideoTrackInterface*>(Track.get());
616           Вызывает VideoTrack->AddOrUpdateSink(VideoSink, rtc::VideoSinkWants())
```

<a id="sym-463389"></a>

## FPixelStreamingPeerConnection::SetAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 624 · function

```
void FPixelStreamingPeerConnection::SetAudioSink(TSharedPtr<IPixelStreamingAudioSink> InSink)
```

AST · строки 624–649

```
626 Записывает в AudioSink значение InSink
629 Если (PeerConnection)
631   Перебор — for (auto& Transceiver : PeerConnection->GetTransceivers())
633     Если (Transceiver->media_type() == cricket::MediaType::MEDIA_TYPE_AUDIO)
635       Если (rtc::scoped_refptr<webrtc::RtpReceiverInterface> Receiver = Transceiver->receiver())
637         Если (rtc::scoped_refptr<webrtc::MediaStreamTrackInterface> Track = Receiver->track())
639           Объявляет — webrtc::AudioTrackInterface* AudioTrack = static_cast<webrtc::AudioTrackInterface*>(Track.get());
642           Вызывает AudioTrack->RemoveSink(AudioSink.Get())
643           Вызывает AudioTrack->AddSink(AudioSink.Get())
```

<a id="sym-463390"></a>

## FPixelStreamingPeerConnection::ForEachTransceiver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 651 · function

```
void FPixelStreamingPeerConnection::ForEachTransceiver(const TFunction<void (rtc::scoped_refptr<webrtc::RtpTransceiverInterface>)> & Func)
```

AST · строки 651–662

```
653 Если (!PeerConnection)
655   Завершает вызов без значения
658 Перебор — for (auto& Transceiver : PeerConnection->GetTransceivers())
660   Вызывает Func(Transceiver)
```

<a id="sym-463391"></a>

## FPixelStreamingPeerConnection::AddRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 664 · function

```
void FPixelStreamingPeerConnection::AddRemoteIceCandidate(const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

AST · строки 664–680

```
666 Объявляет — webrtc::SdpParseError Error;
667 Объявляет — std::unique_ptr<webrtc::IceCandidateInterface> Candidate(webrtc::CreateIceCandidate(UE::PixelStreaming::ToString(SdpMid), SdpMLineIndex, UE::PixelStreaming::ToString(Sdp), &Error));
668 Если (!Candidate)
670   Вызывает UE_LOGF(LogPixelStreaming, Error, "Failed to create ICE candicate: %s", Error.description.c_str())
671   Завершает вызов без значения
674 Вызывает PeerConnection->AddIceCandidate(std::move(Candidate), [](webrtc::RTCError error) { if (!error.ok() && !Settings::CVarPixelStreamingSuppressICECandidateErrors.GetValueOnAnyThread()) { UE_LOGF(LogPixelStreaming, Error, "AddIceCandidate failed: %s", error.message()); } })
```

<a id="sym-463392"></a>

## FPixelStreamingPeerConnection::AddRemoteIceCandidate::__anon52814a5e0702

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 674 · function

```
FPixelStreamingPeerConnection::AddRemoteIceCandidate::__anon52814a5e0702(webrtc::RTCError error)
```

Лямбда AST · строки 674–679

```
674 Захват лямбды — []
675 Если (!error.ok() && !Settings::CVarPixelStreamingSuppressICECandidateErrors.GetValueOnAnyThread())
677   Вызывает UE_LOGF(LogPixelStreaming, Error, "AddIceCandidate failed: %s", error.message())
```

<a id="sym-463393"></a>

## FPixelStreamingPeerConnection::CreateDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 682 · function

```
TSharedPtr<FPixelStreamingDataChannel> FPixelStreamingPeerConnection::CreateDataChannel(int Id,bool Negotiated)
```

AST · строки 682–693

```
684 Объявляет — webrtc::DataChannelInit DataChannelConfig;
685 Записывает в DataChannelConfig.reliable значение true
686 Записывает в DataChannelConfig.ordered значение true
687 Записывает в DataChannelConfig.negotiated значение Negotiated
688 Записывает в DataChannelConfig.id значение Id
690 Объявляет — webrtc::RTCErrorOr<rtc::scoped_refptr<webrtc::DataChannelInterface>> Result = PeerConnection->CreateDataChannelOrError("datachannel", &DataChannelConfig);
691 Вызывает checkf(Result.ok(), TEXT("Failed to create Data Channel. Msg=%s"), *FString(Result.error().message()))
692 Возвращает FPixelStreamingDataChannel::Create(Result.MoveValue())
```

<a id="sym-463394"></a>

## FPixelStreamingPeerConnection::SetWebRTCStatsCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 695 · function

```
void FPixelStreamingPeerConnection::SetWebRTCStatsCallback(rtc::scoped_refptr<webrtc::RTCStatsCollectorCallback> InCallback)
```

AST · строки 695–700

```
697 Объявляет — TSharedPtr<FPeerWebRTCStatsSource> NewStatsSource = MakeShared<FPeerWebRTCStatsSource>(PeerConnection, InCallback);
698 Вызывает NewStatsSource->BindToStatsPollEvent()
699 Записывает в StatsSource значение NewStatsSource
```

<a id="sym-463395"></a>

## FPixelStreamingPeerConnection::GetApplicationAudioSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 702 · function

```
rtc::scoped_refptr<webrtc::AudioSourceInterface> FPixelStreamingPeerConnection::GetApplicationAudioSource()
```

AST · строки 702–736

```
704 Если (!PeerConnectionFactory)
706   Вызывает CreatePeerConnectionFactory()
710 Если (!ApplicationAudioSource)
715   Объявляет — cricket::AudioOptions AudioSourceOptions;
716   Записывает в AudioSourceOptions.echo_cancellation значение false
717   Записывает в AudioSourceOptions.auto_gain_control значение false
718   Записывает в AudioSourceOptions.noise_suppression значение false
719   Записывает в AudioSourceOptions.highpass_filter значение false
720   Записывает в AudioSourceOptions.stereo_swapping значение false
721   Записывает в AudioSourceOptions.audio_jitter_buffer_max_packets значение 1000
722   Записывает в AudioSourceOptions.audio_jitter_buffer_fast_accelerate значение false
723   Записывает в AudioSourceOptions.audio_jitter_buffer_min_delay_ms значение 0
724   Ветка препроцессора — #if !WEBRTC_5414
725     Записывает в AudioSourceOptions.audio_jitter_buffer_enable_rtx_handling значение false
726     Записывает в AudioSourceOptions.typing_detection значение false
727     Записывает в AudioSourceOptions.experimental_agc значение false
728     Записывает в AudioSourceOptions.experimental_ns значение false
729     Записывает в AudioSourceOptions.residual_echo_detector значение false
732   Записывает в ApplicationAudioSource значение PeerConnectionFactory->CreateAudioSource(AudioSourceOptions)
735 Возвращает ApplicationAudioSource
```

<a id="sym-463396"></a>

## FPixelStreamingPeerConnection::ForceVideoKeyframe

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 738 · function

```
void FPixelStreamingPeerConnection::ForceVideoKeyframe()
```

AST · строки 738–744

```
740 Если (GVideoEncoderFactory)
742   Вызывает GVideoEncoderFactory->ForceKeyFrame()
```

<a id="sym-463397"></a>

## FPixelStreamingPeerConnection::OnSignalingChange

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 746 · function

```
void FPixelStreamingPeerConnection::OnSignalingChange(webrtc::PeerConnectionInterface::SignalingState NewState)
```

AST · строки 746–749

```
748 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnSignalingChange (%ls)", UE::PixelStreaming::ToString(NewState))
```

<a id="sym-463398"></a>

## FPixelStreamingPeerConnection::OnAddStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 751 · function

```
void FPixelStreamingPeerConnection::OnAddStream(rtc::scoped_refptr<webrtc::MediaStreamInterface> Stream)
```

Передаёт управление UE_LOGF с аргументами LogPixelStreaming, Log, "OnAddStream". Сам вызов записан как отдельная инструкция.

AST · строки 751–754

```
753 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnAddStream")
```

<a id="sym-463399"></a>

## FPixelStreamingPeerConnection::OnRemoveStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 756 · function

```
void FPixelStreamingPeerConnection::OnRemoveStream(rtc::scoped_refptr<webrtc::MediaStreamInterface> Stream)
```

Передаёт управление UE_LOGF с аргументами LogPixelStreaming, Log, "OnRemoveStream". Сам вызов записан как отдельная инструкция.

AST · строки 756–759

```
758 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnRemoveStream")
```

<a id="sym-463400"></a>

## FPixelStreamingPeerConnection::OnDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 761 · function

```
void FPixelStreamingPeerConnection::OnDataChannel(rtc::scoped_refptr<webrtc::DataChannelInterface> Channel)
```

AST · строки 761–767

```
763 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnDataChannel")
765 Объявляет — TSharedPtr<FPixelStreamingDataChannel> NewChannel = FPixelStreamingDataChannel::Create(Channel);
766 Вызывает OnNewDataChannel.Broadcast(NewChannel)
```

<a id="sym-463401"></a>

## FPixelStreamingPeerConnection::OnRenegotiationNeeded

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 769 · function

```
void FPixelStreamingPeerConnection::OnRenegotiationNeeded()
```

Передаёт управление UE_LOGF с аргументами LogPixelStreaming, Log, "OnRenegotiationNeeded". Сам вызов записан как отдельная инструкция.

AST · строки 769–772

```
771 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnRenegotiationNeeded")
```

<a id="sym-463402"></a>

## FPixelStreamingPeerConnection::OnIceConnectionChange

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 774 · function

```
void FPixelStreamingPeerConnection::OnIceConnectionChange(webrtc::PeerConnectionInterface::IceConnectionState NewState)
```

AST · строки 774–790

```
776 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnIceConnectionChange (%ls)", UE::PixelStreaming::ToString(NewState))
778 Если (NewState == webrtc::PeerConnectionInterface::IceConnectionState::kIceConnectionConnected)
782   Вызывает ForceVideoKeyframe()
784 Иначе
784   Если (NewState == webrtc::PeerConnectionInterface::IceConnectionState::kIceConnectionDisconnected)
789 Вызывает OnIceStateChanged.Broadcast(NewState)
```

<a id="sym-463403"></a>

## FPixelStreamingPeerConnection::OnIceGatheringChange

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 792 · function

```
void FPixelStreamingPeerConnection::OnIceGatheringChange(webrtc::PeerConnectionInterface::IceGatheringState NewState)
```

AST · строки 792–795

```
794 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnIceGatheringChange (%ls)", UE::PixelStreaming::ToString(NewState))
```

<a id="sym-463404"></a>

## FPixelStreamingPeerConnection::OnIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 797 · function

```
void FPixelStreamingPeerConnection::OnIceCandidate(const webrtc::IceCandidateInterface * Candidate)
```

Передаёт управление OnEmitIceCandidate.Broadcast с аргументами Candidate. Сам вызов записан как отдельная инструкция.

AST · строки 797–801

```
800 Вызывает OnEmitIceCandidate.Broadcast(Candidate)
```

<a id="sym-463405"></a>

## FPixelStreamingPeerConnection::OnIceCandidatesRemoved

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 803 · function

```
void FPixelStreamingPeerConnection::OnIceCandidatesRemoved(const std::vector<cricket::Candidate> & candidates)
```

Передаёт управление UE_LOGF с аргументами LogPixelStreaming, Log, "OnIceCandidatesRemoved". Сам вызов записан как отдельная инструкция.

AST · строки 803–806

```
805 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnIceCandidatesRemoved")
```

<a id="sym-463406"></a>

## FPixelStreamingPeerConnection::OnIceConnectionReceivingChange

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 808 · function

```
void FPixelStreamingPeerConnection::OnIceConnectionReceivingChange(bool Receiving)
```

Передаёт управление UE_LOGF с аргументами LogPixelStreaming, Log, "OnIceConnectionReceivingChange". Сам вызов записан как отдельная инструкция.

AST · строки 808–811

```
810 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnIceConnectionReceivingChange")
```

<a id="sym-463407"></a>

## FPixelStreamingPeerConnection::OnTrack

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 813 · function

```
void FPixelStreamingPeerConnection::OnTrack(rtc::scoped_refptr<webrtc::RtpTransceiverInterface> Transceiver)
```

AST · строки 813–832

```
815 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnTrack")
816 Если (VideoSink && Transceiver->media_type() == cricket::MediaType::MEDIA_TYPE_VIDEO)
818   Объявляет — webrtc::VideoTrackInterface* VideoTrack = static_cast<webrtc::VideoTrackInterface*>(Transceiver->receiver()->track().get());
819   Вызывает VideoTrack->AddOrUpdateSink(VideoSink, rtc::VideoSinkWants())
821 Иначе
821   Если (AudioSink && Transceiver->media_type() == cricket::MediaType::MEDIA_TYPE_AUDIO)
823     Объявляет — webrtc::AudioTrackInterface* AudioTrack = static_cast<webrtc::AudioTrackInterface*>(Transceiver->receiver()->track().get());
827     Вызывает AudioTrack->RemoveSink(AudioSink.Get())
828     Вызывает AudioTrack->AddSink(AudioSink.Get())
831 Завершает вызов без значения
```

<a id="sym-463408"></a>

## FPixelStreamingPeerConnection::OnRemoveTrack

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 834 · function

```
void FPixelStreamingPeerConnection::OnRemoveTrack(rtc::scoped_refptr<webrtc::RtpReceiverInterface> receiver)
```

Передаёт управление UE_LOGF с аргументами LogPixelStreaming, Log, "OnRemoveTrack". Сам вызов записан как отдельная инструкция.

AST · строки 834–837

```
836 Вызывает UE_LOGF(LogPixelStreaming, Log, "OnRemoveTrack")
```

<a id="sym-463409"></a>

## FPixelStreamingPeerConnection::CreateSDP

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 839 · function

```
void FPixelStreamingPeerConnection::CreateSDP(ESDPType SDPType,EReceiveMediaOption ReceiveOption,const SDPCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

AST · строки 839–894

```
841 Объявляет — auto OnCreateSDPSuccess = [this, SuccessCallback, ErrorCallback](webrtc::SessionDescriptionInterface* SDP) { auto OnSetLocalDescriptionSuccess = [this, SuccessCallback]() { if (SuccessCallback) { SuccessCallback(PeerConnection->local_description()); } }; auto OnSetLocalDescriptionFail = [ErrorCallback](const FString& Error) { if (ErrorCallback) { ErrorCallback(Error); } }; // prevents this callback from continuing if we're currently in the destructor if (!bIsDestroying) { SetLocalDescription(SDP, OnSetLocalDescriptionSuccess, OnSetLocalDescriptionFail); } };
862 Объявляет — auto OnCreateSDPFail = [ErrorCallback](const FString& Error) { UE_LOGF(LogPixelStreaming, Error, "Failed to create SDP: %ls", *Error); if (ErrorCallback) { ErrorCallback(Error); } };
870 Объявляет — int offer_to_receive_video = ((ReceiveOption & EReceiveMediaOption::Video) != 0) ? 1 : 0;
871 Объявляет — int offer_to_receive_audio = ((ReceiveOption & EReceiveMediaOption::Audio) != 0) ? 1 : 0;
872 Объявляет — bool voice_activity_detection = false;
873 Объявляет — bool ice_restart = true;
874 Объявляет — bool use_rtp_mux = true;
876 Объявляет — webrtc::PeerConnectionInterface::RTCOfferAnswerOptions SDPOption{ offer_to_receive_video, offer_to_receive_audio, voice_activity_detection, ice_restart, use_rtp_mux };
884 Объявляет — FPixelStreamingCreateSessionDescriptionObserver* CreateSDPObserver = FPixelStreamingCreateSessionDescriptionObserver::Create(OnCreateSDPSuccess, OnCreateSDPFail);
886 Если (SDPType == ESDPType::Offer)
888   Вызывает PeerConnection->CreateOffer(CreateSDPObserver, SDPOption)
890 Иначе
890   Если (SDPType == ESDPType::Answer)
892     Вызывает PeerConnection->CreateAnswer(CreateSDPObserver, SDPOption)
```

<a id="sym-463410"></a>

## FPixelStreamingPeerConnection::CreateSDP::__anon52814a5e0802

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 841 · function

```
FPixelStreamingPeerConnection::CreateSDP::__anon52814a5e0802(webrtc::SessionDescriptionInterface* SDP)
```

Лямбда AST · строки 841–860

```
841 Захват лямбды — [this, SuccessCallback, ErrorCallback]
842 Объявляет — auto OnSetLocalDescriptionSuccess = [this, SuccessCallback]() { if (SuccessCallback) { SuccessCallback(PeerConnection->local_description()); } };
848 Объявляет — auto OnSetLocalDescriptionFail = [ErrorCallback](const FString& Error) { if (ErrorCallback) { ErrorCallback(Error); } };
856 Если (!bIsDestroying)
858   Вызывает SetLocalDescription(SDP, OnSetLocalDescriptionSuccess, OnSetLocalDescriptionFail)
```

<a id="sym-463411"></a>

## FPixelStreamingPeerConnection::CreateSDP::__anon52814a5e0802::__anon52814a5e0902

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 842 · function

```
FPixelStreamingPeerConnection::CreateSDP::__anon52814a5e0802::__anon52814a5e0902()
```

Лямбда AST · строки 842–847

```
842 Захват лямбды — [this, SuccessCallback]
843 Если (SuccessCallback)
845   Вызывает SuccessCallback(PeerConnection->local_description())
```

<a id="sym-463412"></a>

## FPixelStreamingPeerConnection::CreateSDP::__anon52814a5e0802::__anon52814a5e0a02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 848 · function

```
FPixelStreamingPeerConnection::CreateSDP::__anon52814a5e0802::__anon52814a5e0a02(const FString& Error)
```

Лямбда AST · строки 848–853

```
848 Захват лямбды — [ErrorCallback]
849 Если (ErrorCallback)
851   Вызывает ErrorCallback(Error)
```

<a id="sym-463413"></a>

## FPixelStreamingPeerConnection::CreateSDP::__anon52814a5e0b02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 862 · function

```
FPixelStreamingPeerConnection::CreateSDP::__anon52814a5e0b02(const FString& Error)
```

Лямбда AST · строки 862–868

```
862 Захват лямбды — [ErrorCallback]
863 Вызывает UE_LOGF(LogPixelStreaming, Error, "Failed to create SDP: %ls", *Error)
864 Если (ErrorCallback)
866   Вызывает ErrorCallback(Error)
```

<a id="sym-463414"></a>

## FPixelStreamingPeerConnection::CreateAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 896 · function

```
TSharedPtr<IPixelStreamingAudioInput> FPixelStreamingPeerConnection::CreateAudioInput()
```

Возвращает результат AudioMixer->CreateInput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–899

```
898 Возвращает AudioMixer->CreateInput()
```

<a id="sym-463415"></a>

## FPixelStreamingPeerConnection::RemoveAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 901 · function

```
void FPixelStreamingPeerConnection::RemoveAudioInput(TSharedPtr<IPixelStreamingAudioInput> AudioInput)
```

AST · строки 901–904

```
903 Вызывает AudioMixer->DisconnectInput(StaticCastSharedPtr<FAudioInput>(AudioInput))
```

<a id="sym-463416"></a>

## InitializeFieldTrials

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 906 · function

```
void InitializeFieldTrials()
```

AST · строки 906–955

```
908 Объявляет — FString FieldTrials = Settings::CVarPixelStreamingWebRTCFieldTrials.GetValueOnAnyThread();
911 Если (Settings::CVarPixelStreamingWebRTCDisableFrameDropper.GetValueOnAnyThread())
913   Обновляет FieldTrials операцией += с TEXT("WebRTC-FrameDropper/Disabled/")
916 Если (Settings::CVarPixelStreamingWebRTCEnableFlexFec.GetValueOnAnyThread())
918   Обновляет FieldTrials операцией += с TEXT("WebRTC-FlexFEC-03-Advertised/Enabled/WebRTC-FlexFEC-03/Enabled/")
923 Объявляет — float OutPacingFactor = -1.0f;
924 Объявляет — float OutPacingMaxDelayMs = -1.0f;
925 Объявляет — bool bVideoPacingFieldTrial = Settings::GetVideoPacing(OutPacingFactor, OutPacingMaxDelayMs);
926 Если (bVideoPacingFieldTrial)
928   Объявляет — FString VideoPacingFieldTrialStr = TEXT("WebRTC-Video-Pacing/");
929   Объявляет — bool bHasPacingFactor = OutPacingFactor >= 0.0f;
930   Если (bHasPacingFactor)
932     Обновляет VideoPacingFieldTrialStr операцией += с FString::Printf(TEXT("factor:%.1f"), OutPacingFactor)
934   Объявляет — bool bHasMaxDelay = OutPacingMaxDelayMs >= 0.0f;
935   Если (bHasMaxDelay)
937     Обновляет VideoPacingFieldTrialStr операцией += с bHasPacingFactor ? TEXT(",") : TEXT("")
938     Обновляет VideoPacingFieldTrialStr операцией += с FString::Printf(TEXT("max_delay:%.0f"), OutPacingMaxDelayMs)
940   Обновляет VideoPacingFieldTrialStr операцией += с TEXT("/")
941   Обновляет FieldTrials операцией += с VideoPacingFieldTrialStr
945 Если (!FieldTrials.IsEmpty())
948   Объявляет — TStringConversion<TStringConvert<TCHAR, ANSICHAR>> Str = StringCast<ANSICHAR>(*FieldTrials);
949   Объявляет — int length = Str.Length() + 1;
950   Объявляет — char* WRTCFieldTrials = (char*)FMemory::SystemMalloc(length);
951   Вызывает FMemory::Memcpy(WRTCFieldTrials, Str.Get(), Str.Length())
952   Записывает в WRTCFieldTrials[length - 1] значение '\0'
953   Вызывает webrtc::field_trial::InitFieldTrialsFromString(WRTCFieldTrials)
```

<a id="sym-463417"></a>

## FPixelStreamingPeerConnection::CreatePeerConnectionFactory

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPeerConnection.cpp, строка 957 · function

```
void FPixelStreamingPeerConnection::CreatePeerConnectionFactory()
```

AST · строки 957–1030

```
959 Объявляет — using namespace UE::PixelStreaming;
961 Записывает в SignallingThread значение MakeUnique<rtc::Thread>(rtc::CreateDefaultSocketServer())
962 Вызывает SignallingThread->SetName("FPixelStreamingPeerConnection SignallingThread", nullptr)
963 Вызывает SignallingThread->Start()
965 Объявляет — rtc::scoped_refptr<webrtc::AudioDeviceModule> AudioDeviceModule;
967 Если (Settings::CVarPixelStreamingWebRTCUseLegacyAudioDevice.GetValueOnAnyThread())
969   Записывает в AudioDeviceModule значение new rtc::RefCountedObject<FAudioCapturer>()
971 Иначе
974   Если (Settings::CVarPixelStreamingExperimentalAudioInput.GetValueOnAnyThread())
976     Записывает в AudioDeviceModule значение new rtc::RefCountedObject<FAudioDeviceModule>(AudioMixer)
977     Вызывает UE_LOGF(LogPixelStreaming, Log, "Using -PixelStreamingExperimentalAudioInput. Pixel Streaming audio will mix the UE submix with user audio inputs.")
979   Иначе
981     Записывает в AudioDeviceModule значение new rtc::RefCountedObject<FAudioDeviceModule>()
982     Вызывает UE_LOGF(LogPixelStreaming, Log, "Not using -PixelStreamingExperimentalAudioInput. Pixel Streaming audio will only transmit the UE submix.")
987 Объявляет — rtc::scoped_refptr<webrtc::AudioProcessing> AudioProcessingModule = webrtc::AudioProcessingBuilder().Create();
989 Объявляет — webrtc::AudioProcessing::Config Config;
991 Записывает в Config.pipeline.multi_channel_capture значение true
992 Записывает в Config.pipeline.multi_channel_render значение true
993 Записывает в Config.pipeline.maximum_internal_processing_rate значение 48000
995 Записывает в Config.pre_amplifier.enabled значение false
996 Записывает в Config.high_pass_filter.enabled значение false
997 Записывает в Config.echo_canceller.enabled значение false
998 Записывает в Config.noise_suppression.enabled значение false
999 Записывает в Config.transient_suppression.enabled значение false
1000 Записывает в Config.gain_controller1.enabled значение false
1001 Записывает в Config.gain_controller2.enabled значение false
1002 Ветка препроцессора — #if !WEBRTC_5414
1003   Записывает в Config.voice_detection.enabled значение false
1004   Записывает в Config.residual_echo_detector.enabled значение false
1005   Записывает в Config.level_estimation.enabled значение false
1009 Вызывает AudioProcessingModule->ApplyConfig(Config)
1012 Объявляет — std::unique_ptr<FVideoEncoderFactoryLayered> VideoEncoderFactory = std::make_unique<FVideoEncoderFactoryLayered>();
1013 Записывает в GVideoEncoderFactory значение VideoEncoderFactory.get()
1016 Вызывает InitializeFieldTrials()
1018 Записывает в PeerConnectionFactory значение webrtc::CreatePeerConnectionFactory( nullptr, // network_thread nullptr, // worker_thread SignallingThread.Get(), // signaling_thread AudioDeviceModule, // default_adm webrtc::CreateAudioEncoderFactory<webrtc::AudioEncoderOpus>(), // audio_encoder_factory webrtc::CreateAudioDecoderFactory<webrtc::AudioDecoderOpus>(), // audio_decoder_factory std::move(VideoEncoderFactory), // video_encoder_factory std::make_unique<FVideoDecoderFactory>(), // video_decoder_factory nullptr, // audio_mixer AudioProcessingModule)
1029 Вызывает check(PeerConnectionFactory)
```

<a id="sym-463418"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreaming,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-463419"></a>

## FPixelStreamingSettings::GetSimulcastParameters

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSettings.cpp, строка 6 · function

```
FPixelStreamingSimulcastParameters FPixelStreamingSettings::GetSimulcastParameters()
```

AST · строки 6–9

```
8 Возвращает UE::PixelStreaming::Settings::SimulcastParameters
```

<a id="sym-463420"></a>

## FPixelStreamingSettings::GetCaptureUseFence

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSettings.cpp, строка 11 · function

```
bool FPixelStreamingSettings::GetCaptureUseFence()
```

Возвращает результат UE::PixelStreaming::Settings::CVarPixelStreamingCaptureUseFence.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает UE::PixelStreaming::Settings::CVarPixelStreamingCaptureUseFence.GetValueOnAnyThread()
```

<a id="sym-463421"></a>

## FPixelStreamingSettings::GetVPXUseCompute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSettings.cpp, строка 16 · function

```
bool FPixelStreamingSettings::GetVPXUseCompute()
```

Возвращает результат UE::PixelStreaming::Settings::CVarPixelStreamingVPXUseCompute.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UE::PixelStreaming::Settings::CVarPixelStreamingVPXUseCompute.GetValueOnAnyThread()
```

<a id="sym-463422"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingSS,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-463423"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingSS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-463424"></a>

## FPixelStreamingSignallingConnection::SafeGameThreadExecute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 27 · function

```
void FPixelStreamingSignallingConnection::SafeGameThreadExecute(T && Func)
```

AST · строки 27–36

```
29 Объявляет — TWeakPtr<int> WeakSemaphore = AliveSemaphore;
30 Вызывает UE::PixelStreaming::DoOnGameThread([this, WeakSemaphore, Func]() { if (WeakSemaphore.IsValid()) { Func(); } })
```

<a id="sym-463425"></a>

## FPixelStreamingSignallingConnection::SafeGameThreadExecute::__anon253ffcda0102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 30 · function

```
FPixelStreamingSignallingConnection::SafeGameThreadExecute::__anon253ffcda0102()
```

Лямбда AST · строки 30–35

```
30 Захват лямбды — [this, WeakSemaphore, Func]
31 Если (WeakSemaphore.IsValid())
33   Вызывает Func()
```

<a id="sym-463426"></a>

## FPixelStreamingSignallingConnection::SafeGameThreadExecuteAndWait

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 39 · function

```
void FPixelStreamingSignallingConnection::SafeGameThreadExecuteAndWait(uint32 Timeout,T && Func)
```

AST · строки 39–48

```
41 Объявляет — TWeakPtr<int> WeakSemaphore = AliveSemaphore;
42 Вызывает UE::PixelStreaming::DoOnGameThreadAndWait(Timeout, [this, WeakSemaphore, Func]() { if (WeakSemaphore.IsValid()) { Func(); } })
```

<a id="sym-463427"></a>

## FPixelStreamingSignallingConnection::SafeGameThreadExecuteAndWait::__anon253ffcda0202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 42 · function

```
FPixelStreamingSignallingConnection::SafeGameThreadExecuteAndWait::__anon253ffcda0202()
```

Лямбда AST · строки 42–47

```
42 Захват лямбды — [this, WeakSemaphore, Func]
43 Если (WeakSemaphore.IsValid())
45   Вызывает Func()
```

<a id="sym-463428"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 50 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection(TSharedPtr<IPixelStreamingSignallingConnectionObserver> InObserver,FString InStreamerId,TSharedPtr<IWebSocket> InWebSocket)
```

AST · строки 50–69

```
51 Инициализирует — : Observer(InObserver) , StreamerId(InStreamerId) , WebSocket(InWebSocket)
55 Записывает в AliveSemaphore значение MakeShared<int>(1)
56 Вызывает RegisterHandler("identify", [this](FJsonObjectPtr JsonMsg) { OnIdRequested(); })
57 Вызывает RegisterHandler("config", [this](FJsonObjectPtr JsonMsg) { OnConfig(JsonMsg); })
58 Вызывает RegisterHandler("offer", [this](FJsonObjectPtr JsonMsg) { OnSessionDescription(JsonMsg); })
59 Вызывает RegisterHandler("answer", [this](FJsonObjectPtr JsonMsg) { OnSessionDescription(JsonMsg); })
60 Вызывает RegisterHandler("iceCandidate", [this](FJsonObjectPtr JsonMsg) { OnIceCandidate(JsonMsg); })
61 Вызывает RegisterHandler("ping", [this](FJsonObjectPtr JsonMsg) { OnPing(JsonMsg); })
62 Вызывает RegisterHandler("pong", [this](FJsonObjectPtr JsonMsg) { OnPong(JsonMsg); })
63 Вызывает RegisterHandler("playerCount", [this](FJsonObjectPtr JsonMsg) { OnPlayerCount(JsonMsg); })
64 Вызывает RegisterHandler("playerConnected", [this](FJsonObjectPtr JsonMsg) { OnPlayerConnected(JsonMsg); })
65 Вызывает RegisterHandler("playerDisconnected", [this](FJsonObjectPtr JsonMsg) { OnPlayerDisconnected(JsonMsg); })
66 Вызывает RegisterHandler("streamerDataChannels", [this](FJsonObjectPtr JsonMsg) { OnSFUPeerDataChannels(JsonMsg); })
67 Вызывает RegisterHandler("peerDataChannels", [this](FJsonObjectPtr JsonMsg) { OnPeerDataChannels(JsonMsg); })
68 Вызывает RegisterHandler("streamerList", [this](FJsonObjectPtr JsonMsg) { OnStreamerList(JsonMsg); })
```

<a id="sym-463429"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 56 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0302(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [this]
56 Вызывает OnIdRequested()
```

<a id="sym-463430"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 57 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0402(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [this]
57 Вызывает OnConfig(JsonMsg)
```

<a id="sym-463431"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 58 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0502(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [this]
58 Вызывает OnSessionDescription(JsonMsg)
```

<a id="sym-463432"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0602

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 59 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0602(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this]
59 Вызывает OnSessionDescription(JsonMsg)
```

<a id="sym-463433"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0702

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 60 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0702(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Вызывает OnIceCandidate(JsonMsg)
```

<a id="sym-463434"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0802

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 61 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0802(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Вызывает OnPing(JsonMsg)
```

<a id="sym-463435"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0902

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 62 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0902(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [this]
62 Вызывает OnPong(JsonMsg)
```

<a id="sym-463436"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0a02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 63 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0a02(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [this]
63 Вызывает OnPlayerCount(JsonMsg)
```

<a id="sym-463437"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0b02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 64 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0b02(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [this]
64 Вызывает OnPlayerConnected(JsonMsg)
```

<a id="sym-463438"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0c02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 65 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0c02(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Вызывает OnPlayerDisconnected(JsonMsg)
```

<a id="sym-463439"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0d02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 66 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0d02(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [this]
66 Вызывает OnSFUPeerDataChannels(JsonMsg)
```

<a id="sym-463440"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0e02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 67 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0e02(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Вызывает OnPeerDataChannels(JsonMsg)
```

<a id="sym-463441"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0f02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 68 · function

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection::__anon253ffcda0f02(FJsonObjectPtr JsonMsg)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [this]
68 Вызывает OnStreamerList(JsonMsg)
```

<a id="sym-463442"></a>

## FPixelStreamingSignallingConnection::~FPixelStreamingSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 71 · function

```
FPixelStreamingSignallingConnection::~FPixelStreamingSignallingConnection()
```

AST · строки 71–78

```
73 Вызывает Disconnect(TEXT("Streamer destroying websocket connection"))
75 Вызывает WebSocket.Reset()
76 Вызывает Observer.Reset()
77 Вызывает AliveSemaphore.Reset()
```

<a id="sym-463443"></a>

## FPixelStreamingSignallingConnection::Connect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 80 · function

```
void FPixelStreamingSignallingConnection::Connect(FString InUrl,bool bIsReconnect)
```

AST · строки 80–134

```
82 Если (WebSocket && WebSocket->IsConnected())
84   Если (bIsReconnect)
87     Вызывает StopReconnectTimer()
89   Вызывает UE_LOGF(LogPixelStreamingSS, Log, "Skipping `Connect()` because we are already connected. If you want to reconnect then disconnect first.")
90   Завершает вызов без значения
95 Вызывает Disconnect(TEXT("Streamer cleaning up old connection"))
97 Записывает в Url значение InUrl
100 Объявляет — TOptional<uint16> MaybePort = FGenericPlatformHttp::GetUrlPort(Url);
101 Если (!MaybePort)
103   Объявляет — const FString Protocol = FGenericPlatformHttp::IsSecureProtocol(Url).Get(false) ? "wss" : "ws";
104   Объявляет — const FString Domain = FGenericPlatformHttp::GetUrlDomain(Url);
105   Объявляет — const uint16 Port = 8888;
106   Объявляет — const FString Path = FGenericPlatformHttp::GetUrlPath(Url);
107   Объявляет — const FString Final = FString::Printf(TEXT("%s://%s:%d%s"), *Protocol, *Domain, Port, *Path);
108   Записывает в Url значение Final
111 Если (!WebSocket.IsValid())
113   Записывает в WebSocket значение FWebSocketsModule::Get().CreateWebSocket(Url, TEXT(""))
114   Вызывает verifyf(WebSocket, TEXT("Web Socket Factory failed to return a valid Web Socket."))
117 Записывает в OnConnectedHandle значение WebSocket->OnConnected().AddLambda([this]() { OnConnected(); })
118 Записывает в OnConnectionErrorHandle значение WebSocket->OnConnectionError().AddLambda([this](const FString& Error) { OnConnectionError(Error); })
119 Записывает в OnClosedHandle значение WebSocket->OnClosed().AddLambda([this](int32 StatusCode, const FString& Reason, bool bWasClean) { OnClosed(StatusCode, Reason, bWasClean); })
120 Записывает в OnMessageHandle значение WebSocket->OnMessage().AddLambda([this](const FString& Msg) { OnMessage(Msg); })
121 Записывает в OnBinaryMessageHandle значение WebSocket->OnBinaryMessage().AddLambda([this](const void* Data, int32 Count, bool bIsLastFragment) { OnBinaryMessage((const uint8*)Data, Count, bIsLastFragment); })
123 Если (bIsReconnect)
125   Вызывает UE_LOGF(LogPixelStreamingSS, Log, "Reconnecting to SS %ls", *Url)
127 Иначе
129   Вызывает UE_LOGF(LogPixelStreamingSS, Log, "Connecting to SS %ls", *Url)
132 Вызывает WebSocket->Connect()
133 Записывает в bIsConnected значение true
```

<a id="sym-463444"></a>

## FPixelStreamingSignallingConnection::Connect::__anon253ffcda1002

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 117 · function

```
FPixelStreamingSignallingConnection::Connect::__anon253ffcda1002()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Вызывает OnConnected()
```

<a id="sym-463445"></a>

## FPixelStreamingSignallingConnection::Connect::__anon253ffcda1102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 118 · function

```
FPixelStreamingSignallingConnection::Connect::__anon253ffcda1102(const FString& Error)
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [this]
118 Вызывает OnConnectionError(Error)
```

<a id="sym-463446"></a>

## FPixelStreamingSignallingConnection::Connect::__anon253ffcda1202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 119 · function

```
FPixelStreamingSignallingConnection::Connect::__anon253ffcda1202(int32 StatusCode, const FString& Reason, bool bWasClean)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Вызывает OnClosed(StatusCode, Reason, bWasClean)
```

<a id="sym-463447"></a>

## FPixelStreamingSignallingConnection::Connect::__anon253ffcda1302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 120 · function

```
FPixelStreamingSignallingConnection::Connect::__anon253ffcda1302(const FString& Msg)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [this]
120 Вызывает OnMessage(Msg)
```

<a id="sym-463448"></a>

## FPixelStreamingSignallingConnection::Connect::__anon253ffcda1402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 121 · function

```
FPixelStreamingSignallingConnection::Connect::__anon253ffcda1402(const void* Data, int32 Count, bool bIsLastFragment)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [this]
121 Вызывает OnBinaryMessage((const uint8*)Data, Count, bIsLastFragment)
```

<a id="sym-463449"></a>

## FPixelStreamingSignallingConnection::TryConnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 136 · function

```
void FPixelStreamingSignallingConnection::TryConnect(FString InUrl)
```

Передаёт управление Connect с аргументами InUrl, false /*bIsReconnect*/. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает Connect(InUrl, false /*bIsReconnect*/)
```

<a id="sym-463450"></a>

## FPixelStreamingSignallingConnection::Disconnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 141 · function

```
void FPixelStreamingSignallingConnection::Disconnect()
```

AST · строки 141–145

```
144 Вызывает Disconnect(TEXT("Unknown reason"))
```

<a id="sym-463451"></a>

## FPixelStreamingSignallingConnection::Disconnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 147 · function

```
void FPixelStreamingSignallingConnection::Disconnect(FString Reason)
```

AST · строки 147–174

```
149 Если (!IsEngineExitRequested())
151   Вызывает StopKeepAliveTimer()
152   Вызывает StopReconnectTimer()
154 Иначе
156   Записывает в Reason значение TEXT("Streamed application is shutting down")
159 Если (!WebSocket || !bIsConnected)
161   Завершает вызов без значения
164 Вызывает WebSocket->OnConnected().Remove(OnConnectedHandle)
165 Вызывает WebSocket->OnConnectionError().Remove(OnConnectionErrorHandle)
166 Вызывает WebSocket->OnClosed().Remove(OnClosedHandle)
167 Вызывает WebSocket->OnMessage().Remove(OnMessageHandle)
168 Вызывает WebSocket->OnBinaryMessage().Remove(OnBinaryMessageHandle)
170 Вызывает WebSocket->Close(1000, Reason)
171 Вызывает UE_LOGF(LogPixelStreamingSS, Log, "Closing websocket to SS %ls", *Url)
173 Записывает в bIsConnected значение false
```

<a id="sym-463452"></a>

## FPixelStreamingSignallingConnection::IsConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 176 · function

```
bool FPixelStreamingSignallingConnection::IsConnected() const
```

AST · строки 176–179

```
178 Возвращает WebSocket != nullptr && WebSocket.IsValid() && WebSocket->IsConnected()
```

<a id="sym-463453"></a>

## FPixelStreamingSignallingConnection::SendOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 181 · function

```
void FPixelStreamingSignallingConnection::SendOffer(FPixelStreamingPlayerId PlayerId,const webrtc::SessionDescriptionInterface & SDP)
```

AST · строки 181–196

```
183 Объявляет — FJsonObjectPtr OfferJson = MakeShared<FJsonObject>();
184 Вызывает OfferJson->SetStringField(TEXT("type"), TEXT("offer"))
185 Вызывает SetPlayerIdJson(OfferJson, PlayerId)
187 Объявляет — std::string SdpAnsi;
188 Вызывает SDP.ToString(&SdpAnsi)
189 Объявляет — FString SdpStr = UE::PixelStreaming::ToString(SdpAnsi);
190 Вызывает OfferJson->SetStringField(TEXT("sdp"), SdpStr)
192 Вызывает UE_LOGF(LogPixelStreamingSS, Log, "Sending player=%ls \"offer\" to SS %ls", *PlayerId, *Url)
193 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "SDP offer\n%ls", *SdpStr)
195 Вызывает SendMessage(UE::PixelStreaming::ToString(OfferJson, false))
```

<a id="sym-463454"></a>

## FPixelStreamingSignallingConnection::SendAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 198 · function

```
void FPixelStreamingSignallingConnection::SendAnswer(FPixelStreamingPlayerId PlayerId,const webrtc::SessionDescriptionInterface & SDP)
```

AST · строки 198–220

```
200 Объявляет — FJsonObjectPtr AnswerJson = MakeShared<FJsonObject>();
201 Вызывает AnswerJson->SetStringField(TEXT("type"), TEXT("answer"))
202 Вызывает SetPlayerIdJson(AnswerJson, PlayerId)
204 Объявляет — std::string SdpAnsi;
206 Если (SDP.ToString(&SdpAnsi))
208   Объявляет — FString SdpStr = UE::PixelStreaming::ToString(SdpAnsi);
209   Вызывает AnswerJson->SetStringField(TEXT("sdp"), SdpStr)
211   Вызывает UE_LOGF(LogPixelStreamingSS, Log, "Sending player=%ls \"answer\" to SS %ls", *PlayerId, *Url)
212   Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "SDP answer\n%ls", *SdpStr)
214   Вызывает SendMessage(UE::PixelStreaming::ToString(AnswerJson, false))
216 Иначе
218   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to serialise local SDP.")
```

<a id="sym-463455"></a>

## FPixelStreamingSignallingConnection::SendIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 222 · function

```
void FPixelStreamingSignallingConnection::SendIceCandidate(FPixelStreamingPlayerId PlayerId,const webrtc::IceCandidateInterface & IceCandidate)
```

AST · строки 222–246

```
224 Объявляет — FJsonObjectPtr IceCandidateJson = MakeShared<FJsonObject>();
226 Вызывает IceCandidateJson->SetStringField(TEXT("type"), TEXT("iceCandidate"))
227 Вызывает SetPlayerIdJson(IceCandidateJson, PlayerId)
229 Объявляет — FJsonObjectPtr CandidateJson = MakeShared<FJsonObject>();
230 Вызывает CandidateJson->SetStringField(TEXT("sdpMid"), IceCandidate.sdp_mid().c_str())
231 Вызывает CandidateJson->SetNumberField(TEXT("sdpMLineIndex"), static_cast<double>(IceCandidate.sdp_mline_index()))
233 Объявляет — std::string CandidateAnsi;
234 Если (IceCandidate.ToString(&CandidateAnsi))
236   Объявляет — FString CandidateStr = UE::PixelStreaming::ToString(CandidateAnsi);
237   Вызывает CandidateJson->SetStringField(TEXT("candidate"), CandidateStr)
238   Вызывает IceCandidateJson->SetObjectField(TEXT("candidate"), CandidateJson)
239   Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "-> SS: iceCandidate\n%ls", *UE::PixelStreaming::ToString(IceCandidateJson))
240   Вызывает SendMessage(UE::PixelStreaming::ToString(IceCandidateJson, false))
242 Иначе
244   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to serialize IceCandidate")
```

<a id="sym-463456"></a>

## FPixelStreamingSignallingConnection::SendDisconnectPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 248 · function

```
void FPixelStreamingSignallingConnection::SendDisconnectPlayer(FPixelStreamingPlayerId PlayerId,const FString & Reason)
```

AST · строки 248–260

```
250 Объявляет — FJsonObjectPtr Json = MakeShared<FJsonObject>();
252 Вызывает Json->SetStringField(TEXT("type"), TEXT("disconnectPlayer"))
253 Вызывает SetPlayerIdJson(Json, PlayerId)
254 Вызывает Json->SetStringField(TEXT("reason"), Reason)
256 Объявляет — FString Msg = UE::PixelStreaming::ToString(Json, false);
257 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "Sending player=%ls \"disconnectPlayer\" to SS %ls", *PlayerId, *Url)
259 Вызывает SendMessage(Msg)
```

<a id="sym-463457"></a>

## FPixelStreamingSignallingConnection::RequestStreamerList

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 262 · function

```
void FPixelStreamingSignallingConnection::RequestStreamerList()
```

AST · строки 262–271

```
264 Объявляет — FJsonObjectPtr Json = MakeShared<FJsonObject>();
265 Вызывает Json->SetStringField(TEXT("type"), TEXT("listStreamers"))
267 Объявляет — const FString JsonStr = UE::PixelStreaming::ToString(Json, false);
268 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "-> SS: listStreamers\n%ls", *JsonStr)
270 Вызывает SendMessage(JsonStr)
```

<a id="sym-463458"></a>

## FPixelStreamingSignallingConnection::SendSubscribe

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 273 · function

```
void FPixelStreamingSignallingConnection::SendSubscribe(const FString & ToStreamerId)
```

AST · строки 273–283

```
275 Объявляет — FJsonObjectPtr SubscribeJson = MakeShared<FJsonObject>();
276 Вызывает SubscribeJson->SetStringField(TEXT("type"), TEXT("subscribe"))
277 Вызывает SubscribeJson->SetStringField(TEXT("streamerId"), ToStreamerId)
279 Объявляет — const FString SubscribeJsonStr = UE::PixelStreaming::ToString(SubscribeJson, false);
280 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "-> SS: subscribe\n%ls", *SubscribeJsonStr)
282 Вызывает SendMessage(SubscribeJsonStr)
```

<a id="sym-463459"></a>

## FPixelStreamingSignallingConnection::SendUnsubscribe

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 285 · function

```
void FPixelStreamingSignallingConnection::SendUnsubscribe()
```

AST · строки 285–294

```
287 Объявляет — FJsonObjectPtr UnsubscribeJson = MakeShared<FJsonObject>();
288 Вызывает UnsubscribeJson->SetStringField(TEXT("type"), TEXT("unsubscribe"))
290 Объявляет — const FString UnsubscribeJsonStr = UE::PixelStreaming::ToString(UnsubscribeJson, false);
291 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "-> SS: unsubscribe\n%ls", *UnsubscribeJsonStr)
293 Вызывает SendMessage(UnsubscribeJsonStr)
```

<a id="sym-463460"></a>

## FPixelStreamingSignallingConnection::SendOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 296 · function

```
void FPixelStreamingSignallingConnection::SendOffer(const webrtc::SessionDescriptionInterface & SDP)
```

AST · строки 296–307

```
298 Объявляет — FJsonObjectPtr OfferJson = MakeShared<FJsonObject>();
299 Вызывает OfferJson->SetStringField(TEXT("type"), TEXT("offer"))
301 Объявляет — FString SdpStr = UE::PixelStreaming::ToString(SDP);
302 Вызывает OfferJson->SetStringField(TEXT("sdp"), UE::PixelStreaming::ToString(SDP))
304 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "-> SS: offer\n%ls", *SdpStr)
306 Вызывает SendMessage(UE::PixelStreaming::ToString(OfferJson, false))
```

<a id="sym-463461"></a>

## FPixelStreamingSignallingConnection::SendAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 309 · function

```
void FPixelStreamingSignallingConnection::SendAnswer(const webrtc::SessionDescriptionInterface & SDP)
```

AST · строки 309–320

```
311 Объявляет — FJsonObjectPtr AnswerJson = MakeShared<FJsonObject>();
312 Вызывает AnswerJson->SetStringField(TEXT("type"), TEXT("answer"))
314 Объявляет — FString SdpStr = UE::PixelStreaming::ToString(SDP);
315 Вызывает AnswerJson->SetStringField(TEXT("sdp"), UE::PixelStreaming::ToString(SDP))
317 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "-> SS: answer\n%ls", *SdpStr)
319 Вызывает SendMessage(UE::PixelStreaming::ToString(AnswerJson, false))
```

<a id="sym-463462"></a>

## FPixelStreamingSignallingConnection::SendIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 322 · function

```
void FPixelStreamingSignallingConnection::SendIceCandidate(const webrtc::IceCandidateInterface & IceCandidate)
```

AST · строки 322–342

```
324 Объявляет — FJsonObjectPtr IceCandidateJson = MakeShared<FJsonObject>();
326 Вызывает IceCandidateJson->SetStringField(TEXT("type"), TEXT("iceCandidate"))
328 Объявляет — FJsonObjectPtr CandidateJson = MakeShared<FJsonObject>();
329 Вызывает CandidateJson->SetStringField(TEXT("sdpMid"), IceCandidate.sdp_mid().c_str())
330 Вызывает CandidateJson->SetNumberField(TEXT("sdpMLineIndex"), static_cast<double>(IceCandidate.sdp_mline_index()))
332 Объявляет — std::string CandidateAnsi;
333 Вызывает verifyf(IceCandidate.ToString(&CandidateAnsi), TEXT("Failed to serialize IceCandidate"))
334 Объявляет — FString CandidateStr = UE::PixelStreaming::ToString(CandidateAnsi);
335 Вызывает CandidateJson->SetStringField(TEXT("candidate"), CandidateStr)
337 Вызывает IceCandidateJson->SetObjectField(TEXT("candidate"), CandidateJson)
339 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "-> SS: ice-candidate\n%ls", *UE::PixelStreaming::ToString(IceCandidateJson))
341 Вызывает SendMessage(UE::PixelStreaming::ToString(IceCandidateJson, false))
```

<a id="sym-463463"></a>

## FPixelStreamingSignallingConnection::SetAutoReconnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 344 · function

```
void FPixelStreamingSignallingConnection::SetAutoReconnect(bool bAutoReconnect)
```

AST · строки 344–357

```
346 Если (bAutoReconnectEnabled == bAutoReconnect)
348   Завершает вызов без значения
351 Вызывает StopReconnectTimer()
352 Если (bAutoReconnect)
354   Вызывает StartReconnectTimer()
356 Записывает в bAutoReconnectEnabled значение bAutoReconnect
```

<a id="sym-463464"></a>

## FPixelStreamingSignallingConnection::SetKeepAlive

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 359 · function

```
void FPixelStreamingSignallingConnection::SetKeepAlive(bool bKeepAlive)
```

AST · строки 359–372

```
361 Если (bKeepAliveEnabled == bKeepAlive)
363   Завершает вызов без значения
366 Вызывает StopKeepAliveTimer()
367 Если (bKeepAlive)
369   Вызывает StartKeepAliveTimer()
371 Записывает в bKeepAliveEnabled значение bKeepAlive
```

<a id="sym-463465"></a>

## FPixelStreamingSignallingConnection::OnConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 374 · function

```
void FPixelStreamingSignallingConnection::OnConnected()
```

AST · строки 374–393

```
376 Вызывает UE_LOGF(LogPixelStreamingSS, Log, "Connected to SS %ls", *Url)
379 Вызывает StopReconnectTimer()
381 Вызывает Observer->OnSignallingConnected()
383 Если (bKeepAliveEnabled)
385   Вызывает StartKeepAliveTimer()
388 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
390   Вызывает Delegates->OnConnectedToSignallingServer.Broadcast()
391   Вызывает Delegates->OnConnectedToSignallingServerNative.Broadcast()
```

<a id="sym-463466"></a>

## FPixelStreamingSignallingConnection::OnPing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 395 · function

```
void FPixelStreamingSignallingConnection::OnPing(const FJsonObjectPtr & Json)
```

Передаёт управление UE_LOGF с аргументами LogPixelStreamingSS, Verbose, "Streamer got pinged.". Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "Streamer got pinged.")
```

<a id="sym-463467"></a>

## FPixelStreamingSignallingConnection::OnPong

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 399 · function

```
void FPixelStreamingSignallingConnection::OnPong(const FJsonObjectPtr & Json)
```

Передаёт управление UE_LOGF с аргументами LogPixelStreamingSS, Verbose, "Streamer got ponged.". Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "Streamer got ponged.")
```

<a id="sym-463468"></a>

## FPixelStreamingSignallingConnection::OnConnectionError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 404 · function

```
void FPixelStreamingSignallingConnection::OnConnectionError(const FString & Error)
```

AST · строки 404–422

```
406 Вызывает UE_LOGF(LogPixelStreamingSS, Log, "Failed to connect to SS %ls - signalling server may not be up yet. Message: \"%ls\"", *Url, *Error)
408 Вызывает Observer->OnSignallingError(Error)
410 Вызывает StopKeepAliveTimer()
412 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
414   Вызывает Delegates->OnDisconnectedFromSignallingServer.Broadcast()
415   Вызывает Delegates->OnDisconnectedFromSignallingServerNative.Broadcast()
418 Если (bAutoReconnectEnabled)
420   Вызывает StartReconnectTimer()
```

<a id="sym-463469"></a>

## FPixelStreamingSignallingConnection::OnClosed

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 424 · function

```
void FPixelStreamingSignallingConnection::OnClosed(int32 StatusCode,const FString & Reason,bool bWasClean)
```

AST · строки 424–442

```
426 Вызывает UE_LOGF(LogPixelStreamingSS, Log, "Closed connection to SS %ls - \n\tstatus %d\n\treason: %ls\n\twas clean: %ls", *Url, StatusCode, *Reason, bWasClean ? TEXT("true") : TEXT("false"))
428 Вызывает Observer->OnSignallingDisconnected(StatusCode, Reason, bWasClean)
430 Вызывает StopKeepAliveTimer()
432 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
434   Вызывает Delegates->OnDisconnectedFromSignallingServer.Broadcast()
435   Вызывает Delegates->OnDisconnectedFromSignallingServerNative.Broadcast()
438 Если (bAutoReconnectEnabled)
440   Вызывает StartReconnectTimer()
```

<a id="sym-463470"></a>

## FPixelStreamingSignallingConnection::OnMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 444 · function

```
void FPixelStreamingSignallingConnection::OnMessage(const FString & Msg)
```

AST · строки 444–471

```
446 Объявляет — FJsonObjectPtr JsonMsg;
447 Объявляет — const auto JsonReader = TJsonReaderFactory<TCHAR>::Create(Msg);
449 Если (!FJsonSerializer::Deserialize(JsonReader, JsonMsg))
451   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to parse SS message:\n%ls", *Msg)
452   Завершает вызов без значения
455 Объявляет — FString MsgType;
456 Если (!JsonMsg->TryGetStringField(TEXT("type"), MsgType))
458   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Cannot find `type` field in SS message:\n%ls", *Msg)
459   Завершает вызов без значения
462 Объявляет — TFunction<void(FJsonObjectPtr)>* Handler = MessageHandlers.Find(MsgType);
463 Если (Handler != nullptr)
465   Вызывает (*Handler)(JsonMsg)
467 Иначе
469   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Unsupported message `%ls` received from SS", *MsgType)
```

<a id="sym-463471"></a>

## FPixelStreamingSignallingConnection::OnBinaryMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 473 · function

```
void FPixelStreamingSignallingConnection::OnBinaryMessage(const uint8 * Data,int32 Length,bool bIsLastFragment)
```

AST · строки 473–479

```
475 Объявляет — FUTF8ToTCHAR Convert((const ANSICHAR*)Data, Length);
476 Объявляет — const TCHAR* PayloadChars = Convert.Get();
477 Объявляет — FString Msg = FString::ConstructFromPtrSize(PayloadChars, Convert.Length());
478 Вызывает OnMessage(Msg)
```

<a id="sym-463472"></a>

## FPixelStreamingSignallingConnection::RegisterHandler

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 481 · function

```
void FPixelStreamingSignallingConnection::RegisterHandler(const FString & messageType,const TFunction<void (FJsonObjectPtr)> & handler)
```

Передаёт управление MessageHandlers.Add с аргументами messageType, handler. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает MessageHandlers.Add(messageType, handler)
```

<a id="sym-463473"></a>

## FPixelStreamingSignallingConnection::OnIdRequested

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 487 · function

```
void FPixelStreamingSignallingConnection::OnIdRequested()
```

AST · строки 487–495

```
489 Объявляет — FJsonObjectPtr Json = MakeShared<FJsonObject>();
490 Вызывает Json->SetStringField(TEXT("type"), TEXT("endpointId"))
491 Вызывает Json->SetStringField(TEXT("id"), StreamerId)
492 Объявляет — FString Msg = UE::PixelStreaming::ToString(Json, false);
493 Вызывает UE_LOGF(LogPixelStreamingSS, Verbose, "-> SS: endpointId\n%ls", *Msg)
494 Вызывает SendMessage(Msg)
```

<a id="sym-463474"></a>

## FPixelStreamingSignallingConnection::OnConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 497 · function

```
void FPixelStreamingSignallingConnection::OnConfig(const FJsonObjectPtr & Json)
```

AST · строки 497–602

```
505 Объявляет — const TSharedPtr<FJsonObject>* PeerConnectionOptions = nullptr;
506 Если (!Json->TryGetObjectField(TEXT("peerConnectionOptions"), PeerConnectionOptions))
508   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Cannot find `peerConnectionOptions` field in SS config\n%ls", *UE::PixelStreaming::ToString(Json))
509   Завершает вызов без значения
512 Объявляет — webrtc::PeerConnectionInterface::RTCConfiguration RTCConfig;
514 Объявляет — const TArray<TSharedPtr<FJsonValue>>* IceServers = nullptr;
515 Если ((*PeerConnectionOptions)->TryGetArrayField(TEXT("iceServers"), IceServers))
517   Перебор — for (const TSharedPtr<FJsonValue>& IceServerVal : *IceServers)
519     Объявляет — const TSharedPtr<FJsonObject>* IceServerJson;
520     Если (!IceServerVal->TryGetObject(IceServerJson))
522       Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to parse SS config: `iceServer` - not an object\n%ls", *UE::PixelStreaming::ToString(*PeerConnectionOptions))
523       Завершает вызов без значения
526     Вызывает RTCConfig.servers.push_back(webrtc::PeerConnectionInterface::IceServer{})
527     Объявляет — webrtc::PeerConnectionInterface::IceServer& IceServer = RTCConfig.servers.back();
529     Объявляет — TArray<FString> Urls;
530     Если ((*IceServerJson)->TryGetStringArrayField(TEXT("urls"), Urls))
532       Перебор — for (const FString& UrlElem : Urls)
534         Вызывает IceServer.urls.push_back(UE::PixelStreaming::ToString(UrlElem))
537     Иначе
541       Объявляет — FString UrlsSingle;
542       Если ((*IceServerJson)->TryGetStringField(TEXT("urls"), UrlsSingle))
544         Вызывает IceServer.urls.push_back(UE::PixelStreaming::ToString(UrlsSingle))
548     Объявляет — FString Username;
549     Если ((*IceServerJson)->TryGetStringField(TEXT("username"), Username))
551       Записывает в IceServer.username значение UE::PixelStreaming::ToString(Username)
554     Объявляет — FString Credential;
555     Если ((*IceServerJson)->TryGetStringField(TEXT("credential"), Credential))
557       Записывает в IceServer.password значение UE::PixelStreaming::ToString(Credential)
563 Записывает в RTCConfig.sdp_semantics значение webrtc::SdpSemantics::kUnifiedPlan
565 Ветка препроцессора — #if WEBRTC_5414
566   Объявляет — int MinPort, MaxPort;
567   Записывает в MinPort значение UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCMinPort.GetValueOnAnyThread()
568   Записывает в MaxPort значение UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCMaxPort.GetValueOnAnyThread()
570   Если (MinPort < 0 || MinPort > 65535)
572     Вызывает UE_LOGF(LogPixelStreamingSS, Warning, "Invalid PixelStreaming.WebRTC.MinPort specified. Value must be within 0 to 65535 inclusive")
573     Записывает в MinPort значение 49152
574     Вызывает UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCMinPort->Set(MinPort, ECVF_SetByCode)
577   Если (MaxPort < 0 || MaxPort > 65535)
579     Вызывает UE_LOGF(LogPixelStreamingSS, Warning, "Invalid PixelStreaming.WebRTC.MaxPort specified. Value must be within 0 to 65535 inclusive")
580     Записывает в MaxPort значение 65535
581     Вызывает UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCMaxPort->Set(MaxPort, ECVF_SetByCode)
584   Если (MinPort > MaxPort)
586     Объявляет — int OldMax = MaxPort;
587     Записывает в MaxPort значение MinPort
588     Записывает в MinPort значение OldMax
591     Вызывает UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCMinPort->Set(MinPort, ECVF_SetByCode)
592     Вызывает UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCMaxPort->Set(MaxPort, ECVF_SetByCode)
595   Вызывает RTCConfig.set_min_port(MinPort)
596   Вызывает RTCConfig.set_max_port(MaxPort)
598   Вызывает RTCConfig.set_port_allocator_flags(UE::PixelStreaming::Settings::PortAllocatorParameters)
601 Вызывает Observer->OnSignallingConfig(RTCConfig)
```

<a id="sym-463475"></a>

## FPixelStreamingSignallingConnection::OnSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 604 · function

```
void FPixelStreamingSignallingConnection::OnSessionDescription(const FJsonObjectPtr & Json)
```

AST · строки 604–638

```
606 Объявляет — webrtc::SdpType Type = Json->GetStringField(TEXT("type")) == TEXT("offer") ? webrtc::SdpType::kOffer : webrtc::SdpType::kAnswer;
608 Объявляет — FString Sdp;
609 Если (!Json->TryGetStringField(TEXT("sdp"), Sdp))
611   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Cannot find `sdp` in Streamer's answer\n%ls", *UE::PixelStreaming::ToString(Json))
612   Завершает вызов без значения
615 Объявляет — FPixelStreamingPlayerId PlayerId;
616 Объявляет — bool bGotPlayerId = GetPlayerIdJson(Json, PlayerId);
617 Если (bGotPlayerId)
619   Объявляет — int MinBitrate;
620   Объявляет — int MaxBitrate;
621   Объявляет — bool bGotMinBitrate;
622   Объявляет — bool bGotMaxBitrate;
624   Записывает в bGotMinBitrate значение Json->TryGetNumberField(TEXT("minBitrate"), MinBitrate)
625   Записывает в bGotMaxBitrate значение Json->TryGetNumberField(TEXT("maxBitrate"), MaxBitrate)
627   Если (bGotMinBitrate && bGotMaxBitrate && MinBitrate > 0 && MaxBitrate > 0)
629     Вызывает Observer->OnPlayerRequestsBitrate(PlayerId, MinBitrate, MaxBitrate)
632   Вызывает Observer->OnSignallingSessionDescription(PlayerId, Type, Sdp)
634 Иначе
636   Вызывает Observer->OnSignallingSessionDescription(Type, Sdp)
```

<a id="sym-463476"></a>

## FPixelStreamingSignallingConnection::OnIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 640 · function

```
void FPixelStreamingSignallingConnection::OnIceCandidate(const FJsonObjectPtr & Json)
```

AST · строки 640–677

```
642 Объявляет — FPixelStreamingPlayerId PlayerId;
643 Объявляет — bool bGotPlayerId = GetPlayerIdJson(Json, PlayerId);
645 Объявляет — const FJsonObjectPtr* CandidateJson;
646 Если (!Json->TryGetObjectField(TEXT("candidate"), CandidateJson))
648   Вызывает PlayerError(PlayerId, TEXT("Failed to get `candiate` from remote `iceCandidate` message\n%s"), *UE::PixelStreaming::ToString(Json))
651 Объявляет — FString SdpMid;
652 Если (!(*CandidateJson)->TryGetStringField(TEXT("sdpMid"), SdpMid))
654   Вызывает PlayerError(PlayerId, TEXT("Failed to get `sdpMid` from remote `iceCandidate` message\n%s"), *UE::PixelStreaming::ToString(Json))
657 Объявляет — int32 SdpMLineIndex = 0;
658 Если (!(*CandidateJson)->TryGetNumberField(TEXT("sdpMlineIndex"), SdpMLineIndex))
660   Вызывает PlayerError(PlayerId, TEXT("Failed to get `sdpMlineIndex` from remote `iceCandidate` message\n%s"), *UE::PixelStreaming::ToString(Json))
663 Объявляет — FString CandidateStr;
664 Если (!(*CandidateJson)->TryGetStringField(TEXT("candidate"), CandidateStr))
666   Вызывает PlayerError(PlayerId, TEXT("Failed to get `candidate` from remote `iceCandidate` message\n%s"), *UE::PixelStreaming::ToString(Json))
669 Если (bGotPlayerId)
671   Вызывает Observer->OnSignallingRemoteIceCandidate(PlayerId, SdpMid, SdpMLineIndex, CandidateStr)
673 Иначе
675   Вызывает Observer->OnSignallingRemoteIceCandidate(SdpMid, SdpMLineIndex, CandidateStr)
```

<a id="sym-463477"></a>

## FPixelStreamingSignallingConnection::OnPlayerCount

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 679 · function

```
void FPixelStreamingSignallingConnection::OnPlayerCount(const FJsonObjectPtr & Json)
```

AST · строки 679–689

```
681 Объявляет — uint32 Count;
682 Если (!Json->TryGetNumberField(TEXT("count"), Count))
684   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to get `count` from `playerCount` message\n%ls", *UE::PixelStreaming::ToString(Json))
685   Завершает вызов без значения
688 Вызывает Observer->OnSignallingPlayerCount(Count)
```

<a id="sym-463478"></a>

## FPixelStreamingSignallingConnection::OnPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 691 · function

```
void FPixelStreamingSignallingConnection::OnPlayerConnected(const FJsonObjectPtr & Json)
```

AST · строки 691–716

```
693 Объявляет — FPixelStreamingPlayerId PlayerId;
694 Объявляет — bool bGotPlayerId = GetPlayerIdJson(Json, PlayerId);
695 Если (!bGotPlayerId)
697   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to get `playerId` from `join` message\n%ls", *UE::PixelStreaming::ToString(Json))
698   Завершает вызов без значения
701 Вызывает UE_LOGF(LogPixelStreamingSS, Log, "Got player connected, player id=%ls", *PlayerId)
703 Объявляет — FPixelStreamingPlayerConfig PlayerConfig;
706 Вызывает Json->TryGetBoolField(TEXT("dataChannel"), PlayerConfig.SupportsDataChannel)
709 Вызывает Json->TryGetBoolField(TEXT("sfu"), PlayerConfig.IsSFU)
712 Объявляет — bool bSendOffer = true;
713 Вызывает Json->TryGetBoolField(TEXT("sendOffer"), bSendOffer)
715 Вызывает Observer->OnSignallingPlayerConnected(PlayerId, PlayerConfig, bSendOffer)
```

<a id="sym-463479"></a>

## FPixelStreamingSignallingConnection::OnPlayerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 718 · function

```
void FPixelStreamingSignallingConnection::OnPlayerDisconnected(const FJsonObjectPtr & Json)
```

AST · строки 718–729

```
720 Объявляет — FPixelStreamingPlayerId PlayerId;
721 Объявляет — bool bGotPlayerId = GetPlayerIdJson(Json, PlayerId);
722 Если (!bGotPlayerId)
724   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to get `playerId` from `playerDisconnected` message\n%ls", *UE::PixelStreaming::ToString(Json))
725   Завершает вызов без значения
728 Вызывает Observer->OnSignallingPlayerDisconnected(PlayerId)
```

<a id="sym-463480"></a>

## FPixelStreamingSignallingConnection::OnSFUPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 731 · function

```
void FPixelStreamingSignallingConnection::OnSFUPeerDataChannels(const FJsonObjectPtr & Json)
```

AST · строки 731–766

```
733 Объявляет — FPixelStreamingPlayerId SFUId;
734 Объявляет — bool bSuccess = GetPlayerIdJson(Json, SFUId, TEXT("sfuId"));
735 Если (!bSuccess)
737   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to get `sfuId` from `streamerDataChannels` message\n%ls", *UE::PixelStreaming::ToString(Json))
738   Завершает вызов без значения
741 Объявляет — FPixelStreamingPlayerId PlayerId;
742 Записывает в bSuccess значение GetPlayerIdJson(Json, PlayerId, TEXT("playerId"))
743 Если (!bSuccess)
745   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to get `playerId` from `streamerDataChannels` message\n%ls", *UE::PixelStreaming::ToString(Json))
746   Завершает вызов без значения
749 Объявляет — int32 SendStreamId;
750 Записывает в bSuccess значение Json->TryGetNumberField(TEXT("sendStreamId"), SendStreamId)
751 Если (!bSuccess)
753   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to get `sendStreamId` from `streamerDataChannels` message\n%ls", *UE::PixelStreaming::ToString(Json))
754   Завершает вызов без значения
757 Объявляет — int32 RecvStreamId;
758 Записывает в bSuccess значение Json->TryGetNumberField(TEXT("recvStreamId"), RecvStreamId)
759 Если (!bSuccess)
761   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to get `recvStreamId` from `streamerDataChannels` message\n%ls", *UE::PixelStreaming::ToString(Json))
762   Завершает вызов без значения
765 Вызывает Observer->OnSignallingSFUPeerDataChannels(SFUId, PlayerId, SendStreamId, RecvStreamId)
```

<a id="sym-463481"></a>

## FPixelStreamingSignallingConnection::OnPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 768 · function

```
void FPixelStreamingSignallingConnection::OnPeerDataChannels(const FJsonObjectPtr & Json)
```

AST · строки 768–783

```
770 Объявляет — int32 SendStreamId = 0;
771 Если (!Json->TryGetNumberField(TEXT("sendStreamId"), SendStreamId))
773   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to get `sendStreamId` from remote `peerDataChannels` message\n%ls", *UE::PixelStreaming::ToString(Json))
774   Завершает вызов без значения
776 Объявляет — int32 RecvStreamId = 0;
777 Если (!Json->TryGetNumberField(TEXT("recvStreamId"), RecvStreamId))
779   Вызывает UE_LOGF(LogPixelStreamingSS, Error, "Failed to get `recvStreamId` from remote `peerDataChannels` message\n%ls", *UE::PixelStreaming::ToString(Json))
780   Завершает вызов без значения
782 Вызывает Observer->OnSignallingPeerDataChannels(SendStreamId, RecvStreamId)
```

<a id="sym-463482"></a>

## FPixelStreamingSignallingConnection::OnStreamerList

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 785 · function

```
void FPixelStreamingSignallingConnection::OnStreamerList(const FJsonObjectPtr & Json)
```

AST · строки 785–797

```
787 Объявляет — TArray<FString> ResultList;
788 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonStreamerIds = nullptr;
789 Если (Json->TryGetArrayField(TEXT("ids"), JsonStreamerIds))
791   Перебор — for (auto& JsonId : *JsonStreamerIds)
793     Вызывает ResultList.Add(JsonId->AsString())
796 Вызывает Observer->OnSignallingStreamerList(ResultList)
```

<a id="sym-463483"></a>

## FPixelStreamingSignallingConnection::SetPlayerIdJson

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 799 · function

```
void FPixelStreamingSignallingConnection::SetPlayerIdJson(FJsonObjectPtr & JsonObject,FPixelStreamingPlayerId PlayerId)
```

AST · строки 799–811

```
801 Объявляет — bool bSendAsInteger = UE::PixelStreaming::Settings::CVarSendPlayerIdAsInteger.GetValueOnAnyThread();
802 Если (bSendAsInteger)
804   Объявляет — int32 PlayerIdAsInt = PlayerIdToInt(PlayerId);
805   Вызывает JsonObject->SetNumberField(TEXT("playerId"), PlayerIdAsInt)
807 Иначе
809   Вызывает JsonObject->SetStringField(TEXT("playerId"), PlayerId)
```

<a id="sym-463484"></a>

## FPixelStreamingSignallingConnection::GetPlayerIdJson

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 813 · function

```
bool FPixelStreamingSignallingConnection::GetPlayerIdJson(const FJsonObjectPtr & Json,FPixelStreamingPlayerId & OutPlayerId,const FString & FieldId)
```

AST · строки 813–830

```
815 Объявляет — bool bSendAsInteger = UE::PixelStreaming::Settings::CVarSendPlayerIdAsInteger.GetValueOnAnyThread();
816 Если (bSendAsInteger)
818   Объявляет — uint32 PlayerIdInt;
819   Если (Json->TryGetNumberField(FieldId, PlayerIdInt))
821     Записывает в OutPlayerId значение ToPlayerId(PlayerIdInt)
822     Возвращает true
825 Иначе
825   Если (Json->TryGetStringField(FieldId, OutPlayerId))
827     Возвращает true
829 Возвращает false
```

<a id="sym-463485"></a>

## UE::PixelStreamingSignallingConnection::Private::GetTimerManager

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 834 · function

```
FTimerManager * UE::PixelStreamingSignallingConnection::Private::GetTimerManager()
```

AST с фрагментами · строки 834–860

```
836 Ветка препроцессора — #if WITH_EDITOR
837   Если (GEditor)
840     Если (GEditor->IsTimerManagerValid())
842       Возвращает &GEditor->GetTimerManager().Get()
845   Фрагмент с неоднозначным синтаксисом — else
849 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
850 Перебор — for (const FWorldContext& WorldContext : WorldContexts)
852   Если (WorldContext.WorldType == EWorldType::Game && WorldContext.OwningGameInstance)
854     Возвращает &WorldContext.OwningGameInstance->GetTimerManager()
859 Возвращает nullptr
```

<a id="sym-463486"></a>

## FPixelStreamingSignallingConnection::StartKeepAliveTimer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 863 · function

```
void FPixelStreamingSignallingConnection::StartKeepAliveTimer()
```

AST · строки 863–892

```
867 Вызывает SafeGameThreadExecute([this]() { using namespace UE::PixelStreamingSignallingConnection::Private; FTimerManager* TimerManager = GetTimerManager(); if (TimerManager && !TimerManager->IsTimerActive(TimerHandle_KeepAlive)) { TimerManager->SetTimer(TimerHandle_KeepAlive, FTimerDelegate::CreateLambda([this, TimerManager, TimerHandle = TimerHandle_KeepAlive, WeakSemaphore = AliveSemaphore.ToWeakPtr()]() { if (WeakSemaphore.IsValid()) { FJsonObjectPtr Json = MakeShared<FJsonObject>(); const double UnixTime = FDateTime::UtcNow().ToUnixTimestamp(); Json->SetStringField(TEXT("type"), TEXT("ping")); Json->SetNumberField(TEXT("time"), UnixTime); SendMessage(UE::PixelStreaming::ToString(Json, false)); } else { // Owning connection has gone away for whatever reason. Clear this timer. // TimerHandle captured is const and we cant use TimerHandle_KeepAlive because 'this' might have been deleted. // ClearTimer takes a non const reference so we cant use TimerHandle. FTimerHandle Handle = TimerHandle; TimerManager->ClearTimer(Handle); } }), KEEP_ALIVE_INTERVAL, true); } })
```

<a id="sym-463487"></a>

## FPixelStreamingSignallingConnection::StartKeepAliveTimer::__anon253ffcda1502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 867 · function

```
FPixelStreamingSignallingConnection::StartKeepAliveTimer::__anon253ffcda1502()
```

Лямбда AST · строки 867–891

```
867 Захват лямбды — [this]
868 Объявляет — using namespace UE::PixelStreamingSignallingConnection::Private;
869 Объявляет — FTimerManager* TimerManager = GetTimerManager();
870 Если (TimerManager && !TimerManager->IsTimerActive(TimerHandle_KeepAlive))
872   Вызывает TimerManager->SetTimer(TimerHandle_KeepAlive, FTimerDelegate::CreateLambda([this, TimerManager, TimerHandle = TimerHandle_KeepAlive, WeakSemaphore = AliveSemaphore.ToWeakPtr()]() { if (WeakSemaphore.IsValid()) { FJsonObjectPtr Json = MakeShared<FJsonObject>(); const double UnixTime = FDateTime::UtcNow().ToUnixTimestamp(); Json->SetStringField(TEXT("type"), TEXT("ping")); Json->SetNumberField(TEXT("time"), UnixTime); SendMessage(UE::PixelStreaming::ToString(Json, false)); } else { // Owning connection has gone away for whatever reason. Clear this timer. // TimerHandle captured is const and we cant use TimerHandle_KeepAlive because 'this' might have been deleted. // ClearTimer takes a non const reference so we cant use TimerHandle. FTimerHandle Handle = TimerHandle; TimerManager->ClearTimer(Handle); } }), KEEP_ALIVE_INTERVAL, true)
```

<a id="sym-463488"></a>

## FPixelStreamingSignallingConnection::StartKeepAliveTimer::__anon253ffcda1502::__anon253ffcda1602

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 872 · function

```
FPixelStreamingSignallingConnection::StartKeepAliveTimer::__anon253ffcda1502::__anon253ffcda1602()
```

Лямбда AST · строки 872–889

```
872 Захват лямбды — [this, TimerManager, TimerHandle = TimerHandle_KeepAlive, WeakSemaphore = AliveSemaphore.ToWeakPtr()]
873 Если (WeakSemaphore.IsValid())
875   Объявляет — FJsonObjectPtr Json = MakeShared<FJsonObject>();
876   Объявляет — const double UnixTime = FDateTime::UtcNow().ToUnixTimestamp();
877   Вызывает Json->SetStringField(TEXT("type"), TEXT("ping"))
878   Вызывает Json->SetNumberField(TEXT("time"), UnixTime)
879   Вызывает SendMessage(UE::PixelStreaming::ToString(Json, false))
881 Иначе
886   Объявляет — FTimerHandle Handle = TimerHandle;
887   Вызывает TimerManager->ClearTimer(Handle)
```

<a id="sym-463489"></a>

## FPixelStreamingSignallingConnection::StopKeepAliveTimer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 894 · function

```
void FPixelStreamingSignallingConnection::StopKeepAliveTimer()
```

AST · строки 894–907

```
899 Вызывает SafeGameThreadExecuteAndWait(MAX_uint32, [this]() { using namespace UE::PixelStreamingSignallingConnection::Private; FTimerManager* TimerManager = GetTimerManager(); if (TimerManager) { TimerManager->ClearTimer(TimerHandle_KeepAlive); } })
```

<a id="sym-463490"></a>

## FPixelStreamingSignallingConnection::StopKeepAliveTimer::__anon253ffcda1702

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 899 · function

```
FPixelStreamingSignallingConnection::StopKeepAliveTimer::__anon253ffcda1702()
```

Лямбда AST · строки 899–906

```
899 Захват лямбды — [this]
900 Объявляет — using namespace UE::PixelStreamingSignallingConnection::Private;
901 Объявляет — FTimerManager* TimerManager = GetTimerManager();
902 Если (TimerManager)
904   Вызывает TimerManager->ClearTimer(TimerHandle_KeepAlive)
```

<a id="sym-463491"></a>

## FPixelStreamingSignallingConnection::StartReconnectTimer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 909 · function

```
void FPixelStreamingSignallingConnection::StartReconnectTimer()
```

AST · строки 909–931

```
912 Вызывает SafeGameThreadExecute([this]() { if (IsEngineExitRequested()) { return; } using namespace UE::PixelStreamingSignallingConnection::Private; FTimerManager* TimerManager = GetTimerManager(); if (TimerManager && !TimerManager->IsTimerActive(TimerHandle_Reconnect)) { float ReconnectInterval = UE::PixelStreaming::Settings::CVarPixelStreamingSignalingReconnectInterval.GetValueOnAnyThread(); FTimerDelegate delegate = FTimerDelegate::CreateLambda([this, WeakSemaphore = AliveSemaphore.ToWeakPtr()]() { if (WeakSemaphore.IsValid()) { Connect(Url, true); } }); TimerManager->SetTimer(TimerHandle_Reconnect, delegate, ReconnectInterval, true); } })
```

<a id="sym-463492"></a>

## FPixelStreamingSignallingConnection::StartReconnectTimer::__anon253ffcda1802

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 912 · function

```
FPixelStreamingSignallingConnection::StartReconnectTimer::__anon253ffcda1802()
```

Лямбда AST · строки 912–930

```
912 Захват лямбды — [this]
913 Если (IsEngineExitRequested())
915   Завершает вызов без значения
917 Объявляет — using namespace UE::PixelStreamingSignallingConnection::Private;
918 Объявляет — FTimerManager* TimerManager = GetTimerManager();
919 Если (TimerManager && !TimerManager->IsTimerActive(TimerHandle_Reconnect))
921   Объявляет — float ReconnectInterval = UE::PixelStreaming::Settings::CVarPixelStreamingSignalingReconnectInterval.GetValueOnAnyThread();
922   Объявляет — FTimerDelegate delegate = FTimerDelegate::CreateLambda([this, WeakSemaphore = AliveSemaphore.ToWeakPtr()]() { if (WeakSemaphore.IsValid()) { Connect(Url, true); } });
928   Вызывает TimerManager->SetTimer(TimerHandle_Reconnect, delegate, ReconnectInterval, true)
```

<a id="sym-463493"></a>

## FPixelStreamingSignallingConnection::StartReconnectTimer::__anon253ffcda1802::__anon253ffcda1902

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 922 · function

```
FPixelStreamingSignallingConnection::StartReconnectTimer::__anon253ffcda1802::__anon253ffcda1902()
```

Лямбда AST · строки 922–927

```
922 Захват лямбды — [this, WeakSemaphore = AliveSemaphore.ToWeakPtr()]
923 Если (WeakSemaphore.IsValid())
925   Вызывает Connect(Url, true)
```

<a id="sym-463494"></a>

## FPixelStreamingSignallingConnection::StopReconnectTimer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 933 · function

```
void FPixelStreamingSignallingConnection::StopReconnectTimer()
```

AST · строки 933–948

```
936 Вызывает SafeGameThreadExecute([this]() { if (IsEngineExitRequested()) { return; } using namespace UE::PixelStreamingSignallingConnection::Private; FTimerManager* TimerManager = GetTimerManager(); if (TimerManager) { TimerManager->ClearTimer(TimerHandle_Reconnect); } })
```

<a id="sym-463495"></a>

## FPixelStreamingSignallingConnection::StopReconnectTimer::__anon253ffcda1a02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 936 · function

```
FPixelStreamingSignallingConnection::StopReconnectTimer::__anon253ffcda1a02()
```

Лямбда AST · строки 936–947

```
936 Захват лямбды — [this]
937 Если (IsEngineExitRequested())
939   Завершает вызов без значения
941 Объявляет — using namespace UE::PixelStreamingSignallingConnection::Private;
942 Объявляет — FTimerManager* TimerManager = GetTimerManager();
943 Если (TimerManager)
945   Вызывает TimerManager->ClearTimer(TimerHandle_Reconnect)
```

<a id="sym-463496"></a>

## FPixelStreamingSignallingConnection::SendMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 950 · function

```
void FPixelStreamingSignallingConnection::SendMessage(const FString & Msg)
```

AST · строки 950–956

```
952 Если (WebSocket && WebSocket->IsConnected())
954   Вызывает WebSocket->Send(Msg)
```

<a id="sym-463497"></a>

## FPixelStreamingSignallingConnection::PlayerError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingSignallingConnection.cpp, строка 958 · function

```
void FPixelStreamingSignallingConnection::PlayerError(FPixelStreamingPlayerId PlayerId,const FString & Msg)
```

AST · строки 958–962

```
960 Вызывает UE_LOGF(LogPixelStreamingSS, Error, "player %ls: %ls", *PlayerId, *Msg)
961 Вызывает SendDisconnectPlayer(PlayerId, Msg)
```

<a id="sym-463498"></a>

## UE::PixelStreaming::ExtendJsonWithField

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingUtils.cpp, строка 12 · function

```
void UE::PixelStreaming::ExtendJsonWithField(const FString & Descriptor,FString FieldName,FString StringValue,FString & OutNewDescriptor,bool & OutSuccess)
```

AST · строки 12–31

```
14 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
16 Если (!Descriptor.IsEmpty())
18   Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Descriptor);
19   Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid())
21     Записывает в OutSuccess значение false
22     Завершает вызов без значения
26 Объявляет — TSharedRef<FJsonValueString> JsonValueObject = MakeShareable(new FJsonValueString(StringValue));
27 Вызывает JsonObject->SetField(FieldName, JsonValueObject)
29 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&OutNewDescriptor);
30 Записывает в OutSuccess значение FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter)
```

<a id="sym-463499"></a>

## UE::PixelStreaming::ExtractJsonFromDescriptor

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingUtils.cpp, строка 33 · function

```
void UE::PixelStreaming::ExtractJsonFromDescriptor(FString Descriptor,FString FieldName,FString & OutStringValue,bool & OutSuccess)
```

AST · строки 33–74

```
42 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
44 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Descriptor);
45 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
47   Объявляет — const TSharedPtr<FJsonObject>* JsonObjectPtr = &JsonObject;
50   Объявляет — FString OriginalFieldName = FieldName;
51   Если (FieldName.Contains(TEXT(".")))
53     Объявляет — TArray<FString> FieldComponents;
54     Вызывает FieldName.ParseIntoArray(FieldComponents, TEXT("."))
55     Записывает в FieldName значение FieldComponents.Pop()
57     Перебор — for (const FString& FieldComponent : FieldComponents)
59       Если (!(*JsonObjectPtr)->TryGetObjectField(FieldComponent, JsonObjectPtr))
62         Записывает в OutSuccess значение (*JsonObjectPtr)->TryGetStringField(OriginalFieldName, OutStringValue)
63         Завершает вызов без значения
68   Записывает в OutSuccess значение (*JsonObjectPtr)->TryGetStringField(FieldName, OutStringValue)
70 Иначе
72   Записывает в OutSuccess значение false
```

<a id="sym-463500"></a>

## FPixelStreamingVideoInput::FPixelStreamingVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInput.cpp, строка 11 · function

```
FPixelStreamingVideoInput::FPixelStreamingVideoInput()
```

AST · строки 11–15

```
12 Инициализирует — : StreamId(NextStreamId++)
14 Вызывает CreateFrameCapturer()
```

<a id="sym-463501"></a>

## FPixelStreamingVideoInput::AddOutputFormat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInput.cpp, строка 17 · function

```
void FPixelStreamingVideoInput::AddOutputFormat(int32 Format)
```

AST · строки 17–21

```
19 Вызывает PreInitFormats.Add(Format)
20 Вызывает FrameCapturer->AddOutputFormat(Format)
```

<a id="sym-463502"></a>

## FPixelStreamingVideoInput::OnFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInput.cpp, строка 23 · function

```
void FPixelStreamingVideoInput::OnFrame(const IPixelCaptureInputFrame & InputFrame)
```

AST · строки 23–40

```
25 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming Video Input Frame", PixelStreamingChannel)
26 Если (LastFrameWidth != -1 && LastFrameHeight != -1)
28   Если (InputFrame.GetWidth() != LastFrameWidth || InputFrame.GetHeight() != LastFrameHeight)
30     Вызывает CreateFrameCapturer()
34 Записывает в Ready значение true
36 Записывает в LastFrameWidth значение InputFrame.GetWidth()
37 Записывает в LastFrameHeight значение InputFrame.GetHeight()
39 Вызывает FrameCapturer->Capture(InputFrame)
```

<a id="sym-463503"></a>

## FPixelStreamingVideoInput::GetFrameBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInput.cpp, строка 42 · function

```
rtc::scoped_refptr<webrtc::VideoFrameBuffer> FPixelStreamingVideoInput::GetFrameBuffer()
```

AST · строки 42–49

```
44 Ветка препроцессора — #if WEBRTC_5414
45   Возвращает rtc::make_ref_counted<UE::PixelStreaming::FFrameBufferMultiFormatLayered>(FrameCapturer, StreamId, FIntPoint(LastFrameWidth, LastFrameHeight))
46   Ветка препроцессора — #else
47     Возвращает new rtc::RefCountedObject<UE::PixelStreaming::FFrameBufferMultiFormatLayered>(FrameCapturer, StreamId, FIntPoint(LastFrameWidth, LastFrameHeight))
```

<a id="sym-463504"></a>

## FPixelStreamingVideoInput::GetEmptyFrameBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInput.cpp, строка 51 · function

```
rtc::scoped_refptr<webrtc::VideoFrameBuffer> FPixelStreamingVideoInput::GetEmptyFrameBuffer()
```

AST · строки 51–58

```
53 Ветка препроцессора — #if WEBRTC_5414
54   Возвращает rtc::make_ref_counted<UE::PixelStreaming::FFrameBufferMultiFormatLayered>(nullptr, StreamId, FIntPoint(LastFrameWidth, LastFrameHeight))
55   Ветка препроцессора — #else
56     Возвращает new rtc::RefCountedObject<UE::PixelStreaming::FFrameBufferMultiFormatLayered>(nullptr, StreamId, FIntPoint(LastFrameWidth, LastFrameHeight))
```

<a id="sym-463505"></a>

## FPixelStreamingVideoInput::RequestFormat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInput.cpp, строка 60 · function

```
TSharedPtr<IPixelCaptureOutputFrame> FPixelStreamingVideoInput::RequestFormat(int32 Format,TOptional<FIntPoint> Resolution)
```

AST · строки 60–71

```
62 Если (FrameCapturer != nullptr)
64   Если (!Resolution.IsSet())
66     Записывает в Resolution значение { LastFrameWidth, LastFrameHeight }
68   Возвращает FrameCapturer->RequestFormat(Format, *Resolution)
70 Возвращает nullptr
```

<a id="sym-463506"></a>

## FPixelStreamingVideoInput::CreateFrameCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInput.cpp, строка 73 · function

```
void FPixelStreamingVideoInput::CreateFrameCapturer()
```

AST · строки 73–89

```
75 Если (FrameCapturer != nullptr)
77   Вызывает FrameCapturer->OnDisconnected()
78   Вызывает FrameCapturer->OnComplete.Remove(CaptureCompleteHandle)
79   Записывает в FrameCapturer значение nullptr
82 Записывает в FrameCapturer значение FPixelCaptureCapturerMultiFormat::Create(this)
83 Записывает в CaptureCompleteHandle значение FrameCapturer->OnComplete.AddRaw(this, &FPixelStreamingVideoInput::OnCaptureComplete)
85 Перебор — for (auto& Format : PreInitFormats)
87   Вызывает FrameCapturer->AddOutputFormat(Format)
```

<a id="sym-463507"></a>

## FPixelStreamingVideoInput::OnCaptureComplete

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInput.cpp, строка 91 · function

```
void FPixelStreamingVideoInput::OnCaptureComplete()
```

Передаёт управление OnFrameCaptured.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает OnFrameCaptured.Broadcast()
```

<a id="sym-463508"></a>

## FPixelStreamingVideoInput::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInput.cpp, строка 96 · function

```
FString FPixelStreamingVideoInput::ToString()
```

Возвращает результат TEXT с аргументами "a Video Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает TEXT("a Video Input")
```

<a id="sym-463509"></a>

## FPixelStreamingVideoInput::GetUniqueStreamId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInput.cpp, строка 101 · function

```
uint32 FPixelStreamingVideoInput::GetUniqueStreamId()
```

AST · строки 101–104

```
103 Возвращает NextStreamId++
```

<a id="sym-463510"></a>

## FPixelStreamingVideoInputBackBuffer::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputBackBuffer.cpp, строка 14 · function

```
TSharedPtr<FPixelStreamingVideoInputBackBuffer> FPixelStreamingVideoInputBackBuffer::Create()
```

AST · строки 14–35

```
17 Если (!FSlateApplication::IsInitialized())
19   Возвращает nullptr
22 Объявляет — TSharedPtr<FPixelStreamingVideoInputBackBuffer> NewInput = TSharedPtr<FPixelStreamingVideoInputBackBuffer>(new FPixelStreamingVideoInputBackBuffer());
23 Объявляет — TWeakPtr<FPixelStreamingVideoInputBackBuffer> WeakInput = NewInput;
26 Вызывает UE::PixelStreaming::DoOnGameThread([WeakInput]() { if (TSharedPtr<FPixelStreamingVideoInputBackBuffer> Input = WeakInput.Pin()) { FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer(); Input->DelegateHandle = Renderer->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputBackBuffer::OnBackBufferReady); } })
34 Возвращает NewInput
```

<a id="sym-463511"></a>

## FPixelStreamingVideoInputBackBuffer::Create::__anon59bdf9d40102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputBackBuffer.cpp, строка 26 · function

```
FPixelStreamingVideoInputBackBuffer::Create::__anon59bdf9d40102()
```

Лямбда AST · строки 26–32

```
26 Захват лямбды — [WeakInput]
27 Если (TSharedPtr<FPixelStreamingVideoInputBackBuffer> Input = WeakInput.Pin())
29   Объявляет — FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer();
30   Записывает в Input->DelegateHandle значение Renderer->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputBackBuffer::OnBackBufferReady)
```

<a id="sym-463512"></a>

## FPixelStreamingVideoInputBackBuffer::~FPixelStreamingVideoInputBackBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputBackBuffer.cpp, строка 37 · function

```
FPixelStreamingVideoInputBackBuffer::~FPixelStreamingVideoInputBackBuffer()
```

AST · строки 37–45

```
39 Если (!IsEngineExitRequested())
41   Вызывает UE::PixelStreaming::DoOnGameThread([HandleCopy = DelegateHandle]() { FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().Remove(HandleCopy); })
```

<a id="sym-463513"></a>

## FPixelStreamingVideoInputBackBuffer::~FPixelStreamingVideoInputBackBuffer::__anon59bdf9d40202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputBackBuffer.cpp, строка 41 · function

```
FPixelStreamingVideoInputBackBuffer::~FPixelStreamingVideoInputBackBuffer::__anon59bdf9d40202()
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — [HandleCopy = DelegateHandle]
42 Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().Remove(HandleCopy)
```

<a id="sym-463514"></a>

## FPixelStreamingVideoInputBackBuffer::OnBackBufferReady

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputBackBuffer.cpp, строка 47 · function

```
void FPixelStreamingVideoInputBackBuffer::OnBackBufferReady(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

AST · строки 47–50

```
49 Вызывает OnFrame(FPixelCaptureInputFrameRHI(ViewportProvider.GetBackBufferResource()))
```

<a id="sym-463515"></a>

## FPixelStreamingVideoInputBackBuffer::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputBackBuffer.cpp, строка 52 · function

```
FString FPixelStreamingVideoInputBackBuffer::ToString()
```

Возвращает результат TEXT с аргументами "the Back Buffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT("the Back Buffer")
```

<a id="sym-463516"></a>

## FPixelStreamingVideoInputI420::CreateCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputI420.cpp, строка 10 · function

```
TSharedPtr<FPixelCaptureCapturer> FPixelStreamingVideoInputI420::CreateCapturer(int32 FinalFormat,FIntPoint Resolution)
```

AST · строки 10–26

```
12 Выбор ветви — switch (FinalFormat)
14   Ветка PixelCaptureBufferFormat::FORMAT_RHI
16     Возвращает FPixelCaptureCapturerI420ToRHI::Create()
18   Ветка PixelCaptureBufferFormat::FORMAT_I420
20     Возвращает FPixelCaptureCapturerI420::Create()
22   Ветка default
23     Вызывает UE_LOGF(LogPixelStreaming, Error, "Unsupported final format %d", FinalFormat)
24     Возвращает nullptr
```

<a id="sym-463517"></a>

## FPixelStreamingVideoInputMediaCapture::CreateActiveViewportCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputMediaCapture.cpp, строка 13 · function

```
TSharedPtr<FPixelStreamingVideoInputMediaCapture> FPixelStreamingVideoInputMediaCapture::CreateActiveViewportCapture()
```

AST · строки 13–18

```
15 Объявляет — TSharedPtr<FPixelStreamingVideoInputMediaCapture> NewInput = MakeShared<FPixelStreamingVideoInputMediaCapture>();
16 Вызывает NewInput->LateStartActiveViewportCapture()
17 Возвращает NewInput
```

<a id="sym-463518"></a>

## FPixelStreamingVideoInputMediaCapture::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputMediaCapture.cpp, строка 20 · function

```
TSharedPtr<FPixelStreamingVideoInputMediaCapture> FPixelStreamingVideoInputMediaCapture::Create(TObjectPtr<UPixelStreamingMediaIOCapture> MediaCapture)
```

AST · строки 20–25

```
22 Объявляет — TSharedPtr<FPixelStreamingVideoInputMediaCapture> VideoInput = MakeShared<FPixelStreamingVideoInputMediaCapture>(MediaCapture);
23 Вызывает MediaCapture->SetVideoInput(VideoInput)
24 Возвращает VideoInput
```

<a id="sym-463519"></a>

## FPixelStreamingVideoInputMediaCapture::FPixelStreamingVideoInputMediaCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputMediaCapture.cpp, строка 27 · function

```
FPixelStreamingVideoInputMediaCapture::FPixelStreamingVideoInputMediaCapture(TObjectPtr<UPixelStreamingMediaIOCapture> InMediaCapture)
```

AST · строки 27–30

```
28 Инициализирует — : MediaCapture(InMediaCapture)
29 Пустое тело функции.
```

<a id="sym-463520"></a>

## FPixelStreamingVideoInputMediaCapture::FPixelStreamingVideoInputMediaCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputMediaCapture.cpp, строка 32 · function

```
FPixelStreamingVideoInputMediaCapture::FPixelStreamingVideoInputMediaCapture()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-463521"></a>

## FPixelStreamingVideoInputMediaCapture::~FPixelStreamingVideoInputMediaCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputMediaCapture.cpp, строка 36 · function

```
FPixelStreamingVideoInputMediaCapture::~FPixelStreamingVideoInputMediaCapture()
```

AST · строки 36–45

```
40 Если (!IsEngineExitRequested() && MediaCapture)
42   Вызывает MediaCapture->OnStateChangedNative.RemoveAll(this)
43   Вызывает MediaCapture->RemoveFromRoot()
```

<a id="sym-463522"></a>

## FPixelStreamingVideoInputMediaCapture::StartActiveViewportCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputMediaCapture.cpp, строка 47 · function

```
void FPixelStreamingVideoInputMediaCapture::StartActiveViewportCapture()
```

AST · строки 47–75

```
50 Если (OnFrameEndDelegateHandle.IsSet())
52   Вызывает FCoreDelegates::OnEndFrame.Remove(OnFrameEndDelegateHandle.GetValue())
53   Вызывает OnFrameEndDelegateHandle.Reset()
56 Если (MediaCapture)
58   Вызывает MediaCapture->OnStateChangedNative.RemoveAll(this)
59   Вызывает MediaCapture->RemoveFromRoot()
62 Записывает в MediaCapture значение NewObject<UPixelStreamingMediaIOCapture>()
63 Вызывает MediaCapture->AddToRoot()
64 Вызывает MediaCapture->SetMediaOutput(NewObject<UPixelStreamingMediaIOOutput>())
65 Вызывает MediaCapture->SetVideoInput(AsShared())
66 Вызывает MediaCapture->OnStateChangedNative.AddSP(this, &FPixelStreamingVideoInputMediaCapture::OnCaptureActiveViewportStateChanged)
68 Объявляет — FMediaCaptureOptions Options;
69 Записывает в Options.bSkipFrameWhenRunningExpensiveTasks значение false
70 Записывает в Options.OverrunAction значение EMediaCaptureOverrunAction::Skip
71 Записывает в Options.ResizeMethod значение EMediaCaptureResizeMethod::ResizeInCapturePass
74 Вызывает MediaCapture->CaptureActiveSceneViewport(Options)
```

<a id="sym-463523"></a>

## FPixelStreamingVideoInputMediaCapture::LateStartActiveViewportCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputMediaCapture.cpp, строка 77 · function

```
void FPixelStreamingVideoInputMediaCapture::LateStartActiveViewportCapture()
```

AST · строки 77–81

```
80 Записывает в OnFrameEndDelegateHandle значение FCoreDelegates::OnEndFrame.AddSP(this, &FPixelStreamingVideoInputMediaCapture::StartActiveViewportCapture)
```

<a id="sym-463524"></a>

## FPixelStreamingVideoInputMediaCapture::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputMediaCapture.cpp, строка 83 · function

```
FString FPixelStreamingVideoInputMediaCapture::ToString()
```

Возвращает результат TEXT с аргументами "Video Input Media Capture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TEXT("Video Input Media Capture")
```

<a id="sym-463525"></a>

## FPixelStreamingVideoInputMediaCapture::CreateCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputMediaCapture.cpp, строка 88 · function

```
TSharedPtr<FPixelCaptureCapturer> FPixelStreamingVideoInputMediaCapture::CreateCapturer(int32 FinalFormat,FIntPoint Resolution)
```

AST · строки 88–131

```
90 Выбор ветви — switch (FinalFormat)
92   Ветка PixelCaptureBufferFormat::FORMAT_RHI
94     Если (FPixelStreamingSettings::GetSimulcastParameters().Layers.Num() == 1 && FPixelStreamingSettings::GetSimulcastParameters().Layers[0].Scaling == 1.0)
99       Возвращает FPixelCaptureCapturerRHINoCopy::Create()
101     Иначе
106       Если (FPixelStreamingSettings::GetCaptureUseFence())
108         Возвращает FPixelCaptureCapturerRHI::Create({ .OutputResolution = Resolution })
110       Иначе
112         Возвращает FPixelCaptureCapturerRHIRDG::Create({ .OutputResolution = Resolution })
116   Ветка PixelCaptureBufferFormat::FORMAT_I420
118     Если (FPixelStreamingSettings::GetVPXUseCompute())
120       Возвращает FPixelCaptureCapturerRHIToI420Compute::Create({ .OutputResolution = Resolution })
122     Иначе
124       Возвращает FPixelCaptureCapturerRHIToI420CPU::Create({ .OutputResolution = Resolution })
127   Ветка default
129     Возвращает nullptr
```

<a id="sym-463526"></a>

## FPixelStreamingVideoInputMediaCapture::OnCaptureActiveViewportStateChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputMediaCapture.cpp, строка 133 · function

```
void FPixelStreamingVideoInputMediaCapture::OnCaptureActiveViewportStateChanged()
```

AST · строки 133–163

```
135 Если (!MediaCapture)
137   Завершает вызов без значения
140 Выбор ветви — switch (MediaCapture->GetState())
142   Ветка EMediaCaptureState::Capturing
143     Вызывает UE_LOGF(LogPixelStreaming, Log, "Starting media capture for Pixel Streaming.")
144     Выходит из ближайшего цикла или switch — break;
145   Ветка EMediaCaptureState::Stopped
146     Если (MediaCapture->WasViewportResized())
148       Вызывает UE_LOGF(LogPixelStreaming, Log, "Pixel Streaming capture was stopped due to resize, going to restart capture.")
150       Вызывает StartActiveViewportCapture()
152     Иначе
154       Вызывает UE_LOGF(LogPixelStreaming, Log, "Stopping media capture for Pixel Streaming.")
156     Выходит из ближайшего цикла или switch — break;
157   Ветка EMediaCaptureState::Error
158     Вызывает UE_LOGF(LogPixelStreaming, Log, "Pixel Streaming capture hit an error, capturing will stop.")
159     Выходит из ближайшего цикла или switch — break;
160   Ветка default
161     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-463527"></a>

## FPixelStreamingVideoInputNV12::CreateCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputNV12.cpp, строка 10 · function

```
TSharedPtr<FPixelCaptureCapturer> FPixelStreamingVideoInputNV12::CreateCapturer(int32 FinalFormat,FIntPoint Resolution)
```

AST · строки 10–27

```
12 Выбор ветви — switch (FinalFormat)
14   Ветка PixelCaptureBufferFormat::FORMAT_RHI
16     Возвращает FPixelCaptureCapturerNV12ToRHI::Create()
23   Ветка default
24     Вызывает UE_LOGF(LogPixelStreaming, Error, "Unsupported final format %d", FinalFormat)
25     Возвращает nullptr
```

<a id="sym-463528"></a>

## FPixelStreamingVideoInputPIEViewport::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputPIEViewport.cpp, строка 10 · function

```
TSharedPtr<FPixelStreamingVideoInputPIEViewport> FPixelStreamingVideoInputPIEViewport::Create()
```

AST · строки 10–23

```
12 Объявляет — TSharedPtr<FPixelStreamingVideoInputPIEViewport> NewInput = TSharedPtr<FPixelStreamingVideoInputPIEViewport>(new FPixelStreamingVideoInputPIEViewport());
13 Объявляет — TWeakPtr<FPixelStreamingVideoInputPIEViewport> WeakInput = NewInput;
15 Вызывает UE::PixelStreaming::DoOnGameThread([WeakInput]() { if (TSharedPtr<FPixelStreamingVideoInputPIEViewport> Input = WeakInput.Pin()) { Input->DelegateHandle = UGameViewportClient::OnViewportRendered().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputPIEViewport::OnViewportRendered); } })
22 Возвращает NewInput
```

<a id="sym-463529"></a>

## FPixelStreamingVideoInputPIEViewport::Create::__anonae2e30470102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputPIEViewport.cpp, строка 15 · function

```
FPixelStreamingVideoInputPIEViewport::Create::__anonae2e30470102()
```

Лямбда AST · строки 15–20

```
15 Захват лямбды — [WeakInput]
16 Если (TSharedPtr<FPixelStreamingVideoInputPIEViewport> Input = WeakInput.Pin())
18   Записывает в Input->DelegateHandle значение UGameViewportClient::OnViewportRendered().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputPIEViewport::OnViewportRendered)
```

<a id="sym-463530"></a>

## FPixelStreamingVideoInputPIEViewport::~FPixelStreamingVideoInputPIEViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputPIEViewport.cpp, строка 25 · function

```
FPixelStreamingVideoInputPIEViewport::~FPixelStreamingVideoInputPIEViewport()
```

AST · строки 25–31

```
27 Если (!IsEngineExitRequested())
29   Вызывает UGameViewportClient::OnViewportRendered().Remove(DelegateHandle)
```

<a id="sym-463531"></a>

## FPixelStreamingVideoInputPIEViewport::OnViewportRendered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputPIEViewport.cpp, строка 33 · function

```
void FPixelStreamingVideoInputPIEViewport::OnViewportRendered(FViewport * InViewport)
```

AST · строки 33–50

```
35 Если (!InViewport->IsPlayInEditorViewport())
37   Завершает вызов без значения
40 Объявляет — const FTextureRHIRef& FrameBuffer = InViewport->GetRenderTargetTexture();
41 Если (!FrameBuffer)
43   Завершает вызов без значения
46 Вызывает ENQUEUE_RENDER_COMMAND(StreamViewportTextureCommand) ([&, FrameBuffer](FRHICommandList& RHICmdList) { OnFrame(FPixelCaptureInputFrameRHI(FrameBuffer)); })
```

<a id="sym-463532"></a>

## FPixelStreamingVideoInputPIEViewport::OnViewportRendered::__anonae2e30470202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputPIEViewport.cpp, строка 47 · function

```
FPixelStreamingVideoInputPIEViewport::OnViewportRendered::__anonae2e30470202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — [&, FrameBuffer]
48 Вызывает OnFrame(FPixelCaptureInputFrameRHI(FrameBuffer))
```

<a id="sym-463533"></a>

## FPixelStreamingVideoInputPIEViewport::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputPIEViewport.cpp, строка 52 · function

```
FString FPixelStreamingVideoInputPIEViewport::ToString()
```

Возвращает результат TEXT с аргументами "the PIE Viewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT("the PIE Viewport")
```

<a id="sym-463534"></a>

## FPixelStreamingVideoInputRHI::CreateCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputRHI.cpp, строка 12 · function

```
TSharedPtr<FPixelCaptureCapturer> FPixelStreamingVideoInputRHI::CreateCapturer(int32 FinalFormat,FIntPoint Resolution)
```

AST · строки 12–45

```
14 Выбор ветви — switch (FinalFormat)
16   Ветка PixelCaptureBufferFormat::FORMAT_RHI
21     Если (UE::PixelStreaming::Settings::CVarPixelStreamingCaptureUseFence.GetValueOnAnyThread())
23       Возвращает FPixelCaptureCapturerRHI::Create({ .OutputResolution = Resolution })
25     Иначе
27       Возвращает FPixelCaptureCapturerRHIRDG::Create({ .OutputResolution = Resolution })
30   Ветка PixelCaptureBufferFormat::FORMAT_I420
32     Если (UE::PixelStreaming::Settings::CVarPixelStreamingVPXUseCompute.GetValueOnAnyThread())
34       Возвращает FPixelCaptureCapturerRHIToI420Compute::Create({ .OutputResolution = Resolution })
36     Иначе
38       Возвращает FPixelCaptureCapturerRHIToI420CPU::Create({ .OutputResolution = Resolution })
41   Ветка default
42     Вызывает UE_LOGF(LogPixelStreaming, Error, "Unsupported final format %d", FinalFormat)
43     Возвращает nullptr
```

<a id="sym-463535"></a>

## FPixelStreamingVideoInputRenderTarget::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputRenderTarget.cpp, строка 8 · function

```
TSharedPtr<FPixelStreamingVideoInputRenderTarget> FPixelStreamingVideoInputRenderTarget::Create(UTextureRenderTarget2D * Target)
```

AST · строки 8–11

```
10 Возвращает TSharedPtr<FPixelStreamingVideoInputRenderTarget>(new FPixelStreamingVideoInputRenderTarget(Target))
```

<a id="sym-463536"></a>

## FPixelStreamingVideoInputRenderTarget::~FPixelStreamingVideoInputRenderTarget

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputRenderTarget.cpp, строка 13 · function

```
FPixelStreamingVideoInputRenderTarget::~FPixelStreamingVideoInputRenderTarget()
```

Передаёт управление FCoreDelegates::OnEndFrameRT.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FCoreDelegates::OnEndFrameRT.Remove(DelegateHandle)
```

<a id="sym-463537"></a>

## FPixelStreamingVideoInputRenderTarget::FPixelStreamingVideoInputRenderTarget

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputRenderTarget.cpp, строка 18 · function

```
FPixelStreamingVideoInputRenderTarget::FPixelStreamingVideoInputRenderTarget(UTextureRenderTarget2D * InTarget)
```

AST · строки 18–22

```
19 Инициализирует — : Target(InTarget) , DelegateHandle(FCoreDelegates::OnEndFrameRT.AddRaw(this, &FPixelStreamingVideoInputRenderTarget::OnEndFrameRenderThread))
21 Пустое тело функции.
```

<a id="sym-463538"></a>

## FPixelStreamingVideoInputRenderTarget::OnEndFrameRenderThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputRenderTarget.cpp, строка 24 · function

```
void FPixelStreamingVideoInputRenderTarget::OnEndFrameRenderThread()
```

AST · строки 24–33

```
26 Если (Target)
28   Если (FTextureRHIRef Texture = Target->GetResource()->GetTexture2DRHI())
30     Вызывает OnFrame(FPixelCaptureInputFrameRHI(Texture))
```

<a id="sym-463539"></a>

## FPixelStreamingVideoInputRenderTarget::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoInputRenderTarget.cpp, строка 35 · function

```
FString FPixelStreamingVideoInputRenderTarget::ToString()
```

Возвращает результат TEXT с аргументами "a Render Target". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TEXT("a Render Target")
```

<a id="sym-463540"></a>

## FPixelStreamingVideoSink::OnFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoSink.cpp, строка 8 · function

```
void FPixelStreamingVideoSink::OnFrame(const webrtc::VideoFrame & Frame)
```

AST с фрагментами · строки 8–99

```
10 Объявляет — static constexpr auto TEXTURE_PIXEL_FORMAT = PF_B8G8R8A8;
11 Объявляет — static constexpr auto WEBRTC_PIXEL_FORMAT = webrtc::VideoType::kARGB;
13 Объявляет — uint32 SizeX = Frame.width();
14 Объявляет — uint32 SizeY = Frame.height();
15 Объявляет — auto Format = TEXTURE_PIXEL_FORMAT;
16 Объявляет — auto NumMips = 0;
17 Объявляет — auto SamplerAddressMode = ESamplerAddressMode::AM_Clamp;
19 Если (Frame.video_frame_buffer()->type() == webrtc::VideoFrameBuffer::Type::kNative)
21   Объявляет — UE::PixelStreaming::FFrameBufferRHI* const FrameBuffer = static_cast<UE::PixelStreaming::FFrameBufferRHI*>(Frame.video_frame_buffer().get());
23   Если (FrameBuffer == nullptr)
25     Завершает вызов без значения
28   Объявляет — TSharedPtr<FVideoResourceRHI, ESPMode::ThreadSafe> VideoResource = FrameBuffer->GetVideoResource();
29   Если (VideoResource->GetFormat() != EVideoFormat::BGRA)
31     Записывает в VideoResource значение VideoResource->TransformResource(FVideoDescriptor(EVideoFormat::BGRA, SizeX, SizeY))
34   Объявляет — auto& Raw = StaticCastSharedPtr<FVideoResourceRHI>(VideoResource)->GetRaw();
35   Вызывает OnFrame(Raw.Texture)
37 Иначе
37   Если (Frame.video_frame_buffer()->type() == webrtc::VideoFrameBuffer::Type::kI420)
40     Объявляет — FScopeLock Lock(&RenderSyncContext);
42     Объявляет — const uint32_t Size = webrtc::CalcBufferSize(WEBRTC_PIXEL_FORMAT, SizeX, SizeY);
43     Если (Size > static_cast<uint32_t>(Buffer.Num()))
45       Вызывает Buffer.SetNum(Size)
47     Вызывает webrtc::ConvertFromI420(Frame, WEBRTC_PIXEL_FORMAT, 0, Buffer.GetData())
50     Вызывает AsyncTask(ENamedThreads::ActualRenderingThread, [SizeX, SizeY, Format, this]() { FScopeLock Lock(&RenderSyncContext); const FIntPoint FrameSize = FIntPoint(SizeX, SizeY); FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get(); FTextureRHIRef SourceTexture; if (!RenderTargetDescriptor.IsValid() || RenderTargetDescriptor.GetSize() != FIntVector(FrameSize.X, FrameSize.Y, 0)) { // Create the RenderTarget descriptor RenderTargetDescriptor = FPooledRenderTargetDesc::Create2DDesc(FrameSize, Format, FClearValueBinding::None, TexCreate_None, TexCreate_RenderTargetable, false); // Update the shader resource for the 'SourceTexture' FRHITextureCreateDesc RenderTargetTextureDesc = FRHITextureCreateDesc::Create2D(TEXT(""), FrameSize.X, FrameSize.Y, Format) .SetClearValue(FClearValueBinding::None) #if PLATFORM_MAC .SetFlags(ETextureCreateFlags::CPUReadback | ETextureCreateFlags::SRGB) .SetInitialState(ERHIAccess::CPURead); #else .SetFlags(ETextureCreateFlags::ShaderResource | TexCreate_RenderTargetable | ETextureCreateFlags::SRGB) .SetInitialState(ERHIAccess::SRVMask); #endif SourceTexture = RHICmdList.CreateTexture(RenderTargetTextureDesc); // Find a free target-able texture from the render pool GRenderTargetPool.FindFreeElement(RHICmdList, RenderTargetDescriptor, RenderTarget, TEXT("PIXELSTEAMINGPLAYER")); // Create the update region structure const FUpdateTextureRegion2D Region(0, 0, 0, 0, FrameSize.X, FrameSize.Y); // Set the Pixel data of the webrtc Frame to the SourceTexture RHICmdList.UpdateTexture2D(SourceTexture, 0, Region, FrameSize.X * 4, Buffer.GetData()); OnFrame(SourceTexture); } })
```

<a id="sym-463541"></a>

## FPixelStreamingVideoSink::OnFrame::__anon1ff3740e0102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/PixelStreamingVideoSink.cpp, строка 51 · function

```
FPixelStreamingVideoSink::OnFrame::__anon1ff3740e0102()
```

Лямбда AST с фрагментами · строки 51–97

```
50 Захват лямбды — [SizeX, SizeY, Format, this]
52 Объявляет — FScopeLock Lock(&RenderSyncContext);
54 Объявляет — const FIntPoint FrameSize = FIntPoint(SizeX, SizeY);
55 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
57 Объявляет — FTextureRHIRef SourceTexture;
59 Если (!RenderTargetDescriptor.IsValid() || RenderTargetDescriptor.GetSize() != FIntVector(FrameSize.X, FrameSize.Y, 0))
62   Записывает в RenderTargetDescriptor значение FPooledRenderTargetDesc::Create2DDesc(FrameSize, Format, FClearValueBinding::None, TexCreate_None, TexCreate_RenderTargetable, false)
70   Объявляет — FRHITextureCreateDesc RenderTargetTextureDesc = FRHITextureCreateDesc::Create2D(TEXT(""), FrameSize.X, FrameSize.Y, Format) .SetClearValue(FClearValueBinding::None)
73   Ветка препроцессора — #if PLATFORM_MAC
74     Фрагмент с неоднозначным синтаксисом — .
74     Вызывает SetFlags(ETextureCreateFlags::CPUReadback | ETextureCreateFlags::SRGB) .SetInitialState(ERHIAccess::CPURead)
76     Ветка препроцессора — #else
77       Фрагмент с неоднозначным синтаксисом — .
77       Вызывает SetFlags(ETextureCreateFlags::ShaderResource | TexCreate_RenderTargetable | ETextureCreateFlags::SRGB) .SetInitialState(ERHIAccess::SRVMask)
81   Записывает в SourceTexture значение RHICmdList.CreateTexture(RenderTargetTextureDesc)
84   Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, RenderTargetDescriptor, RenderTarget, TEXT("PIXELSTEAMINGPLAYER"))
90   Объявляет — const FUpdateTextureRegion2D Region(0, 0, 0, 0, FrameSize.X, FrameSize.Y);
93   Вызывает RHICmdList.UpdateTexture2D(SourceTexture, 0, Region, FrameSize.X * 4, Buffer.GetData())
95   Вызывает OnFrame(SourceTexture)
```

<a id="sym-463542"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCStatsCollector

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 14 · function

```
UE::PixelStreaming::FRTCStatsCollector::FRTCStatsCollector()
```

AST · строки 14–17

```
15 Инициализирует — : FRTCStatsCollector(INVALID_PLAYER_ID)
16 Пустое тело функции.
```

<a id="sym-463543"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCStatsCollector

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 19 · function

```
UE::PixelStreaming::FRTCStatsCollector::FRTCStatsCollector(FPixelStreamingPlayerId PlayerId)
```

AST · строки 19–33

```
20 Инициализирует — : AssociatedPlayerId(PlayerId) , LastCalculationCycles(FPlatformTime::Cycles64()) , bIsEnabled(!Settings::CVarPixelStreamingWebRTCDisableStats.GetValueOnAnyThread())
26 Вызывает RTCStatSinks.Add(MakeShared<FTrackStatsSink>())
27 Вызывает RTCStatSinks.Add(MakeShared<FRTPMediaStatsSink>(RTCStatTypes::InboundRTP, "video"))
28 Вызывает RTCStatSinks.Add(MakeShared<FRTPMediaStatsSink>(RTCStatTypes::OutboundRTP, "video"))
29 Вызывает RTCStatSinks.Add(MakeShared<FRTPMediaStatsSink>(RTCStatTypes::InboundRTP, "audio"))
30 Вызывает RTCStatSinks.Add(MakeShared<FRTPMediaStatsSink>(RTCStatTypes::OutboundRTP, "audio"))
31 Вызывает RTCStatSinks.Add(MakeShared<FVideoSourceStatsSink>())
32 Вызывает RTCStatSinks.Add(MakeShared<FDataChannelStatsSink>())
```

<a id="sym-463544"></a>

## UE::PixelStreaming::FRTCStatsCollector::AddRef

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 35 · function

```
void UE::PixelStreaming::FRTCStatsCollector::AddRef() const
```

Передаёт управление FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-463545"></a>

## UE::PixelStreaming::FRTCStatsCollector::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 40 · function

```
rtc::RefCountReleaseStatus UE::PixelStreaming::FRTCStatsCollector::Release() const
```

AST · строки 40–48

```
42 Если (FPlatformAtomics::InterlockedDecrement(&RefCount) == 0)
44   Возвращает rtc::RefCountReleaseStatus::kDroppedLastRef
47 Возвращает rtc::RefCountReleaseStatus::kOtherRefsRemained
```

<a id="sym-463546"></a>

## UE::PixelStreaming::FRTCStatsCollector::OnStatsDelivered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 50 · function

```
void UE::PixelStreaming::FRTCStatsCollector::OnStatsDelivered(const rtc::scoped_refptr<const webrtc::RTCStatsReport> & Report)
```

AST · строки 50–83

```
52 Объявляет — FStats* PSStats = FStats::Get();
54 Если (!bIsEnabled || !PSStats || !Report)
56   Завершает вызов без значения
59 Объявляет — uint64 CyclesNow = FPlatformTime::Cycles64();
60 Объявляет — double SecondsDelta = FGenericPlatformTime::ToSeconds64(CyclesNow - LastCalculationCycles);
62 Перебор — for (const webrtc::RTCStats& Stats : *Report)
64   Перебор — for(TSharedPtr<FStatsSink> Sink : RTCStatSinks)
66     Если (Sink && Sink->Wants(Stats))
68       Объявляет — FString PeerId = Sink->DerivePeerId(Stats, AssociatedPlayerId);
69       Вызывает Sink->Process(Stats, PeerId)
70       Вызывает Sink->PostProcess(PeerId, SecondsDelta)
82 Записывает в LastCalculationCycles значение FPlatformTime::Cycles64()
```

<a id="sym-463547"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Process

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 89 · function

```
void UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Process(const webrtc::RTCStats & InStats,FString PeerId)
```

Границы Ctags · строки 89–115

```
91 Объявляет — FStats* PSStats = FStats::Get();
93 Если (!PSStats)
95   Завершает вызов без значения
98 Объявляет — std::vector<const webrtc::RTCStatsMemberInterface*> StatMembers = InStats.Members();
100 Перебор — for (const webrtc::RTCStatsMemberInterface* StatMember : StatMembers)
102   Объявляет — const FName StatName = FName(StatMember->name());
104   Объявляет — FRTCTrackedStat* StatToEmit = Get(StatName);
105   Если (!StatToEmit)
107     Переходит к следующей итерации — continue;
110   Если (ExtractValueAndSet(StatMember, StatToEmit))
112     Вызывает PSStats->StorePeerStat(PeerId, SinkType, StatToEmit->GetLatestStat())
```

<a id="sym-463548"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::PostProcess

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 117 · function

```
void UE::PixelStreaming::FRTCStatsCollector::FStatsSink::PostProcess(FString PeerId,double SecondsDelta)
```

Границы Ctags · строки 117–137

```
119 Объявляет — FStats* PSStats = FStats::Get();
121 Если (!PSStats)
123   Завершает вызов без значения
127 Перебор — for (auto& Calculator : Calculators)
129   Объявляет — TOptional<FStatData> OptStatData = Calculator(*this, SecondsDelta);
130   Если (OptStatData.IsSet())
132     Объявляет — FStatData& StatData = *OptStatData;
133     Вызывает CalculatedStats.Add(StatData.StatName, StatData)
134     Вызывает PSStats->StorePeerStat(PeerId, SinkType, StatData)
```

<a id="sym-463549"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::ExtractValueAndSet

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 139 · function

```
bool UE::PixelStreaming::FRTCStatsCollector::FStatsSink::ExtractValueAndSet(const webrtc::RTCStatsMemberInterface * ExtractFrom,FRTCTrackedStat * SetValueHere)
```

Границы Ctags · строки 139–153

```
141 Объявляет — const bool bIsDefined = ExtractFrom->is_defined();
142 Если (!bIsDefined)
144   Возвращает false
147 Объявляет — const bool bZeroInitially = SetValueHere->GetLatestStat().StatValue == 0.0;
148 Объявляет — FString StatValueStr = ToString(ExtractFrom->ValueToString());
149 Объявляет — double StatValueDouble = FCString::Atod(*StatValueStr);
150 Вызывает SetValueHere->SetLatestValue(StatValueDouble)
151 Объявляет — const bool bZeroStill = SetValueHere->GetLatestStat().StatValue == 0.0;
152 Возвращает !(bZeroInitially && bZeroStill)
```

<a id="sym-463550"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::AddAliased

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 155 · function

```
void UE::PixelStreaming::FRTCStatsCollector::FStatsSink::AddAliased(FName StatName,FName AliasedName,int NDecimalPlaces,uint8 DisplayFlags)
```

Границы Ctags · строки 155–159

```
157 Объявляет — FRTCTrackedStat Stat = FRTCTrackedStat(StatName, AliasedName, NDecimalPlaces, DisplayFlags);
158 Вызывает Stats.Add(StatName, Stat)
```

<a id="sym-463551"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 165 · function

```
UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink(FName InSinkType,FString InMediaKind)
```

Границы Ctags · строки 165–349

```
172 Вызывает Add(PixelStreamingStatNames::FirCount, 0)
173 Вызывает Add(PixelStreamingStatNames::PliCount, 0)
174 Вызывает Add(PixelStreamingStatNames::NackCount, 0)
175 Вызывает Add(PixelStreamingStatNames::SliCount, 0)
176 Вызывает Add(PixelStreamingStatNames::RetransmittedBytesSent, 0)
177 Вызывает Add(PixelStreamingStatNames::TotalEncodeBytesTarget, 0)
178 Вызывает Add(PixelStreamingStatNames::KeyFramesEncoded, 0)
179 Вызывает Add(PixelStreamingStatNames::FrameWidth, 0)
180 Вызывает Add(PixelStreamingStatNames::FrameHeight, 0)
181 Вызывает Add(PixelStreamingStatNames::HugeFramesSent, 0)
182 Вызывает Add(PixelStreamingStatNames::AvgSendDelay, 0)
185 Вызывает AddNonRendered(PixelStreamingStatNames::TargetBitrate)
186 Вызывает AddNonRendered(PixelStreamingStatNames::FramesSent)
187 Вызывает AddNonRendered(PixelStreamingStatNames::FramesReceived)
188 Вызывает AddNonRendered(PixelStreamingStatNames::BytesSent)
189 Вызывает AddNonRendered(PixelStreamingStatNames::BytesReceived)
190 Вызывает AddNonRendered(PixelStreamingStatNames::QPSum)
191 Вызывает AddNonRendered(PixelStreamingStatNames::TotalEncodeTime)
192 Вызывает AddNonRendered(PixelStreamingStatNames::FramesEncoded)
193 Вызывает AddNonRendered(PixelStreamingStatNames::FramesDecoded)
198 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* FramesSentStat = StatSource.Get(PixelStreamingStatNames::FramesSent); if (FramesSentStat && FramesSentStat->GetLatestStat().StatValue > 0) { const double FramesSentPerSecond = FramesSentStat->CalculateDelta(Period); FStatData FpsStat = FStatData(PixelStreamingStatNames::FramesSentPerSecond, FramesSentPerSecond, 0); FpsStat.DisplayFlags = FStatData::EDisplayFlags::TEXT | FStatData::EDisplayFlags::GRAPH; return FpsStat; } return {}; })
211 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* FramesReceivedStat = StatSource.Get(PixelStreamingStatNames::FramesReceived); if (FramesReceivedStat && FramesReceivedStat->GetLatestStat().StatValue > 0) { const double FramesReceivedPerSecond = FramesReceivedStat->CalculateDelta(Period); return FStatData(PixelStreamingStatNames::FramesReceivedPerSecond, FramesReceivedPerSecond, 0); } return {}; })
222 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* BytesSentStat = StatSource.Get(PixelStreamingStatNames::BytesSent); if (BytesSentStat && BytesSentStat->GetLatestStat().StatValue > 0) { const double BytesSentPerSecond = BytesSentStat->CalculateDelta(Period); const double MegabitsPerSecond = BytesSentPerSecond / 1'000'000.0 * 8.0; return FStatData(PixelStreamingStatNames::BitrateMegabits, MegabitsPerSecond, 2); } return {}; })
234 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* BytesSentStat = StatSource.Get(PixelStreamingStatNames::BytesSent); if (BytesSentStat && BytesSentStat->GetLatestStat().StatValue > 0) { const double BytesSentPerSecond = BytesSentStat->CalculateDelta(Period); const double BitsPerSecond = BytesSentPerSecond * 8.0; FStatData Stat = FStatData(PixelStreamingStatNames::Bitrate, BitsPerSecond, 0); Stat.DisplayFlags = FStatData::EDisplayFlags::HIDDEN; // We don't want to display bits per second (too many digits) return Stat; } return {}; })
248 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* TargetBpsStats = StatSource.Get(PixelStreamingStatNames::TargetBitrate); if (TargetBpsStats && TargetBpsStats->GetLatestStat().StatValue > 0) { const double TargetBps = TargetBpsStats->Average(); const double MegabitsPerSecond = TargetBps / 1'000'000.0; return FStatData(PixelStreamingStatNames::TargetBitrateMegabits, MegabitsPerSecond, 2); } return {}; })
260 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* BytesReceivedStat = StatSource.Get(PixelStreamingStatNames::BytesReceived); if (BytesReceivedStat && BytesReceivedStat->GetLatestStat().StatValue > 0) { const double BytesReceivedPerSecond = BytesReceivedStat->CalculateDelta(Period); const double MegabitsPerSecond = BytesReceivedPerSecond / 1000.0 * 8.0; return FStatData(PixelStreamingStatNames::Bitrate, MegabitsPerSecond, 2); } return {}; })
272 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* EncodedFramesStat = StatSource.Get(PixelStreamingStatNames::FramesEncoded); if (EncodedFramesStat && EncodedFramesStat->GetLatestStat().StatValue > 0) { const double EncodedFramesPerSecond = EncodedFramesStat->CalculateDelta(Period); return FStatData(PixelStreamingStatNames::EncodedFramesPerSecond, EncodedFramesPerSecond, 0); } return {}; })
283 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* DecodedFramesStat = StatSource.Get(PixelStreamingStatNames::FramesDecoded); if (DecodedFramesStat && DecodedFramesStat->GetLatestStat().StatValue > 0) { const double DecodedFramesPerSecond = DecodedFramesStat->CalculateDelta(Period); return FStatData(PixelStreamingStatNames::DecodedFramesPerSecond, DecodedFramesPerSecond, 0); } return {}; })
294 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* QPSumStat = StatSource.Get(PixelStreamingStatNames::QPSum); FStatData* EncodedFramesPerSecond = StatSource.GetCalculatedStat(PixelStreamingStatNames::EncodedFramesPerSecond); if (QPSumStat && QPSumStat->GetLatestStat().StatValue > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->StatValue > 0.0) { const double QPSumDeltaPerSecond = QPSumStat->CalculateDelta(Period); const double MeanQPPerFrame = QPSumDeltaPerSecond / EncodedFramesPerSecond->StatValue; FName StatName = PixelStreamingStatNames::MeanQPPerSecond; return FStatData(StatName, MeanQPPerFrame, 0); } return {}; })
309 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* TotalEncodeTimeStat = StatSource.Get(PixelStreamingStatNames::TotalEncodeTime); FStatData* EncodedFramesPerSecond = StatSource.GetCalculatedStat(PixelStreamingStatNames::EncodedFramesPerSecond); if (TotalEncodeTimeStat && TotalEncodeTimeStat->GetLatestStat().StatValue > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->StatValue > 0.0) { const double TotalEncodeTimePerSecond = TotalEncodeTimeStat->CalculateDelta(Period); const double MeanEncodeTimePerFrameMs = TotalEncodeTimePerSecond / EncodedFramesPerSecond->StatValue * 1000.0; return FStatData(PixelStreamingStatNames::MeanEncodeTime, MeanEncodeTimePerFrameMs, 2); } return {}; })
323 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* TotalSendDelayStat = StatSource.Get(PixelStreamingStatNames::TotalPacketSendDelay); FStatData* FramesSentPerSecond = StatSource.GetCalculatedStat(PixelStreamingStatNames::FramesSentPerSecond); if (TotalSendDelayStat && TotalSendDelayStat->GetLatestStat().StatValue > 0 && FramesSentPerSecond && FramesSentPerSecond->StatValue > 0.0) { const double TotalSendDelayPerSecond = TotalSendDelayStat->CalculateDelta(Period); const double MeanSendDelayPerFrameMs = TotalSendDelayPerSecond / FramesSentPerSecond->StatValue * 1000.0; return FStatData(PixelStreamingStatNames::MeanSendDelay, MeanSendDelayPerFrameMs, 2); } return {}; })
337 Вызывает AddStatCalculator([](FStatsSink& StatSource, double Period) -> TOptional<FStatData> { FRTCTrackedStat* JitterBufferDelayStat = StatSource.Get(PixelStreamingStatNames::JitterBufferDelay); FStatData* FramesReceivedPerSecond = StatSource.GetCalculatedStat(PixelStreamingStatNames::FramesReceivedPerSecond); if (JitterBufferDelayStat && JitterBufferDelayStat->GetLatestStat().StatValue > 0 && FramesReceivedPerSecond && FramesReceivedPerSecond->StatValue > 0.0) { const double TotalJitterBufferDelayPerSecond = JitterBufferDelayStat->CalculateDelta(Period); const double MeanJitterBufferDelayMs = TotalJitterBufferDelayPerSecond / FramesReceivedPerSecond->StatValue * 1000.0; return FStatData(PixelStreamingStatNames::JitterBufferDelay, MeanJitterBufferDelayMs, 2); } return {}; })
```

<a id="sym-463552"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 198 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50102(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 198–208

```
198 Захват лямбды — []
199 Объявляет — FRTCTrackedStat* FramesSentStat = StatSource.Get(PixelStreamingStatNames::FramesSent);
200 Если (FramesSentStat && FramesSentStat->GetLatestStat().StatValue > 0)
202   Объявляет — const double FramesSentPerSecond = FramesSentStat->CalculateDelta(Period);
203   Объявляет — FStatData FpsStat = FStatData(PixelStreamingStatNames::FramesSentPerSecond, FramesSentPerSecond, 0);
204   Записывает в FpsStat.DisplayFlags значение FStatData::EDisplayFlags::TEXT | FStatData::EDisplayFlags::GRAPH
205   Возвращает FpsStat
207 Возвращает {}
```

<a id="sym-463553"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 211 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50202(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 211–219

```
211 Захват лямбды — []
212 Объявляет — FRTCTrackedStat* FramesReceivedStat = StatSource.Get(PixelStreamingStatNames::FramesReceived);
213 Если (FramesReceivedStat && FramesReceivedStat->GetLatestStat().StatValue > 0)
215   Объявляет — const double FramesReceivedPerSecond = FramesReceivedStat->CalculateDelta(Period);
216   Возвращает FStatData(PixelStreamingStatNames::FramesReceivedPerSecond, FramesReceivedPerSecond, 0)
218 Возвращает {}
```

<a id="sym-463554"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 222 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50302(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 222–231

```
222 Захват лямбды — []
223 Объявляет — FRTCTrackedStat* BytesSentStat = StatSource.Get(PixelStreamingStatNames::BytesSent);
224 Если (BytesSentStat && BytesSentStat->GetLatestStat().StatValue > 0)
226   Объявляет — const double BytesSentPerSecond = BytesSentStat->CalculateDelta(Period);
227   Объявляет — const double MegabitsPerSecond = BytesSentPerSecond / 1'000'000.0 * 8.0;
228   Возвращает FStatData(PixelStreamingStatNames::BitrateMegabits, MegabitsPerSecond, 2)
230 Возвращает {}
```

<a id="sym-463555"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 234 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50402(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 234–245

```
234 Захват лямбды — []
235 Объявляет — FRTCTrackedStat* BytesSentStat = StatSource.Get(PixelStreamingStatNames::BytesSent);
236 Если (BytesSentStat && BytesSentStat->GetLatestStat().StatValue > 0)
238   Объявляет — const double BytesSentPerSecond = BytesSentStat->CalculateDelta(Period);
239   Объявляет — const double BitsPerSecond = BytesSentPerSecond * 8.0;
240   Объявляет — FStatData Stat = FStatData(PixelStreamingStatNames::Bitrate, BitsPerSecond, 0);
241   Записывает в Stat.DisplayFlags значение FStatData::EDisplayFlags::HIDDEN
242   Возвращает Stat
244 Возвращает {}
```

<a id="sym-463556"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 248 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50502(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 248–257

```
248 Захват лямбды — []
249 Объявляет — FRTCTrackedStat* TargetBpsStats = StatSource.Get(PixelStreamingStatNames::TargetBitrate);
250 Если (TargetBpsStats && TargetBpsStats->GetLatestStat().StatValue > 0)
252   Объявляет — const double TargetBps = TargetBpsStats->Average();
253   Объявляет — const double MegabitsPerSecond = TargetBps / 1'000'000.0;
254   Возвращает FStatData(PixelStreamingStatNames::TargetBitrateMegabits, MegabitsPerSecond, 2)
256 Возвращает {}
```

<a id="sym-463557"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50602

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 260 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50602(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 260–269

```
260 Захват лямбды — []
261 Объявляет — FRTCTrackedStat* BytesReceivedStat = StatSource.Get(PixelStreamingStatNames::BytesReceived);
262 Если (BytesReceivedStat && BytesReceivedStat->GetLatestStat().StatValue > 0)
264   Объявляет — const double BytesReceivedPerSecond = BytesReceivedStat->CalculateDelta(Period);
265   Объявляет — const double MegabitsPerSecond = BytesReceivedPerSecond / 1000.0 * 8.0;
266   Возвращает FStatData(PixelStreamingStatNames::Bitrate, MegabitsPerSecond, 2)
268 Возвращает {}
```

<a id="sym-463558"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50702

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 272 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50702(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 272–280

```
272 Захват лямбды — []
273 Объявляет — FRTCTrackedStat* EncodedFramesStat = StatSource.Get(PixelStreamingStatNames::FramesEncoded);
274 Если (EncodedFramesStat && EncodedFramesStat->GetLatestStat().StatValue > 0)
276   Объявляет — const double EncodedFramesPerSecond = EncodedFramesStat->CalculateDelta(Period);
277   Возвращает FStatData(PixelStreamingStatNames::EncodedFramesPerSecond, EncodedFramesPerSecond, 0)
279 Возвращает {}
```

<a id="sym-463559"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50802

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 283 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50802(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 283–291

```
283 Захват лямбды — []
284 Объявляет — FRTCTrackedStat* DecodedFramesStat = StatSource.Get(PixelStreamingStatNames::FramesDecoded);
285 Если (DecodedFramesStat && DecodedFramesStat->GetLatestStat().StatValue > 0)
287   Объявляет — const double DecodedFramesPerSecond = DecodedFramesStat->CalculateDelta(Period);
288   Возвращает FStatData(PixelStreamingStatNames::DecodedFramesPerSecond, DecodedFramesPerSecond, 0)
290 Возвращает {}
```

<a id="sym-463560"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50902

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 294 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50902(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 294–306

```
294 Захват лямбды — []
295 Объявляет — FRTCTrackedStat* QPSumStat = StatSource.Get(PixelStreamingStatNames::QPSum);
296 Объявляет — FStatData* EncodedFramesPerSecond = StatSource.GetCalculatedStat(PixelStreamingStatNames::EncodedFramesPerSecond);
297 Если (QPSumStat && QPSumStat->GetLatestStat().StatValue > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->StatValue > 0.0)
300   Объявляет — const double QPSumDeltaPerSecond = QPSumStat->CalculateDelta(Period);
301   Объявляет — const double MeanQPPerFrame = QPSumDeltaPerSecond / EncodedFramesPerSecond->StatValue;
302   Объявляет — FName StatName = PixelStreamingStatNames::MeanQPPerSecond;
303   Возвращает FStatData(StatName, MeanQPPerFrame, 0)
305 Возвращает {}
```

<a id="sym-463561"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50a02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 309 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50a02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 309–320

```
309 Захват лямбды — []
310 Объявляет — FRTCTrackedStat* TotalEncodeTimeStat = StatSource.Get(PixelStreamingStatNames::TotalEncodeTime);
311 Объявляет — FStatData* EncodedFramesPerSecond = StatSource.GetCalculatedStat(PixelStreamingStatNames::EncodedFramesPerSecond);
312 Если (TotalEncodeTimeStat && TotalEncodeTimeStat->GetLatestStat().StatValue > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->StatValue > 0.0)
315   Объявляет — const double TotalEncodeTimePerSecond = TotalEncodeTimeStat->CalculateDelta(Period);
316   Объявляет — const double MeanEncodeTimePerFrameMs = TotalEncodeTimePerSecond / EncodedFramesPerSecond->StatValue * 1000.0;
317   Возвращает FStatData(PixelStreamingStatNames::MeanEncodeTime, MeanEncodeTimePerFrameMs, 2)
319 Возвращает {}
```

<a id="sym-463562"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50b02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 323 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50b02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 323–334

```
323 Захват лямбды — []
324 Объявляет — FRTCTrackedStat* TotalSendDelayStat = StatSource.Get(PixelStreamingStatNames::TotalPacketSendDelay);
325 Объявляет — FStatData* FramesSentPerSecond = StatSource.GetCalculatedStat(PixelStreamingStatNames::FramesSentPerSecond);
326 Если (TotalSendDelayStat && TotalSendDelayStat->GetLatestStat().StatValue > 0 && FramesSentPerSecond && FramesSentPerSecond->StatValue > 0.0)
329   Объявляет — const double TotalSendDelayPerSecond = TotalSendDelayStat->CalculateDelta(Period);
330   Объявляет — const double MeanSendDelayPerFrameMs = TotalSendDelayPerSecond / FramesSentPerSecond->StatValue * 1000.0;
331   Возвращает FStatData(PixelStreamingStatNames::MeanSendDelay, MeanSendDelayPerFrameMs, 2)
333 Возвращает {}
```

<a id="sym-463563"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50c02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 337 · function

```
TOptional<FStatData> UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink::__anonfedb0cd50c02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 337–348

```
337 Захват лямбды — []
338 Объявляет — FRTCTrackedStat* JitterBufferDelayStat = StatSource.Get(PixelStreamingStatNames::JitterBufferDelay);
339 Объявляет — FStatData* FramesReceivedPerSecond = StatSource.GetCalculatedStat(PixelStreamingStatNames::FramesReceivedPerSecond);
340 Если (JitterBufferDelayStat && JitterBufferDelayStat->GetLatestStat().StatValue > 0 && FramesReceivedPerSecond && FramesReceivedPerSecond->StatValue > 0.0)
343   Объявляет — const double TotalJitterBufferDelayPerSecond = JitterBufferDelayStat->CalculateDelta(Period);
344   Объявляет — const double MeanJitterBufferDelayMs = TotalJitterBufferDelayPerSecond / FramesReceivedPerSecond->StatValue * 1000.0;
345   Возвращает FStatData(PixelStreamingStatNames::JitterBufferDelay, MeanJitterBufferDelayMs, 2)
347 Возвращает {}
```

<a id="sym-463564"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::Wants

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 351 · function

```
bool UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::Wants(const webrtc::RTCStats & InStats) const
```

Границы Ctags · строки 351–371

```
353 Объявляет — bool bWants = FStatsSink::Wants(InStats);
355 Если (!bWants)
357   Возвращает false
360 Объявляет — std::vector<const webrtc::RTCStatsMemberInterface*> StatMembers = InStats.Members();
361 Перебор — for (const webrtc::RTCStatsMemberInterface* StatMember : StatMembers)
363   Объявляет — const FString StatName = FString(StatMember->name());
364   Если (StatName == "kind")
366     Объявляет — FString StatMediaKind = StatMember->is_defined() ? ToString(StatMember->ValueToString()) : TEXT("");
367     Возвращает MediaKind == StatMediaKind
370 Возвращает false
```

<a id="sym-463565"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::DerivePeerId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 373 · function

```
FString UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::DerivePeerId(const webrtc::RTCStats & InStats,FPixelStreamingPlayerId PlayerId) const
```

Границы Ctags · строки 373–393

```
375 Объявляет — std::vector<const webrtc::RTCStatsMemberInterface*> StatMembers = InStats.Members();
376 Объявляет — const FString StatsType = FString(InStats.type());
378 Если (PlayerId == SFU_PLAYER_ID && (StatsType == RTCStatTypes::OutboundRTP || StatsType == RTCStatTypes::InboundRTP))
381   Перебор — for (const webrtc::RTCStatsMemberInterface* StatMember : StatMembers)
383     Объявляет — const FString StatName = FString(StatMember->name());
384     Если (StatName == "ssrc")
386       Объявляет — FString Ssrc = StatMember->is_defined() ? ToString(StatMember->ValueToString()) : TEXT("");
387       Возвращает Ssrc
392 Возвращает PlayerId
```

<a id="sym-463566"></a>

## UE::PixelStreaming::FRTCStatsCollector::FTrackStatsSink::FTrackStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 398 · function

```
UE::PixelStreaming::FRTCStatsCollector::FTrackStatsSink::FTrackStatsSink()
```

Границы Ctags · строки 398–415

```
401 Вызывает Add(PixelStreamingStatNames::JitterBufferDelay, 2)
402 Вызывает Add(PixelStreamingStatNames::FramesPerSecond, 0)
403 Вызывает Add(PixelStreamingStatNames::FramesDecoded, 0)
404 Вызывает Add(PixelStreamingStatNames::FramesDropped, 0)
405 Вызывает Add(PixelStreamingStatNames::FramesCorrupted, 0)
406 Вызывает Add(PixelStreamingStatNames::PartialFramesLost, 0)
407 Вызывает Add(PixelStreamingStatNames::FullFramesLost, 0)
408 Вызывает Add(PixelStreamingStatNames::JitterBufferTargetDelay, 2)
409 Вызывает Add(PixelStreamingStatNames::InterruptionCount, 0)
410 Вызывает Add(PixelStreamingStatNames::TotalInterruptionDuration, 2)
411 Вызывает Add(PixelStreamingStatNames::FreezeCount, 0)
412 Вызывает Add(PixelStreamingStatNames::PauseCount, 0)
413 Вызывает Add(PixelStreamingStatNames::TotalFreezesDuration, 2)
414 Вызывает Add(PixelStreamingStatNames::TotalPausesDuration, 2)
```

<a id="sym-463567"></a>

## UE::PixelStreaming::FRTCStatsCollector::FVideoSourceStatsSink::FVideoSourceStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 420 · function

```
UE::PixelStreaming::FRTCStatsCollector::FVideoSourceStatsSink::FVideoSourceStatsSink()
```

Передаёт управление Add с аргументами PixelStreamingStatNames::SourceFps, 0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 420–424

```
423 Вызывает Add(PixelStreamingStatNames::SourceFps, 0)
```

<a id="sym-463568"></a>

## UE::PixelStreaming::FRTCStatsCollector::FVideoSourceStatsSink::Wants

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 426 · function

```
bool UE::PixelStreaming::FRTCStatsCollector::FVideoSourceStatsSink::Wants(const webrtc::RTCStats & InStats) const
```

Границы Ctags · строки 426–443

```
428 Объявляет — const FString StatsType = FString(InStats.type());
429 Если (StatsType != RTCStatTypes::MediaSource)
431   Возвращает false
433 Перебор — for (const webrtc::RTCStatsMemberInterface* StatMember : InStats.Members())
435   Объявляет — const FString StatName = FString(StatMember->name());
436   Если (StatName == "kind")
438     Объявляет — FString StatMediaKind = StatMember->is_defined() ? ToString(StatMember->ValueToString()) : TEXT("");
439     Возвращает StatMediaKind == "video"
442 Возвращает false
```

<a id="sym-463569"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::FRTCTrackedStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 448 · function

```
UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::FRTCTrackedStat(FName StatName,FName Alias,int NDecimalPlaces,uint8 DisplayFlags)
```

Границы Ctags · строки 448–453

```
451 Записывает в LatestStat.DisplayFlags значение DisplayFlags
452 Записывает в LatestStat.Alias значение Alias
```

<a id="sym-463570"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::CalculateDelta

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 455 · function

```
double UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::CalculateDelta(double Period) const
```

Границы Ctags · строки 455–458

```
457 Возвращает (LatestStat.StatValue - PrevValue) * Period
```

<a id="sym-463571"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::Average

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 460 · function

```
double UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::Average() const
```

Границы Ctags · строки 460–463

```
462 Возвращает (LatestStat.StatValue + PrevValue) * 0.5
```

<a id="sym-463572"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::SetLatestValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 465 · function

```
void UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::SetLatestValue(double InValue)
```

Границы Ctags · строки 465–469

```
467 Записывает в PrevValue значение LatestStat.StatValue
468 Записывает в LatestStat.StatValue значение InValue
```

<a id="sym-463573"></a>

## UE::PixelStreaming::FRTCStatsCollector::FDataChannelStatsSink::FDataChannelStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.cpp, строка 474 · function

```
UE::PixelStreaming::FRTCStatsCollector::FDataChannelStatsSink::FDataChannelStatsSink()
```

Границы Ctags · строки 474–482

```
478 Вызывает AddAliased(PixelStreamingStatNames::MessagesSent, PixelStreamingStatNames::DataChannelMessagesSent, 0, FStatData::EDisplayFlags::TEXT | FStatData::EDisplayFlags::GRAPH)
479 Вызывает AddAliased(PixelStreamingStatNames::MessagesReceived, PixelStreamingStatNames::DataChannelBytesReceived, 0, FStatData::EDisplayFlags::TEXT | FStatData::EDisplayFlags::GRAPH)
480 Вызывает AddAliased(PixelStreamingStatNames::BytesSent, PixelStreamingStatNames::DataChannelBytesSent, 0, FStatData::EDisplayFlags::TEXT | FStatData::EDisplayFlags::GRAPH)
481 Вызывает AddAliased(PixelStreamingStatNames::BytesReceived, PixelStreamingStatNames::DataChannelMessagesReceived, 0, FStatData::EDisplayFlags::TEXT | FStatData::EDisplayFlags::GRAPH)
```

<a id="sym-463574"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCStatsCollector

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 24 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FRTCStatsCollector()
```

[Разбор связанной реализации](symbols-0464.md#sym-463542)

<a id="sym-463575"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCStatsCollector

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 25 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FRTCStatsCollector(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463543)

<a id="sym-463576"></a>

## UE::PixelStreaming::FRTCStatsCollector::OnStatsDelivered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 28 · prototype

```
void UE::PixelStreaming::FRTCStatsCollector::OnStatsDelivered(const rtc::scoped_refptr<const webrtc::RTCStatsReport> & report)
```

[Разбор связанной реализации](symbols-0464.md#sym-463546)

Комментарий исходника

```
Begin RTCStatsCollectorCallback interface
```

<a id="sym-463577"></a>

## UE::PixelStreaming::FRTCStatsCollector::AddRef

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 29 · prototype

```
void UE::PixelStreaming::FRTCStatsCollector::AddRef() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463544)

<a id="sym-463578"></a>

## UE::PixelStreaming::FRTCStatsCollector::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 30 · prototype

```
rtc::RefCountReleaseStatus UE::PixelStreaming::FRTCStatsCollector::Release() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463545)

<a id="sym-463579"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::FRTCTrackedStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 41 · function

```
UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::FRTCTrackedStat(FName StatName,int NDecimalPlaces)
```

AST · строки 41–41

```
41 Инициализирует — : LatestStat(StatName, 0.0, NDecimalPlaces)
41 Пустое тело функции.
```

<a id="sym-463580"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::FRTCTrackedStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 42 · function

```
UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::FRTCTrackedStat(FName StatName,int NDecimalPlaces,uint8 DisplayFlags)
```

AST · строки 42–42

```
42 Инициализирует — : LatestStat(StatName, 0.0, NDecimalPlaces)
42 Записывает в LatestStat.DisplayFlags значение DisplayFlags
```

<a id="sym-463581"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::FRTCTrackedStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 43 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::FRTCTrackedStat(FName StatName,FName Alias,int NDecimalPlaces,uint8 DisplayFlags)
```

[Разбор связанной реализации](symbols-0464.md#sym-463569)

<a id="sym-463582"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::CalculateDelta

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 44 · prototype

```
double UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::CalculateDelta(double Period) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463570)

<a id="sym-463583"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::Average

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 45 · prototype

```
double UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::Average() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463571)

<a id="sym-463584"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::GetLatestStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 46 · function

```
const FStatData & UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::GetLatestStat() const
```

Границы Ctags · строки 46–46

```
46 Возвращает LatestStat
```

<a id="sym-463585"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::SetLatestValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 47 · prototype

```
void UE::PixelStreaming::FRTCStatsCollector::FRTCTrackedStat::SetLatestValue(double InValue)
```

[Разбор связанной реализации](symbols-0464.md#sym-463572)

<a id="sym-463586"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::FStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 60 · function

```
UE::PixelStreaming::FRTCStatsCollector::FStatsSink::FStatsSink(FName InSinkType)
```

AST · строки 60–60

```
60 Инициализирует — : SinkType(InSinkType)
60 Пустое тело функции.
```

<a id="sym-463587"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::~FStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 61 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FStatsSink::~FStatsSink()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463588"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Wants

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 62 · function

```
bool UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Wants(const webrtc::RTCStats & InStats) const
```

AST · строки 62–62

```
62 Возвращает FString(InStats.type()) == SinkType.ToString()
```

<a id="sym-463589"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Process

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 63 · prototype

```
void UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Process(const webrtc::RTCStats & InStats,FString PeerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463547)

<a id="sym-463590"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::PostProcess

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 64 · prototype

```
void UE::PixelStreaming::FRTCStatsCollector::FStatsSink::PostProcess(FString PeerId,double SecondsDelta)
```

[Разбор связанной реализации](symbols-0464.md#sym-463548)

<a id="sym-463591"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::DerivePeerId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 65 · function

```
FString UE::PixelStreaming::FRTCStatsCollector::FStatsSink::DerivePeerId(const webrtc::RTCStats & InStats,FPixelStreamingPlayerId PlayerId) const
```

AST · строки 65–65

```
65 Возвращает PlayerId
```

<a id="sym-463592"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::ExtractValueAndSet

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 67 · prototype

```
bool UE::PixelStreaming::FRTCStatsCollector::FStatsSink::ExtractValueAndSet(const webrtc::RTCStatsMemberInterface * ExtractFrom,FRTCTrackedStat * SetValueHere)
```

[Разбор связанной реализации](symbols-0464.md#sym-463549)

Комментарий исходника

```
returns true if the value is worth storing (false if it started and remains zero)
```

<a id="sym-463593"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Contains

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 68 · function

```
bool UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Contains(const FName StatName) const
```

Возвращает результат Stats.Contains с аргументами StatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает Stats.Contains(StatName)
```

<a id="sym-463594"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::ContainsCalculatedStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 69 · function

```
bool UE::PixelStreaming::FRTCStatsCollector::FStatsSink::ContainsCalculatedStat(const FName & StatName) const
```

Возвращает результат CalculatedStats.Contains с аргументами StatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает CalculatedStats.Contains(StatName)
```

<a id="sym-463595"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Add

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 70 · function

```
void UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Add(FName StatName,int NDecimalPlaces)
```

AST · строки 70–70

```
70 Вызывает Stats.Add(StatName, FRTCTrackedStat(StatName, NDecimalPlaces, FStatData::EDisplayFlags::TEXT))
```

<a id="sym-463596"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::AddAliased

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 71 · prototype

```
void UE::PixelStreaming::FRTCStatsCollector::FStatsSink::AddAliased(FName StatName,FName AliasedName,int NDecimalPlaces,uint8 DisplayFlags)
```

[Разбор связанной реализации](symbols-0464.md#sym-463550)

<a id="sym-463597"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::AddNonRendered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 72 · function

```
void UE::PixelStreaming::FRTCStatsCollector::FStatsSink::AddNonRendered(FName StatName)
```

AST · строки 72–72

```
72 Вызывает Stats.Add(StatName, FRTCTrackedStat(StatName, 2, FStatData::EDisplayFlags::HIDDEN))
```

<a id="sym-463598"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::AddStatCalculator

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 73 · function

```
void UE::PixelStreaming::FRTCStatsCollector::FStatsSink::AddStatCalculator(const TFunction<TOptional<FStatData> (FStatsSink &,double)> & Calculator)
```

Передаёт управление Calculators.Add с аргументами Calculator. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает Calculators.Add(Calculator)
```

<a id="sym-463599"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Get

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 74 · function

```
FRTCTrackedStat * UE::PixelStreaming::FRTCStatsCollector::FStatsSink::Get(const FName & StatName)
```

Возвращает результат Stats.Find с аргументами StatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает Stats.Find(StatName)
```

<a id="sym-463600"></a>

## UE::PixelStreaming::FRTCStatsCollector::FStatsSink::GetCalculatedStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 75 · function

```
FStatData * UE::PixelStreaming::FRTCStatsCollector::FStatsSink::GetCalculatedStat(const FName & StatName)
```

Возвращает результат CalculatedStats.Find с аргументами StatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает CalculatedStats.Find(StatName)
```

<a id="sym-463601"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 94 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::FRTPMediaStatsSink(FName InSinkType,FString InMediaKind)
```

[Разбор связанной реализации](symbols-0464.md#sym-463551)

<a id="sym-463602"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::~FRTPMediaStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 95 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::~FRTPMediaStatsSink()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463603"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::Wants

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 96 · prototype

```
bool UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::Wants(const webrtc::RTCStats & InStats) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463564)

<a id="sym-463604"></a>

## UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::DerivePeerId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 97 · prototype

```
FString UE::PixelStreaming::FRTCStatsCollector::FRTPMediaStatsSink::DerivePeerId(const webrtc::RTCStats & InStats,FPixelStreamingPlayerId PlayerId) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463565)

<a id="sym-463605"></a>

## UE::PixelStreaming::FRTCStatsCollector::FTrackStatsSink::FTrackStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 109 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FTrackStatsSink::FTrackStatsSink()
```

[Разбор связанной реализации](symbols-0464.md#sym-463566)

<a id="sym-463606"></a>

## UE::PixelStreaming::FRTCStatsCollector::FTrackStatsSink::~FTrackStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 110 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FTrackStatsSink::~FTrackStatsSink()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463607"></a>

## UE::PixelStreaming::FRTCStatsCollector::FVideoSourceStatsSink::FVideoSourceStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 120 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FVideoSourceStatsSink::FVideoSourceStatsSink()
```

[Разбор связанной реализации](symbols-0464.md#sym-463567)

<a id="sym-463608"></a>

## UE::PixelStreaming::FRTCStatsCollector::FVideoSourceStatsSink::~FVideoSourceStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 121 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FVideoSourceStatsSink::~FVideoSourceStatsSink()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463609"></a>

## UE::PixelStreaming::FRTCStatsCollector::FVideoSourceStatsSink::Wants

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 122 · prototype

```
bool UE::PixelStreaming::FRTCStatsCollector::FVideoSourceStatsSink::Wants(const webrtc::RTCStats & InStats) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463568)

<a id="sym-463610"></a>

## UE::PixelStreaming::FRTCStatsCollector::FDataChannelStatsSink::FDataChannelStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 132 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FDataChannelStatsSink::FDataChannelStatsSink()
```

[Разбор связанной реализации](symbols-0464.md#sym-463573)

<a id="sym-463611"></a>

## UE::PixelStreaming::FRTCStatsCollector::FDataChannelStatsSink::~FDataChannelStatsSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/RTCStatsCollector.h, строка 133 · prototype

```
UE::PixelStreaming::FRTCStatsCollector::FDataChannelStatsSink::~FDataChannelStatsSink()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463612"></a>

## UE::PixelStreaming::Settings::OnHudStatsToggled

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 348 · function

```
void UE::PixelStreaming::Settings::OnHudStatsToggled(IConsoleVariable * Var)
```

AST · строки 348–366

```
350 Объявляет — bool bHudStatsEnabled = Var->GetBool();
352 Если (!GEngine)
354   Завершает вызов без значения
357 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
359   Если (WorldContext.WorldType == EWorldType::Game || WorldContext.WorldType == EWorldType::PIE)
361     Объявляет — UWorld* World = WorldContext.World();
362     Объявляет — UGameViewportClient* ViewportClient = World->GetGameViewport();
363     Вызывает GEngine->SetEngineStat(World, ViewportClient, TEXT("PixelStreaming"), bHudStatsEnabled)
```

<a id="sym-463613"></a>

## UE::PixelStreaming::Settings::OnKeyframeIntervalChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 368 · function

```
void UE::PixelStreaming::Settings::OnKeyframeIntervalChanged(IConsoleVariable * Var)
```

AST · строки 368–383

```
370 Вызывает AsyncTask(ENamedThreads::GameThread, [Var]() { IConsoleVariable* CVarNVENCKeyframeInterval = IConsoleManager::Get().FindConsoleVariable(TEXT("NVENC.KeyframeInterval")); if (CVarNVENCKeyframeInterval) { CVarNVENCKeyframeInterval->Set(Var->GetInt(), ECVF_SetByCommandline); } IConsoleVariable* CVarAMFKeyframeInterval = IConsoleManager::Get().FindConsoleVariable(TEXT("AMF.KeyframeInterval")); if (CVarNVENCKeyframeInterval) { CVarAMFKeyframeInterval->Set(Var->GetInt(), ECVF_SetByCommandline); } })
```

<a id="sym-463614"></a>

## UE::PixelStreaming::Settings::OnKeyframeIntervalChanged::__anondbf42d070102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 370 · function

```
UE::PixelStreaming::Settings::OnKeyframeIntervalChanged::__anondbf42d070102()
```

Лямбда AST · строки 370–382

```
370 Захват лямбды — [Var]
371 Объявляет — IConsoleVariable* CVarNVENCKeyframeInterval = IConsoleManager::Get().FindConsoleVariable(TEXT("NVENC.KeyframeInterval"));
372 Если (CVarNVENCKeyframeInterval)
374   Вызывает CVarNVENCKeyframeInterval->Set(Var->GetInt(), ECVF_SetByCommandline)
377 Объявляет — IConsoleVariable* CVarAMFKeyframeInterval = IConsoleManager::Get().FindConsoleVariable(TEXT("AMF.KeyframeInterval"));
378 Если (CVarNVENCKeyframeInterval)
380   Вызывает CVarAMFKeyframeInterval->Set(Var->GetInt(), ECVF_SetByCommandline)
```

<a id="sym-463615"></a>

## UE::PixelStreaming::Settings::OnWebRTCFpsChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 385 · function

```
void UE::PixelStreaming::Settings::OnWebRTCFpsChanged(IConsoleVariable * Var)
```

AST · строки 385–390

```
387 Вызывает IPixelStreamingModule::Get().ForEachStreamer([Var](TSharedPtr<IPixelStreamingStreamer> Streamer) { Streamer->SetStreamFPS(Var->GetInt()); })
```

<a id="sym-463616"></a>

## UE::PixelStreaming::Settings::OnWebRTCFpsChanged::__anondbf42d070202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 387 · function

```
UE::PixelStreaming::Settings::OnWebRTCFpsChanged::__anondbf42d070202(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 387–389

```
387 Захват лямбды — [Var]
388 Вызывает Streamer->SetStreamFPS(Var->GetInt())
```

<a id="sym-463617"></a>

## UE::PixelStreaming::Settings::OnWebRTCBitrateRangeChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 392 · function

```
void UE::PixelStreaming::Settings::OnWebRTCBitrateRangeChanged(IConsoleVariable * Var)
```

AST · строки 392–397

```
394 Вызывает IPixelStreamingModule::Get().ForEachStreamer([](TSharedPtr<IPixelStreamingStreamer> Streamer) { Streamer->RefreshStreamBitrate(); })
```

<a id="sym-463618"></a>

## UE::PixelStreaming::Settings::OnWebRTCBitrateRangeChanged::__anondbf42d070302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 394 · function

```
UE::PixelStreaming::Settings::OnWebRTCBitrateRangeChanged::__anondbf42d070302(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 394–396

```
394 Захват лямбды — []
395 Вызывает Streamer->RefreshStreamBitrate()
```

<a id="sym-463619"></a>

## UE::PixelStreaming::Settings::GetRateControlCVar

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 432 · function

```
ERateControlMode UE::PixelStreaming::Settings::GetRateControlCVar()
```

AST · строки 432–439

```
434 Объявляет — const FString EncoderRateControl = CVarPixelStreamingEncoderRateControl.GetValueOnAnyThread();
435 Объявляет — auto const Iter = RateControlCVarMap.find(EncoderRateControl);
436 Если (Iter == std::end(RateControlCVarMap))
437   Возвращает ERateControlMode::CBR
438 Возвращает Iter->second
```

<a id="sym-463620"></a>

## UE::PixelStreaming::Settings::GetMultipassCVar

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 441 · function

```
EMultipassMode UE::PixelStreaming::Settings::GetMultipassCVar()
```

AST · строки 441–448

```
443 Объявляет — const FString EncoderMultipass = CVarPixelStreamingEncoderMultipass.GetValueOnAnyThread();
444 Объявляет — auto const Iter = MultipassCVarMap.find(EncoderMultipass);
445 Если (Iter == std::end(MultipassCVarMap))
446   Возвращает EMultipassMode::Full
447 Возвращает Iter->second
```

<a id="sym-463621"></a>

## UE::PixelStreaming::Settings::GetDegradationPreference

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 450 · function

```
webrtc::DegradationPreference UE::PixelStreaming::Settings::GetDegradationPreference()
```

AST · строки 450–463

```
452 Объявляет — FString DegradationPreference = CVarPixelStreamingDegradationPreference.GetValueOnAnyThread();
453 Если (DegradationPreference == "MAINTAIN_FRAMERATE")
455   Возвращает webrtc::DegradationPreference::MAINTAIN_FRAMERATE
457 Иначе
457   Если (DegradationPreference == "MAINTAIN_RESOLUTION")
459     Возвращает webrtc::DegradationPreference::MAINTAIN_RESOLUTION
462 Возвращает webrtc::DegradationPreference::BALANCED
```

<a id="sym-463622"></a>

## UE::PixelStreaming::Settings::GetH264Profile

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 465 · function

```
EH264Profile UE::PixelStreaming::Settings::GetH264Profile()
```

AST · строки 465–472

```
467 Объявляет — const FString H264Profile = CVarPixelStreamingH264Profile.GetValueOnAnyThread();
468 Объявляет — auto const Iter = H264ProfileMap.find(H264Profile);
469 Если (Iter == std::end(H264ProfileMap))
470   Возвращает EH264Profile::Baseline
471 Возвращает Iter->second
```

<a id="sym-463623"></a>

## UE::PixelStreaming::Settings::GetEncoderPreset

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 474 · function

```
EAVPreset UE::PixelStreaming::Settings::GetEncoderPreset()
```

AST · строки 474–481

```
476 Объявляет — const FString EncoderPreset = CVarPixelStreamingEncoderPreset.GetValueOnAnyThread();
477 Объявляет — auto const Iter = EncoderPresetMap.find(EncoderPreset);
478 Если (Iter == std::end(EncoderPresetMap))
479   Возвращает EAVPreset::UltraLowQuality
480 Возвращает Iter->second
```

<a id="sym-463624"></a>

## UE::PixelStreaming::Settings::ReadSimulcastParameters

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 487 · function

```
void UE::PixelStreaming::Settings::ReadSimulcastParameters()
```

AST · строки 487–521

```
489 Вызывает SimulcastParameters.Layers.Empty()
491 Объявляет — FString StringOptions;
492 Объявляет — bool bPassedSimulcastParams = FParse::Value(FCommandLine::Get(), TEXT("SimulcastParameters="), StringOptions, false);
495 Если (!bPassedSimulcastParams)
498   Записывает в StringOptions значение FString(TEXT("1.0,0,1000000000"))
501 Объявляет — TArray<FString> ParameterArray;
502 Вызывает StringOptions.ParseIntoArray(ParameterArray, TEXT(","), true)
503 Объявляет — const int OptionCount = ParameterArray.Num();
504 Объявляет — bool bSuccess = OptionCount % 3 == 0;
505 Объявляет — int NextOption = 0;
506 Цикл с условием — while (bSuccess && ((OptionCount - NextOption) >= 3))
508   Объявляет — FPixelStreamingSimulcastParameters::FPixelStreamingSimulcastLayer Layer;
509   Записывает в bSuccess значение FDefaultValueHelper::ParseFloat(ParameterArray[NextOption++], Layer.Scaling)
510   Записывает в bSuccess значение FDefaultValueHelper::ParseInt(ParameterArray[NextOption++], Layer.MinBitrate)
511   Записывает в bSuccess значение FDefaultValueHelper::ParseInt(ParameterArray[NextOption++], Layer.MaxBitrate)
512   Вызывает SimulcastParameters.Layers.Add(Layer)
515 Если (!bSuccess)
518   Вызывает UE_LOGF(LogPixelStreaming, Error, "Simulcast parameters malformed. Expected [Scaling_0, MinBitrate_0, MaxBitrate_0, ... , Scaling_N, MinBitrate_N, MaxBitrate_N] as [float, int, int, ... , float, int, int] etc.]")
519   Вызывает SimulcastParameters.Layers.Empty()
```

<a id="sym-463625"></a>

## UE::PixelStreaming::Settings::SetCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 523 · function

```
void UE::PixelStreaming::Settings::SetCodec(EPixelStreamingCodec Codec)
```

AST · строки 523–541

```
525 Выбор ветви — switch (Codec)
527   Ветка default
528   Ветка EPixelStreamingCodec::H264
529     Вызывает CVarPixelStreamingEncoderCodec.AsVariable()->Set(TEXT("H264"))
530     Выходит из ближайшего цикла или switch — break;
531   Ветка EPixelStreamingCodec::AV1
532     Вызывает CVarPixelStreamingEncoderCodec.AsVariable()->Set(TEXT("AV1"))
533     Выходит из ближайшего цикла или switch — break;
534   Ветка EPixelStreamingCodec::VP8
535     Вызывает CVarPixelStreamingEncoderCodec.AsVariable()->Set(TEXT("VP8"))
536     Выходит из ближайшего цикла или switch — break;
537   Ветка EPixelStreamingCodec::VP9
538     Вызывает CVarPixelStreamingEncoderCodec.AsVariable()->Set(TEXT("VP9"))
539     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-463626"></a>

## UE::PixelStreaming::Settings::GetSelectedCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 546 · function

```
EPixelStreamingCodec UE::PixelStreaming::Settings::GetSelectedCodec()
```

AST · строки 546–569

```
548 Объявляет — const FString CodecStr = CVarPixelStreamingEncoderCodec.GetValueOnAnyThread();
549 Если (CodecStr == TEXT("H264"))
551   Возвращает EPixelStreamingCodec::H264
553 Иначе
553   Если (CodecStr == TEXT("AV1"))
555     Возвращает EPixelStreamingCodec::AV1
557   Иначе
557     Если (CodecStr == TEXT("VP8"))
559       Возвращает EPixelStreamingCodec::VP8
561     Иначе
561       Если (CodecStr == TEXT("VP9"))
563         Возвращает EPixelStreamingCodec::VP9
565       Иначе
567         Возвращает EPixelStreamingCodec::H264
```

<a id="sym-463627"></a>

## UE::PixelStreaming::Settings::IsCodecVPX

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 571 · function

```
bool UE::PixelStreaming::Settings::IsCodecVPX()
```

AST · строки 571–575

```
573 Объявляет — EPixelStreamingCodec SelectedCodec = GetSelectedCodec();
574 Возвращает SelectedCodec == EPixelStreamingCodec::VP8 || SelectedCodec == EPixelStreamingCodec::VP9
```

<a id="sym-463628"></a>

## UE::PixelStreaming::Settings::IsCoupledFramerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 577 · function

```
bool UE::PixelStreaming::Settings::IsCoupledFramerate()
```

AST · строки 577–580

```
579 Возвращает !CVarPixelStreamingDecoupleFramerate.GetValueOnAnyThread()
```

<a id="sym-463629"></a>

## UE::PixelStreaming::Settings::GetControlScheme

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 582 · function

```
bool UE::PixelStreaming::Settings::GetControlScheme(FString & OutControlScheme)
```

AST · строки 582–585

```
584 Возвращает FParse::Value(FCommandLine::Get(), TEXT("PixelStreamingControlScheme="), OutControlScheme)
```

<a id="sym-463630"></a>

## UE::PixelStreaming::Settings::GetFastPan

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 587 · function

```
bool UE::PixelStreaming::Settings::GetFastPan(float & OutFastPan)
```

AST · строки 587–590

```
589 Возвращает FParse::Value(FCommandLine::Get(), TEXT("PixelStreamingFastPan="), OutFastPan)
```

<a id="sym-463631"></a>

## UE::PixelStreaming::Settings::GetSignallingServerUrl

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 592 · function

```
bool UE::PixelStreaming::Settings::GetSignallingServerUrl(FString & OutSignallingServerURL)
```

AST · строки 592–595

```
594 Возвращает FParse::Value(FCommandLine::Get(), TEXT("PixelStreamingURL="), OutSignallingServerURL)
```

<a id="sym-463632"></a>

## UE::PixelStreaming::Settings::GetSignallingServerIP

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 597 · function

```
bool UE::PixelStreaming::Settings::GetSignallingServerIP(FString & OutSignallingServerIP)
```

AST · строки 597–600

```
599 Возвращает FParse::Value(FCommandLine::Get(), TEXT("PixelStreamingIP="), OutSignallingServerIP)
```

<a id="sym-463633"></a>

## UE::PixelStreaming::Settings::GetSignallingServerPort

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 602 · function

```
bool UE::PixelStreaming::Settings::GetSignallingServerPort(uint16 & OutSignallingServerPort)
```

AST · строки 602–605

```
604 Возвращает FParse::Value(FCommandLine::Get(), TEXT("PixelStreamingPort="), OutSignallingServerPort)
```

<a id="sym-463634"></a>

## UE::PixelStreaming::Settings::GetVideoPacing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 607 · function

```
bool UE::PixelStreaming::Settings::GetVideoPacing(float & OutPacingFactor,float & OutMaxDelayMs)
```

AST · строки 607–613

```
609 Записывает в OutPacingFactor значение CVarPixelStreamingWebRTCVideoPacingFactor.GetValueOnAnyThread()
610 Записывает в OutMaxDelayMs значение CVarPixelStreamingWebRTCVideoPacingMaxDelay.GetValueOnAnyThread()
612 Возвращает OutPacingFactor >= 0.0 || OutMaxDelayMs >= 0.0
```

<a id="sym-463635"></a>

## UE::PixelStreaming::Settings::GetInputControllerMode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 615 · function

```
EInputControllerMode UE::PixelStreaming::Settings::GetInputControllerMode()
```

AST · строки 615–628

```
618 Объявляет — const FString InputControllerMode = CVarPixelStreamingInputController.GetValueOnAnyThread().ToLower().TrimStartAndEnd();
620 Если (InputControllerMode == TEXT("host"))
622   Возвращает EInputControllerMode::Host
624 Иначе
626   Возвращает EInputControllerMode::Any
```

<a id="sym-463636"></a>

## UE::PixelStreaming::Settings::GetDefaultStreamerID

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 630 · function

```
FString UE::PixelStreaming::Settings::GetDefaultStreamerID()
```

AST · строки 630–633

```
632 Возвращает DefaultStreamerID
```

<a id="sym-463637"></a>

## UE::PixelStreaming::Settings::GetDefaultSignallingURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 635 · function

```
FString UE::PixelStreaming::Settings::GetDefaultSignallingURL()
```

AST · строки 635–638

```
637 Возвращает DefaultSignallingURL
```

<a id="sym-463638"></a>

## UE::PixelStreaming::Settings::ConsumeStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 643 · function

```
void UE::PixelStreaming::Settings::ConsumeStat(FPixelStreamingPlayerId PlayerId,FName StatName,float StatValue)
```

AST · строки 643–646

```
645 Вызывает UE_LOGF(LogPixelStreaming, Log, "[%ls](%ls) = %f", *PlayerId, *StatName.ToString(), StatValue)
```

<a id="sym-463639"></a>

## UE::PixelStreaming::Settings::OnLogStatsChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 650 · function

```
void UE::PixelStreaming::Settings::OnLogStatsChanged(IConsoleVariable * Var)
```

AST · строки 650–668

```
652 Объявляет — bool bLogStats = Var->GetBool();
654 Объявляет — UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates();
655 Если (!Delegates)
657   Завершает вызов без значения
660 Если (bLogStats)
662   Записывает в LogStatsHandle значение Delegates->OnStatChangedNative.AddStatic(&ConsumeStat)
664 Иначе
666   Вызывает Delegates->OnStatChangedNative.Remove(LogStatsHandle)
```

<a id="sym-463640"></a>

## UE::PixelStreaming::Settings::OnPortAllocatorParametersChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 672 · function

```
void UE::PixelStreaming::Settings::OnPortAllocatorParametersChanged(IConsoleVariable * Var)
```

AST · строки 672–748

```
674 Записывает в PortAllocatorParameters значение 0
676 Объявляет — FString StringOptions = Var->GetString();
677 Если (StringOptions.IsEmpty())
679   Завершает вызов без значения
682 Объявляет — TArray<FString> FlagArray;
683 Вызывает StringOptions.ParseIntoArray(FlagArray, TEXT(","), true)
684 Объявляет — int OptionCount = FlagArray.Num();
685 Цикл с условием — while (OptionCount > 0)
687   Объявляет — FString Flag = FlagArray[OptionCount - 1];
690   Если (Flag == "DISABLE_UDP")
692     Обновляет PortAllocatorParameters операцией |= с 0x01
694   Иначе
694     Если (Flag == "DISABLE_STUN")
696       Обновляет PortAllocatorParameters операцией |= с 0x02
698     Иначе
698       Если (Flag == "DISABLE_RELAY")
700         Обновляет PortAllocatorParameters операцией |= с 0x04
702       Иначе
702         Если (Flag == "DISABLE_TCP")
704           Обновляет PortAllocatorParameters операцией |= с 0x08
706         Иначе
706           Если (Flag == "ENABLE_IPV6")
708             Обновляет PortAllocatorParameters операцией |= с 0x40
710           Иначе
710             Если (Flag == "ENABLE_SHARED_SOCKET")
712               Обновляет PortAllocatorParameters операцией |= с 0x100
714             Иначе
714               Если (Flag == "ENABLE_STUN_RETRANSMIT_ATTRIBUTE")
716                 Обновляет PortAllocatorParameters операцией |= с 0x200
718               Иначе
718                 Если (Flag == "DISABLE_ADAPTER_ENUMERATION")
720                   Обновляет PortAllocatorParameters операцией |= с 0x400
722                 Иначе
722                   Если (Flag == "DISABLE_DEFAULT_LOCAL_CANDIDATE")
724                     Обновляет PortAllocatorParameters операцией |= с 0x800
726                   Иначе
726                     Если (Flag == "DISABLE_UDP_RELAY")
728                       Обновляет PortAllocatorParameters операцией |= с 0x1000
730                     Иначе
730                       Если (Flag == "ENABLE_IPV6_ON_WIFI")
732                         Обновляет PortAllocatorParameters операцией |= с 0x4000
734                       Иначе
734                         Если (Flag == "ENABLE_ANY_ADDRESS_PORTS")
736                           Обновляет PortAllocatorParameters операцией |= с 0x8000
738                         Иначе
738                           Если (Flag == "DISABLE_LINK_LOCAL_NETWORKS")
740                             Обновляет PortAllocatorParameters операцией |= с 0x10000
742                           Иначе
744                             Вызывает UE_LOGF(LogPixelStreaming, Warning, "Unknown port allocator flag: %ls", *Flag)
746   Операция — OptionCount--
```

<a id="sym-463641"></a>

## UE::PixelStreaming::Settings::OnStreamerReady

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 755 · function

```
void UE::PixelStreaming::Settings::OnStreamerReady(IPixelStreamingModule & Module)
```

AST · строки 755–759

```
757 Вызывает CVarPixelStreamingLogStats.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnLogStatsChanged))
758 Вызывает CommandLineParseOption(TEXT("PixelStreamingLogStats"), CVarPixelStreamingLogStats)
```

<a id="sym-463642"></a>

## UE::PixelStreaming::Settings::InitialiseSettings

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 761 · function

```
void UE::PixelStreaming::Settings::InitialiseSettings()
```

AST · строки 761–846

```
763 Объявляет — using namespace UE::PixelStreaming;
764 Вызывает UE_LOGF(LogPixelStreaming, Log, "Initialising Pixel Streaming settings.")
766 Вызывает FParse::Value(FCommandLine::Get(), TEXT("PixelStreamingID="), DefaultStreamerID, false)
768 Вызывает CVarPixelStreamingOnScreenStats.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnHudStatsToggled))
769 Вызывает CVarPixelStreamingWebRTCFps.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnWebRTCFpsChanged))
770 Вызывает CVarPixelStreamingWebRTCMinBitrate.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnWebRTCBitrateRangeChanged))
771 Вызывает CVarPixelStreamingWebRTCMaxBitrate.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnWebRTCBitrateRangeChanged))
772 Вызывает CVarPixelStreamingEncoderKeyframeInterval.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnKeyframeIntervalChanged))
773 Вызывает CVarPixelStreamingWebRTCPortAllocatorFlags.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnPortAllocatorParametersChanged))
776 Вызывает CommandLineParseValue(TEXT("PixelStreamingEncoderKeyframeInterval="), CVarPixelStreamingEncoderKeyframeInterval)
777 Вызывает CommandLineParseValue(TEXT("PixelStreamingEncoderTargetBitrate="), CVarPixelStreamingEncoderTargetBitrate)
778 Вызывает CommandLineParseValue(TEXT("PixelStreamingEncoderMaxBitrate="), CVarPixelStreamingEncoderMaxBitrate)
779 Вызывает CommandLineParseValue(TEXT("PixelStreamingEncoderMinQP="), CVarPixelStreamingEncoderMinQP)
780 Вызывает CommandLineParseValue(TEXT("PixelStreamingEncoderMaxQP="), CVarPixelStreamingEncoderMaxQP)
781 Вызывает CommandLineParseValue(TEXT("PixelStreamingEncoderRateControl="), CVarPixelStreamingEncoderRateControl)
782 Вызывает CommandLineParseValue(TEXT("PixelStreamingEncoderMultipass="), CVarPixelStreamingEncoderMultipass)
783 Вызывает CommandLineParseValue(TEXT("PixelStreamingEncoderCodec="), CVarPixelStreamingEncoderCodec)
784 Вызывает CommandLineParseValue(TEXT("PixelStreamingEncoderMaxSessions="), CVarPixelStreamingEncoderMaxSessions)
785 Вызывает CommandLineParseValue(TEXT("PixelStreamingH264Profile="), CVarPixelStreamingH264Profile)
786 Вызывает CommandLineParseValue(TEXT("PixelStreamingEncoderPreset="), CVarPixelStreamingEncoderPreset)
787 Вызывает CommandLineParseValue(TEXT("PixelStreamingDegradationPreference="), CVarPixelStreamingDegradationPreference)
788 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCDegradationPreference="), CVarPixelStreamingDegradationPreference)
789 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCFps="), CVarPixelStreamingWebRTCFps)
790 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCStartBitrate="), CVarPixelStreamingWebRTCStartBitrate)
791 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCMinBitrate="), CVarPixelStreamingWebRTCMinBitrate)
792 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCMaxBitrate="), CVarPixelStreamingWebRTCMaxBitrate)
793 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCLowQpThreshold="), CVarPixelStreamingWebRTCLowQpThreshold)
794 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCHighQpThreshold="), CVarPixelStreamingWebRTCHighQpThreshold)
795 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCVideoPacingFactor="), CVarPixelStreamingWebRTCVideoPacingFactor)
796 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCVideoPacingMaxDelay="), CVarPixelStreamingWebRTCVideoPacingMaxDelay)
797 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCFieldTrials="), CVarPixelStreamingWebRTCFieldTrials)
798 Вызывает CommandLineParseValue(TEXT("PixelStreamingFreezeFrameQuality"), CVarPixelStreamingFreezeFrameQuality)
799 Вызывает CommandLineParseValue(TEXT("PixelStreamingInputController="), CVarPixelStreamingInputController)
800 Вызывает CommandLineParseValue(TEXT("PixelStreamingSignalingReconnectInterval="), CVarPixelStreamingSignalingReconnectInterval)
801 Вызывает CommandLineParseValue(TEXT("PixelStreamingDecoupleWaitFactor="), CVarPixelStreamingDecoupleWaitFactor)
802 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCMinPort="), CVarPixelStreamingWebRTCMinPort)
803 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCMaxPort="), CVarPixelStreamingWebRTCMaxPort)
804 Вызывает CommandLineParseValue(TEXT("PixelStreamingWebRTCPortAllocatorFlags="), CVarPixelStreamingWebRTCPortAllocatorFlags)
807 Вызывает CommandLineParseOption(TEXT("PixelStreamingOnScreenStats"), CVarPixelStreamingOnScreenStats)
808 Вызывает CommandLineParseOption(TEXT("PixelStreamingHudStats"), CVarPixelStreamingOnScreenStats)
809 Вызывает CommandLineParseOption(TEXT("PixelStreamingDebugDumpFrame"), CVarPixelStreamingDebugDumpFrame)
810 Вызывает CommandLineParseOption(TEXT("PixelStreamingEnableFillerData"), CVarPixelStreamingEnableFillerData)
811 Вызывает CommandLineParseOption(TEXT("PixelStreamingWebRTCDisableStats"), CVarPixelStreamingWebRTCDisableStats)
812 Вызывает CommandLineParseOption(TEXT("PixelStreamingWebRTCDisableReceiveAudio"), CVarPixelStreamingWebRTCDisableReceiveAudio)
813 Вызывает CommandLineParseOption(TEXT("PixelStreamingWebRTCDisableTransmitAudio"), CVarPixelStreamingWebRTCDisableTransmitAudio)
814 Вызывает CommandLineParseOption(TEXT("PixelStreamingWebRTCDisableTransmitVideo"), CVarPixelStreamingWebRTCDisableTransmitVideo)
815 Вызывает CommandLineParseOption(TEXT("PixelStreamingWebRTCDisableAudioSync"), CVarPixelStreamingWebRTCDisableAudioSync)
816 Вызывает CommandLineParseOption(TEXT("PixelStreamingWebRTCDisableFrameDropper"), CVarPixelStreamingWebRTCDisableFrameDropper)
817 Вызывает CommandLineParseOption(TEXT("PixelStreamingSendPlayerIdAsInteger"), CVarSendPlayerIdAsInteger)
818 Вызывает CommandLineParseOption(TEXT("PixelStreamingWebRTCUseLegacyAudioDevice"), CVarPixelStreamingWebRTCUseLegacyAudioDevice)
819 Вызывает CommandLineParseOption(TEXT("PixelStreamingWebRTCEnableFlexFec"), CVarPixelStreamingWebRTCEnableFlexFec)
820 Вызывает CommandLineParseOption(TEXT("PixelStreamingDisableLatencyTester"), CVarPixelStreamingDisableLatencyTester)
821 Вызывает CommandLineParseOption(TEXT("PixelStreamingVPXUseCompute"), CVarPixelStreamingVPXUseCompute)
822 Вызывает CommandLineParseOption(TEXT("PixelStreamingExperimentalAudioInput"), CVarPixelStreamingExperimentalAudioInput)
823 Вызывает CommandLineParseOption(TEXT("PixelStreamingNegotiateCodecs"), CVarPixelStreamingWebRTCNegotiateCodecs)
824 Вызывает CommandLineParseOption(TEXT("PixelStreamingCaptureUseFence"), CVarPixelStreamingCaptureUseFence)
825 Вызывает CommandLineParseOption(TEXT("PixelStreamingDecoupleFramerate"), CVarPixelStreamingDecoupleFramerate)
826 Вызывает CommandLineParseOption(TEXT("PixelStreamingUseMediaCapture"), CVarPixelStreamingUseMediaCapture)
828 Вызывает ReadSimulcastParameters()
830 Объявляет — IPixelStreamingModule& Module = IPixelStreamingModule::Get();
831 Вызывает Module.OnReady().AddStatic(&OnStreamerReady)
833 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("PixelStreaming.StartStreaming"), TEXT("Start all streaming sessions"), FConsoleCommandDelegate::CreateLambda([]() { IPixelStreamingModule::Get().StartStreaming(); }))
840 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("PixelStreaming.StopStreaming"), TEXT("End any existing streaming sessions."), FConsoleCommandDelegate::CreateLambda([]() { IPixelStreamingModule::Get().StopStreaming(); }))
```

<a id="sym-463643"></a>

## UE::PixelStreaming::Settings::InitialiseSettings::__anondbf42d070402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 836 · function

```
UE::PixelStreaming::Settings::InitialiseSettings::__anondbf42d070402()
```

Лямбда AST · строки 836–838

```
836 Захват лямбды — []
837 Вызывает IPixelStreamingModule::Get().StartStreaming()
```

<a id="sym-463644"></a>

## UE::PixelStreaming::Settings::InitialiseSettings::__anondbf42d070502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.cpp, строка 843 · function

```
UE::PixelStreaming::Settings::InitialiseSettings::__anondbf42d070502()
```

Лямбда AST · строки 843–845

```
843 Захват лямбды — []
844 Вызывает IPixelStreamingModule::Get().StopStreaming()
```

<a id="sym-463645"></a>

## UE::PixelStreaming::Settings::InitialiseSettings

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 17 · prototype

```
void UE::PixelStreaming::Settings::InitialiseSettings()
```

[Разбор связанной реализации](symbols-0464.md#sym-463642)

<a id="sym-463646"></a>

## UE::PixelStreaming::Settings::IsCoupledFramerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 97 · prototype

```
bool UE::PixelStreaming::Settings::IsCoupledFramerate()
```

[Разбор связанной реализации](symbols-0464.md#sym-463628)

Комментарий исходника

```
Begin utility functions etc.
```

<a id="sym-463647"></a>

## UE::PixelStreaming::Settings::IsCodecVPX

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 98 · prototype

```
bool UE::PixelStreaming::Settings::IsCodecVPX()
```

[Разбор связанной реализации](symbols-0464.md#sym-463627)

<a id="sym-463648"></a>

## UE::PixelStreaming::Settings::SetCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 99 · prototype

```
void UE::PixelStreaming::Settings::SetCodec(EPixelStreamingCodec Codec)
```

[Разбор связанной реализации](symbols-0464.md#sym-463625)

<a id="sym-463649"></a>

## UE::PixelStreaming::Settings::GetSelectedCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 100 · prototype

```
EPixelStreamingCodec UE::PixelStreaming::Settings::GetSelectedCodec()
```

[Разбор связанной реализации](symbols-0464.md#sym-463626)

<a id="sym-463650"></a>

## UE::PixelStreaming::Settings::GetRateControlCVar

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 101 · prototype

```
ERateControlMode UE::PixelStreaming::Settings::GetRateControlCVar()
```

[Разбор связанной реализации](symbols-0464.md#sym-463619)

<a id="sym-463651"></a>

## UE::PixelStreaming::Settings::GetMultipassCVar

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 102 · prototype

```
EMultipassMode UE::PixelStreaming::Settings::GetMultipassCVar()
```

[Разбор связанной реализации](symbols-0464.md#sym-463620)

<a id="sym-463652"></a>

## UE::PixelStreaming::Settings::GetDegradationPreference

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 103 · prototype

```
webrtc::DegradationPreference UE::PixelStreaming::Settings::GetDegradationPreference()
```

[Разбор связанной реализации](symbols-0464.md#sym-463621)

<a id="sym-463653"></a>

## UE::PixelStreaming::Settings::GetH264Profile

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 104 · prototype

```
EH264Profile UE::PixelStreaming::Settings::GetH264Profile()
```

[Разбор связанной реализации](symbols-0464.md#sym-463622)

<a id="sym-463654"></a>

## UE::PixelStreaming::Settings::GetEncoderPreset

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 105 · prototype

```
EAVPreset UE::PixelStreaming::Settings::GetEncoderPreset()
```

[Разбор связанной реализации](symbols-0464.md#sym-463623)

<a id="sym-463655"></a>

## UE::PixelStreaming::Settings::GetInputControllerMode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 106 · prototype

```
EInputControllerMode UE::PixelStreaming::Settings::GetInputControllerMode()
```

[Разбор связанной реализации](symbols-0464.md#sym-463635)

<a id="sym-463656"></a>

## UE::PixelStreaming::Settings::GetDefaultStreamerID

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 107 · prototype

```
FString UE::PixelStreaming::Settings::GetDefaultStreamerID()
```

[Разбор связанной реализации](symbols-0464.md#sym-463636)

<a id="sym-463657"></a>

## UE::PixelStreaming::Settings::GetDefaultSignallingURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 108 · prototype

```
FString UE::PixelStreaming::Settings::GetDefaultSignallingURL()
```

[Разбор связанной реализации](symbols-0464.md#sym-463637)

<a id="sym-463658"></a>

## UE::PixelStreaming::Settings::GetControlScheme

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 109 · prototype

```
bool UE::PixelStreaming::Settings::GetControlScheme(FString & OutControlScheme)
```

[Разбор связанной реализации](symbols-0464.md#sym-463629)

<a id="sym-463659"></a>

## UE::PixelStreaming::Settings::GetFastPan

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 110 · prototype

```
bool UE::PixelStreaming::Settings::GetFastPan(float & OutFastPan)
```

[Разбор связанной реализации](symbols-0464.md#sym-463630)

<a id="sym-463660"></a>

## UE::PixelStreaming::Settings::GetSignallingServerUrl

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 111 · prototype

```
bool UE::PixelStreaming::Settings::GetSignallingServerUrl(FString & OutSignallingServerURL)
```

[Разбор связанной реализации](symbols-0464.md#sym-463631)

<a id="sym-463661"></a>

## UE::PixelStreaming::Settings::GetSignallingServerIP

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 112 · prototype

```
bool UE::PixelStreaming::Settings::GetSignallingServerIP(FString & OutSignallingServerIP)
```

[Разбор связанной реализации](symbols-0464.md#sym-463632)

<a id="sym-463662"></a>

## UE::PixelStreaming::Settings::GetSignallingServerPort

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 113 · prototype

```
bool UE::PixelStreaming::Settings::GetSignallingServerPort(uint16 & OutSignallingServerPort)
```

[Разбор связанной реализации](symbols-0464.md#sym-463633)

<a id="sym-463663"></a>

## UE::PixelStreaming::Settings::GetVideoPacing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Settings.h, строка 120 · prototype

```
bool UE::PixelStreaming::Settings::GetVideoPacing(float & OutPacingFactor,float & OutMaxDelayMs)
```

[Разбор связанной реализации](symbols-0464.md#sym-463634)

Комментарий исходника

```
@param OutPacingFactor The pacing factor to use for the field trial.
@param OutMaxDelayMs The max delay to use for the field trial.
@return True if WebRTC-Video-Pacing field trial is enabled.
```

<a id="sym-463664"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::FPixelStreamingSignallingConnectionObserver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 9 · function

```
UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::FPixelStreamingSignallingConnectionObserver(FStreamer & InStreamer)
```

AST · строки 9–12

```
10 Инициализирует — : Streamer(InStreamer)
11 Пустое тело функции.
```

<a id="sym-463665"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 14 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingConnected()
```

AST · строки 14–17

```
16 Вызывает Streamer.OnStreamingStarted().Broadcast(&Streamer)
```

<a id="sym-463666"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 19 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingDisconnected(int32 StatusCode,const FString & Reason,bool bWasClean)
```

Передаёт управление Streamer.DeleteAllPlayerSessions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Streamer.DeleteAllPlayerSessions()
```

<a id="sym-463667"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 24 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingError(const FString & ErrorMsg)
```

Передаёт управление Streamer.DeleteAllPlayerSessions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Streamer.DeleteAllPlayerSessions()
```

<a id="sym-463668"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 29 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingConfig(const webrtc::PeerConnectionInterface::RTCConfiguration & Config)
```

AST · строки 29–35

```
31 Записывает в Streamer.PeerConnectionConfig значение Config
34 Записывает в Streamer.PeerConnectionConfig.media_config.video.periodic_alr_bandwidth_probing значение true
```

<a id="sym-463669"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 38 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription(FPixelStreamingPlayerId PlayerId,webrtc::SdpType Type,const FString & Sdp)
```

AST · строки 38–55

```
40 Выбор ветви — switch (Type)
42   Ветка webrtc::SdpType::kOffer
43     Вызывает Streamer.OnOffer(PlayerId, Sdp)
44     Выходит из ближайшего цикла или switch — break;
45   Ветка webrtc::SdpType::kAnswer
46   Ветка webrtc::SdpType::kPrAnswer
48     Вызывает Streamer.OnAnswer(PlayerId, Sdp)
49     Выходит из ближайшего цикла или switch — break;
51   Ветка webrtc::SdpType::kRollback
52     Вызывает UE_LOGF(LogPixelStreaming, Error, "Rollback SDP is currently unsupported. SDP is: %ls", *Sdp)
53     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-463670"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 57 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate(FPixelStreamingPlayerId PlayerId,const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

AST · строки 57–63

```
59 Если (FPlayerContext* PlayerContext = Streamer.Players->Find(PlayerId))
61   Вызывает PlayerContext->PeerConnection->AddRemoteIceCandidate(SdpMid, SdpMLineIndex, Sdp)
```

<a id="sym-463671"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 65 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerConnected(FPixelStreamingPlayerId PlayerId,const FPixelStreamingPlayerConfig & PlayerConfig,bool bSendOffer)
```

Передаёт управление Streamer.OnPlayerConnected с аргументами PlayerId, PlayerConfig, bSendOffer. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Streamer.OnPlayerConnected(PlayerId, PlayerConfig, bSendOffer)
```

<a id="sym-463672"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 70 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerDisconnected(FPixelStreamingPlayerId PlayerId)
```

AST · строки 70–74

```
72 Вызывает UE_LOGF(LogPixelStreaming, Log, "player %ls disconnected", *PlayerId)
73 Вызывает Streamer.DeletePlayerSession(PlayerId)
```

<a id="sym-463673"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSFUPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 76 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSFUPeerDataChannels(FPixelStreamingPlayerId SFUId,FPixelStreamingPlayerId PlayerId,int32 SendStreamId,int32 RecvStreamId)
```

AST · строки 76–87

```
78 Объявляет — FPlayerContext* PlayerContext = Streamer.Players->Find(SFUId);
79 Если (PlayerContext == nullptr)
81   Вызывает UE_LOGF(LogPixelStreaming, Error, "Trying to create data channels from SFU connection but no SFU connection found.")
82   Завершает вызов без значения
85 Объявляет — TSharedPtr<FPixelStreamingDataChannel> NewChannel = FPixelStreamingDataChannel::Create(*PlayerContext->PeerConnection, SendStreamId, RecvStreamId);
86 Вызывает Streamer.AddNewDataChannel(PlayerId, NewChannel)
```

<a id="sym-463674"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnPlayerRequestsBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 89 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnPlayerRequestsBitrate(FPixelStreamingPlayerId PlayerId,int MinBitrate,int MaxBitrate)
```

Передаёт управление Streamer.PlayerRequestsBitrate с аргументами PlayerId, MinBitrate, MaxBitrate. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает Streamer.PlayerRequestsBitrate(PlayerId, MinBitrate, MaxBitrate)
```

<a id="sym-463675"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingStreamerList

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 95 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingStreamerList(const TArray<FString> & StreamerList)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает unimplemented()
```

<a id="sym-463676"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 100 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription(webrtc::SdpType Type,const FString & Sdp)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает unimplemented()
```

<a id="sym-463677"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 105 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate(const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает unimplemented()
```

<a id="sym-463678"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerCount

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 110 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerCount(uint32 Count)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает unimplemented()
```

<a id="sym-463679"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.cpp, строка 115 · function

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPeerDataChannels(int32 SendStreamId,int32 RecvStreamId)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает unimplemented()
```

<a id="sym-463680"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::FPixelStreamingSignallingConnectionObserver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 13 · prototype

```
UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::FPixelStreamingSignallingConnectionObserver(FStreamer & InStreamer)
```

[Разбор связанной реализации](symbols-0464.md#sym-463664)

<a id="sym-463681"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::~FPixelStreamingSignallingConnectionObserver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 14 · prototype

```
UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::~FPixelStreamingSignallingConnectionObserver()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463682"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 16 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingConnected()
```

[Разбор связанной реализации](symbols-0464.md#sym-463665)

<a id="sym-463683"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 17 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingDisconnected(int32 StatusCode,const FString & Reason,bool bWasClean)
```

[Разбор связанной реализации](symbols-0464.md#sym-463666)

<a id="sym-463684"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 18 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingError(const FString & ErrorMsg)
```

[Разбор связанной реализации](symbols-0464.md#sym-463667)

<a id="sym-463685"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 19 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingConfig(const webrtc::PeerConnectionInterface::RTCConfiguration & Config)
```

[Разбор связанной реализации](symbols-0464.md#sym-463668)

<a id="sym-463686"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 22 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription(FPixelStreamingPlayerId PlayerId,webrtc::SdpType Type,const FString & Sdp)
```

[Разбор связанной реализации](symbols-0464.md#sym-463669)

Комментарий исходника

```
Streamer-only
```

<a id="sym-463687"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 23 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate(FPixelStreamingPlayerId PlayerId,const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

[Разбор связанной реализации](symbols-0464.md#sym-463670)

<a id="sym-463688"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 24 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerConnected(FPixelStreamingPlayerId PlayerId,const FPixelStreamingPlayerConfig & PlayerConfig,bool bSendOffer)
```

[Разбор связанной реализации](symbols-0464.md#sym-463671)

<a id="sym-463689"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 25 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerDisconnected(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463672)

<a id="sym-463690"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSFUPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 26 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSFUPeerDataChannels(FPixelStreamingPlayerId SFUId,FPixelStreamingPlayerId PlayerId,int32 SendStreamId,int32 RecvStreamId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463673)

<a id="sym-463691"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnPlayerRequestsBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 27 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnPlayerRequestsBitrate(FPixelStreamingPlayerId PlayerId,int MinBitrate,int MaxBitrate)
```

[Разбор связанной реализации](symbols-0464.md#sym-463674)

<a id="sym-463692"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingStreamerList

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 30 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingStreamerList(const TArray<FString> & StreamerList)
```

[Разбор связанной реализации](symbols-0464.md#sym-463675)

Комментарий исходника

```
Player-only
```

<a id="sym-463693"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 31 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription(webrtc::SdpType Type,const FString & Sdp)
```

[Разбор связанной реализации](symbols-0464.md#sym-463676)

<a id="sym-463694"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 32 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate(const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

[Разбор связанной реализации](symbols-0464.md#sym-463677)

<a id="sym-463695"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerCount

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 33 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPlayerCount(uint32 Count)
```

[Разбор связанной реализации](symbols-0464.md#sym-463678)

<a id="sym-463696"></a>

## UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/SignallingConnectionObserver.h, строка 34 · prototype

```
void UE::PixelStreaming::FPixelStreamingSignallingConnectionObserver::OnSignallingPeerDataChannels(int32 SendStreamId,int32 RecvStreamId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463679)

<a id="sym-463697"></a>

## IPixelStreamingStats::Get

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 15 · function

```
IPixelStreamingStats & IPixelStreamingStats::Get()
```

Границы Ctags · строки 15–19

```
17 Объявляет — IPixelStreamingStats* Stats = UE::PixelStreaming::FStats::Get();
18 Возвращает *Stats
```

<a id="sym-463698"></a>

## UE::PixelStreaming::FStats::Get

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 25 · function

```
FStats * UE::PixelStreaming::FStats::Get()
```

AST · строки 25–32

```
27 Если (Instance == nullptr)
29   Записывает в Instance значение new FStats()
31 Возвращает Instance
```

<a id="sym-463699"></a>

## UE::PixelStreaming::FStats::FStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 34 · function

```
UE::PixelStreaming::FStats::FStats()
```

AST · строки 34–38

```
36 Вызывает checkf(Instance == nullptr, TEXT("There should only ever been one PixelStreaming stats object."))
37 Вызывает UConsole::RegisterConsoleAutoCompleteEntries.AddRaw(this, &FStats::UpdateConsoleAutoComplete)
```

<a id="sym-463700"></a>

## UE::PixelStreaming::FStats::StorePeerStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 40 · function

```
void UE::PixelStreaming::FStats::StorePeerStat(FPixelStreamingPlayerId PlayerId,FName StatCategory,FStatData Stat)
```

AST · строки 40–69

```
42 Объявляет — FName& StatName = Stat.Alias.IsSet() ? Stat.Alias.GetValue() : Stat.StatName;
44 Объявляет — bool Updated = false;
46 Объявляет — FScopeLock Lock(&PeerStatsCS);
48 Если (!PeerStats.Contains(PlayerId))
50   Вызывает PeerStats.Add(PlayerId, FPeerStats(PlayerId))
51   Записывает в Updated значение true
53 Иначе
55   Записывает в Updated значение PeerStats[PlayerId].StoreStat(StatCategory, Stat)
59 Если (Updated)
61   Если (Stat.ShouldGraph())
63     Вызывает GraphValue(StatName, Stat.StatValue, 60, 0, Stat.StatValue * 10.0f, 0)
67   Вызывает FireStatChanged(PlayerId, StatName, Stat.StatValue)
```

<a id="sym-463701"></a>

## UE::PixelStreaming::FStats::QueryPeerStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 71 · function

```
bool UE::PixelStreaming::FStats::QueryPeerStat(FPixelStreamingPlayerId PlayerId,FName StatCategory,FName StatToQuery,double & OutValue) const
```

AST · строки 71–81

```
73 Объявляет — FScopeLock Lock(&PeerStatsCS);
75 Если (const FPeerStats* SinglePeerStats = PeerStats.Find(PlayerId))
77   Возвращает SinglePeerStats->GetStat(StatCategory, StatToQuery, OutValue)
80 Возвращает false
```

<a id="sym-463702"></a>

## UE::PixelStreaming::FStats::RemovePeerStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 83 · function

```
void UE::PixelStreaming::FStats::RemovePeerStats(FPixelStreamingPlayerId PlayerId)
```

AST · строки 83–107

```
85 Объявляет — FScopeLock Lock(&PeerStatsCS);
87 Вызывает PeerStats.Remove(PlayerId)
89 Если (PlayerId == SFU_PLAYER_ID)
91   Объявляет — TArray<FPixelStreamingPlayerId> ToRemove;
93   Перебор — for (auto& Entry : PeerStats)
95     Объявляет — FPixelStreamingPlayerId PeerId = Entry.Key;
96     Если (PeerId.Contains(TEXT("Simulcast"), ESearchCase::IgnoreCase, ESearchDir::FromStart))
98       Вызывает ToRemove.Add(PeerId)
102   Перебор — for (FPixelStreamingPlayerId SimulcastLayerId : ToRemove)
104     Вызывает PeerStats.Remove(SimulcastLayerId)
```

<a id="sym-463703"></a>

## UE::PixelStreaming::CalcMA

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 109 · function

```
double UE::PixelStreaming::CalcMA(double PrevAvg,int NumSamples,double Value)
```

AST · строки 109–113

```
111 Объявляет — const double Result = NumSamples * PrevAvg + Value;
112 Возвращает Result / (PrevAvg + 1.0)
```

<a id="sym-463704"></a>

## UE::PixelStreaming::CalcEMA

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 115 · function

```
double UE::PixelStreaming::CalcEMA(double PrevAvg,int NumSamples,double Value)
```

AST · строки 115–120

```
117 Объявляет — const double Mult = 2.0 / (NumSamples + 1.0);
118 Объявляет — const double Result = (Value - PrevAvg) * Mult + PrevAvg;
119 Возвращает Result
```

<a id="sym-463705"></a>

## UE::PixelStreaming::FStats::StoreApplicationStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 122 · function

```
void UE::PixelStreaming::FStats::StoreApplicationStat(FStatData Stat)
```

AST · строки 122–189

```
124 Объявляет — bool bUpdated = false;
127 Объявляет — FName& StatName = Stat.Alias.IsSet() ? Stat.Alias.GetValue() : Stat.StatName;
129 Если (Stat.ShouldGraph())
131   Вызывает GraphValue(StatName, Stat.StatValue, 60, 0, Stat.StatValue, 0)
135 Объявляет — FScopeLock Lock(&ApplicationStatsCS);
137 Если (ApplicationStats.Contains(StatName))
139   Объявляет — FStoredStat* StoredStat = ApplicationStats.Find(StatName);
141   Если (Stat.bSmooth && StoredStat->Stat.StatValue != 0)
143     Объявляет — const int MaxSamples = 60;
144     Записывает в StoredStat->Stat.NumSamples значение FGenericPlatformMath::Min(MaxSamples, StoredStat->Stat.NumSamples + 1)
145     Если (StoredStat->Stat.NumSamples < MaxSamples)
147       Записывает в StoredStat->Stat.LastEMA значение CalcMA(StoredStat->Stat.LastEMA, StoredStat->Stat.NumSamples - 1, Stat.StatValue)
149     Иначе
151       Записывает в StoredStat->Stat.LastEMA значение CalcEMA(StoredStat->Stat.LastEMA, StoredStat->Stat.NumSamples - 1, Stat.StatValue)
153     Записывает в StoredStat->Stat.StatValue значение StoredStat->Stat.LastEMA
154     Записывает в bUpdated значение true
156   Иначе
158     Записывает в bUpdated значение StoredStat->Stat.StatValue != Stat.StatValue
159     Записывает в StoredStat->Stat.StatValue значение Stat.StatValue
162   Если (bUpdated && StoredStat->Renderable.IsSet())
164     Объявляет — FText TextToDisplay = FText::FromString(FString::Printf(TEXT("%s: %.*f"), *Stat.StatName.ToString(), Stat.NDecimalPlacesToPrint, StoredStat->Stat.StatValue));
165     Записывает в StoredStat->Renderable.GetValue().Text значение TextToDisplay
168 Иначе
170   Объявляет — FText TextToDisplay = FText::FromString(FString::Printf(TEXT("%s: %.*f"), *Stat.StatName.ToString(), Stat.NDecimalPlacesToPrint, Stat.StatValue));
171   Объявляет — FStoredStat StoredStat(Stat);
173   Если (Stat.ShouldDisplayText())
175     Объявляет — FCanvasTextItem Text = FCanvasTextItem(FVector2D(0, 0), TextToDisplay, FSlateFontInfo(FSlateFontInfo(UEngine::GetSmallFont(), 12)), FLinearColor(0, 1, 0));
176     Вызывает Text.EnableShadow(FLinearColor::Black)
177     Записывает в StoredStat.Renderable значение Text
180   Вызывает ApplicationStats.Add(StatName, StoredStat)
181   Записывает в bUpdated значение true
185 Если (bUpdated)
187   Вызывает FireStatChanged(FPixelStreamingPlayerId(TEXT("Application")), Stat.StatName, Stat.StatValue)
```

<a id="sym-463706"></a>

## UE::PixelStreaming::FStats::FireStatChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 191 · function

```
void UE::PixelStreaming::FStats::FireStatChanged(FPixelStreamingPlayerId PlayerId,FName StatName,float StatValue)
```

AST · строки 191–202

```
195 Вызывает AsyncTask(ENamedThreads::GameThread, [PlayerId, StatName, StatValue]() { if (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates()) { Delegates->OnStatChangedNative.Broadcast(PlayerId, StatName, StatValue); Delegates->OnStatChanged.Broadcast(PlayerId, StatName, StatValue); } })
```

<a id="sym-463707"></a>

## UE::PixelStreaming::FStats::FireStatChanged::__anonace43a050102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 195 · function

```
UE::PixelStreaming::FStats::FireStatChanged::__anonace43a050102()
```

Лямбда AST · строки 195–201

```
195 Захват лямбды — [PlayerId, StatName, StatValue]
196 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
198   Вызывает Delegates->OnStatChangedNative.Broadcast(PlayerId, StatName, StatValue)
199   Вызывает Delegates->OnStatChanged.Broadcast(PlayerId, StatName, StatValue)
```

<a id="sym-463708"></a>

## UE::PixelStreaming::FStats::UpdateConsoleAutoComplete

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 204 · function

```
void UE::PixelStreaming::FStats::UpdateConsoleAutoComplete(TArray<FAutoCompleteCommand> & AutoCompleteList)
```

AST · строки 204–221

```
208 Объявляет — const UConsoleSettings* ConsoleSettings = GetDefault<UConsoleSettings>();
210 Вызывает AutoCompleteList.AddDefaulted()
211 Объявляет — FAutoCompleteCommand& AutoCompleteCommand = AutoCompleteList.Last();
212 Записывает в AutoCompleteCommand.Command значение TEXT("Stat PixelStreaming")
213 Записывает в AutoCompleteCommand.Desc значение TEXT("Displays stats about Pixel Streaming on screen.")
214 Записывает в AutoCompleteCommand.Color значение ConsoleSettings->AutoCompleteCommandColor
216 Вызывает AutoCompleteList.AddDefaulted()
217 Объявляет — FAutoCompleteCommand& AutoCompleteGraphCommand = AutoCompleteList.Last();
218 Записывает в AutoCompleteGraphCommand.Command значение TEXT("Stat PixelStreamingGraphs")
219 Записывает в AutoCompleteGraphCommand.Desc значение TEXT("Displays graphs about Pixel Streaming on screen.")
220 Записывает в AutoCompleteGraphCommand.Color значение ConsoleSettings->AutoCompleteCommandColor
```

<a id="sym-463709"></a>

## UE::PixelStreaming::FStats::OnRenderStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 223 · function

```
int32 UE::PixelStreaming::FStats::OnRenderStats(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 223–314

```
225 Если (GAreScreenMessagesEnabled)
227   Обновляет Y операцией += с 50
229   Объявляет — int32 YStart = Y;
234   Объявляет — FScopeLock Lock(&ApplicationStatsCS);
236   Перебор — for (auto& ApplicationStatEntry : ApplicationStats)
238     Объявляет — FStoredStat& StatToDraw = ApplicationStatEntry.Value;
239     Если (!StatToDraw.Renderable.IsSet())
241       Переходит к следующей итерации — continue;
243     Объявляет — FCanvasTextItem& Text = StatToDraw.Renderable.GetValue();
244     Записывает в Text.Position.X значение X
245     Записывает в Text.Position.Y значение Y
246     Вызывает Canvas->DrawItem(Text)
247     Обновляет Y операцией += с Text.DrawnSize.Y
254   Обновляет X операцией += с 435
257   Объявляет — FScopeLock Lock(&PeerStatsCS);
260   Перебор — for (auto& EachPeerEntry : PeerStats)
262     Объявляет — FPeerStats& SinglePeerStats = EachPeerEntry.Value;
263     Если (SinglePeerStats.GetStatGroups().Num() == 0)
265       Переходит к следующей итерации — continue;
269     Записывает в Y значение YStart
271     Записывает в SinglePeerStats.PlayerIdCanvasItem.Position.X значение X
272     Записывает в SinglePeerStats.PlayerIdCanvasItem.Position.Y значение Y
273     Вызывает Canvas->DrawItem(SinglePeerStats.PlayerIdCanvasItem)
274     Обновляет Y операцией += с SinglePeerStats.PlayerIdCanvasItem.DrawnSize.Y
277     Перебор — for (auto& StatGroupEntry : SinglePeerStats.GetStatGroups())
279       Объявляет — const FStatGroup& StatGroup = StatGroupEntry.Value;
283       Объявляет — const FCanvasTextItem& Text = StatGroup.CategoryCanvasItem;
284       Объявляет — FCanvasTextItem& NonConstText = const_cast<FCanvasTextItem&>(Text);
285       Записывает в NonConstText.Position.X значение X
286       Записывает в NonConstText.Position.Y значение Y
287       Вызывает Canvas->DrawItem(NonConstText)
288       Обновляет Y операцией += с NonConstText.DrawnSize.Y
292       Перебор — for (auto& StatEntry : StatGroup.GetStoredStats())
294         Объявляет — const FStoredStat& Stat = StatEntry.Value;
295         Если (!Stat.Renderable.IsSet())
297           Переходит к следующей итерации — continue;
299         Объявляет — const FCanvasTextItem& Text = Stat.Renderable.GetValue();
300         Объявляет — FCanvasTextItem& NonConstText = const_cast<FCanvasTextItem&>(Text);
301         Записывает в NonConstText.Position.X значение X
302         Записывает в NonConstText.Position.Y значение Y
303         Вызывает Canvas->DrawItem(NonConstText)
304         Обновляет Y операцией += с NonConstText.DrawnSize.Y
309     Обновляет X операцией += с 250
313 Возвращает Y
```

<a id="sym-463710"></a>

## UE::PixelStreaming::FStats::OnToggleStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 316 · function

```
bool UE::PixelStreaming::FStats::OnToggleStats(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 316–320

```
319 Возвращает true
```

<a id="sym-463711"></a>

## UE::PixelStreaming::FStats::OnToggleGraphs

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 322 · function

```
bool UE::PixelStreaming::FStats::OnToggleGraphs(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 322–325

```
324 Возвращает true
```

<a id="sym-463712"></a>

## UE::PixelStreaming::FStats::OnRenderGraphs

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 327 · function

```
int32 UE::PixelStreaming::FStats::OnRenderGraphs(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 327–363

```
329 Вызывает checkf(IsInGameThread(), TEXT("FStats::OnRenderGraphs must be called from the gamethread."))
331 Объявляет — static const int XOffset = 50;
332 Объявляет — static const int YOffset = 50;
333 Объявляет — FVector2D GraphPos{ XOffset, YOffset };
334 Объявляет — FVector2D GraphSize{ 200, 200 };
335 Объявляет — float GraphSpacing = 5;
337 Перебор — for (auto& [GraphName, Graph] : Graphs)
339   Вызывает Graph.Draw(Canvas, GraphPos, GraphSize)
340   Обновляет GraphPos.X операцией += с GraphSize.X + GraphSpacing
341   Если ((GraphPos.X + GraphSize.X) > Canvas->GetRenderTarget()->GetSizeXY().X)
343     Обновляет GraphPos.Y операцией += с GraphSize.Y + GraphSpacing
344     Записывает в GraphPos.X значение XOffset
348 Перебор — for (auto& [TileName, Tile] : Tiles)
350   Записывает в Tile.Position.X значение GraphPos.X
351   Записывает в Tile.Position.Y значение GraphPos.Y
352   Записывает в Tile.Size значение GraphSize
353   Вызывает Tile.Draw(Canvas)
354   Обновляет GraphPos.X операцией += с GraphSize.X + GraphSpacing
355   Если ((GraphPos.X + GraphSize.X) > Canvas->GetRenderTarget()->GetSizeXY().X)
357     Обновляет GraphPos.Y операцией += с GraphSize.Y + GraphSpacing
358     Записывает в GraphPos.X значение XOffset
362 Возвращает Y
```

<a id="sym-463713"></a>

## UE::PixelStreaming::FStats::PollPixelStreamingSettings

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 365 · function

```
void UE::PixelStreaming::FStats::PollPixelStreamingSettings()
```

AST · строки 365–380

```
367 Объявляет — double DeltaSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastTimeSettingsPolledCycles);
368 Если (DeltaSeconds > 1)
370   Вызывает StoreApplicationStat(FStatData(FName(TEXT("PixelStreaming.Encoder.MinQP")), Settings::CVarPixelStreamingEncoderMinQP.GetValueOnAnyThread(), 0))
371   Вызывает StoreApplicationStat(FStatData(FName(TEXT("PixelStreaming.Encoder.MaxQP")), Settings::CVarPixelStreamingEncoderMaxQP.GetValueOnAnyThread(), 0))
372   Вызывает StoreApplicationStat(FStatData(FName(TEXT("PixelStreaming.Encoder.KeyframeInterval (frames)")), Settings::CVarPixelStreamingEncoderKeyframeInterval.GetValueOnAnyThread(), 0))
373   Вызывает StoreApplicationStat(FStatData(FName(TEXT("PixelStreaming.WebRTC.Fps")), Settings::CVarPixelStreamingWebRTCFps.GetValueOnAnyThread(), 0))
374   Вызывает StoreApplicationStat(FStatData(FName(TEXT("PixelStreaming.WebRTC.StartBitrate")), Settings::CVarPixelStreamingWebRTCStartBitrate.GetValueOnAnyThread(), 0))
375   Вызывает StoreApplicationStat(FStatData(FName(TEXT("PixelStreaming.WebRTC.MinBitrate")), Settings::CVarPixelStreamingWebRTCMinBitrate.GetValueOnAnyThread(), 0))
376   Вызывает StoreApplicationStat(FStatData(FName(TEXT("PixelStreaming.WebRTC.MaxBitrate")), Settings::CVarPixelStreamingWebRTCMaxBitrate.GetValueOnAnyThread(), 0))
378   Записывает в LastTimeSettingsPolledCycles значение FPlatformTime::Cycles64()
```

<a id="sym-463714"></a>

## UE::PixelStreaming::FStats::Tick

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 382 · function

```
void UE::PixelStreaming::FStats::Tick(float DeltaTime)
```

AST · строки 382–411

```
384 Обновляет RTCStatsPolledDelta операцией += с DeltaTime
394 Если (RTCStatsPolledDelta > 1.0f)
396   Вызывает OnStatsPolled.Broadcast()
397   Записывает в RTCStatsPolledDelta значение 0
400 Вызывает PollPixelStreamingSettings()
402 Если (!GEngine)
404   Завершает вызов без значения
407 Если (!bRegisterEngineStats)
409   Вызывает RegisterEngineHooks()
```

<a id="sym-463715"></a>

## UE::PixelStreaming::FStats::RemoveAllPeerStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 413 · function

```
void UE::PixelStreaming::FStats::RemoveAllPeerStats()
```

AST · строки 413–417

```
415 Объявляет — FScopeLock LockPeers(&PeerStatsCS);
416 Вызывает PeerStats.Empty()
```

<a id="sym-463716"></a>

## UE::PixelStreaming::FStats::ExecStatPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 419 · function

```
void UE::PixelStreaming::FStats::ExecStatPS()
```

AST · строки 419–422

```
420 Пустое тело функции.
```

<a id="sym-463717"></a>

## UE::PixelStreaming::FStats::ExecStatPSGraphs

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 424 · function

```
void UE::PixelStreaming::FStats::ExecStatPSGraphs()
```

AST · строки 424–427

```
425 Пустое тело функции.
```

<a id="sym-463718"></a>

## UE::PixelStreaming::FStats::RegisterEngineHooks

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 429 · function

```
void UE::PixelStreaming::FStats::RegisterEngineHooks()
```

AST · строки 429–475

```
431 Записывает в GAreScreenMessagesEnabled значение true
433 Объявляет — const FName StatName("STAT_PixelStreaming");
434 Объявляет — const FName StatCategory("STATCAT_PixelStreaming");
435 Объявляет — const FText StatDescription(FText::FromString("Pixel Streaming stats for all connected peers."));
436 Объявляет — UEngine::FEngineStatRender RenderStatFunc = UEngine::FEngineStatRender::CreateRaw(this, &FStats::OnRenderStats);
437 Объявляет — UEngine::FEngineStatToggle ToggleStatFunc = UEngine::FEngineStatToggle::CreateRaw(this, &FStats::OnToggleStats);
438 Вызывает GEngine->AddEngineStat(StatName, StatCategory, StatDescription, RenderStatFunc, ToggleStatFunc, false)
441 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("Stat PixelStreaming"), TEXT("Stats for the Pixel Streaming plugin and its peers."), FConsoleCommandDelegate::CreateRaw(this, &FStats::ExecStatPS), ECVF_Default)
447 Объявляет — const FName GraphName("STAT_PixelStreamingGraphs");
448 Объявляет — const FText GraphDescription(FText::FromString("Pixel Streaming graphs showing frame pipeline timings."));
449 Объявляет — UEngine::FEngineStatRender RenderGraphFunc = UEngine::FEngineStatRender::CreateRaw(this, &FStats::OnRenderGraphs);
450 Объявляет — UEngine::FEngineStatToggle ToggleGraphFunc = UEngine::FEngineStatToggle::CreateRaw(this, &FStats::OnToggleGraphs);
451 Вызывает GEngine->AddEngineStat(GraphName, StatCategory, GraphDescription, RenderGraphFunc, ToggleGraphFunc, false)
454 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("Stat PixelStreamingGraphs"), TEXT("Draws stats graphs for the Pixel Streaming plugin."), FConsoleCommandDelegate::CreateRaw(this, &FStats::ExecStatPSGraphs), ECVF_Default)
460 Объявляет — bool StatsEnabled = Settings::CVarPixelStreamingOnScreenStats.GetValueOnAnyThread();
461 Если (StatsEnabled)
463   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
465     Если (WorldContext.WorldType == EWorldType::Game || WorldContext.WorldType == EWorldType::PIE)
467       Объявляет — UWorld* World = WorldContext.World();
468       Объявляет — UGameViewportClient* ViewportClient = World->GetGameViewport();
469       Вызывает GEngine->SetEngineStat(World, ViewportClient, TEXT("PixelStreaming"), StatsEnabled)
474 Записывает в bRegisterEngineStats значение true
```

<a id="sym-463719"></a>

## UE::PixelStreaming::FStatGroup::StoreStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 481 · function

```
bool UE::PixelStreaming::FStatGroup::StoreStat(FStatData & StatToStore)
```

AST · строки 481–553

```
483 Объявляет — bool bUpdated = false;
486 Объявляет — FName& StatName = StatToStore.Alias.IsSet() ? StatToStore.Alias.GetValue() : StatToStore.StatName;
488 Если (!StoredStats.Contains(StatName))
490   Объявляет — FStoredStat NewStat(StatToStore);
493   Если (StatToStore.ShouldDisplayText())
495     Объявляет — FText TextToDisplay = FText::FromString(FString::Printf(TEXT("%s: %.*f"), *StatToStore.StatName.ToString(), StatToStore.NDecimalPlacesToPrint, StatToStore.StatValue));
496     Объявляет — FCanvasTextItem Text = FCanvasTextItem(FVector2D(0, 0), TextToDisplay, FSlateFontInfo(FSlateFontInfo(UEngine::GetSmallFont(), 12)), FLinearColor(0, 1, 0));
497     Вызывает Text.EnableShadow(FLinearColor::Black)
498     Записывает в NewStat.Renderable значение Text
502   Вызывает StoredStats.Add(StatName, NewStat)
505   Вызывает StoredStats.KeySort([](const FName& A, const FName& B) { return A.FastLess(B); })
509   Возвращает true
511 Иначе
515   Объявляет — FStoredStat* StoredStat = StoredStats.Find(StatName);
516   Если (!StoredStat)
518     Возвращает false
521   Если (StoredStat->Stat.bSmooth && StoredStat->Stat.StatValue != 0)
523     Объявляет — const int MaxSamples = 60;
524     Записывает в StoredStat->Stat.NumSamples значение FGenericPlatformMath::Min(MaxSamples, StoredStat->Stat.NumSamples + 1)
525     Если (StoredStat->Stat.NumSamples < MaxSamples)
527       Записывает в StoredStat->Stat.LastEMA значение CalcMA(StoredStat->Stat.LastEMA, StoredStat->Stat.NumSamples - 1, StatToStore.StatValue)
529     Иначе
531       Записывает в StoredStat->Stat.LastEMA значение CalcEMA(StoredStat->Stat.LastEMA, StoredStat->Stat.NumSamples - 1, StatToStore.StatValue)
533     Записывает в StoredStat->Stat.StatValue значение StoredStat->Stat.LastEMA
534     Записывает в bUpdated значение true
536   Иначе
538     Записывает в bUpdated значение StoredStat->Stat.StatValue != StatToStore.StatValue
539     Записывает в StoredStat->Stat.StatValue значение StatToStore.StatValue
542   Если (!bUpdated)
544     Возвращает false
546   Иначе
546     Если (StoredStat->Stat.ShouldDisplayText() && StoredStat->Renderable.IsSet())
548       Объявляет — FText TextToDisplay = FText::FromString(FString::Printf(TEXT("%s: %.*f"), *StatToStore.StatName.ToString(), StatToStore.NDecimalPlacesToPrint, StoredStat->Stat.StatValue));
549       Записывает в StoredStat->Renderable.GetValue().Text значение TextToDisplay
551   Возвращает bUpdated
```

<a id="sym-463720"></a>

## UE::PixelStreaming::FStatGroup::StoreStat::__anonace43a050202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 505 · function

```
UE::PixelStreaming::FStatGroup::StoreStat::__anonace43a050202(const FName& A, const FName& B)
```

Лямбда AST · строки 505–507

```
505 Захват лямбды — []
506 Возвращает A.FastLess(B)
```

<a id="sym-463721"></a>

## UE::PixelStreaming::FPeerStats::StoreStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 560 · function

```
bool UE::PixelStreaming::FPeerStats::StoreStat(FName StatCategory,FStatData & StatToStore)
```

AST · строки 560–567

```
562 Если (!StatGroups.Contains(StatCategory))
564   Вызывает StatGroups.Add(StatCategory, FStatGroup(StatCategory))
566 Возвращает StatGroups[StatCategory].StoreStat(StatToStore)
```

<a id="sym-463722"></a>

## UE::PixelStreaming::UE::PixelStreaming::FPeerStats::GetStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 569 · function

```
bool UE::PixelStreaming::UE::PixelStreaming::FPeerStats::GetStat(FName StatCategory,FName StatToQuery,double & OutValue) const
```

Границы Ctags · строки 569–583

```
571 Объявляет — const FStatGroup* Group = GetStatGroups().Find(StatCategory);
572 Если (!Group)
574   Возвращает false
576 Объявляет — const FStoredStat* StoredStat = Group->GetStoredStats().Find(StatToQuery);
577 Если (!StoredStat)
579   Возвращает false
581 Записывает в OutValue значение StoredStat->Stat.StatValue
582 Возвращает true
```

<a id="sym-463723"></a>

## UE::PixelStreaming::FStats::GraphValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 585 · function

```
void UE::PixelStreaming::FStats::GraphValue(FName InName,float Value,int InSamples,float InMinRange,float InMaxRange,float InRefValue)
```

AST · строки 585–597

```
587 Если (IsInGameThread())
589   Вызывает GraphValue_GameThread(InName, Value, InSamples, InMinRange, InMaxRange, InRefValue)
591 Иначе
593   Вызывает AsyncTask(ENamedThreads::Type::GameThread, [this, InName, Value, InSamples, InMinRange, InMaxRange, InRefValue]() { GraphValue_GameThread(InName, Value, InSamples, InMinRange, InMaxRange, InRefValue); })
```

<a id="sym-463724"></a>

## UE::PixelStreaming::FStats::GraphValue::__anonace43a050302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 593 · function

```
UE::PixelStreaming::FStats::GraphValue::__anonace43a050302()
```

Лямбда AST · строки 593–595

```
593 Захват лямбды — [this, InName, Value, InSamples, InMinRange, InMaxRange, InRefValue]
594 Вызывает GraphValue_GameThread(InName, Value, InSamples, InMinRange, InMaxRange, InRefValue)
```

<a id="sym-463725"></a>

## UE::PixelStreaming::FStats::GraphValue_GameThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 599 · function

```
void UE::PixelStreaming::FStats::GraphValue_GameThread(FName InName,float Value,int InSamples,float InMinRange,float InMaxRange,float InRefValue)
```

AST · строки 599–612

```
601 Вызывает checkf(IsInGameThread(), TEXT("FStats::GraphValue_GameThread must be called from the gamethread."))
603 Если (!Graphs.Contains(InName))
605   Объявляет — auto& Graph = Graphs.Add(InName, FDebugGraph(InName, InSamples, InMinRange, InMaxRange, InRefValue));
606   Вызывает Graph.AddValue(Value)
608 Иначе
610   Вызывает Graphs[InName].AddValue(Value)
```

<a id="sym-463726"></a>

## UE::PixelStreaming::FStats::AddTimeStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 614 · function

```
double UE::PixelStreaming::FStats::AddTimeStat(uint64 Millis,const FString & Label)
```

AST · строки 614–620

```
616 Объявляет — const double DeltaMs = Millis;
617 Объявляет — const FStatData TimeData{ FName(*Label), DeltaMs, 2, true };
618 Вызывает StoreApplicationStat(TimeData)
619 Возвращает DeltaMs
```

<a id="sym-463727"></a>

## UE::PixelStreaming::FStats::AddTimeDeltaStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 622 · function

```
double UE::PixelStreaming::FStats::AddTimeDeltaStat(uint64 Millis1,uint64 Millis2,const FString & Label)
```

AST · строки 622–630

```
624 Объявляет — const uint64 MaxMillis = FGenericPlatformMath::Max(Millis1, Millis2);
625 Объявляет — const uint64 MinMillis = FGenericPlatformMath::Min(Millis1, Millis2);
626 Объявляет — const double DeltaMs = (MaxMillis - MinMillis) * ((Millis1 > Millis2) ? 1.0 : -1.0);
627 Объявляет — const FStatData TimeData{ FName(*Label), DeltaMs, 2, true };
628 Вызывает StoreApplicationStat(TimeData)
629 Возвращает DeltaMs
```

<a id="sym-463728"></a>

## UE::PixelStreaming::FStats::AddFrameTimingStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 632 · function

```
void UE::PixelStreaming::FStats::AddFrameTimingStats(const FPixelCaptureFrameMetadata & FrameMetadata)
```

AST · строки 632–652

```
634 Объявляет — const double TimeCapture = AddTimeStat(FPlatformTime::ToMilliseconds64(FrameMetadata.CaptureEndCyles - FrameMetadata.CaptureStartCyles), FString::Printf(TEXT("%s Layer %d Frame Capture Time"), *FrameMetadata.ProcessName, FrameMetadata.Layer));
635 Объявляет — const double TimeCPU = AddTimeStat(FPlatformTime::ToMilliseconds64(FrameMetadata.CaptureProcessCPUEndCycles - FrameMetadata.CaptureProcessCPUStartCycles), FString::Printf(TEXT("%s Layer %d Frame Capture CPU Time"), *FrameMetadata.ProcessName, FrameMetadata.Layer));
636 Объявляет — const double TimeGPUDelay = AddTimeStat(FPlatformTime::ToMilliseconds64(FrameMetadata.CaptureProcessGPUEnqueueEndCycles - FrameMetadata.CaptureProcessGPUEnqueueStartCycles), FString::Printf(TEXT("%s Layer %d Frame Capture GPU Delay Time"), *FrameMetadata.ProcessName, FrameMetadata.Layer));
637 Объявляет — const double TimeGPU = AddTimeStat(FPlatformTime::ToMilliseconds64(FrameMetadata.CaptureProcessGPUEndCycles - FrameMetadata.CaptureProcessGPUStartCycles), FString::Printf(TEXT("%s Layer %d Frame Capture GPU Time"), *FrameMetadata.ProcessName, FrameMetadata.Layer));
638 Объявляет — const double TimeEncode = AddTimeDeltaStat(FrameMetadata.LastEncodeEndTime, FrameMetadata.LastEncodeStartTime, FString::Printf(TEXT("%s Layer %d Frame Encode Time"), *FrameMetadata.ProcessName, FrameMetadata.Layer));
639 Объявляет — const double TimePacketize = AddTimeDeltaStat(FrameMetadata.LastPacketizationEndTime, FrameMetadata.LastPacketizationStartTime, FString::Printf(TEXT("%s Layer %d Frame Packetization Time"), *FrameMetadata.ProcessName, FrameMetadata.Layer));
641 Объявляет — const FStatData UseData{ FName(*FString::Printf(TEXT("%s Layer %d Frame Uses"), *FrameMetadata.ProcessName, FrameMetadata.Layer)), static_cast<double>(FrameMetadata.UseCount), 0, false };
642 Вызывает StoreApplicationStat(UseData)
644 Объявляет — const int Samples = 100;
645 Вызывает GraphValue(*FString::Printf(TEXT("%d Capture Time"), FrameMetadata.Layer), StaticCast<float>(TimeCapture), Samples, 0.0f, 30.0f)
646 Вызывает GraphValue(*FString::Printf(TEXT("%d CPU Time"), FrameMetadata.Layer), StaticCast<float>(TimeCPU), Samples, 0.0f, 30.0f)
647 Вызывает GraphValue(*FString::Printf(TEXT("%d GPU Delay Time"), FrameMetadata.Layer), StaticCast<float>(TimeGPUDelay), Samples, 0.0f, 30.0f)
648 Вызывает GraphValue(*FString::Printf(TEXT("%d GPU Time"), FrameMetadata.Layer), StaticCast<float>(TimeGPU), Samples, 0.0f, 30.0f)
649 Вызывает GraphValue(*FString::Printf(TEXT("%d Encode Time"), FrameMetadata.Layer), StaticCast<float>(TimeEncode), Samples, 0.0f, 10.0f)
650 Вызывает GraphValue(*FString::Printf(TEXT("%d Packetization Time"), FrameMetadata.Layer), StaticCast<float>(TimePacketize), Samples, 0.0f, 10.0f)
651 Вызывает GraphValue(*FString::Printf(TEXT("%d Frame Uses"), FrameMetadata.Layer), StaticCast<float>(FrameMetadata.UseCount), Samples, 0.0f, 10.0f)
```

<a id="sym-463729"></a>

## UE::PixelStreaming::FStats::AddCanvasTile

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 654 · function

```
void UE::PixelStreaming::FStats::AddCanvasTile(FName Name,const FCanvasTileItem & Tile)
```

AST · строки 654–666

```
656 Если (IsInGameThread())
658   Вызывает AddCanvasTile_GameThread(Name, Tile)
660 Иначе
662   Вызывает AsyncTask(ENamedThreads::GameThread, [this, Name, Tile]() { AddCanvasTile_GameThread(Name, Tile); })
```

<a id="sym-463730"></a>

## UE::PixelStreaming::FStats::AddCanvasTile::__anonace43a050402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 662 · function

```
UE::PixelStreaming::FStats::AddCanvasTile::__anonace43a050402()
```

Лямбда AST · строки 662–664

```
662 Захват лямбды — [this, Name, Tile]
663 Вызывает AddCanvasTile_GameThread(Name, Tile)
```

<a id="sym-463731"></a>

## UE::PixelStreaming::FStats::AddCanvasTile_GameThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.cpp, строка 668 · function

```
void UE::PixelStreaming::FStats::AddCanvasTile_GameThread(FName Name,const FCanvasTileItem & Tile)
```

AST · строки 668–672

```
670 Вызывает checkf(IsInGameThread(), TEXT("FStats::AddCanvasTile_GameThread must be called from the gamethread."))
671 Вызывает Tiles.FindOrAdd(Name, Tile)
```

<a id="sym-463732"></a>

## UE::PixelStreaming::IStatsSource::~IStatsSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 21 · prototype

```
UE::PixelStreaming::IStatsSource::~IStatsSource()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463733"></a>

## UE::PixelStreaming::IStatsSource::PollWebRTCStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 22 · prototype

```
void UE::PixelStreaming::IStatsSource::PollWebRTCStats() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-463734"></a>

## UE::PixelStreaming::FStatData::FStatData

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 35 · function

```
UE::PixelStreaming::FStatData::FStatData(FName InStatName,double InStatValue,int InNDecimalPlacesToPrint,bool bInSmooth=false)
```

AST · строки 35–41

```
36 Инициализирует — : StatName(InStatName) , StatValue(InStatValue) , NDecimalPlacesToPrint(InNDecimalPlacesToPrint) , bSmooth(bInSmooth)
40 Пустое тело функции.
```

<a id="sym-463735"></a>

## UE::PixelStreaming::FStatData::operator ==

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 43 · function

```
bool UE::PixelStreaming::FStatData::operator ==(const FStatData & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Equals(Other)
```

<a id="sym-463736"></a>

## UE::PixelStreaming::FStatData::Equals

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 48 · function

```
bool UE::PixelStreaming::FStatData::Equals(const FStatData & Other) const
```

Результат определяет оператор == для левого операнда StatName и правого операнда Other.StatName.

AST · строки 48–51

```
50 Возвращает StatName == Other.StatName
```

<a id="sym-463737"></a>

## UE::PixelStreaming::FStatData::IsHidden

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 53 · function

```
bool UE::PixelStreaming::FStatData::IsHidden()
```

Результат определяет оператор == для левого операнда DisplayFlags и правого операнда EDisplayFlags::HIDDEN.

AST · строки 53–53

```
53 Возвращает DisplayFlags == EDisplayFlags::HIDDEN
```

<a id="sym-463738"></a>

## UE::PixelStreaming::FStatData::ShouldGraph

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 54 · function

```
bool UE::PixelStreaming::FStatData::ShouldGraph()
```

AST · строки 54–54

```
54 Возвращает DisplayFlags & EDisplayFlags::GRAPH
```

<a id="sym-463739"></a>

## UE::PixelStreaming::FStatData::ShouldDisplayText

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 55 · function

```
bool UE::PixelStreaming::FStatData::ShouldDisplayText()
```

AST · строки 55–55

```
55 Возвращает DisplayFlags & EDisplayFlags::TEXT
```

<a id="sym-463740"></a>

## UE::PixelStreaming::GetTypeHash

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 67 · function

```
uint32 UE::PixelStreaming::GetTypeHash(const FStatData & Obj)
```

Возвращает результат GetTypeHash с аргументами Obj.StatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–71

```
70 Возвращает GetTypeHash(Obj.StatName)
```

<a id="sym-463741"></a>

## UE::PixelStreaming::FStoredStat::FStoredStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 80 · function

```
UE::PixelStreaming::FStoredStat::FStoredStat(FStatData & InStat)
```

AST · строки 80–80

```
80 Инициализирует — : Stat(InStat)
80 Пустое тело функции.
```

<a id="sym-463742"></a>

## UE::PixelStreaming::FStatGroup::FStatGroup

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 87 · function

```
UE::PixelStreaming::FStatGroup::FStatGroup(FName CategoryName)
```

AST · строки 87–92

```
88 Инициализирует — : GroupName(CategoryName) , CategoryCanvasItem(FVector2D(0, 0), FText::FromString(FString::Printf(TEXT("---%s---"), *CategoryName.ToString())), FSlateFontInfo(FSlateFontInfo(UEngine::GetSmallFont(), 15)), FLinearColor(0, 0.9f, 0.1f))
91 Вызывает CategoryCanvasItem.EnableShadow(FLinearColor::Black)
```

<a id="sym-463743"></a>

## UE::PixelStreaming::FStatGroup::~FStatGroup

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 94 · prototype

```
UE::PixelStreaming::FStatGroup::~FStatGroup()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-463744"></a>

## UE::PixelStreaming::FStatGroup::StoreStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 95 · prototype

```
bool UE::PixelStreaming::FStatGroup::StoreStat(FStatData & StatToStore)
```

[Разбор связанной реализации](symbols-0464.md#sym-463719)

<a id="sym-463745"></a>

## UE::PixelStreaming::FStatGroup::GetStoredStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 96 · function

```
const TMap<FName,FStoredStat> & UE::PixelStreaming::FStatGroup::GetStoredStats() const
```

Границы Ctags · строки 96–96

```
96 Возвращает StoredStats
```

<a id="sym-463746"></a>

## UE::PixelStreaming::FPeerStats::FPeerStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 109 · function

```
UE::PixelStreaming::FPeerStats::FPeerStats(FPixelStreamingPlayerId InAssociatedPlayer)
```

AST · строки 109–114

```
110 Инициализирует — : AssociatedPlayer(InAssociatedPlayer) , PlayerIdCanvasItem(FVector2D(0, 0), FText::FromString(FString::Printf(TEXT("[Peer Stats(%s)]"), *AssociatedPlayer)), FSlateFontInfo(FSlateFontInfo(UEngine::GetSmallFont(), 15)), FLinearColor(0, 1, 0))
113 Вызывает PlayerIdCanvasItem.EnableShadow(FLinearColor::Black)
```

<a id="sym-463747"></a>

## UE::PixelStreaming::FPeerStats::StoreStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 116 · prototype

```
bool UE::PixelStreaming::FPeerStats::StoreStat(FName StatCategory,FStatData & StatToStore)
```

[Разбор связанной реализации](symbols-0464.md#sym-463721)

<a id="sym-463748"></a>

## UE::PixelStreaming::FPeerStats::GetStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 117 · prototype

```
bool UE::PixelStreaming::FPeerStats::GetStat(FName StatCategory,FName StatToQuery,double & OutValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-463749"></a>

## UE::PixelStreaming::FPeerStats::GetStatGroups

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 118 · function

```
const TMap<FName,FStatGroup> & UE::PixelStreaming::FPeerStats::GetStatGroups() const
```

Границы Ctags · строки 118–118

```
118 Возвращает StatGroups
```

<a id="sym-463750"></a>

## UE::PixelStreaming::FStats::IsTickableInEditor

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 136 · function

```
bool UE::PixelStreaming::FStats::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–136

```
136 Возвращает true
```

<a id="sym-463751"></a>

## UE::PixelStreaming::FStats::Get

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 140 · prototype

```
FStats * UE::PixelStreaming::FStats::Get()
```

[Разбор связанной реализации](symbols-0464.md#sym-463698)

<a id="sym-463752"></a>

## UE::PixelStreaming::FStats::FStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 142 · prototype

```
UE::PixelStreaming::FStats::FStats(const FStats &)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-463753"></a>

## UE::PixelStreaming::FStats::QueryPeerStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 143 · prototype

```
bool UE::PixelStreaming::FStats::QueryPeerStat(FPixelStreamingPlayerId PlayerId,FName StatCategory,FName StatToQuery,double & OutValue) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463701)

<a id="sym-463754"></a>

## UE::PixelStreaming::FStats::RemovePeerStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 144 · prototype

```
void UE::PixelStreaming::FStats::RemovePeerStats(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463702)

<a id="sym-463755"></a>

## UE::PixelStreaming::FStats::RemoveAllPeerStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 145 · prototype

```
void UE::PixelStreaming::FStats::RemoveAllPeerStats()
```

[Разбор связанной реализации](symbols-0464.md#sym-463715)

<a id="sym-463756"></a>

## UE::PixelStreaming::FStats::StorePeerStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 146 · prototype

```
void UE::PixelStreaming::FStats::StorePeerStat(FPixelStreamingPlayerId PlayerId,FName StatCategory,FStatData Stat)
```

[Разбор связанной реализации](symbols-0464.md#sym-463700)

<a id="sym-463757"></a>

## UE::PixelStreaming::FStats::StoreApplicationStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 147 · prototype

```
void UE::PixelStreaming::FStats::StoreApplicationStat(FStatData PeerStat)
```

[Разбор связанной реализации](symbols-0464.md#sym-463705)

<a id="sym-463758"></a>

## UE::PixelStreaming::FStats::Tick

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 148 · prototype

```
void UE::PixelStreaming::FStats::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0464.md#sym-463714)

<a id="sym-463759"></a>

## UE::PixelStreaming::FStats::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 150 · prototype

```
UE::PixelStreaming::FStats::DECLARE_MULTICAST_DELEGATE(FOnStatsPolled)
```

Явное объявление · строки 150–150

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStatsPolled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-463760"></a>

## UE::PixelStreaming::FStats::ExecStatPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 153 · prototype

```
void UE::PixelStreaming::FStats::ExecStatPS()
```

[Разбор связанной реализации](symbols-0464.md#sym-463716)

<a id="sym-463761"></a>

## UE::PixelStreaming::FStats::OnToggleStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 154 · prototype

```
bool UE::PixelStreaming::FStats::OnToggleStats(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0464.md#sym-463710)

<a id="sym-463762"></a>

## UE::PixelStreaming::FStats::OnRenderStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 155 · prototype

```
int32 UE::PixelStreaming::FStats::OnRenderStats(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-0464.md#sym-463709)

<a id="sym-463763"></a>

## UE::PixelStreaming::FStats::ExecStatPSGraphs

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 157 · prototype

```
void UE::PixelStreaming::FStats::ExecStatPSGraphs()
```

[Разбор связанной реализации](symbols-0464.md#sym-463717)

<a id="sym-463764"></a>

## UE::PixelStreaming::FStats::OnToggleGraphs

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 158 · prototype

```
bool UE::PixelStreaming::FStats::OnToggleGraphs(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0464.md#sym-463711)

<a id="sym-463765"></a>

## UE::PixelStreaming::FStats::OnRenderGraphs

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 159 · prototype

```
int32 UE::PixelStreaming::FStats::OnRenderGraphs(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-0464.md#sym-463712)

<a id="sym-463766"></a>

## UE::PixelStreaming::FStats::GetStatId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 161 · function

```
TStatId UE::PixelStreaming::FStats::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами PixelStreamingStats, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 161–161

```
161 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(PixelStreamingStats, STATGROUP_Tickables)
```

<a id="sym-463767"></a>

## UE::PixelStreaming::FStats::AddTimeStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 163 · prototype

```
double UE::PixelStreaming::FStats::AddTimeStat(uint64 Millis,const FString & Label)
```

[Разбор связанной реализации](symbols-0464.md#sym-463726)

<a id="sym-463768"></a>

## UE::PixelStreaming::FStats::AddTimeDeltaStat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 164 · prototype

```
double UE::PixelStreaming::FStats::AddTimeDeltaStat(uint64 Millis1,uint64 Millis2,const FString & Label)
```

[Разбор связанной реализации](symbols-0464.md#sym-463727)

<a id="sym-463769"></a>

## UE::PixelStreaming::FStats::AddFrameTimingStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 165 · prototype

```
void UE::PixelStreaming::FStats::AddFrameTimingStats(const FPixelCaptureFrameMetadata & FrameMetadata)
```

[Разбор связанной реализации](symbols-0464.md#sym-463728)

<a id="sym-463770"></a>

## UE::PixelStreaming::FStats::AddCanvasTile

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 166 · prototype

```
void UE::PixelStreaming::FStats::AddCanvasTile(FName Name,const FCanvasTileItem & Tile)
```

[Разбор связанной реализации](symbols-0464.md#sym-463729)

<a id="sym-463771"></a>

## UE::PixelStreaming::FStats::GraphValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 170 · prototype

```
void UE::PixelStreaming::FStats::GraphValue(FName InName,float Value,int InSamples,float InMinRange,float InMaxRange,float InRefValue=0.0f)
```

[Разбор связанной реализации](symbols-0464.md#sym-463723)

<a id="sym-463772"></a>

## UE::PixelStreaming::FStats::FStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 174 · prototype

```
UE::PixelStreaming::FStats::FStats()
```

[Разбор связанной реализации](symbols-0464.md#sym-463699)

<a id="sym-463773"></a>

## UE::PixelStreaming::FStats::RegisterEngineHooks

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 175 · prototype

```
void UE::PixelStreaming::FStats::RegisterEngineHooks()
```

[Разбор связанной реализации](symbols-0464.md#sym-463718)

<a id="sym-463774"></a>

## UE::PixelStreaming::FStats::PollPixelStreamingSettings

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 176 · prototype

```
void UE::PixelStreaming::FStats::PollPixelStreamingSettings()
```

[Разбор связанной реализации](symbols-0464.md#sym-463713)

<a id="sym-463775"></a>

## UE::PixelStreaming::FStats::FireStatChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 177 · prototype

```
void UE::PixelStreaming::FStats::FireStatChanged(FPixelStreamingPlayerId PlayerId,FName StatName,float StatValue)
```

[Разбор связанной реализации](symbols-0464.md#sym-463706)

<a id="sym-463776"></a>

## UE::PixelStreaming::FStats::UpdateConsoleAutoComplete

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 178 · prototype

```
void UE::PixelStreaming::FStats::UpdateConsoleAutoComplete(TArray<FAutoCompleteCommand> & AutoCompleteList)
```

[Разбор связанной реализации](symbols-0464.md#sym-463708)

<a id="sym-463777"></a>

## UE::PixelStreaming::FStats::GraphValue_GameThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 179 · prototype

```
void UE::PixelStreaming::FStats::GraphValue_GameThread(FName InName,float Value,int InSamples,float InMinRange,float InMaxRange,float InRefValue)
```

[Разбор связанной реализации](symbols-0464.md#sym-463725)

<a id="sym-463778"></a>

## UE::PixelStreaming::FStats::AddCanvasTile_GameThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Stats.h, строка 180 · prototype

```
void UE::PixelStreaming::FStats::AddCanvasTile_GameThread(FName Name,const FCanvasTileItem & Tile)
```

[Разбор связанной реализации](symbols-0464.md#sym-463731)

<a id="sym-463779"></a>

## UE::PixelStreaming::FStreamer::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 37 · function

```
TSharedPtr<FStreamer> UE::PixelStreaming::FStreamer::Create(const FString & StreamerId)
```

AST · строки 37–43

```
39 Объявляет — TSharedPtr<FStreamer> Streamer = TSharedPtr<FStreamer>(new FStreamer(StreamerId));
40 Вызывает IPixelStreamingInputModule::Get().OnProtocolUpdated.AddSP(Streamer.ToSharedRef(), &FStreamer::OnProtocolUpdated)
42 Возвращает Streamer
```

<a id="sym-463780"></a>

## UE::PixelStreaming::FStreamer::FStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 45 · function

```
UE::PixelStreaming::FStreamer::FStreamer(const FString & InStreamerId)
```

AST · строки 45–61

```
46 Инициализирует — : StreamerId(InStreamerId) , InputHandler(IPixelStreamingInputModule::Get().CreateInputHandler()) , Players(new TThreadSafeMap<FPixelStreamingPlayerId, FPlayerContext>()) , Module(IPixelStreamingModule::Get()) , FreezeFrame(FFreezeFrame::Create(Players))
52 Записывает в VideoSourceGroup значение FVideoSourceGroup::Create()
53 Записывает в Observer значение MakeShared<FPixelStreamingSignallingConnectionObserver>(*this)
55 Записывает в SignallingServerConnection значение MakeShared<FPixelStreamingSignallingConnection>(Observer, InStreamerId)
56 Вызывает SignallingServerConnection->SetAutoReconnect(true)
58 Вызывает InputHandler->SetElevatedCheck([this](FString PlayerId) { return QualityControllingId == INVALID_PLAYER_ID || PlayerId == QualityControllingId; })
```

<a id="sym-463781"></a>

## UE::PixelStreaming::FStreamer::FStreamer::__anon1d3dbcf90102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 58 · function

```
UE::PixelStreaming::FStreamer::FStreamer::__anon1d3dbcf90102(FString PlayerId)
```

Лямбда AST · строки 58–60

```
58 Захват лямбды — [this]
59 Возвращает QualityControllingId == INVALID_PLAYER_ID || PlayerId == QualityControllingId
```

<a id="sym-463782"></a>

## UE::PixelStreaming::FStreamer::~FStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 63 · function

```
UE::PixelStreaming::FStreamer::~FStreamer()
```

Передаёт управление StopStreaming без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает StopStreaming()
```

<a id="sym-463783"></a>

## UE::PixelStreaming::FStreamer::OnProtocolUpdated

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 68 · function

```
void UE::PixelStreaming::FStreamer::OnProtocolUpdated()
```

AST · строки 68–76

```
70 Вызывает Players->Apply([this](FPixelStreamingPlayerId DataPlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.DataChannel) { SendProtocol(DataPlayerId); } })
```

<a id="sym-463784"></a>

## UE::PixelStreaming::FStreamer::OnProtocolUpdated::__anon1d3dbcf90202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 70 · function

```
UE::PixelStreaming::FStreamer::OnProtocolUpdated::__anon1d3dbcf90202(FPixelStreamingPlayerId DataPlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 70–75

```
70 Захват лямбды — [this]
71 Если (PlayerContext.DataChannel)
73   Вызывает SendProtocol(DataPlayerId)
```

<a id="sym-463785"></a>

## UE::PixelStreaming::FStreamer::SetStreamFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 78 · function

```
void UE::PixelStreaming::FStreamer::SetStreamFPS(int32 InFramesPerSecond)
```

Передаёт управление VideoSourceGroup->SetFPS с аргументами InFramesPerSecond. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает VideoSourceGroup->SetFPS(InFramesPerSecond)
```

<a id="sym-463786"></a>

## UE::PixelStreaming::FStreamer::GetStreamFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 83 · function

```
int32 UE::PixelStreaming::FStreamer::GetStreamFPS()
```

Возвращает результат VideoSourceGroup->GetFPS без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает VideoSourceGroup->GetFPS()
```

<a id="sym-463787"></a>

## UE::PixelStreaming::FStreamer::SetCoupleFramerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 88 · function

```
void UE::PixelStreaming::FStreamer::SetCoupleFramerate(bool bCouple)
```

Передаёт управление VideoSourceGroup->SetCoupleFramerate с аргументами bCouple. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает VideoSourceGroup->SetCoupleFramerate(bCouple)
```

<a id="sym-463788"></a>

## UE::PixelStreaming::FStreamer::SetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 93 · function

```
void UE::PixelStreaming::FStreamer::SetVideoInput(TSharedPtr<FPixelStreamingVideoInput> Input)
```

AST · строки 93–106

```
95 Вызывает VideoSourceGroup->SetVideoInput(Input)
96 Вызывает FreezeFrame->SetVideoInput(Input)
100 Вызывает Players->Apply([this](FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.PeerConnection) { PlayerContext.PeerConnection->SetVideoSource(VideoSourceGroup->CreateVideoSource(PlayerContext.Config.IsSFU, [this, PlayerId]() { return ShouldPeerGenerateFrames(PlayerId); })); } })
```

<a id="sym-463789"></a>

## UE::PixelStreaming::FStreamer::SetVideoInput::__anon1d3dbcf90302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 100 · function

```
UE::PixelStreaming::FStreamer::SetVideoInput::__anon1d3dbcf90302(FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 100–105

```
100 Захват лямбды — [this]
101 Если (PlayerContext.PeerConnection)
103   Вызывает PlayerContext.PeerConnection->SetVideoSource(VideoSourceGroup->CreateVideoSource(PlayerContext.Config.IsSFU, [this, PlayerId]() { return ShouldPeerGenerateFrames(PlayerId); }))
```

<a id="sym-463790"></a>

## UE::PixelStreaming::FStreamer::SetVideoInput::__anon1d3dbcf90302::__anon1d3dbcf90402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 103 · function

```
UE::PixelStreaming::FStreamer::SetVideoInput::__anon1d3dbcf90302::__anon1d3dbcf90402()
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [this, PlayerId]
103 Возвращает ShouldPeerGenerateFrames(PlayerId)
```

<a id="sym-463791"></a>

## UE::PixelStreaming::FStreamer::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 108 · function

```
TWeakPtr<FPixelStreamingVideoInput> UE::PixelStreaming::FStreamer::GetVideoInput()
```

Возвращает результат VideoSourceGroup->GetVideoInput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает VideoSourceGroup->GetVideoInput()
```

<a id="sym-463792"></a>

## UE::PixelStreaming::FStreamer::SetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 113 · function

```
void UE::PixelStreaming::FStreamer::SetTargetViewport(TWeakPtr<SViewport> InTargetViewport)
```

Передаёт управление InputHandler->SetTargetViewport с аргументами InTargetViewport. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает InputHandler->SetTargetViewport(InTargetViewport)
```

<a id="sym-463793"></a>

## UE::PixelStreaming::FStreamer::GetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 118 · function

```
TWeakPtr<SViewport> UE::PixelStreaming::FStreamer::GetTargetViewport()
```

AST · строки 118–121

```
120 Возвращает InputHandler ? InputHandler->GetTargetViewport() : nullptr
```

<a id="sym-463794"></a>

## UE::PixelStreaming::FStreamer::SetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 123 · function

```
void UE::PixelStreaming::FStreamer::SetTargetWindow(TWeakPtr<SWindow> InTargetWindow)
```

Передаёт управление InputHandler->SetTargetWindow с аргументами InTargetWindow. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает InputHandler->SetTargetWindow(InTargetWindow)
```

<a id="sym-463795"></a>

## UE::PixelStreaming::FStreamer::GetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 128 · function

```
TWeakPtr<SWindow> UE::PixelStreaming::FStreamer::GetTargetWindow()
```

Возвращает результат InputHandler->GetTargetWindow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает InputHandler->GetTargetWindow()
```

<a id="sym-463796"></a>

## UE::PixelStreaming::FStreamer::SetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 133 · function

```
void UE::PixelStreaming::FStreamer::SetTargetScreenRect(TWeakPtr<FIntRect> InTargetScreenRect)
```

Передаёт управление InputHandler->SetTargetScreenRect с аргументами InTargetScreenRect. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает InputHandler->SetTargetScreenRect(InTargetScreenRect)
```

<a id="sym-463797"></a>

## UE::PixelStreaming::FStreamer::GetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 138 · function

```
TWeakPtr<FIntRect> UE::PixelStreaming::FStreamer::GetTargetScreenRect()
```

Возвращает результат InputHandler->GetTargetScreenRect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает InputHandler->GetTargetScreenRect()
```

<a id="sym-463798"></a>

## UE::PixelStreaming::FStreamer::GetSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 143 · function

```
TWeakPtr<IPixelStreamingSignallingConnection> UE::PixelStreaming::FStreamer::GetSignallingConnection()
```

AST · строки 143–146

```
145 Возвращает SignallingServerConnection
```

<a id="sym-463799"></a>

## UE::PixelStreaming::FStreamer::SetSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 148 · function

```
void UE::PixelStreaming::FStreamer::SetSignallingConnection(TSharedPtr<IPixelStreamingSignallingConnection> InSignallingConnection)
```

Выполняет присваивание SignallingServerConnection из InSignallingConnection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в SignallingServerConnection значение InSignallingConnection
```

<a id="sym-463800"></a>

## UE::PixelStreaming::FStreamer::GetSignallingConnectionObserver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 153 · function

```
TWeakPtr<IPixelStreamingSignallingConnectionObserver> UE::PixelStreaming::FStreamer::GetSignallingConnectionObserver()
```

AST · строки 153–156

```
155 Возвращает Observer
```

<a id="sym-463801"></a>

## UE::PixelStreaming::FStreamer::SetSignallingServerURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 158 · function

```
void UE::PixelStreaming::FStreamer::SetSignallingServerURL(const FString & InSignallingServerURL)
```

Выполняет присваивание CurrentSignallingServerURL из InSignallingServerURL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–161

```
160 Записывает в CurrentSignallingServerURL значение InSignallingServerURL
```

<a id="sym-463802"></a>

## UE::PixelStreaming::FStreamer::GetSignallingServerURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 163 · function

```
FString UE::PixelStreaming::FStreamer::GetSignallingServerURL()
```

AST · строки 163–166

```
165 Возвращает CurrentSignallingServerURL
```

<a id="sym-463803"></a>

## UE::PixelStreaming::FStreamer::IsSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 168 · function

```
bool UE::PixelStreaming::FStreamer::IsSignallingConnected()
```

AST · строки 168–171

```
170 Возвращает SignallingServerConnection && SignallingServerConnection->IsConnected()
```

<a id="sym-463804"></a>

## UE::PixelStreaming::FStreamer::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 173 · function

```
void UE::PixelStreaming::FStreamer::StartStreaming()
```

AST · строки 173–195

```
175 Если (CurrentSignallingServerURL.IsEmpty())
177   Вызывает UE_LOGF(LogPixelStreaming, Log, "Attempted to start streamer (%ls) but no signalling server URL has been set. Use Streamer->SetSignallingServerURL(URL) or -PixelStreamingURL=", *StreamerId)
178   Завершает вызов без значения
181 Вызывает StopStreaming()
183 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
185   Записывает в ConsumeStatsHandle значение Delegates->OnStatChangedNative.AddSP(AsShared(), &FStreamer::ConsumeStats)
186   Записывает в AllConnectionsClosedHandle значение Delegates->OnAllConnectionsClosedNative.AddSP(AsShared(), &FStreamer::TriggerMouseLeave)
190 Вызывает StreamingPreConnectionEvent.Broadcast(this)
192 Вызывает VideoSourceGroup->Start()
193 Вызывает SignallingServerConnection->TryConnect(CurrentSignallingServerURL)
194 Записывает в bStreamingStarted значение true
```

<a id="sym-463805"></a>

## UE::PixelStreaming::FStreamer::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 197 · function

```
void UE::PixelStreaming::FStreamer::StopStreaming()
```

AST · строки 197–219

```
199 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
201   Вызывает Delegates->OnStatChangedNative.Remove(ConsumeStatsHandle)
202   Вызывает Delegates->OnAllConnectionsClosedNative.Remove(AllConnectionsClosedHandle)
205 Если (SignallingServerConnection)
207   Вызывает SignallingServerConnection->Disconnect(TEXT("Streamer stopped streaming"))
209 Вызывает VideoSourceGroup->Stop()
210 Вызывает TriggerMouseLeave(StreamerId)
212 Если (bStreamingStarted)
214   Вызывает OnStreamingStopped().Broadcast(this)
217 Вызывает DeleteAllPlayerSessions()
218 Записывает в bStreamingStarted значение false
```

<a id="sym-463806"></a>

## UE::PixelStreaming::FStreamer::OnPreConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 221 · function

```
IPixelStreamingStreamer::FPreConnectionEvent & UE::PixelStreaming::FStreamer::OnPreConnection()
```

Границы Ctags · строки 221–224

```
223 Возвращает StreamingPreConnectionEvent
```

<a id="sym-463807"></a>

## UE::PixelStreaming::FStreamer::OnStreamingStarted

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 226 · function

```
IPixelStreamingStreamer::FStreamingStartedEvent & UE::PixelStreaming::FStreamer::OnStreamingStarted()
```

Границы Ctags · строки 226–229

```
228 Возвращает StreamingStartedEvent
```

<a id="sym-463808"></a>

## UE::PixelStreaming::FStreamer::OnStreamingStopped

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 231 · function

```
IPixelStreamingStreamer::FStreamingStoppedEvent & UE::PixelStreaming::FStreamer::OnStreamingStopped()
```

Границы Ctags · строки 231–234

```
233 Возвращает StreamingStoppedEvent
```

<a id="sym-463809"></a>

## UE::PixelStreaming::FStreamer::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 236 · function

```
void UE::PixelStreaming::FStreamer::ForceKeyFrame()
```

Передаёт управление FPixelStreamingPeerConnection::ForceVideoKeyframe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает FPixelStreamingPeerConnection::ForceVideoKeyframe()
```

<a id="sym-463810"></a>

## UE::PixelStreaming::FStreamer::PushFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 241 · function

```
void UE::PixelStreaming::FStreamer::PushFrame()
```

Передаёт управление VideoSourceGroup->Tick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает VideoSourceGroup->Tick()
```

<a id="sym-463811"></a>

## UE::PixelStreaming::FStreamer::FreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 246 · function

```
void UE::PixelStreaming::FStreamer::FreezeStream(UTexture2D * Texture)
```

Передаёт управление FreezeFrame->StartFreeze с аргументами Texture. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает FreezeFrame->StartFreeze(Texture)
```

<a id="sym-463812"></a>

## UE::PixelStreaming::FStreamer::UnfreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 251 · function

```
void UE::PixelStreaming::FStreamer::UnfreezeStream()
```

AST · строки 251–256

```
254 Вызывает ForceKeyFrame()
255 Вызывает FreezeFrame->StopFreeze()
```

<a id="sym-463813"></a>

## UE::PixelStreaming::FStreamer::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 258 · function

```
void UE::PixelStreaming::FStreamer::SendPlayerMessage(uint8 Type,const FString & Descriptor)
```

AST · строки 258–266

```
260 Вызывает Players->Apply([&Type, &Descriptor](FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.DataChannel) { PlayerContext.DataChannel->SendMessage(Type, Descriptor); } })
```

<a id="sym-463814"></a>

## UE::PixelStreaming::FStreamer::SendPlayerMessage::__anon1d3dbcf90502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 260 · function

```
UE::PixelStreaming::FStreamer::SendPlayerMessage::__anon1d3dbcf90502(FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 260–265

```
260 Захват лямбды — [&Type, &Descriptor]
261 Если (PlayerContext.DataChannel)
263   Вызывает PlayerContext.DataChannel->SendMessage(Type, Descriptor)
```

<a id="sym-463815"></a>

## UE::PixelStreaming::FStreamer::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 268 · function

```
void UE::PixelStreaming::FStreamer::SendPlayerMessage(FPixelStreamingPlayerId PlayerId,uint8 Type,const FString & Descriptor)
```

AST · строки 268–277

```
270 Если (FPlayerContext* PlayerContext = Players->Find(PlayerId))
272   Если (PlayerContext->DataChannel)
274     Вызывает PlayerContext->DataChannel->SendMessage(Type, Descriptor)
```

<a id="sym-463816"></a>

## UE::PixelStreaming::FStreamer::SendFileData

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 279 · function

```
void UE::PixelStreaming::FStreamer::SendFileData(const TArray64<uint8> & ByteData,FString & MimeType,FString & FileExtension)
```

AST · строки 279–301

```
285 Вызывает Players->Apply([&ByteData, &MimeType, &FileExtension, this](FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.DataChannel) { // Send the mime type first PlayerContext.DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("FileMimeType")->GetID(), MimeType); // Send the extension next PlayerContext.DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("FileExtension")->GetID(), FileExtension); // Send the contents of the file. Note to callers: consider running this on its own thread, it can take a while if the file is big. if (!PlayerContext.DataChannel->SendArbitraryData(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("FileContents")->GetID(), ByteData)) { UE_LOGF(LogPixelStreaming, Error, "Unable to send file data over the data channel for player %ls.", *PlayerId); } } })
```

<a id="sym-463817"></a>

## UE::PixelStreaming::FStreamer::SendFileData::__anon1d3dbcf90602

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 285 · function

```
UE::PixelStreaming::FStreamer::SendFileData::__anon1d3dbcf90602(FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 285–300

```
285 Захват лямбды — [&ByteData, &MimeType, &FileExtension, this]
286 Если (PlayerContext.DataChannel)
289   Вызывает PlayerContext.DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("FileMimeType")->GetID(), MimeType)
292   Вызывает PlayerContext.DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("FileExtension")->GetID(), FileExtension)
295   Если (!PlayerContext.DataChannel->SendArbitraryData(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("FileContents")->GetID(), ByteData))
297     Вызывает UE_LOGF(LogPixelStreaming, Error, "Unable to send file data over the data channel for player %ls.", *PlayerId)
```

<a id="sym-463818"></a>

## UE::PixelStreaming::FStreamer::KickPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 303 · function

```
void UE::PixelStreaming::FStreamer::KickPlayer(FPixelStreamingPlayerId PlayerId)
```

AST · строки 303–307

```
305 Вызывает SignallingServerConnection->SendDisconnectPlayer(PlayerId, TEXT("Player was kicked"))
```

<a id="sym-463819"></a>

## UE::PixelStreaming::FStreamer::SetPlayerLayerPreference

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 309 · function

```
void UE::PixelStreaming::FStreamer::SetPlayerLayerPreference(FPixelStreamingPlayerId PlayerId,int SpatialLayerId,int TemporalLayerId)
```

AST · строки 309–318

```
311 Объявляет — TSharedPtr<FJsonObject> LayerJson = MakeShared<FJsonObject>();
312 Вызывает LayerJson->SetStringField(TEXT("type"), TEXT("layerPreference"))
313 Объявляет — int32 PlayerIdAsInt = PlayerIdToInt(PlayerId);
314 Вызывает LayerJson->SetNumberField(TEXT("playerId"), PlayerIdAsInt)
315 Вызывает LayerJson->SetNumberField(TEXT("spatialLayer"), SpatialLayerId)
316 Вызывает LayerJson->SetNumberField(TEXT("temporalLayer"), TemporalLayerId)
317 Вызывает SignallingServerConnection->SendMessage(UE::PixelStreaming::ToString(LayerJson, false))
```

<a id="sym-463820"></a>

## UE::PixelStreaming::FStreamer::GetConnectedPlayers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 320 · function

```
TArray<FPixelStreamingPlayerId> UE::PixelStreaming::FStreamer::GetConnectedPlayers()
```

AST · строки 320–327

```
322 Объявляет — TArray<FPixelStreamingPlayerId> ConnectedPlayerIds;
323 Вызывает Players->Apply([&ConnectedPlayerIds, this](FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext) { ConnectedPlayerIds.Add(PlayerId); })
326 Возвращает ConnectedPlayerIds
```

<a id="sym-463821"></a>

## UE::PixelStreaming::FStreamer::GetConnectedPlayers::__anon1d3dbcf90702

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 323 · function

```
UE::PixelStreaming::FStreamer::GetConnectedPlayers::__anon1d3dbcf90702(FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 323–325

```
323 Захват лямбды — [&ConnectedPlayerIds, this]
324 Вызывает ConnectedPlayerIds.Add(PlayerId)
```

<a id="sym-463822"></a>

## UE::PixelStreaming::FStreamer::SetInputHandlerType

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 329 · function

```
void UE::PixelStreaming::FStreamer::SetInputHandlerType(EPixelStreamingInputType InputType)
```

Передаёт управление InputHandler->SetInputType с аргументами InputType. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает InputHandler->SetInputType(InputType)
```

<a id="sym-463823"></a>

## UE::PixelStreaming::FStreamer::GetPeerAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 334 · function

```
IPixelStreamingAudioSink * UE::PixelStreaming::FStreamer::GetPeerAudioSink(FPixelStreamingPlayerId PlayerId)
```

AST · строки 334–341

```
336 Если (FPlayerContext* PlayerContext = Players->Find(PlayerId))
338   Возвращает PlayerContext->PeerConnection->GetAudioSink().Get()
340 Возвращает nullptr
```

<a id="sym-463824"></a>

## UE::PixelStreaming::FStreamer::GetUnlistenedAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 343 · function

```
IPixelStreamingAudioSink * UE::PixelStreaming::FStreamer::GetUnlistenedAudioSink()
```

AST · строки 343–358

```
345 Объявляет — IPixelStreamingAudioSink* Result = nullptr;
346 Вызывает Players->ApplyUntil([&Result](FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.PeerConnection) { if (!PlayerContext.PeerConnection->GetAudioSink()->HasAudioConsumers()) { Result = PlayerContext.PeerConnection->GetAudioSink().Get(); return true; } } return false; })
357 Возвращает Result
```

<a id="sym-463825"></a>

## UE::PixelStreaming::FStreamer::GetUnlistenedAudioSink::__anon1d3dbcf90802

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 346 · function

```
UE::PixelStreaming::FStreamer::GetUnlistenedAudioSink::__anon1d3dbcf90802(FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 346–356

```
346 Захват лямбды — [&Result]
347 Если (PlayerContext.PeerConnection)
349   Если (!PlayerContext.PeerConnection->GetAudioSink()->HasAudioConsumers())
351     Записывает в Result значение PlayerContext.PeerConnection->GetAudioSink().Get()
352     Возвращает true
355 Возвращает false
```

<a id="sym-463826"></a>

## UE::PixelStreaming::FStreamer::CreateAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 360 · function

```
TSharedPtr<IPixelStreamingAudioInput> UE::PixelStreaming::FStreamer::CreateAudioInput()
```

Возвращает результат FPixelStreamingPeerConnection::CreateAudioInput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает FPixelStreamingPeerConnection::CreateAudioInput()
```

<a id="sym-463827"></a>

## UE::PixelStreaming::FStreamer::RemoveAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 365 · function

```
void UE::PixelStreaming::FStreamer::RemoveAudioInput(TSharedPtr<IPixelStreamingAudioInput> AudioInput)
```

Передаёт управление FPixelStreamingPeerConnection::RemoveAudioInput с аргументами AudioInput. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает FPixelStreamingPeerConnection::RemoveAudioInput(AudioInput)
```

<a id="sym-463828"></a>

## UE::PixelStreaming::FStreamer::SetConfigOption

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 370 · function

```
void UE::PixelStreaming::FStreamer::SetConfigOption(const FName & OptionName,const FString & Value)
```

AST · строки 370–380

```
372 Если (Value.IsEmpty())
374   Вызывает ConfigOptions.Remove(OptionName)
376 Иначе
378   Вызывает ConfigOptions.Add(OptionName, Value)
```

<a id="sym-463829"></a>

## UE::PixelStreaming::FStreamer::GetConfigOption

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 382 · function

```
bool UE::PixelStreaming::FStreamer::GetConfigOption(const FName & OptionName,FString & OutValue)
```

AST · строки 382–394

```
384 Объявляет — FString* OptionValue = ConfigOptions.Find(OptionName);
385 Если (OptionValue)
387   Записывает в OutValue значение *OptionValue
388   Возвращает true
390 Иначе
392   Возвращает false
```

<a id="sym-463830"></a>

## UE::PixelStreaming::FStreamer::AddPlayerConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 396 · function

```
void UE::PixelStreaming::FStreamer::AddPlayerConfig(TSharedRef<FJsonObject> & JsonObject)
```

AST · строки 396–410

```
398 Вызывает checkf(InputHandler.IsValid(), TEXT("No Input Device available when populating Player Config"))
399 Вызывает JsonObject->SetBoolField(TEXT("FakingTouchEvents"), InputHandler->IsFakingTouchEvents())
400 Объявляет — FString PixelStreamingControlScheme;
401 Если (Settings::GetControlScheme(PixelStreamingControlScheme))
403   Вызывает JsonObject->SetStringField(TEXT("ControlScheme"), PixelStreamingControlScheme)
405 Объявляет — float PixelStreamingFastPan;
406 Если (Settings::GetFastPan(PixelStreamingFastPan))
408   Вызывает JsonObject->SetNumberField(TEXT("FastPan"), PixelStreamingFastPan)
```

<a id="sym-463831"></a>

## UE::PixelStreaming::FStreamer::PlayerRequestsBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 412 · function

```
void UE::PixelStreaming::FStreamer::PlayerRequestsBitrate(FPixelStreamingPlayerId PlayerId,int MinBitrate,int MaxBitrate)
```

AST · строки 412–423

```
414 Если (QualityControllingId == INVALID_PLAYER_ID || PlayerId == QualityControllingId)
416   Вызывает Settings::CVarPixelStreamingWebRTCMinBitrate->Set(MinBitrate, ECVF_SetByCode)
417   Вызывает Settings::CVarPixelStreamingWebRTCMaxBitrate->Set(MaxBitrate, ECVF_SetByCode)
419 Иначе
421   Вызывает UE_LOGF(LogPixelStreaming, Warning, "Unable to set bitrates from player %ls since they are not the Quality Controller.", *PlayerId)
```

<a id="sym-463832"></a>

## UE::PixelStreaming::FStreamer::RefreshStreamBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 425 · function

```
void UE::PixelStreaming::FStreamer::RefreshStreamBitrate()
```

AST · строки 425–433

```
427 Вызывает Players->Apply([this](FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.PeerConnection) { PlayerContext.PeerConnection->RefreshStreamBitrate(); } })
```

<a id="sym-463833"></a>

## UE::PixelStreaming::FStreamer::RefreshStreamBitrate::__anon1d3dbcf90902

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 427 · function

```
UE::PixelStreaming::FStreamer::RefreshStreamBitrate::__anon1d3dbcf90902(FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 427–432

```
427 Захват лямбды — [this]
428 Если (PlayerContext.PeerConnection)
430   Вызывает PlayerContext.PeerConnection->RefreshStreamBitrate()
```

<a id="sym-463834"></a>

## UE::PixelStreaming::FStreamer::ForEachPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 435 · function

```
void UE::PixelStreaming::FStreamer::ForEachPlayer(const TFunction<void (FPixelStreamingPlayerId,FPlayerContext)> & Func)
```

Передаёт управление Players->Apply с аргументами Func. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает Players->Apply(Func)
```

<a id="sym-463835"></a>

## UE::PixelStreaming::FStreamer::CreateSession

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 440 · function

```
bool UE::PixelStreaming::FStreamer::CreateSession(FPixelStreamingPlayerId PlayerId)
```

AST · строки 440–487

```
442 Если (FPlayerContext* PlayerContext = Players->Find(PlayerId))
444   Если (PlayerContext->Config.IsSFU && SFUPlayerId != INVALID_PLAYER_ID)
446     Вызывает UE_LOGF(LogPixelStreaming, Error, "SFU is connecting but we already have an SFU")
448   Иначе
450     Объявляет — TUniquePtr<FPixelStreamingPeerConnection> NewConnection = FPixelStreamingPeerConnection::Create(PeerConnectionConfig, PlayerContext->Config.IsSFU);
452     Вызывает NewConnection->OnEmitIceCandidate.AddLambda([this, PlayerId](const webrtc::IceCandidateInterface* SDP) { SignallingServerConnection->SendIceCandidate(PlayerId, *SDP); })
456     Вызывает NewConnection->OnNewDataChannel.AddLambda([this, PlayerId](TSharedPtr<FPixelStreamingDataChannel> NewChannel) { AddNewDataChannel(PlayerId, NewChannel); })
460     Ветка препроцессора — #if WEBRTC_5414
461       Вызывает NewConnection->SetWebRTCStatsCallback(rtc::scoped_refptr<FRTCStatsCollector>(new FRTCStatsCollector(PlayerId)))
462       Ветка препроцессора — #else
463         Вызывает NewConnection->SetWebRTCStatsCallback(new rtc::RefCountedObject<FRTCStatsCollector>(PlayerId))
466     Записывает в PlayerContext->PeerConnection значение MakeShareable(NewConnection.Release())
468     Если (PlayerContext->Config.IsSFU)
470       Записывает в SFUPlayerId значение PlayerId
472     Иначе
472       Если (QualityControllingId == INVALID_PLAYER_ID)
474         Вызывает SetQualityController(PlayerId)
477     Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
479       Вызывает Delegates->OnNewConnection.Broadcast(StreamerId, PlayerId, !PlayerContext->Config.IsSFU)
480       Вызывает Delegates->OnNewConnectionNative.Broadcast(StreamerId, PlayerId, !PlayerContext->Config.IsSFU)
483     Возвращает true
486 Возвращает false
```

<a id="sym-463836"></a>

## UE::PixelStreaming::FStreamer::CreateSession::__anon1d3dbcf90a02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 452 · function

```
UE::PixelStreaming::FStreamer::CreateSession::__anon1d3dbcf90a02(const webrtc::IceCandidateInterface* SDP)
```

Лямбда AST · строки 452–454

```
452 Захват лямбды — [this, PlayerId]
453 Вызывает SignallingServerConnection->SendIceCandidate(PlayerId, *SDP)
```

<a id="sym-463837"></a>

## UE::PixelStreaming::FStreamer::CreateSession::__anon1d3dbcf90b02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 456 · function

```
UE::PixelStreaming::FStreamer::CreateSession::__anon1d3dbcf90b02(TSharedPtr<FPixelStreamingDataChannel> NewChannel)
```

Лямбда AST · строки 456–458

```
456 Захват лямбды — [this, PlayerId]
457 Вызывает AddNewDataChannel(PlayerId, NewChannel)
```

<a id="sym-463838"></a>

## UE::PixelStreaming::FStreamer::AddStreams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 490 · function

```
void UE::PixelStreaming::FStreamer::AddStreams(FPixelStreamingPlayerId PlayerId)
```

AST · строки 490–503

```
492 Если (VideoSourceGroup->GetVideoInput() != nullptr)
494   Если (FPlayerContext* PlayerContext = Players->Find(PlayerId))
496     Объявляет — const bool AllowSimulcast = PlayerContext->Config.IsSFU;
498     Вызывает PlayerContext->PeerConnection->SetVideoSource(VideoSourceGroup->CreateVideoSource(PlayerContext->Config.IsSFU, [this, PlayerId]() { return ShouldPeerGenerateFrames(PlayerId); }))
499     Вызывает PlayerContext->PeerConnection->SetAudioSource(FPixelStreamingPeerConnection::GetApplicationAudioSource())
500     Вызывает PlayerContext->PeerConnection->SetAudioSink(MakeShared<FAudioSink>())
```

<a id="sym-463839"></a>

## UE::PixelStreaming::FStreamer::AddStreams::__anon1d3dbcf90c02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 498 · function

```
UE::PixelStreaming::FStreamer::AddStreams::__anon1d3dbcf90c02()
```

Лямбда AST · строки 498–498

```
498 Захват лямбды — [this, PlayerId]
498 Возвращает ShouldPeerGenerateFrames(PlayerId)
```

<a id="sym-463840"></a>

## UE::PixelStreaming::FStreamer::OnPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 505 · function

```
void UE::PixelStreaming::FStreamer::OnPlayerConnected(FPixelStreamingPlayerId PlayerId,const FPixelStreamingPlayerConfig & PlayerConfig,bool bSendOffer)
```

AST · строки 505–546

```
507 Если (!bSendOffer)
511   Завершает вызов без значения
514 Объявляет — FPlayerContext& PlayerContext = Players->GetOrAdd(PlayerId);
515 Записывает в PlayerContext.Config значение PlayerConfig
518 Если (CreateSession(PlayerId))
520   Вызывает AddStreams(PlayerId)
523   Если (PlayerContext.Config.SupportsDataChannel)
525     Объявляет — const bool Negotiated = PlayerContext.Config.IsSFU;
526     Объявляет — const int Id = PlayerContext.Config.IsSFU ? 1023 : 0;
527     Объявляет — TSharedPtr<FPixelStreamingDataChannel> NewChannel = PlayerContext.PeerConnection->CreateDataChannel(Id, Negotiated);
528     Вызывает AddNewDataChannel(PlayerId, NewChannel)
531   Объявляет — const FPixelStreamingPeerConnection::EReceiveMediaOption ReceiveOption = PlayerContext.Config.IsSFU ? FPixelStreamingPeerConnection::EReceiveMediaOption::Nothing : FPixelStreamingPeerConnection::EReceiveMediaOption::Audio;
535   Вызывает PlayerContext.PeerConnection->CreateOffer( ReceiveOption, [this, PlayerId](const webrtc::SessionDescriptionInterface* SDP) { // on success SignallingServerConnection->SendOffer(PlayerId, *SDP); }, [this, PlayerId](const FString& Error) { // on error DeletePlayerSession(PlayerId); })
```

<a id="sym-463841"></a>

## UE::PixelStreaming::FStreamer::OnPlayerConnected::__anon1d3dbcf90d02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 537 · function

```
UE::PixelStreaming::FStreamer::OnPlayerConnected::__anon1d3dbcf90d02(const webrtc::SessionDescriptionInterface* SDP)
```

Лямбда AST · строки 537–540

```
537 Захват лямбды — [this, PlayerId]
539 Вызывает SignallingServerConnection->SendOffer(PlayerId, *SDP)
```

<a id="sym-463842"></a>

## UE::PixelStreaming::FStreamer::OnPlayerConnected::__anon1d3dbcf90e02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 541 · function

```
UE::PixelStreaming::FStreamer::OnPlayerConnected::__anon1d3dbcf90e02(const FString& Error)
```

Лямбда AST · строки 541–544

```
541 Захват лямбды — [this, PlayerId]
543 Вызывает DeletePlayerSession(PlayerId)
```

<a id="sym-463843"></a>

## UE::PixelStreaming::FStreamer::ConsumeStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 548 · function

```
void UE::PixelStreaming::FStreamer::ConsumeStats(FPixelStreamingPlayerId PlayerId,FName StatName,float StatValue)
```

AST · строки 548–560

```
550 Если (StatName == PixelStreamingStatNames::MeanQPPerSecond)
552   Если (FPlayerContext* PlayerContext = Players->Find(PlayerId))
554     Если (PlayerContext->DataChannel)
556       Вызывает PlayerContext->DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("VideoEncoderAvgQP")->GetID(), FString::FromInt((int)StatValue))
```

<a id="sym-463844"></a>

## UE::PixelStreaming::FStreamer::OnOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 562 · function

```
void UE::PixelStreaming::FStreamer::OnOffer(FPixelStreamingPlayerId PlayerId,const FString & Sdp)
```

AST · строки 562–591

```
564 Объявляет — FPlayerContext& PlayerContext = Players->GetOrAdd(PlayerId);
566 Объявляет — FPixelStreamingPlayerConfig Config;
567 Записывает в Config.SupportsDataChannel значение true
568 Записывает в Config.IsSFU значение false
569 Записывает в PlayerContext.Config значение Config
571 Если (CreateSession(PlayerId))
573   Объявляет — auto OnGeneralFailure = [this, PlayerId](const FString& Error) { DeletePlayerSession(PlayerId); };
577   Вызывает PlayerContext.PeerConnection->ReceiveOffer( Sdp, [this, PlayerContext, PlayerId, OnGeneralFailure]() { AddStreams(PlayerId); PlayerContext.PeerConnection->CreateAnswer( FPixelStreamingPeerConnection::EReceiveMediaOption::Audio, [this, PlayerId](const webrtc::SessionDescriptionInterface* LocalDescription) { SignallingServerConnection->SendAnswer(PlayerId, *LocalDescription); bStreamingStarted = true; }, OnGeneralFailure); }, OnGeneralFailure)
```

<a id="sym-463845"></a>

## UE::PixelStreaming::FStreamer::OnOffer::__anon1d3dbcf90f02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 573 · function

```
UE::PixelStreaming::FStreamer::OnOffer::__anon1d3dbcf90f02(const FString& Error)
```

Лямбда AST · строки 573–575

```
573 Захват лямбды — [this, PlayerId]
574 Вызывает DeletePlayerSession(PlayerId)
```

<a id="sym-463846"></a>

## UE::PixelStreaming::FStreamer::OnOffer::__anon1d3dbcf91002

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 579 · function

```
UE::PixelStreaming::FStreamer::OnOffer::__anon1d3dbcf91002()
```

Лямбда AST · строки 579–588

```
579 Захват лямбды — [this, PlayerContext, PlayerId, OnGeneralFailure]
580 Вызывает AddStreams(PlayerId)
581 Вызывает PlayerContext.PeerConnection->CreateAnswer( FPixelStreamingPeerConnection::EReceiveMediaOption::Audio, [this, PlayerId](const webrtc::SessionDescriptionInterface* LocalDescription) { SignallingServerConnection->SendAnswer(PlayerId, *LocalDescription); bStreamingStarted = true; }, OnGeneralFailure)
```

<a id="sym-463847"></a>

## UE::PixelStreaming::FStreamer::OnOffer::__anon1d3dbcf91002::__anon1d3dbcf91102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 583 · function

```
UE::PixelStreaming::FStreamer::OnOffer::__anon1d3dbcf91002::__anon1d3dbcf91102(const webrtc::SessionDescriptionInterface* LocalDescription)
```

Лямбда AST · строки 583–586

```
583 Захват лямбды — [this, PlayerId]
584 Вызывает SignallingServerConnection->SendAnswer(PlayerId, *LocalDescription)
585 Записывает в bStreamingStarted значение true
```

<a id="sym-463848"></a>

## UE::PixelStreaming::FStreamer::OnAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 593 · function

```
void UE::PixelStreaming::FStreamer::OnAnswer(FPixelStreamingPlayerId PlayerId,const FString & Sdp)
```

AST · строки 593–610

```
595 Если (FPlayerContext* PlayerContext = Players->Find(PlayerId))
597   Вызывает PlayerContext->PeerConnection->ReceiveAnswer( Sdp, [this]() { bStreamingStarted = true; }, [this, PlayerId](const FString& Error) { DeletePlayerSession(PlayerId); })
606 Иначе
608   Вызывает UE_LOGF(LogPixelStreaming, Error, "Failed to find player id %ls for incoming answer.", *PlayerId)
```

<a id="sym-463849"></a>

## UE::PixelStreaming::FStreamer::OnAnswer::__anon1d3dbcf91202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 599 · function

```
UE::PixelStreaming::FStreamer::OnAnswer::__anon1d3dbcf91202()
```

Лямбда AST · строки 599–601

```
599 Захват лямбды — [this]
600 Записывает в bStreamingStarted значение true
```

<a id="sym-463850"></a>

## UE::PixelStreaming::FStreamer::OnAnswer::__anon1d3dbcf91302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 602 · function

```
UE::PixelStreaming::FStreamer::OnAnswer::__anon1d3dbcf91302(const FString& Error)
```

Лямбда AST · строки 602–604

```
602 Захват лямбды — [this, PlayerId]
603 Вызывает DeletePlayerSession(PlayerId)
```

<a id="sym-463851"></a>

## UE::PixelStreaming::FStreamer::DeletePlayerSession

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 612 · function

```
void UE::PixelStreaming::FStreamer::DeletePlayerSession(FPixelStreamingPlayerId PlayerId)
```

AST · строки 612–676

```
618 Объявляет — FPlayerContext PendingDeletePlayer;
619 Если (FPlayerContext* PlayerContext = Players->Find(PlayerId))
624   Если (PlayerContext->PeerConnection)
626     Вызывает VideoSourceGroup->RemoveVideoSource(PlayerContext->PeerConnection->GetVideoSource().get())
628   Записывает в PendingDeletePlayer значение *PlayerContext
631 Вызывает Players->Remove(PlayerId)
634 Вызывает PendingDeletePlayer.DataChannel.Reset()
635 Вызывает PendingDeletePlayer.PeerConnection.Reset()
637 Если (PlayerId == SFUPlayerId)
639   Записывает в SFUPlayerId значение INVALID_PLAYER_ID
642 Объявляет — bool bWasQualityController = PlayerId == QualityControllingId;
643 Если (bWasQualityController)
645   Вызывает SetQualityController(INVALID_PLAYER_ID)
648   Вызывает Players->ApplyUntil([this](FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.PeerConnection) { if (PlayerId != SFUPlayerId) { SetQualityController(PlayerId); return true; } } return false; })
661 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
663   Вызывает Delegates->OnClosedConnection.Broadcast(StreamerId, PlayerId, bWasQualityController)
664   Вызывает Delegates->OnClosedConnectionNative.Broadcast(StreamerId, PlayerId, bWasQualityController)
665   Если (Players->IsEmpty())
667     Вызывает Delegates->OnAllConnectionsClosed.Broadcast(StreamerId)
668     Вызывает Delegates->OnAllConnectionsClosedNative.Broadcast(StreamerId)
672 Если (FStats* PSStats = FStats::Get())
674   Вызывает PSStats->RemovePeerStats(PlayerId)
```

<a id="sym-463852"></a>

## UE::PixelStreaming::FStreamer::DeletePlayerSession::__anon1d3dbcf91402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 648 · function

```
UE::PixelStreaming::FStreamer::DeletePlayerSession::__anon1d3dbcf91402(FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 648–658

```
648 Захват лямбды — [this]
649 Если (PlayerContext.PeerConnection)
651   Если (PlayerId != SFUPlayerId)
653     Вызывает SetQualityController(PlayerId)
654     Возвращает true
657 Возвращает false
```

<a id="sym-463853"></a>

## UE::PixelStreaming::FStreamer::DeleteAllPlayerSessions

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 678 · function

```
void UE::PixelStreaming::FStreamer::DeleteAllPlayerSessions()
```

AST · строки 678–695

```
680 Если (FStats* PSStats = FStats::Get())
682   Вызывает PSStats->RemoveAllPeerStats()
685 Вызывает VideoSourceGroup->RemoveAllVideoSources()
686 Вызывает Players->Empty()
687 Записывает в SFUPlayerId значение INVALID_PLAYER_ID
688 Записывает в QualityControllingId значение INVALID_PLAYER_ID
689 Записывает в InputControllingId значение INVALID_PLAYER_ID
690 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
692   Вызывает Delegates->OnAllConnectionsClosed.Broadcast(StreamerId)
693   Вызывает Delegates->OnAllConnectionsClosedNative.Broadcast(StreamerId)
```

<a id="sym-463854"></a>

## UE::PixelStreaming::FStreamer::AddNewDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 697 · function

```
void UE::PixelStreaming::FStreamer::AddNewDataChannel(FPixelStreamingPlayerId PlayerId,TSharedPtr<FPixelStreamingDataChannel> NewChannel)
```

AST · строки 697–724

```
699 Объявляет — FPlayerContext& PlayerContext = Players->GetOrAdd(PlayerId);
700 Записывает в PlayerContext.DataChannel значение NewChannel
702 Объявляет — TWeakPtr<FStreamer> WeakStreamer = AsShared();
703 Вызывает PlayerContext.DataChannel->OnOpen.AddLambda([WeakStreamer, PlayerId](FPixelStreamingDataChannel& Channel) { if (TSharedPtr<FStreamer> Streamer = WeakStreamer.Pin()) { Streamer->OnDataChannelOpen(PlayerId); } })
710 Вызывает PlayerContext.DataChannel->OnClosed.AddLambda([WeakStreamer, PlayerId](FPixelStreamingDataChannel& Channel) { if (TSharedPtr<FStreamer> Streamer = WeakStreamer.Pin()) { Streamer->OnDataChannelClosed(PlayerId); } })
717 Вызывает PlayerContext.DataChannel->OnMessageReceived.AddLambda([WeakStreamer, PlayerId](uint8 Type, const webrtc::DataBuffer& RawBuffer) { if (TSharedPtr<FStreamer> Streamer = WeakStreamer.Pin()) { Streamer->OnDataChannelMessage(PlayerId, Type, RawBuffer); } })
```

<a id="sym-463855"></a>

## UE::PixelStreaming::FStreamer::AddNewDataChannel::__anon1d3dbcf91502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 703 · function

```
UE::PixelStreaming::FStreamer::AddNewDataChannel::__anon1d3dbcf91502(FPixelStreamingDataChannel& Channel)
```

Лямбда AST · строки 703–708

```
703 Захват лямбды — [WeakStreamer, PlayerId]
704 Если (TSharedPtr<FStreamer> Streamer = WeakStreamer.Pin())
706   Вызывает Streamer->OnDataChannelOpen(PlayerId)
```

<a id="sym-463856"></a>

## UE::PixelStreaming::FStreamer::AddNewDataChannel::__anon1d3dbcf91602

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 710 · function

```
UE::PixelStreaming::FStreamer::AddNewDataChannel::__anon1d3dbcf91602(FPixelStreamingDataChannel& Channel)
```

Лямбда AST · строки 710–715

```
710 Захват лямбды — [WeakStreamer, PlayerId]
711 Если (TSharedPtr<FStreamer> Streamer = WeakStreamer.Pin())
713   Вызывает Streamer->OnDataChannelClosed(PlayerId)
```

<a id="sym-463857"></a>

## UE::PixelStreaming::FStreamer::AddNewDataChannel::__anon1d3dbcf91702

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 717 · function

```
UE::PixelStreaming::FStreamer::AddNewDataChannel::__anon1d3dbcf91702(uint8 Type, const webrtc::DataBuffer& RawBuffer)
```

Лямбда AST · строки 717–723

```
717 Захват лямбды — [WeakStreamer, PlayerId]
718 Если (TSharedPtr<FStreamer> Streamer = WeakStreamer.Pin())
721   Вызывает Streamer->OnDataChannelMessage(PlayerId, Type, RawBuffer)
```

<a id="sym-463858"></a>

## UE::PixelStreaming::FStreamer::OnDataChannelOpen

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 726 · function

```
void UE::PixelStreaming::FStreamer::OnDataChannelOpen(FPixelStreamingPlayerId PlayerId)
```

AST · строки 726–747

```
729 Объявляет — bool HostControlsInput = Settings::GetInputControllerMode() == Settings::EInputControllerMode::Host;
730 Если (HostControlsInput && PlayerId != SFUPlayerId && InputControllingId == INVALID_PLAYER_ID)
732   Записывает в InputControllingId значение PlayerId
735 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
737   Объявляет — FPlayerContext* PlayerContext = Players->Find(PlayerId);
738   Вызывает Delegates->OnDataChannelOpenNative.Broadcast(StreamerId, PlayerId, PlayerContext->DataChannel.Get())
742 Вызывает SendProtocol(PlayerId)
744 Вызывает FreezeFrame->SendCachedFreezeFrameTo(PlayerId)
745 Вызывает SendInitialSettings(PlayerId)
746 Вызывает SendPeerControllerMessages(PlayerId)
```

<a id="sym-463859"></a>

## UE::PixelStreaming::FStreamer::OnDataChannelClosed

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 749 · function

```
void UE::PixelStreaming::FStreamer::OnDataChannelClosed(FPixelStreamingPlayerId PlayerId)
```

AST · строки 749–777

```
751 Если (FPlayerContext* PlayerContext = Players->Find(PlayerId))
753   Записывает в PlayerContext->DataChannel значение nullptr
755   Если (InputControllingId == PlayerId)
757     Записывает в InputControllingId значение INVALID_PLAYER_ID
759     Вызывает Players->ApplyUntil([this](FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.DataChannel) { if (PlayerId != SFUPlayerId) { InputControllingId = PlayerId; return true; } } return false; })
772   Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
774     Вызывает Delegates->OnDataChannelClosedNative.Broadcast(StreamerId, PlayerId)
```

<a id="sym-463860"></a>

## UE::PixelStreaming::FStreamer::OnDataChannelClosed::__anon1d3dbcf91802

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 759 · function

```
UE::PixelStreaming::FStreamer::OnDataChannelClosed::__anon1d3dbcf91802(FPixelStreamingPlayerId PlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 759–769

```
759 Захват лямбды — [this]
760 Если (PlayerContext.DataChannel)
762   Если (PlayerId != SFUPlayerId)
764     Записывает в InputControllingId значение PlayerId
765     Возвращает true
768 Возвращает false
```

<a id="sym-463861"></a>

## UE::PixelStreaming::FStreamer::OnDataChannelMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 779 · function

```
void UE::PixelStreaming::FStreamer::OnDataChannelMessage(FPixelStreamingPlayerId PlayerId,uint8 Type,const webrtc::DataBuffer & RawBuffer)
```

AST · строки 779–827

```
781 Если (Type == FPixelStreamingInputProtocol::ToStreamerProtocol.Find("RequestQualityControl")->GetID())
783   Вызывает HandleSetQualityControllerRequest(PlayerId)
785 Иначе
785   Если (Type == FPixelStreamingInputProtocol::ToStreamerProtocol.Find("LatencyTest")->GetID())
787     Вызывает SendLatencyReport(PlayerId)
789   Иначе
789     Если (Type == FPixelStreamingInputProtocol::ToStreamerProtocol.Find("RequestInitialSettings")->GetID())
791       Вызывает SendInitialSettings(PlayerId)
793     Иначе
793       Если (Type == FPixelStreamingInputProtocol::ToStreamerProtocol.Find("IFrameRequest")->GetID())
795         Вызывает ForceKeyFrame()
797       Иначе
797         Если (Type == FPixelStreamingInputProtocol::ToStreamerProtocol.Find("TestEcho")->GetID())
799           Если (FPlayerContext* PlayerContext = Players->Find(PlayerId))
801             Если (PlayerContext->DataChannel)
803               Объявляет — const size_t DescriptorSize = (RawBuffer.data.size() - 1) / sizeof(TCHAR);
804               Объявляет — const TCHAR* DescPtr = reinterpret_cast<const TCHAR*>(RawBuffer.data.data() + 1);
805               Объявляет — const FString Message = FString::ConstructFromPtrSize(DescPtr, DescriptorSize);
806               Вызывает PlayerContext->DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("TestEcho")->GetID(), Message)
810         Иначе
810           Если (!IsEngineExitRequested())
813             Если (Settings::GetInputControllerMode() == Settings::EInputControllerMode::Host && InputControllingId != PlayerId)
816               Завершает вызов без значения
819             Объявляет — TArray<uint8> MessageData(RawBuffer.data.data(), RawBuffer.data.size());
820             Вызывает OnInputReceived.Broadcast(PlayerId, Type, MessageData)
822             Если (InputHandler)
824               Вызывает InputHandler->OnMessage(PlayerId, MessageData)
```

<a id="sym-463862"></a>

## UE::PixelStreaming::FStreamer::SendInitialSettings

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 829 · function

```
void UE::PixelStreaming::FStreamer::SendInitialSettings(FPixelStreamingPlayerId PlayerId) const
```

AST · строки 829–878

```
831 Объявляет — static const IConsoleVariable* PixelStreamingInputAllowConsoleCommands = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming.AllowPixelStreamingCommands"));
832 Объявляет — const FString PixelStreamingPayload = FString::Printf(TEXT("{ \"AllowPixelStreamingCommands\": %s, \"DisableLatencyTest\": %s }"), PixelStreamingInputAllowConsoleCommands->GetBool() ? TEXT("true") : TEXT("false"), Settings::CVarPixelStreamingDisableLatencyTester.GetValueOnAnyThread() ? TEXT("true") : TEXT("false"));
836 Объявляет — const FString WebRTCPayload = FString::Printf(TEXT("{ \"DegradationPref\": \"%s\", \"FPS\": %d, \"MinBitrate\": %d, \"MaxBitrate\": %d, \"LowQP\": %d, \"HighQP\": %d }"), *Settings::CVarPixelStreamingDegradationPreference.GetValueOnAnyThread(), Settings::CVarPixelStreamingWebRTCFps.GetValueOnAnyThread(), Settings::CVarPixelStreamingWebRTCMinBitrate.GetValueOnAnyThread(), Settings::CVarPixelStreamingWebRTCMaxBitrate.GetValueOnAnyThread(), Settings::CVarPixelStreamingWebRTCLowQpThreshold.GetValueOnAnyThread(), Settings::CVarPixelStreamingWebRTCHighQpThreshold.GetValueOnAnyThread());
844 Объявляет — const FString EncoderPayload = FString::Printf(TEXT("{ \"TargetBitrate\": %d, \"MaxBitrate\": %d, \"MinQP\": %d, \"MaxQP\": %d, \"RateControl\": \"%s\", \"FillerData\": %d, \"MultiPass\": \"%s\" }"), Settings::CVarPixelStreamingEncoderTargetBitrate.GetValueOnAnyThread(), Settings::CVarPixelStreamingEncoderMaxBitrate.GetValueOnAnyThread(), Settings::CVarPixelStreamingEncoderMinQP.GetValueOnAnyThread(), Settings::CVarPixelStreamingEncoderMaxQP.GetValueOnAnyThread(), *Settings::CVarPixelStreamingEncoderRateControl.GetValueOnAnyThread(), Settings::CVarPixelStreamingEnableFillerData.GetValueOnAnyThread() ? 1 : 0, *Settings::CVarPixelStreamingEncoderMultipass.GetValueOnAnyThread());
853 Объявляет — FString ConfigPayload = TEXT("{ ");
854 Объявляет — bool bComma = false;
855 Перебор — for (const TPair<FName, FString>& Option : ConfigOptions)
857   Если (bComma)
859     Вызывает ConfigPayload.Append(TEXT(", "))
861   Вызывает ConfigPayload.Append(FString::Printf(TEXT("\"%s\": \"%s\""), *Option.Key.ToString(), *Option.Value))
862   Записывает в bComma значение true
864 Вызывает ConfigPayload.Append(TEXT("}"))
866 Объявляет — const FString FullPayload = FString::Printf(TEXT("{ \"PixelStreaming\": %s, \"Encoder\": %s, \"WebRTC\": %s, \"ConfigOptions\": %s }"), *PixelStreamingPayload, *EncoderPayload, *WebRTCPayload, *ConfigPayload);
868 Если (const FPlayerContext* PlayerContext = Players->Find(PlayerId))
870   Если (PlayerContext->DataChannel)
872     Если (!PlayerContext->DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("InitialSettings")->GetID(), FullPayload))
874       Вызывает UE_LOGF(LogPixelStreaming, Log, "Failed to send initial Pixel Streaming settings to player %ls.", *PlayerId)
```

<a id="sym-463863"></a>

## UE::PixelStreaming::FStreamer::SendProtocol

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 880 · function

```
void UE::PixelStreaming::FStreamer::SendProtocol(FPixelStreamingPlayerId PlayerId) const
```

AST · строки 880–906

```
882 Объявляет — const TArray<EPixelStreamingMessageDirection> PixelStreamingMessageDirections = { EPixelStreamingMessageDirection::ToStreamer, EPixelStreamingMessageDirection::FromStreamer };
883 Перебор — for (EPixelStreamingMessageDirection MessageDirection : PixelStreamingMessageDirections)
885   Объявляет — TSharedPtr<FJsonObject> ProtocolJson = FPixelStreamingInputProtocol::ToJson(MessageDirection);
886   Объявляет — FString body;
887   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&body);
888   Если (!ensure(FJsonSerializer::Serialize(ProtocolJson.ToSharedRef(), JsonWriter)))
890     Вызывает UE_LOGF(LogPixelStreaming, Warning, "Cannot serialize protocol json object")
891     Завершает вызов без значения
894   Если (const FPlayerContext* PlayerContext = Players->Find(PlayerId))
896     Если (PlayerContext->DataChannel)
899       Если (!PlayerContext->DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("Protocol")->GetID(), body))
901         Вызывает UE_LOGF(LogPixelStreaming, Warning, "Failed to send Pixel Streaming protocol to player %ls. This player will use the default protocol specified in the front end", *PlayerId)
```

<a id="sym-463864"></a>

## UE::PixelStreaming::FStreamer::SendPeerControllerMessages

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 908 · function

```
void UE::PixelStreaming::FStreamer::SendPeerControllerMessages(FPixelStreamingPlayerId PlayerId) const
```

AST · строки 908–920

```
910 Если (const FPlayerContext* PlayerContext = Players->Find(PlayerId))
912   Если (PlayerContext->DataChannel)
914     Объявляет — const uint8 ControlsInput = (Settings::GetInputControllerMode() == Settings::EInputControllerMode::Host) ? (PlayerId == InputControllingId) : 1;
915     Объявляет — const uint8 ControlsQuality = PlayerId == QualityControllingId ? 1 : 0;
916     Вызывает PlayerContext->DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("InputControlOwnership")->GetID(), ControlsInput)
917     Вызывает PlayerContext->DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("QualityControlOwnership")->GetID(), ControlsQuality)
```

<a id="sym-463865"></a>

## UE::PixelStreaming::FStreamer::SendLatencyReport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 922 · function

```
void UE::PixelStreaming::FStreamer::SendLatencyReport(FPixelStreamingPlayerId PlayerId) const
```

AST · строки 922–971

```
924 Если (Settings::CVarPixelStreamingDisableLatencyTester.GetValueOnAnyThread())
926   Завершает вызов без значения
929 Объявляет — double ReceiptTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
931 Вызывает AsyncTask(ENamedThreads::GameThread, [this, PlayerId, ReceiptTimeMs]() { FString ReportToTransmitJSON; if (!Settings::CVarPixelStreamingWebRTCDisableStats.GetValueOnAnyThread()) { double EncodeMs = -1.0; double CaptureToSendMs = 0.0; FStats* Stats = FStats::Get(); if (Stats) { Stats->QueryPeerStat(PlayerId, RTCStatTypes::OutboundRTP, PixelStreamingStatNames::MeanEncodeTime, EncodeMs); Stats->QueryPeerStat(PlayerId, RTCStatTypes::OutboundRTP, PixelStreamingStatNames::AvgSendDelay, CaptureToSendMs); } double TransmissionTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64()); ReportToTransmitJSON = FString::Printf( TEXT("{ \"ReceiptTimeMs\": %.2f, \"EncodeMs\": %.2f, \"CaptureToSendMs\": %.2f, \"TransmissionTimeMs\": %.2f }"), ReceiptTimeMs, EncodeMs, CaptureToSendMs, TransmissionTimeMs); } else { double TransmissionTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64()); ReportToTransmitJSON = FString::Printf( TEXT("{ \"ReceiptTimeMs\": %.2f, \"EncodeMs\": \"Pixel Streaming stats are disabled\", \"CaptureToSendMs\": \"Pixel Streaming stats are disabled\", \"TransmissionTimeMs\": %.2f }"), ReceiptTimeMs, TransmissionTimeMs); } if (const FPlayerContext* PlayerContext = Players->Find(PlayerId)) { if (PlayerContext->DataChannel) { PlayerContext->DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("LatencyTest")->GetID(), ReportToTransmitJSON); } } })
```

<a id="sym-463866"></a>

## UE::PixelStreaming::FStreamer::SendLatencyReport::__anon1d3dbcf91902

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 931 · function

```
UE::PixelStreaming::FStreamer::SendLatencyReport::__anon1d3dbcf91902()
```

Лямбда AST · строки 931–970

```
931 Захват лямбды — [this, PlayerId, ReceiptTimeMs]
932 Объявляет — FString ReportToTransmitJSON;
934 Если (!Settings::CVarPixelStreamingWebRTCDisableStats.GetValueOnAnyThread())
936   Объявляет — double EncodeMs = -1.0;
937   Объявляет — double CaptureToSendMs = 0.0;
939   Объявляет — FStats* Stats = FStats::Get();
940   Если (Stats)
942     Вызывает Stats->QueryPeerStat(PlayerId, RTCStatTypes::OutboundRTP, PixelStreamingStatNames::MeanEncodeTime, EncodeMs)
943     Вызывает Stats->QueryPeerStat(PlayerId, RTCStatTypes::OutboundRTP, PixelStreamingStatNames::AvgSendDelay, CaptureToSendMs)
946   Объявляет — double TransmissionTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
947   Записывает в ReportToTransmitJSON значение FString::Printf( TEXT("{ \"ReceiptTimeMs\": %.2f, \"EncodeMs\": %.2f, \"CaptureToSendMs\": %.2f, \"TransmissionTimeMs\": %.2f }"), ReceiptTimeMs, EncodeMs, CaptureToSendMs, TransmissionTimeMs)
954 Иначе
956   Объявляет — double TransmissionTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
957   Записывает в ReportToTransmitJSON значение FString::Printf( TEXT("{ \"ReceiptTimeMs\": %.2f, \"EncodeMs\": \"Pixel Streaming stats are disabled\", \"CaptureToSendMs\": \"Pixel Streaming stats are disabled\", \"TransmissionTimeMs\": %.2f }"), ReceiptTimeMs, TransmissionTimeMs)
963 Если (const FPlayerContext* PlayerContext = Players->Find(PlayerId))
965   Если (PlayerContext->DataChannel)
967     Вызывает PlayerContext->DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("LatencyTest")->GetID(), ReportToTransmitJSON)
```

<a id="sym-463867"></a>

## UE::PixelStreaming::FStreamer::ShouldPeerGenerateFrames

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 973 · function

```
bool UE::PixelStreaming::FStreamer::ShouldPeerGenerateFrames(FPixelStreamingPlayerId PlayerId) const
```

AST · строки 973–1008

```
975 Если (const FPlayerContext* PlayerContext = Players->Find(PlayerId))
977   Объявляет — EPixelStreamingCodec Codec = PlayerContext->PeerConnection->GetNegotiatedVideoCodec();
981   Если (Codec == EPixelStreamingCodec::Invalid)
983     Вызывает UE_LOGF(LogPixelStreaming, Log, "Was unable to extract a negotiated video codec from the SDP falling back to -PixelStreamingEncoderCodec")
984     Записывает в Codec значение Settings::GetSelectedCodec()
988   Если (PlayerId == INVALID_PLAYER_ID)
990     Возвращает false
993   Выбор ветви — switch (Codec)
995     Ветка EPixelStreamingCodec::H264
996     Ветка EPixelStreamingCodec::AV1
997       Возвращает (PlayerId == QualityControllingId || PlayerId == SFUPlayerId)
998     Ветка EPixelStreamingCodec::VP8
999     Ветка EPixelStreamingCodec::VP9
1000       Возвращает true
1001     Ветка default
1003       Вызывает checkNoEntry()
1004       Выходит из ближайшего цикла или switch — break;
1007 Возвращает false
```

<a id="sym-463868"></a>

## UE::PixelStreaming::FStreamer::HandleSetQualityControllerRequest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 1010 · function

```
void UE::PixelStreaming::FStreamer::HandleSetQualityControllerRequest(const FPixelStreamingPlayerId & PlayerId)
```

AST · строки 1010–1031

```
1012 Объявляет — const Settings::EQualityControllerMode QualityControlMode = static_cast<Settings::EQualityControllerMode>( Settings::CVarPixelStreamingQualityControllerMode.GetValueOnAnyThread() );
1015 Вызывает UE_LOGF(LogPixelStreaming, Verbose, "Player %ls has requested quality control through the data channel.", *PlayerId)
1017 Выбор ветви — switch (QualityControlMode)
1019   Ветка Settings::GrantAllRequested
1019     Вызывает SetQualityController(PlayerId)
1019     Выходит из ближайшего цикла или switch — break;
1020   Ветка Settings::GrantOnlyFirst
1021     Если (QualityControllingId == INVALID_PLAYER_ID || QualityControllingId == PlayerId)
1023       Вызывает SetQualityController(PlayerId)
1025     Иначе
1027       Вызывает UE_LOGF(LogPixelStreaming, Verbose, "Dropped quality control request from player %ls.", *PlayerId)
1029     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-463869"></a>

## UE::PixelStreaming::FStreamer::SetQualityController

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 1033 · function

```
void UE::PixelStreaming::FStreamer::SetQualityController(FPixelStreamingPlayerId PlayerId)
```

AST · строки 1033–1047

```
1035 Записывает в QualityControllingId значение PlayerId
1036 Вызывает Players->Apply([this](FPixelStreamingPlayerId DataPlayerId, FPlayerContext& PlayerContext) { if (PlayerContext.DataChannel) { const uint8 IsController = DataPlayerId == QualityControllingId ? 1 : 0; PlayerContext.DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("QualityControlOwnership")->GetID(), IsController); } })
1043 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
1045   Вызывает Delegates->OnQualityControllerChangedNative.Broadcast(StreamerId, QualityControllingId)
```

<a id="sym-463870"></a>

## UE::PixelStreaming::FStreamer::SetQualityController::__anon1d3dbcf91a02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 1036 · function

```
UE::PixelStreaming::FStreamer::SetQualityController::__anon1d3dbcf91a02(FPixelStreamingPlayerId DataPlayerId, FPlayerContext& PlayerContext)
```

Лямбда AST · строки 1036–1042

```
1036 Захват лямбды — [this]
1037 Если (PlayerContext.DataChannel)
1039   Объявляет — const uint8 IsController = DataPlayerId == QualityControllingId ? 1 : 0;
1040   Вызывает PlayerContext.DataChannel->SendMessage(FPixelStreamingInputProtocol::FromStreamerProtocol.Find("QualityControlOwnership")->GetID(), IsController)
```

<a id="sym-463871"></a>

## UE::PixelStreaming::FStreamer::TriggerMouseLeave

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 1049 · function

```
void UE::PixelStreaming::FStreamer::TriggerMouseLeave(FString InStreamerId)
```

AST · строки 1049–1079

```
1051 Если (!IsEngineExitRequested() && StreamerId == InStreamerId)
1055   Объявляет — const auto MouseLeaveFunction = [this]() { TArray<uint8> EmptyArray; TFunction<void(FString, FMemoryReader)> MouseLeaveHandler = InputHandler->FindMessageHandler("MouseLeave"); MouseLeaveHandler("", FMemoryReader(EmptyArray)); };
1062   Если (IsInGameThread())
1064     Вызывает MouseLeaveFunction()
1066   Иначе
1068     Объявляет — TWeakPtr<FStreamer> WeakStreamer = AsShared();
1069     Вызывает AsyncTask(ENamedThreads::GameThread, [this, MouseLeaveFunction, WeakStreamer]() { if (!WeakStreamer.IsValid()) { return; } MouseLeaveFunction(); })
```

<a id="sym-463872"></a>

## UE::PixelStreaming::FStreamer::TriggerMouseLeave::__anon1d3dbcf91b02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 1056 · function

```
UE::PixelStreaming::FStreamer::TriggerMouseLeave::__anon1d3dbcf91b02()
```

Лямбда AST · строки 1056–1060

```
1055 Захват лямбды — [this]
1057 Объявляет — TArray<uint8> EmptyArray;
1058 Объявляет — TFunction<void(FString, FMemoryReader)> MouseLeaveHandler = InputHandler->FindMessageHandler("MouseLeave");
1059 Вызывает MouseLeaveHandler("", FMemoryReader(EmptyArray))
```

<a id="sym-463873"></a>

## UE::PixelStreaming::FStreamer::TriggerMouseLeave::__anon1d3dbcf91c02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.cpp, строка 1069 · function

```
UE::PixelStreaming::FStreamer::TriggerMouseLeave::__anon1d3dbcf91c02()
```

Лямбда AST · строки 1069–1076

```
1069 Захват лямбды — [this, MouseLeaveFunction, WeakStreamer]
1070 Если (!WeakStreamer.IsValid())
1072   Завершает вызов без значения
1075 Вызывает MouseLeaveFunction()
```

<a id="sym-463874"></a>

## UE::PixelStreaming::FStreamer::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 26 · prototype

```
TSharedPtr<FStreamer> UE::PixelStreaming::FStreamer::Create(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463779)

<a id="sym-463875"></a>

## UE::PixelStreaming::FStreamer::~FStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 27 · prototype

```
UE::PixelStreaming::FStreamer::~FStreamer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463782)

<a id="sym-463876"></a>

## UE::PixelStreaming::FStreamer::SetStreamFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 29 · prototype

```
void UE::PixelStreaming::FStreamer::SetStreamFPS(int32 InFramesPerSecond)
```

[Разбор связанной реализации](symbols-0464.md#sym-463785)

<a id="sym-463877"></a>

## UE::PixelStreaming::FStreamer::GetStreamFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 30 · prototype

```
int32 UE::PixelStreaming::FStreamer::GetStreamFPS()
```

[Разбор связанной реализации](symbols-0464.md#sym-463786)

<a id="sym-463878"></a>

## UE::PixelStreaming::FStreamer::SetCoupleFramerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 31 · prototype

```
void UE::PixelStreaming::FStreamer::SetCoupleFramerate(bool bCouple)
```

[Разбор связанной реализации](symbols-0464.md#sym-463787)

<a id="sym-463879"></a>

## UE::PixelStreaming::FStreamer::SetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 33 · prototype

```
void UE::PixelStreaming::FStreamer::SetVideoInput(TSharedPtr<FPixelStreamingVideoInput> Input)
```

[Разбор связанной реализации](symbols-0464.md#sym-463788)

<a id="sym-463880"></a>

## UE::PixelStreaming::FStreamer::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 34 · prototype

```
TWeakPtr<FPixelStreamingVideoInput> UE::PixelStreaming::FStreamer::GetVideoInput()
```

[Разбор связанной реализации](symbols-0464.md#sym-463791)

<a id="sym-463881"></a>

## UE::PixelStreaming::FStreamer::SetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 35 · prototype

```
void UE::PixelStreaming::FStreamer::SetTargetViewport(TWeakPtr<SViewport> InTargetViewport)
```

[Разбор связанной реализации](symbols-0464.md#sym-463792)

<a id="sym-463882"></a>

## UE::PixelStreaming::FStreamer::GetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 36 · prototype

```
TWeakPtr<SViewport> UE::PixelStreaming::FStreamer::GetTargetViewport()
```

[Разбор связанной реализации](symbols-0464.md#sym-463793)

<a id="sym-463883"></a>

## UE::PixelStreaming::FStreamer::SetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 37 · prototype

```
void UE::PixelStreaming::FStreamer::SetTargetWindow(TWeakPtr<SWindow> InTargetWindow)
```

[Разбор связанной реализации](symbols-0464.md#sym-463794)

<a id="sym-463884"></a>

## UE::PixelStreaming::FStreamer::GetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 38 · prototype

```
TWeakPtr<SWindow> UE::PixelStreaming::FStreamer::GetTargetWindow()
```

[Разбор связанной реализации](symbols-0464.md#sym-463795)

<a id="sym-463885"></a>

## UE::PixelStreaming::FStreamer::SetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 39 · prototype

```
void UE::PixelStreaming::FStreamer::SetTargetScreenRect(TWeakPtr<FIntRect> InTargetScreenRect)
```

[Разбор связанной реализации](symbols-0464.md#sym-463796)

<a id="sym-463886"></a>

## UE::PixelStreaming::FStreamer::GetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 40 · prototype

```
TWeakPtr<FIntRect> UE::PixelStreaming::FStreamer::GetTargetScreenRect()
```

[Разбор связанной реализации](symbols-0464.md#sym-463797)

<a id="sym-463887"></a>

## UE::PixelStreaming::FStreamer::GetSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 42 · prototype

```
TWeakPtr<IPixelStreamingSignallingConnection> UE::PixelStreaming::FStreamer::GetSignallingConnection()
```

[Разбор связанной реализации](symbols-0464.md#sym-463798)

<a id="sym-463888"></a>

## UE::PixelStreaming::FStreamer::SetSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 43 · prototype

```
void UE::PixelStreaming::FStreamer::SetSignallingConnection(TSharedPtr<IPixelStreamingSignallingConnection> InSignallingConnection)
```

[Разбор связанной реализации](symbols-0464.md#sym-463799)

<a id="sym-463889"></a>

## UE::PixelStreaming::FStreamer::GetSignallingConnectionObserver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 44 · prototype

```
TWeakPtr<IPixelStreamingSignallingConnectionObserver> UE::PixelStreaming::FStreamer::GetSignallingConnectionObserver()
```

[Разбор связанной реализации](symbols-0464.md#sym-463800)

<a id="sym-463890"></a>

## UE::PixelStreaming::FStreamer::SetSignallingServerURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 45 · prototype

```
void UE::PixelStreaming::FStreamer::SetSignallingServerURL(const FString & InSignallingServerURL)
```

[Разбор связанной реализации](symbols-0464.md#sym-463801)

<a id="sym-463891"></a>

## UE::PixelStreaming::FStreamer::GetSignallingServerURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 46 · prototype

```
FString UE::PixelStreaming::FStreamer::GetSignallingServerURL()
```

[Разбор связанной реализации](symbols-0464.md#sym-463802)

<a id="sym-463892"></a>

## UE::PixelStreaming::FStreamer::GetId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 47 · function

```
FString UE::PixelStreaming::FStreamer::GetId()
```

AST · строки 47–47

```
47 Возвращает StreamerId
```

<a id="sym-463893"></a>

## UE::PixelStreaming::FStreamer::IsSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 48 · prototype

```
bool UE::PixelStreaming::FStreamer::IsSignallingConnected()
```

[Разбор связанной реализации](symbols-0464.md#sym-463803)

<a id="sym-463894"></a>

## UE::PixelStreaming::FStreamer::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 49 · prototype

```
void UE::PixelStreaming::FStreamer::StartStreaming()
```

[Разбор связанной реализации](symbols-0464.md#sym-463804)

<a id="sym-463895"></a>

## UE::PixelStreaming::FStreamer::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 50 · prototype

```
void UE::PixelStreaming::FStreamer::StopStreaming()
```

[Разбор связанной реализации](symbols-0464.md#sym-463805)

<a id="sym-463896"></a>

## UE::PixelStreaming::FStreamer::IsStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 51 · function

```
bool UE::PixelStreaming::FStreamer::IsStreaming() const
```

AST · строки 51–51

```
51 Возвращает bStreamingStarted
```

<a id="sym-463897"></a>

## UE::PixelStreaming::FStreamer::OnPreConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 53 · prototype

```
FPreConnectionEvent & UE::PixelStreaming::FStreamer::OnPreConnection()
```

[Разбор связанной реализации](symbols-0464.md#sym-463806)

<a id="sym-463898"></a>

## UE::PixelStreaming::FStreamer::OnStreamingStarted

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 54 · prototype

```
FStreamingStartedEvent & UE::PixelStreaming::FStreamer::OnStreamingStarted()
```

[Разбор связанной реализации](symbols-0464.md#sym-463807)

<a id="sym-463899"></a>

## UE::PixelStreaming::FStreamer::OnStreamingStopped

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 55 · prototype

```
FStreamingStoppedEvent & UE::PixelStreaming::FStreamer::OnStreamingStopped()
```

[Разбор связанной реализации](symbols-0464.md#sym-463808)

<a id="sym-463900"></a>

## UE::PixelStreaming::FStreamer::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 57 · prototype

```
void UE::PixelStreaming::FStreamer::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-0464.md#sym-463809)

<a id="sym-463901"></a>

## UE::PixelStreaming::FStreamer::PushFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 58 · prototype

```
void UE::PixelStreaming::FStreamer::PushFrame()
```

[Разбор связанной реализации](symbols-0464.md#sym-463810)

<a id="sym-463902"></a>

## UE::PixelStreaming::FStreamer::FreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 60 · prototype

```
void UE::PixelStreaming::FStreamer::FreezeStream(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0464.md#sym-463811)

<a id="sym-463903"></a>

## UE::PixelStreaming::FStreamer::UnfreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 61 · prototype

```
void UE::PixelStreaming::FStreamer::UnfreezeStream()
```

[Разбор связанной реализации](symbols-0464.md#sym-463812)

<a id="sym-463904"></a>

## UE::PixelStreaming::FStreamer::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 63 · prototype

```
void UE::PixelStreaming::FStreamer::SendPlayerMessage(uint8 Type,const FString & Descriptor)
```

[Разбор связанной реализации](symbols-0464.md#sym-463813)

<a id="sym-463905"></a>

## UE::PixelStreaming::FStreamer::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 64 · prototype

```
void UE::PixelStreaming::FStreamer::SendPlayerMessage(FPixelStreamingPlayerId PlayerId,uint8 Type,const FString & Descriptor)
```

[Разбор связанной реализации](symbols-0464.md#sym-463815)

<a id="sym-463906"></a>

## UE::PixelStreaming::FStreamer::SendFileData

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 65 · prototype

```
void UE::PixelStreaming::FStreamer::SendFileData(const TArray64<uint8> & ByteData,FString & MimeType,FString & FileExtension)
```

[Разбор связанной реализации](symbols-0464.md#sym-463816)

<a id="sym-463907"></a>

## UE::PixelStreaming::FStreamer::KickPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 66 · prototype

```
void UE::PixelStreaming::FStreamer::KickPlayer(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463818)

<a id="sym-463908"></a>

## UE::PixelStreaming::FStreamer::SetPlayerLayerPreference

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 67 · prototype

```
void UE::PixelStreaming::FStreamer::SetPlayerLayerPreference(FPixelStreamingPlayerId PlayerId,int SpatialLayerId,int TemporalLayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463819)

<a id="sym-463909"></a>

## UE::PixelStreaming::FStreamer::GetConnectedPlayers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 68 · prototype

```
TArray<FPixelStreamingPlayerId> UE::PixelStreaming::FStreamer::GetConnectedPlayers()
```

[Разбор связанной реализации](symbols-0464.md#sym-463820)

<a id="sym-463910"></a>

## UE::PixelStreaming::FStreamer::SetInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 70 · function

```
void UE::PixelStreaming::FStreamer::SetInputHandler(TSharedPtr<IPixelStreamingInputHandler> InInputHandler)
```

Выполняет присваивание InputHandler из InInputHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в InputHandler значение InInputHandler
```

<a id="sym-463911"></a>

## UE::PixelStreaming::FStreamer::GetInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 71 · function

```
TWeakPtr<IPixelStreamingInputHandler> UE::PixelStreaming::FStreamer::GetInputHandler()
```

AST · строки 71–71

```
71 Возвращает InputHandler
```

<a id="sym-463912"></a>

## UE::PixelStreaming::FStreamer::SetInputHandlerType

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 72 · prototype

```
void UE::PixelStreaming::FStreamer::SetInputHandlerType(EPixelStreamingInputType InputType)
```

[Разбор связанной реализации](symbols-0464.md#sym-463822)

<a id="sym-463913"></a>

## UE::PixelStreaming::FStreamer::GetPeerAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 74 · prototype

```
IPixelStreamingAudioSink * UE::PixelStreaming::FStreamer::GetPeerAudioSink(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463823)

<a id="sym-463914"></a>

## UE::PixelStreaming::FStreamer::GetUnlistenedAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 75 · prototype

```
IPixelStreamingAudioSink * UE::PixelStreaming::FStreamer::GetUnlistenedAudioSink()
```

[Разбор связанной реализации](symbols-0464.md#sym-463824)

<a id="sym-463915"></a>

## UE::PixelStreaming::FStreamer::CreateAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 76 · prototype

```
TSharedPtr<IPixelStreamingAudioInput> UE::PixelStreaming::FStreamer::CreateAudioInput()
```

[Разбор связанной реализации](symbols-0464.md#sym-463826)

<a id="sym-463916"></a>

## UE::PixelStreaming::FStreamer::RemoveAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 77 · prototype

```
void UE::PixelStreaming::FStreamer::RemoveAudioInput(TSharedPtr<IPixelStreamingAudioInput> AudioInput)
```

[Разбор связанной реализации](symbols-0464.md#sym-463827)

<a id="sym-463917"></a>

## UE::PixelStreaming::FStreamer::SetConfigOption

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 79 · prototype

```
void UE::PixelStreaming::FStreamer::SetConfigOption(const FName & OptionName,const FString & Value)
```

[Разбор связанной реализации](symbols-0464.md#sym-463828)

<a id="sym-463918"></a>

## UE::PixelStreaming::FStreamer::GetConfigOption

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 80 · prototype

```
bool UE::PixelStreaming::FStreamer::GetConfigOption(const FName & OptionName,FString & OutValue)
```

[Разбор связанной реализации](symbols-0464.md#sym-463829)

<a id="sym-463919"></a>

## UE::PixelStreaming::FStreamer::AddPlayerConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 83 · prototype

```
void UE::PixelStreaming::FStreamer::AddPlayerConfig(TSharedRef<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0464.md#sym-463830)

Комментарий исходника

```
TODO(Luke) hook this back up so that the Engine can change how the interface is working browser side
```

<a id="sym-463920"></a>

## UE::PixelStreaming::FStreamer::PlayerRequestsBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 85 · prototype

```
void UE::PixelStreaming::FStreamer::PlayerRequestsBitrate(FPixelStreamingPlayerId PlayerId,int MinBitrate,int MaxBitrate)
```

[Разбор связанной реализации](symbols-0464.md#sym-463831)

<a id="sym-463921"></a>

## UE::PixelStreaming::FStreamer::RefreshStreamBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 87 · prototype

```
void UE::PixelStreaming::FStreamer::RefreshStreamBitrate()
```

[Разбор связанной реализации](symbols-0464.md#sym-463832)

<a id="sym-463922"></a>

## UE::PixelStreaming::FStreamer::ForEachPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 89 · prototype

```
void UE::PixelStreaming::FStreamer::ForEachPlayer(const TFunction<void (FPixelStreamingPlayerId,FPlayerContext)> & Func)
```

[Разбор связанной реализации](symbols-0464.md#sym-463834)

<a id="sym-463923"></a>

## UE::PixelStreaming::FStreamer::FStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 92 · prototype

```
UE::PixelStreaming::FStreamer::FStreamer(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463780)

<a id="sym-463924"></a>

## UE::PixelStreaming::FStreamer::CreateSession

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 94 · prototype

```
bool UE::PixelStreaming::FStreamer::CreateSession(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463835)

<a id="sym-463925"></a>

## UE::PixelStreaming::FStreamer::AddStreams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 95 · prototype

```
void UE::PixelStreaming::FStreamer::AddStreams(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463838)

<a id="sym-463926"></a>

## UE::PixelStreaming::FStreamer::OnProtocolUpdated

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 98 · prototype

```
void UE::PixelStreaming::FStreamer::OnProtocolUpdated()
```

[Разбор связанной реализации](symbols-0464.md#sym-463783)

Комментарий исходника

```
own methods
```

<a id="sym-463927"></a>

## UE::PixelStreaming::FStreamer::ConsumeStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 99 · prototype

```
void UE::PixelStreaming::FStreamer::ConsumeStats(FPixelStreamingPlayerId PlayerId,FName StatName,float StatValue)
```

[Разбор связанной реализации](symbols-0464.md#sym-463843)

<a id="sym-463928"></a>

## UE::PixelStreaming::FStreamer::OnOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 100 · prototype

```
void UE::PixelStreaming::FStreamer::OnOffer(FPixelStreamingPlayerId PlayerId,const FString & Sdp)
```

[Разбор связанной реализации](symbols-0464.md#sym-463844)

<a id="sym-463929"></a>

## UE::PixelStreaming::FStreamer::OnAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 101 · prototype

```
void UE::PixelStreaming::FStreamer::OnAnswer(FPixelStreamingPlayerId PlayerId,const FString & Sdp)
```

[Разбор связанной реализации](symbols-0464.md#sym-463848)

<a id="sym-463930"></a>

## UE::PixelStreaming::FStreamer::OnPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 102 · prototype

```
void UE::PixelStreaming::FStreamer::OnPlayerConnected(FPixelStreamingPlayerId PlayerId,const FPixelStreamingPlayerConfig & PlayerConfig,bool bSendOffer)
```

[Разбор связанной реализации](symbols-0464.md#sym-463840)

<a id="sym-463931"></a>

## UE::PixelStreaming::FStreamer::DeletePlayerSession

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 103 · prototype

```
void UE::PixelStreaming::FStreamer::DeletePlayerSession(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463851)

<a id="sym-463932"></a>

## UE::PixelStreaming::FStreamer::DeleteAllPlayerSessions

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 104 · prototype

```
void UE::PixelStreaming::FStreamer::DeleteAllPlayerSessions()
```

[Разбор связанной реализации](symbols-0464.md#sym-463853)

<a id="sym-463933"></a>

## UE::PixelStreaming::FStreamer::AddNewDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 105 · prototype

```
void UE::PixelStreaming::FStreamer::AddNewDataChannel(FPixelStreamingPlayerId PlayerId,TSharedPtr<FPixelStreamingDataChannel> NewChannel)
```

[Разбор связанной реализации](symbols-0464.md#sym-463854)

<a id="sym-463934"></a>

## UE::PixelStreaming::FStreamer::OnDataChannelOpen

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 106 · prototype

```
void UE::PixelStreaming::FStreamer::OnDataChannelOpen(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463858)

<a id="sym-463935"></a>

## UE::PixelStreaming::FStreamer::OnDataChannelClosed

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 107 · prototype

```
void UE::PixelStreaming::FStreamer::OnDataChannelClosed(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463859)

<a id="sym-463936"></a>

## UE::PixelStreaming::FStreamer::OnDataChannelMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 108 · prototype

```
void UE::PixelStreaming::FStreamer::OnDataChannelMessage(FPixelStreamingPlayerId PlayerId,uint8 Type,const webrtc::DataBuffer & RawBuffer)
```

[Разбор связанной реализации](symbols-0464.md#sym-463861)

<a id="sym-463937"></a>

## UE::PixelStreaming::FStreamer::SendInitialSettings

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 109 · prototype

```
void UE::PixelStreaming::FStreamer::SendInitialSettings(FPixelStreamingPlayerId PlayerId) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463862)

<a id="sym-463938"></a>

## UE::PixelStreaming::FStreamer::SendProtocol

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 110 · prototype

```
void UE::PixelStreaming::FStreamer::SendProtocol(FPixelStreamingPlayerId PlayerId) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463863)

<a id="sym-463939"></a>

## UE::PixelStreaming::FStreamer::SendPeerControllerMessages

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 111 · prototype

```
void UE::PixelStreaming::FStreamer::SendPeerControllerMessages(FPixelStreamingPlayerId PlayerId) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463864)

<a id="sym-463940"></a>

## UE::PixelStreaming::FStreamer::SendLatencyReport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 112 · prototype

```
void UE::PixelStreaming::FStreamer::SendLatencyReport(FPixelStreamingPlayerId PlayerId) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463865)

<a id="sym-463941"></a>

## UE::PixelStreaming::FStreamer::ShouldPeerGenerateFrames

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 113 · prototype

```
bool UE::PixelStreaming::FStreamer::ShouldPeerGenerateFrames(FPixelStreamingPlayerId PlayerId) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463867)

<a id="sym-463942"></a>

## UE::PixelStreaming::FStreamer::HandleSetQualityControllerRequest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 115 · prototype

```
void UE::PixelStreaming::FStreamer::HandleSetQualityControllerRequest(const FPixelStreamingPlayerId & PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463868)

<a id="sym-463943"></a>

## UE::PixelStreaming::FStreamer::SetQualityController

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 116 · prototype

```
void UE::PixelStreaming::FStreamer::SetQualityController(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463869)

<a id="sym-463944"></a>

## UE::PixelStreaming::FStreamer::TriggerMouseLeave

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Streamer.h, строка 117 · prototype

```
void UE::PixelStreaming::FStreamer::TriggerMouseLeave(FString InStreamerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463871)

<a id="sym-463945"></a>

## UE::PixelStreaming::FAudioSendRecvTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/AudioDirectionTest.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioSendRecvTest,"System.Plugins.PixelStreaming.FAudioSendRecvTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FAudioSendRecvTest::RunTest(const FString & Parameters)
```

AST · строки 12–19

```
14 Вызывает SetDisableTransmitAudio(false)
15 Вызывает SetDisableReceiveAudio(false)
16 Вызывает DoDirectionTest(cricket::MediaType::MEDIA_TYPE_AUDIO, webrtc::RtpTransceiverDirection::kSendRecv)
18 Возвращает true
```

<a id="sym-463946"></a>

## UE::PixelStreaming::FAudioSendOnlyTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/AudioDirectionTest.cpp, строка 22 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioSendOnlyTest,"System.Plugins.PixelStreaming.FAudioSendOnlyTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FAudioSendOnlyTest::RunTest(const FString & Parameters)
```

AST · строки 22–29

```
24 Вызывает SetDisableTransmitAudio(false)
25 Вызывает SetDisableReceiveAudio(true)
26 Вызывает DoDirectionTest(cricket::MediaType::MEDIA_TYPE_AUDIO, webrtc::RtpTransceiverDirection::kSendOnly)
28 Возвращает true
```

<a id="sym-463947"></a>

## UE::PixelStreaming::FAudioRecvOnlyTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/AudioDirectionTest.cpp, строка 32 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioRecvOnlyTest,"System.Plugins.PixelStreaming.FAudioRecvOnlyTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FAudioRecvOnlyTest::RunTest(const FString & Parameters)
```

AST · строки 32–39

```
34 Вызывает SetDisableTransmitAudio(true)
35 Вызывает SetDisableReceiveAudio(false)
36 Вызывает DoDirectionTest(cricket::MediaType::MEDIA_TYPE_AUDIO, webrtc::RtpTransceiverDirection::kRecvOnly)
38 Возвращает true
```

<a id="sym-463948"></a>

## UE::PixelStreaming::FAudioInactiveTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/AudioDirectionTest.cpp, строка 42 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioInactiveTest,"System.Plugins.PixelStreaming.FAudioInactiveTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FAudioInactiveTest::RunTest(const FString & Parameters)
```

AST · строки 42–49

```
44 Вызывает SetDisableTransmitAudio(true)
45 Вызывает SetDisableReceiveAudio(true)
46 Вызывает DoDirectionTest(cricket::MediaType::MEDIA_TYPE_AUDIO, webrtc::RtpTransceiverDirection::kInactive)
48 Возвращает true
```

<a id="sym-463949"></a>

## __anon88846aec0111::DoFrameReceiveTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/CodecUtils.h, строка 14 · function

```
void __anon88846aec0111::DoFrameReceiveTest()
```

AST с фрагментами · строки 14–46

```
16 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
17 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
19 Объявляет — FMockVideoFrameConfig FrameConfig = { 128 /*Width*/, 128 /*Height*/, 255 /*Y*/, 137 /*U*/, 216 /*V*/ };
21 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
23 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = CreateStreamer(StreamerPort);
24 Объявляет — TSharedPtr<FPixelStreamingVideoInputI420> VideoInput = MakeShared<FPixelStreamingVideoInputI420>();
25 Вызывает Streamer->SetVideoInput(VideoInput)
27 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer(FMockPlayer::EMode::AcceptOffers);
28 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = MakeShared<FMockVideoSink>();
29 Записывает в Player->VideoSink значение VideoSink
31 Вызывает Streamer->StartStreaming()
33 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FConnectPlayerAfterStreamerConnectedOrTimeout(5.0, Streamer, Player, PlayerPort))
34 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForPlayerConnectedOrTimeout(5.0, Player, PlayerPort))
35 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForICEConnectedOrTimeout(5.0, Player))
38 Цикл — for(int i = 0; i < 30; i++)
40   Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FSendSolidColorFrame(VideoInput, FrameConfig))
41   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitSeconds(0.033))
44 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForFrameReceived(5.0, VideoSink, FrameConfig))
45 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupAll(SignallingServer, Streamer, Player))
```

<a id="sym-463950"></a>

## __anon88846aec0111::DoFrameResizeMultipleTimesTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/CodecUtils.h, строка 48 · function

```
void __anon88846aec0111::DoFrameResizeMultipleTimesTest()
```

AST с фрагментами · строки 48–86

```
50 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
51 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
53 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
55 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = CreateStreamer(StreamerPort);
56 Объявляет — TSharedPtr<FPixelStreamingVideoInputI420> VideoInput = MakeShared<FPixelStreamingVideoInputI420>();
57 Вызывает Streamer->SetVideoInput(VideoInput)
59 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer(FMockPlayer::EMode::AcceptOffers);
60 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = MakeShared<FMockVideoSink>();
61 Записывает в Player->VideoSink значение VideoSink
64 Вызывает Streamer->SetCoupleFramerate(true)
65 Вызывает Streamer->StartStreaming()
67 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FConnectPlayerAfterStreamerConnectedOrTimeout(5.0, Streamer, Player, PlayerPort))
68 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForPlayerConnectedOrTimeout(5.0, Player, PlayerPort))
69 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForICEConnectedOrTimeout(5.0, Player))
71 Цикл — for (int Res = 2; Res < 512; Res *= 2)
73   Объявляет — FMockVideoFrameConfig FrameConfig = { Res /*Width*/, Res /*Height*/, 255 /*Y*/, 0 /*U*/, 255 /*V*/ };
76   Цикл — for(int i = 0; i < 30; i++)
78     Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FSendSolidColorFrame(VideoInput, FrameConfig))
79     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitSeconds(0.033))
82   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForFrameReceived(5.0, VideoSink, FrameConfig))
85 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupAll(SignallingServer, Streamer, Player))
```

<a id="sym-463951"></a>

## UE::PixelStreaming::FDataChannelEchoTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/DataChannelTest.cpp, строка 18 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDataChannelEchoTest,"System.Plugins.PixelStreaming.FDataChannelEchoTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FDataChannelEchoTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 18–61

```
21 Вызывает SetCodec(EPixelStreamingCodec::VP8, false /*bUseComputeShader*/)
23 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
24 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
26 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
28 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = CreateStreamer(StreamerPort);
29 Объявляет — TSharedPtr<FPixelStreamingVideoInputI420> VideoInput = MakeShared<FPixelStreamingVideoInputI420>();
30 Вызывает Streamer->SetVideoInput(VideoInput)
32 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer(FMockPlayer::EMode::AcceptOffers);
33 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = MakeShared<FMockVideoSink>();
34 Записывает в Player->VideoSink значение VideoSink
36 Объявляет — uint8 ToStreamerEchoId = FPixelStreamingInputProtocol::ToStreamerProtocol.Find("TestEcho")->GetID();
37 Объявляет — uint8 FromStreamerEchoId = FPixelStreamingInputProtocol::FromStreamerProtocol.Find("TestEcho")->GetID();
38 Объявляет — FString EchoContent = TEXT("EchoTest");
40 Объявляет — TSharedPtr<bool> bComplete = MakeShared<bool>(false);
41 Объявляет — TFunction<void(uint8, const webrtc::DataBuffer&)> Callback = [this, bComplete, FromStreamerEchoId, EchoContent](uint8 Type, const webrtc::DataBuffer& RawBuffer) { if (Type == FromStreamerEchoId) { *bComplete.Get() = true; const size_t DescriptorSize = (RawBuffer.data.size() - 1) / sizeof(TCHAR); const TCHAR* DescPtr = reinterpret_cast<const TCHAR*>(RawBuffer.data.data() + 1); const FString Message = FString::ConstructFromPtrSize(DescPtr, DescriptorSize); TestTrue(FString::Printf(TEXT("Received echo (%s) != sent echo (%s)."), *Message, *EchoContent), Message == EchoContent); } };
52 Вызывает Streamer->StartStreaming()
54 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FConnectPlayerAfterStreamerConnectedOrTimeout(5.0, Streamer, Player, PlayerPort))
55 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForPlayerConnectedOrTimeout(5.0, Player, PlayerPort))
56 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelOrTimeout(5.0, Player))
57 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FSendDataChannelMessageToStreamer(Player, ToStreamerEchoId, EchoContent))
58 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelMessageOrTimeout(15.0, Player, Callback, bComplete))
59 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupAll(SignallingServer, Streamer, Player))
60 Возвращает true
```

<a id="sym-463952"></a>

## UE::PixelStreaming::FDataChannelEchoTest::RunTest::__anon173e9f4b0102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/DataChannelTest.cpp, строка 41 · function

```
UE::PixelStreaming::FDataChannelEchoTest::RunTest::__anon173e9f4b0102(uint8 Type, const webrtc::DataBuffer& RawBuffer)
```

Лямбда AST · строки 41–50

```
41 Захват лямбды — [this, bComplete, FromStreamerEchoId, EchoContent]
42 Если (Type == FromStreamerEchoId)
44   Записывает в *bComplete.Get() значение true
45   Объявляет — const size_t DescriptorSize = (RawBuffer.data.size() - 1) / sizeof(TCHAR);
46   Объявляет — const TCHAR* DescPtr = reinterpret_cast<const TCHAR*>(RawBuffer.data.data() + 1);
47   Объявляет — const FString Message = FString::ConstructFromPtrSize(DescPtr, DescriptorSize);
48   Вызывает TestTrue(FString::Printf(TEXT("Received echo (%s) != sent echo (%s)."), *Message, *EchoContent), Message == EchoContent)
```

<a id="sym-463953"></a>

## __anon5adcffaf0111::DoDirectionTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/DirectionUtils.h, строка 14 · function

```
void __anon5adcffaf0111::DoDirectionTest(cricket::MediaType ExpectedMediaType,webrtc::RtpTransceiverDirection ExpectedDirection)
```

AST с фрагментами · строки 14–40

```
16 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
17 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
19 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
21 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = CreateStreamer(StreamerPort);
22 Объявляет — TSharedPtr<FPixelStreamingVideoInputI420> VideoInput = MakeShared<FPixelStreamingVideoInputI420>();
23 Вызывает Streamer->SetVideoInput(VideoInput)
25 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer(FMockPlayer::EMode::AcceptOffers);
26 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = MakeShared<FMockVideoSink>();
27 Записывает в Player->VideoSink значение VideoSink
29 Вызывает Streamer->StartStreaming()
31 Объявляет — const TFunction<bool(rtc::scoped_refptr<webrtc::RtpTransceiverInterface>)> CheckFunc = [ExpectedMediaType, ExpectedDirection](rtc::scoped_refptr<webrtc::RtpTransceiverInterface> Transceiver) { return ((Transceiver->media_type() == ExpectedMediaType) && (Transceiver->direction() == ExpectedDirection)); };
35 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FConnectPlayerAfterStreamerConnectedOrTimeout(5.0, Streamer, Player, PlayerPort))
36 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForPlayerConnectedOrTimeout(5.0, Player, PlayerPort))
37 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForICEConnectedOrTimeout(5.0, Player))
38 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCheckTransceivers(Streamer, CheckFunc))
39 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupAll(SignallingServer, Streamer, Player))
```

<a id="sym-463954"></a>

## __anon5adcffaf0111::DoDirectionTest::__anon5adcffaf0202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/DirectionUtils.h, строка 31 · function

```
__anon5adcffaf0111::DoDirectionTest::__anon5adcffaf0202(rtc::scoped_refptr<webrtc::RtpTransceiverInterface> Transceiver)
```

Лямбда AST · строки 31–33

```
31 Захват лямбды — [ExpectedMediaType, ExpectedDirection]
32 Возвращает ((Transceiver->media_type() == ExpectedMediaType) && (Transceiver->direction() == ExpectedDirection))
```

<a id="sym-463955"></a>

## UE::PixelStreaming::DoHandShake

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/HandshakeTest.cpp, строка 12 · function

```
void UE::PixelStreaming::DoHandShake(FAutomationTestBase * ParentTest,FMockPlayer::EMode PlayerOfferMode,bool bUseLegacySignallingServer)
```

AST с фрагментами · строки 12–34

```
15 Вызывает SetCodec(EPixelStreamingCodec::VP8, false /*bUseComputeShader*/)
17 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
18 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
20 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> OutSignallingServer = bUseLegacySignallingServer ? CreateLegacySignallingServer(StreamerPort, PlayerPort) : CreateSignallingServer(StreamerPort, PlayerPort);
21 Объявляет — TSharedPtr<IPixelStreamingStreamer> OutStreamer = CreateStreamer(StreamerPort);
22 Объявляет — TSharedPtr<FMockPlayer> OutPlayer = CreatePlayer(PlayerOfferMode);
24 Вызывает OutPlayer->OnConnectionEstablished.AddLambda([ParentTest, OutPlayer]() { ParentTest->TestTrue(TEXT("Expected streamer and peer to establish RTC connection when streamer offered first."), OutPlayer->Completed); })
28 Вызывает OutStreamer->StartStreaming()
30 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FConnectPlayerAfterStreamerConnectedOrTimeout(5.0, OutStreamer, OutPlayer, PlayerPort))
31 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForPlayerConnectedOrTimeout(5.0, OutPlayer, PlayerPort))
32 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForICEConnectedOrTimeout(5.0, OutPlayer))
33 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupAll(OutSignallingServer, OutStreamer, OutPlayer))
```

<a id="sym-463956"></a>

## UE::PixelStreaming::DoHandShake::__anond7c9b0bf0102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/HandshakeTest.cpp, строка 24 · function

```
UE::PixelStreaming::DoHandShake::__anond7c9b0bf0102()
```

Лямбда AST · строки 24–26

```
24 Захват лямбды — [ParentTest, OutPlayer]
25 Вызывает ParentTest->TestTrue(TEXT("Expected streamer and peer to establish RTC connection when streamer offered first."), OutPlayer->Completed)
```

<a id="sym-463957"></a>

## UE::PixelStreaming::FHandshakeTestStreamerOffer::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/HandshakeTest.cpp, строка 37 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHandshakeTestStreamerOffer,"System.Plugins.PixelStreaming.HandshakeStreamerOffer",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FHandshakeTestStreamerOffer::RunTest(const FString & Parameters)
```

AST · строки 37–41

```
39 Вызывает DoHandShake(this, FMockPlayer::EMode::AcceptOffers, false /*bUseLegacySignallingServer*/)
40 Возвращает true
```

<a id="sym-463958"></a>

## UE::PixelStreaming::FHandshakeTestPlayerOffer::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/HandshakeTest.cpp, строка 44 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHandshakeTestPlayerOffer,"System.Plugins.PixelStreaming.HandshakePlayerOffer",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FHandshakeTestPlayerOffer::RunTest(const FString & Parameters)
```

AST · строки 44–48

```
46 Вызывает DoHandShake(this, FMockPlayer::EMode::CreateOffers, false /*bUseLegacySignallingServer*/)
47 Возвращает true
```

<a id="sym-463959"></a>

## UE::PixelStreaming::FLegacyHandshakeTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/HandshakeTest.cpp, строка 51 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLegacyHandshakeTest,"System.Plugins.PixelStreaming.LegacyHandshake",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FLegacyHandshakeTest::RunTest(const FString & Parameters)
```

AST · строки 51–57

```
55 Вызывает DoHandShake(this, FMockPlayer::EMode::CreateOffers, true /*bUseLegacySignallingServer*/)
56 Возвращает true
```

<a id="sym-463960"></a>

## UE::PixelStreaming::FMockVideoSink::HasReceivedFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 32 · function

```
bool UE::PixelStreaming::FMockVideoSink::HasReceivedFrame() const
```

AST · строки 32–32

```
32 Возвращает bReceivedFrame
```

<a id="sym-463961"></a>

## UE::PixelStreaming::FMockVideoSink::ResetReceivedFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 33 · function

```
void UE::PixelStreaming::FMockVideoSink::ResetReceivedFrame()
```

AST · строки 33–39

```
35 Записывает в bReceivedFrame значение false
36 Записывает в ReceivedBuffer значение nullptr
37 Записывает в ReceivedHeight значение 0
38 Записывает в ReceivedWidth значение 0
```

<a id="sym-463962"></a>

## UE::PixelStreaming::FMockVideoSink::GetReceivedBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 40 · function

```
rtc::scoped_refptr<webrtc::VideoFrameBuffer> UE::PixelStreaming::FMockVideoSink::GetReceivedBuffer()
```

AST · строки 40–40

```
40 Возвращает ReceivedBuffer
```

<a id="sym-463963"></a>

## UE::PixelStreaming::FMockVideoSink::GetReceivedWidth

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 41 · function

```
int UE::PixelStreaming::FMockVideoSink::GetReceivedWidth()
```

AST · строки 41–41

```
41 Возвращает ReceivedWidth
```

<a id="sym-463964"></a>

## UE::PixelStreaming::FMockVideoSink::GetReceivedHeight

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 42 · function

```
int UE::PixelStreaming::FMockVideoSink::GetReceivedHeight()
```

AST · строки 42–42

```
42 Возвращает ReceivedHeight
```

<a id="sym-463965"></a>

## UE::PixelStreaming::FMockVideoSink::OnFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 45 · function

```
void UE::PixelStreaming::FMockVideoSink::OnFrame(const webrtc::VideoFrame & Frame)
```

AST · строки 45–57

```
47 Если (!bReceivedFrame)
49   Записывает в bReceivedFrame значение true
50   Записывает в ReceivedBuffer значение Frame.video_frame_buffer()
51   Записывает в ReceivedWidth значение Frame.width()
52   Записывает в ReceivedHeight значение Frame.height()
54   Вызывает OnFrameReceived.Broadcast(Frame)
56 Завершает вызов без значения
```

<a id="sym-463966"></a>

## UE::PixelStreaming::FMockVideoSink::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 60 · prototype

```
UE::PixelStreaming::FMockVideoSink::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFrameReceived,const webrtc::VideoFrame &)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFrameReceived,const webrtc::VideoFrame &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-463967"></a>

## UE::PixelStreaming::FMockPlayer::~FMockPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 73 · function

```
UE::PixelStreaming::FMockPlayer::~FMockPlayer()
```

AST · строки 73–80

```
75 Вызывает Disconnect(TEXT("Mock player being destroyed"))
77 Вызывает UE::PixelStreaming::DoOnGameThread([]() { Settings::CVarPixelStreamingSuppressICECandidateErrors->Set(false, ECVF_SetByCode); })
```

<a id="sym-463968"></a>

## UE::PixelStreaming::FMockPlayer::~FMockPlayer::__anon5f4a77740102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 77 · function

```
UE::PixelStreaming::FMockPlayer::~FMockPlayer::__anon5f4a77740102()
```

Лямбда AST · строки 77–79

```
77 Захват лямбды — []
78 Вызывает Settings::CVarPixelStreamingSuppressICECandidateErrors->Set(false, ECVF_SetByCode)
```

<a id="sym-463969"></a>

## UE::PixelStreaming::FMockPlayer::SetMode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 89 · function

```
void UE::PixelStreaming::FMockPlayer::SetMode(EMode InMode)
```

Выполняет присваивание Mode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в Mode значение InMode
```

<a id="sym-463970"></a>

## UE::PixelStreaming::FMockPlayer::Connect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 91 · function

```
void UE::PixelStreaming::FMockPlayer::Connect(int Port)
```

AST · строки 91–99

```
93 Объявляет — FString Url = FString::Printf(TEXT("ws://127.0.0.1:%d"), Port);
94 Если (Mode == EMode::CreateOffers)
96   Обновляет Url операцией += с "/?OfferToReceive=true"
98 Вызывает SignallingServerConnection->TryConnect(Url)
```

<a id="sym-463971"></a>

## UE::PixelStreaming::FMockPlayer::Disconnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 101 · function

```
void UE::PixelStreaming::FMockPlayer::Disconnect(FString Reason)
```

Передаёт управление SignallingServerConnection->Disconnect с аргументами Reason. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает SignallingServerConnection->Disconnect(Reason)
```

<a id="sym-463972"></a>

## UE::PixelStreaming::FMockPlayer::IsSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 106 · function

```
bool UE::PixelStreaming::FMockPlayer::IsSignallingConnected()
```

Возвращает результат SignallingServerConnection->IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает SignallingServerConnection->IsConnected()
```

<a id="sym-463973"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 111 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingConnected()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-463974"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 115 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingDisconnected(int32 StatusCode,const FString & Reason,bool bWasClean)
```

AST · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-463975"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 119 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingError(const FString & ErrorMsg)
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-463976"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 123 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingConfig(const webrtc::PeerConnectionInterface::RTCConfiguration & Config)
```

AST · строки 123–170

```
125 Записывает в PeerConnection значение FPixelStreamingPeerConnection::Create(Config)
127 Вызывает PeerConnection->OnEmitIceCandidate.AddLambda([this](const webrtc::IceCandidateInterface* Candidate) { SignallingServerConnection->SendIceCandidate(*Candidate); })
131 Вызывает PeerConnection->OnNewDataChannel.AddLambda([this](TSharedPtr<FPixelStreamingDataChannel> NewChannel) { UE_LOGF(LogPixelStreaming, Log, "Player OnNewDataChannel"); DataChannel = NewChannel; DataChannel->OnMessageReceived.AddLambda([this](uint8 Type, const webrtc::DataBuffer& RawBuffer) { OnMessageReceived.Broadcast(Type, RawBuffer); }); HaveDataChannel = true; })
142 Вызывает PeerConnection->OnIceStateChanged.AddLambda([this](webrtc::PeerConnectionInterface::IceConnectionState NewState) { UE_LOGF(LogPixelStreaming, Log, "Player OnIceStateChanged: %ls", UE::PixelStreaming::ToString(NewState)); if (NewState == webrtc::PeerConnectionInterface::IceConnectionState::kIceConnectionConnected) { Completed = true; OnConnectionEstablished.Broadcast(); } })
151 Если (VideoSink)
153   Вызывает PeerConnection->SetVideoSink(VideoSink.Get())
156 Если (Mode == EMode::CreateOffers)
158   Вызывает PeerConnection->CreateOffer( FPixelStreamingPeerConnection::EReceiveMediaOption::All, [this](const webrtc::SessionDescriptionInterface* SDP) { SignallingServerConnection->SendOffer(*SDP); }, [](const FString& Error) { })
166 Иначе
166   Если (Mode == EMode::AcceptOffers)
168     Вызывает SignallingServerConnection->RequestStreamerList()
```

<a id="sym-463977"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 127 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740202(const webrtc::IceCandidateInterface* Candidate)
```

Лямбда AST · строки 127–129

```
127 Захват лямбды — [this]
128 Вызывает SignallingServerConnection->SendIceCandidate(*Candidate)
```

<a id="sym-463978"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 131 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740302(TSharedPtr<FPixelStreamingDataChannel> NewChannel)
```

Лямбда AST · строки 131–140

```
131 Захват лямбды — [this]
132 Вызывает UE_LOGF(LogPixelStreaming, Log, "Player OnNewDataChannel")
133 Записывает в DataChannel значение NewChannel
135 Вызывает DataChannel->OnMessageReceived.AddLambda([this](uint8 Type, const webrtc::DataBuffer& RawBuffer) { OnMessageReceived.Broadcast(Type, RawBuffer); })
139 Записывает в HaveDataChannel значение true
```

<a id="sym-463979"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740302::__anon5f4a77740402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 135 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740302::__anon5f4a77740402(uint8 Type, const webrtc::DataBuffer& RawBuffer)
```

Лямбда AST · строки 135–137

```
135 Захват лямбды — [this]
136 Вызывает OnMessageReceived.Broadcast(Type, RawBuffer)
```

<a id="sym-463980"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 142 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740502(webrtc::PeerConnectionInterface::IceConnectionState NewState)
```

Лямбда AST · строки 142–149

```
142 Захват лямбды — [this]
143 Вызывает UE_LOGF(LogPixelStreaming, Log, "Player OnIceStateChanged: %ls", UE::PixelStreaming::ToString(NewState))
144 Если (NewState == webrtc::PeerConnectionInterface::IceConnectionState::kIceConnectionConnected)
146   Записывает в Completed значение true
147   Вызывает OnConnectionEstablished.Broadcast()
```

<a id="sym-463981"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740602

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 160 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740602(const webrtc::SessionDescriptionInterface* SDP)
```

Лямбда AST · строки 160–162

```
160 Захват лямбды — [this]
161 Вызывает SignallingServerConnection->SendOffer(*SDP)
```

<a id="sym-463982"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740702

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 163 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingConfig::__anon5f4a77740702(const FString& Error)
```

Лямбда AST · строки 163–164

```
163 Захват лямбды — []
163 Пустое тело функции.
```

<a id="sym-463983"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 172 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription(webrtc::SdpType Type,const FString & Sdp)
```

AST · строки 172–197

```
174 Если (Type == webrtc::SdpType::kOffer && Mode == EMode::AcceptOffers)
176   Объявляет — const auto OnFailure = [](const FString& Error) { // fail };
179   Объявляет — const auto OnSuccess = [this, &OnFailure]() { const auto OnSuccess = [this](const webrtc::SessionDescriptionInterface* Sdp) { SignallingServerConnection->SendAnswer(*Sdp); }; PeerConnection->CreateAnswer(FPixelStreamingPeerConnection::EReceiveMediaOption::All, OnSuccess, OnFailure); };
185   Вызывает PeerConnection->ReceiveOffer(Sdp, OnSuccess, OnFailure)
187 Иначе
187   Если (Type == webrtc::SdpType::kAnswer && Mode == EMode::CreateOffers)
189     Объявляет — const auto OnFailure = [](const FString& Error) { // fail };
192     Объявляет — const auto OnSuccess = []() { // nothing };
195     Вызывает PeerConnection->ReceiveAnswer(Sdp, OnSuccess, OnFailure)
```

<a id="sym-463984"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription::__anon5f4a77740802

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 176 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription::__anon5f4a77740802(const FString& Error)
```

Лямбда AST · строки 176–178

```
176 Захват лямбды — []
176 Пустое тело функции.
```

<a id="sym-463985"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription::__anon5f4a77740902

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 179 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription::__anon5f4a77740902()
```

Лямбда AST · строки 179–184

```
179 Захват лямбды — [this, &OnFailure]
180 Объявляет — const auto OnSuccess = [this](const webrtc::SessionDescriptionInterface* Sdp) { SignallingServerConnection->SendAnswer(*Sdp); };
183 Вызывает PeerConnection->CreateAnswer(FPixelStreamingPeerConnection::EReceiveMediaOption::All, OnSuccess, OnFailure)
```

<a id="sym-463986"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription::__anon5f4a77740902::__anon5f4a77740a02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 180 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription::__anon5f4a77740902::__anon5f4a77740a02(const webrtc::SessionDescriptionInterface* Sdp)
```

Лямбда AST · строки 180–182

```
180 Захват лямбды — [this]
181 Вызывает SignallingServerConnection->SendAnswer(*Sdp)
```

<a id="sym-463987"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription::__anon5f4a77740b02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 189 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription::__anon5f4a77740b02(const FString& Error)
```

Лямбда AST · строки 189–191

```
189 Захват лямбды — []
189 Пустое тело функции.
```

<a id="sym-463988"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription::__anon5f4a77740c02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 192 · function

```
UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription::__anon5f4a77740c02()
```

Лямбда AST · строки 192–194

```
192 Захват лямбды — []
192 Пустое тело функции.
```

<a id="sym-463989"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 199 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingRemoteIceCandidate(const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

Передаёт управление PeerConnection->AddRemoteIceCandidate с аргументами SdpMid, SdpMLineIndex, Sdp. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает PeerConnection->AddRemoteIceCandidate(SdpMid, SdpMLineIndex, Sdp)
```

<a id="sym-463990"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingPlayerCount

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 204 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingPlayerCount(uint32 Count)
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-463991"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 205 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingPeerDataChannels(int32 SendStreamId,int32 RecvStreamId)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-463992"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 206 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingSessionDescription(FPixelStreamingPlayerId PlayerId,webrtc::SdpType Type,const FString & Sdp)
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-463993"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 207 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingRemoteIceCandidate(FPixelStreamingPlayerId PlayerId,const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-463994"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 208 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingPlayerConnected(FPixelStreamingPlayerId PlayerId,const FPixelStreamingPlayerConfig & PlayerConfig,bool bSendOffer)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-463995"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingPlayerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 209 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingPlayerDisconnected(FPixelStreamingPlayerId PlayerId)
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-463996"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingSFUPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 210 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingSFUPeerDataChannels(FPixelStreamingPlayerId SFUId,FPixelStreamingPlayerId PlayerId,int32 SendStreamId,int32 RecvStreamId)
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-463997"></a>

## UE::PixelStreaming::FMockPlayer::OnSignallingStreamerList

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 211 · function

```
void UE::PixelStreaming::FMockPlayer::OnSignallingStreamerList(const TArray<FString> & StreamerList)
```

AST · строки 211–219

```
213 Если (StreamerList.Num() != 1)
215   Вызывает UE_LOGF(LogPixelStreaming, Error, "Invalid number streamers connected (%d). Expected just one!", StreamerList.Num())
218 Вызывает SignallingServerConnection->SendSubscribe(StreamerList[0])
```

<a id="sym-463998"></a>

## UE::PixelStreaming::FMockPlayer::OnPlayerRequestsBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 220 · function

```
void UE::PixelStreaming::FMockPlayer::OnPlayerRequestsBitrate(FPixelStreamingPlayerId PlayerId,int MinBitrate,int MaxBitrate)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-463999"></a>

## UE::PixelStreaming::FMockPlayer::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 222 · prototype

```
UE::PixelStreaming::FMockPlayer::DECLARE_MULTICAST_DELEGATE(FOnConnectionEstablished)
```

Явное объявление · строки 222–222

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConnectionEstablished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-464000"></a>

## UE::PixelStreaming::FMockPlayer::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MockPlayer.h, строка 225 · prototype

```
UE::PixelStreaming::FMockPlayer::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMessageReceived,uint8,const webrtc::DataBuffer &)
```

Явное объявление · строки 225–225

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMessageReceived,uint8,const webrtc::DataBuffer &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

