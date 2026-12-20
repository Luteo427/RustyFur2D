# Записи 206001–207000

[По модулям](README.md) · [Предыдущий том](symbols-0206.md) · [Следующий том](symbols-0208.md)

<a id="sym-206001"></a>

## NaluRewriter::AnnexBBufferReader::SeekToNextNaluOfType

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 721 · function

```
bool NaluRewriter::AnnexBBufferReader::SeekToNextNaluOfType(UE::AVCodecCore::H265::ENaluType type)
```

Границы Ctags · строки 721–737

```
723 Цикл — for (; offset_; ++offset_)
725   Если (offset_->payload_size < 1)
727     Переходит к следующей итерации — continue;
730   Если (ParseH265NaluType(*(start_ + offset_->payload_start_offset)) == type)
732     Возвращает true
736 Возвращает false
```

<a id="sym-206002"></a>

## NaluRewriter::AnnexBBufferReader::ParseH264NaluType

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 739 · function

```
H264::ENaluType NaluRewriter::AnnexBBufferReader::ParseH264NaluType(uint8 data)
```

Границы Ctags · строки 739–741

```
740 Возвращает static_cast<UE::AVCodecCore::H264::ENaluType>(data & 0x1F)
```

<a id="sym-206003"></a>

## NaluRewriter::AnnexBBufferReader::ParseH265NaluType

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 743 · function

```
UE::AVCodecCore::H265::ENaluType NaluRewriter::AnnexBBufferReader::ParseH265NaluType(uint8 data)
```

Границы Ctags · строки 743–745

```
744 Возвращает static_cast<UE::AVCodecCore::H265::ENaluType>((data & 0x7E) >> 1)
```

<a id="sym-206004"></a>

## NaluRewriter::AvccBufferWriter::AvccBufferWriter

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 747 · function

```
NaluRewriter::AvccBufferWriter::AvccBufferWriter(uint8 * const avcc_buffer,size_t length)
```

Передаёт управление check с аргументами avcc_buffer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 747–751

```
750 Вызывает check(avcc_buffer)
```

<a id="sym-206005"></a>

## NaluRewriter::AvccBufferWriter::WriteNalu

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 753 · function

```
bool NaluRewriter::AvccBufferWriter::WriteNalu(const uint8 * data,size_t data_size)
```

Границы Ctags · строки 753–769

```
756 Если (data_size + kAvccHeaderByteSize > BytesRemaining())
758   Возвращает false
762 Объявляет — uint32_t big_endian_length = CFSwapInt32HostToBig(data_size);
763 Вызывает memcpy(start_ + offset_, &big_endian_length, sizeof(big_endian_length))
764 Обновляет offset_ операцией += с sizeof(big_endian_length)
766 Вызывает memcpy(start_ + offset_, data, data_size)
767 Обновляет offset_ операцией += с data_size
768 Возвращает true
```

<a id="sym-206006"></a>

## NaluRewriter::AvccBufferWriter::BytesRemaining

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 771 · function

```
size_t NaluRewriter::AvccBufferWriter::BytesRemaining() const
```

Границы Ctags · строки 771–774

```
773 Возвращает length_ - offset_
```

<a id="sym-206007"></a>

## VTSessionHelpers::CFStringToString

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/VTSessionHelpers.cpp, строка 6 · function

```
FString VTSessionHelpers::CFStringToString(const CFStringRef CfString)
```

AST · строки 6–20

```
9 Объявляет — size_t BufferSize = CFStringGetMaximumSizeForEncoding(CFStringGetLength(CfString), kCFStringEncodingUTF8) + 1;
11 Объявляет — TUniquePtr<char[]> Buffer(new char[BufferSize]);
12 Если (CFStringGetCString(CfString, Buffer.Get(), BufferSize, kCFStringEncodingUTF8))
15   Объявляет — FString String(Buffer.Get());
16   Возвращает String
19 Возвращает ""
```

<a id="sym-206008"></a>

## VTSessionHelpers::SetVTSessionProperty

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/VTSessionHelpers.cpp, строка 22 · function

```
void VTSessionHelpers::SetVTSessionProperty(VTSessionRef Session,CFStringRef Key,int32_t Value)
```

AST · строки 22–31

```
23 Объявляет — CFNumberRef Num = CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt32Type, &Value);
24 Объявляет — OSStatus Status = VTSessionSetProperty(Session, Key, Num);
25 Вызывает CFRelease(Num)
26 Если (Status != 0)
28   Объявляет — FString KeyString = CFStringToString(Key);
29   Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("VTSessionSetProperty failed to set: %s to %d"), *KeyString, Value), TEXT("VT"), Status)
```

<a id="sym-206009"></a>

## VTSessionHelpers::SetVTSessionProperty

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/VTSessionHelpers.cpp, строка 33 · function

```
void VTSessionHelpers::SetVTSessionProperty(VTSessionRef Session,CFStringRef Key,bool Value)
```

AST · строки 33–42

```
35 Объявляет — CFBooleanRef Bool = (Value) ? kCFBooleanTrue : kCFBooleanFalse;
36 Объявляет — OSStatus Status = VTSessionSetProperty(Session, Key, Bool);
37 Если (Status != 0)
39   Объявляет — FString KeyString = CFStringToString(Key);
40   Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("VTSessionSetProperty failed to set: %s to %d"), *KeyString, Value), TEXT("VT"), Status)
```

<a id="sym-206010"></a>

## VTSessionHelpers::SetVTSessionProperty

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/VTSessionHelpers.cpp, строка 44 · function

```
void VTSessionHelpers::SetVTSessionProperty(VTSessionRef Session,CFStringRef Key,CFStringRef Value)
```

AST · строки 44–53

```
46 Объявляет — OSStatus Status = VTSessionSetProperty(Session, Key, Value);
47 Если (Status != 0)
49   Объявляет — FString KeyString = CFStringToString(Key);
50   Объявляет — FString ValueString = CFStringToString(Value);
51   Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("VTSessionSetProperty failed to set: %s to %s"), *KeyString, *ValueString), TEXT("VT"), Status)
```

<a id="sym-206011"></a>

## FVT::FVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/VT.h, строка 20 · prototype

```
FVT::FVT()
```

[Разбор связанной реализации](symbols-0206.md#sym-205947)

<a id="sym-206012"></a>

## FVT::IsValid

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/VT.h, строка 22 · prototype

```
bool FVT::IsValid() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205948)

<a id="sym-206014"></a>

## FVideoDecoderConfigVT::ConvertFormat

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 16 · prototype

```
TAVResult<OSType> FVideoDecoderConfigVT::ConvertFormat(EVideoFormat const & Format)
```

[Разбор связанной реализации](symbols-0206.md#sym-205958)

<a id="sym-206015"></a>

## FVideoDecoderConfigVT::FVideoDecoderConfigVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 22 · function

```
FVideoDecoderConfigVT::FVideoDecoderConfigVT()
```

AST · строки 22–26

```
23 Инициализирует — : FAVConfig()
24 Пустое тело функции.
```

<a id="sym-206016"></a>

## FVideoDecoderConfigVT::~FVideoDecoderConfigVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 28 · function

```
FVideoDecoderConfigVT::~FVideoDecoderConfigVT()
```

Передаёт управление SetVideoFormat с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает SetVideoFormat(nullptr)
```

<a id="sym-206017"></a>

## FVideoDecoderConfigVT::FVideoDecoderConfigVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 33 · function

```
FVideoDecoderConfigVT::FVideoDecoderConfigVT(FVideoDecoderConfigVT const & Other)
```

AST · строки 33–40

```
35 Записывает в *this значение Other
36 Если (VideoFormat)
38   Вызывает CFRetain(VideoFormat)
```

<a id="sym-206018"></a>

## FVideoDecoderConfigVT::SetVideoFormat

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 42 · function

```
void FVideoDecoderConfigVT::SetVideoFormat(CMVideoFormatDescriptionRef Format)
```

AST · строки 42–60

```
44 Если (VideoFormat == Format)
46   Завершает вызов без значения
49 Если (VideoFormat)
51   Вызывает CFRelease(VideoFormat)
52   Записывает в VideoFormat значение nullptr
55 Записывает в VideoFormat значение Format
56 Если (VideoFormat)
58   Вызывает CFRetain(VideoFormat)
```

<a id="sym-206019"></a>

## FVideoDecoderConfigVT::operator =

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 62 · function

```
FVideoDecoderConfigVT & FVideoDecoderConfigVT::operator =(FVideoDecoderConfigVT const & Other)
```

Границы Ctags · строки 62–71

```
64 Вызывает FMemory::Memcpy(*this, Other)
65 Если (VideoFormat)
67   Вызывает CFRetain(VideoFormat)
70 Возвращает *this
```

<a id="sym-206020"></a>

## FVideoDecoderConfigVT::operator ==

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 73 · function

```
bool FVideoDecoderConfigVT::operator ==(FVideoDecoderConfigVT const & Other) const
```

AST · строки 73–77

```
75 Возвращает this->Codec == Other.Codec && CMFormatDescriptionEqual(this->VideoFormat, Other.VideoFormat)
```

<a id="sym-206021"></a>

## FVideoDecoderConfigVT::operator !=

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 79 · function

```
bool FVideoDecoderConfigVT::operator !=(FVideoDecoderConfigVT const & Other) const
```

AST · строки 79–82

```
81 Возвращает !(*this == Other)
```

<a id="sym-206022"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 86 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigVT & OutConfig,struct FVideoDecoderConfig const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-206023"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 89 · prototype

```
FAVResult FAVExtension::TransformConfig(struct FVideoDecoderConfig & OutConfig,FVideoDecoderConfigVT const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-206024"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 92 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigVT & OutConfig,struct FVideoDecoderConfigH264 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-206025"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 95 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigVT & OutConfig,struct FVideoDecoderConfigH265 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-206026"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigVT.h, строка 98 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigVT & OutConfig,struct FVideoDecoderConfigVP9 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-206028"></a>

## FVideoDecoderVT::DecodeParams::DecodeParams

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 35 · function

```
FVideoDecoderVT::DecodeParams::DecodeParams()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-206029"></a>

## FVideoDecoderVT::DecodeParams::DecodeParams

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 36 · function

```
FVideoDecoderVT::DecodeParams::DecodeParams(CMTime Timestamp)
```

AST · строки 36–37

```
37 Инициализирует — : Timestamp(Timestamp)
37 Пустое тело функции.
```

<a id="sym-206030"></a>

## FVideoDecoderVT::FFrame::FFrame

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 45 · function

```
FVideoDecoderVT::FFrame::FFrame()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-206031"></a>

## FVideoDecoderVT::FFrame::FFrame

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 47 · function

```
FVideoDecoderVT::FFrame::FFrame(CVPixelBufferRef InImageBuffer,CMTime InTimestamp,CMTime InDuration)
```

AST · строки 47–54

```
48 Инициализирует — : ImageBuffer(InImageBuffer), Timestamp(InTimestamp), Duration(InDuration)
50 Если (ImageBuffer)
52   Вызывает CVPixelBufferRetain(ImageBuffer)
```

<a id="sym-206032"></a>

## FVideoDecoderVT::FFrame::~FFrame

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 56 · function

```
FVideoDecoderVT::FFrame::~FFrame()
```

AST · строки 56–62

```
58 Если (ImageBuffer)
60   Вызывает CVPixelBufferRelease(ImageBuffer)
```

<a id="sym-206033"></a>

## FVideoDecoderVT::FVideoDecoderVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 72 · prototype

```
FVideoDecoderVT::FVideoDecoderVT()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206034"></a>

## FVideoDecoderVT::IsOpen

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 75 · prototype

```
bool FVideoDecoderVT::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205966)

<a id="sym-206035"></a>

## FVideoDecoderVT::Open

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 76 · prototype

```
FAVResult FVideoDecoderVT::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205967)

<a id="sym-206036"></a>

## FVideoDecoderVT::Close

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 77 · prototype

```
void FVideoDecoderVT::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205968)

<a id="sym-206037"></a>

## FVideoDecoderVT::DestroyDecompressionSession

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 78 · prototype

```
void FVideoDecoderVT::DestroyDecompressionSession()
```

[Разбор связанной реализации](symbols-0206.md#sym-205969)

<a id="sym-206038"></a>

## FVideoDecoderVT::ConfigureDecompressionSession

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 79 · prototype

```
void FVideoDecoderVT::ConfigureDecompressionSession()
```

[Разбор связанной реализации](symbols-0206.md#sym-205970)

<a id="sym-206039"></a>

## FVideoDecoderVT::IsInitialized

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 81 · prototype

```
bool FVideoDecoderVT::IsInitialized() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205971)

<a id="sym-206040"></a>

## FVideoDecoderVT::ApplyConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 83 · prototype

```
FAVResult FVideoDecoderVT::ApplyConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205972)

<a id="sym-206041"></a>

## FVideoDecoderVT::ReceiveFrame

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 85 · prototype

```
FAVResult FVideoDecoderVT::ReceiveFrame(TResolvableVideoResource<FVideoResourceMetal> & InOutResource)
```

[Разбор связанной реализации](symbols-0206.md#sym-205974)

<a id="sym-206042"></a>

## FVideoDecoderVT::HandleFrame

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 86 · prototype

```
FAVResult FVideoDecoderVT::HandleFrame(void * Params,OSStatus Status,VTDecodeInfoFlags InfoFlags,CVImageBufferRef ImageBuffer,CMTime Timestamp,CMTime Duration)
```

[Разбор связанной реализации](symbols-0206.md#sym-205975)

<a id="sym-206043"></a>

## FVideoDecoderVT::SendPacket

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 88 · prototype

```
FAVResult FVideoDecoderVT::SendPacket(FVideoPacket const & Packet)
```

[Разбор связанной реализации](symbols-0206.md#sym-205973)

<a id="sym-206044"></a>

## Internal::VTDecompressionOutputCallback

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Decoders/VideoDecoderVT.h, строка 93 · prototype

```
void Internal::VTDecompressionOutputCallback(void * Decoder,void * Params,OSStatus Status,VTDecodeInfoFlags InfoFlags,CVImageBufferRef ImageBuffer,CMTime Timestamp,CMTime Duration)
```

[Разбор связанной реализации](symbols-0206.md#sym-205964)

<a id="sym-206045"></a>

## FVideoEncoderConfigVT::ConvertFormat

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 16 · prototype

```
TAVResult<OSType> FVideoEncoderConfigVT::ConvertFormat(EVideoFormat const & Format)
```

[Разбор связанной реализации](symbols-0206.md#sym-205977)

<a id="sym-206046"></a>

## FVideoEncoderConfigVT::FVideoEncoderConfigVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 34 · function

```
FVideoEncoderConfigVT::FVideoEncoderConfigVT()
```

AST · строки 34–38

```
35 Инициализирует — : FAVConfig()
36 Пустое тело функции.
```

<a id="sym-206047"></a>

## FVideoEncoderConfigVT::FVideoEncoderConfigVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 40 · function

```
FVideoEncoderConfigVT::FVideoEncoderConfigVT(FVideoEncoderConfigVT const & Other)
```

AST · строки 40–43

```
42 Записывает в *this значение Other
```

<a id="sym-206048"></a>

## FVideoEncoderConfigVT::operator =

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 45 · function

```
FVideoEncoderConfigVT & FVideoEncoderConfigVT::operator =(FVideoEncoderConfigVT const & Other)
```

Границы Ctags · строки 45–50

```
47 Вызывает FMemory::Memcpy(*this, Other)
49 Возвращает *this
```

<a id="sym-206049"></a>

## FVideoEncoderConfigVT::operator ==

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 52 · function

```
bool FVideoEncoderConfigVT::operator ==(FVideoEncoderConfigVT const & Other) const
```

AST · строки 52–70

```
54 Возвращает this->Width == Other.Width && this->Height == Other.Height && this->Codec == Other.Codec && this->Profile == Other.Profile && this->FrameRate == Other.FrameRate && this->TargetBitrate == Other.TargetBitrate && this->MaxBitrate == Other.MaxBitrate && this->RateControlMode == Other.RateControlMode && this->bFillData == Other.bFillData && this->KeyframeInterval == Other.KeyframeInterval && this->Preset == Other.Preset && this->TargetBitrate == Other.TargetBitrate && this->PixelFormat == Other.PixelFormat && this->EntropyCodingMode == Other.EntropyCodingMode && this->MinQuality == Other.MinQuality && this->MaxQuality == Other.MaxQuality
```

<a id="sym-206050"></a>

## FVideoEncoderConfigVT::operator !=

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 72 · function

```
bool FVideoEncoderConfigVT::operator !=(FVideoEncoderConfigVT const & Other) const
```

AST · строки 72–75

```
74 Возвращает !(*this == Other)
```

<a id="sym-206051"></a>

## FVideoEncoderConfigVT::GetCVPixelFormatType

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 77 · function

```
int64 FVideoEncoderConfigVT::GetCVPixelFormatType() const
```

AST · строки 77–89

```
79 Выбор ветви — switch(this->PixelFormat)
81   Ветка EVideoFormat::BGRA
82     Возвращает kCVPixelFormatType_32BGRA
83   Ветка EVideoFormat::ABGR10
84     Возвращает kCVPixelFormatType_ARGB2101010LEPacked
85   Ветка default
86     Вызывает unimplemented()
87     Возвращает 0
```

<a id="sym-206052"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 93 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigVT & OutConfig,struct FVideoEncoderConfig const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-206053"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 96 · prototype

```
FAVResult FAVExtension::TransformConfig(struct FVideoEncoderConfig & OutConfig,FVideoEncoderConfigVT const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-206054"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 99 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigVT & OutConfig,struct FVideoEncoderConfigH264 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-206055"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigVT.h, строка 102 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigVT & OutConfig,struct FVideoEncoderConfigH265 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-206057"></a>

## TVideoEncoderVT::EncodeParams::EncodeParams

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 43 · function

```
TVideoEncoderVT::EncodeParams::EncodeParams()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-206058"></a>

## TVideoEncoderVT::EncodeParams::EncodeParams

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 44 · function

```
TVideoEncoderVT::EncodeParams::EncodeParams(CMVideoCodecType Codec,CMTime Timestamp)
```

AST · строки 44–45

```
45 Инициализирует — : Codec(Codec), Timestamp(Timestamp)
45 Пустое тело функции.
```

<a id="sym-206059"></a>

## TVideoEncoderVT::TVideoEncoderVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 52 · prototype

```
TVideoEncoderVT::TVideoEncoderVT()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206060"></a>

## TVideoEncoderVT::IsOpen

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 55 · prototype

```
bool TVideoEncoderVT::IsOpen() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206072)

<a id="sym-206061"></a>

## TVideoEncoderVT::Open

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 56 · prototype

```
FAVResult TVideoEncoderVT::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0207.md#sym-206073)

<a id="sym-206062"></a>

## TVideoEncoderVT::Close

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 57 · prototype

```
void TVideoEncoderVT::Close()
```

[Разбор связанной реализации](symbols-0207.md#sym-206074)

<a id="sym-206063"></a>

## TVideoEncoderVT::IsInitialized

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 59 · prototype

```
bool TVideoEncoderVT::IsInitialized() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206075)

<a id="sym-206064"></a>

## TVideoEncoderVT::ApplyConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 61 · prototype

```
FAVResult TVideoEncoderVT::ApplyConfig()
```

[Разбор связанной реализации](symbols-0207.md#sym-206076)

<a id="sym-206065"></a>

## TVideoEncoderVT::ConfigureCompressionSession

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 62 · prototype

```
FAVResult TVideoEncoderVT::ConfigureCompressionSession(FVideoEncoderConfigVT const & Config)
```

[Разбор связанной реализации](symbols-0207.md#sym-206077)

<a id="sym-206066"></a>

## TVideoEncoderVT::SetEncoderBitrate

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 63 · prototype

```
FAVResult TVideoEncoderVT::SetEncoderBitrate(FVideoEncoderConfigVT const & Config)
```

[Разбор связанной реализации](symbols-0207.md#sym-206078)

<a id="sym-206067"></a>

## TVideoEncoderVT::SendFrame

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 65 · prototype

```
FAVResult TVideoEncoderVT::SendFrame(TSharedPtr<FVideoResourceMetal> const & Resource,uint32 Timestamp,bool bForceKeyframe=false)
```

[Разбор связанной реализации](symbols-0207.md#sym-206079)

<a id="sym-206068"></a>

## TVideoEncoderVT::ReceivePacket

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 67 · prototype

```
FAVResult TVideoEncoderVT::ReceivePacket(FVideoPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0207.md#sym-206080)

<a id="sym-206069"></a>

## TVideoEncoderVT::HandlePacket

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 69 · prototype

```
FAVResult TVideoEncoderVT::HandlePacket(void * Params,OSStatus Status,VTEncodeInfoFlags InfoFlags,CMSampleBufferRef & SampleBuffer)
```

[Разбор связанной реализации](symbols-0207.md#sym-206081)

<a id="sym-206070"></a>

## Internal::VTCompressionOutputCallback

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.h, строка 74 · prototype

```
void Internal::VTCompressionOutputCallback(void * Encoder,void * Params,OSStatus Status,VTEncodeInfoFlags InfoFlags,CMSampleBufferRef SampleBuffer)
```

[Разбор связанной реализации](symbols-0206.md#sym-205985)

<a id="sym-206071"></a>

## TVideoEncoderVT::~TVideoEncoderVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 21 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END TVideoEncoderVT::~TVideoEncoderVT()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Close()
```

<a id="sym-206072"></a>

## TVideoEncoderVT::IsOpen

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 27 · function

```
bool TVideoEncoderVT::IsOpen() const
```

AST · строки 27–30

```
29 Возвращает bIsOpen
```

<a id="sym-206073"></a>

## TVideoEncoderVT::Open

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 33 · function

```
FAVResult TVideoEncoderVT::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 33–44

```
35 Вызывает Close()
37 Вызывает TVideoEncoder<TResource, FVideoEncoderConfigVT>::Open(NewDevice, NewInstance)
39 Записывает в FrameCount значение 0
41 Записывает в bIsOpen значение true
43 Возвращает EAVResult::Success
```

<a id="sym-206074"></a>

## TVideoEncoderVT::Close

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 47 · function

```
void TVideoEncoderVT::Close()
```

AST · строки 47–57

```
49 Если (Encoder)
51   Вызывает VTCompressionSessionInvalidate(Encoder)
52   Вызывает CFRelease(Encoder)
53   Записывает в Encoder значение nullptr
56 Записывает в bIsOpen значение false
```

<a id="sym-206075"></a>

## TVideoEncoderVT::IsInitialized

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 60 · function

```
bool TVideoEncoderVT::IsInitialized() const
```

Результат определяет оператор != для левого операнда Encoder и правого операнда nullptr.

AST · строки 60–63

```
62 Возвращает Encoder != nullptr
```

<a id="sym-206076"></a>

## TVideoEncoderVT::ApplyConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 66 · function

```
FAVResult TVideoEncoderVT::ApplyConfig()
```

AST · строки 66–158

```
68 Если (IsOpen())
70   Объявляет — FVideoEncoderConfigVT const &PendingConfig = this->GetPendingConfig();
71   Если (this->AppliedConfig != PendingConfig)
73     Если (IsInitialized())
75       Если (this->AppliedConfig.Width == PendingConfig.Width && this->AppliedConfig.Height == PendingConfig.Height && this->AppliedConfig.Codec == PendingConfig.Codec && this->AppliedConfig.RateControlMode == PendingConfig.RateControlMode && this->AppliedConfig.KeyframeInterval == PendingConfig.KeyframeInterval && this->AppliedConfig.Profile == PendingConfig.Profile && this->AppliedConfig.PixelFormat == PendingConfig.PixelFormat && this->AppliedConfig.EntropyCodingMode == PendingConfig.EntropyCodingMode && this->AppliedConfig.MinQuality == PendingConfig.MinQuality && this->AppliedConfig.MaxQuality == PendingConfig.MaxQuality)
78         Вызывает SetEncoderBitrate(PendingConfig)
80       Иначе
82         Если (Encoder)
84           Вызывает VTCompressionSessionInvalidate(Encoder)
85           Вызывает CFRelease(Encoder)
86           Записывает в Encoder значение nullptr
87           Вызывает FAVResult::Log(EAVResult::Success, TEXT("Re-initializing encoding session"), TEXT("VT"))
92     Если (!IsInitialized())
96       Объявляет — const size_t AttributesSize = 3;
97       Объявляет — CFTypeRef Keys[AttributesSize] = { kCVPixelBufferOpenGLCompatibilityKey, kCVPixelBufferIOSurfacePropertiesKey, kCVPixelBufferPixelFormatTypeKey};
102       Объявляет — CFDictionaryRef IOSurfaceValue = CFDictionaryCreate(kCFAllocatorDefault, nullptr, nullptr, 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
104       Объявляет — int64_t PixelType = PendingConfig.GetCVPixelFormatType();
105       Объявляет — CFNumberRef PixelFormat = CFNumberCreate(nullptr, kCFNumberLongType, &PixelType);
107       Объявляет — CFTypeRef Values[AttributesSize] = {kCFBooleanTrue, IOSurfaceValue, PixelFormat};
108       Объявляет — CFDictionaryRef SourceAttributes = CFDictionaryCreate(kCFAllocatorDefault, Keys, Values, AttributesSize, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
110       Вызывает CONDITIONAL_RELEASE(IOSurfaceValue)
111       Вызывает CONDITIONAL_RELEASE(PixelFormat)
114       Объявляет — const size_t EncoderSpecsSize = 1;
115       Объявляет — CFTypeRef EncoderKeys[EncoderSpecsSize] = { // We want HW acceleration for best latency, if we can't get it then fail creating the session kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder, };
121       Объявляет — CFTypeRef EncoderValues[EncoderSpecsSize] = { kCFBooleanTrue};
125       Объявляет — CFDictionaryRef EncoderSpec = CFDictionaryCreate(kCFAllocatorDefault, EncoderKeys, EncoderValues, EncoderSpecsSize, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
127       Объявляет — OSStatus Result = VTCompressionSessionCreate(kCFAllocatorDefault, PendingConfig.Width, PendingConfig.Height, PendingConfig.Codec, EncoderSpec, SourceAttributes, NULL /* Default Compressed Data Allocator */, Internal::VTCompressionOutputCallback, this, &Encoder);
138       Вызывает CONDITIONAL_RELEASE(SourceAttributes)
139       Вызывает CONDITIONAL_RELEASE(EncoderSpec)
141       Если (Result != 0)
143         Если (Result == kVTInvalidSessionErr)
145           Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Invalid VTCompressionSession. You could be exceeding the maximum resolution supported by VideoToolbox!"), TEXT("VT"))
147         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create VTCompressionSession"), TEXT("VT"), Result)
150       Вызывает ConfigureCompressionSession(PendingConfig)
154   Возвращает TVideoEncoder<TResource, FVideoEncoderConfigVT>::ApplyConfig()
157 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("VT"))
```

<a id="sym-206077"></a>

## TVideoEncoderVT::ConfigureCompressionSession

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 161 · function

```
FAVResult TVideoEncoderVT::ConfigureCompressionSession(FVideoEncoderConfigVT const & Config)
```

AST · строки 161–191

```
163 Вызывает VTSessionHelpers::SetVTSessionProperty(Encoder, kVTCompressionPropertyKey_RealTime, true)
165 Вызывает VTSessionHelpers::SetVTSessionProperty(Encoder, kVTCompressionPropertyKey_ProfileLevel, Config.Profile)
167 Вызывает SetEncoderBitrate(Config)
170 Вызывает VTSessionHelpers::SetVTSessionProperty(Encoder, kVTCompressionPropertyKey_AllowTemporalCompression, true)
173 Вызывает VTSessionHelpers::SetVTSessionProperty(Encoder, kVTCompressionPropertyKey_AllowFrameReordering, false)
175 Вызывает VTSessionHelpers::SetVTSessionProperty(Encoder, kVTCompressionPropertyKey_MaxKeyFrameInterval, (int32_t)Config.KeyframeInterval)
177 Вызывает VTSessionHelpers::SetVTSessionProperty(Encoder, kVTCompressionPropertyKey_MaxKeyFrameIntervalDuration, (Config.KeyframeInterval > 0 ? (int32_t)(Config.KeyframeInterval / Config.FrameRate) : 0))
179 Объявляет — int32_t MinQP = (1.0f - (Config.MaxQuality / 100.0f)) * 51.0f;
180 Вызывает VTSessionHelpers::SetVTSessionProperty(Encoder, kVTCompressionPropertyKey_MinAllowedFrameQP, MinQP)
182 Объявляет — int32_t MaxQP = (1.0f - (Config.MinQuality / 100.0f)) * 51.0f;
183 Вызывает VTSessionHelpers::SetVTSessionProperty(Encoder, kVTCompressionPropertyKey_MaxAllowedFrameQP, MaxQP)
185 Если (Config.Codec == kCMVideoCodecType_H264)
187   Вызывает VTSessionHelpers::SetVTSessionProperty(Encoder, kVTCompressionPropertyKey_H264EntropyMode, Config.EntropyCodingMode)
190 Возвращает EAVResult::Success
```

<a id="sym-206078"></a>

## TVideoEncoderVT::SetEncoderBitrate

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 194 · function

```
FAVResult TVideoEncoderVT::SetEncoderBitrate(FVideoEncoderConfigVT const & Config)
```

AST · строки 194–199

```
196 Вызывает VTSessionHelpers::SetVTSessionProperty(Encoder, kVTCompressionPropertyKey_AverageBitRate, Config.TargetBitrate)
198 Возвращает EAVResult::Success
```

<a id="sym-206079"></a>

## TVideoEncoderVT::SendFrame

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 202 · function

```
FAVResult TVideoEncoderVT::SendFrame(TSharedPtr<FVideoResourceMetal> const & Resource,uint32 Timestamp,bool bForceKeyframe)
```

AST · строки 202–305

```
204 Если (IsOpen())
206   Объявляет — FVideoEncoderConfigVT &PendingConfig = this->EditPendingConfig();
207   Записывает в PendingConfig.PixelFormat значение Resource->GetFormat()
209   Объявляет — FAVResult AVResult = ApplyConfig();
210   Если (AVResult.IsNotSuccess())
212     Возвращает AVResult
215   Если (Resource.IsValid())
217     Объявляет — float TimestampSecs = Timestamp / 1000000.0f;
218     Объявляет — CMTime PresentationTime = CMTimeMakeWithSeconds(TimestampSecs, NSEC_PER_SEC);
219     Объявляет — CFDictionaryRef FrameProperties = nullptr;
220     Если (bForceKeyframe)
222       Объявляет — CFTypeRef Keys[] = {kVTEncodeFrameOptionKey_ForceKeyFrame};
223       Объявляет — CFTypeRef Values[] = {kCFBooleanTrue};
224       Записывает в FrameProperties значение CFDictionaryCreate(kCFAllocatorDefault, Keys, Values, 1, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks)
227     Объявляет — TUniquePtr<EncodeParams> Params = MakeUnique<EncodeParams>();
228     Вызывает Params.Reset(new EncodeParams(PendingConfig.Codec, PresentationTime))
235     Объявляет — CFMutableDictionaryRef SourceAttributes = CFDictionaryCreateMutable(kCFAllocatorDefault, 1, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
236     Вызывает CFDictionarySetValue(SourceAttributes, kCVPixelBufferOpenGLCompatibilityKey, kCFBooleanTrue)
238     Объявляет — CFDictionaryRef IOSurfaceValue = CFDictionaryCreate(kCFAllocatorDefault, nullptr, nullptr, 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
239     Вызывает CFDictionarySetValue(SourceAttributes, kCVPixelBufferIOSurfacePropertiesKey, IOSurfaceValue)
241     Объявляет — int64 PixelType = 0;
242     Выбор ветви — switch(Resource->GetDescriptor().Format)
244       Ветка EVideoFormat::BGRA
245         Записывает в PixelType значение kCVPixelFormatType_32BGRA
246         Выходит из ближайшего цикла или switch — break;
247       Ветка EVideoFormat::ABGR10
248         Записывает в PixelType значение kCVPixelFormatType_ARGB2101010LEPacked
249         Выходит из ближайшего цикла или switch — break;
250       Ветка default
251         Вызывает checkNoEntry()
254     Объявляет — CFNumberRef PixelFormat = CFNumberCreate(nullptr, kCFNumberLongType, &PixelType);
255     Вызывает CFDictionarySetValue(SourceAttributes, kCVPixelBufferPixelFormatTypeKey, PixelFormat)
257     Вызывает CONDITIONAL_RELEASE(IOSurfaceValue)
258     Вызывает CONDITIONAL_RELEASE(PixelFormat)
260     Объявляет — CVPixelBufferRef PixelBuffer;
261     Объявляет — CVReturn Result = CVPixelBufferCreate(kCFAllocatorDefault, Resource->GetDescriptor().Width, Resource->GetDescriptor().Height, PixelType, SourceAttributes, &PixelBuffer);
262     Если (Result != kCVReturnSuccess)
264       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to create CVPixelBufferRef"), TEXT("RHI"), Result)
266     Вызывает CONDITIONAL_RELEASE(SourceAttributes)
268     Записывает в Result значение CVPixelBufferLockBaseAddress(PixelBuffer, 0)
269     Если (Result != kCVReturnSuccess)
271       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to lock base address"), TEXT("RHI"), Result)
275     Вызывает Resource->GetRaw()->getBytes(reinterpret_cast<uint8*>(CVPixelBufferGetBaseAddressOfPlane(PixelBuffer, 0)), CVPixelBufferGetBytesPerRow(PixelBuffer), MTL::Region(0, 0, Resource->GetDescriptor().Width, Resource->GetDescriptor().Height), 0)
276     Вызывает CVPixelBufferUnlockBaseAddress(PixelBuffer, 0)
278     Объявляет — OSStatus Status = VTCompressionSessionEncodeFrame(Encoder, PixelBuffer, PresentationTime, kCMTimeInvalid, FrameProperties, (void *)Params.Release(), NULL);
280     Вызывает CONDITIONAL_RELEASE(FrameProperties)
282     Вызывает CONDITIONAL_RELEASE(PixelBuffer)
284     Если (Status != kCVReturnSuccess)
286       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to encode"), TEXT("VT"), Status)
289     Возвращает EAVResult::Success
291   Иначе
294     Объявляет — OSStatus Status = VTCompressionSessionCompleteFrames(Encoder, kCMTimeInvalid);
295     Если (Status != kCVReturnSuccess)
297       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to flush"), TEXT("VT"), Status)
300     Возвращает EAVResult::Success
304 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("VT"))
```

<a id="sym-206080"></a>

## TVideoEncoderVT::ReceivePacket

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 308 · function

```
FAVResult TVideoEncoderVT::ReceivePacket(FVideoPacket & OutPacket)
```

AST · строки 308–321

```
310 Если (IsOpen())
312   Если (Packets.Dequeue(OutPacket))
314     Возвращает EAVResult::Success
317   Возвращает EAVResult::PendingInput
320 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("VT"))
```

<a id="sym-206081"></a>

## TVideoEncoderVT::HandlePacket

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Encoders/VideoEncoderVT.hpp, строка 324 · function

```
FAVResult TVideoEncoderVT::HandlePacket(void * Params,OSStatus Status,VTEncodeInfoFlags InfoFlags,CMSampleBufferRef & SampleBuffer)
```

AST · строки 324–403

```
326 Если (IsOpen())
328   Если (Status != 0)
330     Возвращает FAVResult(EAVResult::Error, TEXT("Failed to encode"), TEXT("VT"), Status)
333   Если (InfoFlags & kVTEncodeInfo_FrameDropped)
335     Возвращает FAVResult(EAVResult::Error, TEXT("Frame dropped"), TEXT("VT"), Status)
338   Объявляет — bool bIsKeyframe = false;
339   Объявляет — CFArrayRef Attachments = CMSampleBufferGetSampleAttachmentsArray(SampleBuffer, 0);
340   Если (Attachments != nullptr && CFArrayGetCount(Attachments))
342     Объявляет — CFDictionaryRef Attachment = static_cast<CFDictionaryRef>(CFArrayGetValueAtIndex(Attachments, 0));
343     Записывает в bIsKeyframe значение !CFDictionaryContainsKey(Attachment, kCMSampleAttachmentKey_NotSync)
347   Объявляет — EncodeParams *Config = static_cast<EncodeParams *>(Params);
349   Объявляет — int QP = 0;
350   Объявляет — TArray<uint8> Bitstream;
351   Если (Config->Codec == kCMVideoCodecType_H264)
353     Если (!NaluRewriter::H264CMSampleBufferToAnnexBBuffer(SampleBuffer, bIsKeyframe, Bitstream))
355       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to extract bitstream"), TEXT("VT"))
358   Иначе
358     Если (Config->Codec == kCMVideoCodecType_HEVC)
360       Если (!NaluRewriter::H265CMSampleBufferToAnnexBBuffer(SampleBuffer, bIsKeyframe, Bitstream))
362         Возвращает FAVResult(EAVResult::Error, TEXT("Failed to extract bitstream"), TEXT("VT"))
365     Иначе
367       Возвращает FAVResult(EAVResult::ErrorUnsupported, TEXT("Unsupported codec"), TEXT("VT"))
370   Объявляет — TSharedPtr<uint8> const CopiedData = MakeShareable(new uint8[Bitstream.Num()]);
371   Вызывает FMemory::BigBlockMemcpy(CopiedData.Get(), Bitstream.GetData(), Bitstream.Num())
373   Если (Config->Codec == kCMVideoCodecType_H264)
375     Объявляет — using namespace UE::AVCodecCore::H264;
376     Объявляет — TArray<Slice_t> Slices;
377     Объявляет — FAVResult Result = H264.Parse(FVideoPacket(CopiedData, Bitstream.Num(), 0, 0, 0, false), Slices);
378     Если (Result != EAVResult::Success)
380       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to parse bitstream"), TEXT("VT"), Result)
383     Записывает в QP значение H264.GetLastSliceQP(Slices).Get(0)
385   Иначе
385     Если (Config->Codec == kCMVideoCodecType_HEVC)
387       Объявляет — using namespace UE::AVCodecCore::H265;
388       Объявляет — TArray<Slice_t> Slices;
389       Объявляет — FAVResult Result = H265.Parse(FVideoPacket(CopiedData, Bitstream.Num(), 0, 0, 0, false), Slices);
390       Если (Result != EAVResult::Success)
392         Возвращает FAVResult(EAVResult::Error, TEXT("Failed to parse bitstream"), TEXT("VT"), Result)
395       Записывает в QP значение H265.GetLastSliceQP(Slices).Get(0)
396       Вызывает FAVResult::Log(EAVResult::Warning, TEXT("H265 QP"), TEXT("VT"), QP)
399   Возвращает Packets.Enqueue(FVideoPacket(CopiedData, Bitstream.Num(), CMClockConvertHostTimeToSystemUnits(Config->Timestamp), ++FrameCount, (uint32_t)QP, bIsKeyframe)) ? EAVResult::Success : EAVResult::Error
402 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("VT"))
```

<a id="sym-206082"></a>

## NaluRewriter::H264CMSampleBufferToAnnexBBuffer

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 26 · prototype

```
bool NaluRewriter::H264CMSampleBufferToAnnexBBuffer(CMSampleBufferRef avcc_sample_buffer,bool is_keyframe,TArray<uint8> & annexb_buffer)
```

[Разбор связанной реализации](symbols-0206.md#sym-205986)

Комментарий исходника

```
Converts a sample buffer emitted from the VideoToolbox encoder into a buffer
suitable for RTP. The sample buffer is in avcc format whereas the rtp buffer
needs to be in Annex B format. Data is written directly to |annexb_buffer|.
```

<a id="sym-206083"></a>

## NaluRewriter::H264AnnexBBufferToCMSampleBuffer

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 34 · prototype

```
bool NaluRewriter::H264AnnexBBufferToCMSampleBuffer(const uint8 * annexb_buffer,size_t annexb_buffer_size,CMVideoFormatDescriptionRef video_format,CMSampleBufferRef * out_sample_buffer,CMMemoryPoolRef memory_pool)
```

[Разбор связанной реализации](symbols-0206.md#sym-205987)

Комментарий исходника

```
Converts a buffer received from RTP into a sample buffer suitable for the
VideoToolbox decoder. The RTP buffer is in annex b format whereas the sample
buffer is in avcc format.
If |is_keyframe| is true then |video_format| is ignored since the format will
be read from the buffer. Otherwise |video_format| must be provided.
Caller is responsible for releasing the created sample buffer.
```

<a id="sym-206084"></a>

## NaluRewriter::CreateH264VideoFormatDescription

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 39 · prototype

```
CMVideoFormatDescriptionRef NaluRewriter::CreateH264VideoFormatDescription(const uint8 * annexb_buffer,size_t annexb_buffer_size)
```

[Разбор связанной реализации](symbols-0206.md#sym-205988)

Комментарий исходника

```
Returns a video format description created from the sps/pps information in
the Annex B buffer. If there is no such information, nullptr is returned.
The caller is responsible for releasing the description.
```

<a id="sym-206085"></a>

## NaluRewriter::H265CMSampleBufferToAnnexBBuffer

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 44 · prototype

```
bool NaluRewriter::H265CMSampleBufferToAnnexBBuffer(CMSampleBufferRef avcc_sample_buffer,bool is_keyframe,TArray<uint8> & annexb_buffer)
```

[Разбор связанной реализации](symbols-0206.md#sym-205989)

Комментарий исходника

```
Converts a sample buffer emitted from the VideoToolbox encoder into a buffer
suitable for RTP. The sample buffer is in avcc format whereas the rtp buffer
needs to be in Annex B format. Data is written directly to |annexb_buffer|.
```

<a id="sym-206086"></a>

## NaluRewriter::H265AnnexBBufferToCMSampleBuffer

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 52 · prototype

```
bool NaluRewriter::H265AnnexBBufferToCMSampleBuffer(const uint8 * annexb_buffer,size_t annexb_buffer_size,CMVideoFormatDescriptionRef video_format,CMSampleBufferRef * out_sample_buffer,CMMemoryPoolRef memory_pool)
```

[Разбор связанной реализации](symbols-0206.md#sym-205990)

Комментарий исходника

```
Converts a buffer received from RTP into a sample buffer suitable for the
VideoToolbox decoder. The RTP buffer is in annex b format whereas the sample
buffer is in hvcc format.
If |is_keyframe| is true then |video_format| is ignored since the format will
be read from the buffer. Otherwise |video_format| must be provided.
Caller is responsible for releasing the created sample buffer.
```

<a id="sym-206087"></a>

## NaluRewriter::CreateH265VideoFormatDescription

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 57 · prototype

```
CMVideoFormatDescriptionRef NaluRewriter::CreateH265VideoFormatDescription(const uint8 * annexb_buffer,size_t annexb_buffer_size)
```

[Разбор связанной реализации](symbols-0206.md#sym-205991)

Комментарий исходника

```
Returns a video format description created from the sps/pps information in
the Annex B buffer. If there is no such information, nullptr is returned.
The caller is responsible for releasing the description.
```

<a id="sym-206088"></a>

## NaluRewriter::VP9BufferToCMSampleBuffer

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 62 · prototype

```
bool NaluRewriter::VP9BufferToCMSampleBuffer(const uint8 * buffer,size_t buffer_size,CMVideoFormatDescriptionRef video_format,CMSampleBufferRef * out_sample_buffer,CMMemoryPoolRef memory_pool)
```

[Разбор связанной реализации](symbols-0206.md#sym-205992)

Комментарий исходника

```
Converts a buffer received from RTP into a sample buffer suitable for the
VideoToolbox decoder.
Caller is responsible for releasing the created sample buffer.
```

<a id="sym-206089"></a>

## NaluRewriter::CreateVP9VideoFormatDescription

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 64 · prototype

```
CMVideoFormatDescriptionRef NaluRewriter::CreateVP9VideoFormatDescription(const uint8 * rtp_buffer,size_t rtp_buffer_size)
```

[Разбор связанной реализации](symbols-0206.md#sym-205993)

<a id="sym-206090"></a>

## NaluRewriter::AnnexBBufferReader::AnnexBBufferReader

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 70 · prototype

```
NaluRewriter::AnnexBBufferReader::AnnexBBufferReader(const uint8 * annexb_buffer,size_t length,bool isH264=true)
```

[Разбор связанной реализации](symbols-0206.md#sym-205994)

<a id="sym-206091"></a>

## NaluRewriter::AnnexBBufferReader::~AnnexBBufferReader

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 71 · prototype

```
NaluRewriter::AnnexBBufferReader::~AnnexBBufferReader()
```

[Разбор связанной реализации](symbols-0206.md#sym-205995)

<a id="sym-206092"></a>

## NaluRewriter::AnnexBBufferReader::AnnexBBufferReader

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 72 · prototype

```
NaluRewriter::AnnexBBufferReader::AnnexBBufferReader(const AnnexBBufferReader & other)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-206093"></a>

## NaluRewriter::AnnexBBufferReader::operator =

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 73 · prototype

```
void NaluRewriter::AnnexBBufferReader::operator =(const AnnexBBufferReader & other)
```

Явное объявление · строки 73–73

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-206094"></a>

## NaluRewriter::AnnexBBufferReader::ReadNalu

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 77 · prototype

```
bool NaluRewriter::AnnexBBufferReader::ReadNalu(const uint8 ** out_nalu,size_t * out_length)
```

[Разбор связанной реализации](symbols-0206.md#sym-205996)

Комментарий исходника

```
Returns a pointer to the beginning of the next NALU slice without the
header bytes and its length. Returns false if no more slices remain.
```

<a id="sym-206095"></a>

## NaluRewriter::AnnexBBufferReader::BytesRemaining

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 81 · prototype

```
size_t NaluRewriter::AnnexBBufferReader::BytesRemaining() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205997)

Комментарий исходника

```
Returns the number of unread NALU bytes, including the size of the header.
If the buffer has no remaining NALUs this will return zero.
```

<a id="sym-206096"></a>

## NaluRewriter::AnnexBBufferReader::BytesRemainingForAVC

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 82 · prototype

```
size_t NaluRewriter::AnnexBBufferReader::BytesRemainingForAVC() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205998)

<a id="sym-206097"></a>

## NaluRewriter::AnnexBBufferReader::SeekToStart

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 85 · prototype

```
void NaluRewriter::AnnexBBufferReader::SeekToStart()
```

[Разбор связанной реализации](symbols-0206.md#sym-205999)

Комментарий исходника

```
Reset the reader to start reading from the first NALU
```

<a id="sym-206098"></a>

## NaluRewriter::AnnexBBufferReader::SeekToNextNaluOfType

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 91 · prototype

```
bool NaluRewriter::AnnexBBufferReader::SeekToNextNaluOfType(UE::AVCodecCore::H264::ENaluType type)
```

[Разбор связанной реализации](symbols-0206.md#sym-206000)

Комментарий исходника

```
Seek to the next position that holds a NALU of the desired type,
or the end if no such NALU is found.
Return true if a NALU of the desired type is found, false if we
reached the end instead
```

<a id="sym-206099"></a>

## NaluRewriter::AnnexBBufferReader::SeekToNextNaluOfType

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 92 · prototype

```
bool NaluRewriter::AnnexBBufferReader::SeekToNextNaluOfType(UE::AVCodecCore::H265::ENaluType type)
```

[Разбор связанной реализации](symbols-0207.md#sym-206001)

<a id="sym-206100"></a>

## NaluRewriter::AnnexBBufferReader::ParseH264NaluType

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 95 · prototype

```
UE::AVCodecCore::H264::ENaluType NaluRewriter::AnnexBBufferReader::ParseH264NaluType(uint8 data)
```

[Разбор связанной реализации](symbols-0207.md#sym-206002)

<a id="sym-206101"></a>

## NaluRewriter::AnnexBBufferReader::ParseH265NaluType

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 96 · prototype

```
UE::AVCodecCore::H265::ENaluType NaluRewriter::AnnexBBufferReader::ParseH265NaluType(uint8 data)
```

[Разбор связанной реализации](symbols-0207.md#sym-206003)

<a id="sym-206102"></a>

## NaluRewriter::AnnexBBufferReader::FFakeDeleter::operator ()

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 114 · function

```
void NaluRewriter::AnnexBBufferReader::FFakeDeleter::operator ()(uint8 * Object) const
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-206103"></a>

## NaluRewriter::AvccBufferWriter::AvccBufferWriter

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 127 · prototype

```
NaluRewriter::AvccBufferWriter::AvccBufferWriter(uint8 * const avcc_buffer,size_t length)
```

[Разбор связанной реализации](symbols-0207.md#sym-206004)

<a id="sym-206104"></a>

## NaluRewriter::AvccBufferWriter::~AvccBufferWriter

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 128 · function

```
NaluRewriter::AvccBufferWriter::~AvccBufferWriter()
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-206105"></a>

## NaluRewriter::AvccBufferWriter::AvccBufferWriter

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 129 · prototype

```
NaluRewriter::AvccBufferWriter::AvccBufferWriter(const AvccBufferWriter & other)
```

Явное объявление · строки 129–129

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-206106"></a>

## NaluRewriter::AvccBufferWriter::operator =

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 130 · prototype

```
void NaluRewriter::AvccBufferWriter::operator =(const AvccBufferWriter & other)
```

Явное объявление · строки 130–130

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-206107"></a>

## NaluRewriter::AvccBufferWriter::WriteNalu

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 134 · prototype

```
bool NaluRewriter::AvccBufferWriter::WriteNalu(const uint8 * data,size_t data_size)
```

[Разбор связанной реализации](symbols-0207.md#sym-206005)

Комментарий исходника

```
Writes the data slice into the buffer. Returns false if there isn't
enough space left.
```

<a id="sym-206108"></a>

## NaluRewriter::AvccBufferWriter::BytesRemaining

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/NaluRewriter.h, строка 137 · prototype

```
size_t NaluRewriter::AvccBufferWriter::BytesRemaining() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206006)

Комментарий исходника

```
Returns the unused bytes in the buffer.
```

<a id="sym-206109"></a>

## VTSessionHelpers::CFStringToString

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/VTSessionHelpers.h, строка 19 · prototype

```
FString VTSessionHelpers::CFStringToString(const CFStringRef CfString)
```

[Разбор связанной реализации](symbols-0207.md#sym-206007)

<a id="sym-206110"></a>

## VTSessionHelpers::SetVTSessionProperty

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/VTSessionHelpers.h, строка 20 · prototype

```
void VTSessionHelpers::SetVTSessionProperty(VTSessionRef Session,CFStringRef Key,int32_t Value)
```

[Разбор связанной реализации](symbols-0207.md#sym-206008)

<a id="sym-206111"></a>

## VTSessionHelpers::SetVTSessionProperty

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/VTSessionHelpers.h, строка 21 · prototype

```
void VTSessionHelpers::SetVTSessionProperty(VTSessionRef Session,CFStringRef Key,bool Value)
```

[Разбор связанной реализации](symbols-0207.md#sym-206009)

<a id="sym-206112"></a>

## VTSessionHelpers::SetVTSessionProperty

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Public/Video/Util/VTSessionHelpers.h, строка 22 · prototype

```
void VTSessionHelpers::SetVTSessionProperty(VTSessionRef Session,CFStringRef Key,CFStringRef Value)
```

[Разбор связанной реализации](symbols-0207.md#sym-206010)

<a id="sym-206113"></a>

## FVTCodecRHI::StartupModule

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecsRHI/Private/VTCodecsRHIModule.cpp, строка 15 · function

```
void FVTCodecRHI::StartupModule()
```

AST · строки 15–29

```
17 Если (FApp::CanEverRender())
19   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([]() { #if PLATFORM_IOS // On iOS, GRHIVendorId is not set so IsRHIDeviceApple returns false const_cast<FVT&>(FAPI::Get<FVT>()).bHasCompatibleGPU = true; #else // PLATFORM_IOS const_cast<FVT&>(FAPI::Get<FVT>()).bHasCompatibleGPU = IsRHIDeviceApple(); #endif // PLATFORM_IOS })
```

<a id="sym-206114"></a>

## FVTCodecRHI::StartupModule::__anonabf4a7e00102

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecsRHI/Private/VTCodecsRHIModule.cpp, строка 20 · function

```
FVTCodecRHI::StartupModule::__anonabf4a7e00102()
```

Лямбда AST · строки 20–27

```
19 Захват лямбды — []
21 Ветка препроцессора — #if PLATFORM_IOS
23   Записывает в const_cast<FVT&>(FAPI::Get<FVT>()).bHasCompatibleGPU значение true
24   Ветка препроцессора — #else // PLATFORM_IOS
25     Записывает в const_cast<FVT&>(FAPI::Get<FVT>()).bHasCompatibleGPU значение IsRHIDeviceApple()
```

<a id="sym-206115"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecsRHI/Private/VTCodecsRHIModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FVTCodecRHI,VTCodecsRHI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-206116"></a>

## FAudioEncoderWMF::~FAudioEncoderWMF

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/Audio/Encoders/AudioEncoderWMF.cpp, строка 16 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FAudioEncoderWMF::~FAudioEncoderWMF()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Close()
```

<a id="sym-206117"></a>

## FAudioEncoderWMF::IsOpen

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/Audio/Encoders/AudioEncoderWMF.cpp, строка 21 · function

```
bool FAudioEncoderWMF::IsOpen() const
```

AST · строки 21–24

```
23 Возвращает bOpen
```

<a id="sym-206118"></a>

## FAudioEncoderWMF::Open

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/Audio/Encoders/AudioEncoderWMF.cpp, строка 26 · function

```
FAVResult FAudioEncoderWMF::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 26–35

```
28 Вызывает Close()
30 Вызывает TAudioEncoder::Open(NewDevice, NewInstance)
32 Записывает в bOpen значение true
34 Возвращает EAVResult::Success
```

<a id="sym-206119"></a>

## FAudioEncoderWMF::Close

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/Audio/Encoders/AudioEncoderWMF.cpp, строка 37 · function

```
void FAudioEncoderWMF::Close()
```

AST · строки 37–45

```
39 Если (IsOpen())
41   Записывает в Encoder значение nullptr
43   Записывает в bOpen значение false
```

<a id="sym-206120"></a>

## FAudioEncoderWMF::IsInitialized

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/Audio/Encoders/AudioEncoderWMF.cpp, строка 47 · function

```
bool FAudioEncoderWMF::IsInitialized() const
```

AST · строки 47–50

```
49 Возвращает IsOpen() && Encoder != nullptr
```

<a id="sym-206121"></a>

## FAudioEncoderWMF::ApplyConfig

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/Audio/Encoders/AudioEncoderWMF.cpp, строка 52 · function

```
FAVResult FAudioEncoderWMF::ApplyConfig()
```

AST · строки 52–120

```
54 Если (IsOpen())
56   Объявляет — FAudioEncoderConfigWMF const& PendingConfig = GetPendingConfig();
57   Если (AppliedConfig != PendingConfig)
59     Если (!IsInitialized())
63       Объявляет — HRESULT Result = CoCreateInstance(PendingConfig.CodecType, nullptr, CLSCTX_INPROC_SERVER, IID_IMFTransform, reinterpret_cast<void**>(&Encoder));
64       Если (FAILED(Result))
66         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to initialize encoder"), TEXT("WMF"), Result)
69       Объявляет — TRefCountPtr<IMFMediaType> InputType;
70       Если (FAILED(Result = MFCreateMediaType(InputType.GetInitReference())) || FAILED(Result = InputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio)) || FAILED(Result = InputType->SetGUID(MF_MT_SUBTYPE, MFAudioFormat_PCM)) || FAILED(Result = InputType->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, 16)) || FAILED(Result = InputType->SetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND, PendingConfig.Samplerate)) || FAILED(Result = InputType->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS, PendingConfig.NumChannels)) || FAILED(Result = Encoder->SetInputType(0, InputType, 0)))
78         Вызывает Close()
80         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to configure encoder input"), TEXT("WMF"), Result)
83       Объявляет — TRefCountPtr<IMFMediaType> OutputType;
84       Если (FAILED(Result = MFCreateMediaType(OutputType.GetInitReference())) || FAILED(Result = OutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio)) || FAILED(Result = OutputType->SetGUID(MF_MT_SUBTYPE, MFAudioFormat_AAC)) || FAILED(Result = OutputType->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, 16)) || FAILED(Result = OutputType->SetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND, PendingConfig.Samplerate)) || FAILED(Result = OutputType->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS, PendingConfig.NumChannels)) || FAILED(Result = OutputType->SetUINT32(MF_MT_AUDIO_AVG_BYTES_PER_SECOND, PendingConfig.Bitrate / 8)) || FAILED(Result = Encoder->SetOutputType(0, OutputType, 0)))
93         Вызывает Close()
95         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to configure encoder output"), TEXT("WMF"), Result)
98       Если (FAILED(Result = Encoder->GetInputStreamInfo(0, &InputStreamInfo)) || FAILED(Result = Encoder->GetOutputStreamInfo(0, &OutputStreamInfo)))
101         Вызывает Close()
103         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to retrieve encoder input/output info"), TEXT("WMF"), Result)
106       Если (FAILED(Result = Encoder->ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)) || FAILED(Result = Encoder->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)))
109         Вызывает Close()
111         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to start encoder stream"), TEXT("WMF"), Result)
116   Возвращает TAudioEncoder::ApplyConfig()
119 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("WMF"))
```

<a id="sym-206122"></a>

## FAudioEncoderWMF::SendFrame

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/Audio/Encoders/AudioEncoderWMF.cpp, строка 122 · function

```
FAVResult FAudioEncoderWMF::SendFrame(TSharedPtr<FAudioResourceCPU> const & Resource,uint32 Timestamp)
```

AST · строки 122–287

```
124 Если (IsOpen())
126   Объявляет — FAVResult AVResult = ApplyConfig();
127   Если (AVResult.IsNotSuccess())
129     Возвращает AVResult
132   Вызывает Resource->Lock()
134   Объявляет — Audio::TSampleBuffer<int16> const PCM16( Resource->GetRaw().Get(), Resource->GetNumSamples(), GetPendingConfig().NumChannels, GetPendingConfig().Samplerate);
140   Вызывает Resource->Unlock()
142   Объявляет — uint32 const PCM16Size = PCM16.GetNumSamples() * sizeof(*PCM16.GetData());
144   Объявляет — HRESULT Result = 0;
146   Объявляет — TRefCountPtr<IMFSample> WmfSample;
147   Записывает в Result значение MFCreateSample(WmfSample.GetInitReference())
148   Если (FAILED(Result))
150     Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Error creating mapping sample"), TEXT("WMF"), Result)
153   Записывает в Result значение WmfSample->SetSampleTime(Timestamp * ETimespan::TicksPerSecond)
154   Если (FAILED(Result))
156     Возвращает FAVResult(EAVResult::Error, TEXT("Error setting time of mapping sample"), TEXT("WMF"), Result)
159   Записывает в Result значение WmfSample->SetSampleDuration(Resource->GetSampleDuration() * ETimespan::TicksPerSecond)
160   Если (FAILED(Result))
162     Возвращает FAVResult(EAVResult::Error, TEXT("Error setting duration of mapping sample"), TEXT("WMF"), Result)
165   Объявляет — TRefCountPtr<IMFMediaBuffer> WmfBuffer;
166   Записывает в Result значение MFCreateAlignedMemoryBuffer( FMath::Max<int32>(InputStreamInfo.cbSize, PCM16Size), InputStreamInfo.cbAlignment > 1 ? InputStreamInfo.cbAlignment - 1 : 0, WmfBuffer.GetInitReference())
170   Если (FAILED(Result))
172     Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Error creating input buffer"), TEXT("WMF"), Result)
175   Объявляет — uint8* WmfData = nullptr;
176   Записывает в Result значение WmfBuffer->Lock(&WmfData, nullptr, nullptr)
177   Если (FAILED(Result))
179     Возвращает FAVResult(EAVResult::ErrorLocking, TEXT("Error locking input buffer"), TEXT("WMF"), Result)
182   Вызывает FMemory::Memcpy(WmfData, PCM16.GetData(), PCM16Size)
184   Записывает в WmfData значение nullptr
185   Записывает в Result значение WmfBuffer->Unlock()
186   Если (FAILED(Result))
188     Возвращает FAVResult(EAVResult::ErrorUnlocking, TEXT("Error unlocking input buffer"), TEXT("WMF"), Result)
191   Записывает в Result значение WmfBuffer->SetCurrentLength(PCM16Size)
192   Если (FAILED(Result))
194     Возвращает FAVResult(EAVResult::Error, TEXT("Error setting size of input buffer"), TEXT("WMF"), Result)
197   Записывает в Result значение WmfSample->AddBuffer(WmfBuffer)
198   Если (FAILED(Result))
200     Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Error adding input buffer to mapping sample"), TEXT("WMF"), Result)
203   Записывает в Result значение Encoder->ProcessInput(0, WmfSample, 0)
204   Если (FAILED(Result))
206     Возвращает FAVResult(EAVResult::Error, TEXT("Error encoding frame"), TEXT("WMF"), Result)
209   Записывает в Result значение WmfSample->RemoveAllBuffers()
210   Если (FAILED(Result))
212     Возвращает FAVResult(EAVResult::ErrorDestroying, TEXT("Error clearing duration of mapping sample"), TEXT("WMF"), Result)
215   Если (OutputStreamInfo.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES)
217     Возвращает FAVResult(EAVResult::Error, TEXT("WMF is unable to provide output samples"), TEXT("WMF"))
220   Записывает в Result значение MFCreateAlignedMemoryBuffer( OutputStreamInfo.cbSize, OutputStreamInfo.cbAlignment > 1 ? OutputStreamInfo.cbAlignment - 1 : 0, WmfBuffer.GetInitReference())
224   Если (FAILED(Result))
226     Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Error creating output buffer"), TEXT("WMF"), Result)
229   Записывает в Result значение WmfSample->AddBuffer(WmfBuffer)
230   Если (FAILED(Result))
232     Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Error adding output buffer to mapping sample"), TEXT("WMF"), Result)
235   Объявляет — MFT_OUTPUT_DATA_BUFFER WmfOutput = {};
236   Записывает в WmfOutput.pSample значение WmfSample
238   Объявляет — DWORD WmfStatus = 0;
239   Записывает в Result значение Encoder->ProcessOutput(0, 1, &WmfOutput, &WmfStatus)
240   Если (FAILED(Result))
242     Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Error reading encoded frame with status %d"), WmfStatus), TEXT("WMF"), Result)
245   Объявляет — DWORD WmfBufferCount = 0;
246   Записывает в Result значение WmfSample->GetBufferCount(&WmfBufferCount)
247   Если (FAILED(Result) || WmfBufferCount <= 0)
249     Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Invalid output buffer count (%d) from mapping sample"), WmfBufferCount), TEXT("WMF"), Result)
252   Записывает в Result значение WmfSample->GetBufferByIndex(0, WmfBuffer.GetInitReference())
253   Если (FAILED(Result))
255     Возвращает FAVResult(EAVResult::Error, TEXT("Error reading output buffer from mapping sample"), TEXT("WMF"), Result)
258   Объявляет — DWORD WmfMaxLength = 0;
259   Объявляет — DWORD WmfCurrentLength = 0;
260   Записывает в Result значение WmfBuffer->Lock(&WmfData, &WmfMaxLength, &WmfCurrentLength)
261   Если (FAILED(Result))
263     Возвращает FAVResult(EAVResult::ErrorLocking, TEXT("Error locking output buffer"), TEXT("WMF"), Result)
266   Объявляет — TSharedPtr<uint8> const CopiedData = MakeShareable(new uint8[WmfCurrentLength]);
267   Вызывает FMemory::BigBlockMemcpy(CopiedData.Get(), WmfData, WmfCurrentLength)
269   Записывает в WmfData значение nullptr
270   Записывает в Result значение WmfBuffer->Unlock()
271   Если (FAILED(Result))
273     Возвращает FAVResult(EAVResult::ErrorUnlocking, TEXT("Error unlocking output buffer"), TEXT("WMF"), Result)
276   Вызывает Packets.Enqueue( FAudioPacket( CopiedData, WmfCurrentLength, Timestamp, FrameCount++))
283   Возвращает EAVResult::Success
286 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("WMF"))
```

<a id="sym-206123"></a>

## FAudioEncoderWMF::ReceivePacket

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/Audio/Encoders/AudioEncoderWMF.cpp, строка 289 · function

```
FAVResult FAudioEncoderWMF::ReceivePacket(FAudioPacket & OutPacket)
```

AST · строки 289–302

```
291 Если (IsOpen())
293   Если (Packets.Dequeue(OutPacket))
295     Возвращает EAVResult::Success
298   Возвращает EAVResult::PendingInput
301 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("WMF"))
```

<a id="sym-206124"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/Audio/Encoders/Configs/AudioEncoderConfigWMF.cpp, строка 13 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END REGISTER_TYPEID(FAudioEncoderConfigWMF)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-206125"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/Audio/Encoders/Configs/AudioEncoderConfigWMF.cpp, строка 16 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FAudioEncoderConfigWMF & OutConfig,FAudioEncoderConfigAAC const & InConfig)
```

AST · строки 16–21

```
18 Записывает в OutConfig.CodecType значение __uuidof(AACMFTEncoder)
20 Возвращает EAVResult::Success
```

<a id="sym-206126"></a>

## FWMFCodecModule::StartupModule

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/WMFCodecsModule.cpp, строка 16 · function

```
void FWMFCodecModule::StartupModule()
```

AST · строки 16–23

```
18 Ветка препроцессора — #if PLATFORM_WINDOWS
19   Вызывает FAudioEncoder::RegisterPermutationsOf<FAudioEncoderWMF> ::With<FAudioResourceCPU> ::And<FAudioEncoderConfigWMF, FAudioEncoderConfigAAC>()
```

<a id="sym-206127"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Private/WMFCodecsModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FWMFCodecModule,WMFCodecs)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-206128"></a>

## FAudioEncoderWMF::FAudioEncoderWMF

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/AudioEncoderWMF.h, строка 33 · prototype

```
FAudioEncoderWMF::FAudioEncoderWMF()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206129"></a>

## FAudioEncoderWMF::IsOpen

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/AudioEncoderWMF.h, строка 36 · prototype

```
bool FAudioEncoderWMF::IsOpen() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206117)

<a id="sym-206130"></a>

## FAudioEncoderWMF::Open

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/AudioEncoderWMF.h, строка 37 · prototype

```
FAVResult FAudioEncoderWMF::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0207.md#sym-206118)

<a id="sym-206131"></a>

## FAudioEncoderWMF::Close

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/AudioEncoderWMF.h, строка 38 · prototype

```
void FAudioEncoderWMF::Close()
```

[Разбор связанной реализации](symbols-0207.md#sym-206119)

<a id="sym-206132"></a>

## FAudioEncoderWMF::IsInitialized

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/AudioEncoderWMF.h, строка 40 · prototype

```
bool FAudioEncoderWMF::IsInitialized() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206120)

<a id="sym-206133"></a>

## FAudioEncoderWMF::ApplyConfig

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/AudioEncoderWMF.h, строка 42 · prototype

```
FAVResult FAudioEncoderWMF::ApplyConfig()
```

[Разбор связанной реализации](symbols-0207.md#sym-206121)

<a id="sym-206134"></a>

## FAudioEncoderWMF::SendFrame

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/AudioEncoderWMF.h, строка 44 · prototype

```
FAVResult FAudioEncoderWMF::SendFrame(TSharedPtr<FAudioResourceCPU> const & Resource,uint32 Timestamp)
```

[Разбор связанной реализации](symbols-0207.md#sym-206122)

<a id="sym-206135"></a>

## FAudioEncoderWMF::ReceivePacket

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/AudioEncoderWMF.h, строка 46 · prototype

```
FAVResult FAudioEncoderWMF::ReceivePacket(FAudioPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0207.md#sym-206123)

<a id="sym-206136"></a>

## FAudioEncoderConfigWMF::FAudioEncoderConfigWMF

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/Configs/AudioEncoderConfigWMF.h, строка 20 · function

```
FAudioEncoderConfigWMF::FAudioEncoderConfigWMF(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 20–23

```
21 Инициализирует — : FAudioEncoderConfig(Preset)
22 Пустое тело функции.
```

<a id="sym-206137"></a>

## FAudioEncoderConfigWMF::operator ==

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/Configs/AudioEncoderConfigWMF.h, строка 25 · function

```
bool FAudioEncoderConfigWMF::operator ==(FAudioEncoderConfigWMF const & Other) const
```

Результат определяет оператор == для левого операнда CodecType и правого операнда Other.CodecType.

AST · строки 25–28

```
27 Возвращает CodecType == Other.CodecType
```

<a id="sym-206138"></a>

## FAudioEncoderConfigWMF::operator !=

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/Configs/AudioEncoderConfigWMF.h, строка 30 · function

```
bool FAudioEncoderConfigWMF::operator !=(FAudioEncoderConfigWMF const & Other) const
```

AST · строки 30–33

```
32 Возвращает !(*this == Other)
```

<a id="sym-206139"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/Public/Audio/Encoders/Configs/AudioEncoderConfigWMF.h, строка 37 · prototype

```
FAVResult FAVExtension::TransformConfig(FAudioEncoderConfigWMF & OutConfig,struct FAudioEncoderConfigAAC const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-206140"></a>

## UGameFeatureAction_AddAttributeDefaults::OnGameFeatureRegistering

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Private/GameFeatureAction_AddAttributeDefaults.cpp, строка 20 · function

```
void UGameFeatureAction_AddAttributeDefaults::OnGameFeatureRegistering()
```

AST · строки 20–28

```
22 Вызывает Super::OnGameFeatureRegistering()
24 Если (ShouldAddAttributeDefaults())
26   Вызывает AddAttributeDefaults()
```

<a id="sym-206141"></a>

## UGameFeatureAction_AddAttributeDefaults::OnGameFeatureActivating

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Private/GameFeatureAction_AddAttributeDefaults.cpp, строка 30 · function

```
void UGameFeatureAction_AddAttributeDefaults::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

AST · строки 30–38

```
32 Вызывает Super::OnGameFeatureActivating(Context)
34 Если (ShouldAddAttributeDefaults())
36   Вызывает AddAttributeDefaults()
```

<a id="sym-206142"></a>

## UGameFeatureAction_AddAttributeDefaults::OnGameFeatureUnregistering

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Private/GameFeatureAction_AddAttributeDefaults.cpp, строка 40 · function

```
void UGameFeatureAction_AddAttributeDefaults::OnGameFeatureUnregistering()
```

AST · строки 40–48

```
42 Если (ShouldRemoveAttributeDefaults())
44   Вызывает RemoveAttributeDefaults()
47 Вызывает Super::OnGameFeatureUnregistering()
```

<a id="sym-206143"></a>

## UGameFeatureAction_AddAttributeDefaults::OnGameFeatureDeactivating

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Private/GameFeatureAction_AddAttributeDefaults.cpp, строка 50 · function

```
void UGameFeatureAction_AddAttributeDefaults::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

AST · строки 50–58

```
52 Если (ShouldRemoveAttributeDefaults())
54   Вызывает RemoveAttributeDefaults()
57 Вызывает Super::OnGameFeatureDeactivating(Context)
```

<a id="sym-206144"></a>

## UGameFeatureAction_AddAttributeDefaults::PostEditChangeProperty

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Private/GameFeatureAction_AddAttributeDefaults.cpp, строка 61 · function

```
void UGameFeatureAction_AddAttributeDefaults::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 61–82

```
63 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
65 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
67 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bApplyOnRegister))
72   Если (ShouldRemoveAttributeDefaults())
74     Вызывает RemoveAttributeDefaults()
77   Если (ShouldAddAttributeDefaults())
79     Вызывает AddAttributeDefaults()
```

<a id="sym-206145"></a>

## UGameFeatureAction_AddAttributeDefaults::ShouldAddAttributeDefaults

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Private/GameFeatureAction_AddAttributeDefaults.cpp, строка 85 · function

```
bool UGameFeatureAction_AddAttributeDefaults::ShouldAddAttributeDefaults() const
```

AST · строки 85–98

```
88 Объявляет — constexpr bool bCheckForRegisteringAndActivating = true;
90 Если (!bAttributesHaveBeenSet)
92   Возвращает bApplyOnRegister ? IsGameFeaturePluginRegistered(bCheckForRegisteringAndActivating) : IsGameFeaturePluginActive(bCheckForRegisteringAndActivating)
97 Возвращает false
```

<a id="sym-206146"></a>

## UGameFeatureAction_AddAttributeDefaults::ShouldRemoveAttributeDefaults

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Private/GameFeatureAction_AddAttributeDefaults.cpp, строка 100 · function

```
bool UGameFeatureAction_AddAttributeDefaults::ShouldRemoveAttributeDefaults() const
```

AST · строки 100–110

```
102 Если (bAttributesHaveBeenSet)
104   Возвращает bApplyOnRegister ? !IsGameFeaturePluginRegistered() : !IsGameFeaturePluginActive()
109 Возвращает false
```

<a id="sym-206147"></a>

## UGameFeatureAction_AddAttributeDefaults::AddAttributeDefaults

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Private/GameFeatureAction_AddAttributeDefaults.cpp, строка 112 · function

```
void UGameFeatureAction_AddAttributeDefaults::AddAttributeDefaults()
```

AST · строки 112–140

```
114 Объявляет — const TArray<FSoftObjectPath>* AttribDefaultTableNamesToAdd = &AttribDefaultTableNames;
116 Ветка препроцессора — #if WITH_EDITOR
118   Объявляет — TArray<FSoftObjectPath> AttribDefaultTableNamesThatExist;
119   Записывает в AttribDefaultTableNamesToAdd значение &AttribDefaultTableNamesThatExist
120   Перебор — for (const FSoftObjectPath& Path : AttribDefaultTableNames)
122     Если (FPackageName::DoesPackageExist(Path.GetLongPackageName()))
124       Вызывает AttribDefaultTableNamesThatExist.Add(Path)
129 Если (!AttribDefaultTableNamesToAdd->IsEmpty())
131   Объявляет — FNameBuilder OwnerNameBuilder;
132   Вызывает GetPathName(nullptr, OwnerNameBuilder)
133   Записывает в AttributeDefaultTablesOwnerName значение FName(OwnerNameBuilder.ToView())
135   Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
136   Вызывает AbilitySystemGlobals.AddAttributeDefaultTables(AttributeDefaultTablesOwnerName, *AttribDefaultTableNamesToAdd)
139 Записывает в bAttributesHaveBeenSet значение true
```

<a id="sym-206148"></a>

## UGameFeatureAction_AddAttributeDefaults::RemoveAttributeDefaults

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Private/GameFeatureAction_AddAttributeDefaults.cpp, строка 142 · function

```
void UGameFeatureAction_AddAttributeDefaults::RemoveAttributeDefaults()
```

AST · строки 142–151

```
144 Если (!AttribDefaultTableNames.IsEmpty() && GameFeatureAction_AddAttributeDefaults::CVarAllowRemoveAttributeDefaultTables.GetValueOnAnyThread())
146   Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
147   Вызывает AbilitySystemGlobals.RemoveAttributeDefaultTables(AttributeDefaultTablesOwnerName, AttribDefaultTableNames)
150 Записывает в bAttributesHaveBeenSet значение false
```

<a id="sym-206149"></a>

## UGameFeatureAction_AddAttributeDefaults::OnGameFeatureRegistering

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Public/GameFeatureAction_AddAttributeDefaults.h, строка 22 · prototype

```
void UGameFeatureAction_AddAttributeDefaults::OnGameFeatureRegistering()
```

[Разбор связанной реализации](symbols-0207.md#sym-206140)

Комментарий исходника

```
~UGameFeatureAction interface
```

<a id="sym-206150"></a>

## UGameFeatureAction_AddAttributeDefaults::OnGameFeatureActivating

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Public/GameFeatureAction_AddAttributeDefaults.h, строка 23 · prototype

```
void UGameFeatureAction_AddAttributeDefaults::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

[Разбор связанной реализации](symbols-0207.md#sym-206141)

<a id="sym-206151"></a>

## UGameFeatureAction_AddAttributeDefaults::OnGameFeatureUnregistering

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Public/GameFeatureAction_AddAttributeDefaults.h, строка 24 · prototype

```
void UGameFeatureAction_AddAttributeDefaults::OnGameFeatureUnregistering()
```

[Разбор связанной реализации](symbols-0207.md#sym-206142)

<a id="sym-206152"></a>

## UGameFeatureAction_AddAttributeDefaults::OnGameFeatureDeactivating

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Public/GameFeatureAction_AddAttributeDefaults.h, строка 25 · prototype

```
void UGameFeatureAction_AddAttributeDefaults::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

[Разбор связанной реализации](symbols-0207.md#sym-206143)

<a id="sym-206153"></a>

## UGameFeatureAction_AddAttributeDefaults::PostEditChangeProperty

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Public/GameFeatureAction_AddAttributeDefaults.h, строка 29 · prototype

```
void UGameFeatureAction_AddAttributeDefaults::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0207.md#sym-206144)

<a id="sym-206154"></a>

## UGameFeatureAction_AddAttributeDefaults::ShouldAddAttributeDefaults

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Public/GameFeatureAction_AddAttributeDefaults.h, строка 45 · prototype

```
bool UGameFeatureAction_AddAttributeDefaults::ShouldAddAttributeDefaults() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206145)

<a id="sym-206155"></a>

## UGameFeatureAction_AddAttributeDefaults::ShouldRemoveAttributeDefaults

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Public/GameFeatureAction_AddAttributeDefaults.h, строка 46 · prototype

```
bool UGameFeatureAction_AddAttributeDefaults::ShouldRemoveAttributeDefaults() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206146)

<a id="sym-206156"></a>

## UGameFeatureAction_AddAttributeDefaults::AddAttributeDefaults

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Public/GameFeatureAction_AddAttributeDefaults.h, строка 48 · prototype

```
void UGameFeatureAction_AddAttributeDefaults::AddAttributeDefaults()
```

[Разбор связанной реализации](symbols-0207.md#sym-206147)

<a id="sym-206157"></a>

## UGameFeatureAction_AddAttributeDefaults::RemoveAttributeDefaults

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/Public/GameFeatureAction_AddAttributeDefaults.h, строка 49 · prototype

```
void UGameFeatureAction_AddAttributeDefaults::RemoveAttributeDefaults()
```

[Разбор связанной реализации](symbols-0207.md#sym-206148)

<a id="sym-206158"></a>

## SActorPalette::Construct

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPalette.cpp, строка 10 · function

```
void SActorPalette::Construct(const FArguments & InArgs,int32 InTabIndex)
```

AST · строки 10–22

```
12 Записывает в TabIndex значение InTabIndex
14 Записывает в ActorPaletteViewportClient значение MakeShareable(new FActorPaletteViewportClient(TabIndex))
15 Записывает в ActorPaletteViewport значение SNew(SActorPaletteViewport, ActorPaletteViewportClient, TabIndex)
16 Вызывает ActorPaletteViewportClient->SetOwnerWidget(ActorPaletteViewport)
18 Операция — ChildSlot [ ActorPaletteViewport.ToSharedRef() ]
```

<a id="sym-206159"></a>

## SActorPalette::SLATE_BEGIN_ARGS

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPalette.h, строка 15 · function

```
SActorPalette::SLATE_BEGIN_ARGS(SActorPalette)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-206160"></a>

## SActorPalette::Construct

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPalette.h, строка 19 · prototype

```
void SActorPalette::Construct(const FArguments & InArgs,int32 InTabIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206158)

<a id="sym-206161"></a>

## FActorPaletteCommands::RegisterCommands

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteCommands.cpp, строка 7 · function

```
void FActorPaletteCommands::RegisterCommands()
```

AST · строки 7–11

```
9 Вызывает UI_COMMAND(ToggleGameView, "Game View", "Toggles game view.  Game view shows the scene as it appears in game", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::G))
10 Вызывает UI_COMMAND(ResetCameraView, "Reset Camera", "Resets the camera view", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-206162"></a>

## FActorPaletteModule::StartupModule

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteModule.cpp, строка 49 · function

```
void FActorPaletteModule::StartupModule()
```

AST · строки 49–77

```
51 Вызывает FActorPaletteStyle::Initialize()
53 Вызывает FActorPaletteCommands::Register()
55 Записывает в PluginCommands значение MakeShareable(new FUICommandList)
58 Объявляет — const FSlateIcon ActorPaletteIcon(FActorPaletteStyle::GetStyleSetName(), "ActorPalette.TabIcon");
59 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
60 Объявляет — TSharedRef<FWorkspaceItem> ActorPaletteGroup = MenuStructure.GetToolsCategory()->AddGroup( LOCTEXT("WorkspaceMenu_ActorPaletteCategory", "Actor Palette"), LOCTEXT("ActorPaletteMenuTooltipText", "Open an Actor Palette tab."), ActorPaletteIcon, true);
66 Цикл — for (int32 TabIndex = 0; TabIndex < UE_ARRAY_COUNT(ActorPaletteTabs); TabIndex++)
68   Объявляет — const FName TabID = FName(*FString::Printf(TEXT("ActorPaletteTab%d"), TabIndex + 1));
69   Записывает в ActorPaletteTabs[TabIndex].TabID значение TabID
71   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabID, FOnSpawnTab::CreateRaw(this, &FActorPaletteModule::OnSpawnPluginTab, TabIndex)) .SetDisplayName(GetActorPaletteLabelWithIndex(TabIndex)) .SetTooltipText(LOCTEXT("ActorPaletteMenuTooltipText", "Open an Actor Palette tab.")) .SetGroup(ActorPaletteGroup) .SetIcon(ActorPaletteIcon)
```

<a id="sym-206163"></a>

## FActorPaletteModule::ShutdownModule

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteModule.cpp, строка 79 · function

```
void FActorPaletteModule::ShutdownModule()
```

AST · строки 79–89

```
81 Вызывает FActorPaletteStyle::Shutdown()
83 Вызывает FActorPaletteCommands::Unregister()
85 Цикл — for (int32 TabIndex = 0; TabIndex < UE_ARRAY_COUNT(ActorPaletteTabs); ++TabIndex)
87   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ActorPaletteTabs[TabIndex].TabID)
```

<a id="sym-206164"></a>

## FActorPaletteModule::OnSpawnPluginTab

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteModule.cpp, строка 91 · function

```
TSharedRef<SDockTab> FActorPaletteModule::OnSpawnPluginTab(const FSpawnTabArgs & SpawnTabArgs,int32 TabIndex)
```

AST · строки 91–108

```
93 Объявляет — TSharedRef<SActorPalette> NewPalette = SNew(SActorPalette, TabIndex);
95 Вызывает check(!ActorPaletteTabs[TabIndex].OpenInstance.IsValid())
96 Записывает в ActorPaletteTabs[TabIndex].OpenInstance значение NewPalette
98 Объявляет — TAttribute<FText> TabLabel = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &FActorPaletteModule::GetActorPaletteTabLabel, TabIndex));
100 Объявляет — TSharedRef<SDockTab> ResultTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(TabLabel) [ NewPalette ];
107 Возвращает ResultTab
```

<a id="sym-206165"></a>

## FActorPaletteModule::GetActorPaletteLabelWithIndex

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteModule.cpp, строка 110 · function

```
FText FActorPaletteModule::GetActorPaletteLabelWithIndex(int32 TabIndex)
```

AST · строки 110–113

```
112 Возвращает FText::Format(LOCTEXT("ActorPaletteTabNameWithIndex", "Actor Palette {0}"), FText::AsNumber(TabIndex + 1))
```

<a id="sym-206166"></a>

## FActorPaletteModule::GetActorPaletteTabLabel

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteModule.cpp, строка 115 · function

```
FText FActorPaletteModule::GetActorPaletteTabLabel(int32 TabIndex) const
```

AST · строки 115–124

```
117 Объявляет — int32 NumOpenPalettes = 0;
118 Перебор — for (const FActorPaletteTabInfo& TabInfo : ActorPaletteTabs)
120   Обновляет NumOpenPalettes операцией += с TabInfo.OpenInstance.IsValid() ? 1 : 0
123 Возвращает (NumOpenPalettes > 1) ? GetActorPaletteLabelWithIndex(TabIndex) : LOCTEXT("ActorPaletteTabNoIndex", "Actor Palette")
```

<a id="sym-206167"></a>

## FActorPaletteMapEntry::GetAsAssetData

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.cpp, строка 10 · function

```
FAssetData FActorPaletteMapEntry::GetAsAssetData() const
```

AST · строки 10–14

```
12 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
13 Возвращает AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(MapPath))
```

<a id="sym-206168"></a>

## UActorPaletteSettings::UActorPaletteSettings

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.cpp, строка 16 · function

```
UActorPaletteSettings::UActorPaletteSettings()
```

AST · строки 16–19

```
18 Записывает в CategoryName значение TEXT("Plugins")
```

<a id="sym-206169"></a>

## UActorPaletteSettings::PostEditChangeProperty

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.cpp, строка 22 · function

```
void UActorPaletteSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 22–26

```
24 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
25 Вызывает TrimRecentList()
```

<a id="sym-206170"></a>

## UActorPaletteSettings::FindMapEntry

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.cpp, строка 29 · function

```
int32 UActorPaletteSettings::FindMapEntry(const FString & DesiredName) const
```

AST · строки 29–32

```
31 Возвращает SettingsPerLevel.IndexOfByPredicate([&](const FActorPaletteMapEntry& Entry) { return Entry.MapPath == DesiredName; })
```

<a id="sym-206171"></a>

## UActorPaletteSettings::FindMapEntry::__anon84f60b950102

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.cpp, строка 31 · function

```
UActorPaletteSettings::FindMapEntry::__anon84f60b950102(const FActorPaletteMapEntry& Entry)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [&]
31 Возвращает Entry.MapPath == DesiredName
```

<a id="sym-206172"></a>

## UActorPaletteSettings::FindLastLevelForTab

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.cpp, строка 34 · function

```
int32 UActorPaletteSettings::FindLastLevelForTab(int32 TabIndex) const
```

AST · строки 34–37

```
36 Возвращает MostRecentLevelByTab.IsValidIndex(TabIndex) ? FindMapEntry(MostRecentLevelByTab[TabIndex]) : INDEX_NONE
```

<a id="sym-206173"></a>

## UActorPaletteSettings::MarkAsRecentlyUsed

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.cpp, строка 39 · function

```
void UActorPaletteSettings::MarkAsRecentlyUsed(const FAssetData & MapAsset,int32 TabIndex)
```

AST · строки 39–79

```
41 Если (MapAsset.IsValid())
43   Объявляет — const FString MapAssetPath = MapAsset.GetObjectPathString();
46   Если (!MostRecentLevelByTab.IsValidIndex(TabIndex))
48     Вызывает MostRecentLevelByTab.AddDefaulted(TabIndex + 1 - MostRecentLevelByTab.Num())
50   Записывает в MostRecentLevelByTab[TabIndex] значение MapAssetPath
53   Объявляет — const int32 RecentIndex = RecentlyUsedList.IndexOfByKey(MapAssetPath);
54   Если (RecentIndex != INDEX_NONE)
56     Вызывает RecentlyUsedList.Swap(0, RecentIndex)
58   Иначе
60     Вызывает RecentlyUsedList.Insert(MapAssetPath, 0)
64   Объявляет — const int32 SettingsIndex = FindMapEntry(MapAssetPath);
65   Если (SettingsIndex == INDEX_NONE)
68     Объявляет — FActorPaletteMapEntry& NewEntry = SettingsPerLevel[SettingsPerLevel.AddDefaulted()];
69     Записывает в NewEntry.MapPath значение MapAsset.GetObjectPathString()
73 Вызывает TrimRecentList()
75 Ветка препроцессора — #if WITH_EDITOR
76   Вызывает PostEditChange()
77   Вызывает SaveConfig()
```

<a id="sym-206174"></a>

## UActorPaletteSettings::ToggleFavorite

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.cpp, строка 81 · function

```
void UActorPaletteSettings::ToggleFavorite(const FAssetData & MapAsset)
```

AST · строки 81–96

```
83 Если (FavoritesList.Contains(MapAsset.GetObjectPathString()))
85   Вызывает FavoritesList.Remove(MapAsset.GetObjectPathString())
87 Иначе
89   Вызывает FavoritesList.Add(MapAsset.GetObjectPathString())
92 Ветка препроцессора — #if WITH_EDITOR
93   Вызывает PostEditChange()
94   Вызывает SaveConfig()
```

<a id="sym-206175"></a>

## UActorPaletteSettings::TrimRecentList

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.cpp, строка 98 · function

```
void UActorPaletteSettings::TrimRecentList()
```

AST · строки 98–115

```
101 Объявляет — const int32 EffectiveLimit = FMath::Max(NumRecentLevelsToKeep, 0);
102 Цикл с условием — while (RecentlyUsedList.Num() > EffectiveLimit)
104   Вызывает RecentlyUsedList.RemoveAt(RecentlyUsedList.Num() - 1)
108 Объявляет — TSet<FString> InterestingLevels;
109 Вызывает InterestingLevels.Append(RecentlyUsedList)
110 Вызывает InterestingLevels.Append(FavoritesList)
111 Вызывает InterestingLevels.Append(MostRecentLevelByTab)
114 Вызывает SettingsPerLevel.RemoveAllSwap([&](const FActorPaletteMapEntry& Entry) { return !InterestingLevels.Contains(Entry.MapPath); })
```

<a id="sym-206176"></a>

## UActorPaletteSettings::TrimRecentList::__anon84f60b950202

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.cpp, строка 114 · function

```
UActorPaletteSettings::TrimRecentList::__anon84f60b950202(const FActorPaletteMapEntry& Entry)
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [&]
114 Возвращает !InterestingLevels.Contains(Entry.MapPath)
```

<a id="sym-206177"></a>

## FActorPaletteMapEntry::GetAsAssetData

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.h, строка 24 · prototype

```
FAssetData FActorPaletteMapEntry::GetAsAssetData() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206167)

<a id="sym-206178"></a>

## UActorPaletteSettings::UActorPaletteSettings

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.h, строка 34 · prototype

```
UActorPaletteSettings::UActorPaletteSettings()
```

[Разбор связанной реализации](symbols-0207.md#sym-206168)

<a id="sym-206179"></a>

## UActorPaletteSettings::PostEditChangeProperty

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.h, строка 70 · prototype

```
void UActorPaletteSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0207.md#sym-206169)

Комментарий исходника

```
~UObject interface
```

<a id="sym-206180"></a>

## UActorPaletteSettings::FindMapEntry

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.h, строка 74 · prototype

```
int32 UActorPaletteSettings::FindMapEntry(const FString & MapName) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206170)

<a id="sym-206181"></a>

## UActorPaletteSettings::FindLastLevelForTab

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.h, строка 75 · prototype

```
int32 UActorPaletteSettings::FindLastLevelForTab(int32 TabIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206172)

<a id="sym-206182"></a>

## UActorPaletteSettings::MarkAsRecentlyUsed

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.h, строка 78 · prototype

```
void UActorPaletteSettings::MarkAsRecentlyUsed(const FAssetData & MapAsset,int32 TabIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206173)

<a id="sym-206183"></a>

## UActorPaletteSettings::ToggleFavorite

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.h, строка 79 · prototype

```
void UActorPaletteSettings::ToggleFavorite(const FAssetData & MapAsset)
```

[Разбор связанной реализации](symbols-0207.md#sym-206174)

<a id="sym-206184"></a>

## UActorPaletteSettings::TrimRecentList

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteSettings.h, строка 80 · prototype

```
void UActorPaletteSettings::TrimRecentList()
```

[Разбор связанной реализации](symbols-0207.md#sym-206175)

<a id="sym-206185"></a>

## FActorPaletteStyle::Initialize

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteStyle.cpp, строка 18 · function

```
void FActorPaletteStyle::Initialize()
```

AST · строки 18–25

```
20 Если (!StyleInstance.IsValid())
22   Записывает в StyleInstance значение Create()
23   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-206186"></a>

## FActorPaletteStyle::Shutdown

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteStyle.cpp, строка 27 · function

```
void FActorPaletteStyle::Shutdown()
```

AST · строки 27–32

```
29 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
30 Вызывает ensure(StyleInstance.IsUnique())
31 Вызывает StyleInstance.Reset()
```

<a id="sym-206187"></a>

## FActorPaletteStyle::GetStyleSetName

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteStyle.cpp, строка 34 · function

```
FName FActorPaletteStyle::GetStyleSetName()
```

AST · строки 34–38

```
36 Объявляет — static FName StyleSetName(TEXT("ActorPaletteStyle"));
37 Возвращает StyleSetName
```

<a id="sym-206188"></a>

## FActorPaletteStyle::Create

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteStyle.cpp, строка 44 · function

```
TSharedRef<FSlateStyleSet> FActorPaletteStyle::Create()
```

AST · строки 44–65

```
46 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("ActorPaletteStyle"));
47 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("ActorPalette"))->GetBaseDir() / TEXT("Resources"))
49 Вызывает Style->Set("ActorPalette.OpenPluginWindow", new IMAGE_BRUSH(TEXT("ButtonIcon_40x"), Icon40x40))
51 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
53 Вызывает Style->Set("ActorPalette.ViewportTitleTextStyle", FTextBlockStyle(NormalText) .SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 18)) .SetColorAndOpacity(FLinearColor(1.0, 1.0f, 1.0f, 0.5f)) )
58 Вызывает Style->Set("ActorPalette.Palette", new IMAGE_BRUSH(TEXT("Palette_40x"), Icon40x40))
59 Вызывает Style->Set("ActorPalette.Palette.Small", new IMAGE_BRUSH(TEXT("Palette_40x"), Icon20x20))
60 Вызывает Style->Set("ActorPalette.TabIcon", new IMAGE_BRUSH(TEXT("Palette_16x"), Icon16x16))
62 Вызывает Style->Set("ActorPalette.ViewportTitleBackground", new BOX_BRUSH("GraphTitleBackground", FMargin(0)))
64 Возвращает Style
```

<a id="sym-206189"></a>

## FActorPaletteStyle::ReloadTextures

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteStyle.cpp, строка 69 · function

```
void FActorPaletteStyle::ReloadTextures()
```

AST · строки 69–75

```
71 Если (FSlateApplication::IsInitialized())
73   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-206190"></a>

## FActorPaletteStyle::Get

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteStyle.cpp, строка 77 · function

```
const ISlateStyle & FActorPaletteStyle::Get()
```

Границы Ctags · строки 77–80

```
79 Возвращает *StyleInstance
```

<a id="sym-206191"></a>

## SActorPaletteFavoriteEntry::SLATE_BEGIN_ARGS

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 27 · function

```
SActorPaletteFavoriteEntry::SLATE_BEGIN_ARGS(SActorPaletteFavoriteEntry)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-206192"></a>

## SActorPaletteFavoriteEntry::SLATE_END_ARGS

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 28 · function

```
SActorPaletteFavoriteEntry::SLATE_END_ARGS()
```

Границы Ctags · строки 28–82

```
32 Записывает в AssetData значение InAssetData
33 Записывает в VPC значение TypedViewportClient
35 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FSlateColor::UseForeground()) .OnClicked_Lambda([this]() { VPC->OpenWorldAsPalette(AssetData); FSlateApplication::Get().DismissAllMenus(); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked_Lambda([this]() { GetMutableDefault<UActorPaletteSettings>()->ToggleFavorite(AssetData); FSlateApplication::Get().DismissAllMenus(); return FReply::Handled(); }) .ToolTipText(LOCTEXT("ToggleFavoriteTooltip", "Mark this level as a favorite or remove it from the favorites list")) .ContentPadding(0) [ SNew(SImage) .Image_Lambda([this]() { return FAppStyle::GetBrush(GetDefault<UActorPaletteSettings>()->FavoritesList.Contains(AssetData.GetObjectPathString()) ? TEXT("Icons.Star") : TEXT("PropertyWindow.Favorites_Disabled")); }) ] ] +SHorizontalBox::Slot() .Padding(6.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Menu.Label") .Text(FText::Format(LOCTEXT("OpenFavoriteLevel_Label", "{0}"), FText::FromName(AssetData.AssetName))) .ToolTipText(FText::Format(LOCTEXT("OpenFavoriteLevel_Tooltip", "Use {0} as an Actor Palette"), FText::FromName(AssetData.PackageName))) ] ] ]
```

<a id="sym-206193"></a>

## SActorPaletteFavoriteEntry::SLATE_END_ARGS::__anon2a9bb1240102

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 41 · function

```
SActorPaletteFavoriteEntry::SLATE_END_ARGS::__anon2a9bb1240102()
```

Лямбда AST · строки 41–45

```
40 Захват лямбды — [this]
42 Вызывает VPC->OpenWorldAsPalette(AssetData)
43 Вызывает FSlateApplication::Get().DismissAllMenus()
44 Возвращает FReply::Handled()
```

<a id="sym-206194"></a>

## SActorPaletteFavoriteEntry::SLATE_END_ARGS::__anon2a9bb1240202

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 55 · function

```
SActorPaletteFavoriteEntry::SLATE_END_ARGS::__anon2a9bb1240202()
```

Лямбда AST · строки 55–59

```
54 Захват лямбды — [this]
56 Вызывает GetMutableDefault<UActorPaletteSettings>()->ToggleFavorite(AssetData)
57 Вызывает FSlateApplication::Get().DismissAllMenus()
58 Возвращает FReply::Handled()
```

<a id="sym-206195"></a>

## SActorPaletteFavoriteEntry::SLATE_END_ARGS::__anon2a9bb1240302

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 65 · function

```
SActorPaletteFavoriteEntry::SLATE_END_ARGS::__anon2a9bb1240302()
```

Лямбда AST · строки 65–69

```
64 Захват лямбды — [this]
66 Возвращает FAppStyle::GetBrush(GetDefault<UActorPaletteSettings>()->FavoritesList.Contains(AssetData.GetObjectPathString()) ? TEXT("Icons.Star") : TEXT("PropertyWindow.Favorites_Disabled"))
```

<a id="sym-206196"></a>

## SActorPaletteViewportToolbar::SLATE_BEGIN_ARGS

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 95 · function

```
SActorPaletteViewportToolbar::SLATE_BEGIN_ARGS(SActorPaletteViewportToolbar)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-206197"></a>

## SActorPaletteViewportToolbar::SLATE_END_ARGS

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 96 · prototype

```
SActorPaletteViewportToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-206198"></a>

## SActorPaletteViewportToolbar::GenerateShowMenu

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 101 · prototype

```
TSharedRef<SWidget> SActorPaletteViewportToolbar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206205)

Комментарий исходника

```
SCommonEditorViewportToolbarBase interface
```

<a id="sym-206199"></a>

## SActorPaletteViewportToolbar::ExtendLeftAlignedToolbarSlots

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 102 · prototype

```
void SActorPaletteViewportToolbar::ExtendLeftAlignedToolbarSlots(TSharedPtr<SHorizontalBox> MainBoxPtr,TSharedPtr<SViewportToolBar> ParentToolBarPtr) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206206)

<a id="sym-206200"></a>

## SActorPaletteViewportToolbar::GetOwnerViewport

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 105 · prototype

```
SActorPaletteViewport & SActorPaletteViewportToolbar::GetOwnerViewport() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206203)

<a id="sym-206201"></a>

## SActorPaletteViewportToolbar::GetMapMenuLabel

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 106 · prototype

```
FText SActorPaletteViewportToolbar::GetMapMenuLabel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-206202"></a>

## SActorPaletteViewportToolbar::GenerateMapMenu

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 107 · prototype

```
TSharedRef<SWidget> SActorPaletteViewportToolbar::GenerateMapMenu() const
```

Реализация для этой записи пока не установлена.

<a id="sym-206203"></a>

## SActorPaletteViewportToolbar::GetOwnerViewport

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 112 · function

```
SActorPaletteViewport & SActorPaletteViewportToolbar::GetOwnerViewport() const
```

Границы Ctags · строки 112–115

```
114 Возвращает StaticCastSharedRef<SActorPaletteViewport, SEditorViewport>(GetInfoProvider().GetViewportWidget()).Get()
```

<a id="sym-206204"></a>

## SActorPaletteViewportToolbar::Construct

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 117 · function

```
void SActorPaletteViewportToolbar::Construct(const FArguments & InArgs,TSharedPtr<class ICommonEditorViewportToolbarInfoProvider> InInfoProvider,FOnGetContent && InSelectMapMenu)
```

AST · строки 117–121

```
119 Записывает в SelectMapMenuCallback значение MoveTemp(InSelectMapMenu)
120 Вызывает SCommonEditorViewportToolbarBase::Construct(SCommonEditorViewportToolbarBase::FArguments(), InInfoProvider)
```

<a id="sym-206205"></a>

## SActorPaletteViewportToolbar::GenerateShowMenu

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 123 · function

```
TSharedRef<SWidget> SActorPaletteViewportToolbar::GenerateShowMenu() const
```

AST · строки 123–137

```
125 Вызывает GetInfoProvider().OnFloatingButtonClicked()
127 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
129 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
130 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
132 Вызывает ShowMenuBuilder.AddMenuEntry(FActorPaletteCommands::Get().ToggleGameView)
133 Вызывает ShowMenuBuilder.AddMenuEntry(FActorPaletteCommands::Get().ResetCameraView)
136 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-206206"></a>

## SActorPaletteViewportToolbar::ExtendLeftAlignedToolbarSlots

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 139 · function

```
void SActorPaletteViewportToolbar::ExtendLeftAlignedToolbarSlots(TSharedPtr<SHorizontalBox> MainBoxPtr,TSharedPtr<SViewportToolBar> ParentToolBarPtr) const
```

AST · строки 139–153

```
141 Объявляет — const FMargin ToolbarSlotPadding(2.0f, 2.0f);
143 Операция — MainBoxPtr->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .Label(LOCTEXT("MapMenu_Label", "Choose Level")) .OnGetMenuContent(SelectMapMenuCallback) .Cursor(EMouseCursor::Default) .ParentToolBar(ParentToolBarPtr) ]
```

<a id="sym-206207"></a>

## SActorPaletteViewport::~SActorPaletteViewport

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 158 · function

```
SActorPaletteViewport::~SActorPaletteViewport()
```

Передаёт управление TypedViewportClient.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает TypedViewportClient.Reset()
```

<a id="sym-206208"></a>

## SActorPaletteViewport::Construct

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 163 · function

```
void SActorPaletteViewport::Construct(const FArguments & InArgs,TSharedPtr<class FActorPaletteViewportClient> InViewportClient,int32 InTabIndex)
```

AST · строки 163–261

```
165 Записывает в TypedViewportClient значение InViewportClient
166 Записывает в TabIndex значение InTabIndex
168 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
170 Объявляет — TSharedRef<SOverlay> MyOverlay = SNew(SOverlay) +SOverlay::Slot() [ ChildSlot.GetWidget() ];
177 Операция — MyOverlay->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return TypedViewportClient->GetCurrentWorldAssetData().IsValid() ? EVisibility::Collapsed : EVisibility::Visible; }) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 32.0f, 0.0f) .VAlign(VAlign_Fill) [ SNew(SButton) .Text(LOCTEXT("QuickButtonLabel_ReloadLastMap", "Open Last Level")) .VAlign(VAlign_Center) .Visibility_Lambda([this]() { return (GetDefault<UActorPaletteSettings>()->FindLastLevelForTab(TabIndex) != INDEX_NONE) ? EVisibility::Visible : EVisibility::Collapsed; }) .ToolTipText_Lambda([this]() { const UActorPaletteSettings* Settings = GetDefault<UActorPaletteSettings>(); const int32 LastLevelForTabIndex = Settings->FindLastLevelForTab(TabIndex); return (LastLevelForTabIndex != INDEX_NONE) ? FText::Format(LOCTEXT("QuickButtonTooltip_ReloadLastMap", "Use {0} as an Actor Palette"), FText::FromName(Settings->SettingsPerLevel[LastLevelForTabIndex].GetAsAssetData().PackageName)) : FText::GetEmpty(); }) .OnClicked_Lambda([this]() { const UActorPaletteSettings* Settings = GetDefault<UActorPaletteSettings>(); int32 LastLevelIndex = Settings->FindLastLevelForTab(TabIndex); if (LastLevelIndex != INDEX_NONE) { TypedViewportClient->OpenWorldAsPalette(Settings->SettingsPerLevel[LastLevelIndex].GetAsAssetData()); } return FReply::Handled(); }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SComboButton) .OnGetMenuContent(this, &SActorPaletteViewport::GenerateMapMenu) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("QuickButtonLabel_ChooseMap", "Choose Level")) .ToolTipText(LOCTEXT("QuickButtonTooltip_ChooseMap", "Choose a Level to use as an Actor Palette")) ] ] ]
232 Операция — MyOverlay->AddSlot() .VAlign(VAlign_Bottom) [ SNew(SBorder) .BorderImage(FActorPaletteStyle::Get().GetBrush("ActorPalette.ViewportTitleBackground")) .HAlign(HAlign_Fill) .Visibility(EVisibility::HitTestInvisible) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SScaleBox) .HAlign(HAlign_Center) .StretchDirection(EStretchDirection::DownOnly) .Stretch(EStretch::ScaleToFit) [ SNew(STextBlock) .TextStyle(FActorPaletteStyle::Get(), "ActorPalette.ViewportTitleTextStyle") .Text(this, &SActorPaletteViewport::GetTitleText) ] ] ] ]
257 Операция — this->ChildSlot [ MyOverlay ]
```

<a id="sym-206209"></a>

## SActorPaletteViewport::Construct::__anon2a9bb1240402

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 182 · function

```
SActorPaletteViewport::Construct::__anon2a9bb1240402()
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [this]
182 Возвращает TypedViewportClient->GetCurrentWorldAssetData().IsValid() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-206210"></a>

## SActorPaletteViewport::Construct::__anon2a9bb1240502

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 193 · function

```
SActorPaletteViewport::Construct::__anon2a9bb1240502()
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [this]
194 Возвращает (GetDefault<UActorPaletteSettings>()->FindLastLevelForTab(TabIndex) != INDEX_NONE) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-206211"></a>

## SActorPaletteViewport::Construct::__anon2a9bb1240602

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 197 · function

```
SActorPaletteViewport::Construct::__anon2a9bb1240602()
```

Лямбда AST · строки 197–203

```
196 Захват лямбды — [this]
198 Объявляет — const UActorPaletteSettings* Settings = GetDefault<UActorPaletteSettings>();
199 Объявляет — const int32 LastLevelForTabIndex = Settings->FindLastLevelForTab(TabIndex);
200 Возвращает (LastLevelForTabIndex != INDEX_NONE) ? FText::Format(LOCTEXT("QuickButtonTooltip_ReloadLastMap", "Use {0} as an Actor Palette"), FText::FromName(Settings->SettingsPerLevel[LastLevelForTabIndex].GetAsAssetData().PackageName)) : FText::GetEmpty()
```

<a id="sym-206212"></a>

## SActorPaletteViewport::Construct::__anon2a9bb1240702

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 205 · function

```
SActorPaletteViewport::Construct::__anon2a9bb1240702()
```

Лямбда AST · строки 205–213

```
204 Захват лямбды — [this]
206 Объявляет — const UActorPaletteSettings* Settings = GetDefault<UActorPaletteSettings>();
207 Объявляет — int32 LastLevelIndex = Settings->FindLastLevelForTab(TabIndex);
208 Если (LastLevelIndex != INDEX_NONE)
210   Вызывает TypedViewportClient->OpenWorldAsPalette(Settings->SettingsPerLevel[LastLevelIndex].GetAsAssetData())
212 Возвращает FReply::Handled()
```

<a id="sym-206213"></a>

## SActorPaletteViewport::BuildViewportToolbar

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 263 · function

```
TSharedPtr<SWidget> SActorPaletteViewport::BuildViewportToolbar()
```

AST · строки 263–266

```
265 Возвращает SNew(SActorPaletteViewportToolbar, SharedThis(this), FOnGetContent::CreateSP(this, &SActorPaletteViewport::GenerateMapMenu))
```

<a id="sym-206214"></a>

## SActorPaletteViewport::MakeEditorViewportClient

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 268 · function

```
TSharedRef<FEditorViewportClient> SActorPaletteViewport::MakeEditorViewportClient()
```

Возвращает результат TypedViewportClient.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает TypedViewportClient.ToSharedRef()
```

<a id="sym-206215"></a>

## SActorPaletteViewport::BindCommands

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 273 · function

```
void SActorPaletteViewport::BindCommands()
```

AST · строки 273–289

```
275 Вызывает SEditorViewport::BindCommands()
277 Вызывает FActorPaletteCommands::Register()
278 Объявляет — const FActorPaletteCommands& Commands = FActorPaletteCommands::Get();
280 Вызывает CommandList->MapAction( Commands.ToggleGameView, FExecuteAction::CreateLambda([this]() { TypedViewportClient->SetGameView(!TypedViewportClient->IsInGameView()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return TypedViewportClient->IsInGameView(); }))
286 Вызывает CommandList->MapAction( Commands.ResetCameraView, FExecuteAction::CreateLambda([this]() { TypedViewportClient->ResetCameraView(); }))
```

<a id="sym-206216"></a>

## SActorPaletteViewport::BindCommands::__anon2a9bb1240802

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 282 · function

```
SActorPaletteViewport::BindCommands::__anon2a9bb1240802()
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [this]
282 Вызывает TypedViewportClient->SetGameView(!TypedViewportClient->IsInGameView())
```

<a id="sym-206217"></a>

## SActorPaletteViewport::BindCommands::__anon2a9bb1240902

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 284 · function

```
SActorPaletteViewport::BindCommands::__anon2a9bb1240902()
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [this]
284 Возвращает TypedViewportClient->IsInGameView()
```

<a id="sym-206218"></a>

## SActorPaletteViewport::BindCommands::__anon2a9bb1240a02

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 288 · function

```
SActorPaletteViewport::BindCommands::__anon2a9bb1240a02()
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — [this]
288 Вызывает TypedViewportClient->ResetCameraView()
```

<a id="sym-206219"></a>

## SActorPaletteViewport::OnFocusViewportToSelection

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 291 · function

```
void SActorPaletteViewport::OnFocusViewportToSelection()
```

AST · строки 291–295

```
292 Пустое тело функции.
```

<a id="sym-206220"></a>

## SActorPaletteViewport::GetViewportWidget

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 297 · function

```
TSharedRef<class SEditorViewport> SActorPaletteViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает SharedThis(this)
```

<a id="sym-206221"></a>

## SActorPaletteViewport::GetExtenders

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 302 · function

```
TSharedPtr<FExtender> SActorPaletteViewport::GetExtenders() const
```

AST · строки 302–306

```
304 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
305 Возвращает Result
```

<a id="sym-206222"></a>

## SActorPaletteViewport::OnFloatingButtonClicked

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 308 · function

```
void SActorPaletteViewport::OnFloatingButtonClicked()
```

AST · строки 308–310

```
309 Пустое тело функции.
```

<a id="sym-206223"></a>

## SActorPaletteViewport::GetTitleText

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 312 · function

```
FText SActorPaletteViewport::GetTitleText() const
```

AST · строки 312–323

```
314 Объявляет — const FName CurrentMapName = TypedViewportClient->GetCurrentWorldAssetData().PackageName;
315 Если (CurrentMapName == NAME_None)
317   Возвращает LOCTEXT("ActorPaletteViewportTitle_NoMap", "Choose a level to use as a palette")
319 Иначе
321   Возвращает FText::Format(LOCTEXT("ActorPaletteViewportTitle_MapName", "{0}"), FText::FromName(CurrentMapName))
```

<a id="sym-206224"></a>

## SActorPaletteViewport::GenerateMapMenu

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 325 · function

```
TSharedRef<SWidget> SActorPaletteViewport::GenerateMapMenu() const
```

AST · строки 325–496

```
327 Объявляет — const FActorPaletteCommands& Actions = FActorPaletteCommands::Get();
328 Объявляет — UActorPaletteSettings* Settings = GetMutableDefault<UActorPaletteSettings>();
330 Объявляет — TSharedPtr<FExtender> MenuExtender = GetExtenders();
332 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
333 Объявляет — FMenuBuilder InMenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList, MenuExtender);
335 Вызывает InMenuBuilder.PushCommandList(CommandList.ToSharedRef())
336 Если (MenuExtender.IsValid())
338   Вызывает InMenuBuilder.PushExtender(MenuExtender.ToSharedRef())
343 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("OpenLevelFromPicker_Label", "Open Level..."), LOCTEXT("OpenLevelFromPicker_Tooltip", "Select an existing level asset to use as an Actor Palette"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& SubMenuBuilder) { FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); // Configure filter for asset picker FAssetPickerConfig Config; Config.Filter.ClassPaths.Add(UWorld::StaticClass()->GetClassPathName()); Config.InitialAssetViewType = EAssetViewType::List; Config.OnAssetSelected = FOnAssetSelected::CreateLambda([this](const FAssetData& AssetData) { TypedViewportClient->OpenWorldAsPalette(AssetData); FSlateApplication::Get().DismissAllMenus(); }); Config.bAllowDragging = false; Config.bAllowNullSelection = true; Config.bFocusSearchBoxWhenOpened = true; Config.InitialAssetSelection = TypedViewportClient->GetCurrentWorldAssetData(); TSharedRef<SWidget> ChooseMapWidget = SNew(SBox) .WidthOverride(300.f) .HeightOverride(300.f) [ ContentBrowserModule.Get().CreateAssetPicker(Config) ]; SubMenuBuilder.BeginSection("Browse", LOCTEXT("BrowseHeader", "Browse")); SubMenuBuilder.AddWidget(ChooseMapWidget, FText::GetEmpty()); SubMenuBuilder.EndSection(); }) )
381 Объявляет — TArray<FAssetData> SelectedAssets;
382 Вызывает GEditor->GetContentBrowserSelections(/*out*/ SelectedAssets)
384 Объявляет — int32 NumLeftAllowedFromContentBrowser = 4;
385 Перебор — for (FAssetData& Asset : SelectedAssets)
387   Если (Asset.AssetClassPath == UWorld::StaticClass()->GetClassPathName())
389     Объявляет — FUIAction Action;
390     Вызывает Action.ExecuteAction.BindLambda([this, Asset]() { TypedViewportClient->OpenWorldAsPalette(Asset); })
395     Вызывает InMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OpenSelectedLevelFromCB_Label", "Open {0} (from Content Browser)"), FText::FromName(Asset.AssetName)), FText::Format(LOCTEXT("OpenSelectedLevelFromCB_Tooltip", "Use {0} as an Actor Palette"), FText::FromName(Asset.PackageName)), FSlateIcon(), Action)
401     Операция — --NumLeftAllowedFromContentBrowser
402     Если (NumLeftAllowedFromContentBrowser == 0)
404       Выходит из ближайшего цикла или switch — break;
412 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("OpenLevelFromRecentList_Label", "Recent Levels"), LOCTEXT("OpenLevelFromRecentList_Tooltip", "Select a level recently used as an Actor Palette"), FNewMenuDelegate::CreateLambda([this, Settings](FMenuBuilder& SubMenuBuilder) { bool bAddedAnyRecent = false; for (const FString& RecentEntry : Settings->RecentlyUsedList) { const int32 SettingsIndex = Settings->FindMapEntry(RecentEntry); if (ensure(SettingsIndex != INDEX_NONE)) { FAssetData Asset = Settings->SettingsPerLevel[SettingsIndex].GetAsAssetData(); bAddedAnyRecent = true; FUIAction Action; Action.ExecuteAction.BindLambda([this, Asset]() { TypedViewportClient->OpenWorldAsPalette(Asset); }); SubMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OpenRecentLevel_Label", "{0}"), FText::FromName(Asset.AssetName)), FText::Format(LOCTEXT("OpenRecentLevel_Tooltip", "Use {0} as an Actor Palette"), FText::FromName(Asset.PackageName)), FSlateIcon(), Action); } } if (!bAddedAnyRecent) { const FText NoRecents = LOCTEXT("NoRecents_Label", "There are no recent levels"); SubMenuBuilder.AddMenuEntry(NoRecents, NoRecents, FSlateIcon(), FUIAction()); } }) )
451 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("OpenLevelFromFavoriteList_Label", "Favorite Levels"), LOCTEXT("OpenLevelFromFavoriteList_Tooltip", "Select a favorite level as an Actor Palette"), FNewMenuDelegate::CreateLambda([this, Settings](FMenuBuilder& SubMenuBuilder) { if (TypedViewportClient->GetCurrentWorldAssetData().IsValid()) { SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("FavoritesMenu_CurrentMap", "Current Level")); SubMenuBuilder.AddWidget(SNew(SActorPaletteFavoriteEntry, TypedViewportClient->GetCurrentWorldAssetData(), TypedViewportClient), FText::GetEmpty()); SubMenuBuilder.EndSection(); } SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("FavoritesMenu_FavoritesList", "Favorites")); bool bAddedAnyFavorites = false; for (const FString& FavoriteEntry : Settings->FavoritesList) { const int32 SettingsIndex = Settings->FindMapEntry(FavoriteEntry); if (ensure(SettingsIndex != INDEX_NONE)) { FAssetData Asset = Settings->SettingsPerLevel[SettingsIndex].GetAsAssetData(); bAddedAnyFavorites = true; SubMenuBuilder.AddWidget(SNew(SActorPaletteFavoriteEntry, Asset, TypedViewportClient), FText::GetEmpty()); } } if (!bAddedAnyFavorites) { const FText NoFavorites = LOCTEXT("NoFavorites_Label", "There are no favorite levels"); SubMenuBuilder.AddMenuEntry(NoFavorites, NoFavorites, FSlateIcon(), FUIAction()); } SubMenuBuilder.EndSection(); }) )
489 Вызывает InMenuBuilder.PopCommandList()
490 Если (MenuExtender.IsValid())
492   Вызывает InMenuBuilder.PopExtender()
495 Возвращает InMenuBuilder.MakeWidget()
```

<a id="sym-206225"></a>

## SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1240b02

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 347 · function

```
SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1240b02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 347–375

```
346 Захват лямбды — [this]
348 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
351 Объявляет — FAssetPickerConfig Config;
352 Вызывает Config.Filter.ClassPaths.Add(UWorld::StaticClass()->GetClassPathName())
353 Записывает в Config.InitialAssetViewType значение EAssetViewType::List
354 Записывает в Config.OnAssetSelected значение FOnAssetSelected::CreateLambda([this](const FAssetData& AssetData) { TypedViewportClient->OpenWorldAsPalette(AssetData); FSlateApplication::Get().DismissAllMenus(); })
359 Записывает в Config.bAllowDragging значение false
360 Записывает в Config.bAllowNullSelection значение true
361 Записывает в Config.bFocusSearchBoxWhenOpened значение true
362 Записывает в Config.InitialAssetSelection значение TypedViewportClient->GetCurrentWorldAssetData()
364 Объявляет — TSharedRef<SWidget> ChooseMapWidget = SNew(SBox) .WidthOverride(300.f) .HeightOverride(300.f) [ ContentBrowserModule.Get().CreateAssetPicker(Config) ];
372 Вызывает SubMenuBuilder.BeginSection("Browse", LOCTEXT("BrowseHeader", "Browse"))
373 Вызывает SubMenuBuilder.AddWidget(ChooseMapWidget, FText::GetEmpty())
374 Вызывает SubMenuBuilder.EndSection()
```

<a id="sym-206226"></a>

## SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1240b02::__anon2a9bb1240c02

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 355 · function

```
SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1240b02::__anon2a9bb1240c02(const FAssetData& AssetData)
```

Лямбда AST · строки 355–358

```
354 Захват лямбды — [this]
356 Вызывает TypedViewportClient->OpenWorldAsPalette(AssetData)
357 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-206227"></a>

## SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1240d02

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 391 · function

```
SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1240d02()
```

Лямбда AST · строки 391–393

```
390 Захват лямбды — [this, Asset]
392 Вызывает TypedViewportClient->OpenWorldAsPalette(Asset)
```

<a id="sym-206228"></a>

## SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1240e02

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 416 · function

```
SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1240e02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 416–445

```
415 Захват лямбды — [this, Settings]
417 Объявляет — bool bAddedAnyRecent = false;
418 Перебор — for (const FString& RecentEntry : Settings->RecentlyUsedList)
420   Объявляет — const int32 SettingsIndex = Settings->FindMapEntry(RecentEntry);
421   Если (ensure(SettingsIndex != INDEX_NONE))
423     Объявляет — FAssetData Asset = Settings->SettingsPerLevel[SettingsIndex].GetAsAssetData();
424     Записывает в bAddedAnyRecent значение true
426     Объявляет — FUIAction Action;
427     Вызывает Action.ExecuteAction.BindLambda([this, Asset]() { TypedViewportClient->OpenWorldAsPalette(Asset); })
432     Вызывает SubMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OpenRecentLevel_Label", "{0}"), FText::FromName(Asset.AssetName)), FText::Format(LOCTEXT("OpenRecentLevel_Tooltip", "Use {0} as an Actor Palette"), FText::FromName(Asset.PackageName)), FSlateIcon(), Action)
440 Если (!bAddedAnyRecent)
442   Объявляет — const FText NoRecents = LOCTEXT("NoRecents_Label", "There are no recent levels");
443   Вызывает SubMenuBuilder.AddMenuEntry(NoRecents, NoRecents, FSlateIcon(), FUIAction())
```

<a id="sym-206229"></a>

## SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1240e02::__anon2a9bb1240f02

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 428 · function

```
SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1240e02::__anon2a9bb1240f02()
```

Лямбда AST · строки 428–430

```
427 Захват лямбды — [this, Asset]
429 Вызывает TypedViewportClient->OpenWorldAsPalette(Asset)
```

<a id="sym-206230"></a>

## SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1241002

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.cpp, строка 455 · function

```
SActorPaletteViewport::GenerateMapMenu::__anon2a9bb1241002(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 455–485

```
454 Захват лямбды — [this, Settings]
456 Если (TypedViewportClient->GetCurrentWorldAssetData().IsValid())
458   Вызывает SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("FavoritesMenu_CurrentMap", "Current Level"))
459   Вызывает SubMenuBuilder.AddWidget(SNew(SActorPaletteFavoriteEntry, TypedViewportClient->GetCurrentWorldAssetData(), TypedViewportClient), FText::GetEmpty())
460   Вызывает SubMenuBuilder.EndSection()
463 Вызывает SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("FavoritesMenu_FavoritesList", "Favorites"))
465 Объявляет — bool bAddedAnyFavorites = false;
466 Перебор — for (const FString& FavoriteEntry : Settings->FavoritesList)
468   Объявляет — const int32 SettingsIndex = Settings->FindMapEntry(FavoriteEntry);
469   Если (ensure(SettingsIndex != INDEX_NONE))
471     Объявляет — FAssetData Asset = Settings->SettingsPerLevel[SettingsIndex].GetAsAssetData();
472     Записывает в bAddedAnyFavorites значение true
474     Вызывает SubMenuBuilder.AddWidget(SNew(SActorPaletteFavoriteEntry, Asset, TypedViewportClient), FText::GetEmpty())
478 Если (!bAddedAnyFavorites)
480   Объявляет — const FText NoFavorites = LOCTEXT("NoFavorites_Label", "There are no favorite levels");
481   Вызывает SubMenuBuilder.AddMenuEntry(NoFavorites, NoFavorites, FSlateIcon(), FUIAction())
484 Вызывает SubMenuBuilder.EndSection()
```

<a id="sym-206231"></a>

## SActorPaletteViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 17 · function

```
SActorPaletteViewport::SLATE_BEGIN_ARGS(SActorPaletteViewport)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-206232"></a>

## SActorPaletteViewport::~SActorPaletteViewport

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 20 · prototype

```
SLATE_END_ARGS () SActorPaletteViewport::~SActorPaletteViewport()
```

Реализация для этой записи пока не установлена.

<a id="sym-206233"></a>

## SActorPaletteViewport::Construct

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 22 · prototype

```
void SActorPaletteViewport::Construct(const FArguments & InArgs,TSharedPtr<FActorPaletteViewportClient> InViewportClient,int32 InTabIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206208)

<a id="sym-206234"></a>

## SActorPaletteViewport::BuildViewportToolbar

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 26 · prototype

```
TSharedPtr<SWidget> SActorPaletteViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0207.md#sym-206213)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-206235"></a>

## SActorPaletteViewport::MakeEditorViewportClient

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 27 · prototype

```
TSharedRef<FEditorViewportClient> SActorPaletteViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0207.md#sym-206214)

<a id="sym-206236"></a>

## SActorPaletteViewport::BindCommands

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 28 · prototype

```
void SActorPaletteViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0207.md#sym-206215)

<a id="sym-206237"></a>

## SActorPaletteViewport::OnFocusViewportToSelection

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 29 · prototype

```
void SActorPaletteViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0207.md#sym-206219)

<a id="sym-206238"></a>

## SActorPaletteViewport::GetViewportWidget

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 33 · prototype

```
TSharedRef<SEditorViewport> SActorPaletteViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0207.md#sym-206220)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-206239"></a>

## SActorPaletteViewport::GetExtenders

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 34 · prototype

```
TSharedPtr<FExtender> SActorPaletteViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206221)

<a id="sym-206240"></a>

## SActorPaletteViewport::OnFloatingButtonClicked

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 35 · prototype

```
void SActorPaletteViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0207.md#sym-206222)

<a id="sym-206241"></a>

## SActorPaletteViewport::GetTitleText

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 39 · prototype

```
FText SActorPaletteViewport::GetTitleText() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206223)

<a id="sym-206242"></a>

## SActorPaletteViewport::GenerateMapMenu

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewport.h, строка 40 · prototype

```
TSharedRef<SWidget> SActorPaletteViewport::GenerateMapMenu() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206224)

<a id="sym-206243"></a>

## FActorPaletteViewportClient::FActorPaletteViewportClient

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.cpp, строка 21 · function

```
FActorPaletteViewportClient::FActorPaletteViewportClient(int32 InTabIndex)
```

AST · строки 21–39

```
22 Инициализирует — : FEditorViewportClient(nullptr, nullptr, nullptr) , TabIndex(InTabIndex)
25 Вызывает SetViewModes(VMI_Lit, VMI_Lit)
30 Записывает в MyBGColor значение FLinearColor::Black
32 Вызывает SetRealtime(false)
34 Записывает в PreviewScene значение &OwnedPreviewScene
36 Записывает в EngineShowFlags.Selection значение true
37 Записывает в EngineShowFlags.SelectionOutline значение true
38 Записывает в EngineShowFlags.Grid значение false
```

<a id="sym-206244"></a>

## FActorPaletteViewportClient::InputKey

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.cpp, строка 41 · function

```
bool FActorPaletteViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

AST · строки 41–131

```
43 Если (InEventArgs.Key == EKeys::LeftMouseButton)
45   Если (FSlateApplication::Get().IsDragDropping())
52     Возвращает true
55   Объявляет — const int32 HitX = InEventArgs.Viewport->GetMouseX();
56   Объявляет — const int32 HitY = InEventArgs.Viewport->GetMouseY();
59   Объявляет — FVector RawMouseDelta = MouseDeltaTracker->GetRawDelta();
64   Объявляет — bool bNoMouseMovment = RawMouseDelta.SizeSquared() < MOUSE_CLICK_DRAG_DELTA && GEditor->MouseMovement.SizeSquared() < MOUSE_CLICK_DRAG_DELTA;
66   Если (bNoMouseMovment && !MouseDeltaTracker->WasExternalMovement())
70   Иначе
72     Объявляет — HHitProxy* HitProxy = InEventArgs.Viewport->GetHitProxy(HitX, HitY);
75     Если (HActor* ActorProxy = HitProxyCast<HActor>(HitProxy))
77       Если ((ActorProxy->Actor != nullptr) && !ActorProxy->Actor->IsLockLocation())
79         Объявляет — TArray<UObject*> Assets;
80         Вызывает ActorProxy->Actor->GetReferencedContentObjects(Assets)
82         Если ((Assets.Num() > 0) && (Assets[0] != nullptr))
84           Объявляет — USelection* CBSelection = GEditor->GetSelectedActors();
85           Вызывает CBSelection->Select(ActorProxy->Actor, true)
86           Вызывает ActorProxy->Actor->MarkComponentsRenderStateDirty()
87           Вызывает Invalidate()
88           Вызывает FSlateApplication::Get().CancelDragDrop()
90           Объявляет — const FVector2D CurrentCursorPosition = FSlateApplication::Get().GetCursorPos();
91           Объявляет — const FVector2D LastCursorPosition = FSlateApplication::Get().GetLastCursorPos();
93           Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOperation = FAssetDragDropOp::New(FAssetData(Assets[0], true));
95           Объявляет — TSet<FKey> PressedMouseButtons;
96           Вызывает PressedMouseButtons.Add(InEventArgs.Key)
98           Объявляет — FModifierKeysState ModifierKeyState;
100           Объявляет — FPointerEvent FakePointerEvent( FSlateApplication::Get().GetUserIndexForMouse(), FSlateApplicationBase::CursorPointerIndex, CurrentCursorPosition, LastCursorPosition, PressedMouseButtons, EKeys::Invalid, 0, ModifierKeyState);
112           Объявляет — FDragDropEvent DragDropEvent(FakePointerEvent, DragDropOperation);
114           Объявляет — TSharedPtr<SWindow> OwnerWindow = FSlateApplication::Get().FindWidgetWindow(GetEditorViewportWidget().ToSharedRef());
116           Вызывает FSlateApplication::Get().ProcessDragEnterEvent(OwnerWindow.ToSharedRef(), DragDropEvent)
123   Возвращает true
125 Иначе
127   Объявляет — FInputKeyEventArgs Args = InEventArgs;
128   Записывает в Args.Key значение (InEventArgs.Key == EKeys::RightMouseButton) ? EKeys::LeftMouseButton : InEventArgs.Key
129   Возвращает FEditorViewportClient::InputKey(Args)
```

<a id="sym-206245"></a>

## FActorPaletteViewportClient::GetBackgroundColor

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.cpp, строка 133 · function

```
FLinearColor FActorPaletteViewportClient::GetBackgroundColor() const
```

AST · строки 133–136

```
135 Возвращает MyBGColor
```

<a id="sym-206246"></a>

## FActorPaletteViewportClient::Tick

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.cpp, строка 138 · function

```
void FActorPaletteViewportClient::Tick(float DeltaSeconds)
```

AST · строки 138–146

```
140 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
142 Если ( this->IsRealtime() )
144   Вызывает OwnedPreviewScene.GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-206247"></a>

## FActorPaletteViewportClient::OpenWorldAsPalette

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.cpp, строка 148 · function

```
void FActorPaletteViewportClient::OpenWorldAsPalette(const FAssetData & InSourceWorldAsset)
```

AST · строки 148–190

```
150 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("LoadingLevelAsPalette", "Loading Level into Actor Palette..."));
152 Объявляет — UWorld* TargetWorld = OwnedPreviewScene.GetWorld();
154 Если (CurrentLevelStreaming != nullptr)
156   Вызывает CurrentLevelStreaming->SetIsRequestingUnloadAndRemoval(true)
157   Вызывает TargetWorld->FlushLevelStreaming(EFlushLevelStreamingType::Full)
158   Записывает в CurrentLevelStreaming значение nullptr
162 Записывает в SourceWorldAsset значение InSourceWorldAsset
163 Если (UWorld* SourceWorld = Cast<UWorld>(SourceWorldAsset.GetAsset()))
165   Объявляет — bool bSucceeded;
166   Объявляет — ULevelStreamingDynamic* NewLevel = ULevelStreamingDynamic::LoadLevelInstance(TargetWorld, SourceWorld->GetPathName(), FVector::ZeroVector, FRotator::ZeroRotator, /*out*/ bSucceeded);
168   Если (bSucceeded)
172     Вызывает NewLevel->RenameForPIE(1)
174     Записывает в CurrentLevelStreaming значение NewLevel
176     Вызывает TargetWorld->FlushLevelStreaming(EFlushLevelStreamingType::Full)
178     Записывает в TargetWorld->EditorViews значение SourceWorld->EditorViews
180     Вызывает ResetCameraView()
185 Объявляет — UActorPaletteSettings* Settings = GetMutableDefault<UActorPaletteSettings>();
186 Вызывает Settings->MarkAsRecentlyUsed(SourceWorldAsset, TabIndex)
189 Вызывает Invalidate()
```

<a id="sym-206248"></a>

## FActorPaletteViewportClient::ResetCameraView

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.cpp, строка 192 · function

```
void FActorPaletteViewportClient::ResetCameraView()
```

AST · строки 192–205

```
194 Объявляет — UWorld* World = OwnedPreviewScene.GetWorld();
196 Если (World->EditorViews.IsValidIndex(GetViewportType()))
198   Объявляет — FLevelViewportInfo& ViewportInfo = World->EditorViews[GetViewportType()];
199   Вызывает SetInitialViewTransform( GetViewportType(), ViewportInfo.CamPosition, ViewportInfo.CamRotation, ViewportInfo.CamOrthoZoom)
```

<a id="sym-206249"></a>

## FActorPaletteViewportClient::FActorPaletteViewportClient

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.h, строка 19 · prototype

```
FActorPaletteViewportClient::FActorPaletteViewportClient(int32 InTabIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206243)

<a id="sym-206250"></a>

## FActorPaletteViewportClient::InputKey

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.h, строка 22 · prototype

```
bool FActorPaletteViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0207.md#sym-206244)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-206251"></a>

## FActorPaletteViewportClient::GetBackgroundColor

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.h, строка 26 · prototype

```
FLinearColor FActorPaletteViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206245)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-206252"></a>

## FActorPaletteViewportClient::Tick

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.h, строка 27 · prototype

```
void FActorPaletteViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0207.md#sym-206246)

<a id="sym-206253"></a>

## FActorPaletteViewportClient::OpenWorldAsPalette

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.h, строка 30 · prototype

```
void FActorPaletteViewportClient::OpenWorldAsPalette(const FAssetData & SourceWorldAsset)
```

[Разбор связанной реализации](symbols-0207.md#sym-206247)

<a id="sym-206254"></a>

## FActorPaletteViewportClient::GetCurrentWorldAssetData

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.h, строка 31 · function

```
FAssetData FActorPaletteViewportClient::GetCurrentWorldAssetData() const
```

AST · строки 31–31

```
31 Возвращает SourceWorldAsset
```

<a id="sym-206255"></a>

## FActorPaletteViewportClient::SetOwnerWidget

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.h, строка 33 · function

```
void FActorPaletteViewportClient::SetOwnerWidget(const TWeakPtr<SEditorViewport> OwnerPtr)
```

Выполняет присваивание EditorViewportWidget из OwnerPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в EditorViewportWidget значение OwnerPtr
```

<a id="sym-206256"></a>

## FActorPaletteViewportClient::ResetCameraView

Plugins/Experimental/ActorPalette/Source/ActorPalette/Private/ActorPaletteViewportClient.h, строка 38 · prototype

```
void FActorPaletteViewportClient::ResetCameraView()
```

[Разбор связанной реализации](symbols-0207.md#sym-206248)

<a id="sym-206257"></a>

## FActorPaletteCommands::FActorPaletteCommands

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteCommands.h, строка 13 · function

```
FActorPaletteCommands::FActorPaletteCommands()
```

AST · строки 13–16

```
14 Инициализирует — : TCommands<FActorPaletteCommands>(TEXT("ActorPalette"), NSLOCTEXT("Contexts", "ActorPalette", "ActorPalette Plugin"), NAME_None, FActorPaletteStyle::GetStyleSetName())
15 Пустое тело функции.
```

<a id="sym-206258"></a>

## FActorPaletteCommands::RegisterCommands

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteCommands.h, строка 19 · prototype

```
void FActorPaletteCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0207.md#sym-206161)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-206259"></a>

## FActorPaletteModule::StartupModule

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteModule.h, строка 17 · prototype

```
void FActorPaletteModule::StartupModule()
```

[Разбор связанной реализации](symbols-0207.md#sym-206162)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-206260"></a>

## FActorPaletteModule::ShutdownModule

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteModule.h, строка 18 · prototype

```
void FActorPaletteModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0207.md#sym-206163)

<a id="sym-206261"></a>

## FActorPaletteModule::PluginButtonClicked

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteModule.h, строка 21 · prototype

```
void FActorPaletteModule::PluginButtonClicked()
```

Комментарий исходника

```
This function will be bound to Command (by default it will bring up plugin window)
```

<a id="sym-206262"></a>

## FActorPaletteModule::OnSpawnPluginTab

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteModule.h, строка 24 · prototype

```
TSharedRef<class SDockTab> FActorPaletteModule::OnSpawnPluginTab(const class FSpawnTabArgs & SpawnTabArgs,int32 TabIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206164)

<a id="sym-206263"></a>

## FActorPaletteModule::GetActorPaletteLabelWithIndex

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteModule.h, строка 26 · prototype

```
FText FActorPaletteModule::GetActorPaletteLabelWithIndex(int32 TabIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206165)

<a id="sym-206264"></a>

## FActorPaletteModule::GetActorPaletteTabLabel

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteModule.h, строка 27 · prototype

```
FText FActorPaletteModule::GetActorPaletteTabLabel(int32 TabIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206166)

<a id="sym-206265"></a>

## FActorPaletteStyle::Initialize

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteStyle.h, строка 13 · prototype

```
void FActorPaletteStyle::Initialize()
```

[Разбор связанной реализации](symbols-0207.md#sym-206185)

<a id="sym-206266"></a>

## FActorPaletteStyle::Shutdown

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteStyle.h, строка 15 · prototype

```
void FActorPaletteStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0207.md#sym-206186)

<a id="sym-206267"></a>

## FActorPaletteStyle::ReloadTextures

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteStyle.h, строка 18 · prototype

```
void FActorPaletteStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0207.md#sym-206189)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-206268"></a>

## FActorPaletteStyle::Get

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteStyle.h, строка 21 · prototype

```
const ISlateStyle & FActorPaletteStyle::Get()
```

[Разбор связанной реализации](symbols-0207.md#sym-206190)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-206269"></a>

## FActorPaletteStyle::GetStyleSetName

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteStyle.h, строка 23 · prototype

```
FName FActorPaletteStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0207.md#sym-206187)

<a id="sym-206270"></a>

## FActorPaletteStyle::Create

Plugins/Experimental/ActorPalette/Source/ActorPalette/Public/ActorPaletteStyle.h, строка 27 · prototype

```
TSharedRef<class FSlateStyleSet> FActorPaletteStyle::Create()
```

[Разбор связанной реализации](symbols-0207.md#sym-206188)

<a id="sym-206271"></a>

## FAdvancedRenamer::FAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 7 · function

```
FAdvancedRenamer::FAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InProvider)
```

AST · строки 7–29

```
8 Инициализирует — : Provider(InProvider)
10 Объявляет — int32 RenamedEntitiesCount = Num();
11 Вызывает check(RenamedEntitiesCount > 0)
13 Цикл — for (int32 Index = 0; Index < RenamedEntitiesCount; ++Index)
15   Если (!CanRename(Index))
17     Вызывает RemoveIndex(Index)
18     Операция — --Index
19     Операция — --RenamedEntitiesCount
20     Переходит к следующей итерации — continue;
23   Объявляет — const int32 Hash = GetHash(Index);
24   Объявляет — FString OriginalName = GetOriginalName(Index);
26   Вызывает Previews.Add(MakeShared<FAdvancedRenamerPreview>(Hash, OriginalName))
28 Записывает в SortablePreviews значение Previews
```

<a id="sym-206272"></a>

## FAdvancedRenamer::GetProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 31 · function

```
const TSharedRef<IAdvancedRenamerProvider> & FAdvancedRenamer::GetProvider() const
```

Границы Ctags · строки 31–34

```
33 Возвращает Provider
```

<a id="sym-206273"></a>

## FAdvancedRenamer::GetSortablePreviews

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 36 · function

```
TArray<TSharedPtr<FAdvancedRenamerPreview>> & FAdvancedRenamer::GetSortablePreviews()
```

Границы Ctags · строки 36–39

```
38 Возвращает SortablePreviews
```

<a id="sym-206274"></a>

## FAdvancedRenamer::ResetSortablePreviews

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 41 · function

```
void FAdvancedRenamer::ResetSortablePreviews()
```

Выполняет присваивание SortablePreviews из Previews. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в SortablePreviews значение Previews
```

<a id="sym-206275"></a>

## FAdvancedRenamer::AddSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 46 · function

```
void FAdvancedRenamer::AddSection(FAdvancedRenamerExecuteSection InSection)
```

Передаёт управление Sections.Add с аргументами InSection. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Sections.Add(InSection)
```

<a id="sym-206276"></a>

## FAdvancedRenamer::HasRenames

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 51 · function

```
bool FAdvancedRenamer::HasRenames() const
```

AST · строки 51–54

```
53 Возвращает bHasRenames
```

<a id="sym-206277"></a>

## FAdvancedRenamer::IsDirty

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 56 · function

```
bool FAdvancedRenamer::IsDirty() const
```

AST · строки 56–59

```
58 Возвращает bDirty
```

<a id="sym-206278"></a>

## FAdvancedRenamer::MarkDirty

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 61 · function

```
void FAdvancedRenamer::MarkDirty()
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в bDirty значение true
```

<a id="sym-206279"></a>

## FAdvancedRenamer::MarkClean

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 66 · function

```
void FAdvancedRenamer::MarkClean()
```

Выполняет присваивание bDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в bDirty значение false
```

<a id="sym-206280"></a>

## FAdvancedRenamer::UpdatePreviews

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 71 · function

```
bool FAdvancedRenamer::UpdatePreviews()
```

AST · строки 71–108

```
73 Записывает в bHasRenames значение false
74 Объявляет — const int32 Count = SortablePreviews.Num();
76 Вызывает BeforeOperationsStartExecute()
78 Цикл — for (int32 Index = 0; Index < Count; ++Index)
80   Если (!SortablePreviews[Index].IsValid() || !IsValidIndex(Index))
82     Вызывает RemoveIndex(Index)
83     Операция — --Index
84     Переходит к следующей итерации — continue;
88   Записывает в SortablePreviews[Index]->NewName значение ApplyRename(SortablePreviews[Index]->OriginalName)
90   Если (SortablePreviews[Index]->NewName.IsEmpty())
92     Переходит к следующей итерации — continue;
95   Если (GetOriginalName(Index).Equals(SortablePreviews[Index]->NewName))
97     Переходит к следующей итерации — continue;
100   Записывает в bHasRenames значение true
103 Вызывает AfterOperationsEndExecute()
105 Вызывает MarkClean()
107 Возвращает bHasRenames
```

<a id="sym-206281"></a>

## FAdvancedRenamer::Execute

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 110 · function

```
bool FAdvancedRenamer::Execute()
```

AST · строки 110–142

```
112 Если (!HasRenames())
114   Вызывает UpdatePreviews()
116   Если (!HasRenames())
118     Возвращает false
122 Объявляет — const int32 Count = SortablePreviews.Num();
124 Объявляет — bool bAllSuccess = Provider->BeginRename();
125 Цикл — for (int32 Index = 0; Index < Count; ++Index)
127   Если (!SortablePreviews[Index].IsValid() || !IsValidIndex(Index) || SortablePreviews[Index]->NewName.IsEmpty())
131     Переходит к следующей итерации — continue;
134   Обновляет bAllSuccess операцией &= с Provider->PrepareRename(Index, SortablePreviews[Index]->NewName)
136 Обновляет bAllSuccess операцией &= с Provider->ExecuteRename()
137 Обновляет bAllSuccess операцией &= с Provider->EndRename()
139 Вызывает MarkClean()
141 Возвращает bAllSuccess
```

<a id="sym-206282"></a>

## FAdvancedRenamer::ApplyRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 144 · function

```
FString FAdvancedRenamer::ApplyRename(const FString & InOriginalName)
```

AST · строки 144–152

```
146 Объявляет — FString NewName = InOriginalName;
147 Перебор — for (FAdvancedRenamerExecuteSection& Section : Sections)
149   Вызывает Section.OnOperationExecuted().ExecuteIfBound(NewName)
151 Возвращает NewName
```

<a id="sym-206283"></a>

## FAdvancedRenamer::BeforeOperationsStartExecute

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 154 · function

```
void FAdvancedRenamer::BeforeOperationsStartExecute()
```

AST · строки 154–160

```
156 Перебор — for (FAdvancedRenamerExecuteSection& Section : Sections)
158   Вызывает Section.OnBeforeOperationExecutionStart().ExecuteIfBound()
```

<a id="sym-206284"></a>

## FAdvancedRenamer::AfterOperationsEndExecute

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 162 · function

```
void FAdvancedRenamer::AfterOperationsEndExecute()
```

AST · строки 162–168

```
164 Перебор — for (FAdvancedRenamerExecuteSection& Section : Sections)
166   Вызывает Section.OnAfterOperationExecutionEnded().ExecuteIfBound()
```

<a id="sym-206285"></a>

## FAdvancedRenamer::Num

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 170 · function

```
int32 FAdvancedRenamer::Num() const
```

Возвращает результат Provider->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает Provider->Num()
```

<a id="sym-206286"></a>

## FAdvancedRenamer::IsValidIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 175 · function

```
bool FAdvancedRenamer::IsValidIndex(int32 InIndex) const
```

Возвращает результат Provider->IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает Provider->IsValidIndex(InIndex)
```

<a id="sym-206287"></a>

## FAdvancedRenamer::GetHash

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 180 · function

```
uint32 FAdvancedRenamer::GetHash(int32 InIndex) const
```

Возвращает результат Provider->GetHash с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает Provider->GetHash(InIndex)
```

<a id="sym-206288"></a>

## FAdvancedRenamer::GetOriginalName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 185 · function

```
FString FAdvancedRenamer::GetOriginalName(int32 InIndex) const
```

Возвращает результат Provider->GetOriginalName с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает Provider->GetOriginalName(InIndex)
```

<a id="sym-206289"></a>

## FAdvancedRenamer::RemoveIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 190 · function

```
bool FAdvancedRenamer::RemoveIndex(int32 InIndex)
```

AST · строки 190–202

```
194 Объявляет — int32 OriginalIndex = INDEX_NONE;
195 Если (SortablePreviews.IsValidIndex(InIndex))
197   Записывает в OriginalIndex значение Previews.IndexOfByKey(SortablePreviews[InIndex])
198   Вызывает SortablePreviews.RemoveAt(InIndex)
201 Возвращает Provider->RemoveIndex(OriginalIndex)
```

<a id="sym-206290"></a>

## FAdvancedRenamer::CanRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 204 · function

```
bool FAdvancedRenamer::CanRename(int32 InIndex) const
```

Возвращает результат Provider->CanRename с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает Provider->CanRename(InIndex)
```

<a id="sym-206291"></a>

## FAdvancedRenamer::BeginRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 209 · function

```
bool FAdvancedRenamer::BeginRename()
```

Возвращает результат Provider->BeginRename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает Provider->BeginRename()
```

<a id="sym-206292"></a>

## FAdvancedRenamer::PrepareRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 214 · function

```
bool FAdvancedRenamer::PrepareRename(int32 InIndex,const FString & InNewName)
```

Возвращает результат Provider->PrepareRename с аргументами InIndex, InNewName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает Provider->PrepareRename(InIndex, InNewName)
```

<a id="sym-206293"></a>

## FAdvancedRenamer::ExecuteRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 219 · function

```
bool FAdvancedRenamer::ExecuteRename()
```

Возвращает результат Provider->ExecuteRename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает Provider->ExecuteRename()
```

<a id="sym-206294"></a>

## FAdvancedRenamer::EndRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.cpp, строка 224 · function

```
bool FAdvancedRenamer::EndRename()
```

Возвращает результат Provider->EndRename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает Provider->EndRename()
```

<a id="sym-206295"></a>

## FAdvancedRenamer::FAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 14 · prototype

```
FAdvancedRenamer::FAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InProvider)
```

[Разбор связанной реализации](symbols-0207.md#sym-206271)

<a id="sym-206296"></a>

## FAdvancedRenamer::GetProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 17 · prototype

```
const TSharedRef<IAdvancedRenamerProvider> & FAdvancedRenamer::GetProvider() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206272)

Комментарий исходника

```
~ Begin IAdvancedRenamer
```

<a id="sym-206297"></a>

## FAdvancedRenamer::GetSortablePreviews

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 18 · prototype

```
TArray<TSharedPtr<FAdvancedRenamerPreview>> & FAdvancedRenamer::GetSortablePreviews()
```

[Разбор связанной реализации](symbols-0207.md#sym-206273)

<a id="sym-206298"></a>

## FAdvancedRenamer::ResetSortablePreviews

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 19 · prototype

```
void FAdvancedRenamer::ResetSortablePreviews()
```

[Разбор связанной реализации](symbols-0207.md#sym-206274)

<a id="sym-206299"></a>

## FAdvancedRenamer::AddSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 20 · prototype

```
void FAdvancedRenamer::AddSection(FAdvancedRenamerExecuteSection InSection)
```

[Разбор связанной реализации](symbols-0207.md#sym-206275)

<a id="sym-206300"></a>

## FAdvancedRenamer::HasRenames

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 21 · prototype

```
bool FAdvancedRenamer::HasRenames() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206276)

<a id="sym-206301"></a>

## FAdvancedRenamer::IsDirty

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 22 · prototype

```
bool FAdvancedRenamer::IsDirty() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206277)

<a id="sym-206302"></a>

## FAdvancedRenamer::MarkDirty

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 23 · prototype

```
void FAdvancedRenamer::MarkDirty()
```

[Разбор связанной реализации](symbols-0207.md#sym-206278)

<a id="sym-206303"></a>

## FAdvancedRenamer::MarkClean

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 24 · prototype

```
void FAdvancedRenamer::MarkClean()
```

[Разбор связанной реализации](symbols-0207.md#sym-206279)

<a id="sym-206304"></a>

## FAdvancedRenamer::ApplyRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 25 · prototype

```
FString FAdvancedRenamer::ApplyRename(const FString & InName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206282)

<a id="sym-206305"></a>

## FAdvancedRenamer::UpdatePreviews

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 26 · prototype

```
bool FAdvancedRenamer::UpdatePreviews()
```

[Разбор связанной реализации](symbols-0207.md#sym-206280)

<a id="sym-206306"></a>

## FAdvancedRenamer::Execute

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 27 · prototype

```
bool FAdvancedRenamer::Execute()
```

[Разбор связанной реализации](symbols-0207.md#sym-206281)

<a id="sym-206307"></a>

## FAdvancedRenamer::Num

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 31 · prototype

```
int32 FAdvancedRenamer::Num() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206285)

Комментарий исходника

```
~ Begin IAdvancedRenamerProvider
```

<a id="sym-206308"></a>

## FAdvancedRenamer::IsValidIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 32 · prototype

```
bool FAdvancedRenamer::IsValidIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206286)

<a id="sym-206309"></a>

## FAdvancedRenamer::GetHash

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 33 · prototype

```
uint32 FAdvancedRenamer::GetHash(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206287)

<a id="sym-206310"></a>

## FAdvancedRenamer::GetOriginalName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 34 · prototype

```
FString FAdvancedRenamer::GetOriginalName(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206288)

<a id="sym-206311"></a>

## FAdvancedRenamer::RemoveIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 35 · prototype

```
bool FAdvancedRenamer::RemoveIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206289)

<a id="sym-206312"></a>

## FAdvancedRenamer::CanRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 36 · prototype

```
bool FAdvancedRenamer::CanRename(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206290)

<a id="sym-206313"></a>

## FAdvancedRenamer::BeginRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 38 · prototype

```
bool FAdvancedRenamer::BeginRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206291)

<a id="sym-206314"></a>

## FAdvancedRenamer::PrepareRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 39 · prototype

```
bool FAdvancedRenamer::PrepareRename(int32 InIndex,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206292)

<a id="sym-206315"></a>

## FAdvancedRenamer::ExecuteRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 40 · prototype

```
bool FAdvancedRenamer::ExecuteRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206293)

<a id="sym-206316"></a>

## FAdvancedRenamer::EndRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 41 · prototype

```
bool FAdvancedRenamer::EndRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206294)

<a id="sym-206317"></a>

## FAdvancedRenamer::BeforeOperationsStartExecute

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 46 · prototype

```
void FAdvancedRenamer::BeforeOperationsStartExecute()
```

[Разбор связанной реализации](symbols-0207.md#sym-206283)

Комментарий исходника

```
Called before the whole Rename logic start
```

<a id="sym-206318"></a>

## FAdvancedRenamer::AfterOperationsEndExecute

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamer.h, строка 49 · prototype

```
void FAdvancedRenamer::AfterOperationsEndExecute()
```

[Разбор связанной реализации](symbols-0207.md#sym-206284)

Комментарий исходника

```
Called after the whole Rename logic end
```

<a id="sym-206319"></a>

## FAdvancedRenamerCommands::FAdvancedRenamerCommands

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerCommands.cpp, строка 11 · function

```
FAdvancedRenamerCommands::FAdvancedRenamerCommands()
```

AST · строки 11–19

```
12 Инициализирует — : TCommands<FAdvancedRenamerCommands>( TEXT("AdvancedRenamer"), LOCTEXT("AdvancedRenamer", "Advanced Renamer"), NAME_None, FAdvancedRenamerStyle::Get().GetStyleSetName() )
18 Пустое тело функции.
```

<a id="sym-206320"></a>

## FAdvancedRenamerCommands::RegisterCommands

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerCommands.cpp, строка 21 · function

```
void FAdvancedRenamerCommands::RegisterCommands()
```

AST · строки 21–25

```
23 Вызывает UI_COMMAND(BatchRenameObject, "Batch Rename", "Batch Rename Object(s) based on selection.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::F2))
24 Вызывает UI_COMMAND(BatchRenameSharedClassActors, "Rename Actors of Selected Actor Classes", "Opens the Batch Renamer Panel to rename all actors sharing a class with any selected actor.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::F2))
```

<a id="sym-206321"></a>

## FAdvancedRenamerCommands::FAdvancedRenamerCommands

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerCommands.h, строка 13 · prototype

```
FAdvancedRenamerCommands::FAdvancedRenamerCommands()
```

[Разбор связанной реализации](symbols-0207.md#sym-206319)

<a id="sym-206322"></a>

## FAdvancedRenamerCommands::RegisterCommands

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerCommands.h, строка 15 · prototype

```
void FAdvancedRenamerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0207.md#sym-206320)

<a id="sym-206323"></a>

## FAdvancedRenamerExecuteSection::OnOperationExecuted

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerExecuteSection.h, строка 15 · function

```
FOnOperationExecuted & FAdvancedRenamerExecuteSection::OnOperationExecuted()
```

Границы Ctags · строки 15–15

```
15 Возвращает OnOperationExecutedDelegate
```

<a id="sym-206324"></a>

## FAdvancedRenamerExecuteSection::OnBeforeOperationExecutionStart

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerExecuteSection.h, строка 18 · function

```
FOnBeforeOperationExecutionStart & FAdvancedRenamerExecuteSection::OnBeforeOperationExecutionStart()
```

Границы Ctags · строки 18–18

```
18 Возвращает OnBeforeOperationExecutionStartDelegate
```

<a id="sym-206325"></a>

## FAdvancedRenamerExecuteSection::OnAfterOperationExecutionEnded

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerExecuteSection.h, строка 21 · function

```
FOnAfterOperationExecutionEnded & FAdvancedRenamerExecuteSection::OnAfterOperationExecutionEnded()
```

Границы Ctags · строки 21–21

```
21 Возвращает OnAfterOperationExecutionEndedDelegate
```

<a id="sym-206326"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogARP)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-206327"></a>

## UE::AdvancedRenamer::Private::CreateAdvancedRenamerWindow

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 29 · function

```
TSharedRef<SWindow> UE::AdvancedRenamer::Private::CreateAdvancedRenamerWindow()
```

AST · строки 29–42

```
32 Объявляет — const float AppScale = FSlateApplication::Get().GetApplicationScale();
33 Объявляет — constexpr float MinWindowHeight = 589.f;
34 Объявляет — constexpr float MinWindowWidth = 730.f;
35 Объявляет — constexpr float TitleHeightOffset = 38.f;
36 Объявляет — constexpr float ContentWidthOffset = 6.f;
37 Возвращает SNew(SWindow) .Title(LOCTEXT("AdvancedRenameWindow", "Batch Renamer")) .ClientSize(FVector2D((MinWindowWidth + ContentWidthOffset) * AppScale, (MinWindowHeight + TitleHeightOffset) * AppScale)) .MinHeight((MinWindowHeight + TitleHeightOffset) * AppScale) .MinWidth((MinWindowWidth + ContentWidthOffset) * AppScale)
```

<a id="sym-206328"></a>

## FAdvancedRenamerModule::StartupModule

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 45 · function

```
void FAdvancedRenamerModule::StartupModule()
```

AST · строки 45–52

```
47 Вызывает FAdvancedRenamerStyle::Initialize()
48 Вызывает FAdvancedRenamerCommands::Register()
49 Вызывает FAdvancedRenamerContentBrowserIntegration::Initialize()
50 Вызывает FAdvancedRenamerLevelEditorIntegration::Initialize()
51 Вызывает RegisterDefaultSections()
```

<a id="sym-206329"></a>

## FAdvancedRenamerModule::ShutdownModule

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 54 · function

```
void FAdvancedRenamerModule::ShutdownModule()
```

AST · строки 54–60

```
56 Вызывает FAdvancedRenamerStyle::Shutdown()
57 Вызывает FAdvancedRenamerCommands::Unregister()
58 Вызывает FAdvancedRenamerContentBrowserIntegration::Shutdown()
59 Вызывает FAdvancedRenamerLevelEditorIntegration::Shutdown()
```

<a id="sym-206330"></a>

## FAdvancedRenamerModule::CreateAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 62 · function

```
TSharedRef<IAdvancedRenamer> FAdvancedRenamerModule::CreateAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InRenameProvider)
```

AST · строки 62–65

```
64 Возвращает MakeShared<FAdvancedRenamer>(InRenameProvider)
```

<a id="sym-206331"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 67 · function

```
void FAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InRenameProvider,const TSharedPtr<SWidget> & InParentWidget)
```

AST · строки 67–70

```
69 Возвращает OpenAdvancedRenamer(CreateAdvancedRenamer(InRenameProvider), InParentWidget)
```

<a id="sym-206332"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 72 · function

```
void FAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InRenameProvider,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

AST · строки 72–75

```
74 Возвращает OpenAdvancedRenamer(CreateAdvancedRenamer(InRenameProvider), InToolkitHost)
```

<a id="sym-206333"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamerForActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 77 · function

```
void FAdvancedRenamerModule::OpenAdvancedRenamerForActors(const TArray<AActor * > & InActors,const TSharedPtr<SWidget> & InParentWidget)
```

AST · строки 77–104

```
79 Объявляет — TArray<TWeakObjectPtr<AActor>> WeakObjects;
81 Вызывает WeakObjects.Reserve(InActors.Num())
83 Вызывает Algo::Transform( InActors, WeakObjects, [](AActor* InActor) { return TWeakObjectPtr<AActor>(InActor); } )
92 Вызывает OnFilterAdvancedRenamerActors().Broadcast(WeakObjects)
95 Если (WeakObjects.IsEmpty())
97   Завершает вызов без значения
100 Объявляет — TSharedRef<FAdvancedRenamerActorProvider> ActorProvider = MakeShared<FAdvancedRenamerActorProvider>();
101 Вызывает ActorProvider->SetActorList(WeakObjects)
103 Вызывает OpenAdvancedRenamer(ActorProvider, InParentWidget)
```

<a id="sym-206334"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamerForActors::__anonb4ccbb720102

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 87 · function

```
FAdvancedRenamerModule::OpenAdvancedRenamerForActors::__anonb4ccbb720102(AActor* InActor)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — []
88 Возвращает TWeakObjectPtr<AActor>(InActor)
```

<a id="sym-206335"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamerForActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 106 · function

```
void FAdvancedRenamerModule::OpenAdvancedRenamerForActors(const TArray<AActor * > & InActors,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

AST · строки 106–112

```
108 Если (InToolkitHost.IsValid())
110   Вызывает OpenAdvancedRenamerForActors(InActors, InToolkitHost->GetParentWidget())
```

<a id="sym-206336"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 114 · function

```
void FAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamer> & InRenamer,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

AST · строки 114–120

```
116 Если (InToolkitHost.IsValid())
118   Вызывает OpenAdvancedRenamer(InRenamer, InToolkitHost->GetParentWidget())
```

<a id="sym-206337"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 122 · function

```
void FAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamer> & InRenamer,const TSharedPtr<SWidget> & InParentWidget)
```

AST · строки 122–129

```
124 Объявляет — TSharedRef<SWindow> AdvancedRenameWindow = UE::AdvancedRenamer::Private::CreateAdvancedRenamerWindow();
125 Вызывает AdvancedRenameWindow->SetContent(SNew(SAdvancedRenamerPanel, InRenamer))
127 Объявляет — TSharedPtr<SWidget> ParentWindow = FSlateApplication::Get().FindBestParentWindowForDialogs(InParentWidget);
128 Вызывает FSlateApplication::Get().AddModalWindow(AdvancedRenameWindow, ParentWindow)
```

<a id="sym-206338"></a>

## FAdvancedRenamerModule::GetActorsSharingClassesInWorld

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 131 · function

```
TArray<AActor * > FAdvancedRenamerModule::GetActorsSharingClassesInWorld(const TArray<AActor * > & InActors)
```

AST · строки 131–223

```
133 Объявляет — TSet<UClass*> SelectedClasses;
134 Объявляет — bool bHasActorClass = false;
135 Объявляет — UWorld* World = nullptr;
138 Перебор — for (AActor* SelectedActor : InActors)
140   Если (!IsValid(SelectedActor))
142     Переходит к следующей итерации — continue;
145   Если (!World)
147     Записывает в World значение SelectedActor->GetWorld()
149     Если (!World)
151       Выходит из ближайшего цикла или switch — break;
155   Объявляет — UClass* ActorClass = SelectedActor->GetClass();
162   Если (ActorClass == AActor::StaticClass())
164     Записывает в bHasActorClass значение true
165     Вызывает SelectedClasses.Empty()
166     Выходит из ближайшего цикла или switch — break;
169   Вызывает SelectedClasses.Add(ActorClass)
172 Если (!World)
174   Возвращает InActors
177 Объявляет — TArray<UClass*> NonInheritingActorClasses;
179 Если (bHasActorClass)
181   Вызывает NonInheritingActorClasses.Add(AActor::StaticClass())
183 Иначе
185   Перебор — for (UClass* ActorClass : SelectedClasses)
187     Объявляет — bool bFoundParent = false;
189     Перебор — for (UClass* ActorClassCheck : SelectedClasses)
191       Если (ActorClass == ActorClassCheck)
193         Переходит к следующей итерации — continue;
196       Если (ActorClass->IsChildOf(ActorClassCheck))
198         Записывает в bFoundParent значение true
199         Выходит из ближайшего цикла или switch — break;
203     Если (!bFoundParent)
205       Вызывает NonInheritingActorClasses.Add(ActorClass)
211 Объявляет — TArray<AActor*> AllActors;
212 Вызывает AllActors.Reserve(InActors.Num())
214 Перебор — for (UClass* ActorClass : NonInheritingActorClasses)
216   Перебор — for (AActor* Actor : TActorRange<AActor>(World, ActorClass))
218     Вызывает AllActors.Add(Actor)
222 Возвращает AllActors
```

<a id="sym-206339"></a>

## FAdvancedRenamerModule::RegisterDefaultSections

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.cpp, строка 225 · function

```
void FAdvancedRenamerModule::RegisterDefaultSections()
```

AST · строки 225–233

```
227 Вызывает Sections.Add(IAdvancedRenamerSection::MakeInstance<FAdvancedRenamerSearchAndReplaceSection>())
228 Вызывает Sections.Add(IAdvancedRenamerSection::MakeInstance<FAdvancedRenamerRemovePrefixSection>())
229 Вызывает Sections.Add(IAdvancedRenamerSection::MakeInstance<FAdvancedRenamerRemoveSuffixSection>())
230 Вызывает Sections.Add(IAdvancedRenamerSection::MakeInstance<FAdvancedRenamerAddPrefixSuffixSection>())
231 Вызывает Sections.Add(IAdvancedRenamerSection::MakeInstance<FAdvancedRenamerNumberingSection>())
232 Вызывает Sections.Add(IAdvancedRenamerSection::MakeInstance<FAdvancedRenamerChangeCaseSection>())
```

<a id="sym-206340"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogARP,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-206341"></a>

## FAdvancedRenamerModule::StartupModule

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 16 · prototype

```
void FAdvancedRenamerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0207.md#sym-206328)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-206342"></a>

## FAdvancedRenamerModule::ShutdownModule

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 17 · prototype

```
void FAdvancedRenamerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0207.md#sym-206329)

<a id="sym-206343"></a>

## FAdvancedRenamerModule::CreateAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 21 · prototype

```
TSharedRef<IAdvancedRenamer> FAdvancedRenamerModule::CreateAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InRenameProvider)
```

[Разбор связанной реализации](symbols-0207.md#sym-206330)

Комментарий исходника

```
~ Begin IAdvancedRenamerModule
```

<a id="sym-206344"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 22 · prototype

```
void FAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InRenameProvider,const TSharedPtr<SWidget> & InParentWidget)
```

[Разбор связанной реализации](symbols-0207.md#sym-206331)

<a id="sym-206345"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 23 · prototype

```
void FAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InRenameProvider,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0207.md#sym-206332)

<a id="sym-206346"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamerForActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 24 · prototype

```
void FAdvancedRenamerModule::OpenAdvancedRenamerForActors(const TArray<AActor * > & InActors,const TSharedPtr<SWidget> & InParentWidget)
```

[Разбор связанной реализации](symbols-0207.md#sym-206333)

<a id="sym-206347"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamerForActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 25 · prototype

```
void FAdvancedRenamerModule::OpenAdvancedRenamerForActors(const TArray<AActor * > & InActors,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0207.md#sym-206335)

<a id="sym-206348"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 26 · prototype

```
void FAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamer> & InRenamer,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0207.md#sym-206336)

<a id="sym-206349"></a>

## FAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 27 · prototype

```
void FAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamer> & InRenamer,const TSharedPtr<SWidget> & InParentWidget)
```

[Разбор связанной реализации](symbols-0207.md#sym-206337)

<a id="sym-206350"></a>

## FAdvancedRenamerModule::GetActorsSharingClassesInWorld

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 28 · prototype

```
TArray<AActor * > FAdvancedRenamerModule::GetActorsSharingClassesInWorld(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0207.md#sym-206338)

<a id="sym-206351"></a>

## FAdvancedRenamerModule::GetRegisteredSections

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 29 · function

```
TArray<TSharedPtr<IAdvancedRenamerSection>> FAdvancedRenamerModule::GetRegisteredSections() const
```

AST · строки 29–29

```
29 Возвращает Sections
```

<a id="sym-206352"></a>

## FAdvancedRenamerModule::OnFilterAdvancedRenamerActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 30 · function

```
FOnFilterAdvancedRenamerActors & FAdvancedRenamerModule::OnFilterAdvancedRenamerActors()
```

Границы Ctags · строки 30–30

```
30 Возвращает FilterAdvancedRenamerActors
```

<a id="sym-206353"></a>

## FAdvancedRenamerModule::RegisterDefaultSections

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerModule.h, строка 34 · prototype

```
void FAdvancedRenamerModule::RegisterDefaultSections()
```

[Разбор связанной реализации](symbols-0207.md#sym-206339)

<a id="sym-206354"></a>

## FAdvancedRenamerAddPrefixSuffixSection::FAdvancedRenamerAddPrefixSuffixSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 18 · function

```
FAdvancedRenamerAddPrefixSuffixSection::FAdvancedRenamerAddPrefixSuffixSection()
```

Передаёт управление FAdvancedRenamerAddPrefixSuffixSection::ResetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает FAdvancedRenamerAddPrefixSuffixSection::ResetToDefault()
```

<a id="sym-206355"></a>

## FAdvancedRenamerAddPrefixSuffixSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 23 · function

```
void FAdvancedRenamerAddPrefixSuffixSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

AST · строки 23–29

```
25 Вызывает FAdvancedRenamerSectionBase::Init(InRenamer)
26 Записывает в Section.SectionName значение TEXT("AddPrefixSuffixNumber")
27 Вызывает Section.OnOperationExecuted().BindSP(this, &FAdvancedRenamerAddPrefixSuffixSection::ApplyAddPrefixSuffixNumberOperation)
28 Вызывает InRenamer->AddSection(Section)
```

<a id="sym-206356"></a>

## FAdvancedRenamerAddPrefixSuffixSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 31 · function

```
TSharedRef<SWidget> FAdvancedRenamerAddPrefixSuffixSection::GetWidget()
```

AST · строки 31–57

```
33 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
35 Возвращает SNew(SBorder) .BorderImage(FAdvancedRenamerStyle::Get().GetBrush("AdvancedRenamer.Style.BackgroundBorder")) .Content() [ SNew(SVerticalBox) //Add Prefix + SVerticalBox::Slot() .Padding(SectionContentFirstEntryPadding) .AutoHeight() [ CreateAddPrefix() ] // Add Suffix + SVerticalBox::Slot() .Padding(SectionContentMiddleEntriesPadding) .AutoHeight() [ CreateAddSuffix() ] ]
```

<a id="sym-206357"></a>

## FAdvancedRenamerAddPrefixSuffixSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 59 · function

```
void FAdvancedRenamerAddPrefixSuffixSection::ResetToDefault()
```

AST · строки 59–63

```
61 Записывает в PrefixText значение FText::GetEmpty()
62 Записывает в SuffixText значение FText::GetEmpty()
```

<a id="sym-206358"></a>

## FAdvancedRenamerAddPrefixSuffixSection::CreateAddPrefix

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 65 · function

```
TSharedRef<SWidget> FAdvancedRenamerAddPrefixSuffixSection::CreateAddPrefix()
```

AST · строки 65–96

```
67 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
69 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FirstWidgetPadding) [ SNew(SBox) .WidthOverride(70.f) [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_AddPrefix", "Add Prefix")) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) .Padding(LastWidgetPadding) [ SAssignNew(PrefixTextBox, SEditableTextBox) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .HintText(LOCTEXT("AR_PrefixHint", "New Prefix")) .Text(this, &FAdvancedRenamerAddPrefixSuffixSection::GetPrefixText) .OnTextChanged(this, &FAdvancedRenamerAddPrefixSuffixSection::OnPrefixChanged) ]
```

<a id="sym-206359"></a>

## FAdvancedRenamerAddPrefixSuffixSection::CreateAddSuffix

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 98 · function

```
TSharedRef<SWidget> FAdvancedRenamerAddPrefixSuffixSection::CreateAddSuffix()
```

AST · строки 98–128

```
100 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
102 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FirstWidgetPadding) [ SNew(SBox) .WidthOverride(70.f) [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("BR_AddSuffix", "Add Suffix")) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) .Padding(LastWidgetPadding) [ SAssignNew(SuffixTextBox, SEditableTextBox) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .HintText(LOCTEXT("AR_SuffixHint", "New Suffix")) .Text(this, &FAdvancedRenamerAddPrefixSuffixSection::GetSuffixText) .OnTextChanged(this, &FAdvancedRenamerAddPrefixSuffixSection::OnSuffixChanged) ]
```

<a id="sym-206360"></a>

## FAdvancedRenamerAddPrefixSuffixSection::GetPrefixText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 130 · function

```
FText FAdvancedRenamerAddPrefixSuffixSection::GetPrefixText() const
```

AST · строки 130–133

```
132 Возвращает PrefixText
```

<a id="sym-206361"></a>

## FAdvancedRenamerAddPrefixSuffixSection::GetSuffixText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 135 · function

```
FText FAdvancedRenamerAddPrefixSuffixSection::GetSuffixText() const
```

AST · строки 135–138

```
137 Возвращает SuffixText
```

<a id="sym-206362"></a>

## FAdvancedRenamerAddPrefixSuffixSection::OnPrefixChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 140 · function

```
void FAdvancedRenamerAddPrefixSuffixSection::OnPrefixChanged(const FText & InNewText)
```

AST · строки 140–144

```
142 Записывает в PrefixText значение InNewText
143 Вызывает MarkRenamerDirty()
```

<a id="sym-206363"></a>

## FAdvancedRenamerAddPrefixSuffixSection::OnSuffixChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 146 · function

```
void FAdvancedRenamerAddPrefixSuffixSection::OnSuffixChanged(const FText & InNewText)
```

AST · строки 146–150

```
148 Записывает в SuffixText значение InNewText
149 Вызывает MarkRenamerDirty()
```

<a id="sym-206364"></a>

## FAdvancedRenamerAddPrefixSuffixSection::CanApplyAddPrefixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 152 · function

```
bool FAdvancedRenamerAddPrefixSuffixSection::CanApplyAddPrefixOperation()
```

AST · строки 152–155

```
154 Возвращает !PrefixText.IsEmpty()
```

<a id="sym-206365"></a>

## FAdvancedRenamerAddPrefixSuffixSection::CanApplyAddSuffixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 157 · function

```
bool FAdvancedRenamerAddPrefixSuffixSection::CanApplyAddSuffixOperation()
```

AST · строки 157–160

```
159 Возвращает !SuffixText.IsEmpty()
```

<a id="sym-206366"></a>

## FAdvancedRenamerAddPrefixSuffixSection::ApplyAddPrefixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 162 · function

```
void FAdvancedRenamerAddPrefixSuffixSection::ApplyAddPrefixOperation(FString & OutOriginalName)
```

AST · строки 162–165

```
164 Записывает в OutOriginalName значение PrefixText.ToString() + OutOriginalName
```

<a id="sym-206367"></a>

## FAdvancedRenamerAddPrefixSuffixSection::ApplyAddSuffixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 167 · function

```
void FAdvancedRenamerAddPrefixSuffixSection::ApplyAddSuffixOperation(FString & OutOriginalName)
```

AST · строки 167–170

```
169 Записывает в OutOriginalName значение OutOriginalName + SuffixText.ToString()
```

<a id="sym-206368"></a>

## FAdvancedRenamerAddPrefixSuffixSection::ApplyAddPrefixSuffixNumberOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.cpp, строка 172 · function

```
void FAdvancedRenamerAddPrefixSuffixSection::ApplyAddPrefixSuffixNumberOperation(FString & OutOriginalName)
```

AST · строки 172–183

```
174 Если (CanApplyAddPrefixOperation())
176   Вызывает ApplyAddPrefixOperation(OutOriginalName)
179 Если (CanApplyAddSuffixOperation())
181   Вызывает ApplyAddSuffixOperation(OutOriginalName)
```

<a id="sym-206369"></a>

## FAdvancedRenamerAddPrefixSuffixSection::FAdvancedRenamerAddPrefixSuffixSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 18 · prototype

```
FAdvancedRenamerAddPrefixSuffixSection::FAdvancedRenamerAddPrefixSuffixSection()
```

[Разбор связанной реализации](symbols-0207.md#sym-206354)

<a id="sym-206370"></a>

## FAdvancedRenamerAddPrefixSuffixSection::~FAdvancedRenamerAddPrefixSuffixSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 20 · prototype

```
FAdvancedRenamerAddPrefixSuffixSection::~FAdvancedRenamerAddPrefixSuffixSection()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206371"></a>

## FAdvancedRenamerAddPrefixSuffixSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 23 · prototype

```
void FAdvancedRenamerAddPrefixSuffixSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

[Разбор связанной реализации](symbols-0207.md#sym-206355)

Комментарий исходника

```
Init the given section
```

<a id="sym-206372"></a>

## FAdvancedRenamerAddPrefixSuffixSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 26 · prototype

```
TSharedRef<SWidget> FAdvancedRenamerAddPrefixSuffixSection::GetWidget()
```

[Разбор связанной реализации](symbols-0207.md#sym-206356)

Комментарий исходника

```
Return the widget for this section
```

<a id="sym-206373"></a>

## FAdvancedRenamerAddPrefixSuffixSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 29 · prototype

```
void FAdvancedRenamerAddPrefixSuffixSection::ResetToDefault()
```

[Разбор связанной реализации](symbols-0207.md#sym-206357)

Комментарий исходника

```
Reset all values of the section to the default ones
```

<a id="sym-206374"></a>

## FAdvancedRenamerAddPrefixSuffixSection::CreateAddPrefix

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 33 · prototype

```
TSharedRef<SWidget> FAdvancedRenamerAddPrefixSuffixSection::CreateAddPrefix()
```

[Разбор связанной реализации](symbols-0207.md#sym-206358)

Комментарий исходника

```
Create the AddPrefix widget
```

<a id="sym-206375"></a>

## FAdvancedRenamerAddPrefixSuffixSection::CreateAddSuffix

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 36 · prototype

```
TSharedRef<SWidget> FAdvancedRenamerAddPrefixSuffixSection::CreateAddSuffix()
```

[Разбор связанной реализации](symbols-0207.md#sym-206359)

Комментарий исходника

```
Create the AddSuffix widget
```

<a id="sym-206376"></a>

## FAdvancedRenamerAddPrefixSuffixSection::GetPrefixText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 39 · prototype

```
FText FAdvancedRenamerAddPrefixSuffixSection::GetPrefixText() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206360)

Комментарий исходника

```
Get the Prefix text
```

<a id="sym-206377"></a>

## FAdvancedRenamerAddPrefixSuffixSection::GetSuffixText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 42 · prototype

```
FText FAdvancedRenamerAddPrefixSuffixSection::GetSuffixText() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206361)

Комментарий исходника

```
Get the Suffix text
```

<a id="sym-206378"></a>

## FAdvancedRenamerAddPrefixSuffixSection::OnPrefixChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 45 · prototype

```
void FAdvancedRenamerAddPrefixSuffixSection::OnPrefixChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0207.md#sym-206362)

Комментарий исходника

```
Called when the Prefix text change
```

<a id="sym-206379"></a>

## FAdvancedRenamerAddPrefixSuffixSection::OnSuffixChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 48 · prototype

```
void FAdvancedRenamerAddPrefixSuffixSection::OnSuffixChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0207.md#sym-206363)

Комментарий исходника

```
Called when the Suffix text change
```

<a id="sym-206380"></a>

## FAdvancedRenamerAddPrefixSuffixSection::CanApplyAddPrefixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 51 · prototype

```
bool FAdvancedRenamerAddPrefixSuffixSection::CanApplyAddPrefixOperation()
```

[Разбор связанной реализации](symbols-0207.md#sym-206364)

Комментарий исходника

```
Whether the AddPrefix operation can be executed
```

<a id="sym-206381"></a>

## FAdvancedRenamerAddPrefixSuffixSection::CanApplyAddSuffixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 54 · prototype

```
bool FAdvancedRenamerAddPrefixSuffixSection::CanApplyAddSuffixOperation()
```

[Разбор связанной реализации](symbols-0207.md#sym-206365)

Комментарий исходника

```
Whether the AddSuffix operation can be executed
```

<a id="sym-206382"></a>

## FAdvancedRenamerAddPrefixSuffixSection::ApplyAddPrefixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 57 · prototype

```
void FAdvancedRenamerAddPrefixSuffixSection::ApplyAddPrefixOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206366)

Комментарий исходника

```
Execute logic for the AddPrefix
```

<a id="sym-206383"></a>

## FAdvancedRenamerAddPrefixSuffixSection::ApplyAddSuffixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 60 · prototype

```
void FAdvancedRenamerAddPrefixSuffixSection::ApplyAddSuffixOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206367)

Комментарий исходника

```
Execute logic for the AddSuffix
```

<a id="sym-206384"></a>

## FAdvancedRenamerAddPrefixSuffixSection::ApplyAddPrefixSuffixNumberOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerAddPrefixSuffixSection.h, строка 63 · prototype

```
void FAdvancedRenamerAddPrefixSuffixSection::ApplyAddPrefixSuffixNumberOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206368)

Комментарий исходника

```
Execute logic for this section
```

<a id="sym-206385"></a>

## FAdvancedRenamerChangeCaseSection::FAdvancedRenamerChangeCaseSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 16 · function

```
FAdvancedRenamerChangeCaseSection::FAdvancedRenamerChangeCaseSection()
```

Передаёт управление FAdvancedRenamerChangeCaseSection::ResetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FAdvancedRenamerChangeCaseSection::ResetToDefault()
```

<a id="sym-206386"></a>

## FAdvancedRenamerChangeCaseSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 21 · function

```
void FAdvancedRenamerChangeCaseSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

AST · строки 21–28

```
23 Вызывает FAdvancedRenamerSectionBase::Init(InRenamer)
24 Записывает в Section.SectionName значение TEXT("ChangeCase")
25 Вызывает Section.OnOperationExecuted().BindSP(this, &FAdvancedRenamerChangeCaseSection::ApplyChangeCaseSection)
26 Вызывает Section.OnAfterOperationExecutionEnded().BindSP(this, &FAdvancedRenamerChangeCaseSection::ResetButtonClicked)
27 Вызывает InRenamer->AddSection(Section)
```

<a id="sym-206387"></a>

## FAdvancedRenamerChangeCaseSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 30 · function

```
TSharedRef<SWidget> FAdvancedRenamerChangeCaseSection::GetWidget()
```

AST · строки 30–155

```
32 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
35 Возвращает SNew(SBorder) .BorderImage(FAdvancedRenamerStyle::Get().GetBrush("AdvancedRenamer.Style.BackgroundBorder")) .Content() [ SNew(SVerticalBox) //Title + SVerticalBox::Slot() .HAlign(HAlign_Left) .Padding(SectionContentFirstEntryPadding) .AutoHeight() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.TitleFont")) .Text(LOCTEXT("AR_ChangeCaseTitle", "Change Case")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(SectionContentMiddleEntriesPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.25f) .VAlign(VAlign_Center) .Padding(ChangeCaseFirstButtonPadding) [ SNew(SBox) .HeightOverride(25) [ SNew(SButton) .ContentPadding(FMargin(-2.f, -1.f)) .OnClicked(this, &FAdvancedRenamerChangeCaseSection::OnChangeCaseButtonClicked, EAdvancedRenamerChangeCaseType::SwapFirst) .Content() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("AR_SwapFirst", "Swap First")) ] ] ] ] + SHorizontalBox::Slot() .FillWidth(0.25f) .VAlign(VAlign_Center) .Padding(ChangeCaseMiddleButtonsPadding) [ SNew(SBox) .HeightOverride(25) [ SNew(SButton) .ContentPadding(FMargin(-2.f, -1.f)) .OnClicked(this, &FAdvancedRenamerChangeCaseSection::OnChangeCaseButtonClicked, EAdvancedRenamerChangeCaseType::SwapAll) .Content() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("AR_SwapAll", "Swap All")) ] ] ] ] + SHorizontalBox::Slot() .FillWidth(0.25f) .VAlign(VAlign_Center) .Padding(ChangeCaseMiddleButtonsPadding) [ SNew(SBox) .HeightOverride(25) [ SNew(SButton) .ContentPadding(FMargin(-2.f, -1.f)) .OnClicked(this, &FAdvancedRenamerChangeCaseSection::OnChangeCaseButtonClicked, EAdvancedRenamerChangeCaseType::AllLower) .Content() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("AR_AllLower", "All Lower")) ] ] ] ] + SHorizontalBox::Slot() .FillWidth(0.25f) .VAlign(VAlign_Center) .Padding(ChangeCaseLastButtonPadding) [ SNew(SBox) .HeightOverride(25) [ SNew(SButton) .ContentPadding(FMargin(-2.f, -1.f)) .OnClicked(this, &FAdvancedRenamerChangeCaseSection::OnChangeCaseButtonClicked, EAdvancedRenamerChangeCaseType::AllUpper) .Content() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("AR_AllUpper", "All Upper")) ] ] ] ] ] ]
```

<a id="sym-206388"></a>

## FAdvancedRenamerChangeCaseSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 157 · function

```
void FAdvancedRenamerChangeCaseSection::ResetToDefault()
```

AST · строки 157–161

```
159 Записывает в bButtonWasClicked значение false
160 Записывает в ChangeCaseType значение EAdvancedRenamerChangeCaseType::SwapFirst
```

<a id="sym-206389"></a>

## FAdvancedRenamerChangeCaseSection::OnChangeCaseButtonClicked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 163 · function

```
FReply FAdvancedRenamerChangeCaseSection::OnChangeCaseButtonClicked(EAdvancedRenamerChangeCaseType InNewValue)
```

AST · строки 163–169

```
165 Записывает в ChangeCaseType значение InNewValue
166 Записывает в bButtonWasClicked значение true
167 Вызывает MarkRenamerDirty()
168 Возвращает FReply::Handled()
```

<a id="sym-206390"></a>

## FAdvancedRenamerChangeCaseSection::CanApplyChangeCaseSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 171 · function

```
bool FAdvancedRenamerChangeCaseSection::CanApplyChangeCaseSection()
```

AST · строки 171–174

```
173 Возвращает bButtonWasClicked
```

<a id="sym-206391"></a>

## FAdvancedRenamerChangeCaseSection::ApplySwapFirst

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 176 · function

```
void FAdvancedRenamerChangeCaseSection::ApplySwapFirst(FString & OutOriginalName)
```

AST · строки 176–191

```
178 Если (!OutOriginalName.IsEmpty())
180   Объявляет — TCHAR& First = OutOriginalName[0];
182   Если (FChar::IsUpper(First))
184     Записывает в First значение FChar::ToLower(First)
186   Иначе
186     Если (FChar::IsLower(First))
188       Записывает в First значение FChar::ToUpper(First)
```

<a id="sym-206392"></a>

## FAdvancedRenamerChangeCaseSection::ApplySwapAll

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 193 · function

```
void FAdvancedRenamerChangeCaseSection::ApplySwapAll(FString & OutOriginalName)
```

AST · строки 193–207

```
195 Цикл — for (int32 CurrentNameIndex = 0; CurrentNameIndex < OutOriginalName.GetCharArray().Num() - 1; CurrentNameIndex++)
197   Объявляет — TCHAR& CurrentChar = OutOriginalName[CurrentNameIndex];
198   Если (FChar::IsUpper(CurrentChar))
200     Записывает в CurrentChar значение FChar::ToLower(CurrentChar)
202   Иначе
202     Если (FChar::IsLower(CurrentChar))
204       Записывает в CurrentChar значение FChar::ToUpper(CurrentChar)
```

<a id="sym-206393"></a>

## FAdvancedRenamerChangeCaseSection::ApplyAllLower

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 209 · function

```
void FAdvancedRenamerChangeCaseSection::ApplyAllLower(FString & OutOriginalName)
```

Передаёт управление OutOriginalName.ToLowerInline без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает OutOriginalName.ToLowerInline()
```

<a id="sym-206394"></a>

## FAdvancedRenamerChangeCaseSection::ApplyAllUpper

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 214 · function

```
void FAdvancedRenamerChangeCaseSection::ApplyAllUpper(FString & OutOriginalName)
```

Передаёт управление OutOriginalName.ToUpperInline без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает OutOriginalName.ToUpperInline()
```

<a id="sym-206395"></a>

## FAdvancedRenamerChangeCaseSection::ResetButtonClicked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 219 · function

```
void FAdvancedRenamerChangeCaseSection::ResetButtonClicked()
```

Выполняет присваивание bButtonWasClicked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–222

```
221 Записывает в bButtonWasClicked значение false
```

<a id="sym-206396"></a>

## FAdvancedRenamerChangeCaseSection::ApplyChangeCaseSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.cpp, строка 224 · function

```
void FAdvancedRenamerChangeCaseSection::ApplyChangeCaseSection(FString & OutOriginalName)
```

AST · строки 224–246

```
226 Если (bButtonWasClicked)
228   Выбор ветви — switch (ChangeCaseType)
230     Ветка EAdvancedRenamerChangeCaseType::SwapFirst
231       Вызывает ApplySwapFirst(OutOriginalName)
232       Выходит из ближайшего цикла или switch — break;
233     Ветка EAdvancedRenamerChangeCaseType::SwapAll
234       Вызывает ApplySwapAll(OutOriginalName)
235       Выходит из ближайшего цикла или switch — break;
236     Ветка EAdvancedRenamerChangeCaseType::AllLower
237       Вызывает ApplyAllLower(OutOriginalName)
238       Выходит из ближайшего цикла или switch — break;
239     Ветка EAdvancedRenamerChangeCaseType::AllUpper
240       Вызывает ApplyAllUpper(OutOriginalName)
241       Выходит из ближайшего цикла или switch — break;
242     Ветка default
243       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-206397"></a>

## FAdvancedRenamerChangeCaseSection::FAdvancedRenamerChangeCaseSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 28 · prototype

```
FAdvancedRenamerChangeCaseSection::FAdvancedRenamerChangeCaseSection()
```

[Разбор связанной реализации](symbols-0207.md#sym-206385)

<a id="sym-206398"></a>

## FAdvancedRenamerChangeCaseSection::~FAdvancedRenamerChangeCaseSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 30 · prototype

```
FAdvancedRenamerChangeCaseSection::~FAdvancedRenamerChangeCaseSection()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206399"></a>

## FAdvancedRenamerChangeCaseSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 33 · prototype

```
void FAdvancedRenamerChangeCaseSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

[Разбор связанной реализации](symbols-0207.md#sym-206386)

Комментарий исходника

```
Init the given section
```

<a id="sym-206400"></a>

## FAdvancedRenamerChangeCaseSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 36 · prototype

```
TSharedRef<SWidget> FAdvancedRenamerChangeCaseSection::GetWidget()
```

[Разбор связанной реализации](symbols-0207.md#sym-206387)

Комментарий исходника

```
Return the widget for this section
```

<a id="sym-206401"></a>

## FAdvancedRenamerChangeCaseSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 39 · prototype

```
void FAdvancedRenamerChangeCaseSection::ResetToDefault()
```

[Разбор связанной реализации](symbols-0207.md#sym-206388)

Комментарий исходника

```
Reset all values of the section to the default ones
```

<a id="sym-206402"></a>

## FAdvancedRenamerChangeCaseSection::OnChangeCaseButtonClicked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 43 · prototype

```
FReply FAdvancedRenamerChangeCaseSection::OnChangeCaseButtonClicked(EAdvancedRenamerChangeCaseType InNewValue)
```

[Разбор связанной реализации](symbols-0207.md#sym-206389)

Комментарий исходника

```
Called when one of the CaseChange buttons is clicked
```

<a id="sym-206403"></a>

## FAdvancedRenamerChangeCaseSection::CanApplyChangeCaseSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 46 · prototype

```
bool FAdvancedRenamerChangeCaseSection::CanApplyChangeCaseSection()
```

[Разбор связанной реализации](symbols-0207.md#sym-206390)

Комментарий исходника

```
Whether or not the ChangeCase operation can be executed
```

<a id="sym-206404"></a>

## FAdvancedRenamerChangeCaseSection::ApplySwapFirst

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 49 · prototype

```
void FAdvancedRenamerChangeCaseSection::ApplySwapFirst(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206391)

Комментарий исходника

```
Execute logic for the SwapFirst
```

<a id="sym-206405"></a>

## FAdvancedRenamerChangeCaseSection::ApplySwapAll

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 52 · prototype

```
void FAdvancedRenamerChangeCaseSection::ApplySwapAll(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206392)

Комментарий исходника

```
Execute logic for the SwapAll
```

<a id="sym-206406"></a>

## FAdvancedRenamerChangeCaseSection::ApplyAllLower

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 55 · prototype

```
void FAdvancedRenamerChangeCaseSection::ApplyAllLower(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206393)

Комментарий исходника

```
Execute logic for the AllLower
```

<a id="sym-206407"></a>

## FAdvancedRenamerChangeCaseSection::ApplyAllUpper

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 58 · prototype

```
void FAdvancedRenamerChangeCaseSection::ApplyAllUpper(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206394)

Комментарий исходника

```
Execute logic for the AllUpper
```

<a id="sym-206408"></a>

## FAdvancedRenamerChangeCaseSection::ResetButtonClicked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 61 · prototype

```
void FAdvancedRenamerChangeCaseSection::ResetButtonClicked()
```

[Разбор связанной реализации](symbols-0207.md#sym-206395)

Комментарий исходника

```
Reset the current button clicked and disable the ChangeCase until the next time a button is clicked
```

<a id="sym-206409"></a>

## FAdvancedRenamerChangeCaseSection::ApplyChangeCaseSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerChangeCaseSection.h, строка 64 · prototype

```
void FAdvancedRenamerChangeCaseSection::ApplyChangeCaseSection(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206396)

Комментарий исходника

```
Execute logic for this section
```

<a id="sym-206410"></a>

## AdvancedRenamerNumberingSectionUtils::GetReferenceLetter

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 26 · function

```
TCHAR AdvancedRenamerNumberingSectionUtils::GetReferenceLetter(bool bInIsLower)
```

AST · строки 26–33

```
28 Если (bInIsLower)
30   Возвращает FirstLowerLetter
32 Возвращает FirstUpperLetter
```

<a id="sym-206411"></a>

## FAdvancedRenamerNumberingSection::FAdvancedRenamerNumberingSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 36 · function

```
FAdvancedRenamerNumberingSection::FAdvancedRenamerNumberingSection()
```

Передаёт управление FAdvancedRenamerNumberingSection::ResetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FAdvancedRenamerNumberingSection::ResetToDefault()
```

<a id="sym-206412"></a>

## FAdvancedRenamerNumberingSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 41 · function

```
void FAdvancedRenamerNumberingSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

AST · строки 41–55

```
43 Вызывает FAdvancedRenamerSectionBase::Init(InRenamer)
45 Вызывает ComboBoxSourceOptions.Empty(ComboBoxTextOptions.Num())
46 Цикл — for (int32 Index = 0; Index < ComboBoxTextOptions.Num(); Index++)
48   Вызывает ComboBoxSourceOptions.Add(MakeShared<int32>(Index))
51 Записывает в Section.SectionName значение TEXT("NumberingLettering")
52 Вызывает Section.OnBeforeOperationExecutionStart().BindSP(this, &FAdvancedRenamerNumberingSection::ResetCurrentNumbering)
53 Вызывает Section.OnOperationExecuted().BindSP(this, &FAdvancedRenamerNumberingSection::ApplyNumbering)
54 Вызывает InRenamer->AddSection(Section)
```

<a id="sym-206413"></a>

## FAdvancedRenamerNumberingSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 57 · function

```
TSharedRef<SWidget> FAdvancedRenamerNumberingSection::GetWidget()
```

AST · строки 57–255

```
59 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
61 Возвращает SNew(SBorder) .BorderImage(FAdvancedRenamerStyle::Get().GetBrush("AdvancedRenamer.Style.BackgroundBorder")) .Content() [ SNew(SVerticalBox) // Numbering Header + SVerticalBox::Slot() .Padding(SectionContentFirstEntryPadding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FirstWidgetPadding) [ SAssignNew(AddNumberingCheckBox, SCheckBox) .IsChecked(this, &FAdvancedRenamerNumberingSection::IsAddNumberingChecked) .OnCheckStateChanged(this, &FAdvancedRenamerNumberingSection::OnAddNumberingCheckBoxChanged) ] + SHorizontalBox::Slot() .Padding(FirstWidgetPadding) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_AddNumberingLettering", "Auto Increment")) ] + SHorizontalBox::Slot() .Padding(LastWidgetPadding) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SBox) .HeightOverride(25.f) .MinDesiredWidth(160.f) [ SNew(SSegmentedControl<EAdvancedRenamerNumberingType>) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .IsEnabled(this, &FAdvancedRenamerNumberingSection::IsAddNumberingEnabled) .UniformPadding(FMargin(2.f, 0.f)) .SupportsEmptySelection(false) .SupportsMultiSelection(false) .Value(this, &FAdvancedRenamerNumberingSection::GetAddNumberingType) .OnValueChanged(this, &FAdvancedRenamerNumberingSection::OnAddNumberingTypeChanged) + SSegmentedControl<EAdvancedRenamerNumberingType>::Slot(EAdvancedRenamerNumberingType::Number) .Text(LOCTEXT("AR_NumberingType", "#")) + SSegmentedControl<EAdvancedRenamerNumberingType>::Slot(EAdvancedRenamerNumberingType::Letter) .Text(LOCTEXT("AR_LetteringType", "Aa")) ] ] ] // Add Number/Letter and Format + SVerticalBox::Slot() .Padding(SectionContentFirstEntryPadding) .AutoHeight() [ SNew(SBox) .HeightOverride(24.5f) [ SNew(SHorizontalBox) // Formatting + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FirstWidgetPadding) .FillWidth(0.3f) [ SNew(SHorizontalBox) .Visibility(this, &FAdvancedRenamerNumberingSection::IsAddNumberingTypeNumber) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FirstWidgetPadding) .AutoWidth() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_FormattingLabel", "Format")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) [ SAssignNew(FormattingComboBox, SComboBox<TSharedPtr<int32>>) .IsEnabled(this, &FAdvancedRenamerNumberingSection::IsAddNumberingEnabled) .OptionsSource(&ComboBoxSourceOptions) .InitiallySelectedItem(ComboBoxSourceOptions[0]) .ToolTipText(LOCTEXT("AR_FormatTooltip", "Select the format you prefer for the numbering")) .OnGenerateWidget(this, &FAdvancedRenamerNumberingSection::OnGenerateFormatWidget) .OnSelectionChanged(this, &FAdvancedRenamerNumberingSection::OnFormatSelectionChanged) .Content() [ SNew(STextBlock) .Text(this, &FAdvancedRenamerNumberingSection::GetCurrentFormatText) ] ] ] // Start + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(MiddleWidgetPadding) .FillWidth(0.3f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FirstWidgetPadding) .AutoWidth() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_Start", "Start")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &FAdvancedRenamerNumberingSection::GetNumberingIndex) // Add Number + SWidgetSwitcher::Slot() [ SAssignNew(AddNumberStartSpinBox, SSpinBox<int32>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .MinValue(0) .Value(this, &FAdvancedRenamerNumberingSection::GetAddNumberValue) .IsEnabled(this, &FAdvancedRenamerNumberingSection::IsAddNumberingEnabled) .OnValueChanged(this, &FAdvancedRenamerNumberingSection::OnAddNumberChanged) ] // Add Letter + SWidgetSwitcher::Slot() [ SAssignNew(AddLetterStartTextBox, SEditableTextBox) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .OnVerifyTextChanged(this, &FAdvancedRenamerNumberingSection::OnLetteringVerifyText) .Text(this, &FAdvancedRenamerNumberingSection::GetAddLetterText) .IsEnabled(this, &FAdvancedRenamerNumberingSection::IsAddNumberingEnabled) .OnTextChanged(this, &FAdvancedRenamerNumberingSection::OnAddLetterChanged) ] ] ] // Step + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(LastWidgetPadding) .FillWidth(0.3f) [ SNew(SHorizontalBox) .Visibility(this, &FAdvancedRenamerNumberingSection::IsAddNumberingTypeNumber) + SHorizontalBox::Slot() .Padding(FirstWidgetPadding) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_Step", "Step")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) [ SAssignNew(AddNumberStepSpinBox, SSpinBox<int32>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .MinValue(1) .MaxValue(99) .Value(this, &FAdvancedRenamerNumberingSection::GetAddNumberingStepValue) .IsEnabled(this, &FAdvancedRenamerNumberingSection::IsAddNumberingEnabled) .OnValueChanged(this, &FAdvancedRenamerNumberingSection::OnAddNumberingStepChanged) ] ] ] ] ]
```

<a id="sym-206414"></a>

## FAdvancedRenamerNumberingSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 257 · function

```
void FAdvancedRenamerNumberingSection::ResetToDefault()
```

AST · строки 257–273

```
259 Записывает в bIsAddNumberingSectionEnabled значение false
260 Записывает в bIsAddLetteringInputCorrect значение true
261 Записывает в AddNumberingType значение EAdvancedRenamerNumberingType::Number
262 Записывает в AddNumberingWidgetSwitcherIndex значение 0
263 Записывает в AddNumberValue значение 0
264 Записывает в AddLetterText значение LOCTEXT("AR_AddLetter", "A")
265 Записывает в AddNumberingStepValue значение 1
266 Записывает в CurrentAddNumberValue значение 1
267 Записывает в CurrentAddLetterString значение TEXT("")
268 Записывает в CurrentFormatChosen значение 0
269 Если (FormattingComboBox.IsValid() && !ComboBoxSourceOptions.IsEmpty())
271   Вызывает FormattingComboBox->SetSelectedItem(ComboBoxSourceOptions[0])
```

<a id="sym-206415"></a>

## FAdvancedRenamerNumberingSection::IsAddNumberingChecked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 275 · function

```
ECheckBoxState FAdvancedRenamerNumberingSection::IsAddNumberingChecked() const
```

Выбирает возвращаемое выражение по условию bIsAddNumberingSectionEnabled. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 275–278

```
277 Возвращает bIsAddNumberingSectionEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-206416"></a>

## FAdvancedRenamerNumberingSection::IsAddNumberingEnabled

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 280 · function

```
bool FAdvancedRenamerNumberingSection::IsAddNumberingEnabled() const
```

AST · строки 280–283

```
282 Возвращает bIsAddNumberingSectionEnabled
```

<a id="sym-206417"></a>

## FAdvancedRenamerNumberingSection::IsAddNumberingTypeNumber

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 285 · function

```
EVisibility FAdvancedRenamerNumberingSection::IsAddNumberingTypeNumber() const
```

AST · строки 285–288

```
287 Возвращает AddNumberingType == EAdvancedRenamerNumberingType::Number ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-206418"></a>

## FAdvancedRenamerNumberingSection::GetAddNumberingType

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 290 · function

```
EAdvancedRenamerNumberingType FAdvancedRenamerNumberingSection::GetAddNumberingType() const
```

AST · строки 290–293

```
292 Возвращает AddNumberingType
```

<a id="sym-206419"></a>

## FAdvancedRenamerNumberingSection::GetCurrentFormatText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 295 · function

```
FText FAdvancedRenamerNumberingSection::GetCurrentFormatText() const
```

AST · строки 295–302

```
297 Если (ComboBoxTextOptions.IsValidIndex(CurrentFormatChosen))
299   Возвращает ComboBoxTextOptions[CurrentFormatChosen]
301 Возвращает FText::GetEmpty()
```

<a id="sym-206420"></a>

## FAdvancedRenamerNumberingSection::GetNumberingIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 304 · function

```
int32 FAdvancedRenamerNumberingSection::GetNumberingIndex() const
```

AST · строки 304–307

```
306 Возвращает AddNumberingWidgetSwitcherIndex
```

<a id="sym-206421"></a>

## FAdvancedRenamerNumberingSection::GetAddNumberValue

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 309 · function

```
int32 FAdvancedRenamerNumberingSection::GetAddNumberValue() const
```

AST · строки 309–312

```
311 Возвращает AddNumberValue
```

<a id="sym-206422"></a>

## FAdvancedRenamerNumberingSection::GetAddLetterText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 314 · function

```
FText FAdvancedRenamerNumberingSection::GetAddLetterText() const
```

AST · строки 314–317

```
316 Возвращает AddLetterText
```

<a id="sym-206423"></a>

## FAdvancedRenamerNumberingSection::GetAddNumberingStepValue

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 319 · function

```
int32 FAdvancedRenamerNumberingSection::GetAddNumberingStepValue() const
```

AST · строки 319–322

```
321 Возвращает AddNumberingStepValue
```

<a id="sym-206424"></a>

## FAdvancedRenamerNumberingSection::GetFormatTextForIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 324 · function

```
FText FAdvancedRenamerNumberingSection::GetFormatTextForIndex(TSharedPtr<int32> InFormatIndex) const
```

AST · строки 324–335

```
326 Если (InFormatIndex.IsValid())
328   Объявляет — int32 Index = *InFormatIndex.Get();
329   Если (ComboBoxTextOptions.IsValidIndex(Index))
331     Возвращает ComboBoxTextOptions[Index]
334 Возвращает FText::GetEmpty()
```

<a id="sym-206425"></a>

## FAdvancedRenamerNumberingSection::GetFormattedNumber

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 337 · function

```
FString FAdvancedRenamerNumberingSection::GetFormattedNumber() const
```

AST · строки 337–357

```
339 Если (CurrentFormatChosen == 0)
341   Возвращает FString::Printf(TEXT("%01d"), CurrentAddNumberValue)
343 Если (CurrentFormatChosen == 1)
345   Возвращает FString::Printf(TEXT("%02d"), CurrentAddNumberValue)
347 Если (CurrentFormatChosen == 2)
349   Возвращает FString::Printf(TEXT("%03d"), CurrentAddNumberValue)
351 Если (CurrentFormatChosen == 3)
353   Возвращает FString::Printf(TEXT("%04d"), CurrentAddNumberValue)
356 Возвращает TEXT("Error: Format Not Valid")
```

<a id="sym-206426"></a>

## FAdvancedRenamerNumberingSection::OnGenerateFormatWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 359 · function

```
TSharedRef<SWidget> FAdvancedRenamerNumberingSection::OnGenerateFormatWidget(TSharedPtr<int32> InOption) const
```

AST · строки 359–369

```
361 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
363 Возвращает SNew(SBox) .Padding(VerticalPadding) [ SNew(STextBlock) .Text(this, &FAdvancedRenamerNumberingSection::GetFormatTextForIndex, InOption) ]
```

<a id="sym-206427"></a>

## FAdvancedRenamerNumberingSection::OnFormatSelectionChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 371 · function

```
void FAdvancedRenamerNumberingSection::OnFormatSelectionChanged(TSharedPtr<int32> InNewFormat,ESelectInfo::Type InSelectInfo)
```

AST · строки 371–383

```
373 Если (InNewFormat.IsValid())
375   Записывает в CurrentFormatChosen значение *InNewFormat.Get()
377 Иначе
380   Записывает в CurrentFormatChosen значение -1
382 Вызывает MarkRenamerDirty()
```

<a id="sym-206428"></a>

## FAdvancedRenamerNumberingSection::OnAddNumberingCheckBoxChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 385 · function

```
void FAdvancedRenamerNumberingSection::OnAddNumberingCheckBoxChanged(ECheckBoxState InNewState)
```

AST · строки 385–389

```
387 Записывает в bIsAddNumberingSectionEnabled значение InNewState == ECheckBoxState::Checked
388 Вызывает MarkRenamerDirty()
```

<a id="sym-206429"></a>

## FAdvancedRenamerNumberingSection::OnAddNumberingTypeChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 391 · function

```
void FAdvancedRenamerNumberingSection::OnAddNumberingTypeChanged(EAdvancedRenamerNumberingType InNewValue)
```

AST · строки 391–405

```
393 Записывает в AddNumberingType значение InNewValue
394 Выбор ветви — switch (AddNumberingType)
396   Ветка EAdvancedRenamerNumberingType::Number
397     Записывает в AddNumberingWidgetSwitcherIndex значение 0
398     Выходит из ближайшего цикла или switch — break;
400   Ветка EAdvancedRenamerNumberingType::Letter
401     Записывает в AddNumberingWidgetSwitcherIndex значение 1
402     Выходит из ближайшего цикла или switch — break;
404 Вызывает MarkRenamerDirty()
```

<a id="sym-206430"></a>

## FAdvancedRenamerNumberingSection::OnAddNumberChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 407 · function

```
void FAdvancedRenamerNumberingSection::OnAddNumberChanged(int32 InNewValue)
```

AST · строки 407–411

```
409 Записывает в AddNumberValue значение InNewValue
410 Вызывает MarkRenamerDirty()
```

<a id="sym-206431"></a>

## FAdvancedRenamerNumberingSection::OnAddLetterChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 413 · function

```
void FAdvancedRenamerNumberingSection::OnAddLetterChanged(const FText & InNewText)
```

AST · строки 413–417

```
415 Записывает в AddLetterText значение InNewText
416 Вызывает MarkRenamerDirty()
```

<a id="sym-206432"></a>

## FAdvancedRenamerNumberingSection::OnLetteringVerifyText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 419 · function

```
bool FAdvancedRenamerNumberingSection::OnLetteringVerifyText(const FText & InNewText,FText & OutErrorText)
```

AST · строки 419–435

```
421 Объявляет — FString NewString = InNewText.ToString();
423 Цикл — for (int32 StringIndex = 0; StringIndex < NewString.Len(); StringIndex++)
425   Если (!FChar::IsAlpha(NewString[StringIndex]))
427     Записывает в OutErrorText значение LOCTEXT("AR_LetterInputNotValid", "Only alphabetic character are allowed as input")
428     Записывает в bIsAddLetteringInputCorrect значение false
429     Возвращает false
433 Записывает в bIsAddLetteringInputCorrect значение true
434 Возвращает true
```

<a id="sym-206433"></a>

## FAdvancedRenamerNumberingSection::OnAddNumberingStepChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 437 · function

```
void FAdvancedRenamerNumberingSection::OnAddNumberingStepChanged(int32 InNewValue)
```

AST · строки 437–441

```
439 Записывает в AddNumberingStepValue значение InNewValue
440 Вызывает MarkRenamerDirty()
```

<a id="sym-206434"></a>

## FAdvancedRenamerNumberingSection::CanApplyAddNumberOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 443 · function

```
bool FAdvancedRenamerNumberingSection::CanApplyAddNumberOperation() const
```

Результат определяет оператор == для левого операнда AddNumberingType и правого операнда EAdvancedRenamerNumberingType::Number.

AST · строки 443–446

```
445 Возвращает AddNumberingType == EAdvancedRenamerNumberingType::Number
```

<a id="sym-206435"></a>

## FAdvancedRenamerNumberingSection::CanApplyAddLetterOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 448 · function

```
bool FAdvancedRenamerNumberingSection::CanApplyAddLetterOperation() const
```

AST · строки 448–451

```
450 Возвращает AddNumberingType == EAdvancedRenamerNumberingType::Letter && bIsAddLetteringInputCorrect
```

<a id="sym-206436"></a>

## FAdvancedRenamerNumberingSection::ApplyAddNumberOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 453 · function

```
void FAdvancedRenamerNumberingSection::ApplyAddNumberOperation(FString & OutOriginalName)
```

AST · строки 453–457

```
455 Обновляет OutOriginalName операцией += с GetFormattedNumber()
456 Обновляет CurrentAddNumberValue операцией += с AddNumberingStepValue
```

<a id="sym-206437"></a>

## FAdvancedRenamerNumberingSection::ApplyAddLetterOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 459 · function

```
void FAdvancedRenamerNumberingSection::ApplyAddLetterOperation(FString & OutOriginalName)
```

AST · строки 459–491

```
461 Объявляет — using namespace AdvancedRenamerNumberingSectionUtils;
463 Если (CurrentAddLetterString.IsEmpty())
465   Завершает вызов без значения
468 Обновляет OutOriginalName операцией += с CurrentAddLetterString
470 Объявляет — int32 CountToUse = LetteringStep;
472 Цикл — for (int32 CurrentLetteringChar = (CurrentAddLetterString.Len() - 1); CurrentLetteringChar >= 0; --CurrentLetteringChar)
474   Если (CountToUse == 0)
476     Выходит из ближайшего цикла или switch — break;
479   Объявляет — TCHAR& CurrentChar = CurrentAddLetterString[CurrentLetteringChar];
480   Объявляет — TCHAR LetterToUseAsReference = GetReferenceLetter(FChar::IsLower(CurrentChar));
482   Объявляет — int32 Difference = (CurrentChar - LetterToUseAsReference + CountToUse);
483   Записывает в CurrentChar значение LetterToUseAsReference + (Difference % 26)
484   Записывает в CountToUse значение (float)Difference / 26.f
486   Если (!CurrentAddLetterString.IsValidIndex(CurrentLetteringChar - 1) && CountToUse > 0)
488     Вызывает CurrentAddLetterString.InsertAt(0, LetterToUseAsReference)
```

<a id="sym-206438"></a>

## FAdvancedRenamerNumberingSection::ResetCurrentNumbering

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 493 · function

```
void FAdvancedRenamerNumberingSection::ResetCurrentNumbering()
```

AST · строки 493–497

```
495 Записывает в CurrentAddNumberValue значение AddNumberValue
496 Записывает в CurrentAddLetterString значение AddLetterText.ToString()
```

<a id="sym-206439"></a>

## FAdvancedRenamerNumberingSection::ApplyNumbering

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.cpp, строка 499 · function

```
void FAdvancedRenamerNumberingSection::ApplyNumbering(FString & OutOriginalName)
```

AST · строки 499–512

```
501 Если (bIsAddNumberingSectionEnabled)
503   Если (CanApplyAddNumberOperation())
505     Вызывает ApplyAddNumberOperation(OutOriginalName)
507   Иначе
507     Если (CanApplyAddLetterOperation())
509       Вызывает ApplyAddLetterOperation(OutOriginalName)
```

<a id="sym-206440"></a>

## FAdvancedRenamerNumberingSection::FAdvancedRenamerNumberingSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 26 · prototype

```
FAdvancedRenamerNumberingSection::FAdvancedRenamerNumberingSection()
```

[Разбор связанной реализации](symbols-0207.md#sym-206411)

<a id="sym-206441"></a>

## FAdvancedRenamerNumberingSection::~FAdvancedRenamerNumberingSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 28 · prototype

```
FAdvancedRenamerNumberingSection::~FAdvancedRenamerNumberingSection()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206442"></a>

## FAdvancedRenamerNumberingSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 31 · prototype

```
void FAdvancedRenamerNumberingSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

[Разбор связанной реализации](symbols-0207.md#sym-206412)

Комментарий исходника

```
Init the given section
```

<a id="sym-206443"></a>

## FAdvancedRenamerNumberingSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 34 · prototype

```
TSharedRef<SWidget> FAdvancedRenamerNumberingSection::GetWidget()
```

[Разбор связанной реализации](symbols-0207.md#sym-206413)

Комментарий исходника

```
Return the widget for this section
```

<a id="sym-206444"></a>

## FAdvancedRenamerNumberingSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 37 · prototype

```
void FAdvancedRenamerNumberingSection::ResetToDefault()
```

[Разбор связанной реализации](symbols-0207.md#sym-206414)

Комментарий исходника

```
Reset all values of the section to the default ones
```

<a id="sym-206445"></a>

## FAdvancedRenamerNumberingSection::IsAddNumberingChecked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 41 · prototype

```
ECheckBoxState FAdvancedRenamerNumberingSection::IsAddNumberingChecked() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206415)

Комментарий исходника

```
If checked the section will be enabled
```

<a id="sym-206446"></a>

## FAdvancedRenamerNumberingSection::IsAddNumberingEnabled

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 44 · prototype

```
bool FAdvancedRenamerNumberingSection::IsAddNumberingEnabled() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206416)

Комментарий исходника

```
Whether the section is enabled
```

<a id="sym-206447"></a>

## FAdvancedRenamerNumberingSection::IsAddNumberingTypeNumber

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 47 · prototype

```
EVisibility FAdvancedRenamerNumberingSection::IsAddNumberingTypeNumber() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206417)

Комментарий исходника

```
Visible if the type is Number, Collapsed otherwise
```

<a id="sym-206448"></a>

## FAdvancedRenamerNumberingSection::GetAddNumberingType

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 50 · prototype

```
EAdvancedRenamerNumberingType FAdvancedRenamerNumberingSection::GetAddNumberingType() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206418)

Комментарий исходника

```
Get the type of the AddNumbering, either by Number or by Letter
```

<a id="sym-206449"></a>

## FAdvancedRenamerNumberingSection::GetCurrentFormatText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 53 · prototype

```
FText FAdvancedRenamerNumberingSection::GetCurrentFormatText() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206419)

Комментарий исходника

```
Get the current Text Format
```

<a id="sym-206450"></a>

## FAdvancedRenamerNumberingSection::GetNumberingIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 56 · prototype

```
int32 FAdvancedRenamerNumberingSection::GetNumberingIndex() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206420)

Комментарий исходника

```
Get the Index of the WidgetSwitcher to either show the Number or the Letter
```

<a id="sym-206451"></a>

## FAdvancedRenamerNumberingSection::GetAddNumberValue

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 59 · prototype

```
int32 FAdvancedRenamerNumberingSection::GetAddNumberValue() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206421)

Комментарий исходника

```
Get the starting Number of the AddNumber SpinBox
```

<a id="sym-206452"></a>

## FAdvancedRenamerNumberingSection::GetAddLetterText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 62 · prototype

```
FText FAdvancedRenamerNumberingSection::GetAddLetterText() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206422)

Комментарий исходника

```
Get the starting Letter of the AddLetter TextBox
```

<a id="sym-206453"></a>

## FAdvancedRenamerNumberingSection::GetAddNumberingStepValue

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 65 · prototype

```
int32 FAdvancedRenamerNumberingSection::GetAddNumberingStepValue() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206423)

Комментарий исходника

```
Get the starting Number of the AddNumbering Step SpinBox
```

<a id="sym-206454"></a>

## FAdvancedRenamerNumberingSection::GetFormatTextForIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 68 · prototype

```
FText FAdvancedRenamerNumberingSection::GetFormatTextForIndex(TSharedPtr<int32> InFormatIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206424)

Комментарий исходника

```
Get the Text Format for the given InFormatIndex
```

<a id="sym-206455"></a>

## FAdvancedRenamerNumberingSection::GetFormattedNumber

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 71 · prototype

```
FString FAdvancedRenamerNumberingSection::GetFormattedNumber() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206425)

Комментарий исходника

```
Get the formatted Number Text
```

<a id="sym-206456"></a>

## FAdvancedRenamerNumberingSection::OnGenerateFormatWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 74 · prototype

```
TSharedRef<SWidget> FAdvancedRenamerNumberingSection::OnGenerateFormatWidget(TSharedPtr<int32> InOption) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206426)

Комментарий исходника

```
Generate the Format option widget for the ComboBox
```

<a id="sym-206457"></a>

## FAdvancedRenamerNumberingSection::OnFormatSelectionChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 77 · prototype

```
void FAdvancedRenamerNumberingSection::OnFormatSelectionChanged(TSharedPtr<int32> InNewFormat,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0207.md#sym-206427)

Комментарий исходника

```
Called when the Format selected change
```

<a id="sym-206458"></a>

## FAdvancedRenamerNumberingSection::OnAddNumberingCheckBoxChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 80 · prototype

```
void FAdvancedRenamerNumberingSection::OnAddNumberingCheckBoxChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0207.md#sym-206428)

Комментарий исходника

```
Called when the AddNumbering CheckBox state change
```

<a id="sym-206459"></a>

## FAdvancedRenamerNumberingSection::OnAddNumberingTypeChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 83 · prototype

```
void FAdvancedRenamerNumberingSection::OnAddNumberingTypeChanged(EAdvancedRenamerNumberingType InNewValue)
```

[Разбор связанной реализации](symbols-0207.md#sym-206429)

Комментарий исходника

```
Called when the AddNumbering type changed, it will be either by Number or Letter
```

<a id="sym-206460"></a>

## FAdvancedRenamerNumberingSection::OnAddNumberChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 86 · prototype

```
void FAdvancedRenamerNumberingSection::OnAddNumberChanged(int32 InNewValue)
```

[Разбор связанной реализации](symbols-0207.md#sym-206430)

Комментарий исходника

```
Called when the AddNumber number change
```

<a id="sym-206461"></a>

## FAdvancedRenamerNumberingSection::OnAddLetterChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 89 · prototype

```
void FAdvancedRenamerNumberingSection::OnAddLetterChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0207.md#sym-206431)

Комментарий исходника

```
Called when the AddLetter letter change
```

<a id="sym-206462"></a>

## FAdvancedRenamerNumberingSection::OnLetteringVerifyText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 92 · prototype

```
bool FAdvancedRenamerNumberingSection::OnLetteringVerifyText(const FText & InNewText,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0207.md#sym-206432)

Комментарий исходника

```
Called to verify that the Letter input is correct and allowed
```

<a id="sym-206463"></a>

## FAdvancedRenamerNumberingSection::OnAddNumberingStepChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 95 · prototype

```
void FAdvancedRenamerNumberingSection::OnAddNumberingStepChanged(int32 InNewValue)
```

[Разбор связанной реализации](symbols-0207.md#sym-206433)

Комментарий исходника

```
Called when the AddNumbering Step number change
```

<a id="sym-206464"></a>

## FAdvancedRenamerNumberingSection::CanApplyAddNumberOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 98 · prototype

```
bool FAdvancedRenamerNumberingSection::CanApplyAddNumberOperation() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206434)

Комментарий исходника

```
Whether the AddNumber operation can be executed
```

<a id="sym-206465"></a>

## FAdvancedRenamerNumberingSection::CanApplyAddLetterOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 101 · prototype

```
bool FAdvancedRenamerNumberingSection::CanApplyAddLetterOperation() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206435)

Комментарий исходника

```
Whether the AddLetter operation can be executed
```

<a id="sym-206466"></a>

## FAdvancedRenamerNumberingSection::ApplyAddNumberOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 104 · prototype

```
void FAdvancedRenamerNumberingSection::ApplyAddNumberOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206436)

Комментарий исходника

```
Execute logic for the AddNumber
```

<a id="sym-206467"></a>

## FAdvancedRenamerNumberingSection::ApplyAddLetterOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 107 · prototype

```
void FAdvancedRenamerNumberingSection::ApplyAddLetterOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206437)

Комментарий исходника

```
Execute logic for the AddLetter
```

<a id="sym-206468"></a>

## FAdvancedRenamerNumberingSection::ResetCurrentNumbering

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 110 · prototype

```
void FAdvancedRenamerNumberingSection::ResetCurrentNumbering()
```

[Разбор связанной реализации](symbols-0207.md#sym-206438)

Комментарий исходника

```
Reset current numbering
```

<a id="sym-206469"></a>

## FAdvancedRenamerNumberingSection::ApplyNumbering

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerNumberingSection.h, строка 113 · prototype

```
void FAdvancedRenamerNumberingSection::ApplyNumbering(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206439)

Комментарий исходника

```
Execute logic for this section
```

<a id="sym-206470"></a>

## FAdvancedRenamerRemovePrefixSection::FAdvancedRenamerRemovePrefixSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 17 · function

```
FAdvancedRenamerRemovePrefixSection::FAdvancedRenamerRemovePrefixSection()
```

Передаёт управление FAdvancedRenamerRemovePrefixSection::ResetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FAdvancedRenamerRemovePrefixSection::ResetToDefault()
```

<a id="sym-206471"></a>

## FAdvancedRenamerRemovePrefixSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 22 · function

```
void FAdvancedRenamerRemovePrefixSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

AST · строки 22–28

```
24 Вызывает FAdvancedRenamerSectionBase::Init(InRenamer)
25 Записывает в Section.SectionName значение TEXT("RemovePrefix")
26 Вызывает Section.OnOperationExecuted().BindSP(this, &FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixOperation)
27 Вызывает InRenamer->AddSection(Section)
```

<a id="sym-206472"></a>

## FAdvancedRenamerRemovePrefixSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 30 · function

```
TSharedRef<SWidget> FAdvancedRenamerRemovePrefixSection::GetWidget()
```

AST · строки 30–129

```
32 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
34 Возвращает SNew(SBorder) .BorderImage(FAdvancedRenamerStyle::Get().GetBrush("AdvancedRenamer.Style.BackgroundBorder")) .Content() [ SNew(SVerticalBox) // Remove Prefix CheckBox + SVerticalBox::Slot() .Padding(SectionContentFirstEntryPadding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FirstWidgetPadding) [ SAssignNew(RemoveOldPrefixCheckBox, SCheckBox) .IsChecked(this, &FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixChecked) .OnCheckStateChanged(this, &FAdvancedRenamerRemovePrefixSection::OnRemoveOldPrefixCheckBoxChanged) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_RemoveOldPrefix", "Remove Old Prefix")) ] ] // Remove Prefix + SVerticalBox::Slot() .Padding(SectionContentMiddleEntriesPadding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FirstWidgetPadding) [ SNew(SBox) .HeightOverride(25.f) .MinDesiredWidth(160.f) [ SNew(SSegmentedControl<EAdvancedRenamerRemoveOldType>) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .IsEnabled(this, &FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixEnabled) .UniformPadding(FMargin(2.f, 0.f)) .SupportsEmptySelection(false) .SupportsMultiSelection(false) .Value(this, &FAdvancedRenamerRemovePrefixSection::GetRemoveOldPrefixType) .OnValueChanged(this, &FAdvancedRenamerRemovePrefixSection::OnRemoveOldPrefixTypeChanged) + SSegmentedControl<EAdvancedRenamerRemoveOldType>::Slot(EAdvancedRenamerRemoveOldType::Separator) .Text(LOCTEXT("AR_PrefixSeparator", "Separator")) + SSegmentedControl<EAdvancedRenamerRemoveOldType>::Slot(EAdvancedRenamerRemoveOldType::Chars) .Text(LOCTEXT("AR_PrefixFirstChar(s)", "First Char(s)")) ] ] + SHorizontalBox::Slot() .Padding(LastWidgetPadding) [ SNew(SWidgetSwitcher) .IsEnabled(this, &FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixEnabled) .WidgetIndex(TAttribute<int32>::CreateLambda([this] () { return PrefixWidgetSwitcherIndex; })) + SWidgetSwitcher::Slot() [ SAssignNew(PrefixSeparatorTextBox, SEditableTextBox) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(this, &FAdvancedRenamerRemovePrefixSection::GetPrefixSeparatorText) .OnVerifyTextChanged(this, &FAdvancedRenamerRemovePrefixSection::OnPrefixSeparatorVerifyTextChanged) .OnTextChanged(this, &FAdvancedRenamerRemovePrefixSection::OnPrefixSeparatorChanged) ] + SWidgetSwitcher::Slot() [ SAssignNew(PrefixRemoveCharactersSpinBox, SSpinBox<uint8>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .MinValue(1) .MaxValue(9) .Value(this, &FAdvancedRenamerRemovePrefixSection::GetPrefixCharsValue) .OnValueChanged(this, &FAdvancedRenamerRemovePrefixSection::OnPrefixRemoveCharactersChanged) ] ] ] ]
```

<a id="sym-206473"></a>

## FAdvancedRenamerRemovePrefixSection::GetWidget::__anon365f8df40102

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 105 · function

```
FAdvancedRenamerRemovePrefixSection::GetWidget::__anon365f8df40102()
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Возвращает PrefixWidgetSwitcherIndex
```

<a id="sym-206474"></a>

## FAdvancedRenamerRemovePrefixSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 131 · function

```
void FAdvancedRenamerRemovePrefixSection::ResetToDefault()
```

AST · строки 131–138

```
133 Записывает в bRemoveOldPrefixSection значение false
134 Записывает в PrefixWidgetSwitcherIndex значение 0
135 Записывает в RemovePrefixCharsValue значение 1
136 Записывает в RemovePrefixSeparatorText значение LOCTEXT("AR_PrefixSeparatorText", "_")
137 Записывает в RemovePrefixType значение EAdvancedRenamerRemoveOldType::Separator
```

<a id="sym-206475"></a>

## FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixChecked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 140 · function

```
ECheckBoxState FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixChecked() const
```

Выбирает возвращаемое выражение по условию bRemoveOldPrefixSection. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 140–143

```
142 Возвращает bRemoveOldPrefixSection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-206476"></a>

## FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixEnabled

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 145 · function

```
bool FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixEnabled() const
```

AST · строки 145–148

```
147 Возвращает bRemoveOldPrefixSection
```

<a id="sym-206477"></a>

## FAdvancedRenamerRemovePrefixSection::OnRemoveOldPrefixCheckBoxChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 150 · function

```
void FAdvancedRenamerRemovePrefixSection::OnRemoveOldPrefixCheckBoxChanged(ECheckBoxState InNewState)
```

AST · строки 150–154

```
152 Записывает в bRemoveOldPrefixSection значение InNewState == ECheckBoxState::Checked
153 Вызывает MarkRenamerDirty()
```

<a id="sym-206478"></a>

## FAdvancedRenamerRemovePrefixSection::GetPrefixSeparatorText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 156 · function

```
FText FAdvancedRenamerRemovePrefixSection::GetPrefixSeparatorText() const
```

AST · строки 156–159

```
158 Возвращает RemovePrefixSeparatorText
```

<a id="sym-206479"></a>

## FAdvancedRenamerRemovePrefixSection::GetPrefixCharsValue

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 161 · function

```
uint8 FAdvancedRenamerRemovePrefixSection::GetPrefixCharsValue() const
```

AST · строки 161–164

```
163 Возвращает RemovePrefixCharsValue
```

<a id="sym-206480"></a>

## FAdvancedRenamerRemovePrefixSection::GetRemoveOldPrefixType

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 166 · function

```
EAdvancedRenamerRemoveOldType FAdvancedRenamerRemovePrefixSection::GetRemoveOldPrefixType() const
```

AST · строки 166–169

```
168 Возвращает RemovePrefixType
```

<a id="sym-206481"></a>

## FAdvancedRenamerRemovePrefixSection::OnPrefixSeparatorVerifyTextChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 171 · function

```
bool FAdvancedRenamerRemovePrefixSection::OnPrefixSeparatorVerifyTextChanged(const FText & InText,FText & OutErrorText) const
```

AST · строки 171–180

```
173 Если (InText.ToString().Len() > 1)
175   Записывает в OutErrorText значение LOCTEXT("SeparatorError", "Separators can only be a single character.")
176   Возвращает false
179 Возвращает true
```

<a id="sym-206482"></a>

## FAdvancedRenamerRemovePrefixSection::OnPrefixSeparatorChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 182 · function

```
void FAdvancedRenamerRemovePrefixSection::OnPrefixSeparatorChanged(const FText & InNewText)
```

AST · строки 182–186

```
184 Записывает в RemovePrefixSeparatorText значение InNewText
185 Вызывает MarkRenamerDirty()
```

<a id="sym-206483"></a>

## FAdvancedRenamerRemovePrefixSection::OnPrefixRemoveCharactersChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 188 · function

```
void FAdvancedRenamerRemovePrefixSection::OnPrefixRemoveCharactersChanged(uint8 InNewValue)
```

AST · строки 188–192

```
190 Записывает в RemovePrefixCharsValue значение InNewValue
191 Вызывает MarkRenamerDirty()
```

<a id="sym-206484"></a>

## FAdvancedRenamerRemovePrefixSection::OnRemoveOldPrefixTypeChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 194 · function

```
void FAdvancedRenamerRemovePrefixSection::OnRemoveOldPrefixTypeChanged(EAdvancedRenamerRemoveOldType InNewValue)
```

AST · строки 194–209

```
196 Записывает в RemovePrefixType значение InNewValue
197 Выбор ветви — switch (InNewValue)
199   Ветка EAdvancedRenamerRemoveOldType::Separator
200     Записывает в PrefixWidgetSwitcherIndex значение 0
201     Выходит из ближайшего цикла или switch — break;
202   Ветка EAdvancedRenamerRemoveOldType::Chars
203     Записывает в PrefixWidgetSwitcherIndex значение 1
204     Выходит из ближайшего цикла или switch — break;
205   Ветка default
206     Выходит из ближайшего цикла или switch — break;
208 Вызывает MarkRenamerDirty()
```

<a id="sym-206485"></a>

## FAdvancedRenamerRemovePrefixSection::CanApplyRemovePrefixSeparatorOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 211 · function

```
bool FAdvancedRenamerRemovePrefixSection::CanApplyRemovePrefixSeparatorOperation()
```

AST · строки 211–214

```
213 Возвращает RemovePrefixType == EAdvancedRenamerRemoveOldType::Separator && RemovePrefixSeparatorText.ToString().Len() == 1
```

<a id="sym-206486"></a>

## FAdvancedRenamerRemovePrefixSection::CanApplyRemovePrefixCharOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 216 · function

```
bool FAdvancedRenamerRemovePrefixSection::CanApplyRemovePrefixCharOperation()
```

Результат определяет оператор == для левого операнда RemovePrefixType и правого операнда EAdvancedRenamerRemoveOldType::Chars.

AST · строки 216–219

```
218 Возвращает RemovePrefixType == EAdvancedRenamerRemoveOldType::Chars
```

<a id="sym-206487"></a>

## FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixSeparatorOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 221 · function

```
void FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixSeparatorOperation(FString & OutOriginalName)
```

AST · строки 221–230

```
223 Объявляет — FString Separator = RemovePrefixSeparatorText.ToString();
224 Объявляет — const int32 PrefixStart = OutOriginalName.Find(Separator, ESearchCase::IgnoreCase);
226 Если (PrefixStart >= 0)
228   Вызывает OutOriginalName.RightChopInline(PrefixStart + Separator.Len())
```

<a id="sym-206488"></a>

## FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixCharOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 232 · function

```
void FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixCharOperation(FString & OutOriginalName)
```

Передаёт управление OutOriginalName.RightChopInline с аргументами RemovePrefixCharsValue. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает OutOriginalName.RightChopInline(RemovePrefixCharsValue)
```

<a id="sym-206489"></a>

## FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.cpp, строка 237 · function

```
void FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixOperation(FString & OutOriginalName)
```

AST · строки 237–250

```
239 Если (bRemoveOldPrefixSection)
241   Если (CanApplyRemovePrefixSeparatorOperation())
243     Вызывает ApplyRemovePrefixSeparatorOperation(OutOriginalName)
245   Иначе
245     Если (CanApplyRemovePrefixCharOperation())
247       Вызывает ApplyRemovePrefixCharOperation(OutOriginalName)
```

<a id="sym-206490"></a>

## FAdvancedRenamerRemovePrefixSection::FAdvancedRenamerRemovePrefixSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 19 · prototype

```
FAdvancedRenamerRemovePrefixSection::FAdvancedRenamerRemovePrefixSection()
```

[Разбор связанной реализации](symbols-0207.md#sym-206470)

<a id="sym-206491"></a>

## FAdvancedRenamerRemovePrefixSection::~FAdvancedRenamerRemovePrefixSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 21 · prototype

```
FAdvancedRenamerRemovePrefixSection::~FAdvancedRenamerRemovePrefixSection()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206492"></a>

## FAdvancedRenamerRemovePrefixSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 24 · prototype

```
void FAdvancedRenamerRemovePrefixSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

[Разбор связанной реализации](symbols-0207.md#sym-206471)

Комментарий исходника

```
Init the given section
```

<a id="sym-206493"></a>

## FAdvancedRenamerRemovePrefixSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 27 · prototype

```
TSharedRef<SWidget> FAdvancedRenamerRemovePrefixSection::GetWidget()
```

[Разбор связанной реализации](symbols-0207.md#sym-206472)

Комментарий исходника

```
Return the widget for this section
```

<a id="sym-206494"></a>

## FAdvancedRenamerRemovePrefixSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 30 · prototype

```
void FAdvancedRenamerRemovePrefixSection::ResetToDefault()
```

[Разбор связанной реализации](symbols-0207.md#sym-206474)

Комментарий исходника

```
Reset all values of the section to the default ones
```

<a id="sym-206495"></a>

## FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixChecked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 34 · prototype

```
ECheckBoxState FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixChecked() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206475)

Комментарий исходника

```
If checked the section will be enabled
```

<a id="sym-206496"></a>

## FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixEnabled

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 37 · prototype

```
bool FAdvancedRenamerRemovePrefixSection::IsRemoveOldPrefixEnabled() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206476)

Комментарий исходника

```
If checked it will remove all the current suffix numbers
```

<a id="sym-206497"></a>

## FAdvancedRenamerRemovePrefixSection::GetPrefixSeparatorText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 40 · prototype

```
FText FAdvancedRenamerRemovePrefixSection::GetPrefixSeparatorText() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206478)

Комментарий исходника

```
Get the separator text
```

<a id="sym-206498"></a>

## FAdvancedRenamerRemovePrefixSection::GetPrefixCharsValue

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 43 · prototype

```
uint8 FAdvancedRenamerRemovePrefixSection::GetPrefixCharsValue() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206479)

Комментарий исходника

```
Get the numbers of chars to remove
```

<a id="sym-206499"></a>

## FAdvancedRenamerRemovePrefixSection::GetRemoveOldPrefixType

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 46 · prototype

```
EAdvancedRenamerRemoveOldType FAdvancedRenamerRemovePrefixSection::GetRemoveOldPrefixType() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206480)

Комментарий исходника

```
Get the type of the remove, either by Separator or by number of Chars
```

<a id="sym-206500"></a>

## FAdvancedRenamerRemovePrefixSection::OnRemoveOldPrefixCheckBoxChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 49 · prototype

```
void FAdvancedRenamerRemovePrefixSection::OnRemoveOldPrefixCheckBoxChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0207.md#sym-206477)

Комментарий исходника

```
Called when the RemoveOldPrefix checkbox state change
```

<a id="sym-206501"></a>

## FAdvancedRenamerRemovePrefixSection::OnPrefixSeparatorVerifyTextChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 52 · prototype

```
bool FAdvancedRenamerRemovePrefixSection::OnPrefixSeparatorVerifyTextChanged(const FText & InText,FText & OutErrorText) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206481)

Комментарий исходника

```
Verify that the separator text is valid
```

<a id="sym-206502"></a>

## FAdvancedRenamerRemovePrefixSection::OnPrefixSeparatorChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 55 · prototype

```
void FAdvancedRenamerRemovePrefixSection::OnPrefixSeparatorChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0207.md#sym-206482)

Комментарий исходника

```
Called when the separator text change
```

<a id="sym-206503"></a>

## FAdvancedRenamerRemovePrefixSection::OnPrefixRemoveCharactersChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 58 · prototype

```
void FAdvancedRenamerRemovePrefixSection::OnPrefixRemoveCharactersChanged(uint8 InNewValue)
```

[Разбор связанной реализации](symbols-0207.md#sym-206483)

Комментарий исходника

```
Called when the remove chars number change
```

<a id="sym-206504"></a>

## FAdvancedRenamerRemovePrefixSection::OnRemoveOldPrefixTypeChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 61 · prototype

```
void FAdvancedRenamerRemovePrefixSection::OnRemoveOldPrefixTypeChanged(EAdvancedRenamerRemoveOldType InNewValue)
```

[Разбор связанной реализации](symbols-0207.md#sym-206484)

Комментарий исходника

```
Called when the remove type changed, it will be either by Separator or by number of Chars
```

<a id="sym-206505"></a>

## FAdvancedRenamerRemovePrefixSection::CanApplyRemovePrefixSeparatorOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 64 · prototype

```
bool FAdvancedRenamerRemovePrefixSection::CanApplyRemovePrefixSeparatorOperation()
```

[Разбор связанной реализации](symbols-0207.md#sym-206485)

Комментарий исходника

```
Whether or not the Remove by Separator operation can be executed
```

<a id="sym-206506"></a>

## FAdvancedRenamerRemovePrefixSection::CanApplyRemovePrefixCharOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 67 · prototype

```
bool FAdvancedRenamerRemovePrefixSection::CanApplyRemovePrefixCharOperation()
```

[Разбор связанной реализации](symbols-0207.md#sym-206486)

Комментарий исходника

```
Whether or not the Remove by number of Chars operation can be executed
```

<a id="sym-206507"></a>

## FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixSeparatorOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 70 · prototype

```
void FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixSeparatorOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206487)

Комментарий исходника

```
Execute logic for the Remove by Separator
```

<a id="sym-206508"></a>

## FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixCharOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 73 · prototype

```
void FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixCharOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206488)

Комментарий исходника

```
Execute logic for the Remove by number of Chars
```

<a id="sym-206509"></a>

## FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemovePrefixSection.h, строка 76 · prototype

```
void FAdvancedRenamerRemovePrefixSection::ApplyRemovePrefixOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206489)

Комментарий исходника

```
Execute logic for this section
```

<a id="sym-206510"></a>

## FAdvancedRenamerRemoveSuffixSection::FAdvancedRenamerRemoveSuffixSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 17 · function

```
FAdvancedRenamerRemoveSuffixSection::FAdvancedRenamerRemoveSuffixSection()
```

Передаёт управление FAdvancedRenamerRemoveSuffixSection::ResetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FAdvancedRenamerRemoveSuffixSection::ResetToDefault()
```

<a id="sym-206511"></a>

## FAdvancedRenamerRemoveSuffixSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 22 · function

```
void FAdvancedRenamerRemoveSuffixSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

AST · строки 22–28

```
24 Вызывает FAdvancedRenamerSectionBase::Init(InRenamer)
25 Записывает в Section.SectionName значение TEXT("RemoveSuffix")
26 Вызывает Section.OnOperationExecuted().BindSP(this, &FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixOperation)
27 Вызывает InRenamer->AddSection(Section)
```

<a id="sym-206512"></a>

## FAdvancedRenamerRemoveSuffixSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 30 · function

```
TSharedRef<SWidget> FAdvancedRenamerRemoveSuffixSection::GetWidget()
```

AST · строки 30–156

```
32 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
34 Возвращает SNew(SBorder) .BorderImage(FAdvancedRenamerStyle::Get().GetBrush("AdvancedRenamer.Style.BackgroundBorder")) .Content() [ SNew(SVerticalBox) // Remove Suffix CheckBox + SVerticalBox::Slot() .Padding(SectionContentFirstEntryPadding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FirstWidgetPadding) [ SAssignNew(RemoveOldSuffixCheckBox, SCheckBox) .IsChecked(this, &FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixChecked) .OnCheckStateChanged(this, &FAdvancedRenamerRemoveSuffixSection::OnRemoveOldSuffixCheckBoxChanged) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_RemoveOldSuffix", "Remove Old Suffix")) ] ] // Remove Suffix + SVerticalBox::Slot() .Padding(SectionContentMiddleEntriesPadding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FirstWidgetPadding) [ SNew(SBox) .HeightOverride(25.f) .MinDesiredWidth(160.f) [ SNew(SSegmentedControl<EAdvancedRenamerRemoveOldType>) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .IsEnabled(this, &FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixEnabled) .UniformPadding(FMargin(2.f, 0.f)) .SupportsEmptySelection(false) .SupportsMultiSelection(false) .Value(this, &FAdvancedRenamerRemoveSuffixSection::GetRemoveOldSuffixType) .OnValueChanged(this, &FAdvancedRenamerRemoveSuffixSection::OnRemoveOldSuffixTypeChanged) + SSegmentedControl<EAdvancedRenamerRemoveOldType>::Slot(EAdvancedRenamerRemoveOldType::Separator) .Text(LOCTEXT("AR_SuffixSeparator", "Separator")) + SSegmentedControl<EAdvancedRenamerRemoveOldType>::Slot(EAdvancedRenamerRemoveOldType::Chars) .Text(LOCTEXT("AR_SuffixFirstChar(s)", "Last Char(s)")) ] ] + SHorizontalBox::Slot() .Padding(LastWidgetPadding) [ SNew(SWidgetSwitcher) .IsEnabled(this, &FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixEnabled) .WidgetIndex(TAttribute<int32>::CreateLambda([this] () { return SuffixWidgetSwitcherIndex; })) + SWidgetSwitcher::Slot() [ SAssignNew(SuffixSeparatorTextBox, SEditableTextBox) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(this, &FAdvancedRenamerRemoveSuffixSection::GetSuffixSeparatorText) .OnVerifyTextChanged(this, &FAdvancedRenamerRemoveSuffixSection::OnSuffixSeparatorVerifyTextChanged) .OnTextChanged(this, &FAdvancedRenamerRemoveSuffixSection::OnSuffixSeparatorChanged) ] + SWidgetSwitcher::Slot() [ SAssignNew(SuffixRemoveCharactersSpinBox, SSpinBox<uint8>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .MinValue(1) .MaxValue(9) .Value(this, &FAdvancedRenamerRemoveSuffixSection::GetSuffixCharsValue) .OnValueChanged(this, &FAdvancedRenamerRemoveSuffixSection::OnSuffixRemoveCharactersChanged) ] ] ] // Remove Suffix Numbers + SVerticalBox::Slot() .Padding(SectionContentMiddleEntriesPadding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FirstWidgetPadding) .AutoWidth() [ SAssignNew(SuffixRemoveNumberCheckBox, SCheckBox) .IsChecked(this, &FAdvancedRenamerRemoveSuffixSection::IsSuffixRemoveNumberChecked) .OnCheckStateChanged(this, &FAdvancedRenamerRemoveSuffixSection::OnSuffixRemoveNumberCheckBoxChanged) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_SuffixRemoveNumber", "Remove Old Numbering")) ] ] ]
```

<a id="sym-206513"></a>

## FAdvancedRenamerRemoveSuffixSection::GetWidget::__anonb6d4135b0102

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 105 · function

```
FAdvancedRenamerRemoveSuffixSection::GetWidget::__anonb6d4135b0102()
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Возвращает SuffixWidgetSwitcherIndex
```

<a id="sym-206514"></a>

## FAdvancedRenamerRemoveSuffixSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 158 · function

```
void FAdvancedRenamerRemoveSuffixSection::ResetToDefault()
```

AST · строки 158–166

```
160 Записывает в bRemoveOldSuffixSection значение false
161 Записывает в bRemoveSuffixNumbers значение false
162 Записывает в SuffixWidgetSwitcherIndex значение 0
163 Записывает в RemoveSuffixCharsValue значение 1
164 Записывает в RemoveSuffixSeparatorText значение LOCTEXT("AR_SuffixSeparatorText", "_")
165 Записывает в RemoveSuffixType значение EAdvancedRenamerRemoveOldType::Separator
```

<a id="sym-206515"></a>

## FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixChecked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 168 · function

```
ECheckBoxState FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixChecked() const
```

Выбирает возвращаемое выражение по условию bRemoveOldSuffixSection. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 168–171

```
170 Возвращает bRemoveOldSuffixSection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-206516"></a>

## FAdvancedRenamerRemoveSuffixSection::IsSuffixRemoveNumberChecked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 173 · function

```
ECheckBoxState FAdvancedRenamerRemoveSuffixSection::IsSuffixRemoveNumberChecked() const
```

Выбирает возвращаемое выражение по условию bRemoveSuffixNumbers. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 173–176

```
175 Возвращает bRemoveSuffixNumbers ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-206517"></a>

## FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixEnabled

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 178 · function

```
bool FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixEnabled() const
```

AST · строки 178–181

```
180 Возвращает bRemoveOldSuffixSection
```

<a id="sym-206518"></a>

## FAdvancedRenamerRemoveSuffixSection::OnRemoveOldSuffixCheckBoxChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 183 · function

```
void FAdvancedRenamerRemoveSuffixSection::OnRemoveOldSuffixCheckBoxChanged(ECheckBoxState InNewState)
```

AST · строки 183–187

```
185 Записывает в bRemoveOldSuffixSection значение InNewState == ECheckBoxState::Checked
186 Вызывает MarkRenamerDirty()
```

<a id="sym-206519"></a>

## FAdvancedRenamerRemoveSuffixSection::OnSuffixRemoveNumberCheckBoxChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 189 · function

```
void FAdvancedRenamerRemoveSuffixSection::OnSuffixRemoveNumberCheckBoxChanged(ECheckBoxState InNewState)
```

AST · строки 189–193

```
191 Записывает в bRemoveSuffixNumbers значение InNewState == ECheckBoxState::Checked
192 Вызывает MarkRenamerDirty()
```

<a id="sym-206520"></a>

## FAdvancedRenamerRemoveSuffixSection::GetSuffixSeparatorText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 195 · function

```
FText FAdvancedRenamerRemoveSuffixSection::GetSuffixSeparatorText() const
```

AST · строки 195–198

```
197 Возвращает RemoveSuffixSeparatorText
```

<a id="sym-206521"></a>

## FAdvancedRenamerRemoveSuffixSection::GetSuffixCharsValue

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 200 · function

```
uint8 FAdvancedRenamerRemoveSuffixSection::GetSuffixCharsValue() const
```

AST · строки 200–203

```
202 Возвращает RemoveSuffixCharsValue
```

<a id="sym-206522"></a>

## FAdvancedRenamerRemoveSuffixSection::GetRemoveOldSuffixType

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 205 · function

```
EAdvancedRenamerRemoveOldType FAdvancedRenamerRemoveSuffixSection::GetRemoveOldSuffixType() const
```

AST · строки 205–208

```
207 Возвращает RemoveSuffixType
```

<a id="sym-206523"></a>

## FAdvancedRenamerRemoveSuffixSection::OnSuffixSeparatorVerifyTextChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 210 · function

```
bool FAdvancedRenamerRemoveSuffixSection::OnSuffixSeparatorVerifyTextChanged(const FText & InText,FText & OutErrorText) const
```

AST · строки 210–219

```
212 Если (InText.ToString().Len() > 1)
214   Записывает в OutErrorText значение LOCTEXT("SeparatorError", "Separators can only be a single character.")
215   Возвращает false
218 Возвращает true
```

<a id="sym-206524"></a>

## FAdvancedRenamerRemoveSuffixSection::OnSuffixSeparatorChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 221 · function

```
void FAdvancedRenamerRemoveSuffixSection::OnSuffixSeparatorChanged(const FText & InNewText)
```

AST · строки 221–225

```
223 Записывает в RemoveSuffixSeparatorText значение InNewText
224 Вызывает MarkRenamerDirty()
```

<a id="sym-206525"></a>

## FAdvancedRenamerRemoveSuffixSection::OnSuffixRemoveCharactersChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 227 · function

```
void FAdvancedRenamerRemoveSuffixSection::OnSuffixRemoveCharactersChanged(uint8 InNewValue)
```

AST · строки 227–231

```
229 Записывает в RemoveSuffixCharsValue значение InNewValue
230 Вызывает MarkRenamerDirty()
```

<a id="sym-206526"></a>

## FAdvancedRenamerRemoveSuffixSection::OnRemoveOldSuffixTypeChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 233 · function

```
void FAdvancedRenamerRemoveSuffixSection::OnRemoveOldSuffixTypeChanged(EAdvancedRenamerRemoveOldType InNewValue)
```

AST · строки 233–248

```
235 Записывает в RemoveSuffixType значение InNewValue
236 Выбор ветви — switch (InNewValue)
238   Ветка EAdvancedRenamerRemoveOldType::Separator
239     Записывает в SuffixWidgetSwitcherIndex значение 0
240     Выходит из ближайшего цикла или switch — break;
241   Ветка EAdvancedRenamerRemoveOldType::Chars
242     Записывает в SuffixWidgetSwitcherIndex значение 1
243     Выходит из ближайшего цикла или switch — break;
244   Ветка default
245     Выходит из ближайшего цикла или switch — break;
247 Вызывает MarkRenamerDirty()
```

<a id="sym-206527"></a>

## FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixSeparatorOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 250 · function

```
bool FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixSeparatorOperation()
```

AST · строки 250–253

```
252 Возвращает RemoveSuffixType == EAdvancedRenamerRemoveOldType::Separator && RemoveSuffixSeparatorText.ToString().Len() == 1
```

<a id="sym-206528"></a>

## FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixCharOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 255 · function

```
bool FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixCharOperation()
```

Результат определяет оператор == для левого операнда RemoveSuffixType и правого операнда EAdvancedRenamerRemoveOldType::Chars.

AST · строки 255–258

```
257 Возвращает RemoveSuffixType == EAdvancedRenamerRemoveOldType::Chars
```

<a id="sym-206529"></a>

## FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixNumbers

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 260 · function

```
bool FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixNumbers()
```

AST · строки 260–263

```
262 Возвращает bRemoveSuffixNumbers
```

<a id="sym-206530"></a>

## FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixSeparatorOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 265 · function

```
void FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixSeparatorOperation(FString & OutOriginalName)
```

AST · строки 265–274

```
267 Объявляет — FString Separator = RemoveSuffixSeparatorText.ToString();
268 Объявляет — const int32 SuffixStart = OutOriginalName.Find(Separator, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
270 Если (SuffixStart >= 0)
272   Вызывает OutOriginalName.LeftInline(SuffixStart)
```

<a id="sym-206531"></a>

## FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixCharOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 276 · function

```
void FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixCharOperation(FString & OutOriginalName)
```

Передаёт управление OutOriginalName.LeftChopInline с аргументами RemoveSuffixCharsValue. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает OutOriginalName.LeftChopInline(RemoveSuffixCharsValue)
```

<a id="sym-206532"></a>

## FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixNumbers

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 281 · function

```
void FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixNumbers(FString & OutOriginalName)
```

AST · строки 281–299

```
283 Объявляет — static constexpr TCHAR FirstDigit = '0';
284 Объявляет — static constexpr TCHAR LastDigit = '9';
286 Объявляет — int32 LastDigitIndex = OutOriginalName.Len() - 1;
288 Цикл с условием — while (LastDigitIndex >= 0)
290   Если (OutOriginalName[LastDigitIndex] < FirstDigit || OutOriginalName[LastDigitIndex] > LastDigit)
292     Выходит из ближайшего цикла или switch — break;
295   Операция — --LastDigitIndex
298 Вызывает OutOriginalName.LeftInline(LastDigitIndex + 1)
```

<a id="sym-206533"></a>

## FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.cpp, строка 301 · function

```
void FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixOperation(FString & OutOriginalName)
```

AST · строки 301–319

```
303 Если (CanApplyRemoveSuffixNumbers())
305   Вызывает ApplyRemoveSuffixNumbers(OutOriginalName)
308 Если (bRemoveOldSuffixSection)
310   Если (CanApplyRemoveSuffixSeparatorOperation())
312     Вызывает ApplyRemoveSuffixSeparatorOperation(OutOriginalName)
314   Иначе
314     Если (CanApplyRemoveSuffixCharOperation())
316       Вызывает ApplyRemoveSuffixCharOperation(OutOriginalName)
```

<a id="sym-206534"></a>

## FAdvancedRenamerRemoveSuffixSection::FAdvancedRenamerRemoveSuffixSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 22 · prototype

```
FAdvancedRenamerRemoveSuffixSection::FAdvancedRenamerRemoveSuffixSection()
```

[Разбор связанной реализации](symbols-0207.md#sym-206510)

<a id="sym-206535"></a>

## FAdvancedRenamerRemoveSuffixSection::~FAdvancedRenamerRemoveSuffixSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 24 · prototype

```
FAdvancedRenamerRemoveSuffixSection::~FAdvancedRenamerRemoveSuffixSection()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206536"></a>

## FAdvancedRenamerRemoveSuffixSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 27 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

[Разбор связанной реализации](symbols-0207.md#sym-206511)

Комментарий исходника

```
Init the given section
```

<a id="sym-206537"></a>

## FAdvancedRenamerRemoveSuffixSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 30 · prototype

```
TSharedRef<SWidget> FAdvancedRenamerRemoveSuffixSection::GetWidget()
```

[Разбор связанной реализации](symbols-0207.md#sym-206512)

Комментарий исходника

```
Return the widget for this section
```

<a id="sym-206538"></a>

## FAdvancedRenamerRemoveSuffixSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 33 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::ResetToDefault()
```

[Разбор связанной реализации](symbols-0207.md#sym-206514)

Комментарий исходника

```
Reset all values of the section to the default ones
```

<a id="sym-206539"></a>

## FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixChecked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 38 · prototype

```
ECheckBoxState FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixChecked() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206515)

Комментарий исходника

```
If checked the section will be enabled
```

<a id="sym-206540"></a>

## FAdvancedRenamerRemoveSuffixSection::IsSuffixRemoveNumberChecked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 41 · prototype

```
ECheckBoxState FAdvancedRenamerRemoveSuffixSection::IsSuffixRemoveNumberChecked() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206516)

Комментарий исходника

```
If checked it will remove all the current suffix numbers
```

<a id="sym-206541"></a>

## FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixEnabled

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 44 · prototype

```
bool FAdvancedRenamerRemoveSuffixSection::IsRemoveOldSuffixEnabled() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206517)

Комментарий исходника

```
Whether or not the section is enabled
```

<a id="sym-206542"></a>

## FAdvancedRenamerRemoveSuffixSection::GetSuffixSeparatorText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 47 · prototype

```
FText FAdvancedRenamerRemoveSuffixSection::GetSuffixSeparatorText() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206520)

Комментарий исходника

```
Get the separator text
```

<a id="sym-206543"></a>

## FAdvancedRenamerRemoveSuffixSection::GetSuffixCharsValue

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 50 · prototype

```
uint8 FAdvancedRenamerRemoveSuffixSection::GetSuffixCharsValue() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206521)

Комментарий исходника

```
Get the numbers of chars to remove
```

<a id="sym-206544"></a>

## FAdvancedRenamerRemoveSuffixSection::GetRemoveOldSuffixType

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 53 · prototype

```
EAdvancedRenamerRemoveOldType FAdvancedRenamerRemoveSuffixSection::GetRemoveOldSuffixType() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206522)

Комментарий исходника

```
Get the type of the remove, either by Separator or by number of Chars
```

<a id="sym-206545"></a>

## FAdvancedRenamerRemoveSuffixSection::OnRemoveOldSuffixCheckBoxChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 56 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::OnRemoveOldSuffixCheckBoxChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0207.md#sym-206518)

Комментарий исходника

```
Called when the RemoveOldSuffix checkbox state change
```

<a id="sym-206546"></a>

## FAdvancedRenamerRemoveSuffixSection::OnSuffixRemoveNumberCheckBoxChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 59 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::OnSuffixRemoveNumberCheckBoxChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0207.md#sym-206519)

Комментарий исходника

```
Called when the RemoveNumber checkbox state change
```

<a id="sym-206547"></a>

## FAdvancedRenamerRemoveSuffixSection::OnSuffixSeparatorVerifyTextChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 62 · prototype

```
bool FAdvancedRenamerRemoveSuffixSection::OnSuffixSeparatorVerifyTextChanged(const FText & InText,FText & OutErrorText) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206523)

Комментарий исходника

```
Verify that the separator text is valid
```

<a id="sym-206548"></a>

## FAdvancedRenamerRemoveSuffixSection::OnSuffixSeparatorChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 65 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::OnSuffixSeparatorChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0207.md#sym-206524)

Комментарий исходника

```
Called when the separator text change
```

<a id="sym-206549"></a>

## FAdvancedRenamerRemoveSuffixSection::OnSuffixRemoveCharactersChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 68 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::OnSuffixRemoveCharactersChanged(uint8 InNewValue)
```

[Разбор связанной реализации](symbols-0207.md#sym-206525)

Комментарий исходника

```
Called when the remove chars number change
```

<a id="sym-206550"></a>

## FAdvancedRenamerRemoveSuffixSection::OnRemoveOldSuffixTypeChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 71 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::OnRemoveOldSuffixTypeChanged(EAdvancedRenamerRemoveOldType InNewValue)
```

[Разбор связанной реализации](symbols-0207.md#sym-206526)

Комментарий исходника

```
Called when the remove type changed, it will be either by Separator or by number of Chars
```

<a id="sym-206551"></a>

## FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixSeparatorOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 74 · prototype

```
bool FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixSeparatorOperation()
```

[Разбор связанной реализации](symbols-0207.md#sym-206527)

Комментарий исходника

```
Whether or not the Remove by Separator operation can be executed
```

<a id="sym-206552"></a>

## FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixCharOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 77 · prototype

```
bool FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixCharOperation()
```

[Разбор связанной реализации](symbols-0207.md#sym-206528)

Комментарий исходника

```
Whether or not the Remove by number of Chars operation can be executed
```

<a id="sym-206553"></a>

## FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixNumbers

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 80 · prototype

```
bool FAdvancedRenamerRemoveSuffixSection::CanApplyRemoveSuffixNumbers()
```

[Разбор связанной реализации](symbols-0207.md#sym-206529)

Комментарий исходника

```
Whether or not the RemoveNumbers operation can be executed
```

<a id="sym-206554"></a>

## FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixSeparatorOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 83 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixSeparatorOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206530)

Комментарий исходника

```
Execute logic for the Remove by Separator
```

<a id="sym-206555"></a>

## FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixCharOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 86 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixCharOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206531)

Комментарий исходника

```
Execute logic for the Remove by number of Chars
```

<a id="sym-206556"></a>

## FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixNumbers

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 89 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixNumbers(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206532)

Комментарий исходника

```
Execute logic for the RemoveNumbers
```

<a id="sym-206557"></a>

## FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerRemoveSuffixSection.h, строка 92 · prototype

```
void FAdvancedRenamerRemoveSuffixSection::ApplyRemoveSuffixOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206533)

Комментарий исходника

```
Execute logic for this section
```

<a id="sym-206558"></a>

## FAdvancedRenamerSearchAndReplaceSection::FAdvancedRenamerSearchAndReplaceSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 18 · function

```
FAdvancedRenamerSearchAndReplaceSection::FAdvancedRenamerSearchAndReplaceSection()
```

Передаёт управление FAdvancedRenamerSearchAndReplaceSection::ResetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает FAdvancedRenamerSearchAndReplaceSection::ResetToDefault()
```

<a id="sym-206559"></a>

## FAdvancedRenamerSearchAndReplaceSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 23 · function

```
void FAdvancedRenamerSearchAndReplaceSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

AST · строки 23–29

```
25 Вызывает FAdvancedRenamerSectionBase::Init(InRenamer)
26 Записывает в Section.SectionName значение TEXT("SearchAndReplaceSection")
27 Вызывает Section.OnOperationExecuted().BindSP(this, &FAdvancedRenamerSearchAndReplaceSection::ApplySearchAndReplaceOrRenameOperation)
28 Вызывает InRenamer->AddSection(Section)
```

<a id="sym-206560"></a>

## FAdvancedRenamerSearchAndReplaceSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 31 · function

```
TSharedRef<SWidget> FAdvancedRenamerSearchAndReplaceSection::GetWidget()
```

AST · строки 31–180

```
33 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
35 Возвращает SNew(SBorder) .BorderImage(FAdvancedRenamerStyle::Get().GetBrush("AdvancedRenamer.Style.BackgroundBorder")) .Content() [ SNew(SVerticalBox) // Title + SVerticalBox::Slot() .Padding(SectionContentFirstEntryPadding) .AutoHeight() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.TitleFont")) .Text(LOCTEXT("AR_SearchReplaceTitle", "Rename")) ] + SVerticalBox::Slot() .Padding(SectionContentMiddleEntriesPadding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FirstWidgetPadding) [ SNew(SBox) .HeightOverride(25.f) .MinDesiredWidth(160.f) [ SNew(SSegmentedControl<EAdvancedRenamerSearchAndReplaceType>) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .UniformPadding(FMargin(2.f, 0.f)) .SupportsEmptySelection(false) .SupportsMultiSelection(false) .Value(SearchAndReplaceType) .OnValueChanged_Lambda([this] (EAdvancedRenamerSearchAndReplaceType InSearchAndReplaceType) { SearchAndReplaceType = InSearchAndReplaceType; MarkRenamerDirty(); }) + SSegmentedControl<EAdvancedRenamerSearchAndReplaceType>::Slot(EAdvancedRenamerSearchAndReplaceType::PlainText) .Text(LOCTEXT("BR_PlainText", "Plain Text")) + SSegmentedControl<EAdvancedRenamerSearchAndReplaceType>::Slot(EAdvancedRenamerSearchAndReplaceType::RegularExpression) .Text(LOCTEXT("BR_Regex", "Regex")) ] ] // Regex Help + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Help")) .OnMouseButtonDown(this, &FAdvancedRenamerSearchAndReplaceSection::OnRegexHelp) ] // Ignore case + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4.f, 0.f)) [ SAssignNew(SearchReplaceIgnoreCaseCheckBox, SCheckBox) .IsChecked(this, &FAdvancedRenamerSearchAndReplaceSection::IsSearchReplaceIgnoreCaseChecked) .OnCheckStateChanged(this, &FAdvancedRenamerSearchAndReplaceSection::OnSearchReplaceIgnoreCaseCheckBoxChanged) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_IgnoreCase", "Ignore Case")) ] ] // Search text + SVerticalBox::Slot() .Padding(SectionContentMiddleEntriesPadding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FirstWidgetPadding) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .WidthOverride(65.f) [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_SearchLabel", "Search")) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(SearchReplaceSearchTextBox, SEditableTextBox) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .HintText(LOCTEXT("AR_RegexSearchHint", "Search (Optional)")) .Text(this, &FAdvancedRenamerSearchAndReplaceSection::GetSearchText) .OnTextChanged(this, &FAdvancedRenamerSearchAndReplaceSection::OnSearchTextChanged) ] ] // Rename/Replace text + SVerticalBox::Slot() .Padding(SectionContentMiddleEntriesPadding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FirstWidgetPadding) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .Text(LOCTEXT("AR_RenameReplaceLabel", "Rename To")) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(SearchReplaceReplaceTextBox, SEditableTextBox) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont")) .HintText(LOCTEXT("AR_RenameReplaceHint", "Replace")) .Text(this, &FAdvancedRenamerSearchAndReplaceSection::GetReplaceText) .OnTextChanged(this, &FAdvancedRenamerSearchAndReplaceSection::OnReplaceTextChanged) ] ] ]
```

<a id="sym-206561"></a>

## FAdvancedRenamerSearchAndReplaceSection::GetWidget::__anon462f5cfd0102

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 74 · function

```
FAdvancedRenamerSearchAndReplaceSection::GetWidget::__anon462f5cfd0102(EAdvancedRenamerSearchAndReplaceType InSearchAndReplaceType)
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [this]
75 Записывает в SearchAndReplaceType значение InSearchAndReplaceType
76 Вызывает MarkRenamerDirty()
```

<a id="sym-206562"></a>

## FAdvancedRenamerSearchAndReplaceSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 182 · function

```
void FAdvancedRenamerSearchAndReplaceSection::ResetToDefault()
```

AST · строки 182–188

```
184 Записывает в SearchCaseType значение ESearchCase::IgnoreCase
185 Записывает в SearchAndReplaceType значение EAdvancedRenamerSearchAndReplaceType::PlainText
186 Записывает в SearchText значение FText::GetEmpty()
187 Записывает в ReplaceText значение FText::GetEmpty()
```

<a id="sym-206563"></a>

## FAdvancedRenamerSearchAndReplaceSection::OnRegexHelp

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 190 · function

```
FReply FAdvancedRenamerSearchAndReplaceSection::OnRegexHelp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 190–194

```
192 Вызывает FPlatformProcess::LaunchURL(*GetRegexDocumentationURL(), nullptr, nullptr)
193 Возвращает FReply::Handled()
```

<a id="sym-206564"></a>

## FAdvancedRenamerSearchAndReplaceSection::IsSearchReplaceIgnoreCaseChecked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 196 · function

```
ECheckBoxState FAdvancedRenamerSearchAndReplaceSection::IsSearchReplaceIgnoreCaseChecked() const
```

AST · строки 196–199

```
198 Возвращает SearchCaseType == ESearchCase::IgnoreCase ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-206565"></a>

## FAdvancedRenamerSearchAndReplaceSection::OnSearchReplaceIgnoreCaseCheckBoxChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 201 · function

```
void FAdvancedRenamerSearchAndReplaceSection::OnSearchReplaceIgnoreCaseCheckBoxChanged(ECheckBoxState InNewState)
```

AST · строки 201–208

```
203 Записывает в SearchCaseType значение InNewState == ECheckBoxState::Checked ? ESearchCase::IgnoreCase : ESearchCase::CaseSensitive
204 Если (const TSharedPtr<IAdvancedRenamer>& Renamer = RenamerWeakPtr.Pin())
206   Вызывает Renamer->MarkDirty()
```

<a id="sym-206566"></a>

## FAdvancedRenamerSearchAndReplaceSection::OnSearchTextChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 210 · function

```
void FAdvancedRenamerSearchAndReplaceSection::OnSearchTextChanged(const FText & InNewText)
```

AST · строки 210–214

```
212 Записывает в SearchText значение InNewText
213 Вызывает MarkRenamerDirty()
```

<a id="sym-206567"></a>

## FAdvancedRenamerSearchAndReplaceSection::GetSearchText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 216 · function

```
FText FAdvancedRenamerSearchAndReplaceSection::GetSearchText() const
```

AST · строки 216–219

```
218 Возвращает SearchText
```

<a id="sym-206568"></a>

## FAdvancedRenamerSearchAndReplaceSection::OnReplaceTextChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 221 · function

```
void FAdvancedRenamerSearchAndReplaceSection::OnReplaceTextChanged(const FText & InNewText)
```

AST · строки 221–225

```
223 Записывает в ReplaceText значение InNewText
224 Вызывает MarkRenamerDirty()
```

<a id="sym-206569"></a>

## FAdvancedRenamerSearchAndReplaceSection::GetReplaceText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 227 · function

```
FText FAdvancedRenamerSearchAndReplaceSection::GetReplaceText() const
```

AST · строки 227–230

```
229 Возвращает ReplaceText
```

<a id="sym-206570"></a>

## FAdvancedRenamerSearchAndReplaceSection::RegexReplace

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 232 · function

```
FString FAdvancedRenamerSearchAndReplaceSection::RegexReplace(const FString & InOriginalString,const FRegexPattern & InPattern,const FString & InReplaceString) const
```

AST · строки 232–353

```
234 Объявляет — static const FString EscapeString = TEXT("\\");
235 Объявляет — static constexpr TCHAR EscapeChar = '\\';
236 Объявляет — static const FString GroupString = TEXT("$");
237 Объявляет — static constexpr TCHAR GroupChar = '$';
238 Объявляет — static constexpr TCHAR FirstDigit = '0';
239 Объявляет — static constexpr TCHAR LastDigit = '9';
240 Объявляет — static constexpr TCHAR NullChar = 0;
242 Объявляет — FRegexMatcher Matcher(InPattern, InOriginalString);
244 Объявляет — FString Output = "";
245 Объявляет — int32 StartCharIndex = 0;
246 Объявляет — bool bReadingGroupName = false;
247 Объявляет — int32 GroupIndex = INDEX_NONE;
249 Цикл с условием — while (Matcher.FindNext())
252   Если (StartCharIndex != Matcher.GetMatchBeginning())
254     Обновляет Output операцией += с InOriginalString.Mid(StartCharIndex, Matcher.GetMatchBeginning() - StartCharIndex)
257   Объявляет — bool bEscaped = false;
259   Цикл — for (int32 CharIndex = 0; CharIndex <= InReplaceString.Len(); ++CharIndex)
261     Объявляет — const TCHAR& Char = CharIndex < InReplaceString.Len() ? InReplaceString[CharIndex] : NullChar;
263     Если (bReadingGroupName)
266       Если (Char >= FirstDigit && Char <= LastDigit)
268         Если (GroupIndex == INDEX_NONE)
270           Записывает в GroupIndex значение 0
272         Иначе
272           Если (GroupIndex > 0)
274             Обновляет GroupIndex операцией *= с 10
277         Объявляет — const int32 NextDigit = static_cast<int32>(Char - FirstDigit);
278         Обновляет GroupIndex операцией += с NextDigit
279         Переходит к следующей итерации — continue;
282       Иначе
282         Если (GroupIndex > 0)
284           Если (Matcher.GetCaptureGroupBeginning(GroupIndex) == INDEX_NONE)
286             Вызывает UE_LOGF(LogARP, Error, "Regex: Capture group does not exist %d.", GroupIndex)
289           Обновляет Output операцией += с Matcher.GetCaptureGroup(GroupIndex)
292         Иначе
292           Если (GroupIndex == 0)
294             Обновляет Output операцией += с InOriginalString.Mid(Matcher.GetMatchBeginning(), Matcher.GetMatchEnding() - Matcher.GetMatchBeginning())
297           Иначе
299             Вызывает UE_LOGF(LogARP, Error, "Regex: Unescaped %ls.", *GroupString)
301             Обновляет Output операцией += с GroupString
304       Записывает в bReadingGroupName значение false
309     Если (!bEscaped)
311       Если (Char == EscapeChar)
313         Записывает в bEscaped значение true
314         Переходит к следующей итерации — continue;
317       Если (Char == GroupChar)
319         Записывает в bReadingGroupName значение true
320         Записывает в GroupIndex значение INDEX_NONE
321         Переходит к следующей итерации — continue;
324     Иначе
327       Если (Char == NullChar)
329         Вызывает UE_LOGF(LogARP, Error, "Regex: Unescaped %ls.", *EscapeString)
331         Обновляет Output операцией += с EscapeChar
335     Если (Char != NullChar)
337       Обновляет Output операцией += с Char
340     Записывает в bEscaped значение false
343   Записывает в StartCharIndex значение Matcher.GetMatchEnding()
347 Если (StartCharIndex < InOriginalString.Len())
349   Обновляет Output операцией += с InOriginalString.Mid(StartCharIndex)
352 Возвращает Output
```

<a id="sym-206571"></a>

## FAdvancedRenamerSearchAndReplaceSection::CanApplySearchAndReplaceOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 355 · function

```
bool FAdvancedRenamerSearchAndReplaceSection::CanApplySearchAndReplaceOperation()
```

AST · строки 355–358

```
357 Возвращает !SearchText.IsEmpty()
```

<a id="sym-206572"></a>

## FAdvancedRenamerSearchAndReplaceSection::CanApplyRenameOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 360 · function

```
bool FAdvancedRenamerSearchAndReplaceSection::CanApplyRenameOperation()
```

AST · строки 360–363

```
362 Возвращает !ReplaceText.IsEmpty() && SearchText.IsEmpty()
```

<a id="sym-206573"></a>

## FAdvancedRenamerSearchAndReplaceSection::ApplySearchAndReplaceOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 365 · function

```
void FAdvancedRenamerSearchAndReplaceSection::ApplySearchAndReplaceOperation(FString & OutOriginalName)
```

AST · строки 365–378

```
367 Если (SearchAndReplaceType == EAdvancedRenamerSearchAndReplaceType::PlainText)
369   Записывает в OutOriginalName значение OutOriginalName.Replace(*SearchText.ToString(), *ReplaceText.ToString(), SearchCaseType)
371 Иначе
373   Объявляет — const FRegexPattern RegexPattern = FRegexPattern(SearchText.ToString(), SearchCaseType == ESearchCase::IgnoreCase ? ERegexPatternFlags::CaseInsensitive : ERegexPatternFlags::None);
376   Записывает в OutOriginalName значение RegexReplace(OutOriginalName, RegexPattern, ReplaceText.ToString())
```

<a id="sym-206574"></a>

## FAdvancedRenamerSearchAndReplaceSection::ApplyRenameOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 380 · function

```
void FAdvancedRenamerSearchAndReplaceSection::ApplyRenameOperation(FString & OutOriginalName)
```

AST · строки 380–383

```
382 Записывает в OutOriginalName значение ReplaceText.ToString()
```

<a id="sym-206575"></a>

## FAdvancedRenamerSearchAndReplaceSection::ApplySearchAndReplaceOrRenameOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.cpp, строка 385 · function

```
void FAdvancedRenamerSearchAndReplaceSection::ApplySearchAndReplaceOrRenameOperation(FString & OutOriginalName)
```

AST · строки 385–395

```
387 Если (CanApplySearchAndReplaceOperation())
389   Вызывает ApplySearchAndReplaceOperation(OutOriginalName)
391 Иначе
391   Если (CanApplyRenameOperation())
393     Вызывает ApplyRenameOperation(OutOriginalName)
```

<a id="sym-206576"></a>

## FAdvancedRenamerSearchAndReplaceSection::FAdvancedRenamerSearchAndReplaceSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 30 · prototype

```
FAdvancedRenamerSearchAndReplaceSection::FAdvancedRenamerSearchAndReplaceSection()
```

[Разбор связанной реализации](symbols-0207.md#sym-206558)

<a id="sym-206577"></a>

## FAdvancedRenamerSearchAndReplaceSection::~FAdvancedRenamerSearchAndReplaceSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 32 · prototype

```
FAdvancedRenamerSearchAndReplaceSection::~FAdvancedRenamerSearchAndReplaceSection()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206578"></a>

## FAdvancedRenamerSearchAndReplaceSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 35 · prototype

```
void FAdvancedRenamerSearchAndReplaceSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

[Разбор связанной реализации](symbols-0207.md#sym-206559)

Комментарий исходника

```
Init the given section
```

<a id="sym-206579"></a>

## FAdvancedRenamerSearchAndReplaceSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 38 · prototype

```
TSharedRef<SWidget> FAdvancedRenamerSearchAndReplaceSection::GetWidget()
```

[Разбор связанной реализации](symbols-0207.md#sym-206560)

Комментарий исходника

```
Return the widget for this section
```

<a id="sym-206580"></a>

## FAdvancedRenamerSearchAndReplaceSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 41 · prototype

```
void FAdvancedRenamerSearchAndReplaceSection::ResetToDefault()
```

[Разбор связанной реализации](symbols-0207.md#sym-206562)

Комментарий исходника

```
Reset all values of the section to the default ones
```

<a id="sym-206581"></a>

## FAdvancedRenamerSearchAndReplaceSection::GetRegexDocumentationURL

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 45 · function

```
FString FAdvancedRenamerSearchAndReplaceSection::GetRegexDocumentationURL()
```

Возвращает результат TEXT с аргументами "https://unicode-org.github.io/icu/userguide/strings/regexp.html". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает TEXT("https://unicode-org.github.io/icu/userguide/strings/regexp.html")
```

<a id="sym-206582"></a>

## FAdvancedRenamerSearchAndReplaceSection::OnRegexHelp

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 48 · prototype

```
FReply FAdvancedRenamerSearchAndReplaceSection::OnRegexHelp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0207.md#sym-206563)

Комментарий исходника

```
Called when the Regex help icon is clicked
```

<a id="sym-206583"></a>

## FAdvancedRenamerSearchAndReplaceSection::IsSearchReplaceIgnoreCaseChecked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 51 · prototype

```
ECheckBoxState FAdvancedRenamerSearchAndReplaceSection::IsSearchReplaceIgnoreCaseChecked() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206564)

Комментарий исходника

```
If checked it will use the IgnoreCase, otherwise it is CaseSensitive
```

<a id="sym-206584"></a>

## FAdvancedRenamerSearchAndReplaceSection::OnSearchReplaceIgnoreCaseCheckBoxChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 54 · prototype

```
void FAdvancedRenamerSearchAndReplaceSection::OnSearchReplaceIgnoreCaseCheckBoxChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0207.md#sym-206565)

Комментарий исходника

```
Called when the ignore case checkbox state change
```

<a id="sym-206585"></a>

## FAdvancedRenamerSearchAndReplaceSection::OnSearchTextChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 57 · prototype

```
void FAdvancedRenamerSearchAndReplaceSection::OnSearchTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0207.md#sym-206566)

Комментарий исходника

```
Called when the search text change
```

<a id="sym-206586"></a>

## FAdvancedRenamerSearchAndReplaceSection::GetSearchText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 60 · prototype

```
FText FAdvancedRenamerSearchAndReplaceSection::GetSearchText() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206567)

Комментарий исходника

```
Get the search text
```

<a id="sym-206587"></a>

## FAdvancedRenamerSearchAndReplaceSection::OnReplaceTextChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 63 · prototype

```
void FAdvancedRenamerSearchAndReplaceSection::OnReplaceTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0207.md#sym-206568)

Комментарий исходника

```
Called when the replace text change
```

<a id="sym-206588"></a>

## FAdvancedRenamerSearchAndReplaceSection::GetReplaceText

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 66 · prototype

```
FText FAdvancedRenamerSearchAndReplaceSection::GetReplaceText() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206569)

Комментарий исходника

```
Get the replace text
```

<a id="sym-206589"></a>

## FAdvancedRenamerSearchAndReplaceSection::RegexReplace

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 69 · prototype

```
FString FAdvancedRenamerSearchAndReplaceSection::RegexReplace(const FString & InOriginalString,const FRegexPattern & InPattern,const FString & InReplaceString) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206570)

Комментарий исходника

```
Regex Replace logic
```

<a id="sym-206590"></a>

## FAdvancedRenamerSearchAndReplaceSection::CanApplySearchAndReplaceOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 72 · prototype

```
bool FAdvancedRenamerSearchAndReplaceSection::CanApplySearchAndReplaceOperation()
```

[Разбор связанной реализации](symbols-0207.md#sym-206571)

Комментарий исходника

```
Whether or not the SearchAndReplace operation can be executed
```

<a id="sym-206591"></a>

## FAdvancedRenamerSearchAndReplaceSection::CanApplyRenameOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 75 · prototype

```
bool FAdvancedRenamerSearchAndReplaceSection::CanApplyRenameOperation()
```

[Разбор связанной реализации](symbols-0207.md#sym-206572)

Комментарий исходника

```
Whether or not the Rename operation can be executed
```

<a id="sym-206592"></a>

## FAdvancedRenamerSearchAndReplaceSection::ApplySearchAndReplaceOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 78 · prototype

```
void FAdvancedRenamerSearchAndReplaceSection::ApplySearchAndReplaceOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206573)

Комментарий исходника

```
Execute logic for the SearchAndReplace
```

<a id="sym-206593"></a>

## FAdvancedRenamerSearchAndReplaceSection::ApplyRenameOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 81 · prototype

```
void FAdvancedRenamerSearchAndReplaceSection::ApplyRenameOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206574)

Комментарий исходника

```
Execute logic for the Rename
```

<a id="sym-206594"></a>

## FAdvancedRenamerSearchAndReplaceSection::ApplySearchAndReplaceOrRenameOperation

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSearchAndReplaceSection.h, строка 84 · prototype

```
void FAdvancedRenamerSearchAndReplaceSection::ApplySearchAndReplaceOrRenameOperation(FString & OutOriginalName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206575)

Комментарий исходника

```
Execute logic for this section
```

<a id="sym-206595"></a>

## FAdvancedRenamerSectionBase::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSectionBase.cpp, строка 7 · function

```
void FAdvancedRenamerSectionBase::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

AST · строки 7–11

```
9 Записывает в RenamerWeakPtr значение InRenamer
10 Вызывает ResetToDefault()
```

<a id="sym-206596"></a>

## FAdvancedRenamerSectionBase::GetSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSectionBase.cpp, строка 13 · function

```
FAdvancedRenamerExecuteSection FAdvancedRenamerSectionBase::GetSection() const
```

AST · строки 13–16

```
15 Возвращает Section
```

<a id="sym-206597"></a>

## FAdvancedRenamerSectionBase::MarkRenamerDirty

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSectionBase.cpp, строка 18 · function

```
void FAdvancedRenamerSectionBase::MarkRenamerDirty() const
```

AST · строки 18–24

```
20 Если (const TSharedPtr<IAdvancedRenamer>& Renamer = RenamerWeakPtr.Pin())
22   Вызывает Renamer->MarkDirty()
```

<a id="sym-206598"></a>

## FAdvancedRenamerSectionBase::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSectionBase.h, строка 14 · prototype

```
void FAdvancedRenamerSectionBase::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

[Разбор связанной реализации](symbols-0207.md#sym-206595)

Комментарий исходника

```
Init the given section
```

<a id="sym-206599"></a>

## FAdvancedRenamerSectionBase::GetSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSectionBase.h, строка 17 · prototype

```
FAdvancedRenamerExecuteSection FAdvancedRenamerSectionBase::GetSection() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206596)

Комментарий исходника

```
Return the section information
```

<a id="sym-206600"></a>

## FAdvancedRenamerSectionBase::MarkRenamerDirty

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/AdvancedRenamerSectionBase.h, строка 21 · prototype

```
void FAdvancedRenamerSectionBase::MarkRenamerDirty() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206597)

Комментарий исходника

```
Mark the Renamer dirty, this will make the Renamer re-execute the Rename logic
```

<a id="sym-206601"></a>

## IAdvancedRenamerSection::MakeInstance

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/IAdvancedRenamerSection.h, строка 29 · function

```
TSharedRef<InAdvancedRenamerSectionFactory> IAdvancedRenamerSection::MakeInstance(InArgsType &&...InArgs)
```

AST · строки 29–32

```
31 Возвращает MakeShared<InAdvancedRenamerSectionFactory>(Forward<InArgsType>(InArgs)...)
```

<a id="sym-206602"></a>

## IAdvancedRenamerSection::~IAdvancedRenamerSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/IAdvancedRenamerSection.h, строка 35 · prototype

```
IAdvancedRenamerSection::~IAdvancedRenamerSection()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206603"></a>

## IAdvancedRenamerSection::Init

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/IAdvancedRenamerSection.h, строка 38 · prototype

```
void IAdvancedRenamerSection::Init(TSharedRef<IAdvancedRenamer> InRenamer)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206604"></a>

## IAdvancedRenamerSection::ResetToDefault

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/IAdvancedRenamerSection.h, строка 41 · prototype

```
void IAdvancedRenamerSection::ResetToDefault()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206605"></a>

## IAdvancedRenamerSection::GetSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/IAdvancedRenamerSection.h, строка 44 · prototype

```
FAdvancedRenamerExecuteSection IAdvancedRenamerSection::GetSection() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206606"></a>

## IAdvancedRenamerSection::GetWidget

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/IAdvancedRenamerSection.h, строка 47 · prototype

```
TSharedRef<SWidget> IAdvancedRenamerSection::GetWidget()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206607"></a>

## IAdvancedRenamerSection::MarkRenamerDirty

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerSections/IAdvancedRenamerSection.h, строка 51 · prototype

```
void IAdvancedRenamerSection::MarkRenamerDirty() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206608"></a>

## FAdvancedRenamerStyle::Initialize

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerStyle.cpp, строка 15 · function

```
void FAdvancedRenamerStyle::Initialize()
```

AST · строки 15–22

```
17 Если (!StyleInstance.IsValid())
19   Вызывает InitStyle()
20   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-206609"></a>

## FAdvancedRenamerStyle::Shutdown

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerStyle.cpp, строка 24 · function

```
void FAdvancedRenamerStyle::Shutdown()
```

AST · строки 24–32

```
26 Если (StyleInstance.IsValid())
28   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
29   Вызывает ensure(StyleInstance.IsUnique())
30   Вызывает StyleInstance.Reset()
```

<a id="sym-206610"></a>

## FAdvancedRenamerStyle::GetStyleSetName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerStyle.cpp, строка 34 · function

```
FName FAdvancedRenamerStyle::GetStyleSetName()
```

AST · строки 34–38

```
36 Объявляет — static FName StyleSetName(TEXT("AdvancedRenamerStyle"));
37 Возвращает StyleSetName
```

<a id="sym-206611"></a>

## FAdvancedRenamerStyle::InitStyle

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerStyle.cpp, строка 40 · function

```
void FAdvancedRenamerStyle::InitStyle()
```

AST · строки 40–81

```
42 Если (StyleInstance.IsValid())
44   Завершает вызов без значения
47 Записывает в StyleInstance значение MakeShared<FSlateStyleSet>("AdvancedRenamer")
50 Вызывает StyleInstance->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
51 Вызывает StyleInstance->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
53 Объявляет — const FSplitterStyle SplitterStyle = FSplitterStyle() .SetHandleNormalBrush(FSlateNoResource()) .SetHandleHighlightBrush(FSlateNoResource());
57 Вызывает StyleInstance->Set("AdvancedRenamer.Style.Splitter", SplitterStyle)
59 Объявляет — FSlateBrush* BackgroundBorderBrush = new FSlateColorBrush(FLinearColor::FromSRGBColor(FColor(36, 36, 36)));
61 Вызывает StyleInstance->Set("AdvancedRenamer.Style.BackgroundBorder", BackgroundBorderBrush)
63 Объявляет — const FTableViewStyle ListViewStyle = FTableViewStyle() .SetBackgroundBrush(*FAdvancedRenamerStyle::Get().GetBrush("AdvancedRenamer.Style.BackgroundBorder"));
66 Вызывает StyleInstance->Set("AdvancedRenamer.Style.ListView", ListViewStyle)
68 Объявляет — FHeaderRowStyle HeaderRowStyle = FAppStyle::Get().GetWidgetStyle<FHeaderRowStyle>("TableView.Header");
69 Вызывает HeaderRowStyle.SetHorizontalSeparatorThickness(0)
70 Вызывает HeaderRowStyle.SetHorizontalSeparatorBrush(FSlateNoResource())
71 Вызывает HeaderRowStyle.SetBackgroundBrush(FSlateColorBrush(FLinearColor::FromSRGBColor(FColor(47, 47, 47))))
73 Вызывает StyleInstance->Set("AdvancedRenamer.Style.HeaderRow", HeaderRowStyle)
75 Вызывает StyleInstance->Set("AdvancedRenamer.Style.TitleFont", FCoreStyle::GetDefaultFontStyle("Regular", 12))
76 Вызывает StyleInstance->Set("AdvancedRenamer.Style.RegularFont", FCoreStyle::GetDefaultFontStyle("Regular", 10))
79 Вызывает StyleInstance->Set("AdvancedRenamer.BatchRenameObject", new IMAGE_BRUSH("Icons/Icon_Asset_Rename_16x", FVector2D(16.f, 16.f)))
80 Вызывает StyleInstance->Set("AdvancedRenamer.BatchRenameSharedClassActors", new IMAGE_BRUSH("Icons/Icon_Asset_Rename_16x", FVector2D(16.f, 16.f)))
```

<a id="sym-206612"></a>

## FAdvancedRenamerStyle::Get

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerStyle.cpp, строка 83 · function

```
const ISlateStyle & FAdvancedRenamerStyle::Get()
```

Границы Ctags · строки 83–91

```
85 Если (!StyleInstance.IsValid())
87   Вызывает Initialize()
90 Возвращает *StyleInstance
```

<a id="sym-206613"></a>

## FAdvancedRenamerStyle::Initialize

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerStyle.h, строка 15 · prototype

```
void FAdvancedRenamerStyle::Initialize()
```

[Разбор связанной реализации](symbols-0207.md#sym-206608)

<a id="sym-206614"></a>

## FAdvancedRenamerStyle::Shutdown

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerStyle.h, строка 17 · prototype

```
void FAdvancedRenamerStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0207.md#sym-206609)

<a id="sym-206615"></a>

## FAdvancedRenamerStyle::Get

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerStyle.h, строка 19 · prototype

```
const ISlateStyle & FAdvancedRenamerStyle::Get()
```

[Разбор связанной реализации](symbols-0207.md#sym-206612)

<a id="sym-206616"></a>

## FAdvancedRenamerStyle::GetStyleSetName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerStyle.h, строка 21 · prototype

```
FName FAdvancedRenamerStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0207.md#sym-206610)

<a id="sym-206617"></a>

## FAdvancedRenamerStyle::InitStyle

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/AdvancedRenamerStyle.h, строка 25 · prototype

```
void FAdvancedRenamerStyle::InitStyle()
```

[Разбор связанной реализации](symbols-0207.md#sym-206611)

<a id="sym-206618"></a>

## FAdvancedRenamerPreview::FAdvancedRenamerPreview

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 12 · function

```
FAdvancedRenamerPreview::FAdvancedRenamerPreview(int32 InHash,const FString InOriginalName)
```

AST · строки 12–18

```
13 Инициализирует — : Hash(InHash) , OriginalName(InOriginalName) , NewName(TEXT("")) , OriginalNameForSort(InOriginalName)
17 Пустое тело функции.
```

<a id="sym-206619"></a>

## FAdvancedRenamerPreview::GetNameForSort

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 21 · function

```
FName FAdvancedRenamerPreview::GetNameForSort() const
```

AST · строки 21–21

```
21 Возвращает OriginalNameForSort
```

<a id="sym-206620"></a>

## IAdvancedRenamer::~IAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 39 · prototype

```
IAdvancedRenamer::~IAdvancedRenamer()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206621"></a>

## IAdvancedRenamer::GetProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 41 · prototype

```
const TSharedRef<IAdvancedRenamerProvider> & IAdvancedRenamer::GetProvider() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206622"></a>

## IAdvancedRenamer::GetSortablePreviews

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 44 · prototype

```
TArray<TSharedPtr<FAdvancedRenamerPreview>> & IAdvancedRenamer::GetSortablePreviews()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206623"></a>

## IAdvancedRenamer::ResetSortablePreviews

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 47 · prototype

```
void IAdvancedRenamer::ResetSortablePreviews()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206624"></a>

## IAdvancedRenamer::AddSection

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 50 · prototype

```
void IAdvancedRenamer::AddSection(FAdvancedRenamerExecuteSection InSection)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206625"></a>

## IAdvancedRenamer::HasRenames

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 53 · prototype

```
bool IAdvancedRenamer::HasRenames() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206626"></a>

## IAdvancedRenamer::IsDirty

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 56 · prototype

```
bool IAdvancedRenamer::IsDirty() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206627"></a>

## IAdvancedRenamer::MarkDirty

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 57 · prototype

```
void IAdvancedRenamer::MarkDirty()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206628"></a>

## IAdvancedRenamer::MarkClean

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 58 · prototype

```
void IAdvancedRenamer::MarkClean()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206629"></a>

## IAdvancedRenamer::ApplyRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 61 · prototype

```
FString IAdvancedRenamer::ApplyRename(const FString & InName)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206630"></a>

## IAdvancedRenamer::UpdatePreviews

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 64 · prototype

```
bool IAdvancedRenamer::UpdatePreviews()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206631"></a>

## IAdvancedRenamer::Execute

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/IAdvancedRenamer.h, строка 67 · prototype

```
bool IAdvancedRenamer::Execute()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206632"></a>

## UE::AdvancedRenamer::Private::GetContentBrowserSelectedAssets

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.cpp, строка 25 · function

```
TArray<FAssetData> UE::AdvancedRenamer::Private::GetContentBrowserSelectedAssets(FOnContentBrowserGetSelection InGetSelectionDelegate)
```

AST · строки 25–35

```
27 Если (InGetSelectionDelegate.IsBound())
29   Объявляет — TArray<FAssetData> SelectedAssets;
30   Объявляет — TArray<FString> SelectedPaths;
31   Вызывает InGetSelectionDelegate.Execute(SelectedAssets, SelectedPaths)
32   Возвращает SelectedAssets
34 Возвращает TArray<FAssetData>()
```

<a id="sym-206633"></a>

## UE::AdvancedRenamer::Private::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.cpp, строка 37 · function

```
void UE::AdvancedRenamer::Private::OpenAdvancedRenamer(FOnContentBrowserGetSelection InGetSelectionDelegate)
```

AST · строки 37–51

```
39 Объявляет — const TArray<FAssetData> SelectedAssets = GetContentBrowserSelectedAssets(InGetSelectionDelegate);
40 Если (SelectedAssets.IsEmpty())
42   Завершает вызов без значения
45 Объявляет — const TSharedRef<FAdvancedRenamerAssetProvider> AssetProvider = MakeShared<FAdvancedRenamerAssetProvider>();
46 Вызывает AssetProvider->SetAssetList(SelectedAssets)
48 Объявляет — TSharedPtr<SWidget> HostWidget = nullptr;
50 Вызывает IAdvancedRenamerModule::Get().OpenAdvancedRenamer(StaticCastSharedRef<IAdvancedRenamerProvider>(AssetProvider), HostWidget)
```

<a id="sym-206634"></a>

## UE::AdvancedRenamer::Private::AddMenuEntry

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.cpp, строка 53 · function

```
void UE::AdvancedRenamer::Private::AddMenuEntry(FToolMenuSection & InMenuSection)
```

AST · строки 53–61

```
55 Объявляет — FToolMenuEntry& BatchRenameMenuEntry = InMenuSection.AddMenuEntry( FAdvancedRenamerCommands::Get().BatchRenameObject, LOCTEXT("BatchRename", "Batch Rename"), LOCTEXT("AdvancedRenameTooltip", "Opens the Batch Renamer Panel to rename all selected assets."));
60 Записывает в BatchRenameMenuEntry.InsertPosition значение FToolMenuInsert(TEXT("Rename"), EToolMenuInsertType::After)
```

<a id="sym-206635"></a>

## UE::AdvancedRenamer::Private::RegisterAssetMenu

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.cpp, строка 63 · function

```
void UE::AdvancedRenamer::Private::RegisterAssetMenu()
```

AST · строки 63–79

```
65 Если (UToolMenus* ToolMenus = UToolMenus::Get())
67   Объявляет — FToolMenuOwnerScoped OwnerScoped(TEXT("AdvancedRenamer"));
69   Вызывает UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu")->AddDynamicSection("BatchRenameDynamic", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->bCanBeModified) { FToolMenuSection& MenuSection = InMenu->FindOrAddSection(TEXT("CommonAssetActions")); AddMenuEntry(MenuSection); } }))
```

<a id="sym-206636"></a>

## UE::AdvancedRenamer::Private::RegisterAssetMenu::__anond2c4a9150102

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.cpp, строка 70 · function

```
UE::AdvancedRenamer::Private::RegisterAssetMenu::__anond2c4a9150102(UToolMenu* InMenu)
```

Лямбда AST · строки 70–77

```
69 Захват лямбды — []
71 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>();
72 Если (Context && Context->bCanBeModified)
74   Объявляет — FToolMenuSection& MenuSection = InMenu->FindOrAddSection(TEXT("CommonAssetActions"));
75   Вызывает AddMenuEntry(MenuSection)
```

<a id="sym-206637"></a>

## UE::AdvancedRenamer::Private::OnExtendContentBrowserCommands

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.cpp, строка 81 · function

```
void UE::AdvancedRenamer::Private::OnExtendContentBrowserCommands(TSharedRef<FUICommandList> OutCommandList,FOnContentBrowserGetSelection InGetSelectionDelegate)
```

AST · строки 81–90

```
83 Объявляет — using namespace UE::AdvancedRenamer::Private;
85 Вызывает OutCommandList->MapAction( FAdvancedRenamerCommands::Get().BatchRenameObject, FUIAction(FExecuteAction::CreateStatic(&OpenAdvancedRenamer, InGetSelectionDelegate)))
89 Вызывает FInputBindingManager::Get().RegisterCommandList(FAdvancedRenamerCommands::Get().GetContextName(), OutCommandList)
```

<a id="sym-206638"></a>

## UE::AdvancedRenamer::Private::ExtendContentBrowserCommands

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.cpp, строка 92 · function

```
void UE::AdvancedRenamer::Private::ExtendContentBrowserCommands()
```

AST · строки 92–101

```
94 Если (FModuleManager::Get().IsModuleLoaded(TEXT("ContentBrowser")))
96   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
97   Объявляет — TArray<FContentBrowserCommandExtender>& CBCommandExtenderDelegates = ContentBrowserModule.GetAllContentBrowserCommandExtenders();
98   Вызывает CBCommandExtenderDelegates.Add(FContentBrowserCommandExtender::CreateStatic(&OnExtendContentBrowserCommands))
99   Записывает в ContentBrowserDelegateHandle значение CBCommandExtenderDelegates.Last().GetHandle()
```

<a id="sym-206639"></a>

## FAdvancedRenamerContentBrowserIntegration::Initialize

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.cpp, строка 104 · function

```
void FAdvancedRenamerContentBrowserIntegration::Initialize()
```

AST · строки 104–113

```
106 Объявляет — using namespace UE::AdvancedRenamer::Private;
109 Вызывает ExtendContentBrowserCommands()
112 Вызывает RegisterAssetMenu()
```

<a id="sym-206640"></a>

## FAdvancedRenamerContentBrowserIntegration::Shutdown

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.cpp, строка 115 · function

```
void FAdvancedRenamerContentBrowserIntegration::Shutdown()
```

AST · строки 115–128

```
117 Объявляет — using namespace UE::AdvancedRenamer::Private;
119 Вызывает UToolMenus::UnregisterOwner(TEXT("AdvancedRenamer"))
121 Если (FModuleManager::Get().IsModuleLoaded(TEXT("ContentBrowser")))
123   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
125   Объявляет — TArray<FContentBrowserCommandExtender>& CBCommandExtenderDelegates = ContentBrowserModule.GetAllContentBrowserCommandExtenders();
126   Вызывает CBCommandExtenderDelegates.RemoveAll([](const FContentBrowserCommandExtender& Delegate) { return Delegate.GetHandle() == ContentBrowserDelegateHandle; })
```

<a id="sym-206641"></a>

## FAdvancedRenamerContentBrowserIntegration::Shutdown::__anond2c4a9150202

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.cpp, строка 126 · function

```
FAdvancedRenamerContentBrowserIntegration::Shutdown::__anond2c4a9150202(const FContentBrowserCommandExtender& Delegate)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Возвращает Delegate.GetHandle() == ContentBrowserDelegateHandle
```

<a id="sym-206642"></a>

## FAdvancedRenamerContentBrowserIntegration::Initialize

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.h, строка 8 · prototype

```
void FAdvancedRenamerContentBrowserIntegration::Initialize()
```

[Разбор связанной реализации](symbols-0207.md#sym-206639)

<a id="sym-206643"></a>

## FAdvancedRenamerContentBrowserIntegration::Shutdown

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerContentBrowserIntegration.h, строка 9 · prototype

```
void FAdvancedRenamerContentBrowserIntegration::Shutdown()
```

[Разбор связанной реализации](symbols-0207.md#sym-206640)

<a id="sym-206644"></a>

## UE::AdvancedRenamer::Private::GetSelectedActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.cpp, строка 22 · function

```
TArray<AActor * > UE::AdvancedRenamer::Private::GetSelectedActors(TSharedRef<ILevelEditor> InLevelEditor)
```

AST · строки 22–35

```
24 Объявляет — USelection* ActorSelection = InLevelEditor->GetEditorModeManager().GetSelectedActors();
26 Если (!ActorSelection)
28   Возвращает {}
31 Объявляет — TArray<AActor*> SelectedActors;
32 Объявляет — int32 Count = ActorSelection->GetSelectedObjects<AActor>(SelectedActors);
34 Возвращает SelectedActors
```

<a id="sym-206645"></a>

## UE::AdvancedRenamer::Private::CanOpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.cpp, строка 37 · function

```
bool UE::AdvancedRenamer::Private::CanOpenAdvancedRenamer(TWeakPtr<ILevelEditor> InLevelEditorWeak)
```

AST · строки 37–57

```
39 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = InLevelEditorWeak.Pin();
41 Если (!LevelEditor)
43   Возвращает false
46 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors(LevelEditor.ToSharedRef());
48 Перебор — for (AActor* SelectedActor : SelectedActors)
50   Если (IsValid(SelectedActor))
52     Возвращает true
56 Возвращает false
```

<a id="sym-206646"></a>

## UE::AdvancedRenamer::Private::RenameSelectedActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.cpp, строка 59 · function

```
void UE::AdvancedRenamer::Private::RenameSelectedActors(TWeakPtr<ILevelEditor> InLevelEditorWeak)
```

AST · строки 59–71

```
61 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = InLevelEditorWeak.Pin();
63 Если (!LevelEditor)
65   Завершает вызов без значения
68 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors(LevelEditor.ToSharedRef());
70 Вызывает IAdvancedRenamerModule::Get().OpenAdvancedRenamerForActors(SelectedActors, StaticCastSharedPtr<IToolkitHost>(LevelEditor))
```

<a id="sym-206647"></a>

## UE::AdvancedRenamer::Private::RenameSharedClassActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.cpp, строка 73 · function

```
void UE::AdvancedRenamer::Private::RenameSharedClassActors(TWeakPtr<ILevelEditor> InLevelEditorWeak)
```

AST · строки 73–88

```
75 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = InLevelEditorWeak.Pin();
77 Если (!LevelEditor)
79   Завершает вызов без значения
82 Объявляет — IAdvancedRenamerModule& AdvancedRenamerModule = IAdvancedRenamerModule::Get();
84 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors(LevelEditor.ToSharedRef());
85 Записывает в SelectedActors значение AdvancedRenamerModule.GetActorsSharingClassesInWorld(SelectedActors)
87 Вызывает AdvancedRenamerModule.OpenAdvancedRenamerForActors(SelectedActors, StaticCastSharedPtr<IToolkitHost>(LevelEditor))
```

<a id="sym-206648"></a>

## UE::AdvancedRenamer::Private::OnLevelEditorCreated

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.cpp, строка 90 · function

```
void UE::AdvancedRenamer::Private::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

AST · строки 90–111

```
92 Объявляет — const FAdvancedRenamerCommands& AdvRenCommands = FAdvancedRenamerCommands::Get();
94 Объявляет — const TSharedPtr<FUICommandList>& LevelEditorAction = InLevelEditor->GetLevelEditorActions();
95 Если (LevelEditorAction.IsValid())
97   Вызывает LevelEditorAction->MapAction( AdvRenCommands.BatchRenameObject, FExecuteAction::CreateStatic(&RenameSelectedActors, InLevelEditor.ToWeakPtr()), FCanExecuteAction::CreateStatic(&CanOpenAdvancedRenamer, InLevelEditor.ToWeakPtr()) )
103   Вызывает LevelEditorAction->MapAction( AdvRenCommands.BatchRenameSharedClassActors, FExecuteAction::CreateStatic(&RenameSharedClassActors, InLevelEditor.ToWeakPtr()), FCanExecuteAction::CreateStatic(&CanOpenAdvancedRenamer, InLevelEditor.ToWeakPtr()) )
110 Вызывает FInputBindingManager::Get().RegisterCommandList(AdvRenCommands.GetContextName(), LevelEditorAction.ToSharedRef())
```

<a id="sym-206649"></a>

## FAdvancedRenamerLevelEditorIntegration::Initialize

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.cpp, строка 119 · function

```
void FAdvancedRenamerLevelEditorIntegration::Initialize()
```

AST · строки 119–126

```
121 Объявляет — using namespace UE::AdvancedRenamer::Private;
123 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
124 Записывает в LevelEditorCreatedDelegateHandle значение LevelEditorModule.OnLevelEditorCreated().AddStatic(&OnLevelEditorCreated)
125 Вызывает InitializeMenu()
```

<a id="sym-206650"></a>

## FAdvancedRenamerLevelEditorIntegration::Shutdown

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.cpp, строка 128 · function

```
void FAdvancedRenamerLevelEditorIntegration::Shutdown()
```

AST · строки 128–138

```
130 Объявляет — using namespace UE::AdvancedRenamer::Private;
132 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::LoadModulePtr<FLevelEditorModule>("LevelEditor"))
134   Вызывает LevelEditorModule->OnLevelEditorCreated().Remove(LevelEditorCreatedDelegateHandle)
135   Вызывает LevelEditorCreatedDelegateHandle.Reset()
137 Вызывает ShutdownMenu()
```

<a id="sym-206651"></a>

## FAdvancedRenamerLevelEditorIntegration::InitializeMenu

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.cpp, строка 140 · function

```
void FAdvancedRenamerLevelEditorIntegration::InitializeMenu()
```

AST · строки 140–163

```
142 Объявляет — const FAdvancedRenamerCommands& AdvRenCommands = FAdvancedRenamerCommands::Get();
144 Объявляет — const TAttribute<FText> TextAttribute;
146 Перебор — for (const FName& Menu : Menus)
148   Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(Menu);
149   Объявляет — FToolMenuSection& Section = ToolMenu->FindOrAddSection(NAME_None);
151   Вызывает Section.AddMenuEntry( AdvRenCommands.BatchRenameObject, LOCTEXT("BatchRename", "Rename Selected Actors"), LOCTEXT("BatchRenameToolTip", "Opens the Batch Renamer Panel to rename all selected actors.") )
158   Вызывает Section.AddMenuEntry( AdvRenCommands.BatchRenameSharedClassActors, LOCTEXT("BatchRenameByClass", "Rename Actors of Selected Actor Classes") )
```

<a id="sym-206652"></a>

## FAdvancedRenamerLevelEditorIntegration::ShutdownMenu

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.cpp, строка 165 · function

```
void FAdvancedRenamerLevelEditorIntegration::ShutdownMenu()
```

AST · строки 165–175

```
167 Если (UToolMenus* ToolMenus = UToolMenus::Get())
169   Перебор — for (const FName& Menu : Menus)
171     Вызывает ToolMenus->RemoveEntry(Menu, NAME_None, TEXT("RenameSelectedActors"))
172     Вызывает ToolMenus->RemoveEntry(Menu, NAME_None, TEXT("RenameSharedClassActors"))
```

<a id="sym-206653"></a>

## FAdvancedRenamerLevelEditorIntegration::Initialize

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.h, строка 8 · prototype

```
void FAdvancedRenamerLevelEditorIntegration::Initialize()
```

[Разбор связанной реализации](symbols-0207.md#sym-206649)

<a id="sym-206654"></a>

## FAdvancedRenamerLevelEditorIntegration::Shutdown

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.h, строка 9 · prototype

```
void FAdvancedRenamerLevelEditorIntegration::Shutdown()
```

[Разбор связанной реализации](symbols-0207.md#sym-206650)

<a id="sym-206655"></a>

## FAdvancedRenamerLevelEditorIntegration::InitializeMenu

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.h, строка 12 · prototype

```
void FAdvancedRenamerLevelEditorIntegration::InitializeMenu()
```

[Разбор связанной реализации](symbols-0207.md#sym-206651)

<a id="sym-206656"></a>

## FAdvancedRenamerLevelEditorIntegration::ShutdownMenu

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Integrations/AdvancedRenamerLevelEditorIntegration.h, строка 13 · prototype

```
void FAdvancedRenamerLevelEditorIntegration::ShutdownMenu()
```

[Разбор связанной реализации](symbols-0207.md#sym-206652)

<a id="sym-206657"></a>

## FAdvancedRenamerActorProvider::FAdvancedRenamerActorProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 6 · function

```
FAdvancedRenamerActorProvider::FAdvancedRenamerActorProvider()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-206658"></a>

## FAdvancedRenamerActorProvider::~FAdvancedRenamerActorProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 10 · function

```
FAdvancedRenamerActorProvider::~FAdvancedRenamerActorProvider()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-206659"></a>

## FAdvancedRenamerActorProvider::SetActorList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 14 · function

```
void FAdvancedRenamerActorProvider::SetActorList(const TArray<TWeakObjectPtr<AActor>> & InActorList)
```

AST · строки 14–18

```
16 Вызывает ActorList.Empty()
17 Вызывает ActorList.Append(InActorList)
```

<a id="sym-206660"></a>

## FAdvancedRenamerActorProvider::AddActorList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 20 · function

```
void FAdvancedRenamerActorProvider::AddActorList(const TArray<TWeakObjectPtr<AActor>> & InActorList)
```

Передаёт управление ActorList.Append с аргументами InActorList. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает ActorList.Append(InActorList)
```

<a id="sym-206661"></a>

## FAdvancedRenamerActorProvider::AddActorData

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 25 · function

```
void FAdvancedRenamerActorProvider::AddActorData(AActor * InActor)
```

Передаёт управление ActorList.Add с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ActorList.Add(InActor)
```

<a id="sym-206662"></a>

## FAdvancedRenamerActorProvider::GetActor

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 30 · function

```
AActor * FAdvancedRenamerActorProvider::GetActor(int32 InIndex) const
```

AST · строки 30–38

```
32 Если (!ActorList.IsValidIndex(InIndex))
34   Возвращает nullptr
37 Возвращает ActorList[InIndex].Get()
```

<a id="sym-206663"></a>

## FAdvancedRenamerActorProvider::Num

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 40 · function

```
int32 FAdvancedRenamerActorProvider::Num() const
```

Возвращает результат ActorList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает ActorList.Num()
```

<a id="sym-206664"></a>

## FAdvancedRenamerActorProvider::IsValidIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 45 · function

```
bool FAdvancedRenamerActorProvider::IsValidIndex(int32 InIndex) const
```

AST · строки 45–50

```
47 Объявляет — AActor* Actor = GetActor(InIndex);
49 Возвращает IsValid(Actor)
```

<a id="sym-206665"></a>

## FAdvancedRenamerActorProvider::GetOriginalName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 52 · function

```
FString FAdvancedRenamerActorProvider::GetOriginalName(int32 InIndex) const
```

AST · строки 52–62

```
54 Объявляет — AActor* Actor = GetActor(InIndex);
56 Если (!IsValid(Actor))
58   Возвращает ""
61 Возвращает Actor->GetActorNameOrLabel()
```

<a id="sym-206666"></a>

## FAdvancedRenamerActorProvider::GetHash

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 64 · function

```
uint32 FAdvancedRenamerActorProvider::GetHash(int32 InIndex) const
```

AST · строки 64–74

```
66 Объявляет — AActor* Actor = GetActor(InIndex);
68 Если (!IsValid(Actor))
70   Возвращает 0
73 Возвращает GetTypeHash(Actor)
```

<a id="sym-206667"></a>

## FAdvancedRenamerActorProvider::RemoveIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 76 · function

```
bool FAdvancedRenamerActorProvider::RemoveIndex(int32 InIndex)
```

AST · строки 76–85

```
78 Если (!ActorList.IsValidIndex(InIndex))
80   Возвращает false
83 Вызывает ActorList.RemoveAt(InIndex)
84 Возвращает true
```

<a id="sym-206668"></a>

## FAdvancedRenamerActorProvider::CanRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 87 · function

```
bool FAdvancedRenamerActorProvider::CanRename(int32 InIndex) const
```

AST · строки 87–97

```
89 Объявляет — AActor* Actor = GetActor(InIndex);
91 Если (!IsValid(Actor))
93   Возвращает false
96 Возвращает true
```

<a id="sym-206669"></a>

## FAdvancedRenamerActorProvider::BeginRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 99 · function

```
bool FAdvancedRenamerActorProvider::BeginRename()
```

AST · строки 99–103

```
101 Вызывает ActorToNewNameList.Reserve(Num())
102 Возвращает true
```

<a id="sym-206670"></a>

## FAdvancedRenamerActorProvider::PrepareRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 105 · function

```
bool FAdvancedRenamerActorProvider::PrepareRename(int32 InIndex,const FString & InNewName)
```

AST · строки 105–116

```
107 Объявляет — AActor* Actor = GetActor(InIndex);
109 Если (!IsValid(Actor))
111   Возвращает false
114 Вызывает ActorToNewNameList.Add({ Actor , InNewName })
115 Возвращает true
```

<a id="sym-206671"></a>

## FAdvancedRenamerActorProvider::ExecuteRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 118 · function

```
bool FAdvancedRenamerActorProvider::ExecuteRename()
```

AST · строки 118–125

```
120 Перебор — for (const TTuple<AActor*, FString>& ActorToNewName : ActorToNewNameList)
122   Вызывает ActorToNewName.Key->SetActorLabel(ActorToNewName.Value, /* bMarkDirty */ true)
124 Возвращает true
```

<a id="sym-206672"></a>

## FAdvancedRenamerActorProvider::EndRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.cpp, строка 127 · function

```
bool FAdvancedRenamerActorProvider::EndRename()
```

AST · строки 127–131

```
129 Вызывает ActorToNewNameList.Empty()
130 Возвращает true
```

<a id="sym-206673"></a>

## FAdvancedRenamerActorProvider::FAdvancedRenamerActorProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 16 · prototype

```
FAdvancedRenamerActorProvider::FAdvancedRenamerActorProvider()
```

[Разбор связанной реализации](symbols-0207.md#sym-206657)

<a id="sym-206674"></a>

## FAdvancedRenamerActorProvider::SetActorList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 19 · prototype

```
void FAdvancedRenamerActorProvider::SetActorList(const TArray<TWeakObjectPtr<AActor>> & InActorList)
```

[Разбор связанной реализации](symbols-0207.md#sym-206659)

<a id="sym-206675"></a>

## FAdvancedRenamerActorProvider::AddActorList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 20 · prototype

```
void FAdvancedRenamerActorProvider::AddActorList(const TArray<TWeakObjectPtr<AActor>> & InActorList)
```

[Разбор связанной реализации](symbols-0207.md#sym-206660)

<a id="sym-206676"></a>

## FAdvancedRenamerActorProvider::AddActorData

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 21 · prototype

```
void FAdvancedRenamerActorProvider::AddActorData(AActor * InActor)
```

[Разбор связанной реализации](symbols-0207.md#sym-206661)

<a id="sym-206677"></a>

## FAdvancedRenamerActorProvider::GetActor

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 22 · prototype

```
AActor * FAdvancedRenamerActorProvider::GetActor(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206662)

<a id="sym-206678"></a>

## FAdvancedRenamerActorProvider::Num

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 26 · prototype

```
int32 FAdvancedRenamerActorProvider::Num() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206663)

Комментарий исходника

```
~ Begin IAdvancedRenamerProvider
```

<a id="sym-206679"></a>

## FAdvancedRenamerActorProvider::IsValidIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 27 · prototype

```
bool FAdvancedRenamerActorProvider::IsValidIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206664)

<a id="sym-206680"></a>

## FAdvancedRenamerActorProvider::GetHash

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 28 · prototype

```
uint32 FAdvancedRenamerActorProvider::GetHash(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206666)

<a id="sym-206681"></a>

## FAdvancedRenamerActorProvider::GetOriginalName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 29 · prototype

```
FString FAdvancedRenamerActorProvider::GetOriginalName(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206665)

<a id="sym-206682"></a>

## FAdvancedRenamerActorProvider::RemoveIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 30 · prototype

```
bool FAdvancedRenamerActorProvider::RemoveIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206667)

<a id="sym-206683"></a>

## FAdvancedRenamerActorProvider::CanRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 31 · prototype

```
bool FAdvancedRenamerActorProvider::CanRename(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206668)

<a id="sym-206684"></a>

## FAdvancedRenamerActorProvider::BeginRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 33 · prototype

```
bool FAdvancedRenamerActorProvider::BeginRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206669)

<a id="sym-206685"></a>

## FAdvancedRenamerActorProvider::PrepareRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 34 · prototype

```
bool FAdvancedRenamerActorProvider::PrepareRename(int32 InIndex,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206670)

<a id="sym-206686"></a>

## FAdvancedRenamerActorProvider::ExecuteRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 35 · prototype

```
bool FAdvancedRenamerActorProvider::ExecuteRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206671)

<a id="sym-206687"></a>

## FAdvancedRenamerActorProvider::EndRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerActorProvider.h, строка 36 · prototype

```
bool FAdvancedRenamerActorProvider::EndRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206672)

<a id="sym-206688"></a>

## FAdvancedRenamerAssetProvider::FAdvancedRenamerAssetProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 9 · function

```
FAdvancedRenamerAssetProvider::FAdvancedRenamerAssetProvider()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-206689"></a>

## FAdvancedRenamerAssetProvider::~FAdvancedRenamerAssetProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 13 · function

```
FAdvancedRenamerAssetProvider::~FAdvancedRenamerAssetProvider()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-206690"></a>

## FAdvancedRenamerAssetProvider::SetAssetList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 17 · function

```
void FAdvancedRenamerAssetProvider::SetAssetList(const TArray<FAssetData> & InAssetList)
```

AST · строки 17–21

```
19 Вызывает AssetList.Empty()
20 Вызывает AssetList.Append(InAssetList)
```

<a id="sym-206691"></a>

## FAdvancedRenamerAssetProvider::AddAssetList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 23 · function

```
void FAdvancedRenamerAssetProvider::AddAssetList(const TArray<FAssetData> & InAssetList)
```

Передаёт управление AssetList.Append с аргументами InAssetList. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает AssetList.Append(InAssetList)
```

<a id="sym-206692"></a>

## FAdvancedRenamerAssetProvider::AddAssetData

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 28 · function

```
void FAdvancedRenamerAssetProvider::AddAssetData(const FAssetData & InAsset)
```

Передаёт управление AssetList.Add с аргументами InAsset. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает AssetList.Add(InAsset)
```

<a id="sym-206693"></a>

## FAdvancedRenamerAssetProvider::GetAsset

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 33 · function

```
UObject * FAdvancedRenamerAssetProvider::GetAsset(int32 InIndex) const
```

AST · строки 33–41

```
35 Если (!AssetList.IsValidIndex(InIndex))
37   Возвращает nullptr
40 Возвращает AssetList[InIndex].GetAsset()
```

<a id="sym-206694"></a>

## FAdvancedRenamerAssetProvider::Num

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 43 · function

```
int32 FAdvancedRenamerAssetProvider::Num() const
```

Возвращает результат AssetList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает AssetList.Num()
```

<a id="sym-206695"></a>

## FAdvancedRenamerAssetProvider::IsValidIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 48 · function

```
bool FAdvancedRenamerAssetProvider::IsValidIndex(int32 InIndex) const
```

AST · строки 48–53

```
50 Объявляет — UObject* Asset = GetAsset(InIndex);
52 Возвращает IsValid(Asset) && Asset->IsAsset()
```

<a id="sym-206696"></a>

## FAdvancedRenamerAssetProvider::GetOriginalName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 55 · function

```
FString FAdvancedRenamerAssetProvider::GetOriginalName(int32 InIndex) const
```

AST · строки 55–65

```
57 Объявляет — UObject* Asset = GetAsset(InIndex);
59 Если (!IsValid(Asset))
61   Возвращает ""
64 Возвращает Asset->GetName()
```

<a id="sym-206697"></a>

## FAdvancedRenamerAssetProvider::GetHash

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 67 · function

```
uint32 FAdvancedRenamerAssetProvider::GetHash(int32 InIndex) const
```

AST · строки 67–77

```
69 Объявляет — UObject* Asset = GetAsset(InIndex);
71 Если (!IsValid(Asset))
73   Возвращает 0
76 Возвращает GetTypeHash(Asset)
```

<a id="sym-206698"></a>

## FAdvancedRenamerAssetProvider::RemoveIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 79 · function

```
bool FAdvancedRenamerAssetProvider::RemoveIndex(int32 InIndex)
```

AST · строки 79–88

```
81 Если (!AssetList.IsValidIndex(InIndex))
83   Возвращает false
86 Вызывает AssetList.RemoveAt(InIndex)
87 Возвращает true
```

<a id="sym-206699"></a>

## FAdvancedRenamerAssetProvider::CanRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 90 · function

```
bool FAdvancedRenamerAssetProvider::CanRename(int32 InIndex) const
```

AST · строки 90–100

```
92 Объявляет — UObject* Asset = GetAsset(InIndex);
94 Если (!IsValid(Asset))
96   Возвращает false
99 Возвращает true
```

<a id="sym-206700"></a>

## FAdvancedRenamerAssetProvider::BeginRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 102 · function

```
bool FAdvancedRenamerAssetProvider::BeginRename()
```

AST · строки 102–106

```
104 Вызывает AssetRenameDataList.Reserve(Num())
105 Возвращает true
```

<a id="sym-206701"></a>

## FAdvancedRenamerAssetProvider::PrepareRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 108 · function

```
bool FAdvancedRenamerAssetProvider::PrepareRename(int32 InIndex,const FString & InNewName)
```

AST · строки 108–125

```
110 Объявляет — UObject* Asset = GetAsset(InIndex);
112 Если (!IsValid(Asset))
114   Возвращает false
117 Объявляет — FString PackagePath = Asset->GetPathName();
118 Записывает в PackagePath значение FPaths::GetPath(PackagePath)
120 Объявляет — constexpr bool bOnlyFixSoftReferences = false;
121 Объявляет — constexpr bool bAlsoRenameLocalizedVariants = true;
122 Вызывает AssetRenameDataList.Add(FAssetRenameData(Asset, PackagePath, InNewName, bOnlyFixSoftReferences, bAlsoRenameLocalizedVariants))
124 Возвращает true
```

<a id="sym-206702"></a>

## FAdvancedRenamerAssetProvider::ExecuteRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 127 · function

```
bool FAdvancedRenamerAssetProvider::ExecuteRename()
```

AST · строки 127–133

```
129 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
131 Объявляет — constexpr bool bAutoCheckout = false;
132 Возвращает AssetTools.RenameAssetsWithDialog(AssetRenameDataList, bAutoCheckout) != EAssetRenameResult::Failure
```

<a id="sym-206703"></a>

## FAdvancedRenamerAssetProvider::EndRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.cpp, строка 135 · function

```
bool FAdvancedRenamerAssetProvider::EndRename()
```

AST · строки 135–139

```
137 Вызывает AssetRenameDataList.Empty()
138 Возвращает true
```

<a id="sym-206704"></a>

## FAdvancedRenamerAssetProvider::FAdvancedRenamerAssetProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 15 · prototype

```
FAdvancedRenamerAssetProvider::FAdvancedRenamerAssetProvider()
```

[Разбор связанной реализации](symbols-0207.md#sym-206688)

<a id="sym-206705"></a>

## FAdvancedRenamerAssetProvider::SetAssetList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 18 · prototype

```
void FAdvancedRenamerAssetProvider::SetAssetList(const TArray<FAssetData> & InAssetList)
```

[Разбор связанной реализации](symbols-0207.md#sym-206690)

<a id="sym-206706"></a>

## FAdvancedRenamerAssetProvider::AddAssetList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 19 · prototype

```
void FAdvancedRenamerAssetProvider::AddAssetList(const TArray<FAssetData> & InAssetList)
```

[Разбор связанной реализации](symbols-0207.md#sym-206691)

<a id="sym-206707"></a>

## FAdvancedRenamerAssetProvider::AddAssetData

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 20 · prototype

```
void FAdvancedRenamerAssetProvider::AddAssetData(const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-0207.md#sym-206692)

<a id="sym-206708"></a>

## FAdvancedRenamerAssetProvider::GetAsset

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 21 · prototype

```
UObject * FAdvancedRenamerAssetProvider::GetAsset(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206693)

<a id="sym-206709"></a>

## FAdvancedRenamerAssetProvider::Num

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 25 · prototype

```
int32 FAdvancedRenamerAssetProvider::Num() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206694)

Комментарий исходника

```
~ Begin IAdvancedRenamerProvider
```

<a id="sym-206710"></a>

## FAdvancedRenamerAssetProvider::IsValidIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 26 · prototype

```
bool FAdvancedRenamerAssetProvider::IsValidIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206695)

<a id="sym-206711"></a>

## FAdvancedRenamerAssetProvider::GetHash

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 27 · prototype

```
uint32 FAdvancedRenamerAssetProvider::GetHash(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206697)

<a id="sym-206712"></a>

## FAdvancedRenamerAssetProvider::GetOriginalName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 28 · prototype

```
FString FAdvancedRenamerAssetProvider::GetOriginalName(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206696)

<a id="sym-206713"></a>

## FAdvancedRenamerAssetProvider::RemoveIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 29 · prototype

```
bool FAdvancedRenamerAssetProvider::RemoveIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206698)

<a id="sym-206714"></a>

## FAdvancedRenamerAssetProvider::CanRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 30 · prototype

```
bool FAdvancedRenamerAssetProvider::CanRename(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206699)

<a id="sym-206715"></a>

## FAdvancedRenamerAssetProvider::BeginRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 32 · prototype

```
bool FAdvancedRenamerAssetProvider::BeginRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206700)

<a id="sym-206716"></a>

## FAdvancedRenamerAssetProvider::PrepareRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 33 · prototype

```
bool FAdvancedRenamerAssetProvider::PrepareRename(int32 InIndex,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206701)

<a id="sym-206717"></a>

## FAdvancedRenamerAssetProvider::ExecuteRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 34 · prototype

```
bool FAdvancedRenamerAssetProvider::ExecuteRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206702)

<a id="sym-206718"></a>

## FAdvancedRenamerAssetProvider::EndRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerAssetProvider.h, строка 35 · prototype

```
bool FAdvancedRenamerAssetProvider::EndRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206703)

<a id="sym-206719"></a>

## FAdvancedRenamerObjectProvider::FAdvancedRenamerObjectProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 6 · function

```
FAdvancedRenamerObjectProvider::FAdvancedRenamerObjectProvider()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-206720"></a>

## FAdvancedRenamerObjectProvider::~FAdvancedRenamerObjectProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 10 · function

```
FAdvancedRenamerObjectProvider::~FAdvancedRenamerObjectProvider()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-206721"></a>

## FAdvancedRenamerObjectProvider::SetObjectList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 14 · function

```
void FAdvancedRenamerObjectProvider::SetObjectList(const TArray<TWeakObjectPtr<UObject>> & InObjectList)
```

AST · строки 14–18

```
16 Вызывает ObjectList.Empty()
17 Вызывает ObjectList.Append(InObjectList)
```

<a id="sym-206722"></a>

## FAdvancedRenamerObjectProvider::AddObjectList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 20 · function

```
void FAdvancedRenamerObjectProvider::AddObjectList(const TArray<TWeakObjectPtr<UObject>> & InObjectList)
```

Передаёт управление ObjectList.Append с аргументами InObjectList. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает ObjectList.Append(InObjectList)
```

<a id="sym-206723"></a>

## FAdvancedRenamerObjectProvider::AddObjectData

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 25 · function

```
void FAdvancedRenamerObjectProvider::AddObjectData(UObject * InObject)
```

Передаёт управление ObjectList.Add с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ObjectList.Add(InObject)
```

<a id="sym-206724"></a>

## FAdvancedRenamerObjectProvider::GetObject

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 30 · function

```
UObject * FAdvancedRenamerObjectProvider::GetObject(int32 InIndex) const
```

AST · строки 30–38

```
32 Если (!ObjectList.IsValidIndex(InIndex))
34   Возвращает nullptr
37 Возвращает ObjectList[InIndex].Get()
```

<a id="sym-206725"></a>

## FAdvancedRenamerObjectProvider::Num

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 40 · function

```
int32 FAdvancedRenamerObjectProvider::Num() const
```

Возвращает результат ObjectList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает ObjectList.Num()
```

<a id="sym-206726"></a>

## FAdvancedRenamerObjectProvider::IsValidIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 45 · function

```
bool FAdvancedRenamerObjectProvider::IsValidIndex(int32 InIndex) const
```

AST · строки 45–50

```
47 Объявляет — UObject* Object = GetObject(InIndex);
49 Возвращает IsValid(Object)
```

<a id="sym-206727"></a>

## FAdvancedRenamerObjectProvider::GetOriginalName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 52 · function

```
FString FAdvancedRenamerObjectProvider::GetOriginalName(int32 InIndex) const
```

AST · строки 52–62

```
54 Объявляет — UObject* Object = GetObject(InIndex);
56 Если (!IsValid(Object))
58   Возвращает ""
61 Возвращает Object->GetName()
```

<a id="sym-206728"></a>

## FAdvancedRenamerObjectProvider::GetHash

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 64 · function

```
uint32 FAdvancedRenamerObjectProvider::GetHash(int32 InIndex) const
```

AST · строки 64–74

```
66 Объявляет — UObject* Object = GetObject(InIndex);
68 Если (!IsValid(Object))
70   Возвращает 0
73 Возвращает GetTypeHash(Object)
```

<a id="sym-206729"></a>

## FAdvancedRenamerObjectProvider::RemoveIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 76 · function

```
bool FAdvancedRenamerObjectProvider::RemoveIndex(int32 InIndex)
```

AST · строки 76–85

```
78 Если (!ObjectList.IsValidIndex(InIndex))
80   Возвращает false
83 Вызывает ObjectList.RemoveAt(InIndex)
84 Возвращает true
```

<a id="sym-206730"></a>

## FAdvancedRenamerObjectProvider::CanRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 87 · function

```
bool FAdvancedRenamerObjectProvider::CanRename(int32 InIndex) const
```

AST · строки 87–97

```
89 Объявляет — UObject* Object = GetObject(InIndex);
91 Если (!IsValid(Object))
93   Возвращает false
96 Возвращает true
```

<a id="sym-206731"></a>

## FAdvancedRenamerObjectProvider::BeginRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 99 · function

```
bool FAdvancedRenamerObjectProvider::BeginRename()
```

AST · строки 99–103

```
101 Вызывает ObjectToNewNameList.Reserve(Num())
102 Возвращает true
```

<a id="sym-206732"></a>

## FAdvancedRenamerObjectProvider::PrepareRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 105 · function

```
bool FAdvancedRenamerObjectProvider::PrepareRename(int32 InIndex,const FString & InNewName)
```

AST · строки 105–117

```
107 Объявляет — UObject* Object = GetObject(InIndex);
109 Если (!IsValid(Object))
111   Возвращает false
114 Вызывает ObjectToNewNameList.Add({ Object, InNewName })
116 Возвращает true
```

<a id="sym-206733"></a>

## FAdvancedRenamerObjectProvider::ExecuteRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 119 · function

```
bool FAdvancedRenamerObjectProvider::ExecuteRename()
```

AST · строки 119–135

```
121 Объявляет — bool bAllSuccess = true;
122 Перебор — for (const TTuple<UObject*, FString>& ObjectToNewName : ObjectToNewNameList)
125   Если (ObjectToNewName.Key->Rename(*ObjectToNewName.Value, nullptr, REN_Test))
127     Обновляет bAllSuccess операцией &= с ObjectToNewName.Key->Rename(*ObjectToNewName.Value)
129   Иначе
131     Записывает в bAllSuccess значение false
134 Возвращает bAllSuccess
```

<a id="sym-206734"></a>

## FAdvancedRenamerObjectProvider::EndRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.cpp, строка 137 · function

```
bool FAdvancedRenamerObjectProvider::EndRename()
```

AST · строки 137–141

```
139 Вызывает ObjectToNewNameList.Empty()
140 Возвращает true
```

<a id="sym-206735"></a>

## FAdvancedRenamerObjectProvider::FAdvancedRenamerObjectProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 16 · prototype

```
FAdvancedRenamerObjectProvider::FAdvancedRenamerObjectProvider()
```

[Разбор связанной реализации](symbols-0207.md#sym-206719)

<a id="sym-206736"></a>

## FAdvancedRenamerObjectProvider::SetObjectList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 19 · prototype

```
void FAdvancedRenamerObjectProvider::SetObjectList(const TArray<TWeakObjectPtr<UObject>> & InObjectList)
```

[Разбор связанной реализации](symbols-0207.md#sym-206721)

<a id="sym-206737"></a>

## FAdvancedRenamerObjectProvider::AddObjectList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 20 · prototype

```
void FAdvancedRenamerObjectProvider::AddObjectList(const TArray<TWeakObjectPtr<UObject>> & InObjectList)
```

[Разбор связанной реализации](symbols-0207.md#sym-206722)

<a id="sym-206738"></a>

## FAdvancedRenamerObjectProvider::AddObjectData

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 21 · prototype

```
void FAdvancedRenamerObjectProvider::AddObjectData(UObject * InObject)
```

[Разбор связанной реализации](symbols-0207.md#sym-206723)

<a id="sym-206739"></a>

## FAdvancedRenamerObjectProvider::GetObject

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 22 · prototype

```
UObject * FAdvancedRenamerObjectProvider::GetObject(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206724)

<a id="sym-206740"></a>

## FAdvancedRenamerObjectProvider::Num

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 26 · prototype

```
int32 FAdvancedRenamerObjectProvider::Num() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206725)

Комментарий исходника

```
~ Begin IAdvancedRenamerProvider
```

<a id="sym-206741"></a>

## FAdvancedRenamerObjectProvider::IsValidIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 27 · prototype

```
bool FAdvancedRenamerObjectProvider::IsValidIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206726)

<a id="sym-206742"></a>

## FAdvancedRenamerObjectProvider::GetHash

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 28 · prototype

```
uint32 FAdvancedRenamerObjectProvider::GetHash(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206728)

<a id="sym-206743"></a>

## FAdvancedRenamerObjectProvider::GetOriginalName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 29 · prototype

```
FString FAdvancedRenamerObjectProvider::GetOriginalName(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206727)

<a id="sym-206744"></a>

## FAdvancedRenamerObjectProvider::RemoveIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 30 · prototype

```
bool FAdvancedRenamerObjectProvider::RemoveIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206729)

<a id="sym-206745"></a>

## FAdvancedRenamerObjectProvider::CanRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 31 · prototype

```
bool FAdvancedRenamerObjectProvider::CanRename(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206730)

<a id="sym-206746"></a>

## FAdvancedRenamerObjectProvider::BeginRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 33 · prototype

```
bool FAdvancedRenamerObjectProvider::BeginRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206731)

<a id="sym-206747"></a>

## FAdvancedRenamerObjectProvider::PrepareRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 34 · prototype

```
bool FAdvancedRenamerObjectProvider::PrepareRename(int32 InIndex,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0207.md#sym-206732)

<a id="sym-206748"></a>

## FAdvancedRenamerObjectProvider::ExecuteRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 35 · prototype

```
bool FAdvancedRenamerObjectProvider::ExecuteRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206733)

<a id="sym-206749"></a>

## FAdvancedRenamerObjectProvider::EndRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Providers/AdvancedRenamerObjectProvider.h, строка 36 · prototype

```
bool FAdvancedRenamerObjectProvider::EndRename()
```

[Разбор связанной реализации](symbols-0207.md#sym-206734)

<a id="sym-206750"></a>

## SAdvancedRenamerPreviewListRow::SLATE_BEGIN_ARGS

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 32 · function

```
SAdvancedRenamerPreviewListRow::SLATE_BEGIN_ARGS(SAdvancedRenamerPreviewListRow)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-206751"></a>

## SAdvancedRenamerPreviewListRow::SLATE_END_ARGS

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 33 · function

```
SAdvancedRenamerPreviewListRow::SLATE_END_ARGS()
```

Границы Ctags · строки 33–43

```
38 Записывает в PanelWeak значение InRenamePanel
39 Записывает в ItemWeak значение InRowItem
41 Вызывает SMultiColumnTableRow<TSharedPtr<FAdvancedRenamerPreview>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
42 Вызывает SetBorderImage(FAdvancedRenamerStyle::Get().GetBrush("AdvancedRenamer.Style.BackgroundBorder"))
```

<a id="sym-206752"></a>

## SAdvancedRenamerPreviewListRow::GenerateWidgetForColumn

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 45 · function

```
TSharedRef<SWidget> SAdvancedRenamerPreviewListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 45–86

```
47 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
49 Если (InColumnName != OriginalNameColumnName && InColumnName != NewNameColumnName)
52   Возвращает SNullWidget::NullWidget
55 Объявляет — TSharedPtr<SAdvancedRenamerPanel> Panel = PanelWeak.Pin();
57 Если (!Panel.IsValid())
59   Возвращает SNullWidget::NullWidget
62 Объявляет — TSharedPtr<FAdvancedRenamerPreview> Item = ItemWeak.Pin();
64 Если (!Item.IsValid())
66   Возвращает SNullWidget::NullWidget
69 Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock) .Font(FAdvancedRenamerStyle::Get().GetFontStyle("AdvancedRenamer.Style.RegularFont"));
72 Объявляет — TSharedRef<SBox> TextBlockBox = SNew(SBox) .Padding(FMargin(8.f, 6.f, 0.f, 6.f));
75 Если (InColumnName == OriginalNameColumnName)
77   Вызывает TextBlock->SetText(FText::FromString(Item->OriginalName))
79 Иначе
79   Если (InColumnName == NewNameColumnName)
81     Вызывает TextBlock->SetText(FText::FromString(Item->NewName))
84 Вызывает TextBlockBox->SetContent(TextBlock)
85 Возвращает TextBlockBox
```

<a id="sym-206753"></a>

## SAdvancedRenamerPanel::Construct

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 93 · function

```
void SAdvancedRenamerPanel::Construct(const FArguments & InArgs,const TSharedRef<IAdvancedRenamer> & InRenamer)
```

AST · строки 93–184

```
95 Записывает в Renamer значение InRenamer
97 Записывает в SortMode значение EColumnSortMode::None
98 Записывает в PreviewList значение InRenamer->GetSortablePreviews()
100 Записывает в CommandList значение MakeShared<FUICommandList>()
101 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SAdvancedRenamerPanel::RemoveSelectedObjects), FCanExecuteAction() )
107 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
109 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SBox) [ SNew(SSplitter) .PhysicalSplitterHandleSize(2.f) .Style(&FAdvancedRenamerStyle::Get().GetWidgetStyle<FSplitterStyle>("AdvancedRenamer.Style.Splitter")) + SSplitter::Slot() .Value(0.505f) .MinSize(365.f) [ SAssignNew(LeftSideVerticalBox, SVerticalBox) ] + SSplitter::Slot() .Value(0.495f) [ SAssignNew(RightSideBox, SBox) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAdvancedRenamerStyle::Get().GetBrush("AdvancedRenamer.Style.BackgroundBorder")) [ SAssignNew(ApplyResetCancelBox, SBox) ] ] ]
152 Объявляет — TArray<TSharedPtr<IAdvancedRenamerSection>> RegisteredSections = IAdvancedRenamerModule::Get().GetRegisteredSections();
153 Цикл — for (int32 Index = 0; Index < RegisteredSections.Num(); Index++)
155   Вызывает RegisteredSections[Index]->Init(InRenamer)
156   Объявляет — FMargin Padding = FMargin(0.f, 1.f);
158   Если (Index == 0)
160     Записывает в Padding значение FMargin(0.f, 0.f, 0.f, 1.f)
162   Иначе
162     Если (Index == RegisteredSections.Num() - 1)
164       Записывает в Padding значение FMargin(0.f, 1.f, 0.f, 0.f)
167   Операция — LeftSideVerticalBox->AddSlot() .Padding(Padding) .AutoHeight() [ RegisteredSections[Index]->GetWidget() ]
175 Вызывает CreateRightPanel()
176 Вызывает CreateApplyResetCancelPanel()
178 Вызывает Renamer->MarkDirty()
180 Если (FEngineAnalytics::IsAvailable())
182   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.AdvancedRenamer.Opened"))
```

<a id="sym-206754"></a>

## SAdvancedRenamerPanel::CreateApplyResetCancelPanel

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 186 · function

```
void SAdvancedRenamerPanel::CreateApplyResetCancelPanel()
```

AST · строки 186–220

```
188 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
190 Вызывает ApplyResetCancelBox->SetContent(SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .Padding(ApplyButtonPadding) .HAlign(HAlign_Right) .AutoWidth() [ CreateApplyButton() ] + SHorizontalBox::Slot() .Padding(ResetButtonPadding) .HAlign(HAlign_Right) .AutoWidth() [ CreateResetButton() ] + SHorizontalBox::Slot() .Padding(CancelButtonPadding) .HAlign(HAlign_Right) .AutoWidth() [ CreateCancelButton() ])
```

<a id="sym-206755"></a>

## SAdvancedRenamerPanel::CreateApplyButton

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 222 · function

```
TSharedRef<SWidget> SAdvancedRenamerPanel::CreateApplyButton()
```

AST · строки 222–244

```
224 Возвращает SNew(SBox) .HeightOverride(25) .WidthOverride(75) [ SNew(SButton) .IsEnabled(this, &SAdvancedRenamerPanel::IsApplyButtonEnabled) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .ContentPadding(FMargin(-2.f, -1.f)) .OnClicked(this, &SAdvancedRenamerPanel::OnApplyButtonClicked) .Content() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("AR_Apply", "Apply")) ] ] ]
```

<a id="sym-206756"></a>

## SAdvancedRenamerPanel::CreateResetButton

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 246 · function

```
TSharedRef<SWidget> SAdvancedRenamerPanel::CreateResetButton()
```

AST · строки 246–266

```
248 Возвращает SNew(SBox) .HeightOverride(25) .WidthOverride(75) [ SNew(SButton) .ContentPadding(FMargin(-2.f, -1.f)) .OnClicked(this, &SAdvancedRenamerPanel::OnResetButtonClicked) .Content() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("AR_Reset", "Reset")) ] ] ]
```

<a id="sym-206757"></a>

## SAdvancedRenamerPanel::CreateCancelButton

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 268 · function

```
TSharedRef<SWidget> SAdvancedRenamerPanel::CreateCancelButton()
```

AST · строки 268–288

```
270 Возвращает SNew(SBox) .HeightOverride(25) .WidthOverride(75) [ SNew(SButton) .ContentPadding(FMargin(-2.f, -1.f)) .OnClicked(this, &SAdvancedRenamerPanel::OnCancelButtonClicked) .Content() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("AR_Cancel", "Cancel")) ] ] ]
```

<a id="sym-206758"></a>

## SAdvancedRenamerPanel::CreateRightPanel

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 290 · function

```
void SAdvancedRenamerPanel::CreateRightPanel()
```

AST · строки 290–299

```
292 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
294 Вызывает RightSideBox->SetContent(SNew(SVerticalBox) + SVerticalBox::Slot() [ CreateRenamePreview() ])
```

<a id="sym-206759"></a>

## SAdvancedRenamerPanel::CreateRenamePreview

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 301 · function

```
TSharedRef<SWidget> SAdvancedRenamerPanel::CreateRenamePreview()
```

AST · строки 301–343

```
303 Объявляет — using namespace AdvancedRenamerSlateUtils::Default;
305 Возвращает SNew(SBorder) .BorderImage(FAdvancedRenamerStyle::Get().GetBrush("AdvancedRenamer.Style.BackgroundBorder")) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(RenamePreviewListBox, SBox) .Content() [ SAssignNew(RenamePreviewList, SListView<TSharedPtr<FAdvancedRenamerPreview>>) .ListViewStyle(&FAdvancedRenamerStyle::Get().GetWidgetStyle<FTableViewStyle>("AdvancedRenamer.Style.ListView")) .ListItemsSource(&PreviewList) .OnGenerateRow(this, &SAdvancedRenamerPanel::OnGenerateRowForList) .HeaderRow( SAssignNew(RenamePreviewListHeaderRow, SHeaderRow) .Style(&FAdvancedRenamerStyle::Get().GetWidgetStyle<FHeaderRowStyle>("AdvancedRenamer.Style.HeaderRow")) + SHeaderRow::Column(OriginalNameColumnName) .HeaderContentPadding(FMargin(8.f, 2.f)) .DefaultLabel(LOCTEXT("AR_Old", "Old")) .SortMode(this, &SAdvancedRenamerPanel::GetColumnSortMode) .OnSort(this, &SAdvancedRenamerPanel::OnColumnSortModeChanged) .FillWidth(0.5f) + SHeaderRow::Column(NewNameColumnName) .HeaderContentPadding(FMargin(8.f, 2.f)) .DefaultLabel(LOCTEXT("AR_New", "New")) .FillWidth(0.5f) ) .OnKeyDownHandler(this, &SAdvancedRenamerPanel::OnListViewKeyDown) .OnContextMenuOpening(this, &SAdvancedRenamerPanel::GenerateListViewContextMenu) ] ] ]
```

<a id="sym-206760"></a>

## SAdvancedRenamerPanel::CloseWindow

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 345 · function

```
bool SAdvancedRenamerPanel::CloseWindow()
```

AST · строки 345–356

```
347 Объявляет — TSharedPtr<SWindow> CurrentWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
349 Если (CurrentWindow.IsValid())
351   Вызывает CurrentWindow->RequestDestroyWindow()
352   Возвращает true
355 Возвращает false
```

<a id="sym-206761"></a>

## SAdvancedRenamerPanel::RefreshListViewAndUpdate

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 358 · function

```
void SAdvancedRenamerPanel::RefreshListViewAndUpdate(const double InCurrentTime)
```

AST · строки 358–372

```
360 Объявляет — const int32 CurrentCount = Renamer->Num();
362 Вызывает Renamer->UpdatePreviews()
364 Если (CurrentCount != Renamer->Num())
366   Вызывает RenamePreviewList->RequestListRefresh()
369 Вызывает RenamePreviewList->RebuildList()
371 Записывает в ListLastUpdateTime значение InCurrentTime
```

<a id="sym-206762"></a>

## SAdvancedRenamerPanel::RemoveSelectedObjects

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 374 · function

```
void SAdvancedRenamerPanel::RemoveSelectedObjects()
```

AST · строки 374–424

```
376 Если (!RenamePreviewList.IsValid() || RenamePreviewList->GetNumItemsSelected() == 0)
378   Завершает вызов без значения
381 Объявляет — TArray<TSharedPtr<FAdvancedRenamerPreview>> SelectedItems = RenamePreviewList->GetSelectedItems();
383 Если (SelectedItems.Num() == 0)
385   Завершает вызов без значения
388 Объявляет — bool bMadeChange = false;
390 Цикл — for (int32 SelectedIndex = 0; SelectedIndex < SelectedItems.Num(); ++SelectedIndex)
392   Если (!SelectedItems[SelectedIndex].IsValid())
394     Переходит к следующей итерации — continue;
397   Объявляет — const int32 PreviewIndex = Renamer->FindHash(SelectedItems[SelectedIndex]->Hash);
399   Если (PreviewIndex == INDEX_NONE)
401     Переходит к следующей итерации — continue;
404   Если (Renamer->RemoveIndex(PreviewIndex))
406     Записывает в bMadeChange значение true
410 Вызывает SelectedItems.Empty()
412 Если (bMadeChange)
414   Если (Renamer->Num() == 0)
416     Если (CloseWindow())
418       Завершает вызов без значения
422   Вызывает RenamePreviewList->RequestListRefresh()
```

<a id="sym-206763"></a>

## SAdvancedRenamerPanel::Tick

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 426 · function

```
void SAdvancedRenamerPanel::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 426–438

```
428 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
430 Если (ListLastUpdateTime == 0)
432   Записывает в ListLastUpdateTime значение InCurrentTime
434 Иначе
434   Если (Renamer->IsDirty() && InCurrentTime >= (ListLastUpdateTime + MinUpdateFrequency))
436     Вызывает RefreshListViewAndUpdate(InCurrentTime)
```

<a id="sym-206764"></a>

## SAdvancedRenamerPanel::GetColumnSortMode

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 440 · function

```
EColumnSortMode::Type SAdvancedRenamerPanel::GetColumnSortMode() const
```

AST · строки 440–443

```
442 Возвращает SortMode
```

<a id="sym-206765"></a>

## SAdvancedRenamerPanel::OnColumnSortModeChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 445 · function

```
void SAdvancedRenamerPanel::OnColumnSortModeChanged(EColumnSortPriority::Type InSortPriority,const FName & InName,EColumnSortMode::Type InSortMode)
```

AST · строки 445–485

```
447 Если (SortMode == EColumnSortMode::Descending && InSortMode == EColumnSortMode::Ascending)
449   Записывает в SortMode значение EColumnSortMode::None
451 Иначе
453   Записывает в SortMode значение InSortMode
456 Если (Renamer.IsValid())
458   Объявляет — TArray<TSharedPtr<FAdvancedRenamerPreview>>& SortablePreview = Renamer->GetSortablePreviews();
459   Если (SortMode != EColumnSortMode::None)
461     Объявляет — EColumnSortMode::Type TempSortMode = SortMode;
462     Объявляет — auto ComparePreviewList = [TempSortMode](const TSharedPtr<FAdvancedRenamerPreview>& A, const TSharedPtr<FAdvancedRenamerPreview>& B) { if (!A.IsValid() || !B.IsValid()) { return false; } const bool CompareResult = A->GetNameForSort().Compare(B->GetNameForSort()) <= 0; return TempSortMode == EColumnSortMode::Ascending ? CompareResult : !CompareResult; };
473     Вызывает SortablePreview.Sort(ComparePreviewList)
474     Записывает в PreviewList значение SortablePreview
476   Иначе
478     Вызывает Renamer->ResetSortablePreviews()
479     Записывает в PreviewList значение Renamer->GetSortablePreviews()
482   Вызывает Renamer->MarkDirty()
483   Вызывает RenamePreviewList->RequestListRefresh()
```

<a id="sym-206766"></a>

## SAdvancedRenamerPanel::OnColumnSortModeChanged::__anonf81115370102

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 463 · function

```
SAdvancedRenamerPanel::OnColumnSortModeChanged::__anonf81115370102(const TSharedPtr<FAdvancedRenamerPreview>& A, const TSharedPtr<FAdvancedRenamerPreview>& B)
```

Лямбда AST · строки 463–471

```
462 Захват лямбды — [TempSortMode]
464 Если (!A.IsValid() || !B.IsValid())
466   Возвращает false
469 Объявляет — const bool CompareResult = A->GetNameForSort().Compare(B->GetNameForSort()) <= 0;
470 Возвращает TempSortMode == EColumnSortMode::Ascending ? CompareResult : !CompareResult
```

<a id="sym-206767"></a>

## SAdvancedRenamerPanel::OnGenerateRowForList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 487 · function

```
TSharedRef<ITableRow> SAdvancedRenamerPanel::OnGenerateRowForList(TSharedPtr<FAdvancedRenamerPreview> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 487–490

```
489 Возвращает SNew(SAdvancedRenamerPreviewListRow, SharedThis(this), InOwnerTable, InItem)
```

<a id="sym-206768"></a>

## SAdvancedRenamerPanel::OnListViewKeyDown

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 492 · function

```
FReply SAdvancedRenamerPanel::OnListViewKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 492–500

```
494 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
496   Возвращает FReply::Handled()
499 Возвращает FReply::Unhandled()
```

<a id="sym-206769"></a>

## SAdvancedRenamerPanel::GenerateListViewContextMenu

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 502 · function

```
TSharedPtr<SWidget> SAdvancedRenamerPanel::GenerateListViewContextMenu()
```

AST · строки 502–523

```
504 Если (!RenamePreviewList.IsValid())
506   Возвращает nullptr
509 Если (RenamePreviewList->GetNumItemsSelected() == 0)
511   Возвращает nullptr
514 Объявляет — FMenuBuilder MenuBuilder(true, CommandList.ToSharedRef());
516 Вызывает MenuBuilder.BeginSection("Actions", LOCTEXT("Actions", "Actions"))
518 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, LOCTEXT("RemoveObject", "Remove Object"))
520 Вызывает MenuBuilder.EndSection()
522 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-206770"></a>

## SAdvancedRenamerPanel::IsApplyButtonEnabled

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 525 · function

```
bool SAdvancedRenamerPanel::IsApplyButtonEnabled() const
```

AST · строки 525–528

```
527 Возвращает !Renamer->IsDirty() && Renamer->HasRenames()
```

<a id="sym-206771"></a>

## SAdvancedRenamerPanel::OnApplyButtonClicked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 530 · function

```
FReply SAdvancedRenamerPanel::OnApplyButtonClicked()
```

AST · строки 530–547

```
532 Объявляет — FScopedTransaction Transaction(LOCTEXT("AdvancedRenamerRename", "Batch Renamer Rename"));
534 Если (!Renamer->Execute())
536   Объявляет — FNotificationInfo Info(LOCTEXT("AR_RenameIssueNotification", "Errors occured while applying the rename.\nSee Output Log for more information on why the rename failed."));
537   Записывает в Info.ExpireDuration значение 5.0f
538   Объявляет — const TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
539   Если (Notification.IsValid())
541     Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
545 Вызывает CloseWindow()
546 Возвращает FReply::Handled()
```

<a id="sym-206772"></a>

## SAdvancedRenamerPanel::OnResetButtonClicked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 549 · function

```
FReply SAdvancedRenamerPanel::OnResetButtonClicked()
```

AST · строки 549–563

```
551 Объявляет — TArray<TSharedPtr<IAdvancedRenamerSection>> RegisteredSections = IAdvancedRenamerModule::Get().GetRegisteredSections();
552 Перебор — for (const TSharedPtr<IAdvancedRenamerSection>& Section : RegisteredSections)
554   Вызывает Section->ResetToDefault()
557 Если (Renamer.IsValid())
559   Вызывает Renamer->MarkDirty()
562 Возвращает FReply::Handled()
```

<a id="sym-206773"></a>

## SAdvancedRenamerPanel::OnCancelButtonClicked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.cpp, строка 565 · function

```
FReply SAdvancedRenamerPanel::OnCancelButtonClicked()
```

AST · строки 565–569

```
567 Вызывает CloseWindow()
568 Возвращает FReply::Handled()
```

<a id="sym-206774"></a>

## SAdvancedRenamerPanel::SLATE_BEGIN_ARGS

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 28 · function

```
SAdvancedRenamerPanel::SLATE_BEGIN_ARGS(SAdvancedRenamerPanel)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-206775"></a>

## SAdvancedRenamerPanel::SLATE_END_ARGS

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 29 · prototype

```
SAdvancedRenamerPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-206776"></a>

## SAdvancedRenamerPanel::CreateApplyResetCancelPanel

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 35 · prototype

```
void SAdvancedRenamerPanel::CreateApplyResetCancelPanel()
```

[Разбор связанной реализации](symbols-0207.md#sym-206754)

Комментарий исходника

```
Create Apply Reset and Cancel bottom panel
```

<a id="sym-206777"></a>

## SAdvancedRenamerPanel::CreateApplyButton

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 38 · prototype

```
TSharedRef<SWidget> SAdvancedRenamerPanel::CreateApplyButton()
```

[Разбор связанной реализации](symbols-0207.md#sym-206755)

Комментарий исходника

```
Create Apply button
```

<a id="sym-206778"></a>

## SAdvancedRenamerPanel::CreateResetButton

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 41 · prototype

```
TSharedRef<SWidget> SAdvancedRenamerPanel::CreateResetButton()
```

[Разбор связанной реализации](symbols-0207.md#sym-206756)

Комментарий исходника

```
Create Reset button
```

<a id="sym-206779"></a>

## SAdvancedRenamerPanel::CreateCancelButton

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 44 · prototype

```
TSharedRef<SWidget> SAdvancedRenamerPanel::CreateCancelButton()
```

[Разбор связанной реализации](symbols-0207.md#sym-206757)

Комментарий исходника

```
Create Cancel button
```

<a id="sym-206780"></a>

## SAdvancedRenamerPanel::CreateRightPanel

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 47 · prototype

```
void SAdvancedRenamerPanel::CreateRightPanel()
```

[Разбор связанной реализации](symbols-0207.md#sym-206758)

Комментарий исходника

```
Create the right side panel
```

<a id="sym-206781"></a>

## SAdvancedRenamerPanel::CreateRenamePreview

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 50 · prototype

```
TSharedRef<SWidget> SAdvancedRenamerPanel::CreateRenamePreview()
```

[Разбор связанной реализации](symbols-0207.md#sym-206759)

Комментарий исходника

```
Create the rename preview
```

<a id="sym-206782"></a>

## SAdvancedRenamerPanel::CloseWindow

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 53 · prototype

```
bool SAdvancedRenamerPanel::CloseWindow()
```

[Разбор связанной реализации](symbols-0207.md#sym-206760)

Комментарий исходника

```
Close the Renamer window
```

<a id="sym-206783"></a>

## SAdvancedRenamerPanel::RefreshListViewAndUpdate

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 56 · prototype

```
void SAdvancedRenamerPanel::RefreshListViewAndUpdate(const double InCurrentTime)
```

[Разбор связанной реализации](symbols-0207.md#sym-206761)

Комментарий исходника

```
Refresh and Update the Preview
```

<a id="sym-206784"></a>

## SAdvancedRenamerPanel::RemoveSelectedObjects

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 59 · prototype

```
void SAdvancedRenamerPanel::RemoveSelectedObjects()
```

[Разбор связанной реализации](symbols-0207.md#sym-206762)

Комментарий исходника

```
Remove selected entries from the Renamer
```

<a id="sym-206785"></a>

## SAdvancedRenamerPanel::Tick

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 62 · prototype

```
void SAdvancedRenamerPanel::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0207.md#sym-206763)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-206786"></a>

## SAdvancedRenamerPanel::GetColumnSortMode

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 66 · prototype

```
EColumnSortMode::Type SAdvancedRenamerPanel::GetColumnSortMode() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206764)

Комментарий исходника

```
Get the current Column SortMode
```

<a id="sym-206787"></a>

## SAdvancedRenamerPanel::OnColumnSortModeChanged

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 69 · prototype

```
void SAdvancedRenamerPanel::OnColumnSortModeChanged(EColumnSortPriority::Type InSortPriority,const FName & InName,EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0207.md#sym-206765)

Комментарий исходника

```
Called when the SortMode change
```

<a id="sym-206788"></a>

## SAdvancedRenamerPanel::OnGenerateRowForList

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 72 · prototype

```
TSharedRef<ITableRow> SAdvancedRenamerPanel::OnGenerateRowForList(TSharedPtr<FAdvancedRenamerPreview> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0207.md#sym-206767)

Комментарий исходника

```
Callback to generate ListBoxRows
```

<a id="sym-206789"></a>

## SAdvancedRenamerPanel::OnListViewKeyDown

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 75 · prototype

```
FReply SAdvancedRenamerPanel::OnListViewKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0207.md#sym-206768)

Комментарий исходника

```
Handle the click on the ListView
```

<a id="sym-206790"></a>

## SAdvancedRenamerPanel::GenerateListViewContextMenu

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 78 · prototype

```
TSharedPtr<SWidget> SAdvancedRenamerPanel::GenerateListViewContextMenu()
```

[Разбор связанной реализации](symbols-0207.md#sym-206769)

Комментарий исходника

```
Generate the ListView menu
```

<a id="sym-206791"></a>

## SAdvancedRenamerPanel::IsApplyButtonEnabled

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 81 · prototype

```
bool SAdvancedRenamerPanel::IsApplyButtonEnabled() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206770)

Комментарий исходника

```
Whether or not the ApplyButton is enabled
```

<a id="sym-206792"></a>

## SAdvancedRenamerPanel::OnApplyButtonClicked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 84 · prototype

```
FReply SAdvancedRenamerPanel::OnApplyButtonClicked()
```

[Разбор связанной реализации](symbols-0207.md#sym-206771)

Комментарий исходника

```
Called when clicking on the Apply button
```

<a id="sym-206793"></a>

## SAdvancedRenamerPanel::OnResetButtonClicked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 87 · prototype

```
FReply SAdvancedRenamerPanel::OnResetButtonClicked()
```

[Разбор связанной реализации](symbols-0207.md#sym-206772)

Комментарий исходника

```
Called when clicking on the Reset button
```

<a id="sym-206794"></a>

## SAdvancedRenamerPanel::OnCancelButtonClicked

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Private/Slate/SAdvancedRenamerPanel.h, строка 90 · prototype

```
FReply SAdvancedRenamerPanel::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0207.md#sym-206773)

Комментарий исходника

```
Called when clicking on the Cancel button
```

<a id="sym-206795"></a>

## IAdvancedRenamerModule::IsLoaded

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 23 · function

```
bool IAdvancedRenamerModule::IsLoaded()
```

AST · строки 23–26

```
25 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-206796"></a>

## IAdvancedRenamerModule::Get

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 28 · function

```
IAdvancedRenamerModule & IAdvancedRenamerModule::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает FModuleManager::LoadModuleChecked<IAdvancedRenamerModule>(ModuleName)
```

<a id="sym-206797"></a>

## IAdvancedRenamerModule::CreateAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 33 · prototype

```
TSharedRef<IAdvancedRenamer> IAdvancedRenamerModule::CreateAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InRenameProvider)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206798"></a>

## IAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 35 · prototype

```
void IAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InRenameProvider,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206799"></a>

## IAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 37 · prototype

```
void IAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamerProvider> & InRenameProvider,const TSharedPtr<SWidget> & InParentWidget)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206800"></a>

## IAdvancedRenamerModule::OpenAdvancedRenamerForActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 39 · prototype

```
void IAdvancedRenamerModule::OpenAdvancedRenamerForActors(const TArray<AActor * > & InActors,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206801"></a>

## IAdvancedRenamerModule::OpenAdvancedRenamerForActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 41 · prototype

```
void IAdvancedRenamerModule::OpenAdvancedRenamerForActors(const TArray<AActor * > & InActors,const TSharedPtr<SWidget> & InParentWidget)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206802"></a>

## IAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 43 · prototype

```
void IAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamer> & InRenamer,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206803"></a>

## IAdvancedRenamerModule::OpenAdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 45 · prototype

```
void IAdvancedRenamerModule::OpenAdvancedRenamer(const TSharedRef<IAdvancedRenamer> & InRenamer,const TSharedPtr<SWidget> & InParentWidget)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206804"></a>

## IAdvancedRenamerModule::GetRegisteredSections

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 47 · prototype

```
TArray<TSharedPtr<IAdvancedRenamerSection>> IAdvancedRenamerModule::GetRegisteredSections() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206805"></a>

## IAdvancedRenamerModule::GetActorsSharingClassesInWorld

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 49 · prototype

```
TArray<AActor * > IAdvancedRenamerModule::GetActorsSharingClassesInWorld(const TArray<AActor * > & InActors)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206806"></a>

## IAdvancedRenamerModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 52 · prototype

```
IAdvancedRenamerModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFilterAdvancedRenamerActors,TArray<TWeakObjectPtr<AActor>> &)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFilterAdvancedRenamerActors,TArray<TWeakObjectPtr<AActor>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-206807"></a>

## IAdvancedRenamerModule::OnFilterAdvancedRenamerActors

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/IAdvancedRenamerModule.h, строка 53 · prototype

```
FOnFilterAdvancedRenamerActors & IAdvancedRenamerModule::OnFilterAdvancedRenamerActors()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206808"></a>

## IAdvancedRenamerProvider::~IAdvancedRenamerProvider

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 13 · prototype

```
IAdvancedRenamerProvider::~IAdvancedRenamerProvider()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206809"></a>

## IAdvancedRenamerProvider::Num

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 14 · prototype

```
int32 IAdvancedRenamerProvider::Num() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206810"></a>

## IAdvancedRenamerProvider::IsValidIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 15 · prototype

```
bool IAdvancedRenamerProvider::IsValidIndex(int32 InIndex) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206811"></a>

## IAdvancedRenamerProvider::GetHash

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 16 · prototype

```
uint32 IAdvancedRenamerProvider::GetHash(int32 InIndex) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206812"></a>

## IAdvancedRenamerProvider::GetOriginalName

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 17 · prototype

```
FString IAdvancedRenamerProvider::GetOriginalName(int32 InIndex) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206813"></a>

## IAdvancedRenamerProvider::RemoveIndex

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 18 · prototype

```
bool IAdvancedRenamerProvider::RemoveIndex(int32 InIndex)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206814"></a>

## IAdvancedRenamerProvider::CanRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 19 · prototype

```
bool IAdvancedRenamerProvider::CanRename(int32 InIndex) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206815"></a>

## IAdvancedRenamerProvider::BeginRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 21 · prototype

```
bool IAdvancedRenamerProvider::BeginRename()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206816"></a>

## IAdvancedRenamerProvider::PrepareRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 22 · prototype

```
bool IAdvancedRenamerProvider::PrepareRename(int32 InIndex,const FString & InNewName)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206817"></a>

## IAdvancedRenamerProvider::ExecuteRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 23 · prototype

```
bool IAdvancedRenamerProvider::ExecuteRename()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206818"></a>

## IAdvancedRenamerProvider::EndRename

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 24 · prototype

```
bool IAdvancedRenamerProvider::EndRename()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-206819"></a>

## IAdvancedRenamerProvider::FindHash

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/Public/Providers/IAdvancedRenamerProvider.h, строка 26 · function

```
int32 IAdvancedRenamerProvider::FindHash(int32 InInHash) const
```

AST · строки 26–39

```
28 Объявляет — const int32 Count = Num();
30 Цикл — for (int32 Index = 0; Index < Count; ++Index)
32   Если (GetHash(Index) == InInHash)
34     Возвращает Index
38 Возвращает INDEX_NONE
```

<a id="sym-206820"></a>

## UAnimToTextureDataAsset::GetIndexFromAnimSequence

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureDataAsset.cpp, строка 7 · function

```
int32 UAnimToTextureDataAsset::GetIndexFromAnimSequence(const UAnimSequence * Sequence)
```

AST · строки 7–22

```
9 Объявляет — const int32 NumSequences = AnimSequences.Num();
12 Цикл — for (int32 Index = 0; Index < NumSequences; ++Index)
14   Объявляет — const FAnimToTextureAnimSequenceInfo& SequenceInfo = AnimSequences[Index];
15   Если (SequenceInfo.bEnabled && SequenceInfo.AnimSequence == Sequence)
17     Возвращает Index
21 Возвращает INDEX_NONE
```

<a id="sym-206821"></a>

## UAnimToTextureDataAsset::ResetInfo

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureDataAsset.cpp, строка 24 · function

```
void UAnimToTextureDataAsset::ResetInfo()
```

AST · строки 24–41

```
27 Записывает в NumFrames значение 0
28 Вызывает Animations.Reset()
31 Записывает в VertexRowsPerFrame значение 1
32 Записывает в VertexMinBBox значение FVector3f::ZeroVector
33 Записывает в VertexSizeBBox значение FVector3f::ZeroVector
36 Записывает в NumBones значение 0
37 Записывает в BoneRowsPerFrame значение 1
38 Записывает в BoneWeightRowsPerFrame значение 1
39 Записывает в BoneMinBBox значение FVector3f::ZeroVector
40 Записывает в BoneSizeBBox значение FVector3f::ZeroVector
```

<a id="sym-206822"></a>

## UAnimToTextureInstancePlaybackLibrary::SetupInstancedMeshComponent

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureInstancePlaybackHelpers.cpp, строка 8 · function

```
bool UAnimToTextureInstancePlaybackLibrary::SetupInstancedMeshComponent(UInstancedStaticMeshComponent * InstancedMeshComponent,int32 NumInstances,bool bAutoPlay)
```

AST · строки 8–35

```
10 Если (!InstancedMeshComponent)
12   Возвращает false
16 Вызывает InstancedMeshComponent->ClearInstances()
18 Если (!NumInstances)
20   Возвращает false
24 Объявляет — TArray<FTransform> InstanceTransforms;
25 Вызывает InstanceTransforms.AddDefaulted(NumInstances)
28 Объявляет — const SIZE_T DataSize = bAutoPlay ? sizeof(FAnimToTextureAutoPlayData) : sizeof(FAnimToTextureFrameData);
29 Записывает в InstancedMeshComponent->NumCustomDataFloats значение DataSize / sizeof(float)
32 Вызывает InstancedMeshComponent->AddInstances(InstanceTransforms, /*bShouldReturnIndices*/ false, /*bWorldSpace*/ false)
34 Возвращает true
```

<a id="sym-206823"></a>

## UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesAutoPlayData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureInstancePlaybackHelpers.cpp, строка 37 · function

```
bool UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesAutoPlayData(UInstancedStaticMeshComponent * InstancedMeshComponent,const TArray<FAnimToTextureAutoPlayData> & AutoPlayData,const TArray<FTransform> & Transforms,bool bMarkRenderStateDirty)
```

AST · строки 37–41

```
40 Возвращает BatchUpdateInstancesData< FAnimToTextureAutoPlayData>(InstancedMeshComponent, AutoPlayData, Transforms, bMarkRenderStateDirty)
```

<a id="sym-206824"></a>

## UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesFrameData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureInstancePlaybackHelpers.cpp, строка 43 · function

```
bool UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesFrameData(UInstancedStaticMeshComponent * InstancedMeshComponent,const TArray<FAnimToTextureFrameData> & FrameData,const TArray<FTransform> & Transforms,bool bMarkRenderStateDirty)
```

AST · строки 43–47

```
46 Возвращает BatchUpdateInstancesData<FAnimToTextureFrameData>(InstancedMeshComponent, FrameData, Transforms, bMarkRenderStateDirty)
```

<a id="sym-206825"></a>

## UAnimToTextureInstancePlaybackLibrary::UpdateInstanceAutoPlayData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureInstancePlaybackHelpers.cpp, строка 49 · function

```
bool UAnimToTextureInstancePlaybackLibrary::UpdateInstanceAutoPlayData(UInstancedStaticMeshComponent * InstancedMeshComponent,int32 InstanceIndex,const FAnimToTextureAutoPlayData & AutoPlayData,bool bMarkRenderStateDirty)
```

AST · строки 49–53

```
52 Возвращает UpdateInstanceCustomData<FAnimToTextureAutoPlayData>(InstancedMeshComponent, InstanceIndex, AutoPlayData, bMarkRenderStateDirty)
```

<a id="sym-206826"></a>

## UAnimToTextureInstancePlaybackLibrary::UpdateInstanceFrameData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureInstancePlaybackHelpers.cpp, строка 55 · function

```
bool UAnimToTextureInstancePlaybackLibrary::UpdateInstanceFrameData(UInstancedStaticMeshComponent * InstancedMeshComponent,int32 InstanceIndex,const FAnimToTextureFrameData & FrameData,bool bMarkRenderStateDirty)
```

AST · строки 55–59

```
58 Возвращает UpdateInstanceCustomData<FAnimToTextureFrameData>(InstancedMeshComponent, InstanceIndex, FrameData, bMarkRenderStateDirty)
```

<a id="sym-206827"></a>

## UAnimToTextureInstancePlaybackLibrary::GetAutoPlayDataFromDataAsset

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureInstancePlaybackHelpers.cpp, строка 61 · function

```
bool UAnimToTextureInstancePlaybackLibrary::GetAutoPlayDataFromDataAsset(const UAnimToTextureDataAsset * DataAsset,int32 AnimationIndex,FAnimToTextureAutoPlayData & AutoPlayData,float TimeOffset,float PlayRate)
```

AST · строки 61–80

```
64 Если (DataAsset && DataAsset->Animations.IsValidIndex(AnimationIndex))
67   Объявляет — const FAnimToTextureAnimInfo& AnimInfo = DataAsset->Animations[AnimationIndex];
68   Записывает в AutoPlayData.StartFrame значение AnimInfo.StartFrame
69   Записывает в AutoPlayData.EndFrame значение AnimInfo.EndFrame
71   Записывает в AutoPlayData.TimeOffset значение TimeOffset
72   Записывает в AutoPlayData.PlayRate значение PlayRate
74   Возвращает true
78 Записывает в AutoPlayData значение FAnimToTextureAutoPlayData()
79 Возвращает false
```

<a id="sym-206828"></a>

## UAnimToTextureInstancePlaybackLibrary::GetFrame

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureInstancePlaybackHelpers.cpp, строка 82 · function

```
float UAnimToTextureInstancePlaybackLibrary::GetFrame(float Time,float StartFrame,float EndFrame,float TimeOffset,float PlayRate,float SampleRate)
```

AST · строки 82–93

```
86 Записывает в Time значение FMath::Max(Time, 0.f)
87 Записывает в TimeOffset значение FMath::Max(TimeOffset, 0.f)
88 Записывает в PlayRate значение FMath::Max(PlayRate, 0.f)
90 Объявляет — const float Frame = (Time + TimeOffset) * (PlayRate * SampleRate);
91 Объявляет — const float NumFrames = EndFrame - StartFrame + 1.f;
92 Возвращает FMath::Fmod(Frame, NumFrames) + StartFrame
```

<a id="sym-206829"></a>

## UAnimToTextureInstancePlaybackLibrary::GetFrameDataFromDataAsset

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureInstancePlaybackHelpers.cpp, строка 95 · function

```
bool UAnimToTextureInstancePlaybackLibrary::GetFrameDataFromDataAsset(const UAnimToTextureDataAsset * DataAsset,int32 AnimationIndex,float Time,FAnimToTextureFrameData & FrameData,float TimeOffset,float PlayRate)
```

AST · строки 95–114

```
97 Если (DataAsset && DataAsset->Animations.IsValidIndex(AnimationIndex))
100   Объявляет — const FAnimToTextureAnimInfo& AnimInfo = DataAsset->Animations[AnimationIndex];
102   Записывает в FrameData.Frame значение GetFrame(Time, AnimInfo.StartFrame, AnimInfo.EndFrame, TimeOffset, PlayRate, DataAsset->SampleRate)
106   Записывает в FrameData.PrevFrame значение FMath::Clamp(FrameData.Frame - 1, AnimInfo.StartFrame, AnimInfo.EndFrame)
108   Возвращает true
112 Записывает в FrameData значение FAnimToTextureFrameData()
113 Возвращает false
```

<a id="sym-206830"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureModule.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimToTexture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-206831"></a>

## FAnimToTextureModule::StartupModule

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureModule.cpp, строка 9 · function

```
void FAnimToTextureModule::StartupModule()
```

AST · строки 9–13

```
10 Пустое тело функции.
```

<a id="sym-206832"></a>

## FAnimToTextureModule::ShutdownModule

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Private/AnimToTextureModule.cpp, строка 15 · function

```
void FAnimToTextureModule::ShutdownModule()
```

AST · строки 15–20

```
16 Пустое тело функции.
```

<a id="sym-206833"></a>

## UAnimToTextureDataAsset::GetIndexFromAnimSequence

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 334 · prototype

```
UE_API int32 UAnimToTextureDataAsset::GetIndexFromAnimSequence(const UAnimSequence * Sequence)
```

[Разбор связанной реализации](symbols-0207.md#sym-206820)

Комментарий исходника

```
Finds AnimSequence Index in the Animations Array. 
 Only Enabled elements are returned.
 Returns -1 if not found.
```

<a id="sym-206834"></a>

## UAnimToTextureDataAsset::ResetInfo

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 337 · prototype

```
UE_API void UAnimToTextureDataAsset::ResetInfo()
```

[Разбор связанной реализации](symbols-0207.md#sym-206821)

<a id="sym-206835"></a>

## UAnimToTextureDataAsset::GetAsset

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 341 · function

```
AssetType * UAnimToTextureDataAsset::GetAsset(const TSoftObjectPtr<AssetType> & AssetPointer)
```

AST · строки 341–357

```
343 Объявляет — AssetType* ReturnVal = nullptr;
344 Если (AssetPointer.ToSoftObjectPath().IsValid())
346   Записывает в ReturnVal значение AssetPointer.Get()
347   Если (!ReturnVal)
349     Объявляет — AssetType* LoadedAsset = Cast<AssetType>(AssetPointer.ToSoftObjectPath().TryLoad());
350     Если (ensureMsgf(LoadedAsset, TEXT("Failed to load asset pointer %s"), *AssetPointer.ToString()))
352       Записывает в ReturnVal значение LoadedAsset
356 Возвращает ReturnVal
```

<a id="sym-206836"></a>

## UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 362 · prototype

```
UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR(UStaticMesh,StaticMesh)
```

[Одноимённые определения макроса](macros.md#macro-39)

<a id="sym-206837"></a>

## UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 363 · prototype

```
UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR(USkeletalMesh,SkeletalMesh)
```

[Одноимённые определения макроса](macros.md#macro-39)

<a id="sym-206838"></a>

## UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 364 · prototype

```
UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR(UTexture2D,VertexPositionTexture)
```

[Одноимённые определения макроса](macros.md#macro-39)

<a id="sym-206839"></a>

## UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 365 · prototype

```
UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR(UTexture2D,VertexNormalTexture)
```

[Одноимённые определения макроса](macros.md#macro-39)

<a id="sym-206840"></a>

## UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 366 · prototype

```
UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR(UTexture2D,BonePositionTexture)
```

[Одноимённые определения макроса](macros.md#macro-39)

<a id="sym-206841"></a>

## UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 367 · prototype

```
UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR(UTexture2D,BoneRotationTexture)
```

[Одноимённые определения макроса](macros.md#macro-39)

<a id="sym-206842"></a>

## UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 368 · prototype

```
UAnimToTextureDataAsset::AnimToTextureDataAsset_ASSET_ACCESSOR(UTexture2D,BoneWeightTexture)
```

[Одноимённые определения макроса](macros.md#macro-39)

<a id="sym-206843"></a>

## UAnimToTextureDataAsset::BP_GetStaticMesh

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 371 · function

```
UStaticMesh * UAnimToTextureDataAsset::BP_GetStaticMesh()
```

Возвращает результат GetStaticMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает GetStaticMesh()
```

<a id="sym-206844"></a>

## UAnimToTextureDataAsset::BP_GetSkeletalMesh

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 374 · function

```
USkeletalMesh * UAnimToTextureDataAsset::BP_GetSkeletalMesh()
```

Возвращает результат GetSkeletalMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–374

```
374 Возвращает GetSkeletalMesh()
```

<a id="sym-206845"></a>

## UAnimToTextureDataAsset::BP_GetBonePositionTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 377 · function

```
UTexture2D * UAnimToTextureDataAsset::BP_GetBonePositionTexture()
```

Возвращает результат GetBonePositionTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–377

```
377 Возвращает GetBonePositionTexture()
```

<a id="sym-206846"></a>

## UAnimToTextureDataAsset::BP_GetBoneRotationTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 380 · function

```
UTexture2D * UAnimToTextureDataAsset::BP_GetBoneRotationTexture()
```

Возвращает результат GetBoneRotationTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает GetBoneRotationTexture()
```

<a id="sym-206847"></a>

## UAnimToTextureDataAsset::BP_GetBoneWeightTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureDataAsset.h, строка 383 · function

```
UTexture2D * UAnimToTextureDataAsset::BP_GetBoneWeightTexture()
```

Возвращает результат GetBoneWeightTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает GetBoneWeightTexture()
```

<a id="sym-206848"></a>

## FAnimToTextureFrameData::GENERATED_USTRUCT_BODY

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 17 · prototype

```
FAnimToTextureFrameData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-206849"></a>

## FAnimToTextureAutoPlayData::GENERATED_USTRUCT_BODY

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 35 · prototype

```
FAnimToTextureAutoPlayData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-206850"></a>

## UAnimToTextureInstancePlaybackLibrary::SetupInstancedMeshComponent

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 75 · prototype

```
UE_API bool UAnimToTextureInstancePlaybackLibrary::SetupInstancedMeshComponent(UInstancedStaticMeshComponent * InstancedMeshComponent,int32 NumInstances,bool bAutoPlay)
```

[Разбор связанной реализации](symbols-0207.md#sym-206822)

Комментарий исходника

```
Adds Instances and allocates the necessary CustomData.
@param bAutoPlay: if true, it will allocate the required CustomData for working with AutoPlayData. If false, FrameData will be allocated instead./
```

<a id="sym-206851"></a>

## UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesAutoPlayData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 82 · prototype

```
UE_API bool UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesAutoPlayData(UInstancedStaticMeshComponent * InstancedMeshComponent,const TArray<FAnimToTextureAutoPlayData> & AutoPlayData,const TArray<FTransform> & Transforms,bool bMarkRenderStateDirty=true)
```

[Разбор связанной реализации](symbols-0207.md#sym-206823)

Комментарий исходника

```
Updates all instances with the given Transforms and AutoPlayData
@param bMarkRenderStateDirty: if true, the change should be visible immediatelly. If you are updating many instances you should only set this to true for the last instance
```

<a id="sym-206852"></a>

## UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesFrameData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 90 · prototype

```
UE_API bool UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesFrameData(UInstancedStaticMeshComponent * InstancedMeshComponent,const TArray<FAnimToTextureFrameData> & FrameData,const TArray<FTransform> & Transforms,bool bMarkRenderStateDirty=true)
```

[Разбор связанной реализации](symbols-0207.md#sym-206824)

Комментарий исходника

```
Updates all instances with the given Transforms and FrameData
@param bMarkRenderStateDirty: if true, the change should be visible immediatelly. If you are updating many instances you should only set this to true for the last instance
```

<a id="sym-206853"></a>

## UAnimToTextureInstancePlaybackLibrary::UpdateInstanceAutoPlayData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 98 · prototype

```
UE_API bool UAnimToTextureInstancePlaybackLibrary::UpdateInstanceAutoPlayData(UInstancedStaticMeshComponent * InstancedMeshComponent,int32 InstanceIndex,const FAnimToTextureAutoPlayData & AutoPlayData,bool bMarkRenderStateDirty=true)
```

[Разбор связанной реализации](symbols-0207.md#sym-206825)

Комментарий исходника

```
Updates a single instance with given AutoPlayData
@param bMarkRenderStateDirty: if true, the change should be visible immediatelly. If you are updating many instances you should only set this to true for the last instance
```

<a id="sym-206854"></a>

## UAnimToTextureInstancePlaybackLibrary::UpdateInstanceFrameData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 106 · prototype

```
UE_API bool UAnimToTextureInstancePlaybackLibrary::UpdateInstanceFrameData(UInstancedStaticMeshComponent * InstancedMeshComponent,int32 InstanceIndex,const FAnimToTextureFrameData & FrameData,bool bMarkRenderStateDirty=true)
```

[Разбор связанной реализации](symbols-0207.md#sym-206826)

Комментарий исходника

```
* Updates a single instance with given FrameData
@param bMarkRenderStateDirty: if true, the change should be visible immediatelly. If you are updating many instances you should only set this to true for the last instance
```

<a id="sym-206855"></a>

## UAnimToTextureInstancePlaybackLibrary::GetAutoPlayDataFromDataAsset

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 114 · prototype

```
UE_API bool UAnimToTextureInstancePlaybackLibrary::GetAutoPlayDataFromDataAsset(const UAnimToTextureDataAsset * DataAsset,int32 AnimationIndex,FAnimToTextureAutoPlayData & AutoPlayData,float TimeOffset=0.f,float PlayRate=1.f)
```

[Разбор связанной реализации](symbols-0207.md#sym-206827)

Комментарий исходника

```
Returns an AutoPlayData with the Start and End Frame for the given AnimationIndex.
If AnimationIndex is out of range, false will be returned.
```

<a id="sym-206856"></a>

## UAnimToTextureInstancePlaybackLibrary::GetFrame

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 118 · prototype

```
UE_API float UAnimToTextureInstancePlaybackLibrary::GetFrame(float Time,float StartFrame,float EndFrame,float TimeOffset=0.f,float PlayRate=1.f,float SampleRate=30.f)
```

[Разбор связанной реализации](symbols-0207.md#sym-206828)

<a id="sym-206857"></a>

## UAnimToTextureInstancePlaybackLibrary::GetFrameDataFromDataAsset

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 122 · prototype

```
UE_API bool UAnimToTextureInstancePlaybackLibrary::GetFrameDataFromDataAsset(const UAnimToTextureDataAsset * DataAsset,int32 AnimationIndex,float Time,FAnimToTextureFrameData & FrameData,float TimeOffset=0.f,float PlayRate=1.f)
```

[Разбор связанной реализации](symbols-0207.md#sym-206829)

<a id="sym-206858"></a>

## UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 128 · prototype

```
bool UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesData(UInstancedStaticMeshComponent * InstancedMeshComponent,const TArray<DataType> & Data,const TArray<FTransform> & Transforms,bool bMarkRenderStateDirty=true)
```

[Разбор связанной реализации](symbols-0207.md#sym-206862)

<a id="sym-206859"></a>

## UAnimToTextureInstancePlaybackLibrary::UpdateInstanceCustomData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 132 · prototype

```
bool UAnimToTextureInstancePlaybackLibrary::UpdateInstanceCustomData(UInstancedStaticMeshComponent * InstancedMeshComponent,int32 InstanceIndex,const DataType & Data,bool bMarkRenderStateDirty=true)
```

[Разбор связанной реализации](symbols-0207.md#sym-206865)

<a id="sym-206860"></a>

## UAnimToTextureInstancePlaybackLibrary::GetData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 136 · prototype

```
void UAnimToTextureInstancePlaybackLibrary::GetData(const DataType & Data,TArray<float> & CustomData)
```

[Разбор связанной реализации](symbols-0207.md#sym-206863)

<a id="sym-206861"></a>

## UAnimToTextureInstancePlaybackLibrary::GetCustomData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 139 · prototype

```
void UAnimToTextureInstancePlaybackLibrary::GetCustomData(const TArray<DataType> & Data,TArray<float> & CustomData)
```

[Разбор связанной реализации](symbols-0207.md#sym-206864)

<a id="sym-206862"></a>

## UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 145 · function

```
bool UAnimToTextureInstancePlaybackLibrary::BatchUpdateInstancesData(UInstancedStaticMeshComponent * InstancedMeshComponent,const TArray<DataType> & Data,const TArray<FTransform> & Transforms,bool bMarkRenderStateDirty)
```

AST · строки 145–176

```
148 Если (!InstancedMeshComponent)
150   Возвращает false
154 Объявляет — const int32 NumInstances = InstancedMeshComponent->GetNumRenderInstances();
155 Объявляет — const int32 NumCustomDataFloats = InstancedMeshComponent->NumCustomDataFloats;
158 Если (NumInstances && NumInstances == Data.Num() && NumInstances == Transforms.Num() && NumCustomDataFloats == Data.GetTypeSize() / sizeof(float))
165   Вызывает InstancedMeshComponent->BatchUpdateInstancesTransforms(0, Transforms, false, bMarkRenderStateDirty, false)
168   Объявляет — TArray<float> CustomData;
169   Вызывает GetCustomData(Data, CustomData)
170   Вызывает InstancedMeshComponent->SetCustomData(0, NumInstances-1, CustomData, bMarkRenderStateDirty)
172   Возвращает true
175 Возвращает false
```

<a id="sym-206863"></a>

## UAnimToTextureInstancePlaybackLibrary::GetData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 179 · function

```
void UAnimToTextureInstancePlaybackLibrary::GetData(const DataType & Data,TArray<float> & CustomData)
```

AST · строки 179–185

```
181 Объявляет — const SIZE_T DataSize = sizeof(Data);
182 Вызывает CustomData.SetNumUninitialized(DataSize / sizeof(float))
184 Вызывает FMemory::Memcpy(CustomData.GetData(), &Data, DataSize)
```

<a id="sym-206864"></a>

## UAnimToTextureInstancePlaybackLibrary::GetCustomData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 188 · function

```
void UAnimToTextureInstancePlaybackLibrary::GetCustomData(const TArray<DataType> & Data,TArray<float> & CustomData)
```

AST · строки 188–194

```
190 Объявляет — const int32 NumCustomDataFloats = Data.GetTypeSize() / sizeof(float);
191 Вызывает CustomData.SetNumUninitialized(Data.Num() * NumCustomDataFloats)
193 Вызывает FMemory::Memcpy(CustomData.GetData(), Data.GetData(), Data.Num() * Data.GetTypeSize())
```

<a id="sym-206865"></a>

## UAnimToTextureInstancePlaybackLibrary::UpdateInstanceCustomData

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureInstancePlaybackHelpers.h, строка 197 · function

```
bool UAnimToTextureInstancePlaybackLibrary::UpdateInstanceCustomData(UInstancedStaticMeshComponent * InstancedMeshComponent,int32 InstanceIndex,const DataType & Data,bool bMarkRenderStateDirty)
```

AST · строки 197–213

```
200 Если (InstancedMeshComponent && InstancedMeshComponent->IsValidInstance(InstanceIndex))
203   Объявляет — const int32 NumCustomDataFloats = sizeof(Data) / sizeof(float);
204   Если (InstancedMeshComponent->NumCustomDataFloats == NumCustomDataFloats)
206     Объявляет — TArray<float> CustomData;
207     Вызывает GetData(Data, CustomData)
208     Возвращает InstancedMeshComponent->SetCustomData(InstanceIndex, CustomData, bMarkRenderStateDirty)
212 Возвращает false
```

<a id="sym-206866"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimToTexture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-206867"></a>

## FAnimToTextureModule::StartupModule

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureModule.h, строка 14 · prototype

```
void FAnimToTextureModule::StartupModule()
```

[Разбор связанной реализации](symbols-0207.md#sym-206831)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-206868"></a>

## FAnimToTextureModule::ShutdownModule

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/Public/AnimToTextureModule.h, строка 15 · prototype

```
void FAnimToTextureModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0207.md#sym-206832)

<a id="sym-206869"></a>

## UAnimToTextureBPLibrary::UAnimToTextureBPLibrary

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 27 · function

```
UAnimToTextureBPLibrary::UAnimToTextureBPLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–31

```
28 Инициализирует — : Super(ObjectInitializer)
29 Пустое тело функции.
```

<a id="sym-206870"></a>

## UAnimToTextureBPLibrary::AnimationToTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 33 · function

```
bool UAnimToTextureBPLibrary::AnimationToTexture(UAnimToTextureDataAsset * DataAsset)
```

AST · строки 33–357

```
35 Если (!DataAsset)
37   Возвращает false
41 Объявляет — int32 SocketIndex = INDEX_NONE;
42 Объявляет — TArray<FAnimToTextureAnimSequenceInfo> AnimSequences;
43 Если (!CheckDataAsset(DataAsset, SocketIndex, AnimSequences))
45   Возвращает false
49 Вызывает DataAsset->ResetInfo()
55 Объявляет — FSourceMeshToDriverMesh Mapping;
57 Объявляет — FScopedSlowTask ProgressBar(1.f, LOCTEXT("ProcessingMapping", "Processing StaticMesh -> SkeletalMesh Mapping ..."), true /*Enabled*/);
58 Вызывает ProgressBar.MakeDialog(false /*bShowCancelButton*/, false /*bAllowInPIE*/)
60 Вызывает Mapping.Update(DataAsset->GetStaticMesh(), DataAsset->StaticLODIndex, DataAsset->GetSkeletalMesh(), DataAsset->SkeletalLODIndex, DataAsset->NumDriverTriangles, DataAsset->Sigma)
65 Объявляет — const int32 NumVertices = Mapping.GetNumSourceVertices();
66 Если (!NumVertices)
68   Возвращает false
74 Объявляет — TArray<FVector3f> BoneRefPositions;
75 Объявляет — TArray<FVector4f> BoneRefRotations;
76 Объявляет — TArray<FVector3f> BonePositions;
77 Объявляет — TArray<FVector4f> BoneRotations;
79 Если (DataAsset->Mode == EAnimToTextureMode::Bone)
82   Записывает в DataAsset->NumBones значение GetRefBonePositionsAndRotations(DataAsset->GetSkeletalMesh(), BoneRefPositions, BoneRefRotations)
87   Вызывает BonePositions.Append(BoneRefPositions)
88   Вызывает BoneRotations.Append(BoneRefRotations)
94 Вызывает check(GEditor)
95 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
96 Вызывает check(World)
98 Объявляет — AActor* Actor = World->SpawnActor<AActor>();
99 Вызывает check(Actor)
102 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = NewObject<USkeletalMeshComponent>(Actor);
103 Вызывает check(SkeletalMeshComponent)
104 Вызывает SkeletalMeshComponent->SetSkeletalMesh(DataAsset->GetSkeletalMesh())
105 Вызывает SkeletalMeshComponent->SetForcedLOD(1)
106 Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
107 Вызывает SkeletalMeshComponent->SetUpdateAnimationInEditor(true)
108 Записывает в SkeletalMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
109 Вызывает SkeletalMeshComponent->RegisterComponent()
114 Объявляет — TArray<FVector3f> VertexDeltas;
115 Объявляет — TArray<FVector3f> VertexNormals;
119 Цикл — for (int32 AnimSequenceIndex = 0; AnimSequenceIndex < AnimSequences.Num(); AnimSequenceIndex++)
121   Объявляет — const FAnimToTextureAnimSequenceInfo& AnimSequenceInfo = AnimSequences[AnimSequenceIndex];
124   Объявляет — UAnimSequence* AnimSequence = AnimSequenceInfo.AnimSequence;
125   Вызывает SkeletalMeshComponent->SetAnimation(AnimSequence)
128   Объявляет — int32 AnimStartFrame;
129   Объявляет — int32 AnimEndFrame;
130   Объявляет — const int32 AnimNumFrames = GetAnimationFrameRange(AnimSequenceInfo, AnimStartFrame, AnimEndFrame);
131   Объявляет — const float AnimStartTime = AnimSequence->GetTimeAtFrame(AnimStartFrame);
133   Объявляет — int32 SampleIndex = 0;
134   Объявляет — const float SampleInterval = 1.f / DataAsset->SampleRate;
137   Объявляет — FFormatNamedArguments Args;
138   Вызывает Args.Add(TEXT("AnimSequenceIndex"), AnimSequenceIndex+1)
139   Вызывает Args.Add(TEXT("NumAnimSequences"), AnimSequences.Num())
140   Вызывает Args.Add(TEXT("AnimSequence"), FText::FromString(*AnimSequence->GetFName().ToString()))
141   Объявляет — FScopedSlowTask AnimProgressBar(AnimNumFrames, FText::Format(LOCTEXT("ProcessingAnimSequence", "Processing AnimSequence: {AnimSequence} [{AnimSequenceIndex}/{NumAnimSequences}]"), Args), true /*Enabled*/);
142   Вызывает AnimProgressBar.MakeDialog(false /*bShowCancelButton*/, false /*bAllowInPIE*/)
144   Цикл с условием — while (SampleIndex < AnimNumFrames)
146     Вызывает AnimProgressBar.EnterProgressFrame()
148     Объявляет — const float DeltaTime = (float)SampleIndex * SampleInterval;
149     Объявляет — const float Time = AnimStartTime + DeltaTime;
150     Операция — SampleIndex++
153     Вызывает SkeletalMeshComponent->SetPosition(Time)
155     Вызывает SkeletalMeshComponent->TickAnimation(DeltaTime, false/*bNeedsValidRootMotion*/)
156     Вызывает SkeletalMeshComponent->RefreshBoneTransforms(nullptr /*TickFunction*/)
161     Если (DataAsset->Mode == EAnimToTextureMode::Vertex)
163       Объявляет — TArray<FVector3f> VertexFrameDeltas;
164       Объявляет — TArray<FVector3f> VertexFrameNormals;
166       Вызывает GetVertexDeltasAndNormals(SkeletalMeshComponent, DataAsset->SkeletalLODIndex, Mapping, DataAsset->RootTransform, VertexFrameDeltas, VertexFrameNormals)
170       Вызывает VertexDeltas.Append(VertexFrameDeltas)
171       Вызывает VertexNormals.Append(VertexFrameNormals)
177     Иначе
177       Если (DataAsset->Mode == EAnimToTextureMode::Bone)
179         Объявляет — TArray<FVector3f> BoneFramePositions;
180         Объявляет — TArray<FVector4f> BoneFrameRotations;
182         Вызывает GetBonePositionsAndRotations(SkeletalMeshComponent, BoneRefPositions, BoneFramePositions, BoneFrameRotations)
185         Вызывает BonePositions.Append(BoneFramePositions)
186         Вызывает BoneRotations.Append(BoneFrameRotations)
192   Объявляет — FAnimToTextureAnimInfo AnimInfo;
193   Записывает в AnimInfo.StartFrame значение DataAsset->NumFrames
194   Записывает в AnimInfo.EndFrame значение DataAsset->NumFrames + AnimNumFrames - 1
195   Вызывает DataAsset->Animations.Add(AnimInfo)
198   Обновляет DataAsset->NumFrames операцией += с AnimNumFrames
203 Вызывает SkeletalMeshComponent->UnregisterComponent()
204 Вызывает SkeletalMeshComponent->DestroyComponent()
205 Вызывает Actor->Destroy()
209 Если (DataAsset->Mode == EAnimToTextureMode::Vertex)
212   Объявляет — int32 Height, Width;
213   Если (!FindBestResolution(DataAsset->NumFrames, NumVertices, Height, Width, DataAsset->VertexRowsPerFrame, DataAsset->MaxHeight, DataAsset->MaxWidth, DataAsset->bEnforcePowerOfTwo))
217     Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Vertex Animation data cannot be fit in a %ix%i texture.", DataAsset->MaxHeight, DataAsset->MaxWidth)
218     Возвращает false
222   Объявляет — TArray<FVector3f> NormalizedVertexDeltas;
223   Объявляет — TArray<FVector3f> NormalizedVertexNormals;
224   Вызывает NormalizeVertexData( VertexDeltas, VertexNormals, DataAsset->VertexMinBBox, DataAsset->VertexSizeBBox, NormalizedVertexDeltas, NormalizedVertexNormals)
230   Если (DataAsset->Precision == EAnimToTexturePrecision::SixteenBits)
232     Вызывает WriteVectorsToTexture<FVector3f, FHighPrecision>(NormalizedVertexDeltas, DataAsset->NumFrames, DataAsset->VertexRowsPerFrame, Height, Width, DataAsset->GetVertexPositionTexture())
233     Вызывает WriteVectorsToTexture<FVector3f, FHighPrecision>(NormalizedVertexNormals, DataAsset->NumFrames, DataAsset->VertexRowsPerFrame, Height, Width, DataAsset->GetVertexNormalTexture())
235   Иначе
237     Вызывает WriteVectorsToTexture<FVector3f, FLowPrecision>(NormalizedVertexDeltas, DataAsset->NumFrames, DataAsset->VertexRowsPerFrame, Height, Width, DataAsset->GetVertexPositionTexture())
238     Вызывает WriteVectorsToTexture<FVector3f, FLowPrecision>(NormalizedVertexNormals, DataAsset->NumFrames, DataAsset->VertexRowsPerFrame, Height, Width, DataAsset->GetVertexNormalTexture())
242   Вызывает CreateUVChannel(DataAsset->GetStaticMesh(), DataAsset->StaticLODIndex, DataAsset->UVChannel, Height, Width)
245   Вызывает SetBoundsExtensions(DataAsset->GetStaticMesh(), (FVector)DataAsset->VertexMinBBox, (FVector)DataAsset->VertexSizeBBox)
248   Вызывает DataAsset->GetStaticMesh()->PostEditChange()
253 Если (DataAsset->Mode == EAnimToTextureMode::Bone)
256   Объявляет — int32 Height, Width;
261   Если (!FindBestResolution(DataAsset->NumFrames + 1, DataAsset->NumBones, Height, Width, DataAsset->BoneRowsPerFrame, DataAsset->MaxHeight, DataAsset->MaxWidth, DataAsset->bEnforcePowerOfTwo))
265     Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Bone Animation data cannot be fit in a %ix%i texture.", DataAsset->MaxHeight, DataAsset->MaxWidth)
266     Возвращает false
270   Объявляет — TArray<FVector3f> NormalizedBonePositions;
271   Объявляет — TArray<FVector4f> NormalizedBoneRotations;
272   Вызывает NormalizeBoneData( BonePositions, BoneRotations, DataAsset->BoneMinBBox, DataAsset->BoneSizeBBox, NormalizedBonePositions, NormalizedBoneRotations)
278   Если (DataAsset->Precision == EAnimToTexturePrecision::SixteenBits)
280     Вызывает WriteVectorsToTexture<FVector3f, FHighPrecision>(NormalizedBonePositions, DataAsset->NumFrames + 1, DataAsset->BoneRowsPerFrame, Height, Width, DataAsset->GetBonePositionTexture())
281     Вызывает WriteVectorsToTexture<FVector4f, FHighPrecision>(NormalizedBoneRotations, DataAsset->NumFrames + 1, DataAsset->BoneRowsPerFrame, Height, Width, DataAsset->GetBoneRotationTexture())
283   Иначе
285     Вызывает WriteVectorsToTexture<FVector3f, FLowPrecision>(NormalizedBonePositions, DataAsset->NumFrames + 1, DataAsset->BoneRowsPerFrame, Height, Width, DataAsset->GetBonePositionTexture())
286     Вызывает WriteVectorsToTexture<FVector4f, FLowPrecision>(NormalizedBoneRotations, DataAsset->NumFrames + 1, DataAsset->BoneRowsPerFrame, Height, Width, DataAsset->GetBoneRotationTexture())
290   Вызывает SetBoundsExtensions(DataAsset->GetStaticMesh(), (FVector)DataAsset->BoneMinBBox, (FVector)DataAsset->BoneSizeBBox)
298   Если (!FindBestResolution(2, NumVertices, Height, Width, DataAsset->BoneWeightRowsPerFrame, DataAsset->MaxHeight, DataAsset->MaxWidth, DataAsset->bEnforcePowerOfTwo))
302     Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Weights Data cannot be fit in a %ix%i texture.", DataAsset->MaxHeight, DataAsset->MaxWidth)
303     Возвращает false
306   Объявляет — TArray<TVertexSkinWeight<4>> SkinWeights;
309   Если (SocketIndex == INDEX_NONE)
312     Объявляет — TArray<VertexSkinWeightMax> StaticMeshSkinWeights;
313     Вызывает Mapping.ProjectSkinWeights(StaticMeshSkinWeights)
316     Вызывает ReduceSkinWeights(StaticMeshSkinWeights, SkinWeights)
319   Иначе
322     Вызывает SkinWeights.SetNumUninitialized(NumVertices)
323     Перебор — for (TVertexSkinWeight<4>& SkinWeight : SkinWeights)
325       Записывает в SkinWeight.BoneWeights значение TStaticArray<uint8, 4>(InPlace, 255)
326       Записывает в SkinWeight.MeshBoneIndices значение TStaticArray<uint16, 4>(InPlace, SocketIndex)
331   Если (DataAsset->Precision == EAnimToTexturePrecision::SixteenBits)
333     Вызывает WriteSkinWeightsToTexture<FHighPrecision>(SkinWeights, DataAsset->NumBones, DataAsset->BoneWeightRowsPerFrame, Height, Width, DataAsset->GetBoneWeightTexture())
336   Иначе
338     Вызывает WriteSkinWeightsToTexture<FLowPrecision>(SkinWeights, DataAsset->NumBones, DataAsset->BoneWeightRowsPerFrame, Height, Width, DataAsset->GetBoneWeightTexture())
343   Вызывает CreateUVChannel(DataAsset->GetStaticMesh(), DataAsset->StaticLODIndex, DataAsset->UVChannel, Height, Width)
347   Вызывает DataAsset->GetStaticMesh()->PostEditChange()
353 Вызывает DataAsset->MarkPackageDirty()
356 Возвращает true
```

<a id="sym-206871"></a>

## UAnimToTextureBPLibrary::CheckDataAsset

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 360 · function

```
bool UAnimToTextureBPLibrary::CheckDataAsset(const UAnimToTextureDataAsset * DataAsset,int32 & OutSocketIndex,TArray<FAnimToTextureAnimSequenceInfo> & OutAnimSequences)
```

AST · строки 360–474

```
364 Если (!DataAsset->GetStaticMesh())
366   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid StaticMesh")
367   Возвращает false
371 Если (!DataAsset->GetSkeletalMesh())
373   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid SkeletalMesh")
374   Возвращает false
378 Если (!DataAsset->GetSkeletalMesh()->GetSkeleton())
380   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid SkeletalMesh. No valid Skeleton found")
381   Возвращает false
385 Если (!DataAsset->GetStaticMesh()->IsSourceModelValid(DataAsset->StaticLODIndex))
387   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid StaticMesh LOD Index: %i", DataAsset->StaticLODIndex)
388   Возвращает false
392 Если (!DataAsset->GetSkeletalMesh()->IsValidLODIndex(DataAsset->SkeletalLODIndex))
394   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid SkeletalMesh LOD Index: %i", DataAsset->SkeletalLODIndex)
395   Возвращает false
399 Записывает в OutSocketIndex значение INDEX_NONE
400 Если (DataAsset->AttachToSocket.IsValid() && !DataAsset->AttachToSocket.IsNone())
403   Объявляет — TArray<FName> BoneNames;
404   Вызывает GetBoneNames(DataAsset->GetSkeletalMesh(), BoneNames)
407   Если (!BoneNames.Find(DataAsset->AttachToSocket, OutSocketIndex))
409     Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Socket: %ls not found in Raw Bone List", *DataAsset->AttachToSocket.ToString())
410     Возвращает false
412   Иначе
419 Объявляет — const FStaticMeshSourceModel& SourceModel = DataAsset->GetStaticMesh()->GetSourceModel(DataAsset->StaticLODIndex);
420 Если (SourceModel.BuildSettings.bGenerateLightmapUVs && SourceModel.BuildSettings.DstLightmapIndex == DataAsset->UVChannel)
423   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid StaticMesh UVChannel: %i. Already used by LightMap", DataAsset->UVChannel)
424   Возвращает false
428 Объявляет — const int32 NumBones = GetNumBones(DataAsset->GetSkeletalMesh());
429 Если (DataAsset->Precision == EAnimToTexturePrecision::EightBits && NumBones > 256)
432   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Too many Bones: %i. There is a maximum of 256 bones for 8bit Precision", NumBones)
433   Возвращает false
437 Вызывает OutAnimSequences.Reset()
438 Перебор — for (const FAnimToTextureAnimSequenceInfo& AnimSequenceInfo : DataAsset->AnimSequences)
440   Объявляет — const UAnimSequence* AnimSequence = AnimSequenceInfo.AnimSequence;
442   Если (AnimSequenceInfo.bEnabled && AnimSequence)
445     Если (!DataAsset->GetSkeletalMesh()->GetSkeleton()->IsCompatibleForEditor(AnimSequence->GetSkeleton()))
447       Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid AnimSequence: %ls for given SkeletalMesh: %ls", *AnimSequence->GetFName().ToString(), *DataAsset->GetSkeletalMesh()->GetFName().ToString())
448       Возвращает false
452     Если (AnimSequenceInfo.bUseCustomRange && (AnimSequenceInfo.StartFrame < 0 || AnimSequenceInfo.EndFrame > AnimSequence->GetNumberOfSampledKeys() - 1 || AnimSequenceInfo.EndFrame - AnimSequenceInfo.StartFrame < 0))
457       Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid CustomRange for AnimSequence: %ls", *AnimSequence->GetName())
458       Возвращает false
462     Вызывает OutAnimSequences.Add(AnimSequenceInfo)
466 Если (!OutAnimSequences.Num())
468   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "No valid AnimSequences found")
469   Возвращает false
473 Возвращает true
```

<a id="sym-206872"></a>

## UAnimToTextureBPLibrary::GetAnimationFrameRange

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 476 · function

```
int32 UAnimToTextureBPLibrary::GetAnimationFrameRange(const FAnimToTextureAnimSequenceInfo & Animation,int32 & OutStartFrame,int32 & OutEndFrame)
```

AST · строки 476–498

```
478 Если (!Animation.AnimSequence)
480   Возвращает INDEX_NONE
484 Если (!Animation.bUseCustomRange)
486   Записывает в OutStartFrame значение 0
487   Записывает в OutEndFrame значение Animation.AnimSequence->GetNumberOfSampledKeys() - 1
490 Иначе
492   Записывает в OutStartFrame значение Animation.StartFrame
493   Записывает в OutEndFrame значение Animation.EndFrame
497 Возвращает OutEndFrame - OutStartFrame + 1
```

<a id="sym-206873"></a>

## UAnimToTextureBPLibrary::GetVertexDeltasAndNormals

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 501 · function

```
void UAnimToTextureBPLibrary::GetVertexDeltasAndNormals(const USkeletalMeshComponent * SkeletalMeshComponent,const int32 LODIndex,const AnimToTexture_Private::FSourceMeshToDriverMesh & SourceMeshToDriverMesh,const FTransform RootTransform,TArray<FVector3f> & OutVertexDeltas,TArray<FVector3f> & OutVertexNormals)
```

AST · строки 501–541

```
506 Вызывает OutVertexDeltas.Reset()
507 Вызывает OutVertexNormals.Reset()
510 Объявляет — TArray<FVector3f> SkinnedVertices;
511 Вызывает GetSkinnedVertices(SkeletalMeshComponent, LODIndex, SkinnedVertices)
514 Объявляет — TArray<FVector3f> SourceVertices;
515 Объявляет — const int32 NumVertices = SourceMeshToDriverMesh.GetSourceVertices(SourceVertices);
518 Объявляет — TArray<FVector3f> DeformedVertices;
519 Объявляет — TArray<FVector3f> DeformedNormals;
520 Вызывает SourceMeshToDriverMesh.DeformVerticesAndNormals(SkinnedVertices, DeformedVertices, DeformedNormals)
523 Вызывает check(DeformedVertices.Num() == NumVertices && DeformedNormals.Num() == NumVertices)
524 Вызывает OutVertexDeltas.SetNumUninitialized(NumVertices)
525 Вызывает OutVertexNormals.SetNumUninitialized(NumVertices)
528 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; VertexIndex++)
530   Объявляет — const FVector3f& SourceVertex = SourceVertices[VertexIndex];
531   Объявляет — const FVector3f& DeformedVertex = DeformedVertices[VertexIndex];
532   Объявляет — const FVector3f& DeformedNormal = DeformedNormals[VertexIndex];
535   Объявляет — const FVector3f TransformedVertexDelta = ((FVector3f)RootTransform.TransformPosition((FVector)DeformedVertex)) - SourceVertex;
536   Объявляет — const FVector3f TransformedVertexNormal = (FVector3f)RootTransform.TransformVector((FVector)DeformedNormal);
538   Записывает в OutVertexDeltas[VertexIndex] значение TransformedVertexDelta
539   Записывает в OutVertexNormals[VertexIndex] значение TransformedVertexNormal
```

<a id="sym-206874"></a>

## UAnimToTextureBPLibrary::GetRefBonePositionsAndRotations

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 544 · function

```
int32 UAnimToTextureBPLibrary::GetRefBonePositionsAndRotations(const USkeletalMesh * SkeletalMesh,TArray<FVector3f> & OutBoneRefPositions,TArray<FVector4f> & OutBoneRefRotations)
```

AST · строки 544–561

```
547 Вызывает check(SkeletalMesh)
549 Вызывает OutBoneRefPositions.Reset()
550 Вызывает OutBoneRefRotations.Reset()
553 Объявляет — const int32 NumBones = GetNumBones(SkeletalMesh);
556 Объявляет — TArray<FTransform> RefBoneTransforms;
557 Вызывает GetRefBoneTransforms(SkeletalMesh, RefBoneTransforms)
558 Вызывает DecomposeTransformations(RefBoneTransforms, OutBoneRefPositions, OutBoneRefRotations)
560 Возвращает NumBones
```

<a id="sym-206875"></a>

## UAnimToTextureBPLibrary::GetBonePositionsAndRotations

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 564 · function

```
int32 UAnimToTextureBPLibrary::GetBonePositionsAndRotations(const USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FVector3f> & BoneRefPositions,TArray<FVector3f> & BonePositions,TArray<FVector4f> & BoneRotations)
```

AST · строки 564–613

```
567 Вызывает check(SkeletalMeshComponent)
569 Вызывает BonePositions.Reset()
570 Вызывает BoneRotations.Reset()
574 Объявляет — TArray<FMatrix44f> RefToLocals;
575 Вызывает SkeletalMeshComponent->CacheRefToLocalMatrices(RefToLocals)
576 Объявляет — const int32 NumBones = RefToLocals.Num();
579 Вызывает check(NumBones == BoneRefPositions.Num())
583 Объявляет — const TArray<FTransform>& CompSpaceTransforms = SkeletalMeshComponent->GetComponentSpaceTransforms();
584 Вызывает check(CompSpaceTransforms.Num() >= RefToLocals.Num())
587 Вызывает BonePositions.SetNumUninitialized(NumBones)
588 Вызывает BoneRotations.SetNumUninitialized(NumBones)
590 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
593   Объявляет — const FTransform& CompSpaceTransform = CompSpaceTransforms[BoneIndex];
594   Объявляет — FVector3f BonePosition;
595   Объявляет — FVector4f BoneRotation;
596   Вызывает DecomposeTransformation(CompSpaceTransform, BonePosition, BoneRotation)
599   Объявляет — const FVector3f Delta = BonePosition - BoneRefPositions[BoneIndex];
602   Объявляет — FVector3f BoneRelativePosition;
603   Объявляет — FVector4f BoneRelativeRotation;
604   Объявляет — const FMatrix RefToLocalMatrix(RefToLocals[BoneIndex]);
605   Объявляет — const FTransform RelativeTransform(RefToLocalMatrix);
606   Вызывает DecomposeTransformation(RelativeTransform, BoneRelativePosition, BoneRelativeRotation)
608   Записывает в BonePositions[BoneIndex] значение Delta
609   Записывает в BoneRotations[BoneIndex] значение BoneRelativeRotation
612 Возвращает NumBones
```

<a id="sym-206876"></a>

## UAnimToTextureBPLibrary::UpdateMaterialInstanceFromDataAsset

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 616 · function

```
void UAnimToTextureBPLibrary::UpdateMaterialInstanceFromDataAsset(const UAnimToTextureDataAsset * DataAsset,UMaterialInstanceConstant * MaterialInstance,const EMaterialParameterAssociation MaterialParameterAssociation)
```

AST · строки 616–743

```
619 Вызывает check(DataAsset)
620 Вызывает check(MaterialInstance)
623 Выбор ветви — switch (DataAsset->UVChannel)
625   Ветка 0
626     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV0, true, MaterialParameterAssociation)
627     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV1, false, MaterialParameterAssociation)
628     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV2, false, MaterialParameterAssociation)
629     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV3, false, MaterialParameterAssociation)
630     Выходит из ближайшего цикла или switch — break;
631   Ветка 1
632     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV0, false, MaterialParameterAssociation)
633     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV1, true, MaterialParameterAssociation)
634     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV2, false, MaterialParameterAssociation)
635     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV3, false, MaterialParameterAssociation)
636     Выходит из ближайшего цикла или switch — break;
637   Ветка 2
638     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV0, false, MaterialParameterAssociation)
639     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV1, false, MaterialParameterAssociation)
640     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV2, true, MaterialParameterAssociation)
641     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV3, false, MaterialParameterAssociation)
642     Выходит из ближайшего цикла или switch — break;
643   Ветка 3
644     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV0, false, MaterialParameterAssociation)
645     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV1, false, MaterialParameterAssociation)
646     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV2, false, MaterialParameterAssociation)
647     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV3, true, MaterialParameterAssociation)
648     Выходит из ближайшего цикла или switch — break;
649   Ветка default
650     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV0, false, MaterialParameterAssociation)
651     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV1, true, MaterialParameterAssociation)
652     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV2, false, MaterialParameterAssociation)
653     Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseUV3, false, MaterialParameterAssociation)
654     Выходит из ближайшего цикла или switch — break;
658 Если (DataAsset->Mode == EAnimToTextureMode::Vertex)
660   Вызывает UMaterialEditingLibrary::SetMaterialInstanceVectorParameterValue(MaterialInstance, AnimToTextureParamNames::MinBBox, FLinearColor(DataAsset->VertexMinBBox), MaterialParameterAssociation)
661   Вызывает UMaterialEditingLibrary::SetMaterialInstanceVectorParameterValue(MaterialInstance, AnimToTextureParamNames::SizeBBox, FLinearColor(DataAsset->VertexSizeBBox), MaterialParameterAssociation)
662   Вызывает UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(MaterialInstance, AnimToTextureParamNames::RowsPerFrame, DataAsset->VertexRowsPerFrame, MaterialParameterAssociation)
663   Вызывает UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(MaterialInstance, AnimToTextureParamNames::VertexPositionTexture, DataAsset->GetVertexPositionTexture(), MaterialParameterAssociation)
664   Вызывает UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(MaterialInstance, AnimToTextureParamNames::VertexNormalTexture, DataAsset->GetVertexNormalTexture(), MaterialParameterAssociation)
668 Иначе
668   Если (DataAsset->Mode == EAnimToTextureMode::Bone)
670     Вызывает UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(MaterialInstance, AnimToTextureParamNames::NumBones, DataAsset->NumBones, MaterialParameterAssociation)
671     Вызывает UMaterialEditingLibrary::SetMaterialInstanceVectorParameterValue(MaterialInstance, AnimToTextureParamNames::MinBBox, FLinearColor(DataAsset->BoneMinBBox), MaterialParameterAssociation)
672     Вызывает UMaterialEditingLibrary::SetMaterialInstanceVectorParameterValue(MaterialInstance, AnimToTextureParamNames::SizeBBox, FLinearColor(DataAsset->BoneSizeBBox), MaterialParameterAssociation)
673     Вызывает UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(MaterialInstance, AnimToTextureParamNames::RowsPerFrame, DataAsset->BoneRowsPerFrame, MaterialParameterAssociation)
674     Вызывает UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(MaterialInstance, AnimToTextureParamNames::BoneWeightRowsPerFrame, DataAsset->BoneWeightRowsPerFrame, MaterialParameterAssociation)
675     Вызывает UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(MaterialInstance, AnimToTextureParamNames::BonePositionTexture, DataAsset->GetBonePositionTexture(), MaterialParameterAssociation)
676     Вызывает UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(MaterialInstance, AnimToTextureParamNames::BoneRotationTexture, DataAsset->GetBoneRotationTexture(), MaterialParameterAssociation)
677     Вызывает UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(MaterialInstance, AnimToTextureParamNames::BoneWeightsTexture, DataAsset->GetBoneWeightTexture(), MaterialParameterAssociation)
680     Выбор ветви — switch (DataAsset->NumBoneInfluences)
682       Ветка EAnimToTextureNumBoneInfluences::One
683         Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseTwoInfluences, false, MaterialParameterAssociation)
684         Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseFourInfluences, false, MaterialParameterAssociation)
685         Выходит из ближайшего цикла или switch — break;
686       Ветка EAnimToTextureNumBoneInfluences::Two
687         Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseTwoInfluences, true, MaterialParameterAssociation)
688         Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseFourInfluences, false, MaterialParameterAssociation)
689         Выходит из ближайшего цикла или switch — break;
690       Ветка EAnimToTextureNumBoneInfluences::Four
691         Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseTwoInfluences, false, MaterialParameterAssociation)
692         Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::UseFourInfluences, true, MaterialParameterAssociation)
693         Выходит из ближайшего цикла или switch — break;
698 Вызывает UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(MaterialInstance, AnimToTextureParamNames::AutoPlay, DataAsset->bAutoPlay, MaterialParameterAssociation)
699 Если (DataAsset->bAutoPlay)
701   Если (DataAsset->Animations.IsValidIndex(DataAsset->AnimationIndex))
703     Вызывает UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(MaterialInstance, AnimToTextureParamNames::StartFrame, DataAsset->Animations[DataAsset->AnimationIndex].StartFrame, MaterialParameterAssociation)
704     Вызывает UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(MaterialInstance, AnimToTextureParamNames::EndFrame, DataAsset->Animations[DataAsset->AnimationIndex].EndFrame, MaterialParameterAssociation)
706   Иначе
708     Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid AnimationIndex: %i", DataAsset->AnimationIndex)
711 Иначе
713   Если (DataAsset->Frame >= 0 && DataAsset->Frame < DataAsset->NumFrames)
715     Вызывает UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(MaterialInstance, AnimToTextureParamNames::Frame, DataAsset->Frame, MaterialParameterAssociation)
717   Иначе
719     Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Frame out of range: %i", DataAsset->Frame)
724 Вызывает UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(MaterialInstance, AnimToTextureParamNames::NumFrames, DataAsset->NumFrames, MaterialParameterAssociation)
727 Вызывает UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(MaterialInstance, AnimToTextureParamNames::SampleRate, DataAsset->SampleRate, MaterialParameterAssociation)
730 Вызывает UMaterialEditingLibrary::UpdateMaterialInstance(MaterialInstance)
733 Вызывает UMaterialEditingLibrary::RebuildMaterialInstanceEditors(MaterialInstance->GetMaterial())
736 Если (UStaticMesh* StaticMesh = DataAsset->GetStaticMesh())
738   Записывает в MaterialInstance->PreviewMesh значение FSoftObjectPath(StaticMesh)
741 Вызывает MaterialInstance->MarkPackageDirty()
```

<a id="sym-206877"></a>

## UAnimToTextureBPLibrary::SetLightMapIndex

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 745 · function

```
bool UAnimToTextureBPLibrary::SetLightMapIndex(UStaticMesh * StaticMesh,const int32 LODIndex,const int32 LightmapIndex,bool bGenerateLightmapUVs)
```

AST · строки 745–774

```
747 Вызывает check(StaticMesh)
749 Если (!StaticMesh->IsSourceModelValid(LODIndex))
751   Возвращает false
754 Цикл — for (int32 Index=0; Index < LightmapIndex; Index++)
756   Если (LightmapIndex > StaticMesh->GetNumUVChannels(LODIndex))
758     Вызывает StaticMesh->AddUVChannel(LODIndex)
763 Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(LODIndex);
764 Записывает в SourceModel.BuildSettings.bGenerateLightmapUVs значение bGenerateLightmapUVs
765 Записывает в SourceModel.BuildSettings.DstLightmapIndex значение LightmapIndex
766 Вызывает StaticMesh->SetLightMapCoordinateIndex(LightmapIndex)
769 Вызывает StaticMesh->Build(false)
770 Вызывает StaticMesh->PostEditChange()
771 Вызывает StaticMesh->MarkPackageDirty()
773 Возвращает true
```

<a id="sym-206878"></a>

## UAnimToTextureBPLibrary::ConvertSkeletalMeshToStaticMesh

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 777 · function

```
UStaticMesh * UAnimToTextureBPLibrary::ConvertSkeletalMeshToStaticMesh(USkeletalMesh * SkeletalMesh,const FString PackageName,const int32 LODIndex)
```

AST · строки 777–888

```
779 Вызывает check(SkeletalMesh)
781 Если (PackageName.IsEmpty() || !FPackageName::IsValidObjectPath(PackageName))
783   Возвращает nullptr
786 Если (!SkeletalMesh->IsValidLODIndex(LODIndex))
788   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid LODIndex: %i", LODIndex)
789   Возвращает nullptr
793 Вызывает check(GEditor)
794 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
795 Вызывает check(World)
796 Объявляет — AActor* Actor = World->SpawnActor<AActor>();
797 Вызывает check(Actor)
800 Объявляет — USkeletalMeshComponent* MeshComponent = NewObject<USkeletalMeshComponent>(Actor);
801 Вызывает MeshComponent->RegisterComponent()
802 Вызывает MeshComponent->SetSkeletalMesh(SkeletalMesh)
803 Объявляет — TArray<UMeshComponent*> MeshComponents = { MeshComponent };
805 Объявляет — UStaticMesh* OutStaticMesh = nullptr;
806 Объявляет — bool bGeneratedCorrectly = true;
809 Если (!FPackageName::DoesPackageExist(PackageName))
811   Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
812   Записывает в OutStaticMesh значение MeshUtilities.ConvertMeshesToStaticMesh(MeshComponents, FTransform::Identity, PackageName)
815 Иначе
818   Записывает в OutStaticMesh значение LoadObject<UStaticMesh>(nullptr, *PackageName)
821 Если (OutStaticMesh)
825   Объявляет — UPackage* TransientPackage = GetTransientPackage();
828   Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
829   Объявляет — UStaticMesh* TempMesh = MeshUtilities.ConvertMeshesToStaticMesh(MeshComponents, FTransform::Identity, TransientPackage->GetPathName());
832   Вызывает TempMesh->SetFlags(RF_Transactional)
835   Если (LODIndex < 0)
837     Объявляет — const int32 NumSourceModels = TempMesh->GetNumSourceModels();
838     Вызывает OutStaticMesh->SetNumSourceModels(NumSourceModels)
840     Цикл — for (int32 Index = 0; Index < NumSourceModels; ++Index)
843       Объявляет — FRawMesh RawMesh;
844       Вызывает TempMesh->GetSourceModel(Index).LoadRawMesh(RawMesh)
847       Вызывает OutStaticMesh->GetSourceModel(Index).SaveRawMesh(RawMesh)
848     Операция — ;
852   Иначе
854     Если (LODIndex >= TempMesh->GetNumSourceModels())
856       Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid Source Model Index: %i", LODIndex)
857       Записывает в bGeneratedCorrectly значение false
859     Иначе
861       Вызывает OutStaticMesh->SetNumSourceModels(1)
864       Объявляет — FRawMesh RawMesh;
865       Вызывает TempMesh->GetSourceModel(LODIndex).LoadRawMesh(RawMesh)
868       Вызывает OutStaticMesh->GetSourceModel(0).SaveRawMesh(RawMesh)
873   Объявляет — const TArray<FStaticMaterial>& Materials = TempMesh->GetStaticMaterials();
874   Вызывает OutStaticMesh->SetStaticMaterials(Materials)
877   Объявляет — TArray<FText> OutErrors;
878   Вызывает OutStaticMesh->Build(true, &OutErrors)
879   Вызывает OutStaticMesh->MarkPackageDirty()
883 Вызывает MeshComponent->UnregisterComponent()
884 Вызывает MeshComponent->DestroyComponent()
885 Вызывает Actor->Destroy()
887 Возвращает bGeneratedCorrectly ? OutStaticMesh : nullptr
```

<a id="sym-206879"></a>

## UAnimToTextureBPLibrary::NormalizeVertexData

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 891 · function

```
void UAnimToTextureBPLibrary::NormalizeVertexData(const TArray<FVector3f> & Deltas,const TArray<FVector3f> & Normals,FVector3f & OutMinBBox,FVector3f & OutSizeBBox,TArray<FVector3f> & OutNormalizedDeltas,TArray<FVector3f> & OutNormalizedNormals)
```

AST · строки 891–944

```
896 Вызывает check(Deltas.Num() == Normals.Num())
901 Записывает в OutMinBBox значение { TNumericLimits<float>::Max(), TNumericLimits<float>::Max(), TNumericLimits<float>::Max() }
902 Объявляет — FVector3f MaxBBox = { TNumericLimits<float>::Min(), TNumericLimits<float>::Min(), TNumericLimits<float>::Min() };
904 Перебор — for (const FVector3f& Delta: Deltas)
907   Записывает в OutMinBBox.X значение FMath::Min(Delta.X, OutMinBBox.X)
908   Записывает в OutMinBBox.Y значение FMath::Min(Delta.Y, OutMinBBox.Y)
909   Записывает в OutMinBBox.Z значение FMath::Min(Delta.Z, OutMinBBox.Z)
911   Записывает в MaxBBox.X значение FMath::Max(Delta.X, MaxBBox.X)
912   Записывает в MaxBBox.Y значение FMath::Max(Delta.Y, MaxBBox.Y)
913   Записывает в MaxBBox.Z значение FMath::Max(Delta.Z, MaxBBox.Z)
916 Записывает в OutSizeBBox значение MaxBBox - OutMinBBox
923 Объявляет — const FVector3f NormFactor = { 1.f / static_cast<float>(OutSizeBBox.X), 1.f / static_cast<float>(OutSizeBBox.Y), 1.f / static_cast<float>(OutSizeBBox.Z) };
928 Вызывает OutNormalizedDeltas.SetNumUninitialized(Deltas.Num())
929 Цикл — for (int32 Index = 0; Index < Deltas.Num(); ++Index)
931   Записывает в OutNormalizedDeltas[Index] значение (Deltas[Index] - OutMinBBox) * NormFactor
938 Вызывает OutNormalizedNormals.SetNumUninitialized(Normals.Num())
939 Цикл — for (int32 Index = 0; Index < Normals.Num(); ++Index)
941   Записывает в OutNormalizedNormals[Index] значение (Normals[Index].GetSafeNormal() + FVector3f::OneVector) * 0.5f
```

<a id="sym-206880"></a>

## UAnimToTextureBPLibrary::NormalizeBoneData

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 946 · function

```
void UAnimToTextureBPLibrary::NormalizeBoneData(const TArray<FVector3f> & Positions,const TArray<FVector4f> & Rotations,FVector3f & OutMinBBox,FVector3f & OutSizeBBox,TArray<FVector3f> & OutNormalizedPositions,TArray<FVector4f> & OutNormalizedRotations)
```

AST · строки 946–1001

```
951 Вызывает check(Positions.Num() == Rotations.Num())
956 Записывает в OutMinBBox значение { TNumericLimits<float>::Max(), TNumericLimits<float>::Max(), TNumericLimits<float>::Max() }
957 Объявляет — FVector3f MaxBBox = { TNumericLimits<float>::Min(), TNumericLimits<float>::Min(), TNumericLimits<float>::Min() };
959 Перебор — for (const FVector3f& Position : Positions)
962   Записывает в OutMinBBox.X значение FMath::Min(Position.X, OutMinBBox.X)
963   Записывает в OutMinBBox.Y значение FMath::Min(Position.Y, OutMinBBox.Y)
964   Записывает в OutMinBBox.Z значение FMath::Min(Position.Z, OutMinBBox.Z)
966   Записывает в MaxBBox.X значение FMath::Max(Position.X, MaxBBox.X)
967   Записывает в MaxBBox.Y значение FMath::Max(Position.Y, MaxBBox.Y)
968   Записывает в MaxBBox.Z значение FMath::Max(Position.Z, MaxBBox.Z)
971 Записывает в OutSizeBBox значение MaxBBox - OutMinBBox
978 Объявляет — const FVector3f NormFactor = { 1.f / static_cast<float>(OutSizeBBox.X), 1.f / static_cast<float>(OutSizeBBox.Y), 1.f / static_cast<float>(OutSizeBBox.Z) };
983 Вызывает OutNormalizedPositions.SetNumUninitialized(Positions.Num())
984 Цикл — for (int32 Index = 0; Index < Positions.Num(); ++Index)
986   Записывает в OutNormalizedPositions[Index] значение (Positions[Index] - OutMinBBox) * NormFactor
992 Вызывает OutNormalizedRotations.SetNumUninitialized(Rotations.Num())
993 Цикл — for (int32 Index = 0; Index < Rotations.Num(); ++Index)
995   Объявляет — const FVector4f Axis = Rotations[Index];
996   Объявляет — const float Angle = Rotations[Index].W;
998   Записывает в OutNormalizedRotations[Index] значение (Axis.GetSafeNormal() + FVector3f::OneVector) * 0.5f
999   Записывает в OutNormalizedRotations[Index].W значение Angle / (PI * 2.f)
```

<a id="sym-206881"></a>

## UAnimToTextureBPLibrary::CreateUVChannel

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 1003 · function

```
bool UAnimToTextureBPLibrary::CreateUVChannel(UStaticMesh * StaticMesh,const int32 LODIndex,const int32 UVChannelIndex,const int32 Height,const int32 Width)
```

AST · строки 1003–1063

```
1007 Вызывает check(StaticMesh)
1009 Если (!StaticMesh->IsSourceModelValid(LODIndex))
1011   Возвращает false
1017 Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LODIndex);
1018 Вызывает check(MeshDescription)
1021 Если (UVChannelIndex == StaticMesh->GetNumUVChannels(LODIndex))
1023   Если (!StaticMesh->InsertUVChannel(LODIndex, UVChannelIndex))
1025     Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Unable to Add UVChannel")
1026     Возвращает false
1029 Иначе
1029   Если (UVChannelIndex > StaticMesh->GetNumUVChannels(LODIndex))
1031     Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "UVChannel: %i Out of Range. Number of existing UVChannels: %i", UVChannelIndex, StaticMesh->GetNumUVChannels(LODIndex))
1032     Возвращает false
1037 Объявляет — TMap<FVertexInstanceID, FVector2D> TexCoords;
1039 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
1041   Объявляет — const FVertexID VertexID = MeshDescription->GetVertexInstanceVertex(VertexInstanceID);
1042   Объявляет — const int32 VertexIndex = VertexID.GetValue();
1044   Объявляет — float U = (0.5f / (float)Width) + (VertexIndex % Width) / (float)Width;
1045   Объявляет — float V = (0.5f / (float)Height) + (VertexIndex / Width) / (float)Height;
1047   Вызывает TexCoords.Add(VertexInstanceID, FVector2D(U, V))
1051 Вызывает SetFullPrecisionUVs(StaticMesh, LODIndex, true)
1054 Если (StaticMesh->SetUVChannel(LODIndex, UVChannelIndex, TexCoords))
1056   Возвращает true
1058 Иначе
1060   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Unable to Set UVChannel: %i. TexCoords: %i", UVChannelIndex, TexCoords.Num())
1061   Возвращает false
```

<a id="sym-206882"></a>

## UAnimToTextureBPLibrary::FindBestResolution

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 1065 · function

```
bool UAnimToTextureBPLibrary::FindBestResolution(const int32 NumFrames,const int32 NumElements,int32 & OutHeight,int32 & OutWidth,int32 & OutRowsPerFrame,const int32 MaxHeight,const int32 MaxWidth,bool bEnforcePowerOfTwo)
```

AST · строки 1065–1095

```
1070 Если (bEnforcePowerOfTwo)
1072   Записывает в OutWidth значение 2
1073   Цикл с условием — while (OutWidth < NumElements && OutWidth < MaxWidth)
1075     Обновляет OutWidth операцией *= с 2
1077   Записывает в OutRowsPerFrame значение FMath::CeilToInt(NumElements / (float)OutWidth)
1079   Объявляет — const int32 TargetHeight = NumFrames * OutRowsPerFrame;
1080   Записывает в OutHeight значение 2
1081   Цикл с условием — while (OutHeight < TargetHeight)
1083     Обновляет OutHeight операцией *= с 2
1086 Иначе
1088   Записывает в OutRowsPerFrame значение FMath::CeilToInt(NumElements / (float)MaxWidth)
1089   Записывает в OutWidth значение FMath::CeilToInt(NumElements / (float)OutRowsPerFrame)
1090   Записывает в OutHeight значение NumFrames * OutRowsPerFrame
1093 Объявляет — const bool bValidResolution = OutWidth <= MaxWidth && OutHeight <= MaxHeight;
1094 Возвращает bValidResolution
```

<a id="sym-206883"></a>

## UAnimToTextureBPLibrary::SetFullPrecisionUVs

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 1097 · function

```
void UAnimToTextureBPLibrary::SetFullPrecisionUVs(UStaticMesh * StaticMesh,int32 LODIndex,bool bFullPrecision)
```

AST · строки 1097–1106

```
1099 Вызывает check(StaticMesh)
1101 Если (StaticMesh->IsSourceModelValid(LODIndex))
1103   Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(LODIndex);
1104   Записывает в SourceModel.BuildSettings.bUseFullPrecisionUVs значение bFullPrecision
```

<a id="sym-206884"></a>

## UAnimToTextureBPLibrary::SetBoundsExtensions

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureBPLibrary.cpp, строка 1108 · function

```
void UAnimToTextureBPLibrary::SetBoundsExtensions(UStaticMesh * StaticMesh,const FVector & MinBBox,const FVector & SizeBBox)
```

AST · строки 1108–1147

```
1110 Вызывает check(StaticMesh)
1113 Объявляет — const FVector MaxBBox = SizeBBox + MinBBox;
1116 Объявляет — const FVector PositiveBoundsExtension = StaticMesh->GetPositiveBoundsExtension();
1117 Объявляет — const FVector NegativeBoundsExtension = StaticMesh->GetNegativeBoundsExtension();
1120 Объявляет — FBox BoundingBox = StaticMesh->GetBoundingBox();
1123 Обновляет BoundingBox.Max операцией -= с PositiveBoundsExtension
1124 Обновляет BoundingBox.Min операцией += с NegativeBoundsExtension
1127 Объявляет — FVector NewMaxBBox( FMath::Max(BoundingBox.Max.X, MaxBBox.X), FMath::Max(BoundingBox.Max.Y, MaxBBox.Y), FMath::Max(BoundingBox.Max.Z, MaxBBox.Z) );
1133 Объявляет — FVector NewMinBBox( FMath::Min(BoundingBox.Min.X, MinBBox.X), FMath::Min(BoundingBox.Min.Y, MinBBox.Y), FMath::Min(BoundingBox.Min.Z, MinBBox.Z) );
1140 Объявляет — FVector NewPositiveBoundsExtension = NewMaxBBox - BoundingBox.Max;
1141 Объявляет — FVector NewNegativeBoundsExtension = BoundingBox.Min - NewMinBBox;
1144 Вызывает StaticMesh->SetPositiveBoundsExtension(NewPositiveBoundsExtension)
1145 Вызывает StaticMesh->SetNegativeBoundsExtension(NewNegativeBoundsExtension)
1146 Вызывает StaticMesh->CalculateExtendedBounds()
```

<a id="sym-206885"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureEditorModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimToTextureEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-206886"></a>

## FAnimToTextureEditorModule::StartupModule

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureEditorModule.cpp, строка 12 · function

```
void FAnimToTextureEditorModule::StartupModule()
```

AST · строки 12–21

```
15 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
16 Объявляет — FMessageLogInitializationOptions InitOptions;
17 Записывает в InitOptions.bShowFilters значение true
18 Записывает в InitOptions.bShowPages значение false
19 Записывает в InitOptions.bAllowClear значение true
20 Вызывает MessageLogModule.RegisterLogListing("AnimToTextureLog", LOCTEXT("AnimToTextureLog", "AnimToTexture Log"), InitOptions)
```

<a id="sym-206887"></a>

## FAnimToTextureEditorModule::ShutdownModule

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureEditorModule.cpp, строка 23 · function

```
void FAnimToTextureEditorModule::ShutdownModule()
```

AST · строки 23–27

```
25 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
26 Вызывает MessageLogModule.UnregisterLogListing("AnimToTextureLog")
```

<a id="sym-206888"></a>

## AnimToTexture_Private::FSourceVertexData::Update

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureMeshMapping.cpp, строка 8 · function

```
void AnimToTexture_Private::FSourceVertexData::Update(const FVector3f & SourceVertex,const TArray<FVector3f> & DriverVertices,const TArray<FIntVector3> & DriverTriangles,const TArray<VertexSkinWeightMax> & DriverSkinWeights,const int32 NumDrivers,const float Sigma)
```

AST · строки 8–84

```
12 Объявляет — const int32 NumDriverTriangles = DriverTriangles.Num();
13 Объявляет — const int32 NDriverTriangles = FMath::Clamp(NumDrivers, 1, NumDriverTriangles);
16 Объявляет — TArray<TPair<float, int32>> SortedDistances;
17 Объявляет — TArray<FVector3f> ClosestPoints;
19 Вызывает SortedDistances.SetNumUninitialized(NumDriverTriangles)
20 Вызывает ClosestPoints.SetNumUninitialized(NumDriverTriangles)
22 Цикл — for (int32 DriverTriangleIndex = 0; DriverTriangleIndex < NumDriverTriangles; DriverTriangleIndex++)
24   Объявляет — const FIntVector3& DriverTriangle = DriverTriangles[DriverTriangleIndex];
25   Объявляет — const FVector3f& A = DriverVertices[DriverTriangle.X];
26   Объявляет — const FVector3f& B = DriverVertices[DriverTriangle.Y];
27   Объявляет — const FVector3f& C = DriverVertices[DriverTriangle.Z];
30   Записывает в ClosestPoints[DriverTriangleIndex] значение FindClosestPointToTriangle(SourceVertex, A, B, C)
33   Объявляет — const float Distance = FVector3f::Distance(SourceVertex, ClosestPoints[DriverTriangleIndex]);
34   Записывает в SortedDistances[DriverTriangleIndex] значение TPair<float, int32>(Distance, DriverTriangleIndex)
35 Операция — ;
38 Вызывает SortedDistances.Sort()
42 Объявляет — TArray<float> NWeights;
44 Объявляет — TArray<FVector3f> NClosestPoints;
45 Вызывает NClosestPoints.SetNumUninitialized(NDriverTriangles)
47 Цикл — for (int32 Index = 0; Index < NDriverTriangles; Index++)
49   Объявляет — const int32& DriverTriangleIndex = SortedDistances[Index].Value;
50   Записывает в NClosestPoints[Index] значение ClosestPoints[DriverTriangleIndex]
53 Вызывает AnimToTexture_Private::InverseDistanceWeights(SourceVertex, NClosestPoints, NWeights, Sigma)
56 Вызывает DriverTriangleData.Reserve(NDriverTriangles)
57 Цикл — for (int32 Index = 0; Index < NDriverTriangles; Index++)
59   Объявляет — const int32& DriverTriangleIndex = SortedDistances[Index].Value;
61   Если (NWeights[Index] > UE_KINDA_SMALL_NUMBER)
63     Объявляет — const FVector3f& ClosestPoint = ClosestPoints[DriverTriangleIndex];
64     Объявляет — const FIntVector3& DriverTriangle = DriverTriangles[DriverTriangleIndex];
65     Объявляет — const FVector3f& A = DriverVertices[DriverTriangle.X];
66     Объявляет — const FVector3f& B = DriverVertices[DriverTriangle.Y];
67     Объявляет — const FVector3f& C = DriverVertices[DriverTriangle.Z];
69     Объявляет — FSourceVertexDriverTriangleData TriangleData;
70     Записывает в TriangleData.InverseDistanceWeight значение NWeights[Index]
71     Записывает в TriangleData.Triangle значение DriverTriangle
72     Записывает в TriangleData.BarycentricCoords значение BarycentricCoordinates(ClosestPoint, A, B, C)
73     Записывает в TriangleData.TangentLocalIndex значение GetTriangleTangentLocalIndex(ClosestPoint, A, B, C)
74     Записывает в TriangleData.InvMatrix значение GetTriangleMatrix(ClosestPoint, A, B, C, TriangleData.TangentLocalIndex).Inverse()
77     Объявляет — const TArray<VertexSkinWeightMax> SkinWeights = { DriverSkinWeights[TriangleData.Triangle.X], DriverSkinWeights[TriangleData.Triangle.Y], DriverSkinWeights[TriangleData.Triangle.Z] };
78     Объявляет — const TArray<float> BarycentricWeights = { TriangleData.BarycentricCoords.X, TriangleData.BarycentricCoords.Y, TriangleData.BarycentricCoords.Z };
79     Вызывает InterpolateVertexSkinWeights(SkinWeights, BarycentricWeights, TriangleData.SkinWeights)
81     Вызывает DriverTriangleData.Add(TriangleData)
```

<a id="sym-206889"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::Update

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureMeshMapping.cpp, строка 87 · function

```
void AnimToTexture_Private::FSourceMeshToDriverMesh::Update(const UStaticMesh * StaticMesh,const int32 StaticMeshLODIndex,const USkeletalMesh * SkeletalMesh,const int32 SkeletalMeshLODIndex,const int32 NumDrivers,const float Sigma)
```

AST · строки 87–119

```
91 Вызывает check(StaticMesh)
92 Вызывает check(SkeletalMesh)
95 Объявляет — const int32 NumSourceVertices = GetVertices(StaticMesh, StaticMeshLODIndex, SourceVertices, SourceNormals);
98 Объявляет — const int32 NumDriverVertices = GetVertices(SkeletalMesh, SkeletalMeshLODIndex, DriverVertices);
101 Объявляет — const int32 NumDriverTriangles = GetTriangles(SkeletalMesh, SkeletalMeshLODIndex, DriverTriangles);
104 Вызывает GetSkinWeights(SkeletalMesh, SkeletalMeshLODIndex, DriverSkinWeights)
107 Вызывает SourceVerticesData.SetNumZeroed(NumSourceVertices)
110 Вызывает ParallelFor(NumSourceVertices, [&](int32 SourceVertexIndex) { // Create Mapping from StaticMesh Vertex to SkeletalMesh Triangles SourceVerticesData[SourceVertexIndex].Update(SourceVertices[SourceVertexIndex], DriverVertices, DriverTriangles, DriverSkinWeights, NumDrivers, Sigma); // UE_LOGF(LogTemp, Warning, "Vertex: %i NumTriangles: %i.", SourceVertexIndex, SourceVerticesData[SourceVertexIndex].DriverTriangleData.Num()); })
```

<a id="sym-206890"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::Update::__anonac7806170102

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureMeshMapping.cpp, строка 111 · function

```
AnimToTexture_Private::FSourceMeshToDriverMesh::Update::__anonac7806170102(int32 SourceVertexIndex)
```

Лямбда AST · строки 111–118

```
110 Захват лямбды — [&]
113 Вызывает SourceVerticesData[SourceVertexIndex].Update(SourceVertices[SourceVertexIndex], DriverVertices, DriverTriangles, DriverSkinWeights, NumDrivers, Sigma)
```

<a id="sym-206891"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::GetNumSourceVertices

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureMeshMapping.cpp, строка 121 · function

```
int32 AnimToTexture_Private::FSourceMeshToDriverMesh::GetNumSourceVertices() const
```

Возвращает результат SourceVerticesData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает SourceVerticesData.Num()
```

<a id="sym-206892"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::GetSourceVertices

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureMeshMapping.cpp, строка 126 · function

```
int32 AnimToTexture_Private::FSourceMeshToDriverMesh::GetSourceVertices(TArray<FVector3f> & OutVertices) const
```

AST · строки 126–130

```
128 Записывает в OutVertices значение SourceVertices
129 Возвращает OutVertices.Num()
```

<a id="sym-206893"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::GetSourceNormals

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureMeshMapping.cpp, строка 132 · function

```
int32 AnimToTexture_Private::FSourceMeshToDriverMesh::GetSourceNormals(TArray<FVector3f> & OutNormals) const
```

AST · строки 132–136

```
134 Записывает в OutNormals значение SourceNormals
135 Возвращает OutNormals.Num()
```

<a id="sym-206894"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::DeformVerticesAndNormals

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureMeshMapping.cpp, строка 138 · function

```
void AnimToTexture_Private::FSourceMeshToDriverMesh::DeformVerticesAndNormals(const TArray<FVector3f> & InDriverVertices,TArray<FVector3f> & OutVertices,TArray<FVector3f> & OutNormals) const
```

AST · строки 138–179

```
142 Объявляет — const int32 NumSourceVertices = SourceVerticesData.Num();
143 Вызывает OutVertices.SetNumZeroed(NumSourceVertices)
144 Вызывает OutNormals.SetNumZeroed(NumSourceVertices)
147 Объявляет — const int32 NumDriverTriangles = DriverTriangles.Num();
150 Вызывает ParallelFor(NumSourceVertices, [&](int32 SourceVertexIndex) { const FVector3f& SourceVertex = SourceVertices[SourceVertexIndex]; const FVector3f& SourceNormal = SourceNormals[SourceVertexIndex]; for (const FSourceVertexDriverTriangleData& TriangleData: SourceVerticesData[SourceVertexIndex].DriverTriangleData) { const FVector3f& A = InDriverVertices[TriangleData.Triangle.X]; const FVector3f& B = InDriverVertices[TriangleData.Triangle.Y]; const FVector3f& C = InDriverVertices[TriangleData.Triangle.Z]; // Get Driver Triangle Point At Barycentric const FVector3f& BarycentricCoords = TriangleData.BarycentricCoords; const FVector3f Point = PointAtBarycentricCoordinates(A, B, C, BarycentricCoords); // Grt Driver Triangle Matrix const uint8& TangentLocalIndex = TriangleData.TangentLocalIndex; const FMatrix44f& DriverTriangleInvMatrix = TriangleData.InvMatrix; const FMatrix44f DriverTriangleMatrix = GetTriangleMatrix(Point, A, B, C, TangentLocalIndex); // Get SourceVertex -> DriverTriangle InverseDistanceWeight const float& InverseDistanceWeight = TriangleData.InverseDistanceWeight; // Tranform Weighted Source Vertex and Normal OutVertices[SourceVertexIndex] += DriverTriangleMatrix.TransformPosition(DriverTriangleInvMatrix.TransformPosition(SourceVertex)) * InverseDistanceWeight; OutNormals[SourceVertexIndex] += DriverTriangleMatrix.TransformVector(DriverTriangleInvMatrix.TransformVector(SourceNormal)) * InverseDistanceWeight; } })
```

<a id="sym-206895"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::DeformVerticesAndNormals::__anonac7806170202

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureMeshMapping.cpp, строка 151 · function

```
AnimToTexture_Private::FSourceMeshToDriverMesh::DeformVerticesAndNormals::__anonac7806170202(int32 SourceVertexIndex)
```

Лямбда AST · строки 151–178

```
150 Захват лямбды — [&]
152 Объявляет — const FVector3f& SourceVertex = SourceVertices[SourceVertexIndex];
153 Объявляет — const FVector3f& SourceNormal = SourceNormals[SourceVertexIndex];
155 Перебор — for (const FSourceVertexDriverTriangleData& TriangleData: SourceVerticesData[SourceVertexIndex].DriverTriangleData)
157   Объявляет — const FVector3f& A = InDriverVertices[TriangleData.Triangle.X];
158   Объявляет — const FVector3f& B = InDriverVertices[TriangleData.Triangle.Y];
159   Объявляет — const FVector3f& C = InDriverVertices[TriangleData.Triangle.Z];
162   Объявляет — const FVector3f& BarycentricCoords = TriangleData.BarycentricCoords;
163   Объявляет — const FVector3f Point = PointAtBarycentricCoordinates(A, B, C, BarycentricCoords);
166   Объявляет — const uint8& TangentLocalIndex = TriangleData.TangentLocalIndex;
167   Объявляет — const FMatrix44f& DriverTriangleInvMatrix = TriangleData.InvMatrix;
168   Объявляет — const FMatrix44f DriverTriangleMatrix = GetTriangleMatrix(Point, A, B, C, TangentLocalIndex);
171   Объявляет — const float& InverseDistanceWeight = TriangleData.InverseDistanceWeight;
174   Обновляет OutVertices[SourceVertexIndex] операцией += с DriverTriangleMatrix.TransformPosition(DriverTriangleInvMatrix.TransformPosition(SourceVertex)) * InverseDistanceWeight
175   Обновляет OutNormals[SourceVertexIndex] операцией += с DriverTriangleMatrix.TransformVector(DriverTriangleInvMatrix.TransformVector(SourceNormal)) * InverseDistanceWeight
```

<a id="sym-206896"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::ProjectSkinWeights

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureMeshMapping.cpp, строка 181 · function

```
void AnimToTexture_Private::FSourceMeshToDriverMesh::ProjectSkinWeights(TArray<VertexSkinWeightMax> & OutSkinWeights) const
```

AST · строки 181–213

```
183 Объявляет — const int32 NumSourceVertices = SourceVerticesData.Num();
186 Вызывает OutSkinWeights.SetNumUninitialized(NumSourceVertices)
189 Вызывает ParallelFor(NumSourceVertices, [&](int32 SourceVertexIndex) { // Allocate const int32 Count = SourceVerticesData[SourceVertexIndex].DriverTriangleData.Num(); TArray<VertexSkinWeightMax> SkinWeights; SkinWeights.SetNumUninitialized(Count); TArray<float> InverseDistanceWeights; InverseDistanceWeights.SetNumUninitialized(Count); for (int32 Index = 0; Index < Count; Index++) { SkinWeights[Index] = SourceVerticesData[SourceVertexIndex].DriverTriangleData[Index].SkinWeights; InverseDistanceWeights[Index] = SourceVerticesData[SourceVertexIndex].DriverTriangleData[Index].InverseDistanceWeight; }; // Interpolate Driver Weights with InverseDistanceWeighting InterpolateVertexSkinWeights( SkinWeights, InverseDistanceWeights, OutSkinWeights[SourceVertexIndex]); })
```

<a id="sym-206897"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::ProjectSkinWeights::__anonac7806170302

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureMeshMapping.cpp, строка 190 · function

```
AnimToTexture_Private::FSourceMeshToDriverMesh::ProjectSkinWeights::__anonac7806170302(int32 SourceVertexIndex)
```

Лямбда AST · строки 190–212

```
189 Захват лямбды — [&]
192 Объявляет — const int32 Count = SourceVerticesData[SourceVertexIndex].DriverTriangleData.Num();
194 Объявляет — TArray<VertexSkinWeightMax> SkinWeights;
195 Вызывает SkinWeights.SetNumUninitialized(Count)
197 Объявляет — TArray<float> InverseDistanceWeights;
198 Вызывает InverseDistanceWeights.SetNumUninitialized(Count)
200 Цикл — for (int32 Index = 0; Index < Count; Index++)
202   Записывает в SkinWeights[Index] значение SourceVerticesData[SourceVertexIndex].DriverTriangleData[Index].SkinWeights
203   Записывает в InverseDistanceWeights[Index] значение SourceVerticesData[SourceVertexIndex].DriverTriangleData[Index].InverseDistanceWeight
204 Операция — ;
207 Вызывает InterpolateVertexSkinWeights( SkinWeights, InverseDistanceWeights, OutSkinWeights[SourceVertexIndex])
```

<a id="sym-206898"></a>

## AnimToTexture_Private::GetVertices

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 17 · function

```
int32 AnimToTexture_Private::GetVertices(const UStaticMesh * StaticMesh,const int32 LODIndex,TArray<FVector3f> & OutPositions,TArray<FVector3f> & OutNormals)
```

AST · строки 17–56

```
20 Вызывает check(StaticMesh)
21 Вызывает OutPositions.Reset()
22 Вызывает OutNormals.Reset()
24 Если (!StaticMesh->IsMeshDescriptionValid(LODIndex))
26   Возвращает INDEX_NONE
30 Объявляет — const FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LODIndex);
31 Вызывает check(MeshDescription)
34 Объявляет — const FVertexArray& Vertices = MeshDescription->Vertices();
35 Объявляет — const int32 NumVertices = Vertices.Num();
36 Вызывает OutPositions.SetNum(NumVertices)
37 Вызывает OutNormals.SetNumZeroed(NumVertices)
39 Перебор — for (const FVertexID& VertexID : Vertices.GetElementIDs())
41   Объявляет — const int32 VertexIndex = VertexID.GetValue();
44   Записывает в OutPositions[VertexIndex] значение MeshDescription->GetVertexPosition(VertexID)
47   Объявляет — const TArrayView<const FVertexInstanceID> VertexInstances = MeshDescription->GetVertexVertexInstanceIDs(VertexID);
48   Перебор — for (const FVertexInstanceID VertexInstanceID : VertexInstances)
50     Объявляет — const FVector3f VertexInstanceNormal = MeshDescription->VertexInstanceAttributes().GetAttribute<FVector3f>(VertexInstanceID, MeshAttribute::VertexInstance::Normal);
51     Обновляет OutNormals[VertexIndex] операцией += с VertexInstanceNormal / VertexInstances.Num()
55 Возвращает NumVertices
```

<a id="sym-206899"></a>

## AnimToTexture_Private::GetVertices

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 58 · function

```
int32 AnimToTexture_Private::GetVertices(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,TArray<FVector3f> & OutPositions)
```

AST · строки 58–85

```
61 Вызывает check(SkeletalMesh)
62 Вызывает OutPositions.Reset()
64 Объявляет — const FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
65 Вызывает check(RenderData)
67 Если (!RenderData->LODRenderData.IsValidIndex(LODIndex))
69   Возвращает INDEX_NONE
73 Объявляет — const FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[LODIndex];
76 Объявляет — const int32 NumVertices = LODRenderData.GetNumVertices();
77 Вызывает OutPositions.SetNumUninitialized(NumVertices)
79 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
81   Записывает в OutPositions[VertexIndex] значение LODRenderData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex)
82 Операция — ;
84 Возвращает NumVertices
```

<a id="sym-206900"></a>

## AnimToTexture_Private::GetTriangles

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 87 · function

```
int32 AnimToTexture_Private::GetTriangles(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,TArray<FIntVector3> & OutTriangles)
```

AST · строки 87–121

```
90 Вызывает check(SkeletalMesh)
91 Вызывает OutTriangles.Reset()
93 Объявляет — const FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
94 Вызывает check(RenderData)
96 Если (!RenderData->LODRenderData.IsValidIndex(LODIndex))
98   Возвращает INDEX_NONE
102 Объявляет — const FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[LODIndex];
105 Объявляет — const FMultiSizeIndexContainer& IndexBuffer = LODRenderData.MultiSizeIndexContainer;
106 Объявляет — TArray<uint32> IndexArray;
107 Вызывает IndexBuffer.GetIndexBuffer(IndexArray)
110 Объявляет — const uint32 NumTriangles = IndexArray.Num() / 3;
111 Вызывает OutTriangles.SetNumUninitialized(NumTriangles)
113 Цикл — for (uint32 TriangleIndex = 0; TriangleIndex < NumTriangles; TriangleIndex++)
115   Записывает в OutTriangles[TriangleIndex].X значение IndexArray[TriangleIndex * 3]
116   Записывает в OutTriangles[TriangleIndex].Y значение IndexArray[TriangleIndex * 3 + 1]
117   Записывает в OutTriangles[TriangleIndex].Z значение IndexArray[TriangleIndex * 3 + 2]
120 Возвращает NumTriangles
```

<a id="sym-206901"></a>

## AnimToTexture_Private::GetSkinWeights

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 123 · function

```
void AnimToTexture_Private::GetSkinWeights(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,TArray<VertexSkinWeightMax> & OutSkinWeights)
```

AST с фрагментами · строки 123–180

```
126 Вызывает check(SkeletalMesh)
127 Вызывает OutSkinWeights.Reset()
130 Объявляет — const FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
131 Вызывает check(RenderData)
133 Если (!RenderData->LODRenderData.IsValidIndex(LODIndex))
135   Вызывает UE_LOGF(LogAnimToTextureEditor, Warning, "Invalid LODIndex: %i", LODIndex)
140 Объявляет — const FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[LODIndex];
143 Объявляет — const FSkinWeightVertexBuffer* SkinWeightVertexBuffer = LODRenderData.GetSkinWeightVertexBuffer();
144 Вызывает check(SkinWeightVertexBuffer)
148 Объявляет — TArray<FSkinWeightInfo> SkinWeightsInfo;
149 Вызывает SkinWeightVertexBuffer->GetSkinWeights(SkinWeightsInfo)
152 Вызывает OutSkinWeights.SetNumUninitialized(SkinWeightsInfo.Num())
155 Цикл — for (int32 VertexIndex = 0; VertexIndex < SkinWeightsInfo.Num(); VertexIndex++)
159   Объявляет — int32 OutSectionIndex;
160   Объявляет — int32 OutSectionVertexIndex;
161   Вызывает LODRenderData.GetSectionFromVertexIndex(VertexIndex, OutSectionIndex, OutSectionVertexIndex)
164   Объявляет — const FSkelMeshRenderSection& RenderSection = LODRenderData.RenderSections[OutSectionIndex];
167   Объявляет — const FSkinWeightInfo& SkinWeightInfo = SkinWeightsInfo[VertexIndex];
170   Цикл — for (int32 Index = 0; Index < MAX_TOTAL_INFLUENCES; Index++)
172     Объявляет — const uint8& BoneWeight = SkinWeightInfo.InfluenceWeights[Index];
173     Объявляет — const uint16& BoneIndex = SkinWeightInfo.InfluenceBones[Index];
174     Объявляет — const uint16& MeshBoneIndex = RenderSection.BoneMap[BoneIndex];
176     Записывает в OutSkinWeights[VertexIndex].BoneWeights[Index] значение BoneWeight
177     Записывает в OutSkinWeights[VertexIndex].MeshBoneIndices[Index] значение MeshBoneIndex
```

<a id="sym-206902"></a>

## AnimToTexture_Private::GetNumBones

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 292 · function

```
int32 AnimToTexture_Private::GetNumBones(const USkeletalMesh * SkeletalMesh)
```

AST · строки 292–298

```
294 Вызывает check(SkeletalMesh)
296 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
297 Возвращает RefSkeleton.GetRawBoneNum()
```

<a id="sym-206903"></a>

## AnimToTexture_Private::GetRefBoneTransforms

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 303 · function

```
void AnimToTexture_Private::GetRefBoneTransforms(const USkeletalMesh * SkeletalMesh,TArray<FTransform> & Transforms)
```

AST · строки 303–336

```
305 Вызывает check(SkeletalMesh)
306 Вызывает Transforms.Reset()
309 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
310 Объявляет — const TArray<FTransform>& BoneSpaceTransforms = RefSkeleton.GetRawRefBonePose();
312 Объявляет — const int32 NumTransforms = BoneSpaceTransforms.Num();
313 Вызывает Transforms.SetNumUninitialized(NumTransforms)
315 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumTransforms; ++BoneIndex)
318   Объявляет — int32 IterBoneIndex = BoneIndex;
319   Объявляет — FTransform ComponentSpaceTransform = BoneSpaceTransforms[BoneIndex];
321   Тело цикла — do
324     Объявляет — const int32 ParentIndex = RefSkeleton.GetRawParentIndex(IterBoneIndex);
325     Если (ParentIndex != INDEX_NONE)
327       Обновляет ComponentSpaceTransform операцией *= с BoneSpaceTransforms[ParentIndex]
330     Записывает в IterBoneIndex значение ParentIndex
321   Условие продолжения — (RefSkeleton.IsValidIndex(IterBoneIndex))
334   Записывает в Transforms[BoneIndex] значение ComponentSpaceTransform
```

<a id="sym-206904"></a>

## AnimToTexture_Private::GetBoneNames

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 338 · function

```
void AnimToTexture_Private::GetBoneNames(const USkeletalMesh * SkeletalMesh,TArray<FName> & OutNames)
```

AST · строки 338–352

```
340 Вызывает check(SkeletalMesh)
341 Вызывает OutNames.Reset()
343 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
345 Объявляет — const int32 NumRawBones = RefSkeleton.GetRawBoneNum();
346 Вызывает OutNames.SetNumUninitialized(NumRawBones)
348 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumRawBones; ++BoneIndex)
350   Записывает в OutNames[BoneIndex] значение RefSkeleton.GetBoneName(BoneIndex)
```

<a id="sym-206905"></a>

## AnimToTexture_Private::PointAtBarycentricCoordinates

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 354 · function

```
FVector3f AnimToTexture_Private::PointAtBarycentricCoordinates(const FVector3f & PointA,const FVector3f & PointB,const FVector3f & PointC,const FVector3f & BarycentricCoords)
```

AST · строки 354–357

```
356 Возвращает (PointA * BarycentricCoords.X) + (PointB * BarycentricCoords.Y) + (PointC * (1.f - BarycentricCoords.X - BarycentricCoords.Y))
```

<a id="sym-206906"></a>

## AnimToTexture_Private::InterpolateVertexSkinWeights

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 360 · function

```
void AnimToTexture_Private::InterpolateVertexSkinWeights(const TArray<VertexSkinWeightMax> & SkinWeights,const TArray<float> & Weights,VertexSkinWeightMax & OutVertexSkinWeights)
```

AST с фрагментами · строки 360–419

```
363 Вызывает check(SkinWeights.Num() == Weights.Num())
366 Записывает в OutVertexSkinWeights.BoneWeights значение TStaticArray<uint8, MAX_TOTAL_INFLUENCES>(InPlace, 0)
367 Записывает в OutVertexSkinWeights.MeshBoneIndices значение TStaticArray<uint16, MAX_TOTAL_INFLUENCES>(InPlace, 0)
370 Объявляет — TMap<uint16, float> WeightedSkinWeights;
371 Вызывает WeightedSkinWeights.Reserve(TNumericLimits<uint16>::Max())
373 Цикл — for (int32 Index = 0; Index < SkinWeights.Num(); Index++)
375   Цикл — for (int32 InfluIndex = 0; InfluIndex < MAX_TOTAL_INFLUENCES; InfluIndex++)
377     Объявляет — const uint8& BoneWeight = SkinWeights[Index].BoneWeights[InfluIndex];
378     Объявляет — const uint16& MeshBoneIndex = SkinWeights[Index].MeshBoneIndices[InfluIndex];
380     Объявляет — const float WeightedVertexSkinWeight = (float)BoneWeight / 255.f * Weights[Index];
382     Если (WeightedVertexSkinWeight > UE_KINDA_SMALL_NUMBER)
384       Объявляет — float* Value = WeightedSkinWeights.Find(MeshBoneIndex);
387       Если (Value == nullptr)
389         Вызывает WeightedSkinWeights.Add(MeshBoneIndex, WeightedVertexSkinWeight)
392       Иначе
394         Обновляет *Value операцией += с WeightedVertexSkinWeight
401 Объявляет — TArray<TPair<uint8, uint16>> SortedVertexSkinWeights;
402 Вызывает SortedVertexSkinWeights.Reserve(TNumericLimits<uint16>::Max())
404 Перебор — for (const auto& Item : WeightedSkinWeights)
406   Объявляет — const uint8 BoneWeight = (uint8)FMath::RoundToInt(Item.Value * 255.f);
407   Объявляет — const uint16& MeshBoneIndex = Item.Key;
408   Вызывает SortedVertexSkinWeights.Add(TPair<uint8, uint16>(BoneWeight, MeshBoneIndex))
412 Вызывает SortedVertexSkinWeights.Sort()
413 Вызывает Algo::Reverse(SortedVertexSkinWeights)
414 Цикл — for (int32 InfluIndex = 0; InfluIndex < FMath::Min(SortedVertexSkinWeights.Num(), MAX_TOTAL_INFLUENCES); InfluIndex++)
416   Записывает в OutVertexSkinWeights.BoneWeights[InfluIndex] значение SortedVertexSkinWeights[InfluIndex].Key
417   Записывает в OutVertexSkinWeights.MeshBoneIndices[InfluIndex] значение SortedVertexSkinWeights[InfluIndex].Value
```

<a id="sym-206907"></a>

## AnimToTexture_Private::ReduceSkinWeights

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 421 · function

```
void AnimToTexture_Private::ReduceSkinWeights(const TArray<VertexSkinWeightMax> & InSkinWeights,TArray<VertexSkinWeightFour> & OutSkinWeights)
```

AST · строки 421–444

```
424 Вызывает OutSkinWeights.SetNumUninitialized(InSkinWeights.Num())
426 Цикл — for (int32 VertexIndex = 0; VertexIndex < InSkinWeights.Num(); VertexIndex++)
428   Объявляет — const VertexSkinWeightMax& InVertexSkinWeight = InSkinWeights[VertexIndex];
429   Объявляет — VertexSkinWeightFour& OutVertexSkinWeight = OutSkinWeights[VertexIndex];
431   Объявляет — float TotalBoneWeight = 0.f;
432   Цикл — for (int32 Index = 0; Index < 4; Index++)
434     Обновляет TotalBoneWeight операцией += с (float)InVertexSkinWeight.BoneWeights[Index] / 255.f
438   Цикл — for (int32 Index = 0; Index < 4; Index++)
440     Записывает в OutVertexSkinWeight.BoneWeights[Index] значение (uint8)FMath::RoundToInt((float)InVertexSkinWeight.BoneWeights[Index] / TotalBoneWeight)
441     Записывает в OutVertexSkinWeight.MeshBoneIndices[Index] значение InVertexSkinWeight.MeshBoneIndices[Index]
```

<a id="sym-206908"></a>

## AnimToTexture_Private::GetSkinnedVertices

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 446 · function

```
void AnimToTexture_Private::GetSkinnedVertices(const USkeletalMeshComponent * SkeletalMeshComponent,const int32 LODIndex,TArray<FVector3f> & OutPositions)
```

AST · строки 446–495

```
449 Вызывает check(SkeletalMeshComponent)
450 Вызывает OutPositions.Reset()
453 Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
454 Вызывает check(SkeletalMesh)
457 Объявляет — TArray<FMatrix44f> RefToLocals;
458 Вызывает SkeletalMeshComponent->CacheRefToLocalMatrices(RefToLocals)
461 Объявляет — TArray<FVector3f> Vertices;
462 Объявляет — const int32 NumVertices = GetVertices(SkeletalMesh, LODIndex, Vertices);
463 Вызывает OutPositions.SetNumUninitialized(NumVertices)
468 Объявляет — TArray<VertexSkinWeightMax> SkinWeights;
469 Вызывает GetSkinWeights(SkeletalMesh, LODIndex, SkinWeights)
471 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; VertexIndex++)
473   Объявляет — const FVector3f& Vertex = Vertices[VertexIndex];
474   Объявляет — const VertexSkinWeightMax& Weights = SkinWeights[VertexIndex];
476   Объявляет — FVector4f SkinnedVertex(0);
477   Цикл — for (int32 Index = 0; Index < MAX_TOTAL_INFLUENCES; Index++)
479     Объявляет — const uint8& BoneWeight = Weights.BoneWeights[Index];
480     Объявляет — const uint16& MeshBoneIndex = Weights.MeshBoneIndices[Index];
483     Если (BoneWeight > 0)
486       Объявляет — const FMatrix44f& RefToLocal = RefToLocals[MeshBoneIndex];
488       Объявляет — const float Weight = (float)BoneWeight / 255.f;
489       Обновляет SkinnedVertex операцией += с RefToLocal.TransformPosition(Vertex) * Weight
493   Записывает в OutPositions[VertexIndex] значение SkinnedVertex
494 Операция — ;
```

<a id="sym-206909"></a>

## AnimToTexture_Private::FindClosestPointToTriangle

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 497 · function

```
FVector3f AnimToTexture_Private::FindClosestPointToTriangle(const FVector3f & P,const FVector3f & A,const FVector3f & B,const FVector3f & C)
```

AST · строки 497–552

```
499 Объявляет — const FVector3f AB = B - A;
500 Объявляет — const FVector3f AC = C - A;
501 Объявляет — const FVector3f AP = P - A;
503 Объявляет — const float D1 = FVector3f::DotProduct(AB, AP);
504 Объявляет — const float D2 = FVector3f::DotProduct(AC, AP);
505 Если (D1 <= 0.f && D2 <= 0.f)
507   Возвращает A
510 Объявляет — const FVector3f BP = P - B;
511 Объявляет — const float D3 = FVector3f::DotProduct(AB, BP);
512 Объявляет — const float D4 = FVector3f::DotProduct(AC, BP);
513 Если (D3 >= 0.f && D4 <= D3)
515   Возвращает B
518 Объявляет — const FVector3f CP = P - C;
519 Объявляет — const float D5 = FVector3f::DotProduct(AB, CP);
520 Объявляет — const float D6 = FVector3f::DotProduct(AC, CP);
521 Если (D6 >= 0.f && D5 <= D6)
523   Возвращает C
526 Объявляет — const float VC = D1 * D4 - D3 * D2;
527 Если (VC <= 0.f && D1 >= 0.f && D3 <= 0.f)
529   Объявляет — const float V = D1 / (D1 - D3);
530   Возвращает A + V * AB
533 Объявляет — const float VB = D5 * D2 - D1 * D6;
534 Если (VB <= 0.f && D2 >= 0.f && D6 <= 0.f)
536   Объявляет — const float V = D2 / (D2 - D6);
537   Возвращает A + V * AC
540 Объявляет — const float VA = D3 * D6 - D5 * D4;
541 Если (VA <= 0.f && (D4 - D3) >= 0.f && (D5 - D6) >= 0.f)
543   Объявляет — const float V = (D4 - D3) / ((D4 - D3) + (D5 - D6));
544   Возвращает B + V * (C - B)
547 Объявляет — const float Denom = 1.0f / (VA + VB + VC);
548 Объявляет — const float V = VB * Denom;
549 Объявляет — const float W = VC * Denom;
551 Возвращает A + V * AB + W * AC
```

<a id="sym-206910"></a>

## AnimToTexture_Private::GetTriangleNormal

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 554 · function

```
FVector3f AnimToTexture_Private::GetTriangleNormal(const FVector3f & A,const FVector3f & B,const FVector3f & C)
```

AST · строки 554–559

```
556 Объявляет — const FVector3f V0 = B - A;
557 Объявляет — const FVector3f V1 = C - A;
558 Возвращает FVector3f::CrossProduct(V0, V1)
```

<a id="sym-206911"></a>

## AnimToTexture_Private::GetTriangleTangentLocalIndex

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 561 · function

```
uint8 AnimToTexture_Private::GetTriangleTangentLocalIndex(const FVector3f & P,const FVector3f & A,const FVector3f & B,const FVector3f & C)
```

AST · строки 561–577

```
563 Объявляет — const TArray<float> Distances = { (A - P).Length(), (B - P).Length(), (C - P).Length() };
565 Объявляет — float MaxDistance = 0.f;
566 Объявляет — uint8 TangentLocalIndex = 0;
567 Цикл — for (uint8 Index=0; Index < Distances.Num(); Index++)
569   Если (Distances[Index] > MaxDistance)
571     Записывает в TangentLocalIndex значение Index
572     Записывает в MaxDistance значение Distances[Index]
576 Возвращает TangentLocalIndex
```

<a id="sym-206912"></a>

## AnimToTexture_Private::GetTriangleMatrix

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 581 · function

```
FMatrix44f AnimToTexture_Private::GetTriangleMatrix(const FVector3f & P,const FVector3f & A,const FVector3f & B,const FVector3f & C,const uint8 TangentLocalIndex)
```

AST · строки 581–606

```
584 Объявляет — FVector3f V0;
585 Если (TangentLocalIndex == 0)
587   Записывает в V0 значение A - P
589 Иначе
589   Если (TangentLocalIndex == 1)
591     Записывает в V0 значение B - P
593   Иначе
593     Если (TangentLocalIndex == 2)
595       Записывает в V0 значение C - P
598 Объявляет — const FVector3f V1 = GetTriangleNormal(A, B, C);
599 Объявляет — const FVector3f V2 = FVector3f::CrossProduct(V0, V1);
605 Возвращает FMatrix44f(V0, V1, V2, P)
```

<a id="sym-206913"></a>

## AnimToTexture_Private::BarycentricCoordinates

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 608 · function

```
FVector3f AnimToTexture_Private::BarycentricCoordinates(const FVector3f & P,const FVector3f & A,const FVector3f & B,const FVector3f & C)
```

AST · строки 608–625

```
610 Объявляет — const FVector3f V0 = B - A;
611 Объявляет — const FVector3f V1 = C - A;
612 Объявляет — const FVector3f V2 = P - A;
613 Объявляет — const float D00 = FVector3f::DotProduct(V0, V0);
614 Объявляет — const float D01 = FVector3f::DotProduct(V0, V1);
615 Объявляет — const float D11 = FVector3f::DotProduct(V1, V1);
616 Объявляет — const float D20 = FVector3f::DotProduct(V2, V0);
617 Объявляет — const float D21 = FVector3f::DotProduct(V2, V1);
618 Объявляет — const float Denom = 1.0f / (D00 * D11 - D01 * D01);
620 Объявляет — const float V = (D11 * D20 - D01 * D21) * Denom;
621 Объявляет — const float W = (D00 * D21 - D01 * D20) * Denom;
622 Объявляет — const float U = 1.0f - V - W;
624 Возвращает FVector3f(U, V, W)
```

<a id="sym-206914"></a>

## AnimToTexture_Private::InverseDistanceWeights

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureSkeletalMesh.cpp, строка 627 · function

```
void AnimToTexture_Private::InverseDistanceWeights(const FVector3f & Point,const TArray<FVector3f> & Points,TArray<float> & OutWeights,const float Sigma)
```

AST · строки 627–659

```
631 Объявляет — const int32 Count = Points.Num();
632 Вызывает OutWeights.SetNumZeroed(Count)
634 Объявляет — const float SafeSigma = FMath::Max(UE_KINDA_SMALL_NUMBER, Sigma);
635 Объявляет — float SumInverseDistance = 0.f;
636 Объявляет — TArray<float> InverseDistances;
637 Вызывает InverseDistances.SetNumUninitialized(Count)
639 Цикл — for (int32 Index = 0; Index < Count; Index++)
641   Объявляет — const float Distance = FVector3f::Distance(Point, Points[Index]);
644   Если (Distance < UE_KINDA_SMALL_NUMBER)
646     Записывает в OutWeights[Index] значение 1.f
647     Завершает вызов без значения
650   Записывает в InverseDistances[Index] значение 1.f / FMath::Pow(Distance, SafeSigma)
651   Обновляет SumInverseDistance операцией += с InverseDistances[Index]
655 Цикл — for (int32 Index = 0; Index < Count; Index++)
657   Записывает в OutWeights[Index] значение InverseDistances[Index] / SumInverseDistance
```

<a id="sym-206915"></a>

## AnimToTexture_Private::DecomposeTransformation

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureUtils.cpp, строка 8 · function

```
void AnimToTexture_Private::DecomposeTransformation(const FTransform & Transform,FVector3f & OutTranslation,FVector4f & OutRotation)
```

AST · строки 8–22

```
12 Записывает в OutTranslation значение (FVector3f)Transform.GetTranslation()
15 Объявляет — const FQuat4f Quat = (FQuat4f)Transform.GetRotation();
17 Объявляет — FVector3f Axis;
18 Объявляет — float Angle;
19 Вызывает Quat.ToAxisAndAngle(Axis, Angle)
21 Записывает в OutRotation значение FVector4f(Axis, Angle)
```

<a id="sym-206916"></a>

## AnimToTexture_Private::DecomposeTransformations

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AnimToTextureUtils.cpp, строка 24 · function

```
void AnimToTexture_Private::DecomposeTransformations(const TArray<FTransform> & Transforms,TArray<FVector3f> & OutTranslations,TArray<FVector4f> & OutRotations)
```

AST · строки 24–35

```
27 Объявляет — const int32 NumTransforms = Transforms.Num();
28 Вызывает OutTranslations.SetNumUninitialized(NumTransforms)
29 Вызывает OutRotations.SetNumUninitialized(NumTransforms)
31 Цикл — for (int32 Index = 0; Index < NumTransforms; ++Index)
33   Вызывает DecomposeTransformation(Transforms[Index], OutTranslations[Index], OutRotations[Index])
```

<a id="sym-206917"></a>

## UAssetDefinition_AnimToTexture::GetAssetDisplayName

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AssetDefinition_AnimToTexture.cpp, строка 18 · function

```
FText UAssetDefinition_AnimToTexture::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimToTextureAssetActions", "AnimToTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("AnimToTextureAssetActions", "AnimToTexture")
```

<a id="sym-206918"></a>

## UAssetDefinition_AnimToTexture::GetAssetColor

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AssetDefinition_AnimToTexture.cpp, строка 23 · function

```
FLinearColor UAssetDefinition_AnimToTexture::GetAssetColor() const
```

AST · строки 23–26

```
25 Возвращает FColor::Blue
```

<a id="sym-206919"></a>

## UAssetDefinition_AnimToTexture::GetAssetClass

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AssetDefinition_AnimToTexture.cpp, строка 28 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimToTexture::GetAssetClass() const
```

Возвращает результат UAnimToTextureDataAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает UAnimToTextureDataAsset::StaticClass()
```

<a id="sym-206920"></a>

## UAssetDefinition_AnimToTexture::GetAssetCategories

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AssetDefinition_AnimToTexture.cpp, строка 33 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AnimToTexture::GetAssetCategories() const
```

AST · строки 33–37

```
35 Объявляет — static const FAssetCategoryPath Categories[] = { EAssetCategoryPaths::Animation };
36 Возвращает Categories
```

<a id="sym-206921"></a>

## MenuExtension_AnimToTexture::RunAnimToTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AssetDefinition_AnimToTexture.cpp, строка 44 · function

```
void MenuExtension_AnimToTexture::RunAnimToTexture(const FToolMenuContext & InContext)
```

AST · строки 44–68

```
46 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
47 Объявляет — TArray<UAnimToTextureDataAsset*> SelectedAnimToTextureObjects = Context->LoadSelectedObjects<UAnimToTextureDataAsset>();
49 Цикл — for (auto ObjIt = SelectedAnimToTextureObjects.CreateConstIterator(); ObjIt; ++ObjIt)
51   Объявляет — UAnimToTextureDataAsset* DataAsset = *ObjIt;
53   Если (UAnimToTextureBPLibrary::AnimationToTexture(*ObjIt))
56     Если (UStaticMesh* StaticMesh = DataAsset->GetStaticMesh())
58       Перебор — for (FStaticMaterial& StaticMaterial : StaticMesh->GetStaticMaterials())
60         Если (UMaterialInstanceConstant* MaterialInstanceConstant = Cast<UMaterialInstanceConstant>(StaticMaterial.MaterialInterface))
62           Вызывает UAnimToTextureBPLibrary::UpdateMaterialInstanceFromDataAsset(DataAsset, MaterialInstanceConstant, EMaterialParameterAssociation::GlobalParameter)
```

<a id="sym-206922"></a>

## MenuExtension_AnimToTexture::__anone3a993060102

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AssetDefinition_AnimToTexture.cpp, строка 70 · function

```
MenuExtension_AnimToTexture::__anone3a993060102
```

Лямбда AST · строки 70–92

```
70 Захват лямбды — []
71 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAnimToTextureDataAsset::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { const TAttribute<FText> Label = LOCTEXT("AnimToTexture_Run", "Run Animation To Texture"); const TAttribute<FText> ToolTip = LOCTEXT("AnimToTexture_RunTooltip", "Creates Vertex Animation Textures (VAT)"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&RunAnimToTexture); InSection.AddMenuEntry(TEXT("AnimToTexture_RunAnimationToTexture"), Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-206923"></a>

## MenuExtension_AnimToTexture::__anone3a993060102::__anone3a993060202

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AssetDefinition_AnimToTexture.cpp, строка 72 · function

```
MenuExtension_AnimToTexture::__anone3a993060102::__anone3a993060202()
```

Лямбда AST · строки 72–91

```
71 Захват лямбды — []
73 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
74 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAnimToTextureDataAsset::StaticClass());
76 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
77 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { const TAttribute<FText> Label = LOCTEXT("AnimToTexture_Run", "Run Animation To Texture"); const TAttribute<FText> ToolTip = LOCTEXT("AnimToTexture_RunTooltip", "Creates Vertex Animation Textures (VAT)"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&RunAnimToTexture); InSection.AddMenuEntry(TEXT("AnimToTexture_RunAnimationToTexture"), Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-206924"></a>

## MenuExtension_AnimToTexture::__anone3a993060102::__anone3a993060202::__anone3a993060302

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Private/AssetDefinition_AnimToTexture.cpp, строка 78 · function

```
MenuExtension_AnimToTexture::__anone3a993060102::__anone3a993060202::__anone3a993060302(FToolMenuSection& InSection)
```

Лямбда AST · строки 78–90

```
77 Захват лямбды — []
79 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
81   Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimToTexture_Run", "Run Animation To Texture");
82   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimToTexture_RunTooltip", "Creates Vertex Animation Textures (VAT)");
83   Объявляет — const FSlateIcon Icon = FSlateIcon();
85   Объявляет — FToolUIAction UIAction;
86   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&RunAnimToTexture)
88   Вызывает InSection.AddMenuEntry(TEXT("AnimToTexture_RunAnimationToTexture"), Label, ToolTip, Icon, UIAction)
```

<a id="sym-206925"></a>

## UAnimToTextureBPLibrary::AnimationToTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 31 · prototype

```
bool UAnimToTextureBPLibrary::AnimationToTexture(UAnimToTextureDataAsset * DataAsset)
```

[Разбор связанной реализации](symbols-0207.md#sym-206870)

Комментарий исходника

```
Bakes Animation Data into Textures.
```

<a id="sym-206926"></a>

## UAnimToTextureBPLibrary::ConvertSkeletalMeshToStaticMesh

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 37 · prototype

```
UStaticMesh * UAnimToTextureBPLibrary::ConvertSkeletalMeshToStaticMesh(USkeletalMesh * SkeletalMesh,const FString PackageName,const int32 LODIndex=-1)
```

[Разбор связанной реализации](symbols-0207.md#sym-206878)

Комментарий исходника

```
Utility for converting SkeletalMesh into a StaticMesh
```

<a id="sym-206927"></a>

## UAnimToTextureBPLibrary::SetLightMapIndex

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 43 · prototype

```
bool UAnimToTextureBPLibrary::SetLightMapIndex(UStaticMesh * StaticMesh,const int32 LODIndex,const int32 LightmapIndex=1,bool bGenerateLightmapUVs=true)
```

[Разбор связанной реализации](symbols-0207.md#sym-206877)

Комментарий исходника

```
Utility for setting a StaticMesh LightMapIndex.
```

<a id="sym-206928"></a>

## UAnimToTextureBPLibrary::UpdateMaterialInstanceFromDataAsset

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 49 · prototype

```
void UAnimToTextureBPLibrary::UpdateMaterialInstanceFromDataAsset(const UAnimToTextureDataAsset * DataAsset,class UMaterialInstanceConstant * MaterialInstance,const EMaterialParameterAssociation MaterialParameterAssociation=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-0207.md#sym-206876)

Комментарий исходника

```
Updates a material's parameters to match those of an AnimToTexture DataAsset
```

<a id="sym-206929"></a>

## UAnimToTextureBPLibrary::CheckDataAsset

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 58 · prototype

```
bool UAnimToTextureBPLibrary::CheckDataAsset(const UAnimToTextureDataAsset * DataAsset,int32 & OutSocketIndex,TArray<FAnimToTextureAnimSequenceInfo> & OutAnimSequences)
```

[Разбор связанной реализации](symbols-0207.md#sym-206871)

Комментарий исходника

```
Runs some validations for the assets in DataAsset
Returns false if there is any problems with the data, warnings will be printed in Log
```

<a id="sym-206930"></a>

## UAnimToTextureBPLibrary::GetAnimationFrameRange

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 62 · prototype

```
int32 UAnimToTextureBPLibrary::GetAnimationFrameRange(const FAnimToTextureAnimSequenceInfo & Animation,int32 & OutStartFrame,int32 & OutEndFrame)
```

[Разбор связанной реализации](symbols-0207.md#sym-206872)

Комментарий исходника

```
Returns Start, EndFrame and NumFrames in Animation
```

<a id="sym-206931"></a>

## UAnimToTextureBPLibrary::GetVertexDeltasAndNormals

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 67 · prototype

```
void UAnimToTextureBPLibrary::GetVertexDeltasAndNormals(const USkeletalMeshComponent * SkeletalMeshComponent,const int32 LODIndex,const AnimToTexture_Private::FSourceMeshToDriverMesh & SourceMeshToDriverMesh,const FTransform RootTransform,TArray<FVector3f> & OutVertexDeltas,TArray<FVector3f> & OutVertexNormals)
```

[Разбор связанной реализации](symbols-0207.md#sym-206873)

Комментарий исходника

```
Get Vertex and Normals from Current Pose
The VertexDelta is returned from the RefPose
```

<a id="sym-206932"></a>

## UAnimToTextureBPLibrary::GetRefBonePositionsAndRotations

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 73 · prototype

```
int32 UAnimToTextureBPLibrary::GetRefBonePositionsAndRotations(const USkeletalMesh * SkeletalMesh,TArray<FVector3f> & OutBoneRefPositions,TArray<FVector4f> & OutBoneRefRotations)
```

[Разбор связанной реализации](symbols-0207.md#sym-206874)

Комментарий исходника

```
Gets RefPose Bone Position and Rotations.
```

<a id="sym-206933"></a>

## UAnimToTextureBPLibrary::GetBonePositionsAndRotations

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 78 · prototype

```
int32 UAnimToTextureBPLibrary::GetBonePositionsAndRotations(const USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FVector3f> & BoneRefPositions,TArray<FVector3f> & BonePositions,TArray<FVector4f> & BoneRotations)
```

[Разбор связанной реализации](symbols-0207.md#sym-206875)

Комментарий исходника

```
Gets Bone Position and Rotations for Current Pose.
The BonePosition is returned relative to the RefPose
```

<a id="sym-206934"></a>

## UAnimToTextureBPLibrary::NormalizeVertexData

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 82 · prototype

```
void UAnimToTextureBPLibrary::NormalizeVertexData(const TArray<FVector3f> & Deltas,const TArray<FVector3f> & Normals,FVector3f & OutMinBBox,FVector3f & OutSizeBBox,TArray<FVector3f> & OutNormalizedDeltas,TArray<FVector3f> & OutNormalizedNormals)
```

[Разбор связанной реализации](symbols-0207.md#sym-206879)

Комментарий исходника

```
Normalizes Deltas and Normals between [0-1] with Bounding Box
```

<a id="sym-206935"></a>

## UAnimToTextureBPLibrary::NormalizeBoneData

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 88 · prototype

```
void UAnimToTextureBPLibrary::NormalizeBoneData(const TArray<FVector3f> & Positions,const TArray<FVector4f> & Rotations,FVector3f & OutMinBBox,FVector3f & OutSizeBBox,TArray<FVector3f> & OutNormalizedPositions,TArray<FVector4f> & OutNormalizedRotations)
```

[Разбор связанной реализации](symbols-0207.md#sym-206880)

Комментарий исходника

```
Normalizes Positions and Rotations between [0-1] with Bounding Box
```

<a id="sym-206936"></a>

## UAnimToTextureBPLibrary::FindBestResolution

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 95 · prototype

```
bool UAnimToTextureBPLibrary::FindBestResolution(const int32 NumFrames,const int32 NumElements,int32 & OutHeight,int32 & OutWidth,int32 & OutRowsPerFrame,const int32 MaxHeight=4096,const int32 MaxWidth=4096,bool bEnforcePowerOfTwo=false)
```

[Разбор связанной реализации](symbols-0207.md#sym-206882)

Комментарий исходника

```
Returns best resolution for the given data. 
 Returns false if data doesnt fit in the the max range
```

<a id="sym-206937"></a>

## UAnimToTextureBPLibrary::SetFullPrecisionUVs

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 100 · prototype

```
void UAnimToTextureBPLibrary::SetFullPrecisionUVs(UStaticMesh * StaticMesh,const int32 LODIndex,bool bFullPrecision=true)
```

[Разбор связанной реализации](symbols-0207.md#sym-206883)

Комментарий исходника

```
Sets Static Mesh FullPrecisionUVs Property
```

<a id="sym-206938"></a>

## UAnimToTextureBPLibrary::SetBoundsExtensions

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 103 · prototype

```
void UAnimToTextureBPLibrary::SetBoundsExtensions(UStaticMesh * StaticMesh,const FVector & MinBBox,const FVector & SizeBBox)
```

[Разбор связанной реализации](symbols-0207.md#sym-206884)

Комментарий исходника

```
Sets Static Mesh Bound Extensions
```

<a id="sym-206939"></a>

## UAnimToTextureBPLibrary::CreateUVChannel

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureBPLibrary.h, строка 106 · prototype

```
bool UAnimToTextureBPLibrary::CreateUVChannel(UStaticMesh * StaticMesh,const int32 LODIndex,const int32 UVChannelIndex,const int32 Height,const int32 Width)
```

[Разбор связанной реализации](symbols-0207.md#sym-206881)

Комментарий исходника

```
Creates UV Coord with vertices
```

<a id="sym-206940"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureEditorModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimToTextureEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-206941"></a>

## FAnimToTextureEditorModule::StartupModule

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureEditorModule.h, строка 14 · prototype

```
void FAnimToTextureEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0207.md#sym-206886)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-206942"></a>

## FAnimToTextureEditorModule::ShutdownModule

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureEditorModule.h, строка 15 · prototype

```
void FAnimToTextureEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0207.md#sym-206887)

<a id="sym-206943"></a>

## AnimToTexture_Private::FSourceVertexData::FSourceVertexData

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureMeshMapping.h, строка 25 · prototype

```
AnimToTexture_Private::FSourceVertexData::FSourceVertexData()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206944"></a>

## AnimToTexture_Private::FSourceVertexData::Update

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureMeshMapping.h, строка 27 · prototype

```
void AnimToTexture_Private::FSourceVertexData::Update(const FVector3f & SourceVertex,const TArray<FVector3f> & DriverVertices,const TArray<FIntVector3> & DriverTriangles,const TArray<VertexSkinWeightMax> & DriverSkinWeights,const int32 NumDrivers,const float Sigma=1.f)
```

[Разбор связанной реализации](symbols-0207.md#sym-206888)

<a id="sym-206945"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::FSourceMeshToDriverMesh

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureMeshMapping.h, строка 41 · prototype

```
AnimToTexture_Private::FSourceMeshToDriverMesh::FSourceMeshToDriverMesh()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-206946"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::Update

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureMeshMapping.h, строка 43 · prototype

```
void AnimToTexture_Private::FSourceMeshToDriverMesh::Update(const UStaticMesh * StaticMesh,const int32 StaticMeshLODIndex,const USkeletalMesh * SkeletalMesh,const int32 SkeletalMeshLODIndex,const int32 NumDrivers,const float Sigma=1.f)
```

[Разбор связанной реализации](symbols-0207.md#sym-206889)

<a id="sym-206947"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::GetNumSourceVertices

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureMeshMapping.h, строка 48 · prototype

```
int32 AnimToTexture_Private::FSourceMeshToDriverMesh::GetNumSourceVertices() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206891)

Комментарий исходника

```
Returns Number of Source Vertices
```

<a id="sym-206948"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::GetSourceVertices

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureMeshMapping.h, строка 50 · prototype

```
int32 AnimToTexture_Private::FSourceMeshToDriverMesh::GetSourceVertices(TArray<FVector3f> & OutVertices) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206892)

Комментарий исходника

```
Returns Source Vertices
```

<a id="sym-206949"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::GetSourceNormals

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureMeshMapping.h, строка 52 · prototype

```
int32 AnimToTexture_Private::FSourceMeshToDriverMesh::GetSourceNormals(TArray<FVector3f> & OutNormals) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206893)

Комментарий исходника

```
Returns Source Normals
```

<a id="sym-206950"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::DeformVerticesAndNormals

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureMeshMapping.h, строка 55 · prototype

```
void AnimToTexture_Private::FSourceMeshToDriverMesh::DeformVerticesAndNormals(const TArray<FVector3f> & DriverVertices,TArray<FVector3f> & OutVertices,TArray<FVector3f> & OutNormals) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206894)

Комментарий исходника

```
Deforms Source Vertices with Driver Triangles
```

<a id="sym-206951"></a>

## AnimToTexture_Private::FSourceMeshToDriverMesh::ProjectSkinWeights

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureMeshMapping.h, строка 59 · prototype

```
void AnimToTexture_Private::FSourceMeshToDriverMesh::ProjectSkinWeights(TArray<VertexSkinWeightMax> & OutSkinWeights) const
```

[Разбор связанной реализации](symbols-0207.md#sym-206896)

Комментарий исходника

```
Project SkinWeights
```

<a id="sym-206952"></a>

## AnimToTexture_Private::GetVertices

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 24 · prototype

```
int32 AnimToTexture_Private::GetVertices(const UStaticMesh * StaticMesh,const int32 LODIndex,TArray<FVector3f> & OutPositions,TArray<FVector3f> & OutNormals)
```

[Разбор связанной реализации](symbols-0207.md#sym-206898)

Комментарий исходника

```
Returns StaticMesh Vertex Positions
```

<a id="sym-206953"></a>

## AnimToTexture_Private::GetVertices

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 28 · prototype

```
int32 AnimToTexture_Private::GetVertices(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,TArray<FVector3f> & OutPositions)
```

[Разбор связанной реализации](symbols-0207.md#sym-206899)

Комментарий исходника

```
Returns RefPose Vertex Positions
```

<a id="sym-206954"></a>

## AnimToTexture_Private::GetTriangles

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 32 · prototype

```
int32 AnimToTexture_Private::GetTriangles(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,TArray<FIntVector3> & OutTriangles)
```

[Разбор связанной реализации](symbols-0207.md#sym-206900)

Комментарий исходника

```
Returns Triangles vertex indices
```

<a id="sym-206955"></a>

## AnimToTexture_Private::GetSkinnedVertices

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 36 · prototype

```
void AnimToTexture_Private::GetSkinnedVertices(const USkeletalMeshComponent * SkeletalMeshComponent,const int32 LODIndex,TArray<FVector3f> & OutPositions)
```

[Разбор связанной реализации](symbols-0207.md#sym-206908)

Комментарий исходника

```
Computes CPUSkinning at Pose
```

<a id="sym-206956"></a>

## AnimToTexture_Private::GetSkinWeights

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 40 · prototype

```
void AnimToTexture_Private::GetSkinWeights(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,TArray<VertexSkinWeightMax> & OutSkinWeights)
```

[Разбор связанной реализации](symbols-0207.md#sym-206901)

Комментарий исходника

```
Gets Skin Weights Data from SkeletalMeshComponent
```

<a id="sym-206957"></a>

## AnimToTexture_Private::ReduceSkinWeights

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 44 · prototype

```
void AnimToTexture_Private::ReduceSkinWeights(const TArray<VertexSkinWeightMax> & InSkinWeights,TArray<VertexSkinWeightFour> & OutSkinWeights)
```

[Разбор связанной реализации](symbols-0207.md#sym-206907)

Комментарий исходника

```
Reduce Weights from MAX_TOTAL_INFLUENCES to 4
```

<a id="sym-206958"></a>

## AnimToTexture_Private::InterpolateVertexSkinWeights

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 47 · prototype

```
void AnimToTexture_Private::InterpolateVertexSkinWeights(const TArray<VertexSkinWeightMax> & VertexSkinWeights,const TArray<float> & Weights,VertexSkinWeightMax & OutVertexSkinWeights)
```

[Разбор связанной реализации](symbols-0207.md#sym-206906)

Комментарий исходника

```
Interpolates an Array of SkinWeights with an Array of Weights(InverseDistanceWeights)
```

<a id="sym-206959"></a>

## AnimToTexture_Private::GetNumBones

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 51 · prototype

```
int32 AnimToTexture_Private::GetNumBones(const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0207.md#sym-206902)

Комментарий исходника

```
Returns Number of RawBones (no virtual bones)
```

<a id="sym-206960"></a>

## AnimToTexture_Private::GetRefBoneTransforms

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 56 · prototype

```
void AnimToTexture_Private::GetRefBoneTransforms(const USkeletalMesh * SkeletalMesh,TArray<FTransform> & OutTransforms)
```

[Разбор связанной реализации](symbols-0207.md#sym-206903)

Комментарий исходника

```
Returns RefPose Bone Transforms.
Only the RawBones are returned (no virtual bones)
The returned transforms are in ComponentSpace
```

<a id="sym-206961"></a>

## AnimToTexture_Private::GetBoneNames

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 60 · prototype

```
void AnimToTexture_Private::GetBoneNames(const USkeletalMesh * SkeletalMesh,TArray<FName> & OutNames)
```

[Разбор связанной реализации](symbols-0207.md#sym-206904)

Комментарий исходника

```
Returns Bone Names. 
Only the RawBones are returned (no virtual bones)
```

<a id="sym-206962"></a>

## AnimToTexture_Private::FindClosestPointToTriangle

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 63 · prototype

```
FVector3f AnimToTexture_Private::FindClosestPointToTriangle(const FVector3f & Point,const FVector3f & PointA,const FVector3f & PointB,const FVector3f & PointC)
```

[Разбор связанной реализации](symbols-0207.md#sym-206909)

Комментарий исходника

```
Computes closest point to triangle
```

<a id="sym-206963"></a>

## AnimToTexture_Private::BarycentricCoordinates

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 66 · prototype

```
FVector3f AnimToTexture_Private::BarycentricCoordinates(const FVector3f & Point,const FVector3f & PointA,const FVector3f & PointB,const FVector3f & PointC)
```

[Разбор связанной реализации](symbols-0207.md#sym-206913)

Комментарий исходника

```
Computes Barycentric coordinates from point to triangle
```

<a id="sym-206964"></a>

## AnimToTexture_Private::PointAtBarycentricCoordinates

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 69 · prototype

```
FVector3f AnimToTexture_Private::PointAtBarycentricCoordinates(const FVector3f & PointA,const FVector3f & PointB,const FVector3f & PointC,const FVector3f & BarycentricCoords)
```

[Разбор связанной реализации](symbols-0207.md#sym-206905)

Комментарий исходника

```
Returns Point at Barycentric coordinates of the given triangle
```

<a id="sym-206965"></a>

## AnimToTexture_Private::GetTriangleNormal

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 72 · prototype

```
FVector3f AnimToTexture_Private::GetTriangleNormal(const FVector3f & PointA,const FVector3f & PointB,const FVector3f & PointC)
```

[Разбор связанной реализации](symbols-0207.md#sym-206910)

Комментарий исходника

```
Computes Triangle Normal (not normalized)
```

<a id="sym-206966"></a>

## AnimToTexture_Private::GetTriangleTangentLocalIndex

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 78 · prototype

```
uint8 AnimToTexture_Private::GetTriangleTangentLocalIndex(const FVector3f & Point,const FVector3f & PointA,const FVector3f & PointB,const FVector3f & PointC)
```

[Разбор связанной реализации](symbols-0207.md#sym-206911)

Комментарий исходника

```
Returns TangentLocalIndex for Triangle 
TangentLocalIndex 0: PointA - PointP
TangentLocalIndex 1: PointB - PointP
TangentLocalIndex 2: PointC - PointP
```

<a id="sym-206967"></a>

## AnimToTexture_Private::GetTriangleMatrix

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 81 · prototype

```
FMatrix44f AnimToTexture_Private::GetTriangleMatrix(const FVector3f & Point,const FVector3f & PointA,const FVector3f & PointB,const FVector3f & PointC,const uint8 TangentLocalIndex)
```

[Разбор связанной реализации](symbols-0207.md#sym-206912)

Комментарий исходника

```
Computes Triangle Matrix
```

<a id="sym-206968"></a>

## AnimToTexture_Private::InverseDistanceWeights

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureSkeletalMesh.h, строка 85 · prototype

```
void AnimToTexture_Private::InverseDistanceWeights(const FVector3f & Point,const TArray<FVector3f> & Points,TArray<float> & OutWeights,const float Sigma=1.f)
```

[Разбор связанной реализации](symbols-0207.md#sym-206914)

Комментарий исходника

```
Returns a list of weights from Point to each of the given Points.
The returned Weights are the size of Points and normalized (sum to 1.0)
```

<a id="sym-206969"></a>

## AnimToTexture_Private::WriteVectorsToTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 43 · prototype

```
bool AnimToTexture_Private::WriteVectorsToTexture(const TArray<V> & Vectors,const int32 NumFrames,const int32 RowsPerFrame,const int32 Height,const int32 Width,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0207.md#sym-206979)

Комментарий исходника

```
Writes list of vectors into texture
  Note: They must be pre-normalized.
```

<a id="sym-206970"></a>

## AnimToTexture_Private::WriteSkinWeightsToTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 52 · prototype

```
bool AnimToTexture_Private::WriteSkinWeightsToTexture(const TArray<VertexSkinWeightFour> & SkinWeights,const int32 NumBones,const int32 RowsPerFrame,const int32 Height,const int32 Width,UTexture2D * Texture)
```

Комментарий исходника

```
Writes list of skinweights into texture.
 The SkinWeights data is already in uint8 & uint16 format, no need for normalizing it.
```

<a id="sym-206971"></a>

## AnimToTexture_Private::WriteToTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 59 · prototype

```
bool AnimToTexture_Private::WriteToTexture(UTexture2D * Texture,const uint32 Height,const uint32 Width,const TArray<typename TextureSettings::ColorType> & Data)
```

[Разбор связанной реализации](symbols-0207.md#sym-206981)

Комментарий исходника

```
Helper utility for writing 8 or 16 bits textures
```

<a id="sym-206972"></a>

## AnimToTexture_Private::VectorToColor

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 62 · prototype

```
void AnimToTexture_Private::VectorToColor(const V & Vector,C & Color)
```

Реализация для этой записи пока не установлена.

<a id="sym-206973"></a>

## AnimToTexture_Private::DecomposeTransformation

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 65 · prototype

```
void AnimToTexture_Private::DecomposeTransformation(const FTransform & Transform,FVector3f & OutTranslation,FVector4f & OutRotation)
```

[Разбор связанной реализации](symbols-0207.md#sym-206915)

Комментарий исходника

```
Decomposes Transform in Translation and AxisAndAngle
```

<a id="sym-206974"></a>

## AnimToTexture_Private::DecomposeTransformations

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 66 · prototype

```
void AnimToTexture_Private::DecomposeTransformations(const TArray<FTransform> & Transforms,TArray<FVector3f> & OutTranslations,TArray<FVector4f> & OutRotations)
```

[Разбор связанной реализации](symbols-0207.md#sym-206916)

<a id="sym-206975"></a>

## AnimToTexture_Private::VectorToColor

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 74 · function

```
void AnimToTexture_Private::VectorToColor(const FVector3f & Vector,FColor & Color)
```

AST · строки 74–84

```
76 Объявляет — const float ClampedX = FMath::Clamp(Vector.X, 0.f, 1.f);
77 Объявляет — const float ClampedY = FMath::Clamp(Vector.Y, 0.f, 1.f);
78 Объявляет — const float ClampedZ = FMath::Clamp(Vector.Z, 0.f, 1.f);
80 Записывает в Color.R значение (uint8)FMath::RoundToInt(ClampedX * 255.f)
81 Записывает в Color.G значение (uint8)FMath::RoundToInt(ClampedY * 255.f)
82 Записывает в Color.B значение (uint8)FMath::RoundToInt(ClampedZ * 255.f)
83 Записывает в Color.A значение TNumericLimits<uint8>::Max()
```

<a id="sym-206976"></a>

## AnimToTexture_Private::VectorToColor

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 88 · function

```
void AnimToTexture_Private::VectorToColor(const FVector4f & Vector,FColor & Color)
```

AST · строки 88–99

```
90 Объявляет — const float ClampedX = FMath::Clamp(Vector.X, 0.f, 1.f);
91 Объявляет — const float ClampedY = FMath::Clamp(Vector.Y, 0.f, 1.f);
92 Объявляет — const float ClampedZ = FMath::Clamp(Vector.Z, 0.f, 1.f);
93 Объявляет — const float ClampedW = FMath::Clamp(Vector.W, 0.f, 1.f);
95 Записывает в Color.R значение (uint8)FMath::RoundToInt(ClampedX * 255.f)
96 Записывает в Color.G значение (uint8)FMath::RoundToInt(ClampedY * 255.f)
97 Записывает в Color.B значение (uint8)FMath::RoundToInt(ClampedZ * 255.f)
98 Записывает в Color.A значение (uint8)FMath::RoundToInt(ClampedW * 255.f)
```

<a id="sym-206977"></a>

## AnimToTexture_Private::VectorToColor

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 103 · function

```
void AnimToTexture_Private::VectorToColor(const FVector3f & Vector,FVector4u16 & Color)
```

AST · строки 103–109

```
105 Записывает в Color.X значение FMath::RoundToInt(FMath::Clamp(Vector.X, 0.f, 1.f) * TNumericLimits<uint16>::Max())
106 Записывает в Color.Y значение FMath::RoundToInt(FMath::Clamp(Vector.Y, 0.f, 1.f) * TNumericLimits<uint16>::Max())
107 Записывает в Color.Z значение FMath::RoundToInt(FMath::Clamp(Vector.Z, 0.f, 1.f) * TNumericLimits<uint16>::Max())
108 Записывает в Color.W значение TNumericLimits<uint16>::Max()
```

<a id="sym-206978"></a>

## AnimToTexture_Private::VectorToColor

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 113 · function

```
void AnimToTexture_Private::VectorToColor(const FVector4f & Vector,FVector4u16 & Color)
```

AST · строки 113–119

```
115 Записывает в Color.X значение FMath::RoundToInt(FMath::Clamp(Vector.X, 0.f, 1.f) * TNumericLimits<uint16>::Max())
116 Записывает в Color.Y значение FMath::RoundToInt(FMath::Clamp(Vector.Y, 0.f, 1.f) * TNumericLimits<uint16>::Max())
117 Записывает в Color.Z значение FMath::RoundToInt(FMath::Clamp(Vector.Z, 0.f, 1.f) * TNumericLimits<uint16>::Max())
118 Записывает в Color.W значение FMath::RoundToInt(FMath::Clamp(Vector.W, 0.f, 1.f) * TNumericLimits<uint16>::Max())
```

<a id="sym-206979"></a>

## AnimToTexture_Private::WriteVectorsToTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 122 · function

```
bool AnimToTexture_Private::WriteVectorsToTexture(const TArray<V> & Vectors,const int32 NumFrames,const int32 RowsPerFrame,const int32 Height,const int32 Width,UTexture2D * Texture)
```

AST · строки 122–155

```
126 Если (!Texture || !NumFrames)
128   Возвращает false
132 Объявляет — const int32 NumElements = Vectors.Num() / NumFrames;
135 Объявляет — TArray<typename TextureSettings::ColorType> Pixels;
136 Вызывает Pixels.Init(TextureSettings::DefaultColor, Height * Width)
139 Цикл — for (int32 Frame = 0; Frame < NumFrames; Frame++)
141   Объявляет — const int32 BlockStart = RowsPerFrame * Width * Frame;
144   Цикл — for (int32 Index = 0; Index < NumElements; Index++)
146     Объявляет — const V& Vector = Vectors[NumElements * Frame + Index];
147     Объявляет — typename TextureSettings::ColorType& Pixel = Pixels[BlockStart + Index];
149     Вызывает VectorToColor<V, typename TextureSettings::ColorType>(Vector, Pixel)
154 Возвращает WriteToTexture<TextureSettings>(Texture, Height, Width, Pixels)
```

<a id="sym-206980"></a>

## AnimToTexture_Private::WriteSkinWeightsToTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 158 · function

```
bool AnimToTexture_Private::WriteSkinWeightsToTexture(const TArray<AnimToTexture_Private::VertexSkinWeightFour> & SkinWeights,const int32 NumBones,const int32 RowsPerFrame,const int32 Height,const int32 Width,UTexture2D * Texture)
```

AST · строки 158–202

```
161 Вызывает check(Texture)
163 Объявляет — const int32 NumVertices = SkinWeights.Num();
166 Объявляет — TArray<typename TextureSettings::ColorType> Pixels;
167 Вызывает Pixels.Init(TextureSettings::DefaultColor, Height * Width)
169 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
171   Объявляет — const VertexSkinWeightFour& VertexSkinWeight = SkinWeights[VertexIndex];
174   Объявляет — const FVector4f BoneIndices( (float)VertexSkinWeight.MeshBoneIndices[0] / float(NumBones), (float)VertexSkinWeight.MeshBoneIndices[1] / float(NumBones), (float)VertexSkinWeight.MeshBoneIndices[2] / float(NumBones), (float)VertexSkinWeight.MeshBoneIndices[3] / float(NumBones));
181   Объявляет — const FVector4f BoneWeights( (float)VertexSkinWeight.BoneWeights[0] / 255.f, (float)VertexSkinWeight.BoneWeights[1] / 255.f, (float)VertexSkinWeight.BoneWeights[2] / 255.f, (float)VertexSkinWeight.BoneWeights[3] / 255.f);
189   Объявляет — typename TextureSettings::ColorType& Pixel = Pixels[VertexIndex];
190   Вызывает VectorToColor<FVector4f, typename TextureSettings::ColorType>(BoneIndices, Pixel)
195   Объявляет — typename TextureSettings::ColorType& Pixel = Pixels[RowsPerFrame * Width + VertexIndex];
196   Вызывает VectorToColor<FVector4f, typename TextureSettings::ColorType>(BoneWeights, Pixel)
198 Операция — ;
201 Возвращает WriteToTexture<TextureSettings>(Texture, Height, Width, Pixels)
```

<a id="sym-206981"></a>

## AnimToTexture_Private::WriteToTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AnimToTextureUtils.h, строка 205 · function

```
bool AnimToTexture_Private::WriteToTexture(UTexture2D * Texture,const uint32 Height,const uint32 Width,const TArray<typename TextureSettings::ColorType> & Pixels)
```

AST · строки 205–277

```
210 Вызывает check(Texture)
217 Вызывает Texture->PreEditChange(nullptr)
221 Объявляет — FTexturePlatformData* PlatformData = Texture->GetPlatformData();
222 Если (!PlatformData)
224   Записывает в PlatformData значение new FTexturePlatformData()
225   Вызывает Texture->SetPlatformData(PlatformData)
227 Записывает в PlatformData->SizeX значение Width
228 Записывает в PlatformData->SizeY значение Height
229 Вызывает PlatformData->SetNumSlices(1)
230 Записывает в PlatformData->PixelFormat значение TextureSettings::PixelFormat
235 Объявляет — FTexture2DMipMap* Mip;
236 Если (PlatformData->Mips.IsEmpty())
238   Записывает в Mip значение new FTexture2DMipMap(0, 0)
239   Вызывает PlatformData->Mips.Add(Mip)
241 Иначе
243   Записывает в Mip значение &PlatformData->Mips[0]
246 Записывает в Mip->SizeX значение Width
247 Записывает в Mip->SizeY значение Height
248 Записывает в Mip->SizeZ значение 1
252 Вызывает Mip->BulkData.Lock(LOCK_READ_WRITE)
255 Объявляет — uint8* TextureData = (uint8*)Mip->BulkData.Realloc(Width * Height * sizeof(typename TextureSettings::ColorType));
258 Объявляет — const uint8* PixelsData = (uint8*)Pixels.GetData();
259 Вызывает FMemory::Memcpy(TextureData, PixelsData, Width * Height * sizeof(typename TextureSettings::ColorType))
262 Вызывает Mip->BulkData.Unlock()
265 Вызывает Texture->Source.Init(Width, Height, 1, 1, TextureSettings::TextureSourceFormat, PixelsData)
268 Записывает в Texture->SRGB значение 0
269 Записывает в Texture->Filter значение TextureFilter::TF_Nearest
270 Записывает в Texture->CompressionSettings значение TextureSettings::CompressionSettings
271 Записывает в Texture->MipGenSettings значение TextureMipGenSettings::TMGS_NoMipmaps
274 Вызывает Texture->PostEditChange()
276 Возвращает true
```

<a id="sym-206982"></a>

## UAssetDefinition_AnimToTexture::GetAssetDisplayName

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AssetDefinition_AnimToTexture.h, строка 16 · prototype

```
FText UAssetDefinition_AnimToTexture::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206917)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-206983"></a>

## UAssetDefinition_AnimToTexture::GetAssetColor

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AssetDefinition_AnimToTexture.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_AnimToTexture::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206918)

<a id="sym-206984"></a>

## UAssetDefinition_AnimToTexture::GetAssetClass

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AssetDefinition_AnimToTexture.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_AnimToTexture::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206919)

<a id="sym-206985"></a>

## UAssetDefinition_AnimToTexture::GetAssetCategories

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/Public/AssetDefinition_AnimToTexture.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AnimToTexture::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0207.md#sym-206920)

<a id="sym-206986"></a>

## FAnimDatabaseModule::StartupModule

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 50 · function

```
void FAnimDatabaseModule::StartupModule()
```

AST · строки 50–68

```
52 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FAnimDatabaseFrames::StaticStruct(), FAnimDatabaseFrameRanges::StaticStruct(), FAnimDatabaseFrameAttribute::StaticStruct(), };
59 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UAnimDatabase::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UAnimDatabaseIndex::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, };
65 Объявляет — FRigVMRegistry& RigVMRegistry = FRigVMRegistry::Get();
66 Вызывает RigVMRegistry.RegisterStructTypes(AllowedStructTypes)
67 Вызывает RigVMRegistry.RegisterObjectTypes(AllowedObjectTypes)
```

<a id="sym-206987"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 70 · prototype

```
IMPLEMENT_MODULE(FAnimDatabaseModule,AnimDatabase)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-206988"></a>

## UE::AnimDatabase::Private::LocationOrderFromStrings

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 76 · function

```
void UE::AnimDatabase::Private::LocationOrderFromStrings(TArray<int32> & LocationOrder,const FString & A,const FString & B,const FString & C)
```

AST · строки 76–85

```
78 Если (A == TEXT("Xposition") && B == TEXT("Yposition") && C == TEXT("Zposition"))
78   Записывает в LocationOrder значение { 0, 1, 2 }
78   Завершает вызов без значения
79 Иначе
79   Если (A == TEXT("Xposition") && B == TEXT("Zposition") && C == TEXT("Yposition"))
79     Записывает в LocationOrder значение { 0, 2, 1 }
79     Завершает вызов без значения
80   Иначе
80     Если (A == TEXT("Yposition") && B == TEXT("Xposition") && C == TEXT("Zposition"))
80       Записывает в LocationOrder значение { 1, 0, 2 }
80       Завершает вызов без значения
81     Иначе
81       Если (A == TEXT("Yposition") && B == TEXT("Zposition") && C == TEXT("Xposition"))
81         Записывает в LocationOrder значение { 1, 2, 0 }
81         Завершает вызов без значения
82       Иначе
82         Если (A == TEXT("Zposition") && B == TEXT("Xposition") && C == TEXT("Yposition"))
82           Записывает в LocationOrder значение { 2, 0, 1 }
82           Завершает вызов без значения
83         Иначе
83           Если (A == TEXT("Zposition") && B == TEXT("Yposition") && C == TEXT("Xposition"))
83             Записывает в LocationOrder значение { 2, 1, 0 }
83             Завершает вызов без значения
84           Иначе
84             Записывает в LocationOrder значение { 0, 1, 2 }
84             Завершает вызов без значения
```

<a id="sym-206989"></a>

## UE::AnimDatabase::Private::RotationOrderFromStrings

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 87 · function

```
EAnimDatabaseRotationOrder UE::AnimDatabase::Private::RotationOrderFromStrings(const FString & A,const FString & B,const FString & C)
```

AST · строки 87–96

```
89 Если (A == TEXT("Xrotation") && B == TEXT("Yrotation") && C == TEXT("Zrotation"))
89   Возвращает EAnimDatabaseRotationOrder::XYZ
90 Иначе
90   Если (A == TEXT("Xrotation") && B == TEXT("Zrotation") && C == TEXT("Yrotation"))
90     Возвращает EAnimDatabaseRotationOrder::XZY
91   Иначе
91     Если (A == TEXT("Yrotation") && B == TEXT("Xrotation") && C == TEXT("Zrotation"))
91       Возвращает EAnimDatabaseRotationOrder::YXZ
92     Иначе
92       Если (A == TEXT("Yrotation") && B == TEXT("Zrotation") && C == TEXT("Xrotation"))
92         Возвращает EAnimDatabaseRotationOrder::YZX
93       Иначе
93         Если (A == TEXT("Zrotation") && B == TEXT("Xrotation") && C == TEXT("Yrotation"))
93           Возвращает EAnimDatabaseRotationOrder::ZXY
94         Иначе
94           Если (A == TEXT("Zrotation") && B == TEXT("Yrotation") && C == TEXT("Xrotation"))
94             Возвращает EAnimDatabaseRotationOrder::ZYX
95           Иначе
95             Возвращает EAnimDatabaseRotationOrder::XYZ
```

<a id="sym-206990"></a>

## UE::AnimDatabase::Private::RotationOrderAxis

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 98 · function

```
FVector3f UE::AnimDatabase::Private::RotationOrderAxis(const EAnimDatabaseRotationOrder RotationOrder,const uint8 OrderIndex)
```

AST · строки 98–118

```
100 Вызывает check(OrderIndex >= 0 && OrderIndex < 3)
102 Выбор ветви — switch (RotationOrder)
104   Ветка EAnimDatabaseRotationOrder::XYZ
105     Выбор ветви — switch (OrderIndex)
105       Ветка 0
105         Возвращает FVector3f::XAxisVector
105       Ветка 1
105         Возвращает FVector3f::YAxisVector
105       Ветка 2
105         Возвращает FVector3f::ZAxisVector
105       Ветка default
105         Вызывает checkNoEntry()
105         Возвращает FVector3f::ZeroVector
106   Ветка EAnimDatabaseRotationOrder::XZY
107     Выбор ветви — switch (OrderIndex)
107       Ветка 0
107         Возвращает FVector3f::XAxisVector
107       Ветка 1
107         Возвращает FVector3f::ZAxisVector
107       Ветка 2
107         Возвращает FVector3f::YAxisVector
107       Ветка default
107         Вызывает checkNoEntry()
107         Возвращает FVector3f::ZeroVector
108   Ветка EAnimDatabaseRotationOrder::YXZ
109     Выбор ветви — switch (OrderIndex)
109       Ветка 0
109         Возвращает FVector3f::YAxisVector
109       Ветка 1
109         Возвращает FVector3f::XAxisVector
109       Ветка 2
109         Возвращает FVector3f::ZAxisVector
109       Ветка default
109         Вызывает checkNoEntry()
109         Возвращает FVector3f::ZeroVector
110   Ветка EAnimDatabaseRotationOrder::YZX
111     Выбор ветви — switch (OrderIndex)
111       Ветка 0
111         Возвращает FVector3f::YAxisVector
111       Ветка 1
111         Возвращает FVector3f::ZAxisVector
111       Ветка 2
111         Возвращает FVector3f::XAxisVector
111       Ветка default
111         Вызывает checkNoEntry()
111         Возвращает FVector3f::ZeroVector
112   Ветка EAnimDatabaseRotationOrder::ZXY
113     Выбор ветви — switch (OrderIndex)
113       Ветка 0
113         Возвращает FVector3f::ZAxisVector
113       Ветка 1
113         Возвращает FVector3f::XAxisVector
113       Ветка 2
113         Возвращает FVector3f::YAxisVector
113       Ветка default
113         Вызывает checkNoEntry()
113         Возвращает FVector3f::ZeroVector
114   Ветка EAnimDatabaseRotationOrder::ZYX
115     Выбор ветви — switch (OrderIndex)
115       Ветка 0
115         Возвращает FVector3f::ZAxisVector
115       Ветка 1
115         Возвращает FVector3f::YAxisVector
115       Ветка 2
115         Возвращает FVector3f::XAxisVector
115       Ветка default
115         Вызывает checkNoEntry()
115         Возвращает FVector3f::ZeroVector
116   Ветка default
116     Вызывает checkNoEntry()
116     Возвращает FVector3f::ZeroVector
```

<a id="sym-206991"></a>

## UE::AnimDatabase::Private::RotationOrderAxisName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 120 · function

```
const TCHAR * UE::AnimDatabase::Private::RotationOrderAxisName(const EAnimDatabaseRotationOrder RotationOrder,const uint8 OrderIndex)
```

AST · строки 120–138

```
122 Выбор ветви — switch (RotationOrder)
124   Ветка EAnimDatabaseRotationOrder::XYZ
125     Выбор ветви — switch (OrderIndex)
125       Ветка 0
125         Возвращает TEXT("X")
125       Ветка 1
125         Возвращает TEXT("Y")
125       Ветка 2
125         Возвращает TEXT("Z")
125       Ветка default
125         Вызывает checkNoEntry()
125         Возвращает TEXT("")
126   Ветка EAnimDatabaseRotationOrder::XZY
127     Выбор ветви — switch (OrderIndex)
127       Ветка 0
127         Возвращает TEXT("X")
127       Ветка 1
127         Возвращает TEXT("Z")
127       Ветка 2
127         Возвращает TEXT("Y")
127       Ветка default
127         Вызывает checkNoEntry()
127         Возвращает TEXT("")
128   Ветка EAnimDatabaseRotationOrder::YXZ
129     Выбор ветви — switch (OrderIndex)
129       Ветка 0
129         Возвращает TEXT("Y")
129       Ветка 1
129         Возвращает TEXT("X")
129       Ветка 2
129         Возвращает TEXT("Z")
129       Ветка default
129         Вызывает checkNoEntry()
129         Возвращает TEXT("")
130   Ветка EAnimDatabaseRotationOrder::YZX
131     Выбор ветви — switch (OrderIndex)
131       Ветка 0
131         Возвращает TEXT("Y")
131       Ветка 1
131         Возвращает TEXT("Z")
131       Ветка 2
131         Возвращает TEXT("X")
131       Ветка default
131         Вызывает checkNoEntry()
131         Возвращает TEXT("")
132   Ветка EAnimDatabaseRotationOrder::ZXY
133     Выбор ветви — switch (OrderIndex)
133       Ветка 0
133         Возвращает TEXT("Z")
133       Ветка 1
133         Возвращает TEXT("X")
133       Ветка 2
133         Возвращает TEXT("Y")
133       Ветка default
133         Вызывает checkNoEntry()
133         Возвращает TEXT("")
134   Ветка EAnimDatabaseRotationOrder::ZYX
135     Выбор ветви — switch (OrderIndex)
135       Ветка 0
135         Возвращает TEXT("Z")
135       Ветка 1
135         Возвращает TEXT("Y")
135       Ветка 2
135         Возвращает TEXT("X")
135       Ветка default
135         Вызывает checkNoEntry()
135         Возвращает TEXT("")
136   Ветка default
136     Вызывает checkNoEntry()
136     Возвращает TEXT("")
```

<a id="sym-206992"></a>

## UE::AnimDatabase::Private::QuatFromEuler

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 140 · function

```
FQuat4f UE::AnimDatabase::Private::QuatFromEuler(const FVector3f E,const EAnimDatabaseRotationOrder RotationOrder)
```

AST · строки 140–146

```
142 Объявляет — const FQuat4f Q0 = FQuat4f::MakeFromRotationVector(E.X * RotationOrderAxis(RotationOrder, 0));
143 Объявляет — const FQuat4f Q1 = FQuat4f::MakeFromRotationVector(E.Y * RotationOrderAxis(RotationOrder, 1));
144 Объявляет — const FQuat4f Q2 = FQuat4f::MakeFromRotationVector(E.Z * RotationOrderAxis(RotationOrder, 2));
145 Возвращает Q0 * Q1 * Q2
```

<a id="sym-206993"></a>

## UE::AnimDatabase::Private::QuatToEuler

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 148 · function

```
FVector3f UE::AnimDatabase::Private::QuatToEuler(const FQuat4f Q,const EAnimDatabaseRotationOrder RotationOrder)
```

AST · строки 148–196

```
150 Выбор ветви — switch (RotationOrder)
152   Ветка EAnimDatabaseRotationOrder::XYZ
154     Объявляет — const float X = FMath::Atan2(2 * (Q.W * Q.X - Q.Y * Q.Z), 1 - 2 * (Q.X * Q.X + Q.Y * Q.Y));
155     Объявляет — const float Y = FMath::Asin(FMath::Clamp(2 * (Q.X * Q.Z + Q.W * Q.Y), -1.0f, 1.0f));
156     Объявляет — const float Z = FMath::Atan2(2 * (Q.W * Q.Z - Q.X * Q.Y), 1 - 2 * (Q.Y * Q.Y + Q.Z * Q.Z));
157     Возвращает FVector3f(X, Y, Z)
159   Ветка EAnimDatabaseRotationOrder::XZY
161     Объявляет — const float X = FMath::Atan2(2 * (Q.W * Q.X + Q.Y * Q.Z), 1 - 2 * (Q.X * Q.X + Q.Z * Q.Z));
162     Объявляет — const float Y = FMath::Atan2(2 * (Q.W * Q.Y + Q.X * Q.Z), 1 - 2 * (Q.Y * Q.Y + Q.Z * Q.Z));
163     Объявляет — const float Z = FMath::Asin(FMath::Clamp(2 * (Q.W * Q.Z - Q.X * Q.Y), -1.0f, 1.0f));
164     Возвращает FVector3f(X, Z, Y)
166   Ветка EAnimDatabaseRotationOrder::YXZ
168     Объявляет — const float X = FMath::Asin(FMath::Clamp(2 * (Q.W * Q.X - Q.Y * Q.Z), -1.0f, 1.0f));
169     Объявляет — const float Y = FMath::Atan2(2 * (Q.X * Q.Z + Q.W * Q.Y), 1 - 2 * (Q.X * Q.X + Q.Y * Q.Y));
170     Объявляет — const float Z = FMath::Atan2(2 * (Q.X * Q.Y + Q.W * Q.Z), 1 - 2 * (Q.X * Q.X + Q.Z * Q.Z));
171     Возвращает FVector3f(Y, X, Z)
173   Ветка EAnimDatabaseRotationOrder::YZX
175     Объявляет — const float X = FMath::Atan2(2 * (Q.W * Q.X - Q.Y * Q.Z), 1 - 2 * (Q.X * Q.X + Q.Z * Q.Z));
176     Объявляет — const float Y = FMath::Atan2(2 * (Q.W * Q.Y - Q.X * Q.Z), 1 - 2 * (Q.Y * Q.Y + Q.Z * Q.Z));
177     Объявляет — const float Z = FMath::Asin(FMath::Clamp(2 * (Q.X * Q.Y + Q.W * Q.Z), -1.0f, 1.0f));
178     Возвращает FVector3f(Y, Z, X)
180   Ветка EAnimDatabaseRotationOrder::ZXY
182     Объявляет — const float X = FMath::Asin(FMath::Clamp(2 * (Q.W * Q.X + Q.Y * Q.Z), -1.0f, 1.0f));
183     Объявляет — const float Y = FMath::Atan2(2 * (Q.W * Q.Y - Q.X * Q.Z), 1 - 2 * (Q.X * Q.X + Q.Y * Q.Y));
184     Объявляет — const float Z = FMath::Atan2(2 * (Q.W * Q.Z - Q.X * Q.Y), 1 - 2 * (Q.X * Q.X + Q.Z * Q.Z));
185     Возвращает FVector3f(Z, X, Y)
187   Ветка EAnimDatabaseRotationOrder::ZYX
189     Объявляет — const float X = FMath::Atan2(2 * (Q.W * Q.X + Q.Y * Q.Z), 1 - 2 * (Q.X * Q.X + Q.Y * Q.Y));
190     Объявляет — const float Y = FMath::Asin(FMath::Clamp(2 * (Q.W * Q.Y - Q.X * Q.Z), -1.0f, 1.0f));
191     Объявляет — const float Z = FMath::Atan2(2 * (Q.W * Q.Z + Q.X * Q.Y), 1 - 2 * (Q.Y * Q.Y + Q.Z * Q.Z));
192     Возвращает FVector3f(Z, Y, X)
194   Ветка default
194     Вызывает checkNoEntry()
194     Возвращает FVector3f::ZeroVector
```

<a id="sym-206994"></a>

## UE::AnimDatabase::Private::ExtractRoot

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 198 · function

```
FTransform UE::AnimDatabase::Private::ExtractRoot(const UAnimSequence * AnimSequence,const float Time,const FTransform & ReferenceTransform)
```

AST · строки 198–218

```
200 Если (AnimSequence->bEnableRootMotion)
202   Объявляет — FAnimExtractContext Context;
203   Записывает в Context.bExtractRootMotion значение false
204   Ветка препроцессора — #if WITH_EDITOR
205     Записывает в Context.bExtractWithRootMotionProvider значение false
206     Записывает в Context.bIgnoreRootLock значение false
208   Записывает в Context.bLooping значение false
209   Записывает в Context.CurrentTime значение Time
210   Записывает в Context.DeltaTimeRecord значение FDeltaTimeRecord(0.0f)
212   Возвращает ReferenceTransform.Inverse() * AnimSequence->ExtractRootTrackTransform(Context, nullptr)
214 Иначе
216   Возвращает FTransform::Identity
```

<a id="sym-206995"></a>

## UE::AnimDatabase::Private::MirrorRootTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 220 · function

```
FTransform UE::AnimDatabase::Private::MirrorRootTransform(const FTransform & Transform,const EAxis::Type MirrorAxis,const FQuat & ComponentSpaceRefRotation)
```

AST · строки 220–229

```
222 Объявляет — const FVector T = FAnimationRuntime::MirrorVector(Transform.GetTranslation(), MirrorAxis);
224 Объявляет — FQuat Q = Transform.GetRotation();
225 Записывает в Q значение FAnimationRuntime::MirrorQuat(Q, MirrorAxis)
226 Записывает в Q значение Q * FAnimationRuntime::MirrorQuat(ComponentSpaceRefRotation, MirrorAxis).Inverse() * ComponentSpaceRefRotation
228 Возвращает FTransform(Q, T, Transform.GetScale3D())
```

<a id="sym-206996"></a>

## UE::AnimDatabase::Private::ExtractRoot

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 231 · function

```
void UE::AnimDatabase::Private::ExtractRoot(const TLearningArrayView<1,FVector> OutLocations,const TLearningArrayView<1,FQuat4f> OutRotations,const TLearningArrayView<1,FVector3f> OutScales,const UAnimSequence * AnimSequence,const int32 FrameStart,const UMirrorDataTable * MirrorDataTable,const bool bMirrored)
```

AST · строки 231–270

```
240 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::Private::ExtractRoot)
242 Объявляет — const int32 FrameNum = OutLocations.Num();
244 Объявляет — const float DeltaTime = 1.0f / FMath::Max(AnimSequence->GetSamplingFrameRate().AsDecimal(), UE_SMALL_NUMBER);
245 Объявляет — const FTransform ReferenceTransform = AnimSequence->GetSkeleton() ? AnimSequence->GetSkeleton()->GetReferenceSkeleton().GetRefBonePose()[0] : FTransform::Identity;
249 Если (bMirrored)
251   Объявляет — const EAxis::Type MirrorAxis = MirrorDataTable->MirrorAxis;
252   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
254     Объявляет — const FTransform Transform = MirrorRootTransform(ExtractRoot(AnimSequence, (FrameStart + FrameIdx) * DeltaTime, ReferenceTransform), MirrorAxis, ReferenceTransform.GetRotation());
255     Записывает в OutLocations[FrameIdx] значение Transform.GetLocation()
256     Записывает в OutRotations[FrameIdx] значение (FQuat4f)Transform.GetRotation()
257     Записывает в OutScales[FrameIdx] значение (FVector3f)Transform.GetScale3D()
260 Иначе
262   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
264     Объявляет — const FTransform Transform = ExtractRoot(AnimSequence, (FrameStart + FrameIdx) * DeltaTime, ReferenceTransform);
265     Записывает в OutLocations[FrameIdx] значение Transform.GetLocation()
266     Записывает в OutRotations[FrameIdx] значение (FQuat4f)Transform.GetRotation()
267     Записывает в OutScales[FrameIdx] значение (FVector3f)Transform.GetScale3D()
```

<a id="sym-206997"></a>

## UE::AnimDatabase::Private::ExtractRootLocations

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 272 · function

```
void UE::AnimDatabase::Private::ExtractRootLocations(const TLearningArrayView<1,FVector> OutLocations,const UAnimSequence * AnimSequence,const int32 FrameStart,const UMirrorDataTable * MirrorDataTable,const bool bMirrored)
```

AST · строки 272–303

```
279 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::Private::ExtractRootLocations)
281 Объявляет — const int32 FrameNum = OutLocations.Num();
283 Объявляет — const float DeltaTime = 1.0f / FMath::Max(AnimSequence->GetSamplingFrameRate().AsDecimal(), UE_SMALL_NUMBER);
284 Объявляет — const FTransform ReferenceTransform = AnimSequence->GetSkeleton() ? AnimSequence->GetSkeleton()->GetReferenceSkeleton().GetRefBonePose()[0] : FTransform::Identity;
288 Если (bMirrored)
290   Объявляет — const EAxis::Type MirrorAxis = MirrorDataTable->MirrorAxis;
291   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
293     Записывает в OutLocations[FrameIdx] значение MirrorRootTransform(ExtractRoot(AnimSequence, (FrameStart + FrameIdx) * DeltaTime, ReferenceTransform), MirrorAxis, ReferenceTransform.GetRotation()).GetLocation()
296 Иначе
298   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
300     Записывает в OutLocations[FrameIdx] значение ExtractRoot(AnimSequence, (FrameStart + FrameIdx) * DeltaTime, ReferenceTransform).GetLocation()
```

<a id="sym-206998"></a>

## UE::AnimDatabase::Private::ExtractRootRotations

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 305 · function

```
void UE::AnimDatabase::Private::ExtractRootRotations(const TLearningArrayView<1,FQuat4f> OutRotations,const UAnimSequence * AnimSequence,const int32 FrameStart,const UMirrorDataTable * MirrorDataTable,const bool bMirrored)
```

AST · строки 305–336

```
312 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::Private::ExtractRootRotations)
314 Объявляет — const int32 FrameNum = OutRotations.Num();
316 Объявляет — const float DeltaTime = 1.0f / FMath::Max(AnimSequence->GetSamplingFrameRate().AsDecimal(), UE_SMALL_NUMBER);
317 Объявляет — const FTransform ReferenceTransform = AnimSequence->GetSkeleton() ? AnimSequence->GetSkeleton()->GetReferenceSkeleton().GetRefBonePose()[0] : FTransform::Identity;
321 Если (bMirrored)
323   Объявляет — const EAxis::Type MirrorAxis = MirrorDataTable->MirrorAxis;
324   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
326     Записывает в OutRotations[FrameIdx] значение (FQuat4f)MirrorRootTransform(ExtractRoot(AnimSequence, (FrameStart + FrameIdx) * DeltaTime, ReferenceTransform), MirrorAxis, ReferenceTransform.GetRotation()).GetRotation()
329 Иначе
331   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
333     Записывает в OutRotations[FrameIdx] значение (FQuat4f)ExtractRoot(AnimSequence, (FrameStart + FrameIdx) * DeltaTime, ReferenceTransform).GetRotation()
```

<a id="sym-206999"></a>

## UE::AnimDatabase::Private::ExtractRootDirections

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 338 · function

```
void UE::AnimDatabase::Private::ExtractRootDirections(const TLearningArrayView<1,FVector3f> OutDirections,const UAnimSequence * AnimSequence,const int32 FrameStart,const UMirrorDataTable * MirrorDataTable,const bool bMirrored,const FVector3f ForwardVector)
```

AST · строки 338–370

```
346 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::Private::ExtractRootDirections)
348 Объявляет — const int32 FrameNum = OutDirections.Num();
350 Объявляет — const float DeltaTime = 1.0f / FMath::Max(AnimSequence->GetSamplingFrameRate().AsDecimal(), UE_SMALL_NUMBER);
351 Объявляет — const FTransform ReferenceTransform = AnimSequence->GetSkeleton() ? AnimSequence->GetSkeleton()->GetReferenceSkeleton().GetRefBonePose()[0] : FTransform::Identity;
355 Если (bMirrored)
357   Объявляет — const EAxis::Type MirrorAxis = MirrorDataTable->MirrorAxis;
358   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
360     Записывает в OutDirections[FrameIdx] значение ((FVector3f)MirrorRootTransform(ExtractRoot(AnimSequence, (FrameStart + FrameIdx) * DeltaTime, ReferenceTransform), MirrorAxis, ReferenceTransform.GetRotation()).TransformVectorNoScale((FVector)ForwardVector)).GetSafeNormal()
363 Иначе
365   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
367     Записывает в OutDirections[FrameIdx] значение ((FVector3f)ExtractRoot(AnimSequence, (FrameStart + FrameIdx) * DeltaTime, ReferenceTransform).TransformVectorNoScale((FVector)ForwardVector)).GetSafeNormal()
```

<a id="sym-207000"></a>

## UE::AnimDatabase::Private::ExtractBoneTransforms

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabase.cpp, строка 372 · function

```
void UE::AnimDatabase::Private::ExtractBoneTransforms(const TLearningArrayView<2,FVector3f> OutBoneLocations,const TLearningArrayView<2,FQuat4f> OutBoneRotations,const TLearningArrayView<2,FVector3f> OutBoneScales,const UAnimSequence * AnimSequence,const int32 FrameStart,const UMirrorDataTable * MirrorDataTable,const bool bMirrored,const UE::Learning::FIndexSet BoneIndices)
```

AST · строки 372–508

```
382 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::Private::ExtractBoneTransforms)
384 Вызывает check(OutBoneLocations.Num<1>() == BoneIndices.Num())
385 Вызывает check(OutBoneRotations.Num<1>() == BoneIndices.Num())
386 Вызывает check(OutBoneScales.Num<1>() == BoneIndices.Num())
387 Вызывает check(UE::AnimDatabase::Math::BoneIndicesAreSortedAndUnique(BoneIndices))
388 Вызывает check(AnimSequence && AnimSequence->GetSkeleton())
390 Объявляет — const int32 FrameNum = OutBoneLocations.Num<0>();
391 Объявляет — const int32 BoneNum = OutBoneLocations.Num<1>();
392 Объявляет — const float SequenceFrameTime = 1.0f / FMath::Max(AnimSequence->GetSamplingFrameRate().AsDecimal(), UE_SMALL_NUMBER);
394 Объявляет — TArray<FBoneIndexType, TInlineAllocator<256>> ContainerBoneIndices;
395 Вызывает ContainerBoneIndices.Empty(bMirrored ? BoneNum * 4 + 1 : BoneNum + 1)
396 Вызывает ContainerBoneIndices.AddUnique(0)
399 Если (bMirrored)
401   Объявляет — TCustomBoneIndexArray<FSkeletonPoseBoneIndex, FSkeletonPoseBoneIndex> MirrorBoneIndexes;
402   Вызывает MirrorDataTable->FillMirrorBoneIndexes(AnimSequence->GetSkeleton(), MirrorBoneIndexes)
404   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
407     Вызывает ContainerBoneIndices.AddUnique(BoneIndices[BoneIdx])
409     Объявляет — int32 ParentBoneIndex = AnimSequence->GetSkeleton()->GetReferenceSkeleton().GetParentIndex(BoneIndices[BoneIdx]);
410     Цикл с условием — while (ParentBoneIndex != INDEX_NONE)
412       Вызывает ContainerBoneIndices.AddUnique(ParentBoneIndex)
413       Записывает в ParentBoneIndex значение AnimSequence->GetSkeleton()->GetReferenceSkeleton().GetParentIndex(ParentBoneIndex)
417     Объявляет — const int32 MirrorBoneIndex = MirrorBoneIndexes[BoneIndices[BoneIdx]].GetInt();
418     Если (MirrorBoneIndex != INDEX_NONE)
420       Вызывает ContainerBoneIndices.AddUnique(MirrorBoneIndex)
422       Объявляет — int32 MirrorParentBoneIndex = AnimSequence->GetSkeleton()->GetReferenceSkeleton().GetParentIndex(MirrorBoneIndex);
423       Цикл с условием — while (MirrorParentBoneIndex != INDEX_NONE)
425         Вызывает ContainerBoneIndices.AddUnique(MirrorParentBoneIndex)
426         Записывает в MirrorParentBoneIndex значение AnimSequence->GetSkeleton()->GetReferenceSkeleton().GetParentIndex(MirrorParentBoneIndex)
431 Иначе
433   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
435     Вызывает ContainerBoneIndices.AddUnique(BoneIndices[BoneIdx])
441 Вызывает ContainerBoneIndices.Sort()
446 Объявляет — TArray<int32, TInlineAllocator<256>> DesiredToContainerBoneIndices;
447 Вызывает DesiredToContainerBoneIndices.SetNumUninitialized(BoneNum)
449 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
451   Записывает в DesiredToContainerBoneIndices[BoneIdx] значение ContainerBoneIndices.Find(BoneIndices[BoneIdx])
452   Вызывает check(DesiredToContainerBoneIndices[BoneIdx] != INDEX_NONE)
457 Объявляет — FMemMark Mark(FMemStack::Get());
459 Объявляет — FBoneContainer BoneContainer;
460 Вызывает BoneContainer.InitializeTo(ContainerBoneIndices, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *AnimSequence->GetSkeleton())
461 Вызывает BoneContainer.SetUseRAWData(false)
463 Объявляет — FCompactPose Pose;
464 Объявляет — FBlendedCurve Curves;
465 Объявляет — UE::Anim::FStackAttributeContainer Attributes;
466 Объявляет — FAnimationPoseData PoseData(Pose, Curves, Attributes);
468 Вызывает Pose.SetBoneContainer(&BoneContainer)
469 Вызывает Curves.InitFrom(BoneContainer)
471 Объявляет — TCustomBoneIndexArray<FCompactPoseBoneIndex, FCompactPoseBoneIndex> CompactPoseMirrorBones;
472 Объявляет — TCustomBoneIndexArray<FQuat, FCompactPoseBoneIndex> ComponentSpaceRefRotations;
474 Если (bMirrored)
476   Вызывает MirrorDataTable->FillCompactPoseAndComponentRefRotations( BoneContainer, CompactPoseMirrorBones, ComponentSpaceRefRotations)
482 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
484   Объявляет — FDeltaTimeRecord DeltaTimeRecord;
485   Вызывает DeltaTimeRecord.Set(((FrameStart + FrameIdx) * SequenceFrameTime) - SequenceFrameTime, SequenceFrameTime)
487   Объявляет — FAnimExtractContext ExtractionCtx((double)((FrameStart + FrameIdx) * SequenceFrameTime), false, DeltaTimeRecord, false);
488   Записывает в ExtractionCtx.bExtractRootMotion значение false
489   Ветка препроцессора — #if WITH_EDITOR
490     Записывает в ExtractionCtx.bExtractWithRootMotionProvider значение false
492   Записывает в ExtractionCtx.bLooping значение false
494   Вызывает AnimSequence->GetAnimationPose(PoseData, ExtractionCtx)
496   Если (bMirrored)
498     Вызывает FAnimationRuntime::MirrorPose(Pose, MirrorDataTable->MirrorAxis, CompactPoseMirrorBones, ComponentSpaceRefRotations)
501   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
503     Записывает в OutBoneLocations[FrameIdx][BoneIdx] значение (FVector3f)Pose.GetBones()[DesiredToContainerBoneIndices[BoneIdx]].GetLocation()
504     Записывает в OutBoneRotations[FrameIdx][BoneIdx] значение (FQuat4f)Pose.GetBones()[DesiredToContainerBoneIndices[BoneIdx]].GetRotation()
505     Записывает в OutBoneScales[FrameIdx][BoneIdx] значение (FVector3f)Pose.GetBones()[DesiredToContainerBoneIndices[BoneIdx]].GetScale3D()
```

