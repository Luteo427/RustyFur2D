# Записи 440001–441000

[По модулям](README.md) · [Предыдущий том](symbols-0440.md) · [Следующий том](symbols-0442.md)

<a id="sym-440001"></a>

## ElectraDecodersUtil::MPEG::FESDescriptor::GetMaxBitrate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 26 · function

```
uint32 ElectraDecodersUtil::MPEG::FESDescriptor::GetMaxBitrate() const
```

AST · строки 26–27

```
27 Возвращает MaxBitrate
```

<a id="sym-440002"></a>

## ElectraDecodersUtil::MPEG::FESDescriptor::GetAvgBitrate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 29 · function

```
uint32 ElectraDecodersUtil::MPEG::FESDescriptor::GetAvgBitrate() const
```

AST · строки 29–30

```
30 Возвращает AvgBitrate
```

<a id="sym-440003"></a>

## ElectraDecodersUtil::MPEG::FESDescriptor::GetObjectTypeID

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 53 · function

```
FObjectTypeID ElectraDecodersUtil::MPEG::FESDescriptor::GetObjectTypeID() const
```

AST · строки 53–54

```
54 Возвращает ObjectTypeID
```

<a id="sym-440004"></a>

## ElectraDecodersUtil::MPEG::FESDescriptor::GetStreamType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 56 · function

```
FStreamType ElectraDecodersUtil::MPEG::FESDescriptor::GetStreamType() const
```

AST · строки 56–57

```
57 Возвращает StreamTypeID
```

<a id="sym-440005"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::FAACDecoderConfigurationRecord

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 77 · prototype

```
UE_API ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::FAACDecoderConfigurationRecord()
```

[Разбор связанной реализации](symbols-0440.md#sym-439529)

<a id="sym-440006"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::ParseFrom

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 79 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::ParseFrom(const void * Data,int64 Size)
```

[Разбор связанной реализации](symbols-0440.md#sym-439533)

<a id="sym-440007"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 80 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::Reset()
```

[Разбор связанной реализации](symbols-0440.md#sym-439530)

<a id="sym-440008"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 81 · prototype

```
UE_API const TArray<uint8> & ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetCodecSpecificData() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439532)

<a id="sym-440009"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 83 · function

```
bool ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::Parse(const TConstArrayView<uint8> & InDCR)
```

AST · строки 83–84

```
84 Возвращает ParseFrom(InDCR.GetData(), InDCR.Num())
```

<a id="sym-440010"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::SetRawData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 86 · function

```
void ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::SetRawData(const TArray<uint8> & InRawData)
```

Выполняет присваивание RawData из InRawData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–87

```
87 Записывает в RawData значение InRawData
```

<a id="sym-440011"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetRawData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 89 · function

```
const TArray<uint8> & ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetRawData() const
```

Границы Ctags · строки 89–90

```
90 Возвращает RawData
```

<a id="sym-440012"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetCodecSpecifierRFC6381

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 92 · function

```
FString ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetCodecSpecifierRFC6381() const
```

AST · строки 92–93

```
93 Возвращает FString::Printf(TEXT("mp4a.40.%u"), ExtAOT ? ExtAOT : AOT)
```

<a id="sym-440013"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 95 · prototype

```
UE_API FString ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetFormatInfo() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439531)

<a id="sym-440014"></a>

## ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 136 · prototype

```
int32 ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration(uint32 InChannelConfiguration)
```

[Разбор связанной реализации](symbols-0440.md#sym-439523)

<a id="sym-440015"></a>

## ElectraDecodersUtil::MPEG::AACUtils::GetSampleRateFromFrequenceIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 137 · prototype

```
int32 ElectraDecodersUtil::MPEG::AACUtils::GetSampleRateFromFrequenceIndex(uint32 InSamplingFrequencyIndex)
```

[Разбор связанной реализации](symbols-0440.md#sym-439524)

<a id="sym-440016"></a>

## ElectraDecodersUtil::MPEG::AACUtils::ParseADTSHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 139 · prototype

```
bool ElectraDecodersUtil::MPEG::AACUtils::ParseADTSHeader(ADTSheader & OutHeader,const TConstArrayView<uint8> & InHeaderData)
```

[Разбор связанной реализации](symbols-0440.md#sym-439525)

<a id="sym-440017"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::HasValidSync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 146 · prototype

```
bool ElectraDecodersUtil::MPEG::UtilsMPEG123::HasValidSync(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439534)

Комментарий исходника

```
Raw bit methods
```

<a id="sym-440018"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersionId

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 147 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersionId(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439535)

<a id="sym-440019"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayerIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 148 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayerIndex(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439536)

<a id="sym-440020"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrateIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 149 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrateIndex(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439537)

<a id="sym-440021"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRateIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 150 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRateIndex(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439538)

<a id="sym-440022"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelMode

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 151 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelMode(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439539)

<a id="sym-440023"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetNumPaddingBytes

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 152 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetNumPaddingBytes(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439540)

<a id="sym-440024"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 156 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersion(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439541)

Комментарий исходника

```
Convenience methods
```

<a id="sym-440025"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 157 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayer(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439542)

<a id="sym-440026"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 158 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrate(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439543)

<a id="sym-440027"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 159 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRate(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439544)

<a id="sym-440028"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 160 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439545)

<a id="sym-440029"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplesPerFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 162 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplesPerFrame(uint32 InFrameHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439547)

<a id="sym-440030"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 163 · prototype

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize(uint32 InFrameHeader,int32 InForcedPadding=-1)
```

[Разбор связанной реализации](symbols-0440.md#sym-439546)

<a id="sym-440031"></a>

## ElectraDecodersUtil::MPEG::ExtractSEIMessages

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 39 · prototype

```
bool ElectraDecodersUtil::MPEG::ExtractSEIMessages(TArray<FSEIMessage> & OutMessages,const void * InBitstream,uint64 InBitstreamLength,ESEIStreamType StreamType,bool bIsPrefixSEI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439551)

<a id="sym-440032"></a>

## ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume::operator ==

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 50 · function

```
bool ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume::operator ==(const FSEImastering_display_colour_volume & rhs) const
```

AST · строки 50–62

```
52 Возвращает display_primaries_x[0] == rhs.display_primaries_x[0] && display_primaries_y[0] == rhs.display_primaries_y[0] && display_primaries_x[1] == rhs.display_primaries_x[1] && display_primaries_y[1] == rhs.display_primaries_y[1] && display_primaries_x[2] == rhs.display_primaries_x[2] && display_primaries_y[2] == rhs.display_primaries_y[2] && white_point_x == rhs.white_point_x && white_point_y == rhs.white_point_y && max_display_mastering_luminance == rhs.max_display_mastering_luminance && min_display_mastering_luminance == rhs.min_display_mastering_luminance
```

<a id="sym-440033"></a>

## ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume::operator !=

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 63 · function

```
bool ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume::operator !=(const FSEImastering_display_colour_volume & rhs) const
```

AST · строки 63–66

```
65 Возвращает !operator==(rhs)
```

<a id="sym-440034"></a>

## ElectraDecodersUtil::MPEG::ParseFromSEIMessage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 68 · prototype

```
bool ElectraDecodersUtil::MPEG::ParseFromSEIMessage(FSEImastering_display_colour_volume & OutMDCV,const FSEIMessage & InMessage)
```

[Разбор связанной реализации](symbols-0440.md#sym-439553)

<a id="sym-440035"></a>

## ElectraDecodersUtil::MPEG::ParseFromMDCVBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 69 · prototype

```
bool ElectraDecodersUtil::MPEG::ParseFromMDCVBox(FSEImastering_display_colour_volume & OutMDCV,const TConstArrayView<uint8> & InMDCVBox)
```

[Разбор связанной реализации](symbols-0440.md#sym-439554)

<a id="sym-440036"></a>

## ElectraDecodersUtil::MPEG::BuildMDCVBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 70 · prototype

```
TArray<uint8> ElectraDecodersUtil::MPEG::BuildMDCVBox(const FSEImastering_display_colour_volume & InFromDisplayColorVolume)
```

[Разбор связанной реализации](symbols-0440.md#sym-439555)

<a id="sym-440037"></a>

## ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info::operator ==

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 76 · function

```
bool ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info::operator ==(const FSEIcontent_light_level_info & rhs) const
```

AST · строки 76–79

```
78 Возвращает max_content_light_level == rhs.max_content_light_level && max_pic_average_light_level == rhs.max_pic_average_light_level
```

<a id="sym-440038"></a>

## ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info::operator !=

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 80 · function

```
bool ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info::operator !=(const FSEIcontent_light_level_info & rhs) const
```

AST · строки 80–83

```
82 Возвращает !operator==(rhs)
```

<a id="sym-440039"></a>

## ElectraDecodersUtil::MPEG::ParseFromSEIMessage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 85 · prototype

```
bool ElectraDecodersUtil::MPEG::ParseFromSEIMessage(FSEIcontent_light_level_info & OutCLLI,const FSEIMessage & InMessage)
```

[Разбор связанной реализации](symbols-0440.md#sym-439556)

<a id="sym-440040"></a>

## ElectraDecodersUtil::MPEG::ParseFromCOLLBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 86 · prototype

```
bool ElectraDecodersUtil::MPEG::ParseFromCOLLBox(FSEIcontent_light_level_info & OutCLLI,const TConstArrayView<uint8> & InCOLLBox)
```

[Разбор связанной реализации](symbols-0440.md#sym-439557)

<a id="sym-440041"></a>

## ElectraDecodersUtil::MPEG::ParseFromCLLIBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 87 · prototype

```
bool ElectraDecodersUtil::MPEG::ParseFromCLLIBox(FSEIcontent_light_level_info & OutCLLI,const TConstArrayView<uint8> & InCLLIBox)
```

[Разбор связанной реализации](symbols-0440.md#sym-439558)

<a id="sym-440042"></a>

## ElectraDecodersUtil::MPEG::BuildCLLIBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 88 · prototype

```
TArray<uint8> ElectraDecodersUtil::MPEG::BuildCLLIBox(const FSEIcontent_light_level_info & InFromContentLightLevel)
```

[Разбор связанной реализации](symbols-0440.md#sym-439559)

<a id="sym-440043"></a>

## ElectraDecodersUtil::MPEG::ParseFromSEIMessage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 94 · prototype

```
bool ElectraDecodersUtil::MPEG::ParseFromSEIMessage(FSEIalternative_transfer_characteristics & OutATC,const FSEIMessage & InMessage)
```

[Разбор связанной реализации](symbols-0440.md#sym-439560)

<a id="sym-440044"></a>

## ElectraDecodersUtil::MPEG::ParseFromCOLRBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 127 · prototype

```
bool ElectraDecodersUtil::MPEG::ParseFromCOLRBox(FCommonColorimetry & OutColorimetry,const TConstArrayView<uint8> & InCOLRBox)
```

[Разбор связанной реализации](symbols-0440.md#sym-439561)

<a id="sym-440045"></a>

## ElectraDecodersUtil::MPEG::BuildCOLRBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo.h, строка 128 · prototype

```
TArray<uint8> ElectraDecodersUtil::MPEG::BuildCOLRBox(const FCommonColorimetry & InFromColorimetry)
```

[Разбор связанной реализации](symbols-0440.md#sym-439562)

<a id="sym-440046"></a>

## ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 30 · prototype

```
bool ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs(TArray<FNaluInfo> & OutNALUs,const uint8 * InBitstream,uint64 InBitstreamLength)
```

[Разбор связанной реализации](symbols-0440.md#sym-439565)

<a id="sym-440047"></a>

## ElectraDecodersUtil::MPEG::H264::FRBSP::FRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 34 · function

```
ElectraDecodersUtil::MPEG::H264::FRBSP::FRBSP(uint64 InDataSize)
```

AST · строки 34–37

```
36 Вызывает Data.SetNumUninitialized((int32)InDataSize)
```

<a id="sym-440048"></a>

## ElectraDecodersUtil::MPEG::H264::FRBSP::TrimToBitstream

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 38 · function

```
void ElectraDecodersUtil::MPEG::H264::FRBSP::TrimToBitstream(const Electra::FBitstreamReader & InBSR)
```

AST · строки 38–50

```
40 Если (InBSR.IsByteAligned())
42   Вызывает Data.SetNum((int32) InBSR.GetBytePosition())
44 Иначе
46   Объявляет — const uint8 Mask = 0xffU << (8 - InBSR.GetBitPosition());
47   Вызывает Data.SetNum((int32) InBSR.GetBytePosition() + 1)
48   Обновляет Data.Last() операцией &= с Mask
```

<a id="sym-440049"></a>

## ElectraDecodersUtil::MPEG::H264::EBSPtoRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 54 · prototype

```
uint64 ElectraDecodersUtil::MPEG::H264::EBSPtoRBSP(TArray<uint64> & OutRemovedInBufPos,uint8 * OutBuf,const uint8 * InBuf,uint64 InNumBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439563)

<a id="sym-440050"></a>

## ElectraDecodersUtil::MPEG::H264::MakeRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 55 · prototype

```
TUniquePtr<FRBSP> ElectraDecodersUtil::MPEG::H264::MakeRBSP(const uint8 * InData,uint64 InDataSize)
```

[Разбор связанной реализации](symbols-0440.md#sym-439564)

<a id="sym-440051"></a>

## ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::FBitstreamReaderH264

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 60 · prototype

```
ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::FBitstreamReaderH264()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440052"></a>

## ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::FBitstreamReaderH264

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 61 · function

```
ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::FBitstreamReaderH264(const uint8 * InData,uint64 InDataSize)
```

AST · строки 61–63

```
62 Инициализирует — : Electra::FBitstreamReader(InData, InDataSize)
63 Пустое тело функции.
```

<a id="sym-440053"></a>

## ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::ue_v

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 65 · function

```
uint32 ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::ue_v()
```

AST · строки 65–77

```
67 Объявляет — int32 lz = -1;
68 Цикл — for(uint32 b=0; b==0 && GetRemainingBits(); ++lz)
70   Записывает в b значение GetBits(1)
72 Если (lz >= 0 && GetRemainingBits() >= lz)
74   Возвращает ((1 << lz) | GetBits(lz)) - 1
76 Возвращает 0
```

<a id="sym-440054"></a>

## ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::se_v

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 78 · function

```
int32 ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::se_v()
```

AST · строки 78–82

```
80 Объявляет — uint32 c = ue_v();
81 Возвращает c & 1 ? int32((c + 1) >> 1) : -int32((c + 1) >> 1)
```

<a id="sym-440055"></a>

## ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::GetData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 84 · function

```
const uint8 * ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::GetData() const
```

AST · строки 84–87

```
86 Возвращает static_cast<const uint8*>(GetRemainingData())
```

<a id="sym-440056"></a>

## ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::more_rbsp_data

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 89 · function

```
bool ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264::more_rbsp_data()
```

AST · строки 89–105

```
92 Объявляет — uint64 NumBitsRemaining = GetRemainingBits();
93 Если (NumBitsRemaining > 16 || PeekBits(1) == 0)
95   Возвращает true
97 Объявляет — uint32 Remainder = PeekBits(NumBitsRemaining);
99 Объявляет — uint64 Pos = 0;
100 Цикл — for(; Pos<NumBitsRemaining && (Remainder & 1) == 0; ++Pos)
102   Обновляет Remainder операцией >>= с 1
104 Возвращает NumBitsRemaining > Pos+1
```

<a id="sym-440057"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::FSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 110 · function

```
ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::FSequenceParameterSet()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает Reset()
```

<a id="sym-440058"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 114 · function

```
void ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::Reset()
```

AST · строки 114–193

```
116 Вызывает ProcessedBitstream.Empty()
118 Записывает в profile_idc значение 0
119 Записывает в constraint_set0_flag значение 0
120 Записывает в constraint_set1_flag значение 0
121 Записывает в constraint_set2_flag значение 0
122 Записывает в constraint_set3_flag значение 0
123 Записывает в constraint_set4_flag значение 0
124 Записывает в constraint_set5_flag значение 0
125 Записывает в level_idc значение 0
126 Записывает в seq_parameter_set_id значение 0
127 Записывает в chroma_format_idc значение 1
128 Записывает в separate_colour_plane_flag значение 0
129 Записывает в bit_depth_luma_minus8 значение 0
130 Записывает в bit_depth_chroma_minus8 значение 0
131 Записывает в qpprime_y_zero_transform_bypass_flag значение 0
132 Записывает в seq_scaling_matrix_present_flag значение 0
133 Вызывает FMemory::Memzero(seq_scaling_list_present_flag)
134 Вызывает FMemory::Memset(ScalingList4x4, 16)
135 Вызывает FMemory::Memset(ScalingList8x8, 16)
136 Записывает в log2_max_frame_num_minus4 значение 0
137 Записывает в pic_order_cnt_type значение 0
138 Записывает в log2_max_pic_order_cnt_lsb_minus4 значение 0
139 Записывает в delta_pic_order_always_zero_flag значение 0
140 Записывает в offset_for_non_ref_pic значение 0
141 Записывает в offset_for_top_to_bottom_field значение 0
142 Записывает в num_ref_frames_in_pic_order_cnt_cycle значение 0
143 Вызывает FMemory::Memzero(offset_for_ref_frame)
144 Записывает в max_num_ref_frames значение 0
145 Записывает в gaps_in_frame_num_value_allowed_flag значение 0
146 Записывает в pic_width_in_mbs_minus1 значение 0
147 Записывает в pic_height_in_map_units_minus1 значение 0
148 Записывает в frame_mbs_only_flag значение 0
149 Записывает в mb_adaptive_frame_field_flag значение 0
150 Записывает в direct_8x8_inference_flag значение 0
151 Записывает в frame_cropping_flag значение 0
152 Записывает в frame_crop_left_offset значение 0
153 Записывает в frame_crop_right_offset значение 0
154 Записывает в frame_crop_top_offset значение 0
155 Записывает в frame_crop_bottom_offset значение 0
156 Записывает в vui_parameters_present_flag значение 0
157 Записывает в aspect_ratio_info_present_flag значение 0
158 Записывает в aspect_ratio_idc значение 0
159 Записывает в sar_width значение 0
160 Записывает в sar_height значение 0
161 Записывает в overscan_info_present_flag значение 0
162 Записывает в overscan_appropriate_flag значение 0
163 Записывает в video_signal_type_present_flag значение 0
164 Записывает в video_format значение 5
165 Записывает в video_full_range_flag значение 0
166 Записывает в colour_description_present_flag значение 0
167 Записывает в colour_primaries значение 2
168 Записывает в transfer_characteristics значение 2
169 Записывает в matrix_coefficients значение 2
170 Записывает в chroma_loc_info_present_flag значение 0
171 Записывает в chroma_sample_loc_type_top_field значение 0
172 Записывает в chroma_sample_loc_type_bottom_field значение 0
173 Записывает в timing_info_present_flag значение 0
174 Записывает в num_units_in_tick значение 0
175 Записывает в time_scale значение 0
176 Записывает в fixed_frame_rate_flag значение 0
177 Записывает в nal_hrd_parameters_present_flag значение 0
178 Записывает в vcl_hrd_parameters_present_flag значение 0
179 Записывает в low_delay_hrd_flag значение 1
180 Записывает в pic_struct_present_flag значение 0
181 Записывает в bitstream_restriction_flag значение 0
182 Записывает в motion_vectors_over_pic_boundaries_flag значение 1
183 Записывает в max_bytes_per_pic_denom значение 2
184 Записывает в max_bits_per_mb_denom значение 1
185 Записывает в log2_max_mv_length_horizontal значение 15
186 Записывает в log2_max_mv_length_vertical значение 15
187 Записывает в max_num_reorder_frames значение 0
188 Записывает в max_dec_frame_buffering значение 0
189 Вызывает nal_hrd_parameters.Reset()
190 Вызывает vcl_hrd_parameters.Reset()
192 Записывает в ExpectedDeltaPerPicOrderCntCycle значение 0
```

<a id="sym-440059"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetMaxDPBSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 194 · prototype

```
int32 ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetMaxDPBSize() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439569)

<a id="sym-440060"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDPBSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 195 · prototype

```
int32 ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDPBSize() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439570)

<a id="sym-440061"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 196 · prototype

```
int32 ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetWidth() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439571)

<a id="sym-440062"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 197 · prototype

```
int32 ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetHeight() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439572)

<a id="sym-440063"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDisplaySize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 198 · prototype

```
void ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDisplaySize(int32 & OutWidth,int32 & OutHeight) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439573)

<a id="sym-440064"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDisplaySize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 199 · prototype

```
void ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDisplaySize(uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439574)

<a id="sym-440065"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetCrop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 200 · prototype

```
void ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetCrop(int32 & OutLeft,int32 & OutRight,int32 & OutTop,int32 & OutBottom) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439575)

<a id="sym-440066"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetAspect

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 201 · prototype

```
void ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetAspect(int32 & OutSarW,int32 & OutSarH) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439576)

<a id="sym-440067"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetTiming

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 202 · prototype

```
FFractionalValue ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetTiming() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439577)

<a id="sym-440068"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 203 · prototype

```
FString ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439578)

<a id="sym-440069"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 204 · prototype

```
FString ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo(uint32 InProfileIDC,uint32 InLevelIDC,uint32 InConstraintFlags)
```

[Разбор связанной реализации](symbols-0440.md#sym-439579)

<a id="sym-440070"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::FHRDParameters::FHRDParameters

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 284 · function

```
ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::FHRDParameters::FHRDParameters()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает Reset()
```

<a id="sym-440071"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::FHRDParameters::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 288 · function

```
void ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::FHRDParameters::Reset()
```

AST · строки 288–300

```
290 Записывает в cpb_cnt_minus1 значение 0
291 Записывает в bit_rate_scale значение 0
292 Записывает в cpb_size_scale значение 0
293 Вызывает FMemory::Memzero(bit_rate_value_minus1)
294 Вызывает FMemory::Memzero(cpb_size_value_minus1)
295 Вызывает FMemory::Memzero(cbr_flag)
296 Записывает в initial_cpb_removal_delay_length_minus1 значение 23
297 Записывает в cpb_removal_delay_length_minus1 значение 23
298 Записывает в dpb_output_delay_length_minus1 значение 23
299 Записывает в time_offset_length значение 24
```

<a id="sym-440072"></a>

## ElectraDecodersUtil::MPEG::H264::FPictureParameterSet::FPictureParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 320 · function

```
ElectraDecodersUtil::MPEG::H264::FPictureParameterSet::FPictureParameterSet()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает Reset()
```

<a id="sym-440073"></a>

## ElectraDecodersUtil::MPEG::H264::FPictureParameterSet::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 324 · function

```
void ElectraDecodersUtil::MPEG::H264::FPictureParameterSet::Reset()
```

AST · строки 324–355

```
326 Записывает в pic_parameter_set_id значение 0
327 Записывает в seq_parameter_set_id значение 0
328 Записывает в entropy_coding_mode_flag значение 0
329 Записывает в bottom_field_pic_order_in_frame_present_flag значение 0
330 Записывает в num_slice_groups_minus1 значение 0
331 Записывает в slice_group_map_type значение 0
332 Вызывает FMemory::Memzero(run_length_minus1)
333 Вызывает FMemory::Memzero(top_left)
334 Вызывает FMemory::Memzero(bottom_right)
335 Записывает в slice_group_change_direction_flag значение 0
336 Записывает в slice_group_change_rate_minus1 значение 0
337 Записывает в pic_size_in_map_units_minus1 значение 0
338 Вызывает slice_group_id.Empty()
339 Записывает в num_ref_idx_l0_default_active_minus1 значение 0
340 Записывает в num_ref_idx_l1_default_active_minus1 значение 0
341 Записывает в weighted_pred_flag значение 0
342 Записывает в weighted_bipred_idc значение 0
343 Записывает в pic_init_qp_minus26 значение 0
344 Записывает в pic_init_qs_minus26 значение 0
345 Записывает в chroma_qp_index_offset значение 0
346 Записывает в deblocking_filter_control_present_flag значение 0
347 Записывает в constrained_intra_pred_flag значение 0
348 Записывает в redundant_pic_cnt_present_flag значение 0
349 Записывает в transform_8x8_mode_flag значение 0
350 Записывает в pic_scaling_matrix_present_flag значение 0
351 Вызывает FMemory::Memzero(pic_scaling_list_present_flag)
352 Вызывает FMemory::Memzero(ScalingList4x4)
353 Вызывает FMemory::Memzero(ScalingList8x8)
354 Записывает в second_chroma_qp_index_offset значение 0
```

<a id="sym-440074"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FReferenceFrameListEntry::operator ==

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 478 · function

```
bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FReferenceFrameListEntry::operator ==(const FReferenceFrameListEntry & rhs) const
```

AST · строки 478–479

```
479 Возвращает DPBIndex == rhs.DPBIndex && bIsLongTerm == rhs.bIsLongTerm
```

<a id="sym-440075"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FReferenceFrameListEntry::operator !=

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 480 · function

```
bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FReferenceFrameListEntry::operator !=(const FReferenceFrameListEntry & rhs) const
```

AST · строки 480–481

```
481 Возвращает ! operator == (rhs)
```

<a id="sym-440076"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FSlicePOCVars

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 484 · function

```
ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FSlicePOCVars()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает Reset()
```

<a id="sym-440077"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetCurrentReferenceFrames

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 490 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetCurrentReferenceFrames(TArray<FReferenceFrameListEntry> & OutCurrentReferenceFrames)
```

[Разбор связанной реализации](symbols-0440.md#sym-439592)

Комментарий исходника

```
Call this to get the current short- and long-term reference frames.
```

<a id="sym-440078"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 493 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists(TArray<FReferenceFrameListEntry> & OutReferenceFrameList0,TArray<FReferenceFrameListEntry> & OutReferenceFrameList1,const FSliceHeader & InSliceHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439593)

Комментарий исходника

```
Call this per slice to get the list of references needed for decoding the slice.
```

<a id="sym-440079"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::BeginFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 496 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::BeginFrame(uint8 InNalUnitType,uint8 InNalRefIdc,const FSliceHeader & InSliceHeader,const FSequenceParameterSet & InSequenceParameterSet,const FPictureParameterSet & InPictureParameterSet)
```

[Разбор связанной реализации](symbols-0440.md#sym-439587)

Комментарий исходника

```
Call this on the first slice of an image to be decoded.
```

<a id="sym-440080"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::HandleMissingFrames

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 498 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::HandleMissingFrames(TArray<FOutputFrameInfo> & OutOutputFrameInfos,TArray<FOutputFrameInfo> & OutUnrefFrameInfos,uint8 InNalUnitType,uint8 InNalRefIdc,const FSliceHeader & InSliceHeader,const FSequenceParameterSet & InSequenceParameterSet)
```

[Разбор связанной реализации](symbols-0440.md#sym-439589)

Комментарий исходника

```
Call this next to see if there are any missing frames between this and the last.
```

<a id="sym-440081"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdatePOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 500 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdatePOC(uint8 InNalUnitType,uint8 InNalRefIdc,const FSliceHeader & InSliceHeader,const FSequenceParameterSet & InSequenceParameterSet)
```

[Разбор связанной реализации](symbols-0440.md#sym-439590)

Комментарий исходника

```
Update the POC values for the current frame.
```

<a id="sym-440082"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UndoPOCUpdate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 502 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UndoPOCUpdate()
```

[Разбор связанной реализации](symbols-0440.md#sym-439588)

Комментарий исходника

```
Undo the POC value updates in case the decoding process could not run.
```

<a id="sym-440083"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetFramePOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 504 · function

```
int32 ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetFramePOC() const
```

AST · строки 504–505

```
505 Возвращает CurrentPOC.FramePOC
```

<a id="sym-440084"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetTopPOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 506 · function

```
int32 ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetTopPOC() const
```

AST · строки 506–507

```
507 Возвращает CurrentPOC.TopPOC
```

<a id="sym-440085"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetBottomPOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 508 · function

```
int32 ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetBottomPOC() const
```

AST · строки 508–509

```
509 Возвращает CurrentPOC.BottomPOC
```

<a id="sym-440086"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::EndFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 512 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::EndFrame(TArray<FOutputFrameInfo> & OutOutputFrameInfos,TArray<FOutputFrameInfo> & OutUnrefFrameInfos,const FOutputFrameInfo & InOutputFrameInfo,uint8 InNalUnitType,uint8 InNalRefIdc,const FSliceHeader & InSliceHeader,bool bIsNonExisting)
```

[Разбор связанной реализации](symbols-0440.md#sym-439602)

Комментарий исходника

```
Call this when decoding of the entire frame (all slices) is done.
```

<a id="sym-440087"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 515 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::Flush(TArray<FOutputFrameInfo> & OutRemainingFrameInfos,TArray<FOutputFrameInfo> & OutUnrefFrameInfos)
```

[Разбор связанной реализации](symbols-0440.md#sym-439604)

Комментарий исходника

```
Call this to get all pending frame infos and clear the structure.
```

<a id="sym-440088"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 518 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::Reset()
```

[Разбор связанной реализации](symbols-0440.md#sym-439605)

Комментарий исходника

```
Call this to reset this structure.
```

<a id="sym-440089"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 520 · function

```
FString ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetLastError() const
```

AST · строки 520–523

```
522 Возвращает LastErrorMsg
```

<a id="sym-440090"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdatePOCInternal

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 539 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdatePOCInternal(uint8 InNalUnitType,uint8 InNalRefIdc,const FSliceHeader & InSliceHeader,const FSequenceParameterSet & InSequenceParameterSet)
```

[Разбор связанной реализации](symbols-0440.md#sym-439591)

<a id="sym-440091"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdateRefLists

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 540 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdateRefLists()
```

[Разбор связанной реализации](symbols-0440.md#sym-439585)

<a id="sym-440092"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetSmallestPOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 541 · prototype

```
UE_API FSmallestPOC ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetSmallestPOC()
```

[Разбор связанной реализации](symbols-0440.md#sym-439586)

<a id="sym-440093"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::ReorderRefPicList

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 542 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::ReorderRefPicList(TArray<FReferenceFrameListEntry> & InOutReferenceFrameList,const FSliceHeader & InSliceHeader,int32 InListNum)
```

[Разбор связанной реализации](symbols-0440.md#sym-439599)

<a id="sym-440094"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FlushDPB

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 543 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FlushDPB(TArray<FOutputFrameInfo> & InOutInfos,TArray<FOutputFrameInfo> & InUnrefInfos)
```

[Разбор связанной реализации](symbols-0440.md#sym-439603)

<a id="sym-440095"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::SetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 544 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::SetLastError(const FString & InLastErrorMsg)
```

[Разбор связанной реализации](symbols-0440.md#sym-439606)

<a id="sym-440096"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FPOCValues::FPOCValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 550 · function

```
ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FPOCValues::FPOCValues()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает Reset()
```

<a id="sym-440097"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FPOCValues::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 554 · function

```
void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FPOCValues::Reset()
```

AST · строки 554–565

```
556 Записывает в pic_order_cnt_msb значение 0
557 Записывает в prev_pic_order_cnt_msb значение 0
558 Записывает в prev_pic_order_cnt_lsb значение 0
559 Записывает в FrameNumOffset значение 0
560 Записывает в PrevFrameNumOffset значение 0
561 Записывает в FramePOC значение 0
562 Записывает в TopPOC значение 0
563 Записывает в BottomPOC значение 0
564 Записывает в prev_frame_num значение 0
```

<a id="sym-440098"></a>

## ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 598 · prototype

```
bool ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(TMap<uint32,FSequenceParameterSet> & InOutSequenceParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439581)

<a id="sym-440099"></a>

## ElectraDecodersUtil::MPEG::H264::ParsePictureParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 599 · prototype

```
bool ElectraDecodersUtil::MPEG::H264::ParsePictureParameterSet(TMap<uint32,FPictureParameterSet> & InOutPictureParameterSets,const TMap<uint32,FSequenceParameterSet> & InSequenceParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439583)

<a id="sym-440100"></a>

## ElectraDecodersUtil::MPEG::H264::ParseSliceHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 600 · prototype

```
bool ElectraDecodersUtil::MPEG::H264::ParseSliceHeader(TUniquePtr<FRBSP> & OutRBSP,FBitstreamReaderH264 & OutRBSPReader,FSliceHeader & OutSlice,const TMap<uint32,FSequenceParameterSet> & InSequenceParameterSets,const TMap<uint32,FPictureParameterSet> & InPictureParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439584)

<a id="sym-440101"></a>

## ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 602 · prototype

```
bool ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(FSequenceParameterSet & OutSequenceParameterSet,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439580)

<a id="sym-440102"></a>

## ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 603 · function

```
bool ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(FSequenceParameterSet & OutSequenceParameterSet,const TArray<uint8> & InData)
```

AST · строки 603–604

```
604 Возвращает ParseSequenceParameterSet(OutSequenceParameterSet, InData.GetData(), InData.Num())
```

<a id="sym-440103"></a>

## ElectraDecodersUtil::MPEG::H264::CalcNumBytesInNAL

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 607 · prototype

```
int32 ElectraDecodersUtil::MPEG::H264::CalcNumBytesInNAL(int32 InProfileLevel,int32 InFrameWidth,int32 InFrameHeight,double InFrameRate)
```

[Разбор связанной реализации](symbols-0440.md#sym-439607)

<a id="sym-440104"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 617 · prototype

```
bool ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::Parse(const TConstArrayView<uint8> & InDCR)
```

[Разбор связанной реализации](symbols-0440.md#sym-439608)

<a id="sym-440105"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::CreateFromCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 618 · prototype

```
bool ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::CreateFromCodecSpecificData(const TConstArrayView<uint8> & InCSD)
```

[Разбор связанной реализации](symbols-0440.md#sym-439609)

<a id="sym-440106"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetRawData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 620 · function

```
const TArray<uint8> & ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetRawData() const
```

Границы Ctags · строки 620–621

```
621 Возвращает RawData
```

<a id="sym-440107"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 622 · function

```
const TArray<uint8> & ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetCodecSpecificData() const
```

Границы Ctags · строки 622–623

```
623 Возвращает CSD
```

<a id="sym-440108"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetSequenceParameterSets

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 624 · function

```
const TArray<TArray<uint8>> & ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetSequenceParameterSets() const
```

Границы Ctags · строки 624–625

```
625 Возвращает SequenceParameterSets
```

<a id="sym-440109"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetPictureParameterSets

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 626 · function

```
const TArray<TArray<uint8>> & ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetPictureParameterSets() const
```

Границы Ctags · строки 626–627

```
627 Возвращает PictureParameterSets
```

<a id="sym-440110"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetAVCProfileIndication

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 629 · function

```
uint8 ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetAVCProfileIndication() const
```

AST · строки 629–630

```
630 Возвращает AVCProfileIndication
```

<a id="sym-440111"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetProfileCompatibility

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 631 · function

```
uint8 ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetProfileCompatibility() const
```

AST · строки 631–632

```
632 Возвращает ProfileCompatibility
```

<a id="sym-440112"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetAVCLevelIndication

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 633 · function

```
uint8 ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetAVCLevelIndication() const
```

AST · строки 633–634

```
634 Возвращает AVCLevelIndication
```

<a id="sym-440113"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetChromaFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 636 · function

```
uint8 ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetChromaFormat() const
```

AST · строки 636–637

```
637 Возвращает ChromaFormat
```

<a id="sym-440114"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetBitDepthLuma

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 638 · function

```
uint8 ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetBitDepthLuma() const
```

AST · строки 638–639

```
639 Возвращает 8 + BitDepthLumaMinus8
```

<a id="sym-440115"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetBitDepthChroma

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 640 · function

```
uint8 ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetBitDepthChroma() const
```

AST · строки 640–641

```
641 Возвращает 8+ BitDepthChromaMinus8
```

<a id="sym-440116"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetCodecSpecifierRFC6381

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 643 · function

```
FString ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetCodecSpecifierRFC6381(const TCHAR * InPrefix) const
```

AST · строки 643–644

```
644 Возвращает FString::Printf(TEXT("%s.%02x%02x%02x"), InPrefix, GetAVCProfileIndication(), GetProfileCompatibility(), GetAVCLevelIndication())
```

<a id="sym-440117"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H264.h, строка 646 · prototype

```
FString ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetFormatInfo() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439610)

<a id="sym-440118"></a>

## ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 30 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs(TArray<FNaluInfo> & OutNALUs,const uint8 * InBitstream,uint64 InBitstreamLength)
```

[Разбор связанной реализации](symbols-0440.md#sym-439614)

<a id="sym-440119"></a>

## ElectraDecodersUtil::MPEG::H265::FRBSP::FRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 34 · function

```
ElectraDecodersUtil::MPEG::H265::FRBSP::FRBSP(uint64 InDataSize)
```

AST · строки 34–38

```
36 Записывает в Size значение InDataSize
37 Записывает в Data значение (uint8*)FMemory::Malloc(InDataSize)
```

<a id="sym-440120"></a>

## ElectraDecodersUtil::MPEG::H265::FRBSP::~FRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 39 · function

```
ElectraDecodersUtil::MPEG::H265::FRBSP::~FRBSP()
```

Передаёт управление FMemory::Free с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FMemory::Free(Data)
```

<a id="sym-440121"></a>

## ElectraDecodersUtil::MPEG::H265::EBSPtoRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 47 · prototype

```
uint64 ElectraDecodersUtil::MPEG::H265::EBSPtoRBSP(TArray<uint64> & OutRemovedInBufPos,uint8 * OutBuf,const uint8 * InBuf,uint64 InNumBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439612)

<a id="sym-440122"></a>

## ElectraDecodersUtil::MPEG::H265::MakeRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 48 · prototype

```
TUniquePtr<FRBSP> ElectraDecodersUtil::MPEG::H265::MakeRBSP(const uint8 * InData,uint64 InDataSize)
```

[Разбор связанной реализации](symbols-0440.md#sym-439613)

<a id="sym-440123"></a>

## ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::FBitstreamReaderH265

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 53 · prototype

```
ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::FBitstreamReaderH265()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440124"></a>

## ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::FBitstreamReaderH265

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 54 · function

```
ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::FBitstreamReaderH265(const uint8 * InData,uint64 InDataSize)
```

AST · строки 54–56

```
55 Инициализирует — : Electra::FBitstreamReader(InData, InDataSize)
56 Пустое тело функции.
```

<a id="sym-440125"></a>

## ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::ue_v

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 58 · function

```
uint32 ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::ue_v()
```

AST · строки 58–70

```
60 Объявляет — int32 lz = -1;
61 Цикл — for(uint32 b=0; b==0 && GetRemainingBits(); ++lz)
63   Записывает в b значение GetBits(1)
65 Если (lz >= 0 && GetRemainingBits() >= lz)
67   Возвращает ((1 << lz) | GetBits(lz)) - 1
69 Возвращает 0
```

<a id="sym-440126"></a>

## ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::se_v

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 71 · function

```
int32 ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::se_v()
```

AST · строки 71–75

```
73 Объявляет — uint32 c = ue_v();
74 Возвращает c & 1 ? int32((c + 1) >> 1) : -int32((c + 1) >> 1)
```

<a id="sym-440127"></a>

## ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::GetData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 77 · function

```
const uint8 * ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::GetData() const
```

AST · строки 77–80

```
79 Возвращает static_cast<const uint8*>(GetRemainingData())
```

<a id="sym-440128"></a>

## ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::more_rbsp_data

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 82 · function

```
bool ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::more_rbsp_data()
```

AST · строки 82–98

```
85 Объявляет — uint64 NumBitsRemaining = GetRemainingBits();
86 Если (NumBitsRemaining > 16 || PeekBits(1) == 0)
88   Возвращает true
90 Объявляет — uint32 Remainder = PeekBits(NumBitsRemaining);
92 Объявляет — uint64 Pos = 0;
93 Цикл — for(; Pos<NumBitsRemaining && (Remainder & 1) == 0; ++Pos)
95   Обновляет Remainder операцией >>= с 1
97 Возвращает NumBitsRemaining > Pos+1
```

<a id="sym-440129"></a>

## ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::rbsp_trailing_bits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 100 · function

```
bool ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::rbsp_trailing_bits()
```

AST · строки 100–114

```
102 Если (GetBits(1) != 1)
104   Возвращает false
106 Цикл с условием — while(!IsByteAligned())
108   Если (GetBits(1) != 0)
110     Возвращает false
113 Возвращает true
```

<a id="sym-440130"></a>

## ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::byte_alignment

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 115 · function

```
bool ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265::byte_alignment()
```

Возвращает результат rbsp_trailing_bits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–119

```
118 Возвращает rbsp_trailing_bits()
```

<a id="sym-440131"></a>

## ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::FProfileTierLevel

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 124 · function

```
ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::FProfileTierLevel()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает Reset()
```

<a id="sym-440132"></a>

## ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 128 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::Parse(FBitstreamReaderH265 & br,bool profilePresentFlag,uint32 maxNumSubLayersMinus1)
```

[Разбор связанной реализации](symbols-0440.md#sym-439633)

<a id="sym-440133"></a>

## ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 129 · function

```
void ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::Reset()
```

AST · строки 129–159

```
131 Записывает в general_profile_space значение 0
132 Записывает в general_tier_flag значение 0
133 Записывает в general_profile_idc значение 0
134 Вызывает FMemory::Memzero(general_profile_compatibility_flag)
135 Записывает в general_profile_compatibility_flags значение 0
136 Записывает в general_constraint_indicator_flags значение 0
137 Записывает в general_progressive_source_flag значение 0
138 Записывает в general_interlaced_source_flag значение 0
139 Записывает в general_non_packed_constraint_flag значение 0
140 Записывает в general_frame_only_constraint_flag значение 0
141 Записывает в general_max_12bit_constraint_flag значение 0
142 Записывает в general_max_10bit_constraint_flag значение 0
143 Записывает в general_max_8bit_constraint_flag значение 0
144 Записывает в general_max_422chroma_constraint_flag значение 0
145 Записывает в general_max_420chroma_constraint_flag значение 0
146 Записывает в general_max_monochrome_constraint_flag значение 0
147 Записывает в general_intra_constraint_flag значение 0
148 Записывает в general_one_picture_only_constraint_flag значение 0
149 Записывает в general_lower_bit_rate_constraint_flag значение 0
150 Записывает в general_max_14bit_constraint_flag значение 0
151 Записывает в general_inbld_flag значение 0
152 Записывает в general_level_idc значение 0
153 Вызывает FMemory::Memzero(sub_layer_profile_present_flag)
154 Вызывает FMemory::Memzero(sub_layer_level_present_flag)
155 Цикл — for(int32 i=0; i<UE_ARRAY_COUNT(sub_layers); ++i)
157   Вызывает sub_layers[i].Reset()
```

<a id="sym-440134"></a>

## ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::FSubLayer::FSubLayer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 163 · function

```
ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::FSubLayer::FSubLayer()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает Reset()
```

<a id="sym-440135"></a>

## ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::FSubLayer::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 167 · function

```
void ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::FSubLayer::Reset()
```

AST · строки 167–189

```
169 Записывает в sub_layer_profile_space значение 0
170 Записывает в sub_layer_tier_flag значение 0
171 Записывает в sub_layer_profile_idc значение 0
172 Вызывает FMemory::Memzero(sub_layer_profile_compatibility_flag)
173 Записывает в sub_layer_progressive_source_flag значение 0
174 Записывает в sub_layer_interlaced_source_flag значение 0
175 Записывает в sub_layer_non_packed_constraint_flag значение 0
176 Записывает в sub_layer_frame_only_constraint_flag значение 0
177 Записывает в sub_layer_max_12bit_constraint_flag значение 0
178 Записывает в sub_layer_max_10bit_constraint_flag значение 0
179 Записывает в sub_layer_max_8bit_constraint_flag значение 0
180 Записывает в sub_layer_max_422chroma_constraint_flag значение 0
181 Записывает в sub_layer_max_420chroma_constraint_flag значение 0
182 Записывает в sub_layer_max_monochrome_constraint_flag значение 0
183 Записывает в sub_layer_intra_constraint_flag значение 0
184 Записывает в sub_layer_one_picture_only_constraint_flag значение 0
185 Записывает в sub_layer_lower_bit_rate_constraint_flag значение 0
186 Записывает в sub_layer_max_14bit_constraint_flag значение 0
187 Записывает в sub_layer_inbld_flag значение 0
188 Записывает в sub_layer_level_idc значение 0
```

<a id="sym-440136"></a>

## ElectraDecodersUtil::MPEG::H265::FHRDParameters::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 241 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H265::FHRDParameters::Parse(FBitstreamReaderH265 & br,bool commonInfPresentFlag,uint32 maxNumSubLayersMinus1)
```

[Разбор связанной реализации](symbols-0440.md#sym-439629)

<a id="sym-440137"></a>

## ElectraDecodersUtil::MPEG::H265::FHRDParameters::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 242 · function

```
void ElectraDecodersUtil::MPEG::H265::FHRDParameters::Reset()
```

AST · строки 242–258

```
244 Записывает в nal_hrd_parameters_present_flag значение 0
245 Записывает в vcl_hrd_parameters_present_flag значение 0
246 Записывает в sub_pic_hrd_params_present_flag значение 0
247 Записывает в tick_divisor_minus2 значение 0
248 Записывает в du_cpb_removal_delay_increment_length_minus1 значение 0
249 Записывает в sub_pic_cpb_params_in_pic_timing_sei_flag значение 0
250 Записывает в dpb_output_delay_du_length_minus1 значение 0
251 Записывает в bit_rate_scale значение 0
252 Записывает в cpb_size_scale значение 0
253 Записывает в cpb_size_du_scale значение 0
254 Записывает в initial_cpb_removal_delay_length_minus1 значение 0
255 Записывает в au_cpb_removal_delay_length_minus1 значение 0
256 Записывает в dpb_output_delay_length_minus1 значение 0
257 Вызывает SubLayers.Empty()
```

<a id="sym-440138"></a>

## ElectraDecodersUtil::MPEG::H265::FVUIParameters::FVUIParameters

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 301 · function

```
ElectraDecodersUtil::MPEG::H265::FVUIParameters::FVUIParameters()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает Reset()
```

<a id="sym-440139"></a>

## ElectraDecodersUtil::MPEG::H265::FVUIParameters::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 305 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H265::FVUIParameters::Parse(FBitstreamReaderH265 & br,uint32 In_sps_max_sub_layers_minus1)
```

[Разбор связанной реализации](symbols-0440.md#sym-439630)

<a id="sym-440140"></a>

## ElectraDecodersUtil::MPEG::H265::FVUIParameters::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 306 · function

```
void ElectraDecodersUtil::MPEG::H265::FVUIParameters::Reset()
```

AST · строки 306–348

```
308 Записывает в aspect_ratio_info_present_flag значение 0
309 Записывает в aspect_ratio_idc значение 0
310 Записывает в sar_width значение 0
311 Записывает в sar_height значение 0
312 Записывает в overscan_info_present_flag значение 0
313 Записывает в overscan_appropriate_flag значение 0
314 Записывает в video_signal_type_present_flag значение 0
315 Записывает в video_format значение 5
316 Записывает в video_full_range_flag значение 0
317 Записывает в colour_description_present_flag значение 0
318 Записывает в colour_primaries значение 2
319 Записывает в transfer_characteristics значение 2
320 Записывает в matrix_coeffs значение 2
321 Записывает в chroma_loc_info_present_flag значение 0
322 Записывает в chroma_sample_loc_type_top_field значение 0
323 Записывает в chroma_sample_loc_type_bottom_field значение 0
324 Записывает в neutral_chroma_indication_flag значение 0
325 Записывает в field_seq_flag значение 0
326 Записывает в frame_field_info_present_flag значение 0
327 Записывает в default_display_window_flag значение 0
328 Записывает в def_disp_win_left_offset значение 0
329 Записывает в def_disp_win_right_offset значение 0
330 Записывает в def_disp_win_top_offset значение 0
331 Записывает в def_disp_win_bottom_offset значение 0
332 Записывает в vui_timing_info_present_flag значение 0
333 Записывает в vui_num_units_in_tick значение 0
334 Записывает в vui_time_scale значение 0
335 Записывает в vui_poc_proportional_to_timing_flag значение 0
336 Записывает в vui_num_ticks_poc_diff_one_minus1 значение 0
337 Записывает в vui_hrd_parameters_present_flag значение 0
338 Вызывает hrd_parameters.Reset()
339 Записывает в bitstream_restriction_flag значение 0
340 Записывает в tiles_fixed_structure_flag значение 0
341 Записывает в motion_vectors_over_pic_boundaries_flag значение 0
342 Записывает в restricted_ref_pic_lists_flag значение 0
343 Записывает в min_spatial_segmentation_idc значение 0
344 Записывает в max_bytes_per_pic_denom значение 0
345 Записывает в max_bits_per_min_cu_denom значение 0
346 Записывает в log2_max_mv_length_horizontal значение 0
347 Записывает в log2_max_mv_length_vertical значение 0
```

<a id="sym-440141"></a>

## ElectraDecodersUtil::MPEG::H265::FScalingListData::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 393 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H265::FScalingListData::Parse(FBitstreamReaderH265 & br)
```

[Разбор связанной реализации](symbols-0440.md#sym-439631)

<a id="sym-440142"></a>

## ElectraDecodersUtil::MPEG::H265::FScalingListData::SetDefaults

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 394 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FScalingListData::SetDefaults()
```

[Разбор связанной реализации](symbols-0440.md#sym-439632)

<a id="sym-440143"></a>

## ElectraDecodersUtil::MPEG::H265::FScalingListData::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 395 · function

```
void ElectraDecodersUtil::MPEG::H265::FScalingListData::Reset()
```

AST · строки 395–406

```
397 Вызывает FMemory::Memzero(scaling_list_dc)
398 Цикл — for(int32 i=0; i<4; ++i)
400   Цикл — for(int32 j=0; j<6; ++j)
402     Вызывает scaling_list[i][j].Empty()
403     Вызывает scaling_list[i][j].SetNum(i==0 ? 16 : 64)
```

<a id="sym-440144"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 413 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H265::FStRefPicSet::Parse(FBitstreamReaderH265 & br,int32 stRpsIdx,const TArray<FStRefPicSet> & InReferencePicSetList,int32 InReferencePicSetListNum)
```

[Разбор связанной реализации](symbols-0440.md#sym-439634)

<a id="sym-440145"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 414 · function

```
void ElectraDecodersUtil::MPEG::H265::FStRefPicSet::Reset()
```

AST · строки 414–426

```
416 Записывает в inter_ref_pic_set_prediction_flag значение 0
417 Записывает в delta_idx_minus1 значение 0
418 Записывает в delta_rps_sign значение 0
419 Записывает в abs_delta_rps_minus1 значение 0
420 Записывает в num_negative_pics значение 0
421 Записывает в num_positive_pics значение 0
422 Вызывает raw_values.Reset()
423 Вызывает FMemory::Memzero(delta_poc)
424 Вызывает FMemory::Memzero(used_by_curr_pic_flag)
425 Записывает в NumDeltaPocsInSliceReferencedSet значение 0
```

<a id="sym-440146"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::FRawValues::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 439 · function

```
void ElectraDecodersUtil::MPEG::H265::FStRefPicSet::FRawValues::Reset()
```

AST · строки 439–447

```
441 Вызывает FMemory::Memzero(used_by_curr_pic_flag)
442 Вызывает FMemory::Memzero(use_delta_flag)
443 Вызывает FMemory::Memzero(delta_poc_s0_minus1)
444 Вызывает FMemory::Memzero(used_by_curr_pic_s0_flag)
445 Вызывает FMemory::Memzero(delta_poc_s1_minus1)
446 Вызывает FMemory::Memzero(used_by_curr_pic_s1_flag)
```

<a id="sym-440147"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::NumNegativePics

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 464 · function

```
uint32 ElectraDecodersUtil::MPEG::H265::FStRefPicSet::NumNegativePics() const
```

AST · строки 464–465

```
465 Возвращает num_negative_pics
```

<a id="sym-440148"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::NumPositivePics

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 466 · function

```
uint32 ElectraDecodersUtil::MPEG::H265::FStRefPicSet::NumPositivePics() const
```

AST · строки 466–467

```
467 Возвращает num_positive_pics
```

<a id="sym-440149"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::NumDeltaPocs

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 468 · function

```
uint32 ElectraDecodersUtil::MPEG::H265::FStRefPicSet::NumDeltaPocs() const
```

AST · строки 468–469

```
469 Возвращает NumNegativePics() + NumPositivePics()
```

<a id="sym-440150"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::GetDeltaPOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 470 · function

```
int32 ElectraDecodersUtil::MPEG::H265::FStRefPicSet::GetDeltaPOC(uint32 InIndex) const
```

Возвращает результат индексирования delta_poc значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа delta_poc.

AST · строки 470–471

```
471 Возвращает delta_poc[InIndex]
```

<a id="sym-440151"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::IsUsed

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 472 · function

```
bool ElectraDecodersUtil::MPEG::H265::FStRefPicSet::IsUsed(uint32 InIndex) const
```

AST · строки 472–473

```
473 Возвращает used_by_curr_pic_flag[InIndex] != 0
```

<a id="sym-440152"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::SortDeltaPOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 474 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FStRefPicSet::SortDeltaPOC()
```

[Разбор связанной реализации](symbols-0440.md#sym-439635)

<a id="sym-440153"></a>

## ElectraDecodersUtil::MPEG::H265::FVideoParameterSet::FVideoParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 479 · function

```
ElectraDecodersUtil::MPEG::H265::FVideoParameterSet::FVideoParameterSet()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 479–482

```
481 Вызывает Reset()
```

<a id="sym-440154"></a>

## ElectraDecodersUtil::MPEG::H265::FVideoParameterSet::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 483 · function

```
void ElectraDecodersUtil::MPEG::H265::FVideoParameterSet::Reset()
```

AST · строки 483–506

```
485 Записывает в vps_video_parameter_set_id значение 0
486 Записывает в vps_base_layer_internal_flag значение 0
487 Записывает в vps_base_layer_available_flag значение 0
488 Записывает в vps_max_layers_minus1 значение 0
489 Записывает в vps_max_sub_layers_minus1 значение 0
490 Записывает в vps_temporal_id_nesting_flag значение 0
491 Вызывает profile_tier_level.Reset()
492 Записывает в vps_sub_layer_ordering_info_present_flag значение 0
493 Вызывает FMemory::Memzero(vps_max_dec_pic_buffering_minus1)
494 Вызывает FMemory::Memzero(vps_max_num_reorder_pics)
495 Вызывает FMemory::Memzero(vps_max_latency_increase_plus1)
496 Записывает в vps_max_layer_id значение 0
497 Записывает в vps_num_layer_sets_minus1 значение 0
498 Вызывает layer_id_included_flag.Empty()
499 Записывает в vps_timing_info_present_flag значение 0
500 Записывает в vps_num_units_in_tick значение 0
501 Записывает в vps_time_scale значение 0
502 Записывает в vps_poc_proportional_to_timing_flag значение 0
503 Записывает в vps_num_ticks_poc_diff_one_minus1 значение 0
504 Вызывает ListOf_hrd_parameters.Empty()
505 Записывает в vps_extension_flag значение 0
```

<a id="sym-440155"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::FSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 540 · function

```
ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::FSequenceParameterSet()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 540–543

```
542 Вызывает Reset()
```

<a id="sym-440156"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 544 · function

```
void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::Reset()
```

AST · строки 544–623

```
546 Записывает в sps_video_parameter_set_id значение 0
547 Записывает в sps_max_sub_layers_minus1 значение 0
548 Записывает в sps_temporal_id_nesting_flag значение 0
549 Вызывает profile_tier_level.Reset()
550 Записывает в sps_seq_parameter_set_id значение 0
551 Записывает в chroma_format_idc значение 0
552 Записывает в separate_colour_plane_flag значение 0
553 Записывает в pic_width_in_luma_samples значение 0
554 Записывает в pic_height_in_luma_samples значение 0
555 Записывает в conformance_window_flag значение 0
556 Записывает в conf_win_left_offset значение 0
557 Записывает в conf_win_right_offset значение 0
558 Записывает в conf_win_top_offset значение 0
559 Записывает в conf_win_bottom_offset значение 0
560 Записывает в bit_depth_luma_minus8 значение 0
561 Записывает в bit_depth_chroma_minus8 значение 0
562 Записывает в log2_max_pic_order_cnt_lsb_minus4 значение 0
563 Записывает в sps_sub_layer_ordering_info_present_flag значение 0
564 Вызывает FMemory::Memzero(sps_max_dec_pic_buffering_minus1)
565 Вызывает FMemory::Memzero(sps_max_num_reorder_pics)
566 Вызывает FMemory::Memzero(sps_max_latency_increase_plus1)
567 Записывает в log2_min_luma_coding_block_size_minus3 значение 0
568 Записывает в log2_diff_max_min_luma_coding_block_size значение 0
569 Записывает в log2_min_luma_transform_block_size_minus2 значение 0
570 Записывает в log2_diff_max_min_luma_transform_block_size значение 0
571 Записывает в max_transform_hierarchy_depth_inter значение 0
572 Записывает в max_transform_hierarchy_depth_intra значение 0
573 Записывает в scaling_list_enabled_flag значение 0
574 Записывает в sps_scaling_list_data_present_flag значение 0
575 Вызывает scaling_list_data.Reset()
576 Записывает в amp_enabled_flag значение 0
577 Записывает в sample_adaptive_offset_enabled_flag значение 0
578 Записывает в pcm_enabled_flag значение 0
579 Записывает в pcm_sample_bit_depth_luma_minus1 значение 0
580 Записывает в pcm_sample_bit_depth_chroma_minus1 значение 0
581 Записывает в log2_min_pcm_luma_coding_block_size_minus3 значение 0
582 Записывает в log2_diff_max_min_pcm_luma_coding_block_size значение 0
583 Записывает в pcm_loop_filter_disabled_flag значение 0
584 Записывает в num_short_term_ref_pic_sets значение 0
585 Вызывает st_ref_pic_set.Empty()
586 Записывает в long_term_ref_pics_present_flag значение 0
587 Записывает в num_long_term_ref_pics_sps значение 0
588 Вызывает long_term_ref_pics.Empty()
589 Записывает в sps_temporal_mvp_enabled_flag значение 0
590 Записывает в strong_intra_smoothing_enabled_flag значение 0
591 Записывает в vui_parameters_present_flag значение 0
592 Вызывает vui_parameters.Reset()
593 Записывает в sps_extension_present_flag значение 0
594 Записывает в sps_range_extension_flag значение 0
595 Записывает в sps_multilayer_extension_flag значение 0
596 Записывает в sps_3d_extension_flag значение 0
597 Записывает в sps_scc_extension_flag значение 0
598 Записывает в sps_extension_4bits значение 0
599 Вызывает sps_range_extension.Reset()
600 Вызывает sps_multilayer_extension.Reset()
601 Вызывает sps_3d_extension.Reset()
602 Вызывает sps_scc_extension.Reset()
605 Записывает в ChromaArrayType значение 0
606 Записывает в MinCbLog2SizeY значение 0
607 Записывает в CtbLog2SizeY значение 0
608 Записывает в MinCbSizeY значение 0
609 Записывает в CtbSizeY значение 0
610 Записывает в PicWidthInMinCbsY значение 0
611 Записывает в PicWidthInCtbsY значение 0
612 Записывает в PicHeightInMinCbsY значение 0
613 Записывает в PicHeightInCtbsY значение 0
614 Записывает в PicSizeInMinCbsY значение 0
615 Записывает в PicSizeInCtbsY значение 0
616 Записывает в PicSizeInSamplesY значение 0
617 Записывает в PicWidthInSamplesC значение 0
618 Записывает в PicHeightInSamplesC значение 0
619 Записывает в CtbWidthC значение 0
620 Записывает в CtbHeightC значение 0
621 Записывает в SubWidthC значение 0
622 Записывает в SubHeightC значение 0
```

<a id="sym-440157"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetMaxDPBSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 624 · prototype

```
UE_API int32 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetMaxDPBSize() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439615)

<a id="sym-440158"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDPBSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 625 · prototype

```
UE_API int32 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDPBSize() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439616)

<a id="sym-440159"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetMinCbSizeY

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 626 · prototype

```
UE_API int32 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetMinCbSizeY() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439617)

<a id="sym-440160"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 627 · prototype

```
UE_API int32 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetWidth() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439618)

<a id="sym-440161"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 628 · prototype

```
UE_API int32 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetHeight() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439619)

<a id="sym-440162"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDisplaySize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 629 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDisplaySize(int32 & OutWidth,int32 & OutHeight) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439620)

<a id="sym-440163"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDisplaySize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 630 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDisplaySize(uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439621)

<a id="sym-440164"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetCrop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 631 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetCrop(int32 & OutLeft,int32 & OutRight,int32 & OutTop,int32 & OutBottom) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439622)

<a id="sym-440165"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetAspect

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 632 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetAspect(int32 & OutSarW,int32 & OutSarH) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439623)

<a id="sym-440166"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetTiming

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 633 · prototype

```
UE_API FFractionalValue ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetTiming() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439624)

<a id="sym-440167"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetConstraintFlags

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 634 · prototype

```
UE_API uint64 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetConstraintFlags() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439625)

<a id="sym-440168"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetRFC6381

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 635 · prototype

```
UE_API FString ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetRFC6381(const TCHAR * SampleTypePrefix) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439626)

<a id="sym-440169"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 636 · prototype

```
UE_API FString ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439627)

<a id="sym-440170"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 637 · prototype

```
UE_API FString ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo(uint32 InProfileIDC,uint32 InLevelIDC,uint64 InConstraintFlags)
```

[Разбор связанной реализации](symbols-0440.md#sym-439628)

<a id="sym-440171"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::FSPSRangeExtension::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 700 · function

```
void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::FSPSRangeExtension::Reset()
```

AST · строки 700–711

```
702 Записывает в transform_skip_rotation_enabled_flag значение 0
703 Записывает в transform_skip_context_enabled_flag значение 0
704 Записывает в implicit_rdpcm_enabled_flag значение 0
705 Записывает в explicit_rdpcm_enabled_flag значение 0
706 Записывает в extended_precision_processing_flag значение 0
707 Записывает в intra_smoothing_disabled_flag значение 0
708 Записывает в high_precision_offsets_enabled_flag значение 0
709 Записывает в persistent_rice_adaptation_enabled_flag значение 0
710 Записывает в cabac_bypass_alignment_enabled_flag значение 0
```

<a id="sym-440172"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::FSPSMultilayerExtension::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 726 · function

```
void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::FSPSMultilayerExtension::Reset()
```

Выполняет присваивание inter_view_mv_vert_constraint_flag из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 726–729

```
728 Записывает в inter_view_mv_vert_constraint_flag значение 0
```

<a id="sym-440173"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::FSPS3DExtension::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 736 · function

```
void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::FSPS3DExtension::Reset()
```

AST · строки 736–752

```
738 Вызывает FMemory::Memzero(iv_di_mc_enabled_flag)
739 Вызывает FMemory::Memzero(iv_mv_scal_enabled_flag)
740 Вызывает FMemory::Memzero(log2_ivmc_sub_pb_size_minus3)
741 Вызывает FMemory::Memzero(iv_res_pred_enabled_flag)
742 Вызывает FMemory::Memzero(depth_ref_enabled_flag)
743 Вызывает FMemory::Memzero(vsp_mc_enabled_flag)
744 Вызывает FMemory::Memzero(dbbp_enabled_flag)
745 Вызывает FMemory::Memzero(tex_mc_enabled_flag)
746 Вызывает FMemory::Memzero(log2_texmc_sub_pb_size_minus3)
747 Вызывает FMemory::Memzero(intra_contour_enabled_flag)
748 Вызывает FMemory::Memzero(intra_dc_only_wedge_enabled_flag)
749 Вызывает FMemory::Memzero(cqt_cu_part_pred_enabled_flag)
750 Вызывает FMemory::Memzero(inter_dc_only_enabled_flag)
751 Вызывает FMemory::Memzero(skip_intra_enabled_flag)
```

<a id="sym-440174"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::FSPSSCCExtension::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 772 · function

```
void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::FSPSSCCExtension::Reset()
```

AST · строки 772–786

```
774 Записывает в sps_curr_pic_ref_enabled_flag значение 0
775 Записывает в palette_mode_enabled_flag значение 0
776 Записывает в palette_max_size значение 0
777 Записывает в delta_palette_max_predictor_size значение 0
778 Записывает в sps_palette_predictor_initializers_present_flag значение 0
779 Записывает в sps_num_palette_predictor_initializers_minus1 значение 0
780 Цикл — for(int32 i=0; i<UE_ARRAY_COUNT(sps_palette_predictor_initializer); ++i)
782   Вызывает sps_palette_predictor_initializer[i].Reset()
784 Записывает в motion_vector_resolution_control_idc значение 0
785 Записывает в intra_boundary_filtering_disabled_flag значение 0
```

<a id="sym-440175"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPictureParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 822 · function

```
ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPictureParameterSet()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 822–825

```
824 Вызывает Reset()
```

<a id="sym-440176"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 826 · function

```
void ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::Reset()
```

AST · строки 826–877

```
828 Записывает в pps_pic_parameter_set_id значение 0
829 Записывает в pps_seq_parameter_set_id значение 0
830 Записывает в dependent_slice_segments_enabled_flag значение 0
831 Записывает в output_flag_present_flag значение 0
832 Записывает в num_extra_slice_header_bits значение 0
833 Записывает в sign_data_hiding_enabled_flag значение 0
834 Записывает в cabac_init_present_flag значение 0
835 Записывает в num_ref_idx_l0_default_active_minus1 значение 0
836 Записывает в num_ref_idx_l1_default_active_minus1 значение 0
837 Записывает в init_qp_minus26 значение 0
838 Записывает в constrained_intra_pred_flag значение 0
839 Записывает в transform_skip_enabled_flag значение 0
840 Записывает в cu_qp_delta_enabled_flag значение 0
841 Записывает в diff_cu_qp_delta_depth значение 0
842 Записывает в pps_cb_qp_offset значение 0
843 Записывает в pps_cr_qp_offset значение 0
844 Записывает в pps_slice_chroma_qp_offsets_present_flag значение 0
845 Записывает в weighted_pred_flag значение 0
846 Записывает в weighted_bipred_flag значение 0
847 Записывает в transquant_bypass_enabled_flag значение 0
848 Записывает в tiles_enabled_flag значение 0
849 Записывает в entropy_coding_sync_enabled_flag значение 0
850 Записывает в num_tile_columns_minus1 значение 0
851 Записывает в num_tile_rows_minus1 значение 0
852 Записывает в uniform_spacing_flag значение 1
853 Вызывает column_width_minus1.Empty()
854 Вызывает row_height_minus1.Empty()
855 Записывает в loop_filter_across_tiles_enabled_flag значение 1
856 Записывает в pps_loop_filter_across_slices_enabled_flag значение 0
857 Записывает в deblocking_filter_control_present_flag значение 0
858 Записывает в deblocking_filter_override_enabled_flag значение 0
859 Записывает в pps_deblocking_filter_disabled_flag значение 0
860 Записывает в pps_beta_offset_div2 значение 0
861 Записывает в pps_tc_offset_div2 значение 0
862 Записывает в pps_scaling_list_data_present_flag значение 0
863 Вызывает scaling_list_data.Reset()
864 Записывает в lists_modification_present_flag значение 0
865 Записывает в log2_parallel_merge_level_minus2 значение 0
866 Записывает в slice_segment_header_extension_present_flag значение 0
867 Записывает в pps_extension_present_flag значение 0
868 Записывает в pps_range_extension_flag значение 0
869 Записывает в pps_multilayer_extension_flag значение 0
870 Записывает в pps_3d_extension_flag значение 0
871 Записывает в pps_scc_extension_flag значение 0
872 Записывает в pps_extension_4bits значение 0
873 Вызывает pps_range_extension.Reset()
874 Вызывает pps_multilayer_extension.Reset()
875 Вызывает pps_3d_extension.Reset()
876 Вызывает pps_scc_extension.Reset()
```

<a id="sym-440177"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSRangeExtension::FPPSRangeExtension

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 927 · function

```
ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSRangeExtension::FPPSRangeExtension()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 927–930

```
929 Вызывает Reset()
```

<a id="sym-440178"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSRangeExtension::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 931 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSRangeExtension::Parse(FBitstreamReaderH265 & br)
```

[Разбор связанной реализации](symbols-0440.md#sym-439641)

<a id="sym-440179"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSRangeExtension::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 932 · function

```
void ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSRangeExtension::Reset()
```

AST · строки 932–943

```
934 Записывает в log2_max_transform_skip_block_size_minus2 значение 0
935 Записывает в cross_component_prediction_enabled_flag значение 0
936 Записывает в chroma_qp_offset_list_enabled_flag значение 0
937 Записывает в diff_cu_chroma_qp_offset_depth значение 0
938 Записывает в chroma_qp_offset_list_len_minus1 значение 0
939 Вызывает cb_qp_offset_list.Reset()
940 Вызывает cr_qp_offset_list.Reset()
941 Записывает в log2_sao_offset_scale_luma значение 0
942 Записывает в log2_sao_offset_scale_chroma значение 0
```

<a id="sym-440180"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSMultilayerExtension::FPPSMultilayerExtension

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 957 · function

```
ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSMultilayerExtension::FPPSMultilayerExtension()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 957–960

```
959 Вызывает Reset()
```

<a id="sym-440181"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSMultilayerExtension::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 961 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSMultilayerExtension::Parse(FBitstreamReaderH265 & br)
```

[Разбор связанной реализации](symbols-0440.md#sym-439642)

<a id="sym-440182"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSMultilayerExtension::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 962 · function

```
void ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSMultilayerExtension::Reset()
```

AST · строки 962–971

```
964 Записывает в poc_reset_info_present_flag значение 0
965 Записывает в pps_infer_scaling_list_flag значение 0
966 Записывает в pps_scaling_list_ref_layer_id значение 0
967 Записывает в num_ref_loc_offsets значение 0
968 Вызывает rlos.Empty()
969 Записывает в colour_mapping_enabled_flag значение 0
970 Вызывает colour_mapping_table.Reset()
```

<a id="sym-440183"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSMultilayerExtension::FColourMappingTable::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 974 · function

```
void ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSMultilayerExtension::FColourMappingTable::Reset()
```

AST · строки 974–988

```
976 Записывает в num_cm_ref_layers_minus1 значение 0
977 Вызывает FMemory::Memzero(cm_ref_layer_id)
978 Записывает в cm_octant_depth значение 0
979 Записывает в cm_y_part_num_log2 значение 0
980 Записывает в luma_bit_depth_cm_input_minus8 значение 0
981 Записывает в chroma_bit_depth_cm_input_minus8 значение 0
982 Записывает в luma_bit_depth_cm_output_minus8 значение 0
983 Записывает в chroma_bit_depth_cm_output_minus8 значение 0
984 Записывает в cm_res_quant_bits значение 0
985 Записывает в cm_delta_flc_bits_minus1 значение 0
986 Записывает в cm_adapt_threshold_u_delta значение 0
987 Записывает в cm_adapt_threshold_v_delta значение 0
```

<a id="sym-440184"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPS3DExtension::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1033 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPS3DExtension::Parse(FBitstreamReaderH265 & br)
```

[Разбор связанной реализации](symbols-0440.md#sym-439643)

<a id="sym-440185"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPS3DExtension::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1034 · function

```
void ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPS3DExtension::Reset()
```

AST · строки 1034–1036

```
1035 Пустое тело функции.
```

<a id="sym-440186"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSSCCExtension::FPPSSCCExtension

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1041 · function

```
ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSSCCExtension::FPPSSCCExtension()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1041–1044

```
1043 Вызывает Reset()
```

<a id="sym-440187"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSSCCExtension::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1045 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSSCCExtension::Parse(FBitstreamReaderH265 & br)
```

[Разбор связанной реализации](symbols-0440.md#sym-439644)

<a id="sym-440188"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSSCCExtension::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1046 · function

```
void ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSSCCExtension::Reset()
```

AST · строки 1046–1060

```
1048 Записывает в pps_curr_pic_ref_enabled_flag значение 0
1049 Записывает в residual_adaptive_colour_transform_enabled_flag значение 0
1050 Записывает в pps_slice_act_qp_offsets_present_flag значение 0
1051 Записывает в pps_act_y_qp_offset_plus5 значение 0
1052 Записывает в pps_act_cb_qp_offset_plus5 значение 0
1053 Записывает в pps_act_cr_qp_offset_plus3 значение 0
1054 Записывает в pps_palette_predictor_initializers_present_flag значение 0
1055 Записывает в pps_num_palette_predictor_initializers значение 0
1056 Записывает в monochrome_palette_flag значение 0
1057 Записывает в luma_bit_depth_entry_minus8 значение 0
1058 Записывает в chroma_bit_depth_entry_minus8 значение 0
1059 Вызывает pps_palette_predictor_initializer.Empty()
```

<a id="sym-440189"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FSliceSegmentHeaderPOCVars

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1182 · function

```
ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FSliceSegmentHeaderPOCVars()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1182–1185

```
1184 Вызывает Reset()
```

<a id="sym-440190"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1186 · function

```
void ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::Reset()
```

AST · строки 1186–1199

```
1188 Вызывает rps.Reset()
1189 Записывает в prevTid0POC значение 0
1190 Записывает в SlicePOC значение 0
1191 Записывает в MaxPocLsb значение 0
1192 Вызывает PocStCurrBefore.Empty()
1193 Вызывает PocStCurrAfter.Empty()
1194 Вызывает PocStFoll.Empty()
1195 Вызывает PocLtCurr.Empty()
1196 Вызывает PocLtFoll.Empty()
1197 Вызывает CurrDeltaPocMsbPresentFlag.Empty()
1198 Вызывает FollDeltaPocMsbPresentFlag.Empty()
```

<a id="sym-440191"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1200 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::Update(const FSliceSegmentHeader & InFromSliceHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439647)

<a id="sym-440192"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetSlicePOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1201 · function

```
int32 ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetSlicePOC() const
```

AST · строки 1201–1202

```
1202 Возвращает SlicePOC
```

<a id="sym-440193"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetMaxPocLsb

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1203 · function

```
int32 ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetMaxPocLsb() const
```

AST · строки 1203–1204

```
1204 Возвращает MaxPocLsb
```

<a id="sym-440194"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetPocStCurrBefore

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1206 · function

```
const TArray<int32> & ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetPocStCurrBefore() const
```

Границы Ctags · строки 1206–1207

```
1207 Возвращает PocStCurrBefore
```

<a id="sym-440195"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetPocStCurrAfter

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1208 · function

```
const TArray<int32> & ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetPocStCurrAfter() const
```

Границы Ctags · строки 1208–1209

```
1209 Возвращает PocStCurrAfter
```

<a id="sym-440196"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetPocStFoll

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1210 · function

```
const TArray<int32> & ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetPocStFoll() const
```

Границы Ctags · строки 1210–1211

```
1211 Возвращает PocStFoll
```

<a id="sym-440197"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetPocLtCurr

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1212 · function

```
const TArray<int32> & ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetPocLtCurr() const
```

Границы Ctags · строки 1212–1213

```
1213 Возвращает PocLtCurr
```

<a id="sym-440198"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetPocLtFoll

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1214 · function

```
const TArray<int32> & ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetPocLtFoll() const
```

Границы Ctags · строки 1214–1215

```
1215 Возвращает PocLtFoll
```

<a id="sym-440199"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetCurrDeltaPocMsbPresentFlag

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1216 · function

```
const TArray<bool> & ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetCurrDeltaPocMsbPresentFlag() const
```

Границы Ctags · строки 1216–1217

```
1217 Возвращает CurrDeltaPocMsbPresentFlag
```

<a id="sym-440200"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetFollDeltaPocMsbPresentFlag

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1218 · function

```
const TArray<bool> & ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::GetFollDeltaPocMsbPresentFlag() const
```

Границы Ctags · строки 1218–1219

```
1219 Возвращает FollDeltaPocMsbPresentFlag
```

<a id="sym-440201"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1224 · function

```
void ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::Reset()
```

AST · строки 1224–1231

```
1226 Вызывает FStRefPicSet::Reset()
1227 Вызывает FMemory::Memzero(poc_lt)
1228 Вызывает FMemory::Memzero(used_by_curr_pic_lt_flag)
1229 Вызывает FMemory::Memzero(delta_poc_msb_present_lt_flag)
1230 Записывает в num_long_term_pics значение 0
```

<a id="sym-440202"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::operator =

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1232 · function

```
FRefPicSet & ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::operator =(const FStRefPicSet & rhs)
```

Границы Ctags · строки 1232–1240

```
1234 Вызывает FStRefPicSet::operator=(rhs)
1235 Вызывает FMemory::Memzero(poc_lt)
1236 Вызывает FMemory::Memzero(used_by_curr_pic_lt_flag)
1237 Вызывает FMemory::Memzero(delta_poc_msb_present_lt_flag)
1238 Записывает в num_long_term_pics значение 0
1239 Возвращает *this
```

<a id="sym-440203"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::GetNumLongTermPics

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1246 · function

```
uint32 ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::GetNumLongTermPics() const
```

AST · строки 1246–1247

```
1247 Возвращает num_long_term_pics
```

<a id="sym-440204"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::GetLongTermPOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1248 · function

```
int32 ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::GetLongTermPOC(uint32 InIndex) const
```

Возвращает результат индексирования poc_lt значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа poc_lt.

AST · строки 1248–1249

```
1249 Возвращает poc_lt[InIndex]
```

<a id="sym-440205"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::IsUsedLongTerm

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1250 · function

```
bool ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::IsUsedLongTerm(uint32 InIndex) const
```

AST · строки 1250–1251

```
1251 Возвращает used_by_curr_pic_lt_flag[InIndex] != 0
```

<a id="sym-440206"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::IsLongTermPOCMSBPresent

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1252 · function

```
bool ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::FRefPicSet::IsLongTermPOCMSBPresent(uint32 InIndex) const
```

AST · строки 1252–1253

```
1253 Возвращает delta_poc_msb_present_lt_flag[InIndex] != 0
```

<a id="sym-440207"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::FReferenceFrameListEntry::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1283 · function

```
void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::FReferenceFrameListEntry::Reset()
```

AST · строки 1283–1294

```
1285 Записывает в POC значение 0
1286 Записывает в DPBIndex значение -1
1287 Записывает в bIsShortTermReference значение false
1288 Записывает в bIsLongTermReference значение false
1289 Записывает в bNeededForOutput значение false
1290 Записывает в bWasAlreadyOutput значение false
1291 Записывает в bIsMissing значение false
1292 Записывает в PicLatencyCount значение 0
1293 Записывает в UserFrameInfo значение FOutputFrameInfo()
```

<a id="sym-440208"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::FDecodedPictureBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1306 · function

```
ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::FDecodedPictureBuffer()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1306–1309

```
1308 Вызывает Reset()
```

<a id="sym-440209"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::ProcessFirstSliceOfFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1318 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::ProcessFirstSliceOfFrame(TArray<FDPBOutputFrame> & OutFrames,const FSliceSegmentHeader & InFromSliceHeader,bool bIsFirstInSequence)
```

[Разбор связанной реализации](symbols-0440.md#sym-439652)

<a id="sym-440210"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::AddDecodedFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1319 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::AddDecodedFrame(TArray<FDPBOutputFrame> & OutFrames,const FOutputFrameInfo & InNewDecodedFrame,const FSliceSegmentHeader & InFromSliceHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439656)

<a id="sym-440211"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GetReferenceFramesFromDPB

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1330 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GetReferenceFramesFromDPB(TArray<FReferenceFrameListEntry> & OutReferenceFrames,TArray<int32> OutDPBIndexLists[eMAX])
```

[Разбор связанной реализации](symbols-0440.md#sym-439650)

<a id="sym-440212"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GetDPBEntryAtIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1331 · prototype

```
UE_API const FReferenceFrameListEntry * ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GetDPBEntryAtIndex(int32 InIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-440213"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1334 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::Flush(TArray<FDPBOutputFrame> & OutRemainingFrameInfos)
```

[Разбор связанной реализации](symbols-0440.md#sym-439659)

Комментарий исходника

```
Call this to get all pending frame infos and clear the structure.
```

<a id="sym-440214"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1337 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::Reset()
```

[Разбор связанной реализации](symbols-0440.md#sym-439660)

Комментарий исходника

```
Call this to reset this structure.
```

<a id="sym-440215"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1339 · function

```
FString ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GetLastError() const
```

AST · строки 1339–1342

```
1341 Возвращает LastErrorMsg
```

<a id="sym-440216"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::UpdatePOCandRPS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1344 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::UpdatePOCandRPS(const FSliceSegmentHeader & InFromSliceHeader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439649)

<a id="sym-440217"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GenerateMissingFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1345 · prototype

```
UE_API FReferenceFrameListEntry * ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GenerateMissingFrame(int32 InPOC,bool bIsLongterm)
```

[Разбор связанной реализации](symbols-0440.md#sym-439648)

<a id="sym-440218"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::EmitNoLongerNeeded

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1346 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::EmitNoLongerNeeded(TArray<FDPBOutputFrame> & OutFrames)
```

[Разбор связанной реализации](symbols-0440.md#sym-439653)

<a id="sym-440219"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::EmitAllRemainingAndEmpty

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1347 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::EmitAllRemainingAndEmpty(TArray<FDPBOutputFrame> & OutFrames)
```

[Разбор связанной реализации](symbols-0440.md#sym-439654)

<a id="sym-440220"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::BumpPictures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1348 · prototype

```
UE_API void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::BumpPictures(TArray<FDPBOutputFrame> & OutFrames,const FSliceSegmentHeader & InFromSliceHeader,bool bAdditionalBumping)
```

[Разбор связанной реализации](symbols-0440.md#sym-439658)

<a id="sym-440221"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::SetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1350 · prototype

```
UE_API bool ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::SetLastError(const FString & InLastErrorMsg)
```

[Разбор связанной реализации](symbols-0440.md#sym-439661)

<a id="sym-440222"></a>

## ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1366 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet(TMap<uint32,FVideoParameterSet> & InOutVideoParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439636)

<a id="sym-440223"></a>

## ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1367 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(TMap<uint32,FSequenceParameterSet> & InOutSequenceParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439639)

<a id="sym-440224"></a>

## ElectraDecodersUtil::MPEG::H265::ParsePictureParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1368 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::ParsePictureParameterSet(TMap<uint32,FPictureParameterSet> & InOutPictureParameterSets,const TMap<uint32,FSequenceParameterSet> & InSequenceParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439640)

<a id="sym-440225"></a>

## ElectraDecodersUtil::MPEG::H265::ParseSliceHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1369 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::ParseSliceHeader(TUniquePtr<FRBSP> & OutRBSP,FBitstreamReaderH265 & OutRBSPReader,FSliceSegmentHeader & OutSlice,const TMap<uint32,FVideoParameterSet> & InVideoParameterSets,const TMap<uint32,FSequenceParameterSet> & InSequenceParameterSets,const TMap<uint32,FPictureParameterSet> & InPictureParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439645)

<a id="sym-440226"></a>

## ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1371 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet(FVideoParameterSet & OutSequenceParameterSet,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439637)

<a id="sym-440227"></a>

## ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1372 · function

```
bool ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet(FVideoParameterSet & OutSequenceParameterSet,const TArray<uint8> & InData)
```

AST · строки 1372–1373

```
1373 Возвращает ParseVideoParameterSet(OutSequenceParameterSet, InData.GetData(), InData.Num())
```

<a id="sym-440228"></a>

## ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1375 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(FSequenceParameterSet & OutSequenceParameterSet,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

[Разбор связанной реализации](symbols-0440.md#sym-439638)

<a id="sym-440229"></a>

## ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1376 · function

```
bool ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(FSequenceParameterSet & OutSequenceParameterSet,const TArray<uint8> & InData)
```

AST · строки 1376–1377

```
1377 Возвращает ParseSequenceParameterSet(OutSequenceParameterSet, InData.GetData(), InData.Num())
```

<a id="sym-440230"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1384 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::Parse(const TConstArrayView<uint8> & InDCR)
```

[Разбор связанной реализации](symbols-0440.md#sym-439662)

<a id="sym-440231"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::CreateFromCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1385 · prototype

```
bool ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::CreateFromCodecSpecificData(const TConstArrayView<uint8> & InCSD)
```

[Разбор связанной реализации](symbols-0440.md#sym-439665)

<a id="sym-440232"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetRawData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1387 · function

```
const TArray<uint8> & ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetRawData() const
```

Границы Ctags · строки 1387–1388

```
1388 Возвращает RawData
```

<a id="sym-440233"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1389 · function

```
const TArray<uint8> & ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetCodecSpecificData() const
```

Границы Ctags · строки 1389–1390

```
1390 Возвращает CSD
```

<a id="sym-440234"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetVideoParameterSets

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1392 · function

```
const TArray<TArray<uint8>> & ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetVideoParameterSets() const
```

Границы Ctags · строки 1392–1393

```
1393 Возвращает VideoParameterSets
```

<a id="sym-440235"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetSequenceParameterSets

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1394 · function

```
const TArray<TArray<uint8>> & ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetSequenceParameterSets() const
```

Границы Ctags · строки 1394–1395

```
1395 Возвращает SequenceParameterSets
```

<a id="sym-440236"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetParsedSequenceParameterSets

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1396 · function

```
const TArray<FSequenceParameterSet> & ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetParsedSequenceParameterSets() const
```

Границы Ctags · строки 1396–1397

```
1397 Возвращает ParsedSequenceParameterSets
```

<a id="sym-440237"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralProfileSpace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1398 · function

```
uint8 ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralProfileSpace() const
```

AST · строки 1398–1399

```
1399 Возвращает GeneralProfileSpace
```

<a id="sym-440238"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralTierFlag

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1400 · function

```
uint8 ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralTierFlag() const
```

AST · строки 1400–1401

```
1401 Возвращает GeneralTierFlag
```

<a id="sym-440239"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralProfileIDC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1402 · function

```
uint8 ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralProfileIDC() const
```

AST · строки 1402–1403

```
1403 Возвращает GeneralProfileIDC
```

<a id="sym-440240"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralProfileCompatibilityFlags

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1404 · function

```
uint32 ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralProfileCompatibilityFlags() const
```

AST · строки 1404–1405

```
1405 Возвращает GeneralProfileCompatibilityFlags
```

<a id="sym-440241"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralConstraintIndicatorFlags

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1406 · function

```
uint64 ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralConstraintIndicatorFlags() const
```

AST · строки 1406–1407

```
1407 Возвращает GeneralConstraintIndicatorFlags
```

<a id="sym-440242"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralLevelIDC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1408 · function

```
uint8 ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetGeneralLevelIDC() const
```

AST · строки 1408–1409

```
1409 Возвращает GeneralLevelIDC
```

<a id="sym-440243"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetChromaFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1410 · function

```
uint8 ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetChromaFormat() const
```

AST · строки 1410–1411

```
1411 Возвращает ChromaFormat
```

<a id="sym-440244"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetBitDepthLumaMinus8

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1412 · function

```
uint8 ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetBitDepthLumaMinus8() const
```

AST · строки 1412–1413

```
1413 Возвращает BitDepthLumaMinus8
```

<a id="sym-440245"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetBitDepthChromaMinus8

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1414 · function

```
uint8 ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetBitDepthChromaMinus8() const
```

AST · строки 1414–1415

```
1415 Возвращает BitDepthChromaMinus8
```

<a id="sym-440246"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetPrefixNUTs

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1416 · function

```
const TArray<TArray<uint8>> & ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetPrefixNUTs() const
```

Границы Ctags · строки 1416–1417

```
1417 Возвращает PrefixNUTs
```

<a id="sym-440247"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetSuffixNUTs

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1418 · function

```
const TArray<TArray<uint8>> & ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetSuffixNUTs() const
```

Границы Ctags · строки 1418–1419

```
1419 Возвращает SuffixNUTs
```

<a id="sym-440248"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetCodecSpecifierRFC6381

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1421 · prototype

```
FString ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetCodecSpecifierRFC6381(const TCHAR * InPrefix) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439663)

<a id="sym-440249"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGVideo_H265.h, строка 1422 · prototype

```
FString ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetFormatInfo() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439664)

<a id="sym-440250"></a>

## FElectraDecoderBitstreamProcessorAPV::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraBitstreamProcessor_APV.h, строка 11 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraDecoderBitstreamProcessorAPV::Create(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 11–12

```
12 Возвращает MakeShareable<>(new FElectraDecoderBitstreamProcessorAPV(InDecoderParams, InInitialCodecFormat, InAdditionalFormatParams))
```

<a id="sym-440251"></a>

## FElectraDecoderBitstreamProcessorAPV::~FElectraDecoderBitstreamProcessorAPV

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraBitstreamProcessor_APV.h, строка 14 · prototype

```
FElectraDecoderBitstreamProcessorAPV::~FElectraDecoderBitstreamProcessorAPV()
```

[Разбор связанной реализации](symbols-0440.md#sym-439670)

<a id="sym-440252"></a>

## FElectraDecoderBitstreamProcessorAPV::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraBitstreamProcessor_APV.h, строка 15 · prototype

```
bool FElectraDecoderBitstreamProcessorAPV::WillModifyBitstreamInPlace()
```

[Разбор связанной реализации](symbols-0440.md#sym-439672)

<a id="sym-440253"></a>

## FElectraDecoderBitstreamProcessorAPV::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraBitstreamProcessor_APV.h, строка 16 · prototype

```
void FElectraDecoderBitstreamProcessorAPV::Clear()
```

[Разбор связанной реализации](symbols-0440.md#sym-439673)

<a id="sym-440254"></a>

## FElectraDecoderBitstreamProcessorAPV::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraBitstreamProcessor_APV.h, строка 17 · prototype

```
EProcessResult FElectraDecoderBitstreamProcessorAPV::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

[Разбор связанной реализации](symbols-0440.md#sym-439674)

<a id="sym-440255"></a>

## FElectraDecoderBitstreamProcessorAPV::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraBitstreamProcessor_APV.h, строка 18 · prototype

```
void FElectraDecoderBitstreamProcessorAPV::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439675)

<a id="sym-440256"></a>

## FElectraDecoderBitstreamProcessorAPV::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraBitstreamProcessor_APV.h, строка 19 · prototype

```
FString FElectraDecoderBitstreamProcessorAPV::GetLastError()
```

[Разбор связанной реализации](symbols-0440.md#sym-439676)

<a id="sym-440257"></a>

## FElectraDecoderBitstreamProcessorAPV::FElectraDecoderBitstreamProcessorAPV

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraBitstreamProcessor_APV.h, строка 22 · prototype

```
FElectraDecoderBitstreamProcessorAPV::FElectraDecoderBitstreamProcessorAPV(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

[Разбор связанной реализации](symbols-0440.md#sym-439671)

<a id="sym-440258"></a>

## ElectraDecodersUtil::APVVideo::ParseFrameHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 36 · prototype

```
bool ElectraDecodersUtil::APVVideo::ParseFrameHeader(FFrameInfo & OutFrameInfo,const TConstArrayView<uint8> InFramePBU)
```

[Разбор связанной реализации](symbols-0440.md#sym-439677)

<a id="sym-440259"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 52 · prototype

```
bool ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::Parse(const TConstArrayView<uint8> InDCR)
```

[Разбор связанной реализации](symbols-0440.md#sym-439680)

<a id="sym-440260"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::ParseFromAU

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 53 · prototype

```
bool ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::ParseFromAU(const TConstArrayView64<uint8> InAccessUnit)
```

[Разбор связанной реализации](symbols-0440.md#sym-439681)

<a id="sym-440261"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetRawData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 55 · function

```
const TArray<uint8> & ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetRawData() const
```

Границы Ctags · строки 55–56

```
56 Возвращает RawData
```

<a id="sym-440262"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetNumEncodedFrameVariants

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 58 · function

```
int32 ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetNumEncodedFrameVariants() const
```

AST · строки 58–59

```
59 Возвращает NumEncodedFrameVariants
```

<a id="sym-440263"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 61 · function

```
uint32 ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetWidth() const
```

AST · строки 61–62

```
62 Возвращает Width
```

<a id="sym-440264"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 63 · function

```
uint32 ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetHeight() const
```

AST · строки 63–64

```
64 Возвращает Height
```

<a id="sym-440265"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetProfile

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 65 · function

```
uint8 ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetProfile() const
```

AST · строки 65–66

```
66 Возвращает Profile
```

<a id="sym-440266"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetLevel

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 67 · function

```
uint8 ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetLevel() const
```

AST · строки 67–68

```
68 Возвращает Level
```

<a id="sym-440267"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetBand

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 69 · function

```
uint8 ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetBand() const
```

AST · строки 69–70

```
70 Возвращает Band
```

<a id="sym-440268"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetBitDepth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 71 · function

```
uint8 ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetBitDepth() const
```

AST · строки 71–72

```
72 Возвращает BitDepth
```

<a id="sym-440269"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetColorInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 73 · function

```
const FColorInfo & ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetColorInfo() const
```

Границы Ctags · строки 73–74

```
74 Возвращает ColorInfo
```

<a id="sym-440270"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetConfigurationEntries

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 75 · function

```
const TArray<FConfigurationEntry> & ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetConfigurationEntries() const
```

Границы Ctags · строки 75–76

```
76 Возвращает ConfigurationEntries
```

<a id="sym-440271"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetCodecSpecifierRFC6381

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 78 · function

```
FString ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetCodecSpecifierRFC6381() const
```

AST · строки 78–82

```
80 Объявляет — FString rfc(FString::Printf(TEXT("apv1.apvf%d.apvl%d.apvb%d"), LargestProfile, LargestLevel, LargestBand));
81 Возвращает rfc
```

<a id="sym-440272"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 84 · prototype

```
FString ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetFormatInfo()
```

[Разбор связанной реализации](symbols-0440.md#sym-439679)

<a id="sym-440273"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 86 · prototype

```
FString ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetFormatInfo(uint32 InProfile,uint32 InLevel)
```

[Разбор связанной реализации](symbols-0440.md#sym-439678)

<a id="sym-440274"></a>

## ElectraDecodersUtil::APVVideo::ParseAUIntoFramePBUSubsamples

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/OpenAPV/ElectraUtilsAPVVideo.h, строка 113 · prototype

```
void ElectraDecodersUtil::APVVideo::ParseAUIntoFramePBUSubsamples(TArray<FFramePBUInfo> & OutPBUInfos,const TConstArrayView64<uint8> InAccessUnit)
```

[Разбор связанной реализации](symbols-0440.md#sym-439684)

<a id="sym-440275"></a>

## Electra::MPEG::FVideoDecoderTimecode::~FVideoDecoderTimecode

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 21 · prototype

```
Electra::MPEG::FVideoDecoderTimecode::~FVideoDecoderTimecode()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440276"></a>

## Electra::MPEG::FVideoDecoderTimecode::GetMPEGDefinition

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 22 · function

```
FMPEGDefinition const * Electra::MPEG::FVideoDecoderTimecode::GetMPEGDefinition() const
```

Применяет унарный оператор & к DecoderTimecode и возвращает результат.

AST · строки 22–23

```
23 Возвращает &DecoderTimecode
```

<a id="sym-440277"></a>

## Electra::MPEG::FVideoDecoderTimecode::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 24 · function

```
void Electra::MPEG::FVideoDecoderTimecode::Update(const IVideoDecoderTimecode::FMPEGDefinition & InTimecode)
```

Выполняет присваивание DecoderTimecode из InTimecode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–25

```
25 Записывает в DecoderTimecode значение InTimecode
```

<a id="sym-440278"></a>

## Electra::MPEG::FVideoDecoderTimecode::UpdateWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 26 · function

```
void Electra::MPEG::FVideoDecoderTimecode::UpdateWith(const ElectraDecodersUtil::MPEG::FCommonPictureTiming & InTiming)
```

AST · строки 26–45

```
28 Записывает в DecoderTimecode.clockTimestamp значение InTiming.clockTimestamp
29 Записывает в DecoderTimecode.num_units_in_tick значение InTiming.num_units_in_tick
30 Записывает в DecoderTimecode.time_scale значение InTiming.time_scale
31 Записывает в DecoderTimecode.time_offset значение InTiming.time_offset
32 Записывает в DecoderTimecode.n_frames значение InTiming.n_frames
33 Записывает в DecoderTimecode.timing_info_present_flag значение InTiming.timing_info_present_flag
34 Записывает в DecoderTimecode.clock_timestamp_flag значение InTiming.clock_timestamp_flag
35 Записывает в DecoderTimecode.ct_type значение InTiming.ct_type
36 Записывает в DecoderTimecode.nuit_field_based_flag значение InTiming.nuit_field_based_flag
37 Записывает в DecoderTimecode.counting_type значение InTiming.counting_type
38 Записывает в DecoderTimecode.full_timestamp_flag значение InTiming.full_timestamp_flag
39 Записывает в DecoderTimecode.discontinuity_flag значение InTiming.discontinuity_flag
40 Записывает в DecoderTimecode.cnt_dropped_flag значение InTiming.cnt_dropped_flag
41 Записывает в DecoderTimecode.seconds_value значение InTiming.seconds_value
42 Записывает в DecoderTimecode.minutes_value значение InTiming.minutes_value
43 Записывает в DecoderTimecode.hours_value значение InTiming.hours_value
44 Записывает в DecoderTimecode.FromH26x значение InTiming.FromH26x
```

<a id="sym-440279"></a>

## Electra::MPEG::FColorimetryHelper::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 55 · prototype

```
void Electra::MPEG::FColorimetryHelper::Reset()
```

[Разбор связанной реализации](symbols-0440.md#sym-439685)

<a id="sym-440280"></a>

## Electra::MPEG::FColorimetryHelper::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 56 · prototype

```
void Electra::MPEG::FColorimetryHelper::Update(uint8 colour_primaries,uint8 transfer_characteristics,uint8 matrix_coeffs,uint8 video_full_range_flag,uint8 video_format)
```

[Разбор связанной реализации](symbols-0440.md#sym-439686)

<a id="sym-440281"></a>

## Electra::MPEG::FColorimetryHelper::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 57 · prototype

```
void Electra::MPEG::FColorimetryHelper::Update(const TArray<uint8> & InFromCOLRBox)
```

[Разбор связанной реализации](symbols-0440.md#sym-439687)

<a id="sym-440282"></a>

## Electra::MPEG::FColorimetryHelper::UpdateParamDict

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 58 · prototype

```
void Electra::MPEG::FColorimetryHelper::UpdateParamDict(FParamDict & InOutDictionary)
```

[Разбор связанной реализации](symbols-0440.md#sym-439688)

<a id="sym-440283"></a>

## Electra::MPEG::FColorimetryHelper::GetCurrentValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 59 · prototype

```
bool Electra::MPEG::FColorimetryHelper::GetCurrentValues(uint8 & colour_primaries,uint8 & transfer_characteristics,uint8 & matrix_coeffs) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439689)

<a id="sym-440284"></a>

## Electra::MPEG::FColorimetryHelper::FVideoDecoderColorimetry::FVideoDecoderColorimetry

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 65 · function

```
Electra::MPEG::FColorimetryHelper::FVideoDecoderColorimetry::FVideoDecoderColorimetry(uint8 colour_primaries,uint8 transfer_characteristics,uint8 matrix_coeffs,uint8 video_full_range_flag,uint8 video_format)
```

AST · строки 65–72

```
67 Записывает в Colorimetry.ColourPrimaries значение colour_primaries
68 Записывает в Colorimetry.TransferCharacteristics значение transfer_characteristics
69 Записывает в Colorimetry.MatrixCoefficients значение matrix_coeffs
70 Записывает в Colorimetry.VideoFullRangeFlag значение video_full_range_flag
71 Записывает в Colorimetry.VideoFormat значение video_format
```

<a id="sym-440285"></a>

## Electra::MPEG::FColorimetryHelper::FVideoDecoderColorimetry::~FVideoDecoderColorimetry

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 73 · prototype

```
Electra::MPEG::FColorimetryHelper::FVideoDecoderColorimetry::~FVideoDecoderColorimetry()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440286"></a>

## Electra::MPEG::FColorimetryHelper::FVideoDecoderColorimetry::GetMPEGDefinition

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 74 · function

```
IVideoDecoderColorimetry::FMPEGDefinition const * Electra::MPEG::FColorimetryHelper::FVideoDecoderColorimetry::GetMPEGDefinition() const
```

Применяет унарный оператор & к Colorimetry и возвращает результат.

AST · строки 74–75

```
75 Возвращает &Colorimetry
```

<a id="sym-440287"></a>

## Electra::MPEG::FHDRHelper::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 87 · prototype

```
void Electra::MPEG::FHDRHelper::Reset()
```

[Разбор связанной реализации](symbols-0440.md#sym-439690)

<a id="sym-440288"></a>

## Electra::MPEG::FHDRHelper::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 88 · prototype

```
void Electra::MPEG::FHDRHelper::Update(int32 BitDepth,const FColorimetryHelper & InColorimetry,const TArray<ElectraDecodersUtil::MPEG::FSEIMessage> & InGlobalPrefixSEIs,const TArray<ElectraDecodersUtil::MPEG::FSEIMessage> & InLocalPrefixSEIs,bool bIsNewCLVS)
```

[Разбор связанной реализации](symbols-0440.md#sym-439692)

<a id="sym-440289"></a>

## Electra::MPEG::FHDRHelper::UpdateFromMPEGBoxes

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 89 · prototype

```
void Electra::MPEG::FHDRHelper::UpdateFromMPEGBoxes(int32 BitDepth,const FColorimetryHelper & InColorimetry,const TArray<uint8> & InMDCVBox,const TArray<uint8> & InCLLIBox)
```

[Разбор связанной реализации](symbols-0440.md#sym-439697)

<a id="sym-440290"></a>

## Electra::MPEG::FHDRHelper::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 90 · prototype

```
void Electra::MPEG::FHDRHelper::Update(int32 BitDepth,const FColorimetryHelper & InColorimetry,const TOptional<FVideoDecoderHDRMetadata_mastering_display_colour_volume> & InMDCV,const TOptional<FVideoDecoderHDRMetadata_content_light_level_info> & InCLLI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439698)

<a id="sym-440291"></a>

## Electra::MPEG::FHDRHelper::UpdateWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 91 · prototype

```
void Electra::MPEG::FHDRHelper::UpdateWith(const ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume & InSEI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439694)

<a id="sym-440292"></a>

## Electra::MPEG::FHDRHelper::UpdateWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 92 · prototype

```
void Electra::MPEG::FHDRHelper::UpdateWith(const ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info & InSEI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439695)

<a id="sym-440293"></a>

## Electra::MPEG::FHDRHelper::UpdateWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 93 · prototype

```
void Electra::MPEG::FHDRHelper::UpdateWith(const ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics & InSEI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439696)

<a id="sym-440294"></a>

## Electra::MPEG::FHDRHelper::SetHDRType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 94 · prototype

```
void Electra::MPEG::FHDRHelper::SetHDRType(int32 BitDepth,const FColorimetryHelper & InColorimetry)
```

[Разбор связанной реализации](symbols-0440.md#sym-439691)

<a id="sym-440295"></a>

## Electra::MPEG::FHDRHelper::UpdateParamDict

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 95 · prototype

```
void Electra::MPEG::FHDRHelper::UpdateParamDict(FParamDict & InOutDictionary)
```

[Разбор связанной реализации](symbols-0440.md#sym-439699)

<a id="sym-440296"></a>

## Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::~FVideoDecoderHDRInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 100 · prototype

```
Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::~FVideoDecoderHDRInformation()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440297"></a>

## Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::GetHDRType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 101 · function

```
IVideoDecoderHDRInformation::EType Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::GetHDRType() const
```

AST · строки 101–102

```
102 Возвращает HDRType
```

<a id="sym-440298"></a>

## Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::GetMasteringDisplayColourVolume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 103 · function

```
const FVideoDecoderHDRMetadata_mastering_display_colour_volume * Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::GetMasteringDisplayColourVolume() const
```

Возвращает результат MasteringDisplayColourVolume.GetPtrOrNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–104

```
104 Возвращает MasteringDisplayColourVolume.GetPtrOrNull()
```

<a id="sym-440299"></a>

## Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::GetContentLightLevelInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 105 · function

```
const FVideoDecoderHDRMetadata_content_light_level_info * Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::GetContentLightLevelInfo() const
```

Возвращает результат ContentLightLevelInfo.GetPtrOrNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–106

```
106 Возвращает ContentLightLevelInfo.GetPtrOrNull()
```

<a id="sym-440300"></a>

## Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::SetHDRType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 107 · function

```
void Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::SetHDRType(IVideoDecoderHDRInformation::EType InHDRType)
```

Выполняет присваивание HDRType из InHDRType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–108

```
108 Записывает в HDRType значение InHDRType
```

<a id="sym-440301"></a>

## Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::SetMasteringDisplayColourVolume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 109 · function

```
void Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::SetMasteringDisplayColourVolume(const FVideoDecoderHDRMetadata_mastering_display_colour_volume & In)
```

Выполняет присваивание MasteringDisplayColourVolume из In. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–110

```
110 Записывает в MasteringDisplayColourVolume значение In
```

<a id="sym-440302"></a>

## Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::SetContentLightLevelInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/VideoDecoderHelpers.h, строка 111 · function

```
void Electra::MPEG::FHDRHelper::FVideoDecoderHDRInformation::SetContentLightLevelInfo(const FVideoDecoderHDRMetadata_content_light_level_info & In)
```

Выполняет присваивание ContentLightLevelInfo из In. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–112

```
112 Записывает в ContentLightLevelInfo значение In
```

<a id="sym-440303"></a>

## FElectraDecoderOutputSync::FElectraDecoderOutputSync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 28 · function

```
FElectraDecoderOutputSync::FElectraDecoderOutputSync()
```

AST · строки 28–28

```
28 Инициализирует — : SyncValue(0), CopyDoneSyncValue(0)
28 Пустое тело функции.
```

<a id="sym-440304"></a>

## FElectraDecoderOutputSync::FElectraDecoderOutputSync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 29 · function

```
FElectraDecoderOutputSync::FElectraDecoderOutputSync(TRefCountPtr<IUnknown> InSync,uint64 InSyncValue,TRefCountPtr<IMFSample> InMFSample=nullptr)
```

AST · строки 29–31

```
30 Инициализирует — : Sync(InSync), SyncValue(InSyncValue), CopyDoneSyncValue(0), MFSample(InMFSample)
31 Пустое тело функции.
```

<a id="sym-440305"></a>

## FElectraDecoderOutputSync::FElectraDecoderOutputSync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 32 · function

```
FElectraDecoderOutputSync::FElectraDecoderOutputSync(TRefCountPtr<IUnknown> InSync,uint64 InSyncValue,TRefCountPtr<ID3D12Fence> InCopyDoneSync,uint64 InCopyDoneSyncValue)
```

AST · строки 32–34

```
33 Инициализирует — : Sync(InSync), SyncValue(InSyncValue), CopyDoneSync(InCopyDoneSync), CopyDoneSyncValue(InCopyDoneSyncValue)
34 Пустое тело функции.
```

<a id="sym-440306"></a>

## IElectraDecoderVideoOutputImageBuffers::GetCodec4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 50 · prototype

```
uint32 IElectraDecoderVideoOutputImageBuffers::GetCodec4CC() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440307"></a>

## IElectraDecoderVideoOutputImageBuffers::GetNumberOfBuffers

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 53 · prototype

```
int32 IElectraDecoderVideoOutputImageBuffers::GetNumberOfBuffers() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440308"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferDataByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 56 · prototype

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> IElectraDecoderVideoOutputImageBuffers::GetBufferDataByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440309"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferTextureByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 59 · prototype

```
void * IElectraDecoderVideoOutputImageBuffers::GetBufferTextureByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440310"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferTextureSyncByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 62 · prototype

```
bool IElectraDecoderVideoOutputImageBuffers::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440311"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferFormatByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 65 · prototype

```
EPixelFormat IElectraDecoderVideoOutputImageBuffers::GetBufferFormatByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440312"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferEncodingByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 68 · prototype

```
EElectraTextureSamplePixelEncoding IElectraDecoderVideoOutputImageBuffers::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440313"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferPitchByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecoderPlatformOutputHandleTypes.h, строка 71 · prototype

```
int32 IElectraDecoderVideoOutputImageBuffers::GetBufferPitchByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440314"></a>

## FElectraDecodersPlatformResourcesWindows::GetD3DDeviceAndVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecodersPlatformResources.h, строка 15 · prototype

```
bool FElectraDecodersPlatformResourcesWindows::GetD3DDeviceAndVersion(void ** OutD3DDevice,int32 * OutD3DVersion)
```

[Разбор связанной реализации](symbols-0440.md#sym-439702)

<a id="sym-440315"></a>

## FElectraDecodersPlatformResourcesWindows::CreateAsyncConsecutiveTaskSync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecodersPlatformResources.h, строка 18 · prototype

```
TSharedPtr<FAsyncConsecutiveTaskSync,ESPMode::ThreadSafe> FElectraDecodersPlatformResourcesWindows::CreateAsyncConsecutiveTaskSync()
```

Реализация для этой записи пока не установлена.

<a id="sym-440316"></a>

## FElectraDecodersPlatformResourcesWindows::RunCodeAsync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecodersPlatformResources.h, строка 19 · prototype

```
bool FElectraDecodersPlatformResourcesWindows::RunCodeAsync(TFunction<void ()> && InCodeToRun,TSharedPtr<FAsyncConsecutiveTaskSync,ESPMode::ThreadSafe> InTaskSync)
```

Реализация для этой записи пока не установлена.

<a id="sym-440317"></a>

## FElectraDecodersPlatformResourcesWindows::CreatePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecodersPlatformResources.h, строка 22 · prototype

```
IDecoderPlatformResource * FElectraDecodersPlatformResourcesWindows::CreatePlatformVideoResource(void * InOwnerHandle,const TMap<FString,FVariant> InOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439700)

<a id="sym-440318"></a>

## FElectraDecodersPlatformResourcesWindows::ReleasePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecodersPlatformResources.h, строка 23 · prototype

```
void FElectraDecodersPlatformResourcesWindows::ReleasePlatformVideoResource(void * InOwnerHandle,IDecoderPlatformResource * InHandleToRelease)
```

Реализация для этой записи пока не установлена.

<a id="sym-440319"></a>

## FElectraDecodersPlatformResourcesWindows::SetupOutputTextureSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Windows/WindowsElectraDecodersPlatformResources.h, строка 25 · prototype

```
bool FElectraDecodersPlatformResourcesWindows::SetupOutputTextureSample(FString & OutErrorMessage,TSharedPtr<FElectraTextureSample,ESPMode::ThreadSafe> InOutTextureSampleToSetup,TSharedPtr<IElectraDecoderVideoOutput,ESPMode::ThreadSafe> InDecoderOutput,TSharedPtr<Electra::FParamDict,ESPMode::ThreadSafe> InOutBufferPropertes,FElectraDecodersPlatformResourcesWindows::IDecoderPlatformResource * InPlatformResource)
```

[Разбор связанной реализации](symbols-0440.md#sym-439708)

<a id="sym-440320"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraPlayerFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-440321"></a>

## ElectraPlayerFactoryModule::ElectraPlayerFactoryModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 36 · function

```
ElectraPlayerFactoryModule::ElectraPlayerFactoryModule()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-440322"></a>

## ElectraPlayerFactoryModule::CanPlayUrl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 41 · function

```
bool ElectraPlayerFactoryModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 41–44

```
43 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-440323"></a>

## ElectraPlayerFactoryModule::GetPlayabilityConfidenceScore

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 46 · function

```
int32 ElectraPlayerFactoryModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 46–96

```
48 Ветка препроцессора — #if UE_PLATFORM_ELECTRAPLAYER
50   Объявляет — Electra::FURL_RFC3986 UrlParser;
51   Если (!UrlParser.Parse(Url))
53     Если (OutErrors != nullptr)
55       Вызывает OutErrors->Add(FText::Format(LOCTEXT("MalformedURI", "The URI '{0}' could not be parsed"), FText::FromString(Url)))
59   Объявляет — FString Scheme = UrlParser.GetScheme();
60   Если (Scheme.IsEmpty())
62     Если (OutErrors != nullptr)
64       Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
66     Возвращает 0
68   Если (!SupportedUriSchemes.Contains(Scheme))
70     Если (OutErrors != nullptr)
72       Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
74     Возвращает 0
78   Объявляет — TArray<FString> PathComponents;
79   Вызывает UrlParser.GetPathComponents(PathComponents)
80   Объявляет — FString LowerCaseExtension = PathComponents.Num() ? FPaths::GetExtension(PathComponents.Last().ToLower()) : FString();
84   Если (SupportedFileExtensions.Contains(LowerCaseExtension))
86     Возвращает 100
90   Иначе
90     Если (LowerCaseExtension.IsEmpty() && (Scheme.Equals(TEXT("https")) || Scheme.Equals(TEXT("http"))))
92       Возвращает 20
95 Возвращает 0
```

<a id="sym-440324"></a>

## ElectraPlayerFactoryModule::CreatePlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 98 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> ElectraPlayerFactoryModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 98–106

```
100 Ветка препроцессора — #if UE_PLATFORM_ELECTRAPLAYER
101   Объявляет — auto PlayerModule = FModuleManager::LoadModulePtr<IElectraPlayerPluginModule>("ElectraPlayerPlugin");
102   Возвращает (PlayerModule != nullptr) ? PlayerModule->CreatePlayer(EventSink) : nullptr
103   Ветка препроцессора — #else
104     Возвращает nullptr
```

<a id="sym-440325"></a>

## ElectraPlayerFactoryModule::GetDisplayName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 108 · function

```
FText ElectraPlayerFactoryModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerDisplayName", "Electra Player". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает LOCTEXT("MediaPlayerDisplayName", "Electra Player")
```

<a id="sym-440326"></a>

## ElectraPlayerFactoryModule::GetPlayerName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 113 · function

```
FName ElectraPlayerFactoryModule::GetPlayerName() const
```

AST · строки 113–117

```
115 Объявляет — static FName PlayerName(TEXT("ElectraPlayer"));
116 Возвращает PlayerName
```

<a id="sym-440327"></a>

## ElectraPlayerFactoryModule::GetPlayerPluginGUID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 119 · function

```
FGuid ElectraPlayerFactoryModule::GetPlayerPluginGUID() const
```

AST · строки 119–123

```
121 Объявляет — static FGuid PlayerPluginGUID(0x94ee3f80, 0x8e604292, 0xb4d24dd5, 0xfdade1c2);
122 Возвращает PlayerPluginGUID
```

<a id="sym-440328"></a>

## ElectraPlayerFactoryModule::GetSupportedPlatforms

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 125 · function

```
const TArray<FString> & ElectraPlayerFactoryModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 125–128

```
127 Возвращает SupportedPlatforms
```

<a id="sym-440329"></a>

## ElectraPlayerFactoryModule::SupportsFeature

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 130 · function

```
bool ElectraPlayerFactoryModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 130–140

```
132 Возвращает ((Feature == EMediaFeature::AudioSamples) || (Feature == EMediaFeature::AudioTracks) || //(Feature == EMediaFeature::CaptionTracks) || (Feature == EMediaFeature::MetadataTracks) || //(Feature == EMediaFeature::OverlaySamples) || (Feature == EMediaFeature::SubtitleTracks) || (Feature == EMediaFeature::VideoSamples) || (Feature == EMediaFeature::VideoTracks))
```

<a id="sym-440330"></a>

## ElectraPlayerFactoryModule::StartupModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 146 · function

```
void ElectraPlayerFactoryModule::StartupModule()
```

AST · строки 146–192

```
149 Ветка препроцессора — #if UE_PLATFORM_ELECTRAPLAYER
150   Записывает в MediaModule значение FModuleManager::GetModulePtr<IMediaModule>("Media")
151   Вызывает check(MediaModule)
153   Вызывает AddSupportedPlatform(FGuid(0x3619ea87, 0xde704a48, 0xbb155175, 0x4423c26a))
154   Вызывает AddSupportedPlatform(FGuid(0xd1d5f296, 0xff834a87, 0xb20faaa9, 0xd6b8e9a6))
155   Вызывает AddSupportedPlatform(FGuid(0x988eba73, 0xf971495b, 0xafb09639, 0xf8c796bd))
156   Вызывает AddSupportedPlatform(FGuid(0x003be296, 0x17004f0c, 0x8e1f7860, 0x81efbb1f))
157   Вызывает AddSupportedPlatform(FGuid(0xb80decd6, 0x997a4b3f, 0x92063970, 0xe572c0db))
158   Вызывает AddSupportedPlatform(FGuid(0xb67dd9c6, 0x77694fd5, 0xb2b0c8bf, 0xe0c1c673))
159   Вызывает AddSupportedPlatform(FGuid(0x30ebce04, 0x2c8247bd, 0xaf873017, 0x5a27ed45))
160   Вызывает AddSupportedPlatform(FGuid(0x21f5cd78, 0xc2824344, 0xa0f32e55, 0x28059b27))
161   Вызывает AddSupportedPlatform(FGuid(0x941259d5, 0x0a2746aa, 0xadc0ba84, 0x4790ad8a))
162   Вызывает AddSupportedPlatform(FGuid(0xccf05903, 0x822b47e1, 0xb2236a28, 0xdfd78817))
163   Вызывает AddSupportedPlatform(FGuid(0x5636fbc1, 0xd2b54f62, 0xac8e7d4f, 0xb184b45a))
164   Вызывает AddSupportedPlatform(FGuid(0xb596ce6f, 0xd8324a9c, 0x84e9f880, 0x21322535))
165   Вызывает AddSupportedPlatform(FGuid(0x115de4fe, 0x241b465b, 0x970a872f, 0x3167492a))
166   Вызывает AddSupportedPlatform(FGuid(0xc0b45a33, 0x9de340c7, 0xbce24c47, 0x15c3babf))
167   Вызывает AddSupportedPlatform(FGuid(0xa478294f, 0xbd0d4ec0, 0x8830b6d4, 0xd219c1a4))
168   Вызывает AddSupportedPlatform(FGuid(0xae496f22, 0x95534328, 0xbd035b4c, 0x919dc51a))
171   Вызывает SupportedUriSchemes.Add(TEXT("http"))
172   Вызывает SupportedUriSchemes.Add(TEXT("https"))
173   Вызывает SupportedUriSchemes.Add(TEXT("file"))
176   Вызывает SupportedFileExtensions.Add(TEXT("mp4"))
177   Вызывает SupportedFileExtensions.Add(TEXT("m4v"))
178   Вызывает SupportedFileExtensions.Add(TEXT("m4a"))
179   Вызывает SupportedFileExtensions.Add(TEXT("mov"))
180   Вызывает SupportedFileExtensions.Add(TEXT("mpd"))
181   Вызывает SupportedFileExtensions.Add(TEXT("m3u8"))
182   Вызывает SupportedFileExtensions.Add(TEXT("mkv"))
183   Вызывает SupportedFileExtensions.Add(TEXT("mka"))
184   Вызывает SupportedFileExtensions.Add(TEXT("webm"))
185   Вызывает SupportedFileExtensions.Add(TEXT("mp3"))
186   Вызывает SupportedFileExtensions.Add(TEXT("mpa"))
187   Вызывает SupportedFileExtensions.Add(TEXT("aac"))
191 Вызывает MediaModule->RegisterPlayerFactory(*this)
```

<a id="sym-440331"></a>

## ElectraPlayerFactoryModule::ShutdownModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 194 · function

```
void ElectraPlayerFactoryModule::ShutdownModule()
```

AST · строки 194–204

```
197 Записывает в MediaModule значение FModuleManager::GetModulePtr<IMediaModule>("Media")
200 Если (MediaModule != nullptr)
202   Вызывает MediaModule->UnregisterPlayerFactory(*this)
```

<a id="sym-440332"></a>

## ElectraPlayerFactoryModule::AddSupportedPlatform

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 207 · function

```
void ElectraPlayerFactoryModule::AddSupportedPlatform(const FGuid & PlatformGuid)
```

AST · строки 207–214

```
209 Объявляет — FName PlatformName = MediaModule->GetPlatformName(PlatformGuid);
210 Если (!PlatformName.IsNone())
212   Вызывает SupportedPlatforms.Add(PlatformName.ToString())
```

<a id="sym-440333"></a>

## IMPLEMENT_MODULE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryModule.cpp, строка 232 · prototype

```
IMPLEMENT_MODULE(ElectraPlayerFactoryModule,ElectraPlayerFactory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-440334"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/Private/ElectraPlayerFactoryPrivate.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraPlayerFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the WmfMediaFactory module.
```

<a id="sym-440335"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraPlayerPlugin,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-440336"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraPlayerPlugin)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-440337"></a>

## FElectraPlayerPluginModule::IsInitialized

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 24 · function

```
bool FElectraPlayerPluginModule::IsInitialized() const
```

AST · строки 24–27

```
26 Возвращает bInitialized
```

<a id="sym-440338"></a>

## FElectraPlayerPluginModule::CreatePlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 29 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FElectraPlayerPluginModule::CreatePlayer(IMediaEventSink & InEventSink)
```

AST · строки 29–36

```
31 Если (bInitialized)
33   Возвращает FElectraPlayerRuntimeFactory::CreatePlayer(InEventSink, SendAnalyticMetricsDelegate, SendAnalyticMetricsPerMinuteDelegate, ReportVideoStreamingErrorDelegate, ReportSubtitlesMetricsDelegate)
35 Возвращает nullptr
```

<a id="sym-440339"></a>

## FElectraPlayerPluginModule::SendAnalyticMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 38 · function

```
void FElectraPlayerPluginModule::SendAnalyticMetrics(const TSharedPtr<IAnalyticsProviderET> & AnalyticsProvider,const FGuid & PlayerGuid)
```

Передаёт управление SendAnalyticMetricsDelegate.Broadcast с аргументами AnalyticsProvider, PlayerGuid. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает SendAnalyticMetricsDelegate.Broadcast(AnalyticsProvider, PlayerGuid)
```

<a id="sym-440340"></a>

## FElectraPlayerPluginModule::SendAnalyticMetricsPerMinute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 43 · function

```
void FElectraPlayerPluginModule::SendAnalyticMetricsPerMinute(const TSharedPtr<IAnalyticsProviderET> & AnalyticsProvider)
```

Передаёт управление SendAnalyticMetricsPerMinuteDelegate.Broadcast с аргументами AnalyticsProvider. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает SendAnalyticMetricsPerMinuteDelegate.Broadcast(AnalyticsProvider)
```

<a id="sym-440341"></a>

## FElectraPlayerPluginModule::ReportVideoStreamingError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 48 · function

```
void FElectraPlayerPluginModule::ReportVideoStreamingError(const FGuid & PlayerGuid,const FString & LastError)
```

Передаёт управление ReportVideoStreamingErrorDelegate.Broadcast с аргументами PlayerGuid, LastError. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ReportVideoStreamingErrorDelegate.Broadcast(PlayerGuid, LastError)
```

<a id="sym-440342"></a>

## FElectraPlayerPluginModule::ReportSubtitlesMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 53 · function

```
void FElectraPlayerPluginModule::ReportSubtitlesMetrics(const FGuid & PlayerGuid,const FString & URL,double ResponseTime,const FString & LastError)
```

Передаёт управление ReportSubtitlesMetricsDelegate.Broadcast с аргументами PlayerGuid, URL, ResponseTime, LastError. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает ReportSubtitlesMetricsDelegate.Broadcast(PlayerGuid, URL, ResponseTime, LastError)
```

<a id="sym-440343"></a>

## FElectraPlayerPluginModule::StartupModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 58 · function

```
void FElectraPlayerPluginModule::StartupModule()
```

AST · строки 58–77

```
61 Если (FModuleManager::Get().GetModule("ElectraPlayerRuntime"))
63   Объявляет — IElectraPlayerRuntimeModule* ElectraPlayer = &FModuleManager::Get().GetModuleChecked<IElectraPlayerRuntimeModule>("ElectraPlayerRuntime");
64   Если (!bInitialized && ElectraPlayer && ElectraPlayer->IsInitialized())
67     Если (GDynamicRHI && RHIGetInterfaceType() != ERHIInterfaceType::Null)
69       Записывает в bInitialized значение true
71     Иначе
73       Вызывает UE_LOGF(LogElectraPlayerPlugin, Log, "Dummy Dynamic RHI detected. Electra Player plugin is not initialized.")
```

<a id="sym-440344"></a>

## FElectraPlayerPluginModule::ShutdownModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 79 · function

```
void FElectraPlayerPluginModule::ShutdownModule()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в bInitialized значение false
```

<a id="sym-440345"></a>

## IMPLEMENT_MODULE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Private/ElectraPlayerPluginModule.cpp, строка 92 · prototype

```
IMPLEMENT_MODULE(FElectraPlayerPluginModule,ElectraPlayerPlugin)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-440346"></a>

## IElectraPlayerPluginModule::~IElectraPlayerPluginModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Public/IElectraPlayerPluginModule.h, строка 20 · prototype

```
IElectraPlayerPluginModule::~IElectraPlayerPluginModule()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440347"></a>

## IElectraPlayerPluginModule::IsInitialized

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Public/IElectraPlayerPluginModule.h, строка 26 · prototype

```
bool IElectraPlayerPluginModule::IsInitialized() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440348"></a>

## IElectraPlayerPluginModule::CreatePlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Public/IElectraPlayerPluginModule.h, строка 34 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> IElectraPlayerPluginModule::CreatePlayer(IMediaEventSink & EventSink)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440349"></a>

## IElectraPlayerPluginModule::SendAnalyticMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Public/IElectraPlayerPluginModule.h, строка 36 · prototype

```
void IElectraPlayerPluginModule::SendAnalyticMetrics(const TSharedPtr<IAnalyticsProviderET> & AnalyticsProvider,const FGuid & PlayerGuid)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440350"></a>

## IElectraPlayerPluginModule::SendAnalyticMetricsPerMinute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Public/IElectraPlayerPluginModule.h, строка 37 · prototype

```
void IElectraPlayerPluginModule::SendAnalyticMetricsPerMinute(const TSharedPtr<IAnalyticsProviderET> & AnalyticsProvider)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440351"></a>

## IElectraPlayerPluginModule::ReportVideoStreamingError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Public/IElectraPlayerPluginModule.h, строка 39 · prototype

```
void IElectraPlayerPluginModule::ReportVideoStreamingError(const FGuid & PlayerGuid,const FString & LastError)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440352"></a>

## IElectraPlayerPluginModule::ReportSubtitlesMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/Public/IElectraPlayerPluginModule.h, строка 40 · prototype

```
void IElectraPlayerPluginModule::ReportSubtitlesMetrics(const FGuid & PlayerGuid,const FString & URL,double ResponseTime,const FString & LastError)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440353"></a>

## FElectraPlayerPluginHandlerModule::StartupModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPluginHandler/Private/ElectraPlayerPluginHandlerModule.cpp, строка 7 · function

```
void FElectraPlayerPluginHandlerModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-440354"></a>

## FElectraPlayerPluginHandlerModule::ShutdownModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPluginHandler/Private/ElectraPlayerPluginHandlerModule.cpp, строка 12 · function

```
void FElectraPlayerPluginHandlerModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-440355"></a>

## FElectraPlayerPluginHandlerModule::StartupModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPluginHandler/Public/ElectraPlayerPluginHandlerModule.h, строка 15 · prototype

```
UE_API void FElectraPlayerPluginHandlerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0441.md#sym-440353)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-440356"></a>

## FElectraPlayerPluginHandlerModule::ShutdownModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPluginHandler/Public/ElectraPlayerPluginHandlerModule.h, строка 16 · prototype

```
UE_API void FElectraPlayerPluginHandlerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0441.md#sym-440354)

<a id="sym-440357"></a>

## ElectraMediaOptions::GetOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 87 · function

```
Electra::FVariantValue ElectraMediaOptions::GetOptionValue(TWeakPtr<IElectraSafeMediaOptionInterface,ESPMode::ThreadSafe> InFromOptions,EOptionType InWhich,const Electra::FVariantValue & DefaultValue=Electra::FVariantValue ())
```

AST · строки 87–164

```
89 Объявляет — Electra::FVariantValue Value;
90 Объявляет — TSharedPtr<IElectraSafeMediaOptionInterface, ESPMode::ThreadSafe> SafeOptions = InFromOptions.Pin();
91 Если (SafeOptions.IsValid())
93   Объявляет — IElectraSafeMediaOptionInterface::FScopedLock SafeLock(SafeOptions);
94   Объявляет — IMediaOptions *Options = SafeOptions->GetMediaOptionInterface();
95   Если (Options)
97     Выбор ветви — switch(InWhich)
99       Ветка default
101         Выходит из ближайшего цикла или switch — break;
103       Ветка EOptionType::MaxVerticalStreamResolution
105         Возвращает FVariantValue((int64)Options->GetMediaOption(MaxResolutionForMediaStreaming, (int64)0))
107       Ветка EOptionType::MaxBandwidthForStreaming
109         Возвращает FVariantValue((int64)Options->GetMediaOption(ElectraMaxStreamingBandwidth, (int64)0))
111       Ветка EOptionType::PlayListData
113         Если (Options->HasMediaOption(ElectraGetPlaylistData))
115           Вызывает check(DefaultValue.IsType(FVariantValue::EDataType::TypeFString))
116           Возвращает FVariantValue(Options->GetMediaOption(ElectraGetPlaylistData, DefaultValue.GetFString()))
118         Выходит из ближайшего цикла или switch — break;
120       Ветка EOptionType::LicenseKeyData
122         Если (Options->HasMediaOption(ElectraGetLicenseKeyData))
124           Вызывает check(DefaultValue.IsType(FVariantValue::EDataType::TypeFString))
125           Возвращает FVariantValue(Options->GetMediaOption(ElectraGetLicenseKeyData, DefaultValue.GetFString()))
127         Выходит из ближайшего цикла или switch — break;
129       Ветка EOptionType::CustomAnalyticsMetric
131         Вызывает check(DefaultValue.IsType(FVariantValue::EDataType::TypeFString))
132         Если (DefaultValue.IsType(FVariantValue::EDataType::TypeFString))
134           Объявляет — FName OptionKey(*DefaultValue.GetFString());
135           Если (Options->HasMediaOption(OptionKey))
137             Возвращает FVariantValue(Options->GetMediaOption(OptionKey, FString()))
140         Выходит из ближайшего цикла или switch — break;
142       Ветка EOptionType::PlaystartPosFromSeekPositions
144         Если (Options->HasMediaOption(ElectraGetPlaystartPosFromSeekPositions))
146           Вызывает check(DefaultValue.IsType(FVariantValue::EDataType::TypeSharedPointer))
147           Объявляет — TSharedPtr<TArray<FTimespan>, ESPMode::ThreadSafe> PosArray = DefaultValue.GetSharedPointer<TArray<FTimespan>>();
148           Если (PosArray.IsValid())
150             Объявляет — TSharedPtr<FElectraSeekablePositions, ESPMode::ThreadSafe> Res = StaticCastSharedPtr<FElectraSeekablePositions, IMediaOptions::FDataContainer, ESPMode::ThreadSafe>(Options->GetMediaOption(ElectraGetPlaystartPosFromSeekPositions, MakeShared<FElectraSeekablePositions, ESPMode::ThreadSafe>(*PosArray)));
151             Если (Res.IsValid() && Res->Data.Num())
153               Возвращает FVariantValue(int64(Res->Data[0].GetTicks()))
156           Возвращает FVariantValue()
158         Выходит из ближайшего цикла или switch — break;
163 Возвращает Value
```

<a id="sym-440358"></a>

## SanitizeMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 176 · function

```
FString SanitizeMessage(FString InMessage)
```

AST · строки 176–215

```
178 Ветка препроцессора — #if !HIDE_URLS_FROM_LOG
179   Возвращает MoveTemp(InMessage)
180   Ветка препроцессора — #else
181     Объявляет — int32 searchPos = 0;
182     Цикл с условием — while(1)
184       Объявляет — static FString SchemeStr(TEXT("://"));
185       Объявляет — static FString DotDotDotStr(TEXT("..."));
186       Объявляет — static FString TermChars(TEXT("'\",; "));
187       Объявляет — int32 schemePos = InMessage.Find(SchemeStr, ESearchCase::IgnoreCase, ESearchDir::FromStart, searchPos);
188       Если (schemePos != INDEX_NONE)
190         Обновляет schemePos операцией += с SchemeStr.Len()
193         Объявляет — int32 EndPos = InMessage.Len();
194         Объявляет — int32 Start = schemePos;
195         Цикл с условием — while(Start < EndPos)
197           Объявляет — int32 pos;
198           Если (TermChars.FindChar(InMessage[Start], pos))
200             Выходит из ближайшего цикла или switch — break;
202           Операция — ++Start
204         Вызывает InMessage.RemoveAt(schemePos, Start-schemePos)
205         Вызывает InMessage.InsertAt(schemePos, DotDotDotStr)
206         Записывает в searchPos значение schemePos + SchemeStr.Len()
208       Иначе
210         Выходит из ближайшего цикла или switch — break;
213     Возвращает InMessage
```

<a id="sym-440359"></a>

## FMetaDataDecoderOutput::~FMetaDataDecoderOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 223 · prototype

```
FMetaDataDecoderOutput::~FMetaDataDecoderOutput()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440360"></a>

## FMetaDataDecoderOutput::GetData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 224 · function

```
const void * FMetaDataDecoderOutput::GetData()
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает Data.GetData()
```

<a id="sym-440361"></a>

## FMetaDataDecoderOutput::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 225 · function

```
FTimespan FMetaDataDecoderOutput::GetDuration() const
```

AST · строки 225–225

```
225 Возвращает Duration
```

<a id="sym-440362"></a>

## FMetaDataDecoderOutput::GetSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 226 · function

```
uint32 FMetaDataDecoderOutput::GetSize() const
```

AST · строки 226–226

```
226 Возвращает (uint32) Data.Num()
```

<a id="sym-440363"></a>

## FMetaDataDecoderOutput::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 227 · function

```
FDecoderTimeStamp FMetaDataDecoderOutput::GetTime() const
```

AST · строки 227–227

```
227 Возвращает PresentationTime
```

<a id="sym-440364"></a>

## FMetaDataDecoderOutput::GetOrigin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 228 · function

```
EOrigin FMetaDataDecoderOutput::GetOrigin() const
```

AST · строки 228–228

```
228 Возвращает Origin
```

<a id="sym-440365"></a>

## FMetaDataDecoderOutput::GetDispatchedMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 229 · function

```
EDispatchedMode FMetaDataDecoderOutput::GetDispatchedMode() const
```

AST · строки 229–229

```
229 Возвращает DispatchedMode
```

<a id="sym-440366"></a>

## FMetaDataDecoderOutput::GetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 230 · function

```
const FString & FMetaDataDecoderOutput::GetSchemeIdUri() const
```

Границы Ctags · строки 230–230

```
230 Возвращает SchemeIdUri
```

<a id="sym-440367"></a>

## FMetaDataDecoderOutput::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 231 · function

```
const FString & FMetaDataDecoderOutput::GetValue() const
```

Границы Ctags · строки 231–231

```
231 Возвращает Value
```

<a id="sym-440368"></a>

## FMetaDataDecoderOutput::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 232 · function

```
const FString & FMetaDataDecoderOutput::GetID() const
```

Границы Ctags · строки 232–232

```
232 Возвращает ID
```

<a id="sym-440369"></a>

## FMetaDataDecoderOutput::GetTrackBaseTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 233 · function

```
TOptional<FDecoderTimeStamp> FMetaDataDecoderOutput::GetTrackBaseTime() const
```

AST · строки 233–233

```
233 Возвращает TrackBaseTime
```

<a id="sym-440370"></a>

## FMetaDataDecoderOutput::SetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 234 · function

```
void FMetaDataDecoderOutput::SetTime(FDecoderTimeStamp & InTime)
```

Выполняет присваивание PresentationTime из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–234

```
234 Записывает в PresentationTime значение InTime
```

<a id="sym-440371"></a>

## FElectraBinarySample::~FElectraBinarySample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 250 · prototype

```
FElectraBinarySample::~FElectraBinarySample()
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440372"></a>

## FElectraBinarySample::GetData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 251 · function

```
const void * FElectraBinarySample::GetData()
```

Возвращает результат Metadata->GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает Metadata->GetData()
```

<a id="sym-440373"></a>

## FElectraBinarySample::GetSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 252 · function

```
uint32 FElectraBinarySample::GetSize() const
```

Возвращает результат Metadata->GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает Metadata->GetSize()
```

<a id="sym-440374"></a>

## FElectraBinarySample::GetGUID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 253 · function

```
FGuid FElectraBinarySample::GetGUID() const
```

Возвращает результат IElectraBinarySample::GetSampleTypeGUID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–253

```
253 Возвращает IElectraBinarySample::GetSampleTypeGUID()
```

<a id="sym-440375"></a>

## FElectraBinarySample::GetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 254 · function

```
const FString & FElectraBinarySample::GetSchemeIdUri() const
```

Возвращает результат Metadata->GetSchemeIdUri без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 254–254

```
254 Возвращает Metadata->GetSchemeIdUri()
```

<a id="sym-440376"></a>

## FElectraBinarySample::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 255 · function

```
const FString & FElectraBinarySample::GetValue() const
```

Возвращает результат Metadata->GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–255

```
255 Возвращает Metadata->GetValue()
```

<a id="sym-440377"></a>

## FElectraBinarySample::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 256 · function

```
const FString & FElectraBinarySample::GetID() const
```

Возвращает результат Metadata->GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 256–256

```
256 Возвращает Metadata->GetID()
```

<a id="sym-440378"></a>

## FElectraBinarySample::GetDispatchedMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 257 · function

```
EDispatchedMode FElectraBinarySample::GetDispatchedMode() const
```

AST · строки 257–271

```
259 Выбор ветви — switch(Metadata->GetDispatchedMode())
261   Ветка default
262   Ветка IMetaDataDecoderOutput::EDispatchedMode::OnReceive
264     Возвращает FElectraBinarySample::EDispatchedMode::OnReceive
266   Ветка IMetaDataDecoderOutput::EDispatchedMode::OnStart
268     Возвращает FElectraBinarySample::EDispatchedMode::OnStart
```

<a id="sym-440379"></a>

## FElectraBinarySample::GetOrigin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 273 · function

```
EOrigin FElectraBinarySample::GetOrigin() const
```

AST · строки 273–291

```
275 Выбор ветви — switch(Metadata->GetOrigin())
277   Ветка default
278   Ветка IMetaDataDecoderOutput::EOrigin::TimedMetadata
280     Возвращает FElectraBinarySample::EOrigin::TimedMetadata
282   Ветка IMetaDataDecoderOutput::EOrigin::EventStream
284     Возвращает FElectraBinarySample::EOrigin::EventStream
286   Ветка IMetaDataDecoderOutput::EOrigin::InbandEventStream
288     Возвращает FElectraBinarySample::EOrigin::InbandEventStream
```

<a id="sym-440380"></a>

## FElectraBinarySample::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 293 · function

```
FMediaTimeStamp FElectraBinarySample::GetTime() const
```

AST · строки 293–297

```
295 Объявляет — FDecoderTimeStamp ts = Metadata->GetTime();
296 Возвращает FMediaTimeStamp(ts.Time, ts.SequenceIndex)
```

<a id="sym-440381"></a>

## FElectraBinarySample::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 299 · function

```
FTimespan FElectraBinarySample::GetDuration() const
```

AST · строки 299–309

```
301 Объявляет — FTimespan Duration = Metadata->GetDuration();
304 Если (Duration.IsZero())
306   Записывает в Duration значение FTimespan::FromMilliseconds(1)
308 Возвращает Duration
```

<a id="sym-440382"></a>

## FElectraBinarySample::GetTrackBaseTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 311 · function

```
TOptional<FMediaTimeStamp> FElectraBinarySample::GetTrackBaseTime() const
```

AST · строки 311–320

```
313 Объявляет — TOptional<FMediaTimeStamp> ms;
314 Объявляет — TOptional<FDecoderTimeStamp> ts = Metadata->GetTime();
315 Если (ts.IsSet())
317   Записывает в ms значение FMediaTimeStamp(ts.GetValue().Time, ts.GetValue().SequenceIndex)
319 Возвращает ms
```

<a id="sym-440383"></a>

## FElectraPlayer::FElectraPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 334 · function

```
FElectraPlayer::FElectraPlayer(IMediaEventSink & InEventSink,FElectraPlayerSendAnalyticMetricsDelegate & InSendAnalyticMetricsDelegate,FElectraPlayerSendAnalyticMetricsPerMinuteDelegate & InSendAnalyticMetricsPerMinuteDelegate,FElectraPlayerReportVideoStreamingErrorDelegate & InReportVideoStreamingErrorDelegate,FElectraPlayerReportSubtitlesMetricsDelegate & InReportSubtitlesFileMetricsDelegate)
```

AST · строки 334–379

```
339 Инициализирует — : EventSink(&InEventSink) , SendAnalyticMetricsDelegate(InSendAnalyticMetricsDelegate) , SendAnalyticMetricsPerMinuteDelegate(InSendAnalyticMetricsPerMinuteDelegate) , ReportVideoStreamingErrorDelegate(InReportVideoStreamingErrorDelegate) , ReportSubtitlesMetricsDelegate(InReportSubtitlesFileMetricsDelegate)
345 Вызывает CSV_EVENT(ElectraPlayer, TEXT("Player Creation"))
347 Записывает в bRetainPoolsForReuse значение CVarElectraRetainPools.GetValueOnAnyThread()
348 Если (bRetainPoolsForReuse)
350   Записывает в OutputAudioSamplePool значение MakeShareable(new FElectraAudioSamplePool)
351   Записывает в OutputTexturePool значение MakeShareable(new FElectraTextureSamplePool)
352   Ветка препроцессора — #if PLATFORM_ANDROID
353     Записывает в OutputTexturePoolDecoderID значение FElectraDecodersPlatformResources::RegisterOutputTexturePool(OutputTexturePool)
357 Вызывает EmptyMediaSamples.Reset(new FMediaSamples)
358 Записывает в CurrentPlaybackRange значение TRange<FTimespan>::Empty()
360 Записывает в AppTerminationHandler значение MakeSharedTS<Electra::FApplicationTerminationHandler>()
361 Записывает в AppTerminationHandler->Terminate значение [this]() { CloseInternal(); }
362 Вызывает Electra::AddTerminationNotificationHandler(AppTerminationHandler)
364 Вызывает SendAnalyticMetricsDelegate.AddRaw(this, &FElectraPlayer::SendAnalyticMetrics)
365 Вызывает SendAnalyticMetricsPerMinuteDelegate.AddRaw(this, &FElectraPlayer::SendAnalyticMetricsPerMinute)
366 Вызывает ReportVideoStreamingErrorDelegate.AddRaw(this, &FElectraPlayer::ReportVideoStreamingError)
367 Вызывает ReportSubtitlesMetricsDelegate.AddRaw(this, &FElectraPlayer::ReportSubtitlesMetrics)
369 Объявляет — FString OSMinor;
370 Записывает в AnalyticsGPUType значение GRHIAdapterName.TrimStartAndEnd()
371 Вызывает FPlatformMisc::GetOSVersions(AnalyticsOSVersion, OSMinor)
372 Вызывает AnalyticsOSVersion.TrimStartAndEndInline()
373 Записывает в AnalyticsInstanceEventCount значение 0
374 Записывает в NumQueuedAnalyticEvents значение 0
376 Вызывает ClearToDefaultState()
377 Записывает в bHasPendingError значение false
378 Записывает в bHasClosedDueToError значение false
```

<a id="sym-440384"></a>

## FElectraPlayer::FElectraPlayer::__anond08278a90102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 361 · function

```
FElectraPlayer::FElectraPlayer::__anond08278a90102()
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — [this]
361 Вызывает CloseInternal()
```

<a id="sym-440385"></a>

## FElectraPlayer::~FElectraPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 385 · function

```
FElectraPlayer::~FElectraPlayer()
```

AST · строки 385–411

```
387 Вызывает CSV_EVENT(ElectraPlayer, TEXT("Player Destruction"))
389 Вызывает Electra::RemoveTerminationNotificationHandler(AppTerminationHandler)
390 Вызывает AppTerminationHandler.Reset()
392 Вызывает CloseInternal()
394 Если (bRetainPoolsForReuse)
396   Ветка препроцессора — #if PLATFORM_ANDROID
397     Вызывает FElectraDecodersPlatformResources::UnregisterOutputTexturePool(OutputTexturePoolDecoderID)
401 Вызывает SendAnalyticMetricsDelegate.RemoveAll(this)
402 Вызывает SendAnalyticMetricsPerMinuteDelegate.RemoveAll(this)
403 Вызывает ReportVideoStreamingErrorDelegate.RemoveAll(this)
404 Вызывает ReportSubtitlesMetricsDelegate.RemoveAll(this)
405 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] ~FElectraPlayer() finished.", PlayerUniqueID)
407 Если (AsyncResourceReleaseNotification.IsValid())
409   Вызывает AsyncResourceReleaseNotification->Signal(IMediaPlayerLifecycleManagerDelegate::ResourceFlags_OutputBuffers)
```

<a id="sym-440386"></a>

## FElectraPlayer::ClearToDefaultState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 414 · function

```
void FElectraPlayer::ClearToDefaultState()
```

AST · строки 414–433

```
416 Вызывает PlayerState.Reset()
417 Записывает в NumTracksAudio значение 0
418 Записывает в NumTracksVideo значение 0
419 Записывает в NumTracksSubtitle значение 0
420 Записывает в SelectedQuality значение 0
421 Записывает в SelectedVideoTrackIndex значение -1
422 Записывает в SelectedAudioTrackIndex значение -1
423 Записывает в SelectedSubtitleTrackIndex значение -1
424 Записывает в bVideoTrackIndexDirty значение true
425 Записывает в bAudioTrackIndexDirty значение true
426 Записывает в bSubtitleTrackIndexDirty значение true
427 Записывает в bInitialSeekPerformed значение false
428 Записывает в bIsFirstBuffering значение true
429 Вызывает CurrentStreamMetadata.Reset()
430 Вызывает CurrentlyActiveVideoStreamFormat.Reset()
431 Вызывает DeferredPlayerEvents.Empty()
432 Вызывает MediaUrl.Empty()
```

<a id="sym-440387"></a>

## FElectraPlayer::SendMediaSinkEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 436 · function

```
void FElectraPlayer::SendMediaSinkEvent(EMediaEvent InEventToSend)
```

AST · строки 436–442

```
438 Если (EventSink)
440   Вызывает EventSink->ReceiveMediaEvent(InEventToSend)
```

<a id="sym-440388"></a>

## FElectraPlayer::OpenInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 446 · function

```
bool FElectraPlayer::OpenInternal(const FString & InUrl,const IMediaOptions * InOptions,const FMediaPlayerOptions * InPlayerOptions)
```

AST · строки 446–731

```
448 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
449 Вызывает CSV_EVENT(ElectraPlayer, TEXT("Open"))
451 Вызывает CloseInternal()
452 Вызывает ClearToDefaultState()
454 Объявляет — FGuid SessionID = FGuid::NewGuid();
456 Записывает в PlayerUniqueID значение ++NextPlayerUniqueID
459 Если (InOptions == nullptr)
461   Вызывает UE_LOGF(LogElectraPlayer, Error, "[%u] IMediaPlayer::Open: Options == nullptr", PlayerUniqueID)
462   Вызывает SendMediaSinkEvent(EMediaEvent::MediaOpenFailed)
463   Возвращает false
466 Записывает в OptionInterface значение StaticCastSharedPtr<IElectraSafeMediaOptionInterface>(InOptions->GetMediaOption(ElectraMediaOptions::GetSafeMediaOptions, TSharedPtr<IElectraSafeMediaOptionInterface, ESPMode::ThreadSafe>()))
467 Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] IMediaPlayer::Open", PlayerUniqueID)
470 Записывает в StaticResourceProvider значение MakeShared<FAdaptiveStreamingPlayerResourceProvider, ESPMode::ThreadSafe>(OptionInterface)
473 Вызывает PlaystartOptions.Reset()
474 Объявляет — FName Environment;
475 Если (InPlayerOptions)
477   Если (InPlayerOptions->Loop != EMediaPlayerOptionBooleanOverride::UseMediaPlayerSetting)
479     Записывает в bEnableLooping значение InPlayerOptions->Loop == EMediaPlayerOptionBooleanOverride::Enabled
480     Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] IMediaPlayer::Open: Setting initial loop state to %ls", PlayerUniqueID, bEnableLooping ? TEXT("enabled") : TEXT("disabled"))
482   Если (InPlayerOptions->SeekTimeType != EMediaPlayerOptionSeekTimeType::Ignored)
486     Если (InPlayerOptions->SeekTime > FTimespan::Zero())
488       Записывает в PlaystartOptions.TimeOffset значение InPlayerOptions->SeekTime
489       Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] IMediaPlayer::Open: Setting initial seek time to %.3f seconds", PlayerUniqueID, InPlayerOptions->SeekTime.GetTotalSeconds())
491     Иначе
493       Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] IMediaPlayer::Open: Setting initial seek time of zero will be ignored as it implies the beginning.", PlayerUniqueID)
496   Если (InPlayerOptions->TrackSelection == EMediaPlayerOptionTrackSelectMode::UseLanguageCodes)
498     Если (InPlayerOptions->TracksByLanguage.Video.Len())
500       Записывает в PlaystartOptions.InitialVideoTrackAttributes.Language_RFC4647 значение InPlayerOptions->TracksByLanguage.Video
501       Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: Asking for initial video language \"%ls\"", PlayerUniqueID, *InPlayerOptions->TracksByLanguage.Video)
503     Если (InPlayerOptions->TracksByLanguage.Audio.Len())
505       Записывает в PlaystartOptions.InitialAudioTrackAttributes.Language_RFC4647 значение InPlayerOptions->TracksByLanguage.Audio
506       Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: Asking for initial audio language \"%ls\"", PlayerUniqueID, *InPlayerOptions->TracksByLanguage.Audio)
508     Если (InPlayerOptions->TracksByLanguage.Subtitle.Len())
510       Записывает в PlaystartOptions.InitialSubtitleTrackAttributes.Language_RFC4647 значение InPlayerOptions->TracksByLanguage.Subtitle
511       Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: Asking for initial subtitle language \"%ls\"", PlayerUniqueID, *InPlayerOptions->TracksByLanguage.Subtitle)
514   Иначе
514     Если (InPlayerOptions->TrackSelection == EMediaPlayerOptionTrackSelectMode::UseTrackOptionIndices)
516       Записывает в PlaystartOptions.InitialVideoTrackAttributes.OverrideIndex значение InPlayerOptions->Tracks.Video
517       Записывает в PlaystartOptions.InitialAudioTrackAttributes.OverrideIndex значение InPlayerOptions->Tracks.Audio
518       Записывает в PlaystartOptions.InitialSubtitleTrackAttributes.OverrideIndex значение InPlayerOptions->Tracks.Subtitle
520   Объявляет — const FVariant* Env = InPlayerOptions->InternalCustomOptions.Find(MediaPlayerOptionValues::Environment());
521   Записывает в Environment значение Env ? Env->GetValue<FName>() : Environment
523 Объявляет — bool bNoPreloading = InOptions->GetMediaOption(ElectraMediaOptions::ElectraNoPreloading, (bool)false);
524 Если (bNoPreloading)
526   Записывает в PlaystartOptions.bDoNotPreload значение true
527   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: No preloading after opening media", PlayerUniqueID)
531 Объявляет — Electra::FParamDict PlayerOptions;
534 Вызывает PlayerOptions.Set(Electra::OptionKeySessionID, Electra::FVariantValue(SessionID.ToString(EGuidFormats::DigitsWithHyphensLower)))
536 Объявляет — FString ContentID = InOptions->GetMediaOption(ElectraMediaOptions::ContentID, FString());
537 Если (ContentID.IsEmpty())
539   Объявляет — FString UrlToHash(InUrl.TrimStartAndEnd());
540   Объявляет — Electra::FURL_RFC3986 up;
541   Если (up.Parse(UrlToHash))
543     Записывает в UrlToHash значение up.GetHost() + up.GetPath(false, false)
545   Записывает в ContentID значение FMD5::HashAnsiString(*UrlToHash)
548 Вызывает PlayerOptions.Set(Electra::OptionKeyContentID, Electra::FVariantValue(ContentID))
550 Перебор — for(auto &CodecOption : ElectraMediaOptions::CodecOptions)
552   Объявляет — FString Value = InOptions->GetMediaOption(CodecOption, FString());
553   Если (Value.Len())
555     Вызывает PlayerOptions.Set(CodecOption, Electra::FVariantValue(Value))
559 Объявляет — FString PlaylistProperties = InOptions->GetMediaOption(ElectraMediaOptions::PlaylistProperties, FString());
560 Если (PlaylistProperties.Len())
562   Вызывает PlayerOptions.Set(Electra::OptionKeyPlaylistProperties, Electra::FVariantValue(PlaylistProperties))
565 Объявляет — FString CMCDConfiguration = InOptions->GetMediaOption(ElectraMediaOptions::ElectraCMCDConfig, FString());
566 Если (CMCDConfiguration.Len())
568   Вызывает PlayerOptions.Set(Electra::OptionKeyCMCDConfiguration, Electra::FVariantValue(CMCDConfiguration))
571 Если (InPlayerOptions && InPlayerOptions->InternalCustomOptions.Find(MediaPlayerOptionValues::ParseTimecodeInfo()))
573   Вызывает PlayerOptions.Set(Electra::OptionKeyParseTimecodeInfo, FVariantValue())
577 Объявляет — int64 InitialStreamBitrate = InOptions->GetMediaOption(ElectraMediaOptions::ElectraInitialBitrate, (int64)-1);
578 Если (InitialStreamBitrate > 0)
580   Вызывает PlayerOptions.Set(Electra::OptionKeyInitialBitrate, Electra::FVariantValue(InitialStreamBitrate))
581   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: Using initial bitrate of %d bits/second", PlayerUniqueID, (int32)InitialStreamBitrate)
583 Объявляет — FString MediaMimeType = InOptions->GetMediaOption(ElectraMediaOptions::Mimetype, FString());
584 Если (MediaMimeType.Len())
586   Вызывает PlayerOptions.Set(Electra::OptionKeyMimeType, Electra::FVariantValue(MediaMimeType))
587   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: Setting media mime type to \"%ls\"", PlayerUniqueID, *MediaMimeType)
589 Объявляет — int64 MaxVerticalHeight = InOptions->GetMediaOption(ElectraMediaOptions::MaxElectraVerticalResolution, (int64)-1);
590 Если (MaxVerticalHeight > 0)
592   Вызывает PlayerOptions.Set(Electra::OptionKeyMaxVerticalResolution, Electra::FVariantValue(MaxVerticalHeight))
593   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: Limiting vertical resolution to %d for all streams", PlayerUniqueID, (int32)MaxVerticalHeight)
595 Объявляет — int64 MaxVerticalHeightAt60 = InOptions->GetMediaOption(ElectraMediaOptions::MaxElectraVerticalResolutionOf60fpsVideos, (int64)-1);
596 Если (MaxVerticalHeightAt60 > 0)
598   Вызывает PlayerOptions.Set(Electra::OptionKeyMaxVerticalResolutionAbove30fps, Electra::FVariantValue(MaxVerticalHeightAt60))
599   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: Limiting vertical resolution to %d for streams >30fps", PlayerUniqueID, (int32)MaxVerticalHeightAt60)
601 Объявляет — double LiveEdgeDistanceForNormalPresentation = InOptions->GetMediaOption(ElectraMediaOptions::ElectraLivePresentationOffset, (double)-1.0);
602 Если (LiveEdgeDistanceForNormalPresentation > 0.0)
604   Вызывает PlayerOptions.Set(Electra::OptionKeyLiveSeekableEndOffset, Electra::FVariantValue(Electra::FTimeValue().SetFromSeconds(LiveEdgeDistanceForNormalPresentation)))
605   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: Setting distance to live edge for normal presentations to %.3f seconds", PlayerUniqueID, LiveEdgeDistanceForNormalPresentation)
607 Объявляет — bool bThrowErrorWhenRebuffering = InOptions->GetMediaOption(ElectraMediaOptions::ElectraThrowErrorWhenRebuffering, (bool)false);
608 Если (bThrowErrorWhenRebuffering)
610   Вызывает PlayerOptions.Set(Electra::OptionThrowErrorWhenRebuffering, Electra::FVariantValue(bThrowErrorWhenRebuffering))
611   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: Throw playback error when rebuffering", PlayerUniqueID)
613 Объявляет — FString CDNHTTPStatusDenyStream = InOptions->GetMediaOption(ElectraMediaOptions::ElectraGetDenyStreamCode, FString());
614 Если (CDNHTTPStatusDenyStream.Len())
616   Объявляет — int32 HTTPStatus = -1;
617   Вызывает LexFromString(HTTPStatus, *CDNHTTPStatusDenyStream)
618   Если (HTTPStatus > 0 && HTTPStatus < 1000)
620     Вызывает PlayerOptions.Set(Electra::ABR::OptionKeyABR_CDNSegmentDenyHTTPStatus, Electra::FVariantValue((int64)HTTPStatus))
621     Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaPlayer::Open: CDN HTTP status %d will deny a stream permanently", PlayerUniqueID, HTTPStatus)
627 Если (Environment == MediaPlayerOptionValues::Environment_Preview() || Environment == MediaPlayerOptionValues::Environment_Sequencer())
629   Вызывает PlayerOptions.Set(Electra::OptionKeyWorkerThreads, Electra::FVariantValue(FString(TEXT("worker"))))
634 Объявляет — int64 DefaultValue = 0;
635 Объявляет — int64 MaxVerticalStreamResolution = InOptions->GetMediaOption(ElectraMediaOptions::MaxResolutionForMediaStreaming, DefaultValue);
636 Если (MaxVerticalStreamResolution != 0)
638   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] IMediaPlayer::Open: Limiting max resolution to %d", PlayerUniqueID, (int32)MaxVerticalStreamResolution)
639   Записывает в PlaystartOptions.MaxVerticalStreamResolution значение (int32)MaxVerticalStreamResolution
642 Объявляет — int64 MaxBandwidthForStreaming = InOptions->GetMediaOption(ElectraMediaOptions::ElectraMaxStreamingBandwidth, (int64)0);
643 Если (MaxBandwidthForStreaming > 0)
645   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Limiting max streaming bandwidth to %d bps", PlayerUniqueID, (int32)MaxBandwidthForStreaming)
646   Записывает в PlaystartOptions.MaxBandwidthForStreaming значение (int32)MaxBandwidthForStreaming
649 Записывает в AnalyticsInstanceEventCount значение 0
650 Вызывает QueuedAnalyticEvents.Empty()
651 Записывает в NumQueuedAnalyticEvents значение 0
653 Записывает в AnalyticsInstanceGuid значение SessionID.ToString(EGuidFormats::Digits)
654 Вызывает UpdateAnalyticsCustomValues()
656 Вызывает Statistics.Reset()
659 Записывает в MediaUrl значение InUrl.TrimStartAndEnd()
660 Записывает в bHasPendingError значение false
661 Записывает в bHasClosedDueToError значение false
665 Объявляет — TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> NewPlayer = MakeShared<FInternalPlayerImpl, ESPMode::ThreadSafe>();
668 Объявляет — IAdaptiveStreamingPlayer::FCreateParam CreateParams;
669 Если (!bRetainPoolsForReuse)
671   Записывает в CreateParams.OutputTexturePool значение MakeShareable(new FElectraTextureSamplePool)
672   Записывает в CreateParams.OutputAudioSamplePool значение MakeShareable(new FElectraAudioSamplePool)
673   Ветка препроцессора — #if PLATFORM_ANDROID
674     Записывает в OutputTexturePoolDecoderID значение FElectraDecodersPlatformResources::RegisterOutputTexturePool(CreateParams.OutputTexturePool)
677 Иначе
679   Записывает в CreateParams.OutputTexturePool значение OutputTexturePool
680   Записывает в CreateParams.OutputAudioSamplePool значение OutputAudioSamplePool
682 Вызывает PlayerOptions.Set(Electra::OptionKeyOutputTexturePoolID, FVariantValue(OutputTexturePoolDecoderID))
683 Записывает в CreateParams.ExternalPlayerGUID значение PlayerGuid
684 Объявляет — FString WorkerThreadOption = PlayerOptions.GetValue(Electra::OptionKeyWorkerThreads).SafeGetFString(TEXT("shared"));
685 Записывает в CreateParams.WorkerThreads значение WorkerThreadOption.Equals(TEXT("worker"), ESearchCase::IgnoreCase) ? IAdaptiveStreamingPlayer::FCreateParam::EWorkerThreads::DedicatedWorker : WorkerThreadOption.Equals(TEXT("worker_and_events"), ESearchCase::IgnoreCase) ? IAdaptiveStreamingPlayer::FCreateParam::EWorkerThreads::DedicatedWorkerAndEventDispatch : IAdaptiveStreamingPlayer::FCreateParam::EWorkerThreads::Shared
688 Записывает в NewPlayer->AdaptivePlayer значение IAdaptiveStreamingPlayer::Create(CreateParams)
689 Вызывает NewPlayer->AdaptivePlayer->AddMetricsReceiver(this)
690 Вызывает NewPlayer->AdaptivePlayer->SetStaticResourceProviderCallback(StaticResourceProvider)
693 Записывает в MediaPlayerEventReceiver значение MakeSharedTS<FAEMSEventReceiver>()
694 Вызывает MediaPlayerEventReceiver->GetEventReceivedDelegate().BindRaw(this, &FElectraPlayer::OnMediaPlayerEventReceived)
695 Вызывает NewPlayer->AdaptivePlayer->AddAEMSReceiver(MediaPlayerEventReceiver, TEXT("*"), TEXT(""), IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnReceive)
696 Вызывает NewPlayer->AdaptivePlayer->Initialize(PlayerOptions)
700 Если (PlaystartOptions.MaxVerticalStreamResolution.IsSet())
702   Вызывает NewPlayer->AdaptivePlayer->SetMaxResolution(0, PlaystartOptions.MaxVerticalStreamResolution.GetValue())
704 Если (PlaystartOptions.MaxBandwidthForStreaming.IsSet())
706   Вызывает NewPlayer->AdaptivePlayer->SetBitrateCeiling(PlaystartOptions.MaxBandwidthForStreaming.GetValue())
711 Если (bFrameAccurateSeeking.IsSet())
713   Вызывает NewPlayer->AdaptivePlayer->EnableFrameAccurateSeeking(bFrameAccurateSeeking.GetValue())
717 Записывает в CurrentPlayer значение MoveTemp(NewPlayer)
718 Если (bEnableLooping.IsSet())
720   Вызывает SetLooping(bEnableLooping.GetValue())
722 Если (!CurrentPlaybackRange.IsEmpty())
724   Вызывает SetPlaybackTimeRange(CurrentPlaybackRange)
727 Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] IMediaPlayer::Open(%ls)", PlayerUniqueID, *SanitizeMessage(MediaUrl))
728 Вызывает CurrentPlayer->AdaptivePlayer->LoadManifest(MediaUrl)
730 Возвращает true
```

<a id="sym-440389"></a>

## FElectraPlayer::CloseInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 738 · function

```
void FElectraPlayer::CloseInternal()
```

AST · строки 738–790

```
740 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
742 Вызывает OptionInterface.Reset()
744 Объявляет — TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> Player = CurrentPlayer;
745 Если (!Player.IsValid())
747   Завершает вызов без значения
750 Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] IMediaPlayer::Close()", PlayerUniqueID)
751 Вызывает CSV_EVENT(ElectraPlayer, TEXT("Close"))
755 Записывает в PlayerState.State значение EMediaState::Closed
756 Вызывает MediaUrl.Empty()
757 Вызывает PlaystartOptions.TimeOffset.Reset()
758 Вызывает PlaystartOptions.InitialAudioTrackAttributes.Reset()
759 Записывает в CurrentPlaybackRange значение TRange<FTimespan>::Empty()
760 Вызывает bFrameAccurateSeeking.Reset()
761 Вызывает bEnableLooping.Reset()
764 Если (Player->AdaptivePlayer.IsValid())
766   Если (MediaPlayerEventReceiver.IsValid())
768     Вызывает MediaPlayerEventReceiver->GetEventReceivedDelegate().Unbind()
769     Вызывает Player->AdaptivePlayer->RemoveAEMSReceiver(MediaPlayerEventReceiver, TEXT("*"), TEXT(""), IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnReceive)
770     Вызывает MediaPlayerEventReceiver.Reset()
772   Вызывает Player->AdaptivePlayer->SetStaticResourceProviderCallback(nullptr)
773   Вызывает Player->AdaptivePlayer->RemoveMetricsReceiver(this)
777 Вызывает StaticResourceProvider->ClearPendingRequests()
779 Вызывает HandlePlayerEventPlaybackStopped()
780 Вызывает LogStatistics()
782 Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::TracksChanged)
783 Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::MediaClosed)
786 Вызывает CurrentPlayer.Reset()
789 Вызывает FInternalPlayerImpl::DoCloseAsync(MoveTemp(Player), PlayerUniqueID, AsyncResourceReleaseNotification, bRetainPoolsForReuse==false, OutputTexturePoolDecoderID)
```

<a id="sym-440390"></a>

## FElectraPlayer::FInternalPlayerImpl::DoCloseAsync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 792 · function

```
void FElectraPlayer::FInternalPlayerImpl::DoCloseAsync(TSharedPtr<FInternalPlayerImpl,ESPMode::ThreadSafe> && InPlayer,uint32 InPlayerID,TSharedPtr<IAsyncResourceReleaseNotification,ESPMode::ThreadSafe> InAsyncResourceReleaseNotification,bool bReleasePools,int64 TexturePoolDecoderID)
```

Границы Ctags · строки 792–822

```
794 Объявляет — TFunction<void()> CloseTask = [InPlayer, InPlayerID, InAsyncResourceReleaseNotification, bReleasePools, TexturePoolDecoderID]() { double TimeCloseBegan = FPlatformTime::Seconds(); InPlayer->AdaptivePlayer->Stop(); InPlayer->AdaptivePlayer.Reset(); if (bReleasePools) { #if PLATFORM_ANDROID FElectraDecodersPlatformResources::UnregisterOutputTexturePool(TexturePoolDecoderID); #endif } double TimeCloseEnded = FPlatformTime::Seconds(); UE_LOGF(LogElectraPlayer, Verbose, "[%u] DoCloseAsync() finished after %.3f msec!", InPlayerID, (TimeCloseEnded - TimeCloseBegan) * 1000.0); if (InAsyncResourceReleaseNotification.IsValid()) { InAsyncResourceReleaseNotification->Signal(IMediaPlayerLifecycleManagerDelegate::ResourceFlags_Decoder); } };
814 Если (GIsRunning)
816   Вызывает FMediaRunnable::EnqueueAsyncTask(MoveTemp(CloseTask))
818 Иначе
820   Вызывает CloseTask()
```

<a id="sym-440391"></a>

## FElectraPlayer::FInternalPlayerImpl::DoCloseAsync::__anond08278a90202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 795 · function

```
FElectraPlayer::FInternalPlayerImpl::DoCloseAsync::__anond08278a90202()
```

Лямбда AST · строки 795–813

```
794 Захват лямбды — [InPlayer, InPlayerID, InAsyncResourceReleaseNotification, bReleasePools, TexturePoolDecoderID]
796 Объявляет — double TimeCloseBegan = FPlatformTime::Seconds();
797 Вызывает InPlayer->AdaptivePlayer->Stop()
798 Вызывает InPlayer->AdaptivePlayer.Reset()
800 Если (bReleasePools)
802   Ветка препроцессора — #if PLATFORM_ANDROID
803     Вызывает FElectraDecodersPlatformResources::UnregisterOutputTexturePool(TexturePoolDecoderID)
807 Объявляет — double TimeCloseEnded = FPlatformTime::Seconds();
808 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] DoCloseAsync() finished after %.3f msec!", InPlayerID, (TimeCloseEnded - TimeCloseBegan) * 1000.0)
809 Если (InAsyncResourceReleaseNotification.IsValid())
811   Вызывает InAsyncResourceReleaseNotification->Signal(IMediaPlayerLifecycleManagerDelegate::ResourceFlags_Decoder)
```

<a id="sym-440392"></a>

## FElectraPlayer::FPlayerState::GetRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 828 · function

```
float FElectraPlayer::FPlayerState::GetRate() const
```

Границы Ctags · строки 828–831

```
830 Возвращает IntendedPlayRate.IsSet() ? IntendedPlayRate.GetValue() : CurrentPlayRate
```

<a id="sym-440393"></a>

## FElectraPlayer::FPlayerState::GetState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 833 · function

```
EMediaState FElectraPlayer::FPlayerState::GetState() const
```

Границы Ctags · строки 833–840

```
835 Если (IntendedPlayRate.IsSet() && (State == EMediaState::Playing || State == EMediaState::Paused || State == EMediaState::Stopped))
837   Возвращает IntendedPlayRate.GetValue() != 0.0f ? EMediaState::Playing : EMediaState::Paused
839 Возвращает State
```

<a id="sym-440394"></a>

## FElectraPlayer::FPlayerState::GetStatus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 842 · function

```
EMediaStatus FElectraPlayer::FPlayerState::GetStatus() const
```

Границы Ctags · строки 842–845

```
844 Возвращает Status
```

<a id="sym-440395"></a>

## FElectraPlayer::FPlayerState::SetIntendedPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 847 · function

```
void FElectraPlayer::FPlayerState::SetIntendedPlayRate(float InIntendedRate)
```

Выполняет присваивание IntendedPlayRate из InIntendedRate. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 847–850

```
849 Записывает в IntendedPlayRate значение InIntendedRate
```

<a id="sym-440396"></a>

## FElectraPlayer::FPlayerState::SetPlayRateFromPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 852 · function

```
void FElectraPlayer::FPlayerState::SetPlayRateFromPlayer(float InCurrentPlayerPlayRate)
```

Границы Ctags · строки 852–860

```
854 Записывает в CurrentPlayRate значение InCurrentPlayerPlayRate
856 Если (IntendedPlayRate.IsSet() && IntendedPlayRate.GetValue() >= 0.0f)
858   Вызывает IntendedPlayRate.Reset()
```

<a id="sym-440397"></a>

## FElectraPlayer::TickInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 866 · function

```
void FElectraPlayer::TickInternal(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 866–945

```
868 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
869 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_ElectraPlayer_TickInput)
870 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, TickInput)
872 Объявляет — TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> Player = CurrentPlayer;
873 Если (Player.IsValid() && PlayerState.State != EMediaState::Error)
877   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_ElectraPlayer_StaticResourceRequest)
878   Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, StaticResourceRequest)
879   Вызывает StaticResourceProvider->ProcessPendingStaticResourceRequests()
884   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_ElectraPlayer_QueryOptions)
885   Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, QueryOptions)
886   Объявляет — FVariantValue VerticalResoLimit = ElectraMediaOptions::GetOptionValue(OptionInterface, ElectraMediaOptions::EOptionType::MaxVerticalStreamResolution, FVariantValue());
887   Если (VerticalResoLimit.IsValid())
889     Объявляет — int64 NewVerticalStreamResolution = VerticalResoLimit.GetInt64();
890     Если (NewVerticalStreamResolution != PlaystartOptions.MaxVerticalStreamResolution.Get(0))
892       Записывает в PlaystartOptions.MaxVerticalStreamResolution значение NewVerticalStreamResolution
893       Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Limiting max vertical resolution to %d", PlayerUniqueID, (int32)NewVerticalStreamResolution)
894       Вызывает Player->AdaptivePlayer->SetMaxResolution(0, (int32)NewVerticalStreamResolution)
898   Объявляет — FVariantValue BandwidthLimit = ElectraMediaOptions::GetOptionValue(OptionInterface, ElectraMediaOptions::EOptionType::MaxBandwidthForStreaming, FVariantValue());
899   Если (BandwidthLimit.IsValid())
901     Объявляет — int64 NewBandwidthForStreaming = BandwidthLimit.GetInt64();
902     Если (NewBandwidthForStreaming != PlaystartOptions.MaxBandwidthForStreaming.Get(0))
904       Записывает в PlaystartOptions.MaxBandwidthForStreaming значение NewBandwidthForStreaming
905       Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Limiting max streaming bandwidth to %d bps", PlayerUniqueID, (int32)NewBandwidthForStreaming)
906       Вызывает Player->AdaptivePlayer->SetBitrateCeiling((int32)NewBandwidthForStreaming)
913   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_ElectraPlayer_PlayerEvents)
914   Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, PlayerEvents)
915   Вызывает HandleDeferredPlayerEvents()
916   Если (bHasPendingError)
918     Записывает в bHasPendingError значение false
919     Если (PlayerState.State == EMediaState::Preparing)
921       Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::MediaOpenFailed)
923     Иначе
923       Если (PlayerState.State == EMediaState::Playing)
925         Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::MediaClosed)
928     Записывает в bHasClosedDueToError значение true
929     Вызывает CloseInternal()
930     Записывает в PlayerState.State значение EMediaState::Error
934 Иначе
936   Вызывает DeferredPlayerEvents.Empty()
940 Объявляет — EMediaEvent Event;
941 Цикл с условием — while(DeferredMediaEvents.Dequeue(Event))
943   Вызывает SendMediaSinkEvent(Event)
```

<a id="sym-440398"></a>

## FElectraPlayer::IsLive

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 947 · function

```
bool FElectraPlayer::IsLive()
```

AST · строки 947–960

```
949 Объявляет — auto Player = CurrentPlayer;
950 Если (Player.IsValid())
952   Объявляет — Electra::FTimeValue Dur = Player->AdaptivePlayer->GetDuration();
953   Если (Dur.IsValid())
955     Возвращает Dur.IsInfinity()
959 Возвращает true
```

<a id="sym-440399"></a>

## FElectraPlayer::TriggerFirstSeekIfNecessary

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 962 · function

```
void FElectraPlayer::TriggerFirstSeekIfNecessary()
```

AST · строки 962–1007

```
964 Если (!bInitialSeekPerformed)
966   Записывает в bInitialSeekPerformed значение true
969   Объявляет — IAdaptiveStreamingPlayer::FSeekParam playParam;
972   Если (PlaystartOptions.TimeOffset.IsSet())
974     Объявляет — FTimespan Target;
975     Вызывает CalculateTargetSeekTime(Target, PlaystartOptions.TimeOffset.GetValue())
976     Вызывает playParam.Time.SetFromHNS(Target.GetTicks())
978   Иначе
985   Объявляет — TSharedPtr<TArray<FTimespan>, ESPMode::ThreadSafe> SeekablePositions = MakeShared<TArray<FTimespan>, ESPMode::ThreadSafe>();
986   Объявляет — FVariantValue PlaystartPos = ElectraMediaOptions::GetOptionValue(OptionInterface, ElectraMediaOptions::EOptionType::PlaystartPosFromSeekPositions, FVariantValue(SeekablePositions));
987   Если (PlaystartPos.IsValid())
989     Вызывает check(PlaystartPos.IsType(FVariantValue::EDataType::TypeInt64))
990     Вызывает playParam.Time.SetFromHNS(PlaystartPos.GetInt64())
994   Объявляет — auto Player = CurrentPlayer;
995   Если (Player.IsValid())
998     Объявляет — IAdaptiveStreamingPlayer::FEventReplayState evtrs;
999     Вызывает Player->AdaptivePlayer->GetReplayEventState(evtrs)
1000     Если (evtrs.bIsReplayEvent)
1002       Вызывает playParam.Time.SetToInvalid()
1004     Вызывает Player->AdaptivePlayer->SeekTo(playParam)
```

<a id="sym-440400"></a>

## FElectraPlayer::CalculateTargetSeekTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1009 · function

```
void FElectraPlayer::CalculateTargetSeekTime(FTimespan & OutTargetTime,const FTimespan & InTime)
```

AST · строки 1009–1066

```
1011 Объявляет — auto Player = CurrentPlayer;
1012 Если (Player.IsValid())
1014   Объявляет — Electra::FTimeValue newTime;
1015   Объявляет — Electra::FTimeRange playRange;
1016   Вызывает newTime.SetFromHNS(InTime.GetTicks())
1017   Вызывает Player->AdaptivePlayer->GetSeekableRange(playRange)
1024   Если (IsLive())
1027     Если (InTime == FTimespan::MaxValue())
1029       Записывает в OutTargetTime значение InTime
1030       Завершает вызов без значения
1033     Если (newTime.GetAsHNS() < 0)
1035       Записывает в newTime значение Electra::FTimeValue::GetZero() - newTime
1038     Записывает в newTime значение playRange.End - newTime
1040     Если (newTime < playRange.Start)
1042       Записывает в newTime значение playRange.Start
1045   Иначе
1052     Если (newTime < playRange.Start)
1054       Записывает в newTime значение playRange.Start
1064   Записывает в OutTargetTime значение FTimespan(newTime.GetAsHNS())
```

<a id="sym-440401"></a>

## FElectraPlayer::GetTrackStreamMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1070 · function

```
TSharedPtr<Electra::FTrackMetadata,ESPMode::ThreadSafe> FElectraPlayer::GetTrackStreamMetadata(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 1070–1095

```
1072 Объявляет — auto Player = CurrentPlayer;
1073 Если (!Player.IsValid())
1075   Возвращает nullptr
1077 Объявляет — TArray<Electra::FTrackMetadata> TrackMetaData;
1078 Если (InTrackType == EMediaTrackType::Video)
1080   Вызывает Player->AdaptivePlayer->GetTrackMetadata(TrackMetaData, Electra::EStreamType::Video)
1082 Иначе
1082   Если (InTrackType == EMediaTrackType::Audio)
1084     Вызывает Player->AdaptivePlayer->GetTrackMetadata(TrackMetaData, Electra::EStreamType::Audio)
1086   Иначе
1086     Если (InTrackType == EMediaTrackType::Subtitle)
1088       Вызывает Player->AdaptivePlayer->GetTrackMetadata(TrackMetaData, Electra::EStreamType::Subtitle)
1090 Если (InTrackIndex >= 0 && InTrackIndex < TrackMetaData.Num())
1092   Возвращает MakeShared<Electra::FTrackMetadata, ESPMode::ThreadSafe>(TrackMetaData[InTrackIndex])
1094 Возвращает nullptr
```

<a id="sym-440402"></a>

## FElectraPlayer::HandleDeferredPlayerEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1101 · function

```
void FElectraPlayer::HandleDeferredPlayerEvents()
```

AST · строки 1101–1278

```
1103 Объявляет — TSharedPtrTS<FPlayerMetricEventBase> Event;
1104 Цикл с условием — while(DeferredPlayerEvents.Dequeue(Event))
1106   Выбор ветви — switch(Event->Type)
1108     Ветка FPlayerMetricEventBase::EType::OpenSource
1110       Объявляет — FPlayerMetricEvent_OpenSource* Ev = static_cast<FPlayerMetricEvent_OpenSource*>(Event.Get());
1111       Вызывает HandlePlayerEventOpenSource(Ev->URL)
1112       Выходит из ближайшего цикла или switch — break;
1114     Ветка FPlayerMetricEventBase::EType::ReceivedMainPlaylist
1116       Объявляет — FPlayerMetricEvent_ReceivedMainPlaylist* Ev = static_cast<FPlayerMetricEvent_ReceivedMainPlaylist*>(Event.Get());
1117       Вызывает HandlePlayerEventReceivedMainPlaylist(Ev->EffectiveURL)
1118       Выходит из ближайшего цикла или switch — break;
1120     Ветка FPlayerMetricEventBase::EType::ReceivedPlaylists
1122       Вызывает HandlePlayerEventReceivedPlaylists()
1123       Выходит из ближайшего цикла или switch — break;
1125     Ветка FPlayerMetricEventBase::EType::TracksChanged
1127       Вызывает HandlePlayerEventTracksChanged()
1128       Выходит из ближайшего цикла или switch — break;
1130     Ветка FPlayerMetricEventBase::EType::PlaylistDownload
1132       Объявляет — FPlayerMetricEvent_PlaylistDownload* Ev = static_cast<FPlayerMetricEvent_PlaylistDownload*>(Event.Get());
1133       Вызывает HandlePlayerEventPlaylistDownload(Ev->PlaylistDownloadStats)
1134       Выходит из ближайшего цикла или switch — break;
1136     Ветка FPlayerMetricEventBase::EType::BufferingStart
1138       Объявляет — FPlayerMetricEvent_BufferingStart* Ev = static_cast<FPlayerMetricEvent_BufferingStart*>(Event.Get());
1139       Вызывает HandlePlayerEventBufferingStart(Ev->BufferingReason)
1140       Выходит из ближайшего цикла или switch — break;
1142     Ветка FPlayerMetricEventBase::EType::BufferingEnd
1144       Объявляет — FPlayerMetricEvent_BufferingEnd* Ev = static_cast<FPlayerMetricEvent_BufferingEnd*>(Event.Get());
1145       Вызывает HandlePlayerEventBufferingEnd(Ev->BufferingReason)
1146       Выходит из ближайшего цикла или switch — break;
1148     Ветка FPlayerMetricEventBase::EType::Bandwidth
1150       Объявляет — FPlayerMetricEvent_Bandwidth* Ev = static_cast<FPlayerMetricEvent_Bandwidth*>(Event.Get());
1151       Вызывает HandlePlayerEventBandwidth(Ev->EffectiveBps, Ev->ThroughputBps, Ev->LatencyInSeconds)
1152       Выходит из ближайшего цикла или switch — break;
1154     Ветка FPlayerMetricEventBase::EType::BufferUtilization
1156       Объявляет — FPlayerMetricEvent_BufferUtilization* Ev = static_cast<FPlayerMetricEvent_BufferUtilization*>(Event.Get());
1157       Вызывает HandlePlayerEventBufferUtilization(Ev->BufferStats)
1158       Выходит из ближайшего цикла или switch — break;
1160     Ветка FPlayerMetricEventBase::EType::SegmentDownload
1162       Объявляет — FPlayerMetricEvent_SegmentDownload* Ev = static_cast<FPlayerMetricEvent_SegmentDownload*>(Event.Get());
1163       Вызывает HandlePlayerEventSegmentDownload(Ev->SegmentDownloadStats)
1164       Выходит из ближайшего цикла или switch — break;
1166     Ветка FPlayerMetricEventBase::EType::LicenseKey
1168       Объявляет — FPlayerMetricEvent_LicenseKey* Ev = static_cast<FPlayerMetricEvent_LicenseKey*>(Event.Get());
1169       Вызывает HandlePlayerEventLicenseKey(Ev->LicenseKeyStats)
1170       Выходит из ближайшего цикла или switch — break;
1172     Ветка FPlayerMetricEventBase::EType::DataAvailabilityChange
1174       Объявляет — FPlayerMetricEvent_DataAvailabilityChange* Ev = static_cast<FPlayerMetricEvent_DataAvailabilityChange*>(Event.Get());
1175       Вызывает HandlePlayerEventDataAvailabilityChange(Ev->DataAvailability)
1176       Выходит из ближайшего цикла или switch — break;
1178     Ветка FPlayerMetricEventBase::EType::VideoQualityChange
1180       Объявляет — FPlayerMetricEvent_VideoQualityChange* Ev = static_cast<FPlayerMetricEvent_VideoQualityChange*>(Event.Get());
1181       Вызывает HandlePlayerEventVideoQualityChange(Ev->NewBitrate, Ev->PreviousBitrate, Ev->bIsDrasticDownswitch)
1182       Выходит из ближайшего цикла или switch — break;
1184     Ветка FPlayerMetricEventBase::EType::AudioQualityChange
1186       Объявляет — FPlayerMetricEvent_AudioQualityChange* Ev = static_cast<FPlayerMetricEvent_AudioQualityChange*>(Event.Get());
1187       Вызывает HandlePlayerEventAudioQualityChange(Ev->NewBitrate, Ev->PreviousBitrate, Ev->bIsDrasticDownswitch)
1188       Выходит из ближайшего цикла или switch — break;
1190     Ветка FPlayerMetricEventBase::EType::CodecFormatChange
1192       Объявляет — FPlayerMetricEvent_CodecFormatChange* Ev = static_cast<FPlayerMetricEvent_CodecFormatChange*>(Event.Get());
1193       Вызывает HandlePlayerEventCodecFormatChange(Ev->NewDecodingFormat)
1194       Выходит из ближайшего цикла или switch — break;
1196     Ветка FPlayerMetricEventBase::EType::PrerollStart
1198       Вызывает HandlePlayerEventPrerollStart()
1199       Выходит из ближайшего цикла или switch — break;
1201     Ветка FPlayerMetricEventBase::EType::PrerollEnd
1203       Вызывает HandlePlayerEventPrerollEnd()
1204       Выходит из ближайшего цикла или switch — break;
1206     Ветка FPlayerMetricEventBase::EType::PlaybackStart
1208       Вызывает HandlePlayerEventPlaybackStart()
1209       Выходит из ближайшего цикла или switch — break;
1211     Ветка FPlayerMetricEventBase::EType::PlaybackPaused
1213       Вызывает HandlePlayerEventPlaybackPaused()
1214       Выходит из ближайшего цикла или switch — break;
1216     Ветка FPlayerMetricEventBase::EType::PlaybackResumed
1218       Вызывает HandlePlayerEventPlaybackResumed()
1219       Выходит из ближайшего цикла или switch — break;
1221     Ветка FPlayerMetricEventBase::EType::PlaybackEnded
1223       Вызывает HandlePlayerEventPlaybackEnded()
1224       Выходит из ближайшего цикла или switch — break;
1226     Ветка FPlayerMetricEventBase::EType::JumpInPlayPosition
1228       Объявляет — FPlayerMetricEvent_JumpInPlayPosition* Ev = static_cast<FPlayerMetricEvent_JumpInPlayPosition*>(Event.Get());
1229       Вызывает HandlePlayerEventJumpInPlayPosition(Ev->ToNewTime, Ev->FromTime, Ev->TimejumpReason)
1230       Выходит из ближайшего цикла или switch — break;
1232     Ветка FPlayerMetricEventBase::EType::PlaybackStopped
1234       Вызывает HandlePlayerEventPlaybackStopped()
1235       Выходит из ближайшего цикла или switch — break;
1237     Ветка FPlayerMetricEventBase::EType::SeekCompleted
1239       Вызывает HandlePlayerEventSeekCompleted()
1240       Выходит из ближайшего цикла или switch — break;
1242     Ветка FPlayerMetricEventBase::EType::MediaMetadataChanged
1244       Объявляет — FPlayerMetricEvent_MediaMetadataChange* Ev = static_cast<FPlayerMetricEvent_MediaMetadataChange*>(Event.Get());
1245       Вызывает HandlePlayerMediaMetadataChanged(Ev->NewMetadata)
1246       Выходит из ближайшего цикла или switch — break;
1248     Ветка FPlayerMetricEventBase::EType::Error
1250       Объявляет — FPlayerMetricEvent_Error* Ev = static_cast<FPlayerMetricEvent_Error*>(Event.Get());
1251       Вызывает HandlePlayerEventError(Ev->ErrorReason)
1252       Выходит из ближайшего цикла или switch — break;
1254     Ветка FPlayerMetricEventBase::EType::LogMessage
1256       Объявляет — FPlayerMetricEvent_LogMessage* Ev = static_cast<FPlayerMetricEvent_LogMessage*>(Event.Get());
1257       Вызывает HandlePlayerEventLogMessage(Ev->LogLevel, Ev->LogMessage, Ev->PlayerWallclockMilliseconds)
1258       Выходит из ближайшего цикла или switch — break;
1260     Ветка FPlayerMetricEventBase::EType::DroppedVideoFrame
1262       Объявляет — FPlayerMetricEvent_DroppedFrame* Ev = static_cast<FPlayerMetricEvent_DroppedFrame*>(Event.Get());
1263       Вызывает HandlePlayerEventDroppedVideoFrame(Ev->FrameStats)
1264       Выходит из ближайшего цикла или switch — break;
1266     Ветка FPlayerMetricEventBase::EType::DroppedAudioFrame
1268       Объявляет — FPlayerMetricEvent_DroppedFrame* Ev = static_cast<FPlayerMetricEvent_DroppedFrame*>(Event.Get());
1269       Вызывает HandlePlayerEventDroppedAudioFrame(Ev->FrameStats)
1270       Выходит из ближайшего цикла или switch — break;
1272     Ветка default
1274       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-440403"></a>

## FElectraPlayer::HandlePlayerEventOpenSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1280 · function

```
void FElectraPlayer::HandlePlayerEventOpenSource(const FString & URL)
```

AST · строки 1280–1304

```
1282 Записывает в PlayerState.Status значение PlayerState.Status | EMediaStatus::Connecting
1284 Записывает в PlayerState.State значение EMediaState::Preparing
1285 Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::MediaConnecting)
1287 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Opening stream at \"%ls\"", PlayerUniqueID, *SanitizeMessage(URL))
1290 Объявляет — FScopeLock Lock(&StatisticsLock);
1291 Вызывает Statistics.AddMessageToHistory(TEXT("Opening stream"))
1292 Записывает в Statistics.InitialURL значение URL
1293 Записывает в Statistics.TimeAtOpen значение FPlatformTime::Seconds()
1294 Записывает в Statistics.LastState значение "Opening"
1297 Объявляет — static const FString kEventNameElectraOpenSource(TEXT("Electra.OpenSource"));
1298 Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraOpenSource))
1300   Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraOpenSource);
1301   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("URL"), *URL))
1302   Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
```

<a id="sym-440404"></a>

## FElectraPlayer::HandlePlayerEventReceivedMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1306 · function

```
void FElectraPlayer::HandlePlayerEventReceivedMainPlaylist(const FString & EffectiveURL)
```

AST · строки 1306–1325

```
1308 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Received main playlist from \"%ls\"", PlayerUniqueID, *SanitizeMessage(EffectiveURL))
1311 Объявляет — FScopeLock Lock(&StatisticsLock);
1312 Вызывает Statistics.AddMessageToHistory(TEXT("Got main playlist"))
1314 Записывает в Statistics.TimeToLoadMainPlaylist значение FPlatformTime::Seconds() - Statistics.TimeAtOpen
1315 Записывает в Statistics.LastState значение "Preparing"
1318 Объявляет — static const FString kEventNameElectraMainPlaylist(TEXT("Electra.MainPlaylist"));
1319 Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraMainPlaylist))
1321   Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraMainPlaylist);
1322   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("URL"), *EffectiveURL))
1323   Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
```

<a id="sym-440405"></a>

## FElectraPlayer::HandlePlayerEventReceivedPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1327 · function

```
void FElectraPlayer::HandlePlayerEventReceivedPlaylists()
```

AST · строки 1327–1439

```
1329 Объявляет — auto Player = CurrentPlayer;
1330 Если (!Player.IsValid())
1332   Завершает вызов без значения
1335 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Received initial stream playlists", PlayerUniqueID)
1337 Записывает в PlayerState.Status значение PlayerState.Status & ~EMediaStatus::Connecting
1339 Вызывает MediaStateOnPreparingFinished()
1341 Объявляет — Electra::FTimeRange MediaTimeline;
1342 Объявляет — Electra::FTimeValue MediaDuration;
1343 Вызывает Player->AdaptivePlayer->GetTimelineRange(MediaTimeline)
1344 Записывает в MediaDuration значение Player->AdaptivePlayer->GetDuration()
1347 Вызывает StatisticsLock.Lock()
1348 Вызывает Statistics.AddMessageToHistory(TEXT("Got initial playlists"))
1350 Записывает в Statistics.TimeToLoadStreamPlaylists значение FPlatformTime::Seconds() - Statistics.TimeAtOpen
1351 Записывает в Statistics.LastState значение "Idle"
1353 Записывает в Statistics.MediaTimelineAtStart значение MediaTimeline
1354 Записывает в Statistics.MediaTimelineAtEnd значение MediaTimeline
1355 Записывает в Statistics.MediaDuration значение MediaDuration.IsInfinity() ? -1.0 : MediaDuration.GetAsSeconds()
1356 Вызывает Statistics.VideoQualityPercentages.Empty()
1357 Вызывает Statistics.AudioQualityPercentages.Empty()
1358 Вызывает Statistics.VideoSegmentBitratesStreamed.Empty()
1359 Вызывает Statistics.AudioSegmentBitratesStreamed.Empty()
1360 Записывает в Statistics.NumVideoSegmentsStreamed значение 0
1361 Записывает в Statistics.NumAudioSegmentsStreamed значение 0
1362 Вызывает StatisticsLock.Unlock()
1364 Объявляет — TArray<Electra::FTrackMetadata> VideoStreamMetaData;
1365 Вызывает Player->AdaptivePlayer->GetTrackMetadata(VideoStreamMetaData, Electra::EStreamType::Video)
1366 Записывает в NumTracksVideo значение VideoStreamMetaData.Num()
1367 Если (NumTracksVideo)
1369   Цикл — for(int32 i=0; i<VideoStreamMetaData[0].StreamDetails.Num(); ++i)
1371     Вызывает StatisticsLock.Lock()
1372     Вызывает Statistics.VideoSegmentBitratesStreamed.Add(VideoStreamMetaData[0].StreamDetails[i].Bandwidth, 0)
1373     Вызывает Statistics.VideoQualityPercentages.Add(VideoStreamMetaData[0].StreamDetails[i].Bandwidth, 0)
1374     Вызывает StatisticsLock.Unlock()
1375     Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Found %d * %d video stream at bitrate %d", PlayerUniqueID, VideoStreamMetaData[0].StreamDetails[i].CodecInformation.GetResolution().Width, VideoStreamMetaData[0].StreamDetails[i].CodecInformation.GetResolution().Height, VideoStreamMetaData[0].StreamDetails[i].Bandwidth)
1381 Записывает в SelectedVideoTrackIndex значение NumTracksVideo ? 0 : -1
1384 Объявляет — TArray<Electra::FTrackMetadata> AudioStreamMetaData;
1385 Вызывает Player->AdaptivePlayer->GetTrackMetadata(AudioStreamMetaData, Electra::EStreamType::Audio)
1386 Записывает в NumTracksAudio значение AudioStreamMetaData.Num()
1387 Если (NumTracksAudio)
1389   Цикл — for(int32 i=0; i<AudioStreamMetaData[0].StreamDetails.Num(); ++i)
1391     Вызывает StatisticsLock.Lock()
1392     Вызывает Statistics.AudioSegmentBitratesStreamed.Add(AudioStreamMetaData[0].StreamDetails[i].Bandwidth, 0)
1393     Вызывает Statistics.AudioQualityPercentages.Add(AudioStreamMetaData[0].StreamDetails[i].Bandwidth, 0)
1394     Вызывает StatisticsLock.Unlock()
1395     Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Found audio stream at bitrate %d", PlayerUniqueID, AudioStreamMetaData[0].StreamDetails[i].Bandwidth)
1399 Записывает в SelectedAudioTrackIndex значение NumTracksAudio ? 0 : -1
1401 Объявляет — TArray<Electra::FTrackMetadata> SubtitleStreamMetaData;
1402 Вызывает Player->AdaptivePlayer->GetTrackMetadata(SubtitleStreamMetaData, Electra::EStreamType::Subtitle)
1403 Записывает в NumTracksSubtitle значение SubtitleStreamMetaData.Num()
1406 Объявляет — Electra::FStreamSelectionAttributes InitialVideoAttributes;
1407 Записывает в InitialVideoAttributes.Kind значение PlaystartOptions.InitialVideoTrackAttributes.Kind
1408 Записывает в InitialVideoAttributes.Language_RFC4647 значение PlaystartOptions.InitialVideoTrackAttributes.Language_RFC4647
1409 Записывает в InitialVideoAttributes.OverrideIndex значение PlaystartOptions.InitialVideoTrackAttributes.OverrideIndex
1410 Вызывает Player->AdaptivePlayer->SetInitialStreamAttributes(Electra::EStreamType::Video, InitialVideoAttributes)
1413 Объявляет — Electra::FStreamSelectionAttributes InitialAudioAttributes;
1414 Записывает в InitialAudioAttributes.Kind значение PlaystartOptions.InitialAudioTrackAttributes.Kind
1415 Записывает в InitialAudioAttributes.Language_RFC4647 значение PlaystartOptions.InitialAudioTrackAttributes.Language_RFC4647
1416 Записывает в InitialAudioAttributes.OverrideIndex значение PlaystartOptions.InitialAudioTrackAttributes.OverrideIndex
1417 Вызывает Player->AdaptivePlayer->SetInitialStreamAttributes(Electra::EStreamType::Audio, InitialAudioAttributes)
1420 Объявляет — Electra::FStreamSelectionAttributes InitialSubtitleAttributes;
1421 Записывает в InitialSubtitleAttributes.Kind значение PlaystartOptions.InitialSubtitleTrackAttributes.Kind
1422 Записывает в InitialSubtitleAttributes.Language_RFC4647 значение PlaystartOptions.InitialSubtitleTrackAttributes.Language_RFC4647
1423 Записывает в InitialSubtitleAttributes.OverrideIndex значение PlaystartOptions.InitialSubtitleTrackAttributes.OverrideIndex
1424 Вызывает Player->AdaptivePlayer->SetInitialStreamAttributes(Electra::EStreamType::Subtitle, InitialSubtitleAttributes)
1427 Объявляет — static const FString kEventNameElectraPlaylistLoaded(TEXT("Electra.PlaylistsLoaded"));
1428 Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraPlaylistLoaded))
1430   Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraPlaylistLoaded);
1431   Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
1435 Если (PlaystartOptions.bDoNotPreload == false)
1437   Вызывает TriggerFirstSeekIfNecessary()
```

<a id="sym-440406"></a>

## FElectraPlayer::HandlePlayerEventTracksChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1441 · function

```
void FElectraPlayer::HandlePlayerEventTracksChanged()
```

AST · строки 1441–1482

```
1443 Объявляет — auto Player = CurrentPlayer;
1444 Если (Player.IsValid())
1446   Объявляет — TArray<Electra::FTrackMetadata> VideoStreamMetaData;
1447   Вызывает Player->AdaptivePlayer->GetTrackMetadata(VideoStreamMetaData, Electra::EStreamType::Video)
1448   Записывает в NumTracksVideo значение VideoStreamMetaData.Num()
1449   Если (NumTracksVideo)
1451     Цикл — for(int32 i=0; i<VideoStreamMetaData[0].StreamDetails.Num(); ++i)
1453       Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Found %d * %d video stream at bitrate %d", PlayerUniqueID, VideoStreamMetaData[0].StreamDetails[i].CodecInformation.GetResolution().Width, VideoStreamMetaData[0].StreamDetails[i].CodecInformation.GetResolution().Height, VideoStreamMetaData[0].StreamDetails[i].Bandwidth)
1460   Объявляет — TArray<Electra::FTrackMetadata> AudioStreamMetaData;
1461   Вызывает Player->AdaptivePlayer->GetTrackMetadata(AudioStreamMetaData, Electra::EStreamType::Audio)
1462   Записывает в NumTracksAudio значение AudioStreamMetaData.Num()
1463   Если (NumTracksAudio)
1465     Цикл — for(int32 i=0; i<AudioStreamMetaData[0].StreamDetails.Num(); ++i)
1467       Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Found audio stream at bitrate %d", PlayerUniqueID, AudioStreamMetaData[0].StreamDetails[i].Bandwidth)
1472   Объявляет — TArray<Electra::FTrackMetadata> SubtitleStreamMetaData;
1473   Вызывает Player->AdaptivePlayer->GetTrackMetadata(SubtitleStreamMetaData, Electra::EStreamType::Subtitle)
1474   Записывает в NumTracksSubtitle значение SubtitleStreamMetaData.Num()
1476   Записывает в bVideoTrackIndexDirty значение true
1477   Записывает в bAudioTrackIndexDirty значение true
1478   Записывает в bSubtitleTrackIndexDirty значение true
1480   Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::TracksChanged)
```

<a id="sym-440407"></a>

## FElectraPlayer::HandlePlayerEventPlaylistDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1484 · function

```
void FElectraPlayer::HandlePlayerEventPlaylistDownload(const Electra::Metrics::FPlaylistDownloadStats & PlaylistDownloadStats)
```

AST · строки 1484–1531

```
1488 Объявляет — bool bReport = PlaylistDownloadStats.LoadType == Electra::Playlist::ELoadType::Initial || !PlaylistDownloadStats.bWasSuccessful;
1489 Если (bReport)
1491   Объявляет — static const FString kEventNameElectraPlaylistDownload(TEXT("Electra.PlaylistDownload"));
1492   Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraPlaylistDownload))
1495     Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraPlaylistDownload);
1496     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("URL"), *PlaylistDownloadStats.Url.URL))
1497     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("Failure"), *PlaylistDownloadStats.FailureReason))
1498     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("ListType"), Electra::Playlist::GetPlaylistTypeString(PlaylistDownloadStats.ListType)))
1499     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("LoadType"), Electra::Playlist::GetPlaylistLoadTypeString(PlaylistDownloadStats.LoadType)))
1500     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("HTTPStatus"), PlaylistDownloadStats.HTTPStatusCode))
1501     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("Retry"), PlaylistDownloadStats.RetryNumber))
1502     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("bSuccess"), PlaylistDownloadStats.bWasSuccessful))
1503     Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
1507 Если (!PlaylistDownloadStats.bWasSuccessful && !PlaylistDownloadStats.bWasAborted)
1509   Объявляет — FScopeLock Lock(&StatisticsLock);
1510   Если (PlaylistDownloadStats.HTTPStatusCode == 404)
1512     Операция — ++Statistics.NumErr404
1514   Иначе
1514     Если (PlaylistDownloadStats.HTTPStatusCode >= 400 && PlaylistDownloadStats.HTTPStatusCode < 500)
1516       Операция — ++Statistics.NumErr4xx
1518     Иначе
1518       Если (PlaylistDownloadStats.HTTPStatusCode >= 500 && PlaylistDownloadStats.HTTPStatusCode < 600)
1520         Операция — ++Statistics.NumErr5xx
1522       Иначе
1522         Если (PlaylistDownloadStats.bDidTimeout)
1524           Операция — ++Statistics.NumErrTimeouts
1526         Иначе
1528           Операция — ++Statistics.NumErrConnDrops
```

<a id="sym-440408"></a>

## FElectraPlayer::HandlePlayerEventLicenseKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1533 · function

```
void FElectraPlayer::HandlePlayerEventLicenseKey(const Electra::Metrics::FLicenseKeyStats & LicenseKeyStats)
```

AST · строки 1533–1548

```
1536 Если (LicenseKeyStats.bWasSuccessful)
1538   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] License key obtained", PlayerUniqueID)
1539   Объявляет — FScopeLock Lock(&StatisticsLock);
1540   Вызывает Statistics.AddMessageToHistory(TEXT("Obtained license key"))
1542 Иначе
1544   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] License key error \"%ls\"", PlayerUniqueID, *LicenseKeyStats.FailureReason)
1545   Объявляет — FScopeLock Lock(&StatisticsLock);
1546   Вызывает Statistics.AddMessageToHistory(TEXT("License key error"))
```

<a id="sym-440409"></a>

## FElectraPlayer::HandlePlayerEventDataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1550 · function

```
void FElectraPlayer::HandlePlayerEventDataAvailabilityChange(const Electra::Metrics::FDataAvailabilityChange & DataAvailability)
```

AST · строки 1550–1575

```
1553 Если (DataAvailability.StreamType == Electra::EStreamType::Video)
1555   Если (DataAvailability.Availability == Electra::Metrics::FDataAvailabilityChange::EAvailability::DataAvailable)
1557     Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::Internal_VideoSamplesAvailable)
1559   Иначе
1559     Если (DataAvailability.Availability == Electra::Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
1561       Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::Internal_VideoSamplesUnavailable)
1564 Иначе
1564   Если (DataAvailability.StreamType == Electra::EStreamType::Audio)
1566     Если (DataAvailability.Availability == Electra::Metrics::FDataAvailabilityChange::EAvailability::DataAvailable)
1568       Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::Internal_AudioSamplesAvailable)
1570     Иначе
1570       Если (DataAvailability.Availability == Electra::Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
1572         Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::Internal_AudioSamplesUnavailable)
```

<a id="sym-440410"></a>

## FElectraPlayer::HandlePlayerEventBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1577 · function

```
void FElectraPlayer::HandlePlayerEventBufferingStart(Electra::Metrics::EBufferingReason BufferingReason)
```

AST · строки 1577–1640

```
1579 Записывает в PlayerState.Status значение PlayerState.Status | EMediaStatus::Buffering
1583 Если (bIsFirstBuffering)
1585   Записывает в BufferingReason значение Electra::Metrics::EBufferingReason::Initial
1590 Если (BufferingReason == Electra::Metrics::EBufferingReason::Initial)
1595   Записывает в bVideoTrackIndexDirty значение true
1596   Записывает в bAudioTrackIndexDirty значение true
1597   Записывает в bSubtitleTrackIndexDirty значение true
1598   Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::TracksChanged)
1601 Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::MediaBuffering)
1604 Объявляет — FScopeLock Lock(&StatisticsLock);
1605 Записывает в Statistics.TimeAtBufferingBegin значение FPlatformTime::Seconds()
1606 Выбор ветви — switch(BufferingReason)
1608   Ветка Electra::Metrics::EBufferingReason::Initial
1610     Записывает в Statistics.bIsInitiallyDownloading значение true
1611     Записывает в Statistics.LastState значение "Buffering"
1612     Выходит из ближайшего цикла или switch — break;
1614   Ветка Electra::Metrics::EBufferingReason::Seeking
1616     Записывает в Statistics.LastState значение "Seeking"
1617     Выходит из ближайшего цикла или switch — break;
1619   Ветка Electra::Metrics::EBufferingReason::Rebuffering
1621     Операция — ++Statistics.NumTimesRebuffered
1622     Записывает в Statistics.LastState значение "Rebuffering"
1623     Выходит из ближайшего цикла или switch — break;
1627 Объявляет — static const FString kEventNameElectraBufferingStart(TEXT("Electra.BufferingStart"));
1628 Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraBufferingStart))
1630   Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraBufferingStart);
1631   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("Type"), Electra::Metrics::GetBufferingReasonString(BufferingReason)))
1632   Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
1635 Объявляет — FString Msg = FString::Printf(TEXT("%s buffering starts"), Electra::Metrics::GetBufferingReasonString(BufferingReason));
1636 Вызывает Statistics.AddMessageToHistory(Msg)
1638 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] %ls", PlayerUniqueID, *Msg)
1639 Вызывает CSV_EVENT(ElectraPlayer, TEXT("Buffering starts"))
```

<a id="sym-440411"></a>

## FElectraPlayer::HandlePlayerEventBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1642 · function

```
void FElectraPlayer::HandlePlayerEventBufferingEnd(Electra::Metrics::EBufferingReason BufferingReason)
```

AST · строки 1642–1695

```
1650 Если (bIsFirstBuffering)
1652   Записывает в BufferingReason значение Electra::Metrics::EBufferingReason::Initial
1653   Записывает в bIsFirstBuffering значение false
1657 Объявляет — FScopeLock Lock(&StatisticsLock);
1658 Объявляет — double BufferingDuration = FPlatformTime::Seconds() - Statistics.TimeAtBufferingBegin;
1659 Выбор ветви — switch(BufferingReason)
1661   Ветка Electra::Metrics::EBufferingReason::Initial
1663     Записывает в Statistics.InitialBufferingDuration значение BufferingDuration
1664     Выходит из ближайшего цикла или switch — break;
1666   Ветка Electra::Metrics::EBufferingReason::Seeking
1669     Выходит из ближайшего цикла или switch — break;
1671   Ветка Electra::Metrics::EBufferingReason::Rebuffering
1673     Если (BufferingDuration > Statistics.LongestRebufferingDuration)
1675       Записывает в Statistics.LongestRebufferingDuration значение BufferingDuration
1677     Обновляет Statistics.TotalRebufferingDuration операцией += с BufferingDuration
1678     Выходит из ближайшего цикла или switch — break;
1683 Объявляет — static const FString kEventNameElectraBufferingEnd(TEXT("Electra.BufferingEnd"));
1684 Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraBufferingEnd))
1686   Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraBufferingEnd);
1687   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("Type"), Electra::Metrics::GetBufferingReasonString(BufferingReason)))
1688   Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
1690 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] %ls buffering ended after %.3fs", PlayerUniqueID, Electra::Metrics::GetBufferingReasonString(BufferingReason), BufferingDuration)
1691 Вызывает Statistics.AddMessageToHistory(TEXT("Buffering ended"))
1692 Записывает в Statistics.LastState значение "Ready"
1694 Вызывает CSV_EVENT(ElectraPlayer, TEXT("Buffering ends"))
```

<a id="sym-440412"></a>

## FElectraPlayer::HandlePlayerEventBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1697 · function

```
void FElectraPlayer::HandlePlayerEventBandwidth(int64 EffectiveBps,int64 ThroughputBps,double LatencyInSeconds)
```

Передаёт управление UE_LOGF с аргументами LogElectraPlayer, VeryVerbose, "[%u] Observed bandwidth of %lld Kbps; throughput = %lld Kbps; latency = %.3fs", PlayerUniqueID, EffectiveBps/1000, ThroughputBps/1000, LatencyInSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 1697–1701

```
1700 Вызывает UE_LOGF(LogElectraPlayer, VeryVerbose, "[%u] Observed bandwidth of %lld Kbps; throughput = %lld Kbps; latency = %.3fs", PlayerUniqueID, EffectiveBps/1000, ThroughputBps/1000, LatencyInSeconds)
```

<a id="sym-440413"></a>

## FElectraPlayer::HandlePlayerEventBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1703 · function

```
void FElectraPlayer::HandlePlayerEventBufferUtilization(const Electra::Metrics::FBufferStats & BufferStats)
```

AST · строки 1703–1706

```
1704 Пустое тело функции.
```

<a id="sym-440414"></a>

## FElectraPlayer::HandlePlayerEventSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1708 · function

```
void FElectraPlayer::HandlePlayerEventSegmentDownload(const Electra::Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 1708–1853

```
1711 Если (SegmentDownloadStats.bIsCachedResponse)
1713   Завершает вызов без значения
1716 Объявляет — FScopeLock Lock(&StatisticsLock);
1717 Если (SegmentDownloadStats.StreamType == Electra::EStreamType::Video)
1719   Обновляет Statistics.NumVideoDatabytesStreamed операцией += с SegmentDownloadStats.NumBytesDownloaded
1720   Если (!Statistics.VideoSegmentBitratesStreamed.Contains(SegmentDownloadStats.Bitrate))
1722     Вызывает Statistics.VideoSegmentBitratesStreamed.Add(SegmentDownloadStats.Bitrate, 0)
1724   Операция — ++Statistics.VideoSegmentBitratesStreamed[SegmentDownloadStats.Bitrate]
1726   Операция — ++Statistics.NumVideoSegmentsStreamed
1727   Если (!Statistics.VideoQualityPercentages.Contains(SegmentDownloadStats.Bitrate))
1729     Вызывает Statistics.VideoQualityPercentages.Add(SegmentDownloadStats.Bitrate, 0)
1731   Перебор — for(auto& It : Statistics.VideoQualityPercentages)
1733     Объявляет — const uint32 NumAt = Statistics.VideoSegmentBitratesStreamed[It.Key];
1734     Объявляет — const int32 AsPercentage = FMath::RoundToInt(100.0 * (double)NumAt / (double)Statistics.NumVideoSegmentsStreamed);
1735     Записывает в It.Value значение AsPercentage
1738   Если (Statistics.bIsInitiallyDownloading)
1740     Вызывает Statistics.InitialBufferingBandwidth.AddSample(8*SegmentDownloadStats.NumBytesDownloaded / (SegmentDownloadStats.TimeToDownload > 0.0 ? SegmentDownloadStats.TimeToDownload : 1.0), SegmentDownloadStats.TimeToFirstByte)
1741     Если (Statistics.InitialBufferingDuration > 0.0)
1743       Записывает в Statistics.bIsInitiallyDownloading значение false
1747 Иначе
1747   Если (SegmentDownloadStats.StreamType == Electra::EStreamType::Audio)
1749     Обновляет Statistics.NumAudioDatabytesStreamed операцией += с SegmentDownloadStats.NumBytesDownloaded
1750     Если (!Statistics.AudioSegmentBitratesStreamed.Contains(SegmentDownloadStats.Bitrate))
1752       Вызывает Statistics.AudioSegmentBitratesStreamed.Add(SegmentDownloadStats.Bitrate, 0)
1754     Операция — ++Statistics.AudioSegmentBitratesStreamed[SegmentDownloadStats.Bitrate]
1756     Операция — ++Statistics.NumAudioSegmentsStreamed
1757     Если (!Statistics.AudioQualityPercentages.Contains(SegmentDownloadStats.Bitrate))
1759       Вызывает Statistics.AudioQualityPercentages.Add(SegmentDownloadStats.Bitrate, 0)
1761     Перебор — for(auto& It : Statistics.AudioQualityPercentages)
1763       Объявляет — const uint32 NumAt = Statistics.AudioSegmentBitratesStreamed[It.Key];
1764       Объявляет — const int32 AsPercentage = FMath::RoundToInt(100.0 * (double)NumAt / (double)Statistics.NumAudioSegmentsStreamed);
1765       Записывает в It.Value значение AsPercentage
1768     Если (Statistics.bIsInitiallyDownloading && NumTracksVideo == 0)
1770       Вызывает Statistics.InitialBufferingBandwidth.AddSample(8*SegmentDownloadStats.NumBytesDownloaded / (SegmentDownloadStats.TimeToDownload > 0.0 ? SegmentDownloadStats.TimeToDownload : 1.0), SegmentDownloadStats.TimeToFirstByte)
1771       Если (Statistics.InitialBufferingDuration > 0.0)
1773         Записывает в Statistics.bIsInitiallyDownloading значение false
1777 Если (SegmentDownloadStats.bWasSuccessful)
1779   Вызывает UE_LOGF(LogElectraPlayer, VeryVerbose, "[%u] Downloaded %ls segment at bitrate %d: Playback time = %.3fs, duration = %.3fs, download time = %.3fs, URL=%ls \"%ls\"", PlayerUniqueID, Electra::GetStreamTypeName(SegmentDownloadStats.StreamType), SegmentDownloadStats.Bitrate, SegmentDownloadStats.PresentationTime, SegmentDownloadStats.Duration, SegmentDownloadStats.TimeToDownload, *SegmentDownloadStats.Range, *SanitizeMessage(SegmentDownloadStats.URL.URL))
1781 Иначе
1781   Если (SegmentDownloadStats.bWasAborted)
1783     Операция — ++Statistics.NumSegmentDownloadsAborted
1785 Если (!SegmentDownloadStats.bWasSuccessful || SegmentDownloadStats.RetryNumber)
1787   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] %ls segment download issue (%ls): retry:%d, success:%d, aborted:%d, filler:%d", PlayerUniqueID, Electra::Metrics::GetSegmentTypeString(SegmentDownloadStats.SegmentType), *SegmentDownloadStats.FailureReason, SegmentDownloadStats.RetryNumber, SegmentDownloadStats.bWasSuccessful, SegmentDownloadStats.bWasAborted, SegmentDownloadStats.bInsertedFillerData)
1789   Если (SegmentDownloadStats.FailureReason.Len())
1791     Объявляет — FString Msg;
1792     Если (!SegmentDownloadStats.bWasAborted)
1794       Записывает в Msg значение FString::Printf(TEXT("%s segment download issue on representation %s, bitrate %d, retry %d: %s"), Electra::Metrics::GetSegmentTypeString(SegmentDownloadStats.SegmentType), *SegmentDownloadStats.RepresentationID, SegmentDownloadStats.Bitrate, SegmentDownloadStats.RetryNumber, *SegmentDownloadStats.FailureReason)
1797     Иначе
1799       Записывает в Msg значение FString::Printf(TEXT("%s segment download issue on representation %s, bitrate %d, aborted: %s"), Electra::Metrics::GetSegmentTypeString(SegmentDownloadStats.SegmentType), *SegmentDownloadStats.RepresentationID, SegmentDownloadStats.Bitrate, *SegmentDownloadStats.FailureReason)
1802     Вызывает Statistics.AddMessageToHistory(Msg)
1805   Объявляет — static const FString kEventNameElectraSegmentIssue(TEXT("Electra.SegmentIssue"));
1806   Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraSegmentIssue))
1809     Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraSegmentIssue);
1810     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("URL"), *SegmentDownloadStats.URL.URL))
1811     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("Failure"), *SegmentDownloadStats.FailureReason))
1812     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("SegmentType"), Electra::Metrics::GetSegmentTypeString(SegmentDownloadStats.SegmentType)))
1813     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("HTTPStatus"), SegmentDownloadStats.HTTPStatusCode))
1814     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("Retry"), SegmentDownloadStats.RetryNumber))
1815     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("bSuccess"), SegmentDownloadStats.bWasSuccessful))
1816     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("TimeToFirstByte"), SegmentDownloadStats.TimeToFirstByte))
1817     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("ByteSize"), SegmentDownloadStats.ByteSize))
1818     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumBytesDownloaded"), SegmentDownloadStats.NumBytesDownloaded))
1819     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("bWasAborted"), SegmentDownloadStats.bWasAborted))
1820     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("bDidTimeout"), SegmentDownloadStats.bDidTimeout))
1821     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("bParseFailure"), SegmentDownloadStats.bParseFailure))
1822     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("bInsertedFillerData"), SegmentDownloadStats.bInsertedFillerData))
1823     Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
1826 Если (!SegmentDownloadStats.bWasSuccessful && !SegmentDownloadStats.bWasAborted)
1828   Если (SegmentDownloadStats.HTTPStatusCode == 404)
1830     Операция — ++Statistics.NumErr404
1832   Иначе
1832     Если (SegmentDownloadStats.HTTPStatusCode >= 400 && SegmentDownloadStats.HTTPStatusCode < 500)
1834       Операция — ++Statistics.NumErr4xx
1836     Иначе
1836       Если (SegmentDownloadStats.HTTPStatusCode >= 500 && SegmentDownloadStats.HTTPStatusCode < 600)
1838         Операция — ++Statistics.NumErr5xx
1840       Иначе
1840         Если (SegmentDownloadStats.bDidTimeout)
1842           Операция — ++Statistics.NumErrTimeouts
1844         Иначе
1844           Если (SegmentDownloadStats.bParseFailure)
1846             Операция — ++Statistics.NumErrOther
1848           Иначе
1850             Операция — ++Statistics.NumErrConnDrops
```

<a id="sym-440415"></a>

## FElectraPlayer::HandlePlayerEventVideoQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1855 · function

```
void FElectraPlayer::HandlePlayerEventVideoQualityChange(int32 NewBitrate,int32 PreviousBitrate,bool bIsDrasticDownswitch)
```

AST · строки 1855–1928

```
1857 Объявляет — auto Player = CurrentPlayer;
1858 Если (!Player.IsValid())
1860   Завершает вызов без значения
1863 Объявляет — FScopeLock Lock(&StatisticsLock);
1864 Если (PreviousBitrate == 0)
1866   Записывает в Statistics.InitialVideoStreamBitrate значение NewBitrate
1868 Иначе
1870   Если (bIsDrasticDownswitch)
1872     Операция — ++Statistics.NumVideoQualityDrasticDownswitches
1874   Если (NewBitrate > PreviousBitrate)
1876     Операция — ++Statistics.NumVideoQualityUpswitches
1878   Иначе
1880     Операция — ++Statistics.NumVideoQualityDownswitches
1883 Если (bIsDrasticDownswitch)
1885   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Player switched video quality drastically down to %d bps from %d bps. %d upswitches, %d downswitches (%d drastic ones)", PlayerUniqueID, NewBitrate, PreviousBitrate, Statistics.NumVideoQualityUpswitches, Statistics.NumVideoQualityDownswitches, Statistics.NumVideoQualityDrasticDownswitches)
1887 Иначе
1889   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Player switched video quality to %d bps from %d bps. %d upswitches, %d downswitches (%d drastic ones)", PlayerUniqueID, NewBitrate, PreviousBitrate, Statistics.NumVideoQualityUpswitches, Statistics.NumVideoQualityDownswitches, Statistics.NumVideoQualityDrasticDownswitches)
1892 Объявляет — int32 prvWidth = Statistics.CurrentlyActiveResolutionWidth;
1893 Объявляет — int32 prvHeight = Statistics.CurrentlyActiveResolutionHeight;
1895 Объявляет — TArray<Electra::FTrackMetadata> VideoStreamMetaData;
1896 Вызывает Player->AdaptivePlayer->GetTrackMetadata(VideoStreamMetaData, Electra::EStreamType::Video)
1897 Если (VideoStreamMetaData.Num())
1899   Цикл — for(int32 i=0; i<VideoStreamMetaData[0].StreamDetails.Num(); ++i)
1901     Если (VideoStreamMetaData[0].StreamDetails[i].Bandwidth == NewBitrate)
1903       Записывает в SelectedQuality значение i
1904       Записывает в Statistics.CurrentlyActivePlaylistURL значение VideoStreamMetaData[0].ID
1905       Записывает в Statistics.CurrentlyActiveResolutionWidth значение VideoStreamMetaData[0].StreamDetails[i].CodecInformation.GetResolution().Width
1906       Записывает в Statistics.CurrentlyActiveResolutionHeight значение VideoStreamMetaData[0].StreamDetails[i].CodecInformation.GetResolution().Height
1907       Выходит из ближайшего цикла или switch — break;
1913 Объявляет — static const FString kEventNameElectraVideoQualityChange(TEXT("Electra.VideoQualityChange"));
1914 Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraVideoQualityChange))
1916   Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraVideoQualityChange);
1917   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("OldBitrate"), PreviousBitrate))
1918   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("NewBitrate"), NewBitrate))
1919   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("bIsDrasticDownswitch"), bIsDrasticDownswitch))
1920   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("OldResolution"), *FString::Printf(TEXT("%d*%d"), prvWidth, prvHeight)))
1921   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("NewResolution"), *FString::Printf(TEXT("%d*%d"), Statistics.CurrentlyActiveResolutionWidth, Statistics.CurrentlyActiveResolutionHeight)))
1922   Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
1925 Вызывает Statistics.AddMessageToHistory(FString::Printf(TEXT("Video bitrate change from %d to %d"), PreviousBitrate, NewBitrate))
1927 Вызывает CSV_EVENT(ElectraPlayer, TEXT("VideoQualityChange %d -> %d"), PreviousBitrate, NewBitrate)
```

<a id="sym-440416"></a>

## FElectraPlayer::HandlePlayerEventAudioQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1930 · function

```
void FElectraPlayer::HandlePlayerEventAudioQualityChange(int32 NewBitrate,int32 PreviousBitrate,bool bIsDrasticDownswitch)
```

AST · строки 1930–1976

```
1933 Объявляет — FScopeLock Lock(&StatisticsLock);
1934 Если (PreviousBitrate == 0)
1936   Записывает в Statistics.InitialAudioStreamBitrate значение NewBitrate
1938 Иначе
1940   Если (bIsDrasticDownswitch)
1942     Операция — ++Statistics.NumAudioQualityDrasticDownswitches
1944   Если (NewBitrate > PreviousBitrate)
1946     Операция — ++Statistics.NumAudioQualityUpswitches
1948   Иначе
1950     Операция — ++Statistics.NumAudioQualityDownswitches
1953 Если (bIsDrasticDownswitch)
1955   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Player switched audio quality drastically down to %d bps from %d bps. %d upswitches, %d downswitches (%d drastic ones)", PlayerUniqueID, NewBitrate, PreviousBitrate, Statistics.NumAudioQualityUpswitches, Statistics.NumAudioQualityDownswitches, Statistics.NumAudioQualityDrasticDownswitches)
1957 Иначе
1959   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Player switched audio quality to %d bps from %d bps. %d upswitches, %d downswitches (%d drastic ones)", PlayerUniqueID, NewBitrate, PreviousBitrate, Statistics.NumAudioQualityUpswitches, Statistics.NumAudioQualityDownswitches, Statistics.NumAudioQualityDrasticDownswitches)
1963 Объявляет — static const FString kEventNameElectraAudioQualityChange(TEXT("Electra.AudioQualityChange"));
1964 Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraAudioQualityChange))
1966   Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraAudioQualityChange);
1967   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("OldBitrate"), PreviousBitrate))
1968   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("NewBitrate"), NewBitrate))
1969   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("bIsDrasticDownswitch"), bIsDrasticDownswitch))
1970   Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
1973 Вызывает Statistics.AddMessageToHistory(FString::Printf(TEXT("Audio bitrate change from %d to %d"), PreviousBitrate, NewBitrate))
1975 Вызывает CSV_EVENT(ElectraPlayer, TEXT("AudioQualityChange %d -> %d"), PreviousBitrate, NewBitrate)
```

<a id="sym-440417"></a>

## FElectraPlayer::HandlePlayerEventCodecFormatChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1978 · function

```
void FElectraPlayer::HandlePlayerEventCodecFormatChange(const Electra::FStreamCodecInformation & NewDecodingFormat)
```

AST · строки 1978–1988

```
1980 Если (NewDecodingFormat.IsVideoCodec())
1982   Объявляет — FScopeLock lock(&VideoFormatLock);
1983   Записывает в CurrentlyActiveVideoStreamFormat.Bitrate значение NewDecodingFormat.GetBitrate()
1984   Записывает в CurrentlyActiveVideoStreamFormat.Resolution.X значение NewDecodingFormat.GetResolution().Width
1985   Записывает в CurrentlyActiveVideoStreamFormat.Resolution.Y значение NewDecodingFormat.GetResolution().Height
1986   Записывает в CurrentlyActiveVideoStreamFormat.FrameRate значение NewDecodingFormat.GetFrameRate().IsValid() ? NewDecodingFormat.GetFrameRate().GetAsDouble() : 0.0
```

<a id="sym-440418"></a>

## FElectraPlayer::HandlePlayerEventPrerollStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 1990 · function

```
void FElectraPlayer::HandlePlayerEventPrerollStart()
```

AST · строки 1990–2004

```
1993 Объявляет — FScopeLock Lock(&StatisticsLock);
1994 Записывает в Statistics.TimeAtPrerollBegin значение FPlatformTime::Seconds()
1995 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Player starts prerolling to warm decoders and renderers", PlayerUniqueID)
1998 Объявляет — static const FString kEventNameElectraPrerollStart(TEXT("Electra.PrerollStart"));
1999 Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraPrerollStart))
2001   Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraPrerollStart);
2002   Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
```

<a id="sym-440419"></a>

## FElectraPlayer::HandlePlayerEventPrerollEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2006 · function

```
void FElectraPlayer::HandlePlayerEventPrerollEnd()
```

AST · строки 2006–2030

```
2010 Записывает в PlayerState.Status значение PlayerState.Status & ~EMediaStatus::Buffering
2013 Объявляет — FScopeLock Lock(&StatisticsLock);
2014 Если (Statistics.TimeForInitialPreroll < 0.0)
2016   Записывает в Statistics.TimeForInitialPreroll значение FPlatformTime::Seconds() - Statistics.TimeAtPrerollBegin
2018 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Player prerolling complete", PlayerUniqueID)
2019 Записывает в Statistics.LastState значение "Ready"
2021 Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::MediaBufferingComplete)
2024 Объявляет — static const FString kEventNameElectraPrerollEnd(TEXT("Electra.PrerollEnd"));
2025 Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraPrerollEnd))
2027   Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraPrerollEnd);
2028   Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
```

<a id="sym-440420"></a>

## FElectraPlayer::HandlePlayerEventPlaybackStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2032 · function

```
void FElectraPlayer::HandlePlayerEventPlaybackStart()
```

AST · строки 2032–2059

```
2034 Записывает в PlayerState.Status значение PlayerState.Status & ~EMediaStatus::Buffering
2035 Вызывает MediaStateOnPlay()
2036 Объявляет — auto Player = CurrentPlayer;
2037 Если (Player.IsValid())
2040   Объявляет — FScopeLock Lock(&StatisticsLock);
2041   Объявляет — double PlayPos = Player->AdaptivePlayer->GetPlayPosition().GetAsSeconds();
2042   Если (Statistics.PlayPosAtStart < 0.0)
2044     Записывает в Statistics.PlayPosAtStart значение PlayPos
2046   Записывает в Statistics.LastState значение "Playing"
2047   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Playback started at play position %.3f", PlayerUniqueID, PlayPos)
2048   Вызывает Statistics.AddMessageToHistory(TEXT("Playback started"))
2051   Объявляет — static const FString kEventNameElectraStart(TEXT("Electra.Start"));
2052   Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraStart))
2054     Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraStart);
2055     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("PlayPos"), PlayPos))
2056     Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
```

<a id="sym-440421"></a>

## FElectraPlayer::HandlePlayerEventPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2061 · function

```
void FElectraPlayer::HandlePlayerEventPlaybackPaused()
```

AST · строки 2061–2082

```
2063 Вызывает MediaStateOnPause()
2064 Объявляет — auto Player = CurrentPlayer;
2065 Если (Player.IsValid())
2067   Объявляет — FScopeLock Lock(&StatisticsLock);
2068   Записывает в Statistics.LastState значение "Paused"
2069   Объявляет — double PlayPos = Player->AdaptivePlayer->GetPlayPosition().GetAsSeconds();
2070   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Playback paused at play position %.3f", PlayerUniqueID, PlayPos)
2071   Вызывает Statistics.AddMessageToHistory(TEXT("Playback paused"))
2074   Объявляет — static const FString kEventNameElectraPause(TEXT("Electra.Pause"));
2075   Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraPause))
2077     Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraPause);
2078     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("PlayPos"), PlayPos))
2079     Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
```

<a id="sym-440422"></a>

## FElectraPlayer::HandlePlayerEventPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2084 · function

```
void FElectraPlayer::HandlePlayerEventPlaybackResumed()
```

AST · строки 2084–2105

```
2086 Вызывает MediaStateOnPlay()
2087 Объявляет — auto Player = CurrentPlayer;
2088 Если (Player.IsValid())
2090   Объявляет — FScopeLock Lock(&StatisticsLock);
2091   Записывает в Statistics.LastState значение "Playing"
2092   Объявляет — double PlayPos = Player->AdaptivePlayer->GetPlayPosition().GetAsSeconds();
2093   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Playback resumed at play position %.3f", PlayerUniqueID, PlayPos)
2094   Вызывает Statistics.AddMessageToHistory(TEXT("Playback resumed"))
2097   Объявляет — static const FString kEventNameElectraResume(TEXT("Electra.Resume"));
2098   Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraResume))
2100     Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraResume);
2101     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("PlayPos"), PlayPos))
2102     Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
```

<a id="sym-440423"></a>

## FElectraPlayer::HandlePlayerEventPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2107 · function

```
void FElectraPlayer::HandlePlayerEventPlaybackEnded()
```

AST · строки 2107–2133

```
2109 Вызывает UpdatePlayEndStatistics()
2110 Объявляет — auto Player = CurrentPlayer;
2111 Если (Player.IsValid())
2113   Объявляет — double PlayPos = Player->AdaptivePlayer->GetPlayPosition().GetAsSeconds();
2116   Объявляет — FScopeLock Lock(&StatisticsLock);
2117   Записывает в Statistics.LastState значение "Ended"
2118   Записывает в Statistics.bDidPlaybackEnd значение true
2119   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Playback reached end at play position %.3f", PlayerUniqueID, PlayPos)
2120   Вызывает Statistics.AddMessageToHistory(TEXT("Playback ended"))
2123   Объявляет — static const FString kEventNameElectraEnd(TEXT("Electra.End"));
2124   Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraEnd))
2126     Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraEnd);
2127     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("PlayPos"), PlayPos))
2128     Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
2131   Вызывает MediaStateOnEndReached()
```

<a id="sym-440424"></a>

## FElectraPlayer::HandlePlayerEventJumpInPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2135 · function

```
void FElectraPlayer::HandlePlayerEventJumpInPlayPosition(const Electra::FTimeValue & ToNewTime,const Electra::FTimeValue & FromTime,Electra::Metrics::ETimeJumpReason TimejumpReason)
```

AST · строки 2135–2179

```
2137 Объявляет — Electra::FTimeRange MediaTimeline;
2138 Объявляет — auto Player = CurrentPlayer;
2139 Если (Player.IsValid())
2141   Вызывает Player->AdaptivePlayer->GetTimelineRange(MediaTimeline)
2144   Объявляет — FScopeLock Lock(&StatisticsLock);
2145   Если (TimejumpReason == Electra::Metrics::ETimeJumpReason::UserSeek)
2147     Если (ToNewTime > FromTime)
2149       Операция — ++Statistics.NumTimesForwarded
2151     Иначе
2151       Если (ToNewTime < FromTime)
2153         Операция — ++Statistics.NumTimesRewound
2155     Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Jump in play position from %.3f to %.3f", PlayerUniqueID, FromTime.GetAsSeconds(), ToNewTime.GetAsSeconds())
2157   Иначе
2157     Если (TimejumpReason == Electra::Metrics::ETimeJumpReason::Looping)
2159       Операция — ++Statistics.NumTimesLooped
2160       Объявляет — Electra::IAdaptiveStreamingPlayer::FLoopState loopState;
2161       Вызывает Player->AdaptivePlayer->GetLoopState(loopState)
2162       Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Looping (%lld) from %.3f to %.3f", PlayerUniqueID, loopState.Count, FromTime.GetAsSeconds(), ToNewTime.GetAsSeconds())
2163       Вызывает Statistics.AddMessageToHistory(TEXT("Looped"))
2167   Объявляет — static const FString kEventNameElectraPositionJump(TEXT("Electra.PositionJump"));
2168   Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraPositionJump))
2170     Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraPositionJump);
2171     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("From"), FromTime.GetAsSeconds()))
2172     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("To"), ToNewTime.GetAsSeconds()))
2173     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("Cause"), Electra::Metrics::GetTimejumpReasonString(TimejumpReason)))
2174     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("MediaTimeline.Start"), MediaTimeline.Start.GetAsSeconds(-1.0)))
2175     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("MediaTimeline.End"), MediaTimeline.End.GetAsSeconds(-1.0)))
2176     Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
```

<a id="sym-440425"></a>

## FElectraPlayer::HandlePlayerEventPlaybackStopped

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2181 · function

```
void FElectraPlayer::HandlePlayerEventPlaybackStopped()
```

AST · строки 2181–2205

```
2183 Вызывает UpdatePlayEndStatistics()
2184 Объявляет — auto Player = CurrentPlayer;
2185 Если (Player.IsValid())
2187   Объявляет — double PlayPos = Player->AdaptivePlayer->GetPlayPosition().GetAsSeconds();
2190   Объявляет — FScopeLock Lock(&StatisticsLock);
2191   Записывает в Statistics.bDidPlaybackEnd значение true
2193   Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] Playback stopped. Last play position %.3f", PlayerUniqueID, PlayPos)
2194   Вызывает Statistics.AddMessageToHistory(TEXT("Stopped"))
2197   Объявляет — static const FString kEventNameElectraStop(TEXT("Electra.Stop"));
2198   Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraStop))
2200     Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraStop);
2201     Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("PlayPos"), PlayPos))
2202     Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
```

<a id="sym-440426"></a>

## FElectraPlayer::HandlePlayerEventSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2207 · function

```
void FElectraPlayer::HandlePlayerEventSeekCompleted()
```

AST · строки 2207–2211

```
2209 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Seek completed", PlayerUniqueID)
2210 Вызывает MediaStateOnSeekFinished()
```

<a id="sym-440427"></a>

## FElectraPlayer::HandlePlayerMediaMetadataChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2213 · function

```
void FElectraPlayer::HandlePlayerMediaMetadataChanged(const TSharedPtrTS<Electra::FMetadataParser> & InMetadata)
```

AST · строки 2213–2224

```
2215 Если (InMetadata.IsValid())
2217   Объявляет — TSharedPtr<TMap<FString, TArray<TUniquePtr<IMediaMetadataItem>>>, ESPMode::ThreadSafe> PlayerMeta = InMetadata->GetMediaStreamMetadata();
2218   Если (PlayerMeta.IsValid())
2220     Записывает в CurrentStreamMetadata значение MoveTemp(PlayerMeta)
2221     Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::MetadataChanged)
```

<a id="sym-440428"></a>

## FElectraPlayer::HandlePlayerEventError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2226 · function

```
void FElectraPlayer::HandlePlayerEventError(const FString & ErrorReason)
```

AST · строки 2226–2257

```
2228 Записывает в bHasPendingError значение true
2231 Объявляет — FScopeLock Lock(&StatisticsLock);
2233 Если (Statistics.LastError.Len() == 0)
2235   Записывает в Statistics.LastError значение ErrorReason
2238 Вызывает UE_LOGF(LogElectraPlayer, Error, "[%u] ReportError: \"%ls\"", PlayerUniqueID, *SanitizeMessage(ErrorReason))
2239 Вызывает Statistics.AddMessageToHistory(FString::Printf(TEXT("Error: %s"), *SanitizeMessage(ErrorReason)))
2240 Объявляет — FString MessageHistory;
2241 Перебор — for(auto &msg : Statistics.MessageHistoryBuffer)
2243   Вызывает MessageHistory.Append(FString::Printf(TEXT("%8.3f: %s"), msg.TimeSinceStart, *msg.Message))
2244   Вызывает MessageHistory.Append(TEXT("<br>"))
2248 Объявляет — static const FString kEventNameElectraError(TEXT("Electra.Error"));
2249 Если (Electra::IsAnalyticsEventEnabled(kEventNameElectraError))
2251   Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent = CreateAnalyticsEvent(kEventNameElectraError);
2252   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("Reason"), *ErrorReason))
2253   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("LastState"), *Statistics.LastState))
2254   Вызывает AnalyticEvent->ParamArray.Add(FAnalyticsEventAttribute(TEXT("MessageHistory"), MessageHistory))
2255   Вызывает EnqueueAnalyticsEvent(AnalyticEvent)
```

<a id="sym-440429"></a>

## FElectraPlayer::HandlePlayerEventLogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2259 · function

```
void FElectraPlayer::HandlePlayerEventLogMessage(Electra::IInfoLog::ELevel InLogLevel,const FString & InLogMessage,int64 InPlayerWallclockMilliseconds)
```

AST · строки 2259–2289

```
2261 Объявляет — FString m(SanitizeMessage(InLogMessage));
2262 Выбор ветви — switch(InLogLevel)
2264   Ветка Electra::IInfoLog::ELevel::Error
2266     Вызывает UE_LOGF(LogElectraPlayer, Error, "[%u] %ls", PlayerUniqueID, *m)
2267     Объявляет — FScopeLock Lock(&StatisticsLock);
2268     Вызывает Statistics.AddMessageToHistory(m)
2269     Выходит из ближайшего цикла или switch — break;
2271   Ветка Electra::IInfoLog::ELevel::Warning
2273     Вызывает UE_LOGF(LogElectraPlayer, Warning, "[%u] %ls", PlayerUniqueID, *m)
2274     Объявляет — FScopeLock Lock(&StatisticsLock);
2275     Вызывает Statistics.AddMessageToHistory(m)
2276     Выходит из ближайшего цикла или switch — break;
2278   Ветка Electra::IInfoLog::ELevel::Info
2280     Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] %ls", PlayerUniqueID, *m)
2281     Выходит из ближайшего цикла или switch — break;
2283   Ветка Electra::IInfoLog::ELevel::Verbose
2285     Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] %ls", PlayerUniqueID, *m)
2286     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-440430"></a>

## FElectraPlayer::HandlePlayerEventDroppedVideoFrame

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2291 · function

```
void FElectraPlayer::HandlePlayerEventDroppedVideoFrame(const Metrics::FFrameStats & InFrameStats)
```

AST · строки 2291–2301

```
2293 Записывает в Statistics.NumTotalAddedVideoFrames значение InFrameStats.NumTotal
2294 Записывает в Statistics.NumTotalDroppedVideoFrames значение InFrameStats.NumDropped
2295 Записывает в Statistics.AvgVideoDropsPerInterval значение InFrameStats.AvgDropsPerInterval
2296 Записывает в Statistics.MinVideoDropsPerInterval значение InFrameStats.MinDropsPerInterval
2297 Записывает в Statistics.MaxVideoDropsPerInterval значение InFrameStats.MaxDropsPerInterval
2298 Записывает в Statistics.VideoDropIntervalMs значение InFrameStats.DropIntervalMs
2299 Записывает в Statistics.VideoNumIntervals значение InFrameStats.NumIntervals
2300 Записывает в Statistics.VideoNumIntervalsWithDrops значение InFrameStats.NumIntervalsWithDrops
```

<a id="sym-440431"></a>

## FElectraPlayer::HandlePlayerEventDroppedAudioFrame

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2303 · function

```
void FElectraPlayer::HandlePlayerEventDroppedAudioFrame(const Metrics::FFrameStats & InFrameStats)
```

AST · строки 2303–2305

```
2304 Пустое тело функции.
```

<a id="sym-440432"></a>

## FElectraPlayer::FStatistics::AddMessageToHistory

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2307 · function

```
void FElectraPlayer::FStatistics::AddMessageToHistory(FString InMessage)
```

Границы Ctags · строки 2307–2318

```
2309 Если (MessageHistoryBuffer.Num() >= 20)
2311   Вызывает MessageHistoryBuffer.RemoveAt(0)
2313 Объявляет — double Now = FPlatformTime::Seconds();
2314 Объявляет — FStatistics::FHistoryEntry he;
2315 Записывает в he.Message значение MoveTemp(InMessage)
2316 Записывает в he.TimeSinceStart значение TimeAtOpen < 0.0 ? 0.0 : Now - TimeAtOpen
2317 Вызывает MessageHistoryBuffer.Emplace(MoveTemp(he))
```

<a id="sym-440433"></a>

## FElectraPlayer::UpdatePlayEndStatistics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2320 · function

```
void FElectraPlayer::UpdatePlayEndStatistics()
```

AST · строки 2320–2343

```
2322 Объявляет — TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> Player = CurrentPlayer;
2323 Если (!Player.IsValid() || !Player->AdaptivePlayer.IsValid())
2325   Завершает вызов без значения
2328 Объявляет — double PlayPos = Player->AdaptivePlayer->GetPlayPosition().GetAsSeconds();
2329 Объявляет — Electra::FTimeRange MediaTimeline;
2330 Объявляет — Electra::FTimeValue MediaDuration;
2331 Вызывает Player->AdaptivePlayer->GetTimelineRange(MediaTimeline)
2332 Записывает в MediaDuration значение Player->AdaptivePlayer->GetDuration()
2334 Объявляет — FScopeLock Lock(&StatisticsLock);
2335 Если (Statistics.PlayPosAtStart >= 0.0 && Statistics.PlayPosAtEnd < 0.0)
2337   Записывает в Statistics.PlayPosAtEnd значение PlayPos
2340 Записывает в Statistics.MediaTimelineAtEnd значение MediaTimeline
2342 Записывает в Statistics.MediaDuration значение MediaDuration.IsInfinity() ? -1.0 : MediaDuration.GetAsSeconds()
```

<a id="sym-440434"></a>

## FElectraPlayer::LogStatistics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2345 · function

```
void FElectraPlayer::LogStatistics()
```

AST · строки 2345–2477

```
2347 Объявляет — FString VideoSegsPercentage;
2348 Объявляет — FString AudioSegsPercentage;
2350 Объявляет — FScopeLock Lock(&StatisticsLock);
2352 Объявляет — int32 Idx=0;
2353 Перебор — for(auto& It : Statistics.VideoQualityPercentages)
2355   Обновляет VideoSegsPercentage операцией += с FString::Printf(TEXT("%d/%d: %d%%\n"), Idx++, It.Key, It.Value)
2357 Записывает в Idx значение 0
2358 Перебор — for(auto& It : Statistics.AudioQualityPercentages)
2360   Обновляет AudioSegsPercentage операцией += с FString::Printf(TEXT("%d/%d: %d%%\n"), Idx++, It.Key, It.Value)
2363 Вызывает UE_LOG(LogElectraPlayer, Verbose, TEXT( "[%u] Electra player statistics:\n"\ "OS: %s\n"\ "GPU Adapter: %s\n" "URL: %s\n"\ "Time after main playlist loaded: %.3fs\n"\ "Time after stream playlists loaded: %.3fs\n"\ "Time for initial buffering: %.3fs\n"\ "Initial video stream bitrate: %d bps\n"\ "Initial audio stream bitrate: %d bps\n"\ "Initial buffering bandwidth bps: %.3f\n"\ "Initial buffering latency: %.3fs\n"\ "Time for initial preroll: %.3fs\n"\ "Number of times moved forward: %d\n"\ "Number of times moved backward: %d\n"\ "Number of times looped: %d\n"\ "Number of times rebuffered: %d\n"\ "Total time spent rebuffering: %.3fs\n"\ "Longest rebuffering time: %.3fs\n"\ "First media timeline start: %.3fs\n"\ "First media timeline end: %.3fs\n"\ "Last media timeline start: %.3fs\n"\ "Last media timeline end: %.3fs\n"\ "Media duration: %.3fs\n"\ "Play position at start: %.3fs\n"\ "Play position at end: %.3fs\n"\ "Number of video quality upswitches: %d\n"\ "Number of video quality downswitches: %d\n"\ "Number of video drastic downswitches: %d\n"\ "Number of audio quality upswitches: %d\n"\ "Number of audio quality downswitches: %d\n"\ "Number of audio drastic downswitches: %d\n"\ "Bytes of video data streamed: %lld from %lld segments\n"\ "Bytes of audio data streamed: %lld from %lld segments\n"\ "Video quality percentage:\n%s"\ "Audio quality percentage:\n%s"\ "Video frames dropped: %lld of %lld total, %u avg (%u max) per %u ms interval (drops in %.1f%% of all intervals)\n"\ "Currently active playlist URL: %s\n"\ "Currently active resolution: %d * %d\n" \ "Current state: %s\n" \ "404 errors: %u\n" \ "4xx errors: %u\n" \ "5xx errors: %u\n" \ "Timeouts: %u\n" \ "Connection failures: %u\n" \ "Other failures: %u\n" \ "Last issue: %s\n" ), PlayerUniqueID, *FString::Printf(TEXT("%s"), *AnalyticsOSVersion), *AnalyticsGPUType, *SanitizeMessage(Statistics.InitialURL), Statistics.TimeToLoadMainPlaylist, Statistics.TimeToLoadStreamPlaylists, Statistics.InitialBufferingDuration, Statistics.InitialVideoStreamBitrate, Statistics.InitialAudioStreamBitrate, Statistics.InitialBufferingBandwidth.GetAverageBandwidth(), Statistics.InitialBufferingBandwidth.GetAverageLatency(), Statistics.TimeForInitialPreroll, Statistics.NumTimesForwarded, Statistics.NumTimesRewound, Statistics.NumTimesLooped, Statistics.NumTimesRebuffered, Statistics.TotalRebufferingDuration, Statistics.LongestRebufferingDuration, Statistics.MediaTimelineAtStart.Start.GetAsSeconds(-1.0), Statistics.MediaTimelineAtStart.End.GetAsSeconds(-1.0), Statistics.MediaTimelineAtEnd.Start.GetAsSeconds(-1.0), Statistics.MediaTimelineAtEnd.End.GetAsSeconds(-1.0), Statistics.MediaDuration, Statistics.PlayPosAtStart, Statistics.PlayPosAtEnd, Statistics.NumVideoQualityUpswitches, Statistics.NumVideoQualityDownswitches, Statistics.NumVideoQualityDrasticDownswitches, Statistics.NumAudioQualityUpswitches, Statistics.NumAudioQualityDownswitches, Statistics.NumAudioQualityDrasticDownswitches, (long long int)Statistics.NumVideoDatabytesStreamed, (long long int)Statistics.NumVideoSegmentsStreamed, (long long int)Statistics.NumAudioDatabytesStreamed, (long long int)Statistics.NumAudioSegmentsStreamed, *VideoSegsPercentage, *AudioSegsPercentage, (long long int)Statistics.NumTotalDroppedVideoFrames, (long long int)Statistics.NumTotalAddedVideoFrames, Statistics.AvgVideoDropsPerInterval, Statistics.MaxVideoDropsPerInterval, Statistics.VideoDropIntervalMs, Statistics.VideoNumIntervals ? ((int64)Statistics.VideoNumIntervalsWithDrops * 10000 / Statistics.VideoNumIntervals) / 100.0 : 0.0, *SanitizeMessage(Statistics.CurrentlyActivePlaylistURL), Statistics.CurrentlyActiveResolutionWidth, Statistics.CurrentlyActiveResolutionHeight, *Statistics.LastState, Statistics.NumErr404, Statistics.NumErr4xx, Statistics.NumErr5xx, Statistics.NumErrTimeouts, Statistics.NumErrConnDrops, Statistics.NumErrOther, *SanitizeMessage(Statistics.LastError) )
2467 Если (Statistics.LastError.Len())
2469   Объявляет — FString MessageHistory;
2470   Перебор — for(auto &msg : Statistics.MessageHistoryBuffer)
2472     Вызывает MessageHistory.Append(FString::Printf(TEXT("%8.3f: %s"), msg.TimeSinceStart, *msg.Message))
2473     Вызывает MessageHistory.Append(TEXT("\n"))
2475   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "Most recent log messages:\n%ls", *MessageHistory)
```

<a id="sym-440435"></a>

## FElectraPlayer::SendAnalyticMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2480 · function

```
void FElectraPlayer::SendAnalyticMetrics(const TSharedPtr<IAnalyticsProviderET> & AnalyticsProvider,const FGuid & InPlayerGuid)
```

AST · строки 2480–2594

```
2482 Если (PlayerGuid != InPlayerGuid)
2484   Завершает вызов без значения
2486 Если (!AnalyticsProvider.IsValid())
2488   Завершает вызов без значения
2491 Если (!Statistics.bDidPlaybackEnd)
2493   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Submitting analytics during playback, some data may be incomplete", PlayerUniqueID)
2495   Вызывает UpdatePlayEndStatistics()
2498 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] Submitting analytics", PlayerUniqueID)
2502 Вызывает SendPendingAnalyticMetrics(AnalyticsProvider)
2505 Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
2506 Вызывает UpdateAnalyticsCustomValues()
2507 Вызывает AddCommonAnalyticsAttributes(ParamArray)
2508 Вызывает StatisticsLock.Lock()
2509 Объявляет — FString MessageHistory;
2510 Перебор — for(auto &msg : Statistics.MessageHistoryBuffer)
2512   Вызывает MessageHistory.Append(FString::Printf(TEXT("%8.3f: %s"), msg.TimeSinceStart, *msg.Message))
2513   Вызывает MessageHistory.Append(TEXT("<br>"))
2515 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("URL"), Statistics.InitialURL))
2516 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("LastState"), Statistics.LastState))
2517 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("MessageHistory"), MessageHistory))
2518 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("LastError"), Statistics.LastError))
2519 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("FinalVideoResolution"), FString::Printf(TEXT("%d*%d"), Statistics.CurrentlyActiveResolutionWidth, Statistics.CurrentlyActiveResolutionHeight)))
2520 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("TimeElapsedToMainPlaylist"), Statistics.TimeToLoadMainPlaylist))
2521 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("TimeElapsedToPlaylists"), Statistics.TimeToLoadStreamPlaylists))
2522 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("InitialAvgBufferingBandwidth"), Statistics.InitialBufferingBandwidth.GetAverageBandwidth()))
2523 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("InitialAvgBufferingLatency"), Statistics.InitialBufferingBandwidth.GetAverageLatency()))
2524 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("InitialVideoBitrate"), Statistics.InitialVideoStreamBitrate))
2525 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("InitialAudioBitrate"), Statistics.InitialAudioStreamBitrate))
2526 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("InitialBufferingDuration"), Statistics.InitialBufferingDuration))
2527 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("InitialPrerollDuration"), Statistics.TimeForInitialPreroll))
2528 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("TimeElapsedUntilReady"), Statistics.TimeForInitialPreroll + Statistics.TimeAtPrerollBegin - Statistics.TimeAtOpen))
2529 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("MediaTimeline.First.Start"), Statistics.MediaTimelineAtStart.Start.GetAsSeconds(-1.0)))
2530 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("MediaTimeline.First.End"), Statistics.MediaTimelineAtStart.End.GetAsSeconds(-1.0)))
2531 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("MediaTimeline.Last.Start"), Statistics.MediaTimelineAtEnd.Start.GetAsSeconds(-1.0)))
2532 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("MediaTimeline.Last.End"), Statistics.MediaTimelineAtEnd.End.GetAsSeconds(-1.0)))
2533 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("MediaDuration"), Statistics.MediaDuration))
2534 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("PlayPosAtStart"), Statistics.PlayPosAtStart))
2535 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("PlayPosAtEnd"), Statistics.PlayPosAtEnd))
2537 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("PlaybackDuration"), Statistics.PlayPosAtEnd >= 0.0 ? Statistics.PlayPosAtEnd - Statistics.PlayPosAtStart : 0.0))
2538 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumTimesMovedForward"), (uint32) Statistics.NumTimesForwarded))
2539 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumTimesMovedBackward"), (uint32) Statistics.NumTimesRewound))
2540 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumTimesLooped"), (uint32) Statistics.NumTimesLooped))
2541 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AbortedSegmentDownloads"), (uint32) Statistics.NumSegmentDownloadsAborted))
2542 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumQualityUpswitches"), (uint32) Statistics.NumVideoQualityUpswitches))
2543 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumQualityDownswitches"), (uint32) Statistics.NumVideoQualityDownswitches))
2544 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumQualityDrasticDownswitches"), (uint32) Statistics.NumVideoQualityDrasticDownswitches))
2545 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AudioQualityUpswitches"), (uint32) Statistics.NumAudioQualityUpswitches))
2546 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AudioQualityDownswitches"), (uint32) Statistics.NumAudioQualityDownswitches))
2547 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AudioQualityDrasticDownswitches"), (uint32) Statistics.NumAudioQualityDrasticDownswitches))
2548 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Rebuffering.Num"), (uint32)Statistics.NumTimesRebuffered))
2549 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Rebuffering.AvgDuration"), Statistics.NumTimesRebuffered > 0 ? Statistics.TotalRebufferingDuration / Statistics.NumTimesRebuffered : 0.0))
2550 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Rebuffering.MaxDuration"), Statistics.LongestRebufferingDuration))
2551 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumBytesStreamedAudio"), (double) Statistics.NumAudioDatabytesStreamed))
2552 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumBytesStreamedVideo"), (double) Statistics.NumVideoDatabytesStreamed))
2553 Объявляет — FString SegsPerStream;
2554 Перебор — for(const TPair<int32, uint32>& pair : Statistics.VideoSegmentBitratesStreamed)
2556   Обновляет SegsPerStream операцией += с FString::Printf(TEXT("%d:%u;"), pair.Key, pair.Value)
2558 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("VideoSegmentFetchStats"), *SegsPerStream))
2559 Вызывает SegsPerStream.Empty()
2560 Перебор — for(const TPair<int32, uint32>& pair : Statistics.AudioSegmentBitratesStreamed)
2562   Обновляет SegsPerStream операцией += с FString::Printf(TEXT("%d:%u;"), pair.Key, pair.Value)
2564 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AudioSegmentFetchStats"), *SegsPerStream))
2567 Объявляет — int32 qbIdx = 0;
2568 Перебор — for(auto &qbIt : (Statistics.NumVideoSegmentsStreamed ? Statistics.VideoQualityPercentages : Statistics.AudioQualityPercentages))
2570   Вызывает ParamArray.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("qp%d"), qbIdx++), (int32) qbIt.Value))
2572 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumVideoSegmentsFetched"), (uint32) Statistics.NumVideoSegmentsStreamed))
2573 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumAudioSegmentsFetched"), (uint32) Statistics.NumAudioSegmentsStreamed))
2574 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumTotalSegmentsFetched"), (uint32) Statistics.NumVideoSegmentsStreamed + Statistics.NumAudioSegmentsStreamed))
2575 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumVideoFramesAddedTotal"), (uint32) Statistics.NumTotalAddedVideoFrames))
2576 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumVideoFramesDroppedTotal"), (uint32) Statistics.NumTotalDroppedVideoFrames))
2577 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("VideoDropIntervalMs"), (uint32) Statistics.VideoDropIntervalMs))
2578 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AvgVideoDropsPerInterval"), (uint32) Statistics.AvgVideoDropsPerInterval))
2579 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("MinVideoDropsPerInterval"), (uint32) Statistics.MinVideoDropsPerInterval))
2580 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("MaxVideoDropsPerInterval"), (uint32) Statistics.MaxVideoDropsPerInterval))
2581 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("VideoNumIntervals"), (uint32) Statistics.VideoNumIntervals))
2582 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("VideoNumIntervalsWithDrops"), (uint32) Statistics.VideoNumIntervalsWithDrops))
2583 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("VideoIntervalsWithDropsPercentage"), (double)(Statistics.VideoNumIntervals ? ((int64)Statistics.VideoNumIntervalsWithDrops * 10000 / Statistics.VideoNumIntervals) / 100.0 : 0.0)))
2584 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Num404"), (uint32) Statistics.NumErr404))
2585 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Num4xx"), (uint32) Statistics.NumErr4xx))
2586 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Num5xx"), (uint32) Statistics.NumErr5xx))
2587 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumTimeouts"), (uint32) Statistics.NumErrTimeouts))
2588 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumConnDrops"), (uint32) Statistics.NumErrConnDrops))
2589 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("NumErrOther"), (uint32) Statistics.NumErrOther))
2591 Вызывает StatisticsLock.Unlock()
2593 Вызывает AnalyticsProvider->RecordEvent(TEXT("Electra.FinalMetrics"), MoveTemp(ParamArray))
```

<a id="sym-440436"></a>

## FElectraPlayer::SendAnalyticMetricsPerMinute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2596 · function

```
void FElectraPlayer::SendAnalyticMetricsPerMinute(const TSharedPtr<IAnalyticsProviderET> & AnalyticsProvider)
```

AST · строки 2596–2612

```
2598 Вызывает SendPendingAnalyticMetrics(AnalyticsProvider)
2600 Объявляет — TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> Player = CurrentPlayer;
2601 Если (Player.Get() && Player->AdaptivePlayer->IsPlaying())
2603   Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
2604   Вызывает UpdateAnalyticsCustomValues()
2605   Вызывает AddCommonAnalyticsAttributes(ParamArray)
2606   Вызывает StatisticsLock.Lock()
2607   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("URL"), Statistics.CurrentlyActivePlaylistURL))
2608   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("VideoResolution"), FString::Printf(TEXT("%d*%d"), Statistics.CurrentlyActiveResolutionWidth, Statistics.CurrentlyActiveResolutionHeight)))
2609   Вызывает StatisticsLock.Unlock()
2610   Вызывает AnalyticsProvider->RecordEvent(TEXT("Electra.PerMinuteMetrics"), MoveTemp(ParamArray))
```

<a id="sym-440437"></a>

## FElectraPlayer::SendPendingAnalyticMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2614 · function

```
void FElectraPlayer::SendPendingAnalyticMetrics(const TSharedPtr<IAnalyticsProviderET> & AnalyticsProvider)
```

AST · строки 2614–2623

```
2616 Объявляет — FScopeLock Lock(&StatisticsLock);
2617 Объявляет — TSharedPtr<FAnalyticsEvent> AnalyticEvent;
2618 Цикл с условием — while(QueuedAnalyticEvents.Dequeue(AnalyticEvent))
2620   Вызывает AnalyticsProvider->RecordEvent(*AnalyticEvent->EventName, MoveTemp(AnalyticEvent->ParamArray))
2622 Записывает в NumQueuedAnalyticEvents значение 0
```

<a id="sym-440438"></a>

## FElectraPlayer::ReportVideoStreamingError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2626 · function

```
void FElectraPlayer::ReportVideoStreamingError(const FGuid & InPlayerGuid,const FString & LastError)
```

AST · строки 2626–2640

```
2628 Если (PlayerGuid != InPlayerGuid)
2630   Завершает вызов без значения
2633 Объявляет — FScopeLock Lock(&StatisticsLock);
2636 Если (LastError.Len() > 0 && Statistics.LastError.Len() == 0)
2638   Записывает в Statistics.LastError значение LastError
```

<a id="sym-440439"></a>

## FElectraPlayer::ReportSubtitlesMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2642 · function

```
void FElectraPlayer::ReportSubtitlesMetrics(const FGuid & InPlayerGuid,const FString & URL,double ResponseTime,const FString & LastError)
```

AST · строки 2642–2644

```
2643 Пустое тело функции.
```

<a id="sym-440440"></a>

## FElectraPlayer::MediaStateOnPreparingFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2646 · function

```
void FElectraPlayer::MediaStateOnPreparingFinished()
```

AST · строки 2646–2659

```
2648 Если (!ensure(PlayerState.State == EMediaState::Preparing))
2650   Завершает вызов без значения
2653 Вызывает CSV_EVENT(ElectraPlayer, TEXT("MediaStateOnPreparingFinished"))
2655 Записывает в PlayerState.State значение EMediaState::Stopped
2658 Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::MediaOpened)
```

<a id="sym-440441"></a>

## FElectraPlayer::MediaStateOnPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2661 · function

```
bool FElectraPlayer::MediaStateOnPlay()
```

AST · строки 2661–2682

```
2663 Если (PlayerState.State != EMediaState::Stopped && PlayerState.State != EMediaState::Paused)
2665   Возвращает false
2668 Вызывает CSV_EVENT(ElectraPlayer, TEXT("MediaStateOnPlay"))
2670 Объявляет — double CurrentRate = 1.0;
2671 Объявляет — TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> Player = CurrentPlayer;
2672 Если (Player.IsValid() && Player->AdaptivePlayer.IsValid())
2674   Записывает в CurrentRate значение Player->AdaptivePlayer->GetPlayRate()
2677 Записывает в PlayerState.State значение EMediaState::Playing
2678 Вызывает PlayerState.SetPlayRateFromPlayer(CurrentRate)
2680 Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::PlaybackResumed)
2681 Возвращает true
```

<a id="sym-440442"></a>

## FElectraPlayer::MediaStateOnPause

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2684 · function

```
bool FElectraPlayer::MediaStateOnPause()
```

AST · строки 2684–2698

```
2686 Если (PlayerState.State != EMediaState::Playing)
2688   Возвращает false
2691 Вызывает CSV_EVENT(ElectraPlayer, TEXT("MediaStateOnPause"))
2693 Записывает в PlayerState.State значение EMediaState::Paused
2694 Вызывает PlayerState.SetPlayRateFromPlayer(0.0f)
2696 Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::PlaybackSuspended)
2697 Возвращает true
```

<a id="sym-440443"></a>

## FElectraPlayer::MediaStateOnEndReached

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2700 · function

```
void FElectraPlayer::MediaStateOnEndReached()
```

AST · строки 2700–2720

```
2702 Вызывает CSV_EVENT(ElectraPlayer, TEXT("MediaStateOnEndReached"))
2704 Выбор ветви — switch(PlayerState.State)
2706   Ветка EMediaState::Preparing
2707   Ветка EMediaState::Playing
2708   Ветка EMediaState::Paused
2709   Ветка EMediaState::Stopped
2711     Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::PlaybackEndReached)
2712     Выходит из ближайшего цикла или switch — break;
2714   Ветка default
2716     Выходит из ближайшего цикла или switch — break;
2719 Записывает в PlayerState.State значение EMediaState::Stopped
```

<a id="sym-440444"></a>

## FElectraPlayer::MediaStateOnSeekFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2722 · function

```
void FElectraPlayer::MediaStateOnSeekFinished()
```

AST · строки 2722–2726

```
2724 Вызывает CSV_EVENT(ElectraPlayer, TEXT("MediaStateOnSeekFinished"))
2725 Вызывает DeferredMediaEvents.Enqueue(EMediaEvent::SeekCompleted)
```

<a id="sym-440445"></a>

## FElectraPlayer::CreateAnalyticsEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2733 · function

```
TSharedPtr<FElectraPlayer::FAnalyticsEvent> FElectraPlayer::CreateAnalyticsEvent(FString InEventName)
```

AST · строки 2733–2739

```
2735 Объявляет — TSharedPtr<FAnalyticsEvent> Ev = MakeShared<FAnalyticsEvent>();
2736 Записывает в Ev->EventName значение MoveTemp(InEventName)
2737 Вызывает AddCommonAnalyticsAttributes(Ev->ParamArray)
2738 Возвращает Ev
```

<a id="sym-440446"></a>

## FElectraPlayer::AddCommonAnalyticsAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2741 · function

```
void FElectraPlayer::AddCommonAnalyticsAttributes(TArray<FAnalyticsEventAttribute> & InOutParamArray)
```

AST · строки 2741–2758

```
2743 Вызывает InOutParamArray.Add(FAnalyticsEventAttribute(TEXT("SessionId"), AnalyticsInstanceGuid))
2744 Вызывает InOutParamArray.Add(FAnalyticsEventAttribute(TEXT("EventNum"), AnalyticsInstanceEventCount))
2745 Вызывает InOutParamArray.Add(FAnalyticsEventAttribute(TEXT("Utc"), static_cast<double>(FDateTime::UtcNow().ToUnixTimestamp())))
2746 Вызывает InOutParamArray.Add(FAnalyticsEventAttribute(TEXT("OS"), FString::Printf(TEXT("%s"), *AnalyticsOSVersion)))
2747 Вызывает InOutParamArray.Add(FAnalyticsEventAttribute(TEXT("GPUAdapter"), AnalyticsGPUType))
2748 Операция — ++AnalyticsInstanceEventCount
2749 Вызывает StatisticsLock.Lock()
2750 Цикл — for(int32 nI=0, nIMax=UE_ARRAY_COUNT(AnalyticsCustomValues); nI<nIMax; ++nI)
2752   Если (AnalyticsCustomValues[nI].Len())
2754     Вызывает InOutParamArray.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("%s%d"), CUSTOM_ANALYTIC_METRIC_KEYNAME, nI), AnalyticsCustomValues[nI]))
2757 Вызывает StatisticsLock.Unlock()
```

<a id="sym-440447"></a>

## FElectraPlayer::UpdateAnalyticsCustomValues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2760 · function

```
void FElectraPlayer::UpdateAnalyticsCustomValues()
```

AST · строки 2760–2772

```
2762 Вызывает StatisticsLock.Lock()
2763 Цикл — for(int32 nI=0, nIMax=UE_ARRAY_COUNT(AnalyticsCustomValues); nI<nIMax; ++nI)
2765   Объявляет — FVariantValue Value = ElectraMediaOptions::GetOptionValue(OptionInterface, ElectraMediaOptions::EOptionType::CustomAnalyticsMetric, FVariantValue(FString::Printf(TEXT("%s%d"), CUSTOM_ANALYTIC_METRIC_QUERYOPTION_KEY, nI)));
2766   Если (Value.IsValid() && Value.GetDataType() == FVariantValue::EDataType::TypeFString)
2768     Записывает в AnalyticsCustomValues[nI] значение Value.GetFString()
2771 Вызывает StatisticsLock.Unlock()
```

<a id="sym-440448"></a>

## FElectraPlayer::EnqueueAnalyticsEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2775 · function

```
void FElectraPlayer::EnqueueAnalyticsEvent(TSharedPtr<FAnalyticsEvent> InAnalyticEvent)
```

AST · строки 2775–2787

```
2777 Объявляет — FScopeLock Lock(&StatisticsLock);
2780 Цикл с условием — while(NumQueuedAnalyticEvents > 100)
2782   Вызывает QueuedAnalyticEvents.Pop()
2783   Операция — --NumQueuedAnalyticEvents
2785 Вызывает QueuedAnalyticEvents.Enqueue(InAnalyticEvent)
2786 Операция — ++NumQueuedAnalyticEvents
```

<a id="sym-440449"></a>

## FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ProvideStaticPlaybackDataForURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2794 · function

```
void FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ProvideStaticPlaybackDataForURL(TSharedPtr<Electra::IAdaptiveStreamingPlayerResourceRequest,ESPMode::ThreadSafe> InOutRequest)
```

Границы Ctags · строки 2794–2798

```
2796 Вызывает check(InOutRequest.IsValid())
2797 Вызывает PendingStaticResourceRequests.Enqueue(InOutRequest)
```

<a id="sym-440450"></a>

## FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ProcessPendingStaticResourceRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2800 · function

```
void FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ProcessPendingStaticResourceRequests()
```

Границы Ctags · строки 2800–2840

```
2802 Объявляет — TSharedPtr<Electra::IAdaptiveStreamingPlayerResourceRequest, ESPMode::ThreadSafe> InOutRequest;
2803 Цикл с условием — while(PendingStaticResourceRequests.Dequeue(InOutRequest))
2805   Вызывает check(InOutRequest->GetResourceType() == Electra::IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::Empty || InOutRequest->GetResourceType() == Electra::IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::Playlist || InOutRequest->GetResourceType() == Electra::IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::LicenseKey)
2808   Если (InOutRequest->GetResourceType() == Electra::IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::Playlist)
2810     Объявляет — FVariantValue Value = ElectraMediaOptions::GetOptionValue(OptionInterface, ElectraMediaOptions::EOptionType::PlayListData, FVariantValue(InOutRequest->GetResourceURL()));
2811     Если (Value.IsValid())
2813       Объявляет — FString PlaylistData = Value.GetFString();
2814       Если (!PlaylistData.IsEmpty() && PlaylistData != InOutRequest->GetResourceURL())
2816         Объявляет — TSharedPtr<TArray<uint8>, ESPMode::ThreadSafe> ResponseDataPtr = MakeShared<TArray<uint8>, ESPMode::ThreadSafe>();
2817         Вызывает Electra::StringHelpers::StringToArray(*ResponseDataPtr, PlaylistData)
2818         Вызывает InOutRequest->SetPlaybackData(ResponseDataPtr, 0)
2822   Иначе
2822     Если (InOutRequest->GetResourceType() == Electra::IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::LicenseKey)
2824       Объявляет — FVariantValue Value = ElectraMediaOptions::GetOptionValue(OptionInterface, ElectraMediaOptions::EOptionType::LicenseKeyData, FVariantValue(InOutRequest->GetResourceURL()));
2825       Если (Value.IsValid())
2827         Объявляет — FString LicenseKeyData = Value.GetFString();
2828         Если (!LicenseKeyData.IsEmpty() && LicenseKeyData != InOutRequest->GetResourceURL())
2830           Объявляет — TArray<uint8> BinKey;
2831           Вызывает BinKey.AddUninitialized(LicenseKeyData.Len())
2832           Вызывает BinKey.SetNum(HexToBytes(LicenseKeyData, BinKey.GetData()))
2833           Объявляет — TSharedPtr<TArray<uint8>, ESPMode::ThreadSafe> ResponseDataPtr = MakeShared<TArray<uint8>, ESPMode::ThreadSafe>(BinKey);
2834           Вызывает InOutRequest->SetPlaybackData(ResponseDataPtr, 0)
2838   Вызывает InOutRequest->SignalDataReady()
```

<a id="sym-440451"></a>

## FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ClearPendingRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2842 · function

```
void FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ClearPendingRequests()
```

Передаёт управление PendingStaticResourceRequests.Empty без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2842–2845

```
2844 Вызывает PendingStaticResourceRequests.Empty()
```

<a id="sym-440452"></a>

## FElectraPlayer::OnMediaPlayerEventReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2853 · function

```
void FElectraPlayer::OnMediaPlayerEventReceived(TSharedPtrTS<IAdaptiveStreamingPlayerAEMSEvent> InEvent,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

AST · строки 2853–2920

```
2855 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2856   Объявляет — const TCHAR* const Origins[] = { TEXT("Playlist"), TEXT("Inband"), TEXT("TimedMetadata"), TEXT("n/a") };
2857   Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] %ls event %ls with \"%ls\", \"%ls\", \"%ls\" PTS @ %.3f for %.3fs", PlayerUniqueID, Origins[Electra::Utils::Min((int32)InEvent->GetOrigin(), (int32)UE_ARRAY_COUNT(Origins)-1)], InDispatchMode==IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnReceive?TEXT("received"):TEXT("started"), *InEvent->GetSchemeIdUri(), *InEvent->GetValue(), *InEvent->GetID(), InEvent->GetPresentationTime().GetAsSeconds(), InEvent->GetDuration().GetAsSeconds())
2864 Объявляет — auto Player = CurrentPlayer;
2865 Если (Player.IsValid())
2867   Объявляет — Electra::FTimeRange MediaTimeline;
2868   Вызывает Player->AdaptivePlayer->GetTimelineRange(MediaTimeline)
2871   Объявляет — TSharedPtr<FMetaDataDecoderOutput, ESPMode::ThreadSafe> Meta = MakeShared<FMetaDataDecoderOutput, ESPMode::ThreadSafe>();
2872   Выбор ветви — switch(InDispatchMode)
2874     Ветка default
2875     Ветка IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnReceive
2877       Записывает в Meta->DispatchedMode значение FMetaDataDecoderOutput::EDispatchedMode::OnReceive
2878       Выходит из ближайшего цикла или switch — break;
2880     Ветка IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnStart
2882       Записывает в Meta->DispatchedMode значение FMetaDataDecoderOutput::EDispatchedMode::OnStart
2883       Выходит из ближайшего цикла или switch — break;
2886   Выбор ветви — switch(InEvent->GetOrigin())
2888     Ветка default
2889     Ветка IAdaptiveStreamingPlayerAEMSEvent::EOrigin::TimedMetadata
2891       Записывает в Meta->Origin значение FMetaDataDecoderOutput::EOrigin::TimedMetadata
2892       Выходит из ближайшего цикла или switch — break;
2894     Ветка IAdaptiveStreamingPlayerAEMSEvent::EOrigin::EventStream
2896       Записывает в Meta->Origin значение FMetaDataDecoderOutput::EOrigin::EventStream
2897       Выходит из ближайшего цикла или switch — break;
2899     Ветка IAdaptiveStreamingPlayerAEMSEvent::EOrigin::InbandEventStream
2901       Записывает в Meta->Origin значение FMetaDataDecoderOutput::EOrigin::InbandEventStream
2902       Выходит из ближайшего цикла или switch — break;
2905   Записывает в Meta->Data значение InEvent->GetMessageData()
2906   Записывает в Meta->SchemeIdUri значение InEvent->GetSchemeIdUri()
2907   Записывает в Meta->Value значение InEvent->GetValue()
2908   Операция — Meta->ID = InEvent->GetID(), Meta->Duration = InEvent->GetDuration().GetAsTimespan()
2910   Записывает в Meta->PresentationTime значение FDecoderTimeStamp(InEvent->GetPresentationTime().GetAsTimespan(), 0)
2914   Записывает в Meta->TrackBaseTime значение FDecoderTimeStamp(MediaTimeline.Start.GetAsTimespan(), MediaTimeline.Start.GetSequenceIndex())
2916   Объявляет — TSharedRef<FElectraBinarySample, ESPMode::ThreadSafe> MetaDataSample = MakeShared<FElectraBinarySample, ESPMode::ThreadSafe>();
2917   Записывает в MetaDataSample->Metadata значение Meta
2918   Вызывает Player->AdaptivePlayer->GetMediaSamples()->AddMetadata(MetaDataSample)
```

<a id="sym-440453"></a>

## FElectraPlayer::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2927 · function

```
void FElectraPlayer::Close()
```

Передаёт управление CloseInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2927–2930

```
2929 Вызывает CloseInternal()
```

<a id="sym-440454"></a>

## FElectraPlayer::GetInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2932 · function

```
FString FElectraPlayer::GetInfo() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2932–2935

```
2934 Возвращает FString()
```

<a id="sym-440455"></a>

## FElectraPlayer::GetPlayerPluginGUID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2937 · function

```
FGuid FElectraPlayer::GetPlayerPluginGUID() const
```

AST · строки 2937–2942

```
2940 Объявляет — static FGuid PlayerPluginGUID(0x94ee3f80, 0x8e604292, 0xb4d24dd5, 0xfdade1c2);
2941 Возвращает PlayerPluginGUID
```

<a id="sym-440456"></a>

## FElectraPlayer::GetSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2944 · function

```
IMediaSamples & FElectraPlayer::GetSamples()
```

Границы Ctags · строки 2944–2948

```
2946 Объявляет — auto Player = CurrentPlayer;
2947 Возвращает Player.IsValid() ? *Player->AdaptivePlayer->GetMediaSamples() : *EmptyMediaSamples
```

<a id="sym-440457"></a>

## FElectraPlayer::GetStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2950 · function

```
FString FElectraPlayer::GetStats() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2950–2953

```
2952 Возвращает FString()
```

<a id="sym-440458"></a>

## FElectraPlayer::GetUrl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2955 · function

```
FString FElectraPlayer::GetUrl() const
```

AST · строки 2955–2958

```
2957 Возвращает MediaUrl
```

<a id="sym-440459"></a>

## FElectraPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2960 · function

```
bool FElectraPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions)
```

Возвращает результат Open с аргументами InUrl, InOptions, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2960–2963

```
2962 Возвращает Open(InUrl, InOptions, nullptr)
```

<a id="sym-440460"></a>

## FElectraPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2965 · function

```
bool FElectraPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive,const FString & InOriginalUrl,const IMediaOptions * InOptions)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2965–2969

```
2968 Возвращает false
```

<a id="sym-440461"></a>

## FElectraPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2971 · function

```
bool FElectraPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions,const FMediaPlayerOptions * InPlayerOptions)
```

Возвращает результат OpenInternal с аргументами InUrl, InOptions, InPlayerOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2971–2974

```
2973 Возвращает OpenInternal(InUrl, InOptions, InPlayerOptions)
```

<a id="sym-440462"></a>

## FElectraPlayer::GetMediaInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2976 · function

```
FVariant FElectraPlayer::GetMediaInfo(FName InInfoName) const
```

AST · строки 2976–2980

```
2978 Объявляет — const TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> Player = CurrentPlayer;
2979 Возвращает Player.IsValid() ? Player->AdaptivePlayer->GetMediaInfo(InInfoName).ToFVariant() : FVariant()
```

<a id="sym-440463"></a>

## FElectraPlayer::GetMediaMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2982 · function

```
TSharedPtr<TMap<FString,TArray<TUniquePtr<IMediaMetadataItem>>>,ESPMode::ThreadSafe> FElectraPlayer::GetMediaMetadata() const
```

AST · строки 2982–2985

```
2984 Возвращает CurrentStreamMetadata
```

<a id="sym-440464"></a>

## FElectraPlayer::SetGuid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2987 · function

```
void FElectraPlayer::SetGuid(const FGuid & InGuid)
```

Выполняет присваивание PlayerGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2987–2990

```
2989 Записывает в PlayerGuid значение InGuid
```

<a id="sym-440465"></a>

## FElectraPlayer::TickInput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2992 · function

```
void FElectraPlayer::TickInput(FTimespan InDeltaTime,FTimespan InTimecode)
```

Передаёт управление TickInternal с аргументами InDeltaTime, InTimecode. Сам вызов записан как отдельная инструкция.

AST · строки 2992–2995

```
2994 Вызывает TickInternal(InDeltaTime, InTimecode)
```

<a id="sym-440466"></a>

## FElectraPlayer::FlushOnSeekStarted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 2997 · function

```
bool FElectraPlayer::FlushOnSeekStarted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2997–3000

```
2999 Возвращает false
```

<a id="sym-440467"></a>

## FElectraPlayer::FlushOnSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3002 · function

```
bool FElectraPlayer::FlushOnSeekCompleted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3002–3005

```
3004 Возвращает false
```

<a id="sym-440468"></a>

## FElectraPlayer::GetPlayerFeatureFlag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3007 · function

```
bool FElectraPlayer::GetPlayerFeatureFlag(EFeatureFlag InFlag) const
```

AST · строки 3007–3036

```
3009 Выбор ветви — switch(InFlag)
3011   Ветка EFeatureFlag::AllowShutdownOnClose
3013     Возвращает bHasClosedDueToError
3015   Ветка EFeatureFlag::UsePlaybackTimingV2
3017     Возвращает true
3019   Ветка EFeatureFlag::PlayerUsesInternalFlushOnSeek
3021     Возвращает true
3023   Ветка EFeatureFlag::IsTrackSwitchSeamless
3025     Возвращает true
3027   Ветка EFeatureFlag::PlayerSelectsDefaultTracks
3029     Возвращает true
3031   Ветка default
3033     Возвращает IMediaPlayer::GetPlayerFeatureFlag(InFlag)
```

<a id="sym-440469"></a>

## FElectraPlayer::SetAsyncResourceReleaseNotification

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3038 · function

```
bool FElectraPlayer::SetAsyncResourceReleaseNotification(IAsyncResourceReleaseNotificationRef InAsyncDestructNotification)
```

AST · строки 3038–3042

```
3040 Записывает в AsyncResourceReleaseNotification значение InAsyncDestructNotification
3041 Возвращает true
```

<a id="sym-440470"></a>

## FElectraPlayer::GetNewResourcesOnOpen

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3044 · function

```
uint32 FElectraPlayer::GetNewResourcesOnOpen() const
```

AST · строки 3044–3047

```
3046 Возвращает IMediaPlayerLifecycleManagerDelegate::ResourceFlags_Decoder
```

<a id="sym-440471"></a>

## FElectraPlayer::QueryCacheState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3049 · function

```
bool FElectraPlayer::QueryCacheState(EMediaCacheState InState,TRangeSet<FTimespan> & OutTimeRanges) const
```

AST · строки 3049–3117

```
3054 Выбор ветви — switch(InState)
3056   Ветка EMediaCacheState::Loaded
3057   Ветка EMediaCacheState::Loading
3058   Ветка EMediaCacheState::Pending
3060     Объявляет — auto Player = CurrentPlayer;
3061     Если (Player.IsValid())
3066       Если (InState == EMediaCacheState::Loaded)
3068         Объявляет — TArray<TRange<FMediaTimeStamp>> QueuedRange;
3069         Если (Player->AdaptivePlayer->GetMediaSamples()->PeekVideoSampleTimeRanges(QueuedRange) && QueuedRange.Num())
3071           Вызывает OutTimeRanges.Add(TRange<FTimespan>(QueuedRange[0].GetLowerBoundValue().Time, QueuedRange.Last().GetUpperBoundValue().Time))
3075       Объявляет — IAdaptiveStreamingPlayer::FStreamBufferInfo bi;
3077       Вызывает Player->AdaptivePlayer->QueryStreamBufferInfo(bi, Electra::EStreamType::Video)
3079       Если (!bi.bIsBufferActive)
3081         Вызывает Player->AdaptivePlayer->QueryStreamBufferInfo(bi, Electra::EStreamType::Audio)
3083       Если (bi.bIsBufferActive)
3085         Объявляет — auto AddRanges = [](TRangeSet<FTimespan>& OutRanges, const TArray<Electra::FTimeRange>& InRanges) -> void { for(int32 i=0; i<InRanges.Num(); ++i) { OutRanges.Add(TRange<FTimespan>(InRanges[i].Start.GetAsTimespan(), InRanges[i].End.GetAsTimespan())); } };
3093         Выбор ветви — switch(InState)
3095           Ветка EMediaCacheState::Loaded
3097             Вызывает AddRanges(OutTimeRanges, bi.TimeEnqueued)
3098             Выходит из ближайшего цикла или switch — break;
3100           Ветка EMediaCacheState::Loading
3102             Вызывает AddRanges(OutTimeRanges, bi.TimeAvailable)
3103             Выходит из ближайшего цикла или switch — break;
3105           Ветка EMediaCacheState::Pending
3107             Вызывает AddRanges(OutTimeRanges, bi.TimeRequested)
3108             Выходит из ближайшего цикла или switch — break;
3113     Возвращает true
3116 Возвращает false
```

<a id="sym-440472"></a>

## FElectraPlayer::QueryCacheState::__anond08278a90302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3086 · function

```
void FElectraPlayer::QueryCacheState::__anond08278a90302(TRangeSet<FTimespan>& OutRanges, const TArray<Electra::FTimeRange>& InRanges)
```

Лямбда AST · строки 3086–3091

```
3085 Захват лямбды — []
3087 Цикл — for(int32 i=0; i<InRanges.Num(); ++i)
3089   Вызывает OutRanges.Add(TRange<FTimespan>(InRanges[i].Start.GetAsTimespan(), InRanges[i].End.GetAsTimespan()))
```

<a id="sym-440473"></a>

## FElectraPlayer::CanControl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3119 · function

```
bool FElectraPlayer::CanControl(EMediaControl InControl) const
```

AST · строки 3119–3143

```
3121 Объявляет — const EMediaState CurrentState = GetState();
3122 Если (InControl == EMediaControl::BlockOnFetch)
3124   Возвращает CurrentState == EMediaState::Playing || CurrentState == EMediaState::Paused
3126 Иначе
3126   Если (InControl == EMediaControl::Pause)
3128     Возвращает CurrentState == EMediaState::Playing
3130   Иначе
3130     Если (InControl == EMediaControl::Resume)
3132       Возвращает CurrentState == EMediaState::Paused || CurrentState == EMediaState::Stopped
3134     Иначе
3134       Если (InControl == EMediaControl::Seek || InControl == EMediaControl::Scrub)
3136         Возвращает CurrentState == EMediaState::Playing || CurrentState == EMediaState::Paused || CurrentState == EMediaState::Stopped
3138       Иначе
3138         Если (InControl == EMediaControl::PlaybackRange)
3140           Возвращает true
3142 Возвращает false
```

<a id="sym-440474"></a>

## FElectraPlayer::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3145 · function

```
FTimespan FElectraPlayer::GetDuration() const
```

AST · строки 3145–3154

```
3147 Объявляет — auto Player = CurrentPlayer;
3148 Если (!Player.IsValid())
3150   Возвращает FTimespan::Zero()
3152 Объявляет — Electra::FTimeValue Dur = Player->AdaptivePlayer->GetDuration();
3153 Возвращает Dur.IsValid() ? (Dur.IsInfinity() ? FTimespan::MaxValue() : Dur.GetAsTimespan()) : FTimespan()
```

<a id="sym-440475"></a>

## FElectraPlayer::GetRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3156 · function

```
float FElectraPlayer::GetRate() const
```

Возвращает результат PlayerState.GetRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3156–3159

```
3158 Возвращает PlayerState.GetRate()
```

<a id="sym-440476"></a>

## FElectraPlayer::GetState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3161 · function

```
EMediaState FElectraPlayer::GetState() const
```

Возвращает результат PlayerState.GetState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3161–3164

```
3163 Возвращает PlayerState.GetState()
```

<a id="sym-440477"></a>

## FElectraPlayer::GetStatus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3166 · function

```
EMediaStatus FElectraPlayer::GetStatus() const
```

Возвращает результат PlayerState.GetStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3166–3169

```
3168 Возвращает PlayerState.GetStatus()
```

<a id="sym-440478"></a>

## FElectraPlayer::GetSupportedRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3171 · function

```
TRangeSet<float> FElectraPlayer::GetSupportedRates(EMediaRateThinning InThinning) const
```

AST · строки 3171–3195

```
3173 Объявляет — TRangeSet<float> Res;
3174 Объявляет — auto Player = CurrentPlayer;
3175 Если (!Player.IsValid())
3177   Возвращает Res
3179 Объявляет — TArray<TRange<double>> SupportedRanges;
3180 Вызывает Player->AdaptivePlayer->GetSupportedRates(InThinning == EMediaRateThinning::Unthinned ? IAdaptiveStreamingPlayer::EPlaybackRateType::Unthinned : IAdaptiveStreamingPlayer::EPlaybackRateType::Thinned).GetRanges(SupportedRanges)
3181 Перебор — for(auto &Rate : SupportedRanges)
3183   Объявляет — TRange<float> r;
3184   Если (Rate.HasLowerBound())
3186     Вызывает r.SetLowerBound(TRange<float>::BoundsType::Inclusive((float) Rate.GetLowerBoundValue()))
3188   Если (Rate.HasUpperBound())
3190     Вызывает r.SetUpperBound(TRange<float>::BoundsType::Inclusive((float) Rate.GetUpperBoundValue()))
3192   Вызывает Res.Add(r)
3194 Возвращает Res
```

<a id="sym-440479"></a>

## FElectraPlayer::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3197 · function

```
FTimespan FElectraPlayer::GetTime() const
```

AST · строки 3197–3206

```
3199 Объявляет — auto Player = CurrentPlayer;
3200 Если (!Player.IsValid())
3202   Возвращает FTimespan::Zero()
3204 Объявляет — Electra::FTimeValue playerTime = Player->AdaptivePlayer->GetPlayPosition();
3205 Возвращает playerTime.GetAsTimespan()
```

<a id="sym-440480"></a>

## FElectraPlayer::IsLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3208 · function

```
bool FElectraPlayer::IsLooping() const
```

AST · строки 3208–3218

```
3210 Объявляет — auto Player = CurrentPlayer;
3211 Если (Player.IsValid())
3213   Объявляет — IAdaptiveStreamingPlayer::FLoopState loopState;
3214   Вызывает Player->AdaptivePlayer->GetLoopState(loopState)
3215   Возвращает loopState.bIsEnabled
3217 Возвращает bEnableLooping.Get(false)
```

<a id="sym-440481"></a>

## FElectraPlayer::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3220 · function

```
bool FElectraPlayer::SetLooping(bool bInLooping)
```

AST · строки 3220–3233

```
3222 Записывает в bEnableLooping значение bInLooping
3223 Объявляет — auto Player = CurrentPlayer;
3224 Если (!Player.IsValid())
3226   Возвращает false
3228 Объявляет — IAdaptiveStreamingPlayer::FLoopParam loop;
3229 Записывает в loop.bEnableLooping значение bEnableLooping.GetValue()
3230 Вызывает Player->AdaptivePlayer->SetLooping(loop)
3231 Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] IMediaPlayer::SetLooping(%ls)", PlayerUniqueID, bEnableLooping.GetValue()?TEXT("true"):TEXT("false"))
3232 Возвращает true
```

<a id="sym-440482"></a>

## FElectraPlayer::SetRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3235 · function

```
bool FElectraPlayer::SetRate(float InRate)
```

AST · строки 3235–3262

```
3237 Объявляет — auto Player = CurrentPlayer;
3238 Если (!Player.IsValid())
3240   Возвращает false
3244 Вызывает PlayerState.SetIntendedPlayRate(InRate)
3245 Если (InRate <= 0.0f)
3247   Вызывает Player->AdaptivePlayer->Pause()
3249 Иначе
3251   Если (Player->AdaptivePlayer->IsPaused() || !Player->AdaptivePlayer->IsPlaying())
3253     Вызывает TriggerFirstSeekIfNecessary()
3254     Вызывает Player->AdaptivePlayer->Resume()
3257 Вызывает UE_LOGF(LogElectraPlayer, Log, "[%u] IMediaControls::SetRate(%.3f)", PlayerUniqueID, InRate)
3258 Вызывает CSV_EVENT(ElectraPlayer, TEXT("Setting Rate"))
3259 Объявляет — IAdaptiveStreamingPlayer::FTrickplayParams Params;
3260 Вызывает Player->AdaptivePlayer->SetPlayRate((double) InRate, Params)
3261 Возвращает true
```

<a id="sym-440483"></a>

## FElectraPlayer::Seek

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3264 · function

```
bool FElectraPlayer::Seek(const FTimespan & InNewTime,const FMediaSeekParams & InAdditionalParams)
```

AST · строки 3264–3285

```
3266 Объявляет — auto Player = CurrentPlayer;
3267 Если (!Player.IsValid())
3269   Возвращает false
3271 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaControls::Seek() to %#.4f (%ls)", PlayerUniqueID, InNewTime.GetTotalSeconds(), *InNewTime.ToString(TEXT("%h:%m:%s.%f")))
3272 Вызывает CSV_EVENT(ElectraPlayer, TEXT("Seeking"))
3273 Объявляет — FTimespan Target;
3274 Вызывает CalculateTargetSeekTime(Target, InNewTime)
3275 Объявляет — Electra::IAdaptiveStreamingPlayer::FSeekParam seek;
3276 Если (Target != FTimespan::MaxValue())
3278   Вызывает seek.Time.SetFromTimespan(Target)
3280 Вызывает check(InAdditionalParams.NewSequenceIndex.IsSet())
3281 Записывает в seek.NewSequenceIndex значение InAdditionalParams.NewSequenceIndex
3282 Записывает в bInitialSeekPerformed значение true
3283 Вызывает Player->AdaptivePlayer->SeekTo(seek)
3284 Возвращает true
```

<a id="sym-440484"></a>

## FElectraPlayer::GetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3287 · function

```
TRange<FTimespan> FElectraPlayer::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet) const
```

AST · строки 3287–3333

```
3289 Объявляет — TRange<FTimespan> Range(CurrentPlaybackRange);
3290 Объявляет — auto Player = CurrentPlayer;
3291 Если (Player.IsValid())
3293   Выбор ветви — switch(InRangeToGet)
3295     Ветка EMediaTimeRangeType::Absolute
3297       Объявляет — Electra::FTimeRange Timeline;
3298       Вызывает Player->AdaptivePlayer->GetTimelineRange(Timeline)
3299       Если (Timeline.IsValid())
3301         Вызывает Range.SetLowerBound(Timeline.Start.GetAsTimespan())
3302         Вызывает Range.SetUpperBound(Timeline.End.GetAsTimespan())
3304       Иначе
3306         Объявляет — Electra::FTimeValue Dur = Player->AdaptivePlayer->GetDuration();
3307         Если (Dur.IsValid())
3309           Вызывает Range.SetLowerBound(FTimespan(0))
3310           Вызывает Range.SetUpperBound(Dur.IsInfinity() ? FTimespan::MaxValue() : Dur.GetAsTimespan())
3313       Выходит из ближайшего цикла или switch — break;
3315     Ветка EMediaTimeRangeType::Current
3317       Объявляет — Electra::IAdaptiveStreamingPlayer::FPlaybackRange Current;
3318       Вызывает Player->AdaptivePlayer->GetPlaybackRange(Current)
3319       Если (Current.Start.IsSet() && Current.End.IsSet())
3321         Вызывает Range.SetLowerBound(Current.Start.GetValue().GetAsTimespan())
3322         Вызывает Range.SetUpperBound(Current.End.GetValue().GetAsTimespan())
3324       Иначе
3326         Возвращает GetPlaybackTimeRange(EMediaTimeRangeType::Absolute)
3328       Выходит из ближайшего цикла или switch — break;
3332 Возвращает Range
```

<a id="sym-440485"></a>

## FElectraPlayer::SetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3335 · function

```
bool FElectraPlayer::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

AST · строки 3335–3374

```
3337 Записывает в CurrentPlaybackRange значение InTimeRange
3338 Объявляет — auto Player = CurrentPlayer;
3339 Если (Player.IsValid())
3342   Объявляет — Electra::FTimeValue Dur = Player->AdaptivePlayer->GetDuration();
3343   Если (Dur.IsValid() && Dur.IsInfinity())
3345     Возвращает false
3347   Если (!CurrentPlaybackRange.IsEmpty())
3349     Объявляет — Electra::IAdaptiveStreamingPlayer::FPlaybackRange Range;
3350     Если (CurrentPlaybackRange.HasLowerBound())
3352       Записывает в Range.Start значение Electra::FTimeValue().SetFromTimespan(CurrentPlaybackRange.GetLowerBoundValue())
3354     Если (CurrentPlaybackRange.HasUpperBound())
3356       Записывает в Range.End значение Electra::FTimeValue().SetFromTimespan(CurrentPlaybackRange.GetUpperBoundValue())
3358     Вызывает Player->AdaptivePlayer->SetPlaybackRange(Range)
3359     Если (Range.Start.IsSet() && Range.End.IsSet())
3361       Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaControls::SetPlaybackTimeRange(%#.4f - %#.4f)", PlayerUniqueID, Range.Start.GetValue().GetAsSeconds(), Range.End.GetValue().GetAsSeconds())
3363     Иначе
3363       Если (Range.Start.IsSet())
3365         Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaControls::SetPlaybackTimeRange(%#.4f - n/a)", PlayerUniqueID, Range.Start.GetValue().GetAsSeconds())
3367       Иначе
3367         Если (Range.End.IsSet())
3369           Вызывает UE_LOGF(LogElectraPlayer, Verbose, "[%u] IMediaControls::SetPlaybackTimeRange(n/a - %#.4f)", PlayerUniqueID, Range.End.GetValue().GetAsSeconds())
3373 Возвращает true
```

<a id="sym-440486"></a>

## FElectraPlayer::GetAudioTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3376 · function

```
bool FElectraPlayer::GetAudioTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

AST · строки 3376–3392

```
3378 Если (InTrackIndex >= 0 && InTrackIndex < NumTracksAudio && InFormatIndex == 0)
3380   Объявляет — TSharedPtr<Electra::FTrackMetadata, ESPMode::ThreadSafe> Meta = GetTrackStreamMetadata(EMediaTrackType::Audio, InTrackIndex);
3381   Если (Meta.IsValid())
3383     Объявляет — const Electra::FStreamCodecInformation& ci = Meta->HighestBandwidthCodec;
3384     Записывает в OutFormat.BitsPerSample значение 16
3385     Записывает в OutFormat.NumChannels значение (uint32)ci.GetNumberOfChannels()
3386     Записывает в OutFormat.SampleRate значение (uint32)ci.GetSamplingRate()
3387     Записывает в OutFormat.TypeName значение ci.GetHumanReadableCodecName()
3388     Возвращает true
3391 Возвращает false
```

<a id="sym-440487"></a>

## FElectraPlayer::GetNumTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3394 · function

```
int32 FElectraPlayer::GetNumTracks(EMediaTrackType InTrackType) const
```

AST · строки 3394–3409

```
3396 Если (InTrackType == EMediaTrackType::Audio)
3398   Возвращает NumTracksAudio
3400 Иначе
3400   Если (InTrackType == EMediaTrackType::Video)
3402     Возвращает NumTracksVideo
3404   Иначе
3404     Если (InTrackType == EMediaTrackType::Subtitle)
3406       Возвращает NumTracksSubtitle
3408 Возвращает 0
```

<a id="sym-440488"></a>

## FElectraPlayer::GetNumTrackFormats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3411 · function

```
int32 FElectraPlayer::GetNumTrackFormats(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 3411–3421

```
3414 Если ((InTrackType == EMediaTrackType::Video && NumTracksVideo != 0) || (InTrackType == EMediaTrackType::Audio && NumTracksAudio != 0) || (InTrackType == EMediaTrackType::Subtitle && NumTracksSubtitle != 0))
3418   Возвращает 1
3420 Возвращает 0
```

<a id="sym-440489"></a>

## FElectraPlayer::GetSelectedTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3423 · function

```
int32 FElectraPlayer::GetSelectedTrack(EMediaTrackType InTrackType) const
```

AST · строки 3423–3483

```
3435 Объявляет — auto CheckAndReselectTrack = [this](Electra::EStreamType InStreamType, bool& InOutDirtyFlag, int32& InOutSelectedIndex, int32 InNumTracks) -> int32 { if (InOutDirtyFlag) { if (InNumTracks == 0) { InOutSelectedIndex = -1; } else { auto Player = CurrentPlayer; if (Player.IsValid()) { if (Player->AdaptivePlayer->IsTrackDeselected(InStreamType)) { InOutSelectedIndex = -1; InOutDirtyFlag = false; } else { Electra::FStreamSelectionAttributes Attributes; Player->AdaptivePlayer->GetSelectedTrackAttributes(Attributes, InStreamType); if (Attributes.OverrideIndex.IsSet()) { InOutSelectedIndex = Attributes.OverrideIndex.GetValue(); InOutDirtyFlag = false; } } } } } return InOutSelectedIndex; };
3470 Если (InTrackType == EMediaTrackType::Video)
3472   Возвращает CheckAndReselectTrack(Electra::EStreamType::Video, bVideoTrackIndexDirty, SelectedVideoTrackIndex, NumTracksVideo)
3474 Иначе
3474   Если (InTrackType == EMediaTrackType::Audio)
3476     Возвращает CheckAndReselectTrack(Electra::EStreamType::Audio, bAudioTrackIndexDirty, SelectedAudioTrackIndex, NumTracksAudio)
3478   Иначе
3478     Если (InTrackType == EMediaTrackType::Subtitle)
3480       Возвращает CheckAndReselectTrack(Electra::EStreamType::Subtitle, bSubtitleTrackIndexDirty, SelectedSubtitleTrackIndex, NumTracksSubtitle)
3482 Возвращает -1
```

<a id="sym-440490"></a>

## FElectraPlayer::GetSelectedTrack::__anond08278a90402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3436 · function

```
int32 FElectraPlayer::GetSelectedTrack::__anond08278a90402(Electra::EStreamType InStreamType, bool& InOutDirtyFlag, int32& InOutSelectedIndex, int32 InNumTracks)
```

Лямбда AST · строки 3436–3467

```
3435 Захват лямбды — [this]
3437 Если (InOutDirtyFlag)
3439   Если (InNumTracks == 0)
3441     Записывает в InOutSelectedIndex значение -1
3443   Иначе
3445     Объявляет — auto Player = CurrentPlayer;
3446     Если (Player.IsValid())
3448       Если (Player->AdaptivePlayer->IsTrackDeselected(InStreamType))
3450         Записывает в InOutSelectedIndex значение -1
3451         Записывает в InOutDirtyFlag значение false
3453       Иначе
3455         Объявляет — Electra::FStreamSelectionAttributes Attributes;
3456         Вызывает Player->AdaptivePlayer->GetSelectedTrackAttributes(Attributes, InStreamType)
3457         Если (Attributes.OverrideIndex.IsSet())
3459           Записывает в InOutSelectedIndex значение Attributes.OverrideIndex.GetValue()
3460           Записывает в InOutDirtyFlag значение false
3466 Возвращает InOutSelectedIndex
```

<a id="sym-440491"></a>

## FElectraPlayer::GetTrackDisplayName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3485 · function

```
FText FElectraPlayer::GetTrackDisplayName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 3485–3521

```
3487 Объявляет — TSharedPtr<Electra::FTrackMetadata, ESPMode::ThreadSafe> Meta = GetTrackStreamMetadata(InTrackType, InTrackIndex);
3488 Если (Meta.IsValid())
3490   Если (InTrackType == EMediaTrackType::Video)
3492     Если (!Meta->Label.IsEmpty())
3494       Возвращает FText::FromString(Meta->Label)
3496     Возвращает FText::FromString(FString::Printf(TEXT("Video Track ID %s"), *Meta->ID))
3498   Иначе
3498     Если (InTrackType == EMediaTrackType::Audio)
3500       Если (!Meta->Label.IsEmpty())
3502         Возвращает FText::FromString(Meta->Label)
3504       Возвращает FText::FromString(FString::Printf(TEXT("Audio Track ID %s"), *Meta->ID))
3506     Иначе
3506       Если (InTrackType == EMediaTrackType::Subtitle)
3508         Объявляет — FString Name;
3509         Если (!Meta->Label.IsEmpty())
3511           Записывает в Name значение FString::Printf(TEXT("%s (%s)"), *Meta->Label, *Meta->HighestBandwidthCodec.GetCodecSpecifierRFC6381())
3513         Иначе
3515           Записывает в Name значение FString::Printf(TEXT("Subtitle Track ID %s (%s)"), *Meta->ID, *Meta->HighestBandwidthCodec.GetCodecSpecifierRFC6381())
3517         Возвращает FText::FromString(Name)
3520 Возвращает FText()
```

<a id="sym-440492"></a>

## FElectraPlayer::GetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3523 · function

```
int32 FElectraPlayer::GetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 3523–3533

```
3525 Если ((InTrackType == EMediaTrackType::Audio && NumTracksAudio > 0) || (InTrackType == EMediaTrackType::Video && NumTracksVideo > 0) || (InTrackType == EMediaTrackType::Subtitle && NumTracksSubtitle > 0))
3530   Возвращает 0
3532 Возвращает -1
```

<a id="sym-440493"></a>

## FElectraPlayer::GetTrackLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3535 · function

```
FString FElectraPlayer::GetTrackLanguage(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 3535–3551

```
3537 Объявляет — TSharedPtr<Electra::FTrackMetadata, ESPMode::ThreadSafe> Meta = GetTrackStreamMetadata(InTrackType, InTrackIndex);
3538 Если (Meta.IsValid())
3540   Если (InTrackType == EMediaTrackType::Audio)
3543     Возвращает Meta->LanguageTagRFC5646.Get(true, false, true, false, false, false)
3545   Иначе
3547     Возвращает Meta->LanguageTagRFC5646.Get(true, true, true, false, false, false)
3550 Возвращает FString()
```

<a id="sym-440494"></a>

## FElectraPlayer::GetTrackName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3553 · function

```
FString FElectraPlayer::GetTrackName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3553–3556

```
3555 Возвращает FString()
```

<a id="sym-440495"></a>

## FElectraPlayer::GetVideoTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3558 · function

```
bool FElectraPlayer::GetVideoTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST · строки 3558–3585

```
3560 Если (InTrackIndex >= 0 && InTrackIndex < NumTracksVideo && InFormatIndex == 0)
3562   Объявляет — TSharedPtr<Electra::FTrackMetadata, ESPMode::ThreadSafe> Meta = GetTrackStreamMetadata(EMediaTrackType::Video, InTrackIndex);
3563   Если (Meta.IsValid())
3565     Объявляет — const Electra::FStreamCodecInformation& ci = Meta->HighestBandwidthCodec;
3566     Записывает в OutFormat.Dim.X значение ci.GetResolution().Width
3567     Записывает в OutFormat.Dim.Y значение ci.GetResolution().Height
3569     Записывает в OutFormat.FrameRate значение 0.0f
3570     Если (ci.GetFrameRate().IsValid())
3572       Записывает в OutFormat.FrameRate значение (float)ci.GetFrameRate().GetAsDouble()
3574     Иначе
3576       Объявляет — FScopeLock lock(&VideoFormatLock);
3577       Записывает в OutFormat.FrameRate значение CurrentlyActiveVideoStreamFormat.FrameRate
3579     Записывает в OutFormat.FrameRates значение TRange<float>{ OutFormat.FrameRate }
3580     Записывает в OutFormat.TypeName значение ci.GetHumanReadableCodecName()
3581     Возвращает true
3584 Возвращает false
```

<a id="sym-440496"></a>

## FElectraPlayer::GetTrackDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3587 · function

```
TOptional<FTimespan> FElectraPlayer::GetTrackDuration(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 3587–3591

```
3589 Объявляет — TSharedPtr<Electra::FTrackMetadata, ESPMode::ThreadSafe> Meta = GetTrackStreamMetadata(InTrackType, InTrackIndex);
3590 Возвращает Meta.IsValid() ? Meta->Duration : TOptional<FTimespan>()
```

<a id="sym-440497"></a>

## FElectraPlayer::SelectTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3619 · function

```
bool FElectraPlayer::SelectTrack(EMediaTrackType InTrackType,int32 InTrackIndex)
```

AST · строки 3619–3691

```
3621 Объявляет — auto PerformSelection = [this, InTrackType, InTrackIndex](int32& OutSelectedTrackIndex, Electra::FStreamSelectionAttributes& OutSelectionAttributes) -> bool { Electra::EStreamType StreamType = InTrackType == EMediaTrackType::Video ? Electra::EStreamType::Video : InTrackType == EMediaTrackType::Audio ? Electra::EStreamType::Audio : InTrackType == EMediaTrackType::Subtitle ? Electra::EStreamType::Subtitle : Electra::EStreamType::Unsupported; // Select a track or deselect? if (InTrackIndex >= 0) { // Check if the track index exists by checking the presence of the track metadata. // If for some reason the index is not valid the selection will not be changed. TSharedPtr<Electra::FTrackMetadata, ESPMode::ThreadSafe> Meta = GetTrackStreamMetadata(InTrackType, InTrackIndex); if (Meta.IsValid()) { // Switch only when the track index has changed. if (GetSelectedTrack(InTrackType) != InTrackIndex) { Electra::FStreamSelectionAttributes TrackAttributes; TrackAttributes.OverrideIndex = InTrackIndex; OutSelectionAttributes.OverrideIndex = InTrackIndex; if (!Meta->Kind.IsEmpty()) { TrackAttributes.Kind = Meta->Kind; OutSelectionAttributes.Kind = Meta->Kind; } TrackAttributes.Language_RFC4647 = Meta->LanguageTagRFC5646.Get(true, true, true, false, false, false); OutSelectionAttributes.Language_RFC4647 = TrackAttributes.Language_RFC4647; TrackAttributes.Codec = Meta->HighestBandwidthCodec.GetCodecName(); OutSelectionAttributes.Codec = Meta->HighestBandwidthCodec.GetCodecName(); TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> Player = CurrentPlayer; if (Player.IsValid() && Player->AdaptivePlayer.IsValid()) { Player->AdaptivePlayer->SelectTrackByAttributes(StreamType, TrackAttributes); } OutSelectedTrackIndex = InTrackIndex; } return true; } } else { // Deselect track. OutSelectionAttributes.OverrideIndex = -1; OutSelectedTrackIndex = -1; TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> Player = CurrentPlayer; if (Player.IsValid() && Player->AdaptivePlayer.IsValid()) { Player->AdaptivePlayer->DeselectTrack(StreamType); } return true; } return false; };
3678 Если (InTrackType == EMediaTrackType::Video)
3680   Возвращает PerformSelection(SelectedVideoTrackIndex, PlaystartOptions.InitialVideoTrackAttributes)
3682 Иначе
3682   Если (InTrackType == EMediaTrackType::Audio)
3684     Возвращает PerformSelection(SelectedAudioTrackIndex, PlaystartOptions.InitialAudioTrackAttributes)
3686   Иначе
3686     Если (InTrackType == EMediaTrackType::Subtitle)
3688       Возвращает PerformSelection(SelectedSubtitleTrackIndex, PlaystartOptions.InitialSubtitleTrackAttributes)
3690 Возвращает false
```

<a id="sym-440498"></a>

## FElectraPlayer::SelectTrack::__anond08278a90502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3622 · function

```
bool FElectraPlayer::SelectTrack::__anond08278a90502(int32& OutSelectedTrackIndex, Electra::FStreamSelectionAttributes& OutSelectionAttributes)
```

Лямбда AST · строки 3622–3676

```
3621 Захват лямбды — [this, InTrackType, InTrackIndex]
3623 Объявляет — Electra::EStreamType StreamType = InTrackType == EMediaTrackType::Video ? Electra::EStreamType::Video : InTrackType == EMediaTrackType::Audio ? Electra::EStreamType::Audio : InTrackType == EMediaTrackType::Subtitle ? Electra::EStreamType::Subtitle : Electra::EStreamType::Unsupported;
3628 Если (InTrackIndex >= 0)
3632   Объявляет — TSharedPtr<Electra::FTrackMetadata, ESPMode::ThreadSafe> Meta = GetTrackStreamMetadata(InTrackType, InTrackIndex);
3633   Если (Meta.IsValid())
3636     Если (GetSelectedTrack(InTrackType) != InTrackIndex)
3638       Объявляет — Electra::FStreamSelectionAttributes TrackAttributes;
3639       Записывает в TrackAttributes.OverrideIndex значение InTrackIndex
3641       Записывает в OutSelectionAttributes.OverrideIndex значение InTrackIndex
3642       Если (!Meta->Kind.IsEmpty())
3644         Записывает в TrackAttributes.Kind значение Meta->Kind
3645         Записывает в OutSelectionAttributes.Kind значение Meta->Kind
3647       Записывает в TrackAttributes.Language_RFC4647 значение Meta->LanguageTagRFC5646.Get(true, true, true, false, false, false)
3648       Записывает в OutSelectionAttributes.Language_RFC4647 значение TrackAttributes.Language_RFC4647
3649       Записывает в TrackAttributes.Codec значение Meta->HighestBandwidthCodec.GetCodecName()
3650       Записывает в OutSelectionAttributes.Codec значение Meta->HighestBandwidthCodec.GetCodecName()
3652       Объявляет — TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> Player = CurrentPlayer;
3653       Если (Player.IsValid() && Player->AdaptivePlayer.IsValid())
3655         Вызывает Player->AdaptivePlayer->SelectTrackByAttributes(StreamType, TrackAttributes)
3658       Записывает в OutSelectedTrackIndex значение InTrackIndex
3660     Возвращает true
3663 Иначе
3666   Записывает в OutSelectionAttributes.OverrideIndex значение -1
3667   Записывает в OutSelectedTrackIndex значение -1
3668   Объявляет — TSharedPtr<FInternalPlayerImpl, ESPMode::ThreadSafe> Player = CurrentPlayer;
3669   Если (Player.IsValid() && Player->AdaptivePlayer.IsValid())
3671     Вызывает Player->AdaptivePlayer->DeselectTrack(StreamType)
3673   Возвращает true
3675 Возвращает false
```

<a id="sym-440499"></a>

## FElectraPlayer::SetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3693 · function

```
bool FElectraPlayer::SetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex,int32 InFormatIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3693–3696

```
3695 Возвращает false
```

<a id="sym-440500"></a>

## FElectraPlayer::SetVideoTrackFrameRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3698 · function

```
bool FElectraPlayer::SetVideoTrackFrameRate(int32 InTrackIndex,int32 InFormatIndex,float InFrameRate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3698–3701

```
3700 Возвращает false
```

<a id="sym-440501"></a>

## FElectraPlayer::ReportOpenSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3703 · function

```
void FElectraPlayer::ReportOpenSource(const FString & InURL)
```

AST · строки 3703–3706

```
3705 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_OpenSource>(InURL))
```

<a id="sym-440502"></a>

## FElectraPlayer::ReportReceivedMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3708 · function

```
void FElectraPlayer::ReportReceivedMainPlaylist(const FString & InEffectiveURL)
```

AST · строки 3708–3711

```
3710 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_ReceivedMainPlaylist>(InEffectiveURL))
```

<a id="sym-440503"></a>

## FElectraPlayer::ReportReceivedPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3713 · function

```
void FElectraPlayer::ReportReceivedPlaylists()
```

AST · строки 3713–3716

```
3715 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEventBase>(FPlayerMetricEventBase::EType::ReceivedPlaylists))
```

<a id="sym-440504"></a>

## FElectraPlayer::ReportTracksChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3718 · function

```
void FElectraPlayer::ReportTracksChanged()
```

AST · строки 3718–3721

```
3720 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEventBase>(FPlayerMetricEventBase::EType::TracksChanged))
```

<a id="sym-440505"></a>

## FElectraPlayer::ReportPlaylistDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3723 · function

```
void FElectraPlayer::ReportPlaylistDownload(const Metrics::FPlaylistDownloadStats & InPlaylistDownloadStats)
```

AST · строки 3723–3726

```
3725 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_PlaylistDownload>(InPlaylistDownloadStats))
```

<a id="sym-440506"></a>

## FElectraPlayer::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3728 · function

```
void FElectraPlayer::ReportBufferingStart(Metrics::EBufferingReason InBufferingReason)
```

AST · строки 3728–3731

```
3730 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_BufferingStart>(InBufferingReason))
```

<a id="sym-440507"></a>

## FElectraPlayer::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3733 · function

```
void FElectraPlayer::ReportBufferingEnd(Metrics::EBufferingReason InBufferingReason)
```

AST · строки 3733–3736

```
3735 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_BufferingEnd>(InBufferingReason))
```

<a id="sym-440508"></a>

## FElectraPlayer::ReportBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3738 · function

```
void FElectraPlayer::ReportBandwidth(int64 InEffectiveBps,int64 InThroughputBps,double InLatencyInSeconds)
```

AST · строки 3738–3741

```
3740 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_Bandwidth>(InEffectiveBps, InThroughputBps, InLatencyInSeconds))
```

<a id="sym-440509"></a>

## FElectraPlayer::ReportBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3743 · function

```
void FElectraPlayer::ReportBufferUtilization(const Metrics::FBufferStats & InBufferStats)
```

AST · строки 3743–3746

```
3745 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_BufferUtilization>(InBufferStats))
```

<a id="sym-440510"></a>

## FElectraPlayer::ReportSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3748 · function

```
void FElectraPlayer::ReportSegmentDownload(const Metrics::FSegmentDownloadStats & InSegmentDownloadStats)
```

AST · строки 3748–3751

```
3750 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_SegmentDownload>(InSegmentDownloadStats))
```

<a id="sym-440511"></a>

## FElectraPlayer::ReportLicenseKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3753 · function

```
void FElectraPlayer::ReportLicenseKey(const Metrics::FLicenseKeyStats & InLicenseKeyStats)
```

AST · строки 3753–3756

```
3755 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_LicenseKey>(InLicenseKeyStats))
```

<a id="sym-440512"></a>

## FElectraPlayer::ReportDataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3758 · function

```
void FElectraPlayer::ReportDataAvailabilityChange(const Metrics::FDataAvailabilityChange & InDataAvailability)
```

AST · строки 3758–3761

```
3760 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_DataAvailabilityChange>(InDataAvailability))
```

<a id="sym-440513"></a>

## FElectraPlayer::ReportVideoQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3763 · function

```
void FElectraPlayer::ReportVideoQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

AST · строки 3763–3766

```
3765 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_VideoQualityChange>(InNewBitrate, InPreviousBitrate, bInIsDrasticDownswitch))
```

<a id="sym-440514"></a>

## FElectraPlayer::ReportAudioQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3768 · function

```
void FElectraPlayer::ReportAudioQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

AST · строки 3768–3771

```
3770 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_AudioQualityChange>(InNewBitrate, InPreviousBitrate, bInIsDrasticDownswitch))
```

<a id="sym-440515"></a>

## FElectraPlayer::ReportDecodingFormatChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3773 · function

```
void FElectraPlayer::ReportDecodingFormatChange(const FStreamCodecInformation & InNewDecodingFormat)
```

AST · строки 3773–3776

```
3775 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_CodecFormatChange>(InNewDecodingFormat))
```

<a id="sym-440516"></a>

## FElectraPlayer::ReportPrerollStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3778 · function

```
void FElectraPlayer::ReportPrerollStart()
```

AST · строки 3778–3781

```
3780 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEventBase>(FPlayerMetricEventBase::EType::PrerollStart))
```

<a id="sym-440517"></a>

## FElectraPlayer::ReportPrerollEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3783 · function

```
void FElectraPlayer::ReportPrerollEnd()
```

AST · строки 3783–3786

```
3785 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEventBase>(FPlayerMetricEventBase::EType::PrerollEnd))
```

<a id="sym-440518"></a>

## FElectraPlayer::ReportPlaybackStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3788 · function

```
void FElectraPlayer::ReportPlaybackStart()
```

AST · строки 3788–3791

```
3790 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEventBase>(FPlayerMetricEventBase::EType::PlaybackStart))
```

<a id="sym-440519"></a>

## FElectraPlayer::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3793 · function

```
void FElectraPlayer::ReportPlaybackPaused()
```

AST · строки 3793–3796

```
3795 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEventBase>(FPlayerMetricEventBase::EType::PlaybackPaused))
```

<a id="sym-440520"></a>

## FElectraPlayer::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3798 · function

```
void FElectraPlayer::ReportPlaybackResumed()
```

AST · строки 3798–3801

```
3800 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEventBase>(FPlayerMetricEventBase::EType::PlaybackResumed))
```

<a id="sym-440521"></a>

## FElectraPlayer::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3803 · function

```
void FElectraPlayer::ReportPlaybackEnded()
```

AST · строки 3803–3806

```
3805 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEventBase>(FPlayerMetricEventBase::EType::PlaybackEnded))
```

<a id="sym-440522"></a>

## FElectraPlayer::ReportJumpInPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3808 · function

```
void FElectraPlayer::ReportJumpInPlayPosition(const FTimeValue & InToNewTime,const FTimeValue & InFromTime,Metrics::ETimeJumpReason InTimejumpReason)
```

AST · строки 3808–3811

```
3810 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_JumpInPlayPosition>(InToNewTime, InFromTime, InTimejumpReason))
```

<a id="sym-440523"></a>

## FElectraPlayer::ReportPlaybackStopped

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3813 · function

```
void FElectraPlayer::ReportPlaybackStopped()
```

AST · строки 3813–3816

```
3815 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEventBase>(FPlayerMetricEventBase::EType::PlaybackStopped))
```

<a id="sym-440524"></a>

## FElectraPlayer::ReportSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3818 · function

```
void FElectraPlayer::ReportSeekCompleted()
```

AST · строки 3818–3821

```
3820 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEventBase>(FPlayerMetricEventBase::EType::SeekCompleted))
```

<a id="sym-440525"></a>

## FElectraPlayer::ReportMediaMetadataChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3823 · function

```
void FElectraPlayer::ReportMediaMetadataChanged(TSharedPtrTS<Electra::FMetadataParser> InMetadata)
```

AST · строки 3823–3826

```
3825 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_MediaMetadataChange>(InMetadata))
```

<a id="sym-440526"></a>

## FElectraPlayer::ReportError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3828 · function

```
void FElectraPlayer::ReportError(const FString & InErrorReason)
```

AST · строки 3828–3831

```
3830 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_Error>(InErrorReason))
```

<a id="sym-440527"></a>

## FElectraPlayer::ReportLogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3833 · function

```
void FElectraPlayer::ReportLogMessage(IInfoLog::ELevel InLogLevel,const FString & InLogMessage,int64 InPlayerWallclockMilliseconds)
```

AST · строки 3833–3836

```
3835 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_LogMessage>(InLogLevel, InLogMessage, InPlayerWallclockMilliseconds))
```

<a id="sym-440528"></a>

## FElectraPlayer::ReportVideoFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3838 · function

```
void FElectraPlayer::ReportVideoFrameStats(const Metrics::FFrameStats & InFrameStats)
```

AST · строки 3838–3841

```
3840 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_DroppedFrame>(FPlayerMetricEventBase::EType::DroppedVideoFrame, InFrameStats))
```

<a id="sym-440529"></a>

## FElectraPlayer::ReportAudioFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3843 · function

```
void FElectraPlayer::ReportAudioFrameStats(const Metrics::FFrameStats & InFrameStats)
```

AST · строки 3843–3846

```
3845 Вызывает DeferredPlayerEvents.Enqueue(MakeSharedTS<FPlayerMetricEvent_DroppedFrame>(FPlayerMetricEventBase::EType::DroppedAudioFrame, InFrameStats))
```

<a id="sym-440530"></a>

## FElectraPlayerRuntimeFactory::CreatePlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.cpp, строка 3852 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FElectraPlayerRuntimeFactory::CreatePlayer(IMediaEventSink & InEventSink,FElectraPlayerSendAnalyticMetricsDelegate & InSendAnalyticMetricsDelegate,FElectraPlayerSendAnalyticMetricsPerMinuteDelegate & InSendAnalyticMetricsPerMinuteDelegate,FElectraPlayerReportVideoStreamingErrorDelegate & InReportVideoStreamingErrorDelegate,FElectraPlayerReportSubtitlesMetricsDelegate & InReportSubtitlesFileMetricsDelegate)
```

AST · строки 3852–3860

```
3858 Объявляет — TSharedPtr<FElectraPlayer, ESPMode::ThreadSafe> NewPlayer = MakeShared<FElectraPlayer, ESPMode::ThreadSafe>(InEventSink, InSendAnalyticMetricsDelegate, InSendAnalyticMetricsPerMinuteDelegate, InReportVideoStreamingErrorDelegate, InReportSubtitlesFileMetricsDelegate);
3859 Возвращает NewPlayer
```

<a id="sym-440531"></a>

## FElectraPlayer::FElectraPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 58 · prototype

```
FElectraPlayer::FElectraPlayer(IMediaEventSink & InEventSink,FElectraPlayerSendAnalyticMetricsDelegate & InSendAnalyticMetricsDelegate,FElectraPlayerSendAnalyticMetricsPerMinuteDelegate & InSendAnalyticMetricsPerMinuteDelegate,FElectraPlayerReportVideoStreamingErrorDelegate & InReportVideoStreamingErrorDelegate,FElectraPlayerReportSubtitlesMetricsDelegate & InReportSubtitlesFileMetricsDelegate)
```

[Разбор связанной реализации](symbols-0441.md#sym-440383)

<a id="sym-440532"></a>

## FElectraPlayer::~FElectraPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 63 · prototype

```
FElectraPlayer::~FElectraPlayer()
```

[Разбор связанной реализации](symbols-0441.md#sym-440385)

<a id="sym-440533"></a>

## FElectraPlayer::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 68 · prototype

```
void FElectraPlayer::Close()
```

[Разбор связанной реализации](symbols-0441.md#sym-440453)

Комментарий исходника

```
-------------------------------------------------------------------------
Methods from IMediaPlayer
```

<a id="sym-440534"></a>

## FElectraPlayer::GetCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 69 · function

```
IMediaCache & FElectraPlayer::GetCache()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 69–70

```
70 Возвращает *this
```

<a id="sym-440535"></a>

## FElectraPlayer::GetControls

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 71 · function

```
IMediaControls & FElectraPlayer::GetControls()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 71–72

```
72 Возвращает *this
```

<a id="sym-440536"></a>

## FElectraPlayer::GetInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 73 · prototype

```
FString FElectraPlayer::GetInfo() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440454)

<a id="sym-440537"></a>

## FElectraPlayer::GetPlayerPluginGUID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 74 · prototype

```
FGuid FElectraPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440455)

<a id="sym-440538"></a>

## FElectraPlayer::GetSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 75 · prototype

```
IMediaSamples & FElectraPlayer::GetSamples()
```

[Разбор связанной реализации](symbols-0441.md#sym-440456)

<a id="sym-440539"></a>

## FElectraPlayer::GetStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 76 · prototype

```
FString FElectraPlayer::GetStats() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440457)

<a id="sym-440540"></a>

## FElectraPlayer::GetTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 77 · function

```
IMediaTracks & FElectraPlayer::GetTracks()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 77–78

```
78 Возвращает *this
```

<a id="sym-440541"></a>

## FElectraPlayer::GetUrl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 79 · prototype

```
FString FElectraPlayer::GetUrl() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440458)

<a id="sym-440542"></a>

## FElectraPlayer::GetView

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 80 · function

```
IMediaView & FElectraPlayer::GetView()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 80–81

```
81 Возвращает *this
```

<a id="sym-440543"></a>

## FElectraPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 82 · prototype

```
bool FElectraPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions)
```

[Разбор связанной реализации](symbols-0441.md#sym-440459)

<a id="sym-440544"></a>

## FElectraPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 83 · prototype

```
bool FElectraPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive,const FString & InOriginalUrl,const IMediaOptions * InOptions)
```

[Разбор связанной реализации](symbols-0441.md#sym-440460)

<a id="sym-440545"></a>

## FElectraPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 84 · prototype

```
bool FElectraPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions,const FMediaPlayerOptions * InPlayerOptions)
```

[Разбор связанной реализации](symbols-0441.md#sym-440461)

<a id="sym-440546"></a>

## FElectraPlayer::GetMediaInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 85 · prototype

```
FVariant FElectraPlayer::GetMediaInfo(FName InInfoName) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440462)

<a id="sym-440547"></a>

## FElectraPlayer::GetMediaMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 86 · prototype

```
TSharedPtr<TMap<FString,TArray<TUniquePtr<IMediaMetadataItem>>>,ESPMode::ThreadSafe> FElectraPlayer::GetMediaMetadata() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440463)

<a id="sym-440548"></a>

## FElectraPlayer::SetGuid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 87 · prototype

```
void FElectraPlayer::SetGuid(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0441.md#sym-440464)

<a id="sym-440549"></a>

## FElectraPlayer::TickInput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 88 · prototype

```
void FElectraPlayer::TickInput(FTimespan InDeltaTime,FTimespan InTimecode)
```

[Разбор связанной реализации](symbols-0441.md#sym-440465)

<a id="sym-440550"></a>

## FElectraPlayer::FlushOnSeekStarted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 89 · prototype

```
bool FElectraPlayer::FlushOnSeekStarted() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440466)

<a id="sym-440551"></a>

## FElectraPlayer::FlushOnSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 90 · prototype

```
bool FElectraPlayer::FlushOnSeekCompleted() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440467)

<a id="sym-440552"></a>

## FElectraPlayer::GetPlayerFeatureFlag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 91 · prototype

```
bool FElectraPlayer::GetPlayerFeatureFlag(EFeatureFlag InFlag) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440468)

<a id="sym-440553"></a>

## FElectraPlayer::SetAsyncResourceReleaseNotification

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 92 · prototype

```
bool FElectraPlayer::SetAsyncResourceReleaseNotification(IAsyncResourceReleaseNotificationRef InAsyncDestructNotification)
```

[Разбор связанной реализации](symbols-0441.md#sym-440469)

<a id="sym-440554"></a>

## FElectraPlayer::GetNewResourcesOnOpen

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 93 · prototype

```
uint32 FElectraPlayer::GetNewResourcesOnOpen() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440470)

<a id="sym-440555"></a>

## FElectraPlayer::QueryCacheState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 98 · prototype

```
bool FElectraPlayer::QueryCacheState(EMediaCacheState InState,TRangeSet<FTimespan> & OutTimeRanges) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440471)

Комментарий исходника

```
-------------------------------------------------------------------------
Methods from IMediaCache
```

<a id="sym-440556"></a>

## FElectraPlayer::CanControl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 103 · prototype

```
bool FElectraPlayer::CanControl(EMediaControl InControl) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440473)

Комментарий исходника

```
-------------------------------------------------------------------------
Methods from IMediaControls
```

<a id="sym-440557"></a>

## FElectraPlayer::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 104 · prototype

```
FTimespan FElectraPlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440474)

<a id="sym-440558"></a>

## FElectraPlayer::GetRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 105 · prototype

```
float FElectraPlayer::GetRate() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440475)

<a id="sym-440559"></a>

## FElectraPlayer::GetState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 106 · prototype

```
EMediaState FElectraPlayer::GetState() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440476)

<a id="sym-440560"></a>

## FElectraPlayer::GetStatus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 107 · prototype

```
EMediaStatus FElectraPlayer::GetStatus() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440477)

<a id="sym-440561"></a>

## FElectraPlayer::GetSupportedRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 108 · prototype

```
TRangeSet<float> FElectraPlayer::GetSupportedRates(EMediaRateThinning InThinning) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440478)

<a id="sym-440562"></a>

## FElectraPlayer::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 109 · prototype

```
FTimespan FElectraPlayer::GetTime() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440479)

<a id="sym-440563"></a>

## FElectraPlayer::IsLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 110 · prototype

```
bool FElectraPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440480)

<a id="sym-440564"></a>

## FElectraPlayer::Seek

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 111 · function

```
bool FElectraPlayer::Seek(const FTimespan & InTime)
```

AST · строки 111–112

```
112 Вызывает check(!"You have to call the override with additional options!")
112 Возвращает false
```

<a id="sym-440565"></a>

## FElectraPlayer::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 113 · prototype

```
bool FElectraPlayer::SetLooping(bool bInLooping)
```

[Разбор связанной реализации](symbols-0441.md#sym-440481)

<a id="sym-440566"></a>

## FElectraPlayer::SetRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 114 · prototype

```
bool FElectraPlayer::SetRate(float InRate)
```

[Разбор связанной реализации](symbols-0441.md#sym-440482)

<a id="sym-440567"></a>

## FElectraPlayer::Seek

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 115 · prototype

```
bool FElectraPlayer::Seek(const FTimespan & InNewTime,const FMediaSeekParams & InAdditionalParams)
```

[Разбор связанной реализации](symbols-0441.md#sym-440483)

<a id="sym-440568"></a>

## FElectraPlayer::GetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 116 · prototype

```
TRange<FTimespan> FElectraPlayer::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440484)

<a id="sym-440569"></a>

## FElectraPlayer::SetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 117 · prototype

```
bool FElectraPlayer::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

[Разбор связанной реализации](symbols-0441.md#sym-440485)

<a id="sym-440570"></a>

## FElectraPlayer::GetAudioTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 122 · prototype

```
bool FElectraPlayer::GetAudioTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440486)

Комментарий исходника

```
-------------------------------------------------------------------------
Methods from IMediaTracks
```

<a id="sym-440571"></a>

## FElectraPlayer::GetNumTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 123 · prototype

```
int32 FElectraPlayer::GetNumTracks(EMediaTrackType InTrackType) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440487)

<a id="sym-440572"></a>

## FElectraPlayer::GetNumTrackFormats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 124 · prototype

```
int32 FElectraPlayer::GetNumTrackFormats(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440488)

<a id="sym-440573"></a>

## FElectraPlayer::GetSelectedTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 125 · prototype

```
int32 FElectraPlayer::GetSelectedTrack(EMediaTrackType InTrackType) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440489)

<a id="sym-440574"></a>

## FElectraPlayer::GetTrackDisplayName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 126 · prototype

```
FText FElectraPlayer::GetTrackDisplayName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440491)

<a id="sym-440575"></a>

## FElectraPlayer::GetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 127 · prototype

```
int32 FElectraPlayer::GetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440492)

<a id="sym-440576"></a>

## FElectraPlayer::GetTrackLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 128 · prototype

```
FString FElectraPlayer::GetTrackLanguage(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440493)

<a id="sym-440577"></a>

## FElectraPlayer::GetTrackName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 129 · prototype

```
FString FElectraPlayer::GetTrackName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440494)

<a id="sym-440578"></a>

## FElectraPlayer::GetVideoTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 130 · prototype

```
bool FElectraPlayer::GetVideoTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440495)

<a id="sym-440579"></a>

## FElectraPlayer::SelectTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 131 · prototype

```
bool FElectraPlayer::SelectTrack(EMediaTrackType InTrackType,int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0441.md#sym-440497)

<a id="sym-440580"></a>

## FElectraPlayer::SetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 132 · prototype

```
bool FElectraPlayer::SetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex,int32 InFormatIndex)
```

[Разбор связанной реализации](symbols-0441.md#sym-440499)

<a id="sym-440581"></a>

## FElectraPlayer::SetVideoTrackFrameRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 133 · prototype

```
bool FElectraPlayer::SetVideoTrackFrameRate(int32 InTrackIndex,int32 InFormatIndex,float InFrameRate)
```

[Разбор связанной реализации](symbols-0441.md#sym-440500)

<a id="sym-440582"></a>

## FElectraPlayer::GetTrackDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 134 · prototype

```
TOptional<FTimespan> FElectraPlayer::GetTrackDuration(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0441.md#sym-440496)

<a id="sym-440583"></a>

## FElectraPlayer::ReportOpenSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 139 · prototype

```
void FElectraPlayer::ReportOpenSource(const FString & InURL)
```

[Разбор связанной реализации](symbols-0441.md#sym-440501)

Комментарий исходника

```
-------------------------------------------------------------------------
Methods from IAdaptiveStreamingPlayerMetrics
```

<a id="sym-440584"></a>

## FElectraPlayer::ReportReceivedMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 140 · prototype

```
void FElectraPlayer::ReportReceivedMainPlaylist(const FString & InEffectiveURL)
```

[Разбор связанной реализации](symbols-0441.md#sym-440502)

<a id="sym-440585"></a>

## FElectraPlayer::ReportReceivedPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 141 · prototype

```
void FElectraPlayer::ReportReceivedPlaylists()
```

[Разбор связанной реализации](symbols-0441.md#sym-440503)

<a id="sym-440586"></a>

## FElectraPlayer::ReportTracksChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 142 · prototype

```
void FElectraPlayer::ReportTracksChanged()
```

[Разбор связанной реализации](symbols-0441.md#sym-440504)

<a id="sym-440587"></a>

## FElectraPlayer::ReportPlaylistDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 143 · prototype

```
void FElectraPlayer::ReportPlaylistDownload(const Metrics::FPlaylistDownloadStats & InPlaylistDownloadStats)
```

[Разбор связанной реализации](symbols-0441.md#sym-440505)

<a id="sym-440588"></a>

## FElectraPlayer::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 144 · prototype

```
void FElectraPlayer::ReportBufferingStart(Metrics::EBufferingReason InBufferingReason)
```

[Разбор связанной реализации](symbols-0441.md#sym-440506)

<a id="sym-440589"></a>

## FElectraPlayer::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 145 · prototype

```
void FElectraPlayer::ReportBufferingEnd(Metrics::EBufferingReason InBufferingReason)
```

[Разбор связанной реализации](symbols-0441.md#sym-440507)

<a id="sym-440590"></a>

## FElectraPlayer::ReportBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 146 · prototype

```
void FElectraPlayer::ReportBandwidth(int64 InEffectiveBps,int64 InThroughputBps,double InLatencyInSeconds)
```

[Разбор связанной реализации](symbols-0441.md#sym-440508)

<a id="sym-440591"></a>

## FElectraPlayer::ReportBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 147 · prototype

```
void FElectraPlayer::ReportBufferUtilization(const Metrics::FBufferStats & InBufferStats)
```

[Разбор связанной реализации](symbols-0441.md#sym-440509)

<a id="sym-440592"></a>

## FElectraPlayer::ReportSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 148 · prototype

```
void FElectraPlayer::ReportSegmentDownload(const Metrics::FSegmentDownloadStats & InSegmentDownloadStats)
```

[Разбор связанной реализации](symbols-0441.md#sym-440510)

<a id="sym-440593"></a>

## FElectraPlayer::ReportLicenseKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 149 · prototype

```
void FElectraPlayer::ReportLicenseKey(const Metrics::FLicenseKeyStats & InLicenseKeyStats)
```

[Разбор связанной реализации](symbols-0441.md#sym-440511)

<a id="sym-440594"></a>

## FElectraPlayer::ReportDataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 150 · prototype

```
void FElectraPlayer::ReportDataAvailabilityChange(const Metrics::FDataAvailabilityChange & InDataAvailability)
```

[Разбор связанной реализации](symbols-0441.md#sym-440512)

<a id="sym-440595"></a>

## FElectraPlayer::ReportVideoQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 151 · prototype

```
void FElectraPlayer::ReportVideoQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

[Разбор связанной реализации](symbols-0441.md#sym-440513)

<a id="sym-440596"></a>

## FElectraPlayer::ReportAudioQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 152 · prototype

```
void FElectraPlayer::ReportAudioQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

[Разбор связанной реализации](symbols-0441.md#sym-440514)

<a id="sym-440597"></a>

## FElectraPlayer::ReportDecodingFormatChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 153 · prototype

```
void FElectraPlayer::ReportDecodingFormatChange(const FStreamCodecInformation & InNewDecodingFormat)
```

[Разбор связанной реализации](symbols-0441.md#sym-440515)

<a id="sym-440598"></a>

## FElectraPlayer::ReportPrerollStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 154 · prototype

```
void FElectraPlayer::ReportPrerollStart()
```

[Разбор связанной реализации](symbols-0441.md#sym-440516)

<a id="sym-440599"></a>

## FElectraPlayer::ReportPrerollEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 155 · prototype

```
void FElectraPlayer::ReportPrerollEnd()
```

[Разбор связанной реализации](symbols-0441.md#sym-440517)

<a id="sym-440600"></a>

## FElectraPlayer::ReportPlaybackStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 156 · prototype

```
void FElectraPlayer::ReportPlaybackStart()
```

[Разбор связанной реализации](symbols-0441.md#sym-440518)

<a id="sym-440601"></a>

## FElectraPlayer::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 157 · prototype

```
void FElectraPlayer::ReportPlaybackPaused()
```

[Разбор связанной реализации](symbols-0441.md#sym-440519)

<a id="sym-440602"></a>

## FElectraPlayer::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 158 · prototype

```
void FElectraPlayer::ReportPlaybackResumed()
```

[Разбор связанной реализации](symbols-0441.md#sym-440520)

<a id="sym-440603"></a>

## FElectraPlayer::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 159 · prototype

```
void FElectraPlayer::ReportPlaybackEnded()
```

[Разбор связанной реализации](symbols-0441.md#sym-440521)

<a id="sym-440604"></a>

## FElectraPlayer::ReportJumpInPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 160 · prototype

```
void FElectraPlayer::ReportJumpInPlayPosition(const FTimeValue & InToNewTime,const FTimeValue & InFromTime,Metrics::ETimeJumpReason InTimejumpReason)
```

[Разбор связанной реализации](symbols-0441.md#sym-440522)

<a id="sym-440605"></a>

## FElectraPlayer::ReportPlaybackStopped

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 161 · prototype

```
void FElectraPlayer::ReportPlaybackStopped()
```

[Разбор связанной реализации](symbols-0441.md#sym-440523)

<a id="sym-440606"></a>

## FElectraPlayer::ReportSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 162 · prototype

```
void FElectraPlayer::ReportSeekCompleted()
```

[Разбор связанной реализации](symbols-0441.md#sym-440524)

<a id="sym-440607"></a>

## FElectraPlayer::ReportMediaMetadataChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 163 · prototype

```
void FElectraPlayer::ReportMediaMetadataChanged(TSharedPtrTS<Electra::FMetadataParser> InMetadata)
```

[Разбор связанной реализации](symbols-0441.md#sym-440525)

<a id="sym-440608"></a>

## FElectraPlayer::ReportError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 164 · prototype

```
void FElectraPlayer::ReportError(const FString & InErrorReason)
```

[Разбор связанной реализации](symbols-0441.md#sym-440526)

<a id="sym-440609"></a>

## FElectraPlayer::ReportLogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 165 · prototype

```
void FElectraPlayer::ReportLogMessage(IInfoLog::ELevel InLogLevel,const FString & InLogMessage,int64 InPlayerWallclockMilliseconds)
```

[Разбор связанной реализации](symbols-0441.md#sym-440527)

<a id="sym-440610"></a>

## FElectraPlayer::ReportVideoFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 166 · prototype

```
void FElectraPlayer::ReportVideoFrameStats(const Metrics::FFrameStats & InFrameStats)
```

[Разбор связанной реализации](symbols-0441.md#sym-440528)

<a id="sym-440611"></a>

## FElectraPlayer::ReportAudioFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 167 · prototype

```
void FElectraPlayer::ReportAudioFrameStats(const Metrics::FFrameStats & InFrameStats)
```

[Разбор связанной реализации](symbols-0441.md#sym-440529)

<a id="sym-440612"></a>

## FElectraPlayer::PlatformSuspendOrResumeDecoders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 173 · prototype

```
void FElectraPlayer::PlatformSuspendOrResumeDecoders(bool bInSuspend,const Electra::FParamDict & InOptions)
```

Комментарий исходника

```
-------------------------------------------------------------------------
Implementation methods
```

<a id="sym-440613"></a>

## FElectraPlayer::SendAnalyticMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 175 · prototype

```
void FElectraPlayer::SendAnalyticMetrics(const TSharedPtr<IAnalyticsProviderET> & InAnalyticsProvider,const FGuid & InPlayerGuid)
```

[Разбор связанной реализации](symbols-0441.md#sym-440435)

<a id="sym-440614"></a>

## FElectraPlayer::SendAnalyticMetricsPerMinute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 176 · prototype

```
void FElectraPlayer::SendAnalyticMetricsPerMinute(const TSharedPtr<IAnalyticsProviderET> & InAnalyticsProvider)
```

[Разбор связанной реализации](symbols-0441.md#sym-440436)

<a id="sym-440615"></a>

## FElectraPlayer::SendPendingAnalyticMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 177 · prototype

```
void FElectraPlayer::SendPendingAnalyticMetrics(const TSharedPtr<IAnalyticsProviderET> & InAnalyticsProvider)
```

[Разбор связанной реализации](symbols-0441.md#sym-440437)

<a id="sym-440616"></a>

## FElectraPlayer::ReportVideoStreamingError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 178 · prototype

```
void FElectraPlayer::ReportVideoStreamingError(const FGuid & InPlayerGuid,const FString & InLastError)
```

[Разбор связанной реализации](symbols-0441.md#sym-440438)

<a id="sym-440617"></a>

## FElectraPlayer::ReportSubtitlesMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 179 · prototype

```
void FElectraPlayer::ReportSubtitlesMetrics(const FGuid & InPlayerGuid,const FString & InURL,double InResponseTime,const FString & InLastError)
```

[Разбор связанной реализации](symbols-0441.md#sym-440439)

<a id="sym-440618"></a>

## FElectraPlayer::ClearToDefaultState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 183 · prototype

```
void FElectraPlayer::ClearToDefaultState()
```

[Разбор связанной реализации](symbols-0441.md#sym-440386)

<a id="sym-440619"></a>

## FElectraPlayer::SendMediaSinkEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 184 · prototype

```
void FElectraPlayer::SendMediaSinkEvent(EMediaEvent InEventToSend)
```

[Разбор связанной реализации](symbols-0441.md#sym-440387)

<a id="sym-440620"></a>

## FElectraPlayer::OpenInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 185 · prototype

```
bool FElectraPlayer::OpenInternal(const FString & InUrl,const IMediaOptions * InOptions,const FMediaPlayerOptions * InPlayerOptions)
```

[Разбор связанной реализации](symbols-0441.md#sym-440388)

<a id="sym-440621"></a>

## FElectraPlayer::CloseInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 186 · prototype

```
void FElectraPlayer::CloseInternal()
```

[Разбор связанной реализации](symbols-0441.md#sym-440389)

<a id="sym-440622"></a>

## FElectraPlayer::TickInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 187 · prototype

```
void FElectraPlayer::TickInternal(FTimespan InDeltaTime,FTimespan InTimecode)
```

[Разбор связанной реализации](symbols-0441.md#sym-440397)

<a id="sym-440623"></a>

## FElectraPlayer::TriggerFirstSeekIfNecessary

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 188 · prototype

```
void FElectraPlayer::TriggerFirstSeekIfNecessary()
```

[Разбор связанной реализации](symbols-0441.md#sym-440399)

<a id="sym-440624"></a>

## FElectraPlayer::CalculateTargetSeekTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 189 · prototype

```
void FElectraPlayer::CalculateTargetSeekTime(FTimespan & OutTargetTime,const FTimespan & InTime)
```

[Разбор связанной реализации](symbols-0441.md#sym-440400)

<a id="sym-440625"></a>

## FElectraPlayer::IsLive

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 190 · prototype

```
bool FElectraPlayer::IsLive()
```

[Разбор связанной реализации](symbols-0441.md#sym-440398)

<a id="sym-440626"></a>

## FElectraPlayer::GetTrackStreamMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 191 · prototype

```
TSharedPtr<FTrackMetadata,ESPMode::ThreadSafe> FElectraPlayer::GetTrackStreamMetadata(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-440627"></a>

## FElectraPlayer::AddCommonAnalyticsAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 192 · prototype

```
void FElectraPlayer::AddCommonAnalyticsAttributes(TArray<FAnalyticsEventAttribute> & InOutParamArray)
```

[Разбор связанной реализации](symbols-0441.md#sym-440446)

<a id="sym-440628"></a>

## FElectraPlayer::CreateAnalyticsEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 193 · prototype

```
TSharedPtr<FAnalyticsEvent> FElectraPlayer::CreateAnalyticsEvent(FString InEventName)
```

Реализация для этой записи пока не установлена.

<a id="sym-440629"></a>

## FElectraPlayer::EnqueueAnalyticsEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 194 · prototype

```
void FElectraPlayer::EnqueueAnalyticsEvent(TSharedPtr<FAnalyticsEvent> InAnalyticEvent)
```

[Разбор связанной реализации](symbols-0441.md#sym-440448)

<a id="sym-440630"></a>

## FElectraPlayer::UpdateAnalyticsCustomValues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 195 · prototype

```
void FElectraPlayer::UpdateAnalyticsCustomValues()
```

[Разбор связанной реализации](symbols-0441.md#sym-440447)

<a id="sym-440631"></a>

## FElectraPlayer::UpdatePlayEndStatistics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 196 · prototype

```
void FElectraPlayer::UpdatePlayEndStatistics()
```

[Разбор связанной реализации](symbols-0441.md#sym-440433)

<a id="sym-440632"></a>

## FElectraPlayer::LogStatistics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 197 · prototype

```
void FElectraPlayer::LogStatistics()
```

[Разбор связанной реализации](symbols-0441.md#sym-440434)

<a id="sym-440633"></a>

## FElectraPlayer::OnMediaPlayerEventReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 198 · prototype

```
void FElectraPlayer::OnMediaPlayerEventReceived(TSharedPtr<IAdaptiveStreamingPlayerAEMSEvent,ESPMode::ThreadSafe> InEvent,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-440634"></a>

## FElectraPlayer::HandleDeferredPlayerEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 199 · prototype

```
void FElectraPlayer::HandleDeferredPlayerEvents()
```

[Разбор связанной реализации](symbols-0441.md#sym-440402)

<a id="sym-440635"></a>

## FElectraPlayer::HandlePlayerEventOpenSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 200 · prototype

```
void FElectraPlayer::HandlePlayerEventOpenSource(const FString & InURL)
```

[Разбор связанной реализации](symbols-0441.md#sym-440403)

<a id="sym-440636"></a>

## FElectraPlayer::HandlePlayerEventReceivedMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 201 · prototype

```
void FElectraPlayer::HandlePlayerEventReceivedMainPlaylist(const FString & InEffectiveURL)
```

[Разбор связанной реализации](symbols-0441.md#sym-440404)

<a id="sym-440637"></a>

## FElectraPlayer::HandlePlayerEventReceivedPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 202 · prototype

```
void FElectraPlayer::HandlePlayerEventReceivedPlaylists()
```

[Разбор связанной реализации](symbols-0441.md#sym-440405)

<a id="sym-440638"></a>

## FElectraPlayer::HandlePlayerEventTracksChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 203 · prototype

```
void FElectraPlayer::HandlePlayerEventTracksChanged()
```

[Разбор связанной реализации](symbols-0441.md#sym-440406)

<a id="sym-440639"></a>

## FElectraPlayer::HandlePlayerEventPlaylistDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 204 · prototype

```
void FElectraPlayer::HandlePlayerEventPlaylistDownload(const Metrics::FPlaylistDownloadStats & InPlaylistDownloadStats)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1133](symbols-0441.md#sym-440402)

<a id="sym-440640"></a>

## FElectraPlayer::HandlePlayerEventBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 205 · prototype

```
void FElectraPlayer::HandlePlayerEventBufferingStart(Metrics::EBufferingReason InBufferingReason)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1139](symbols-0441.md#sym-440402)

<a id="sym-440641"></a>

## FElectraPlayer::HandlePlayerEventBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 206 · prototype

```
void FElectraPlayer::HandlePlayerEventBufferingEnd(Metrics::EBufferingReason InBufferingReason)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1145](symbols-0441.md#sym-440402)

<a id="sym-440642"></a>

## FElectraPlayer::HandlePlayerEventBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 207 · prototype

```
void FElectraPlayer::HandlePlayerEventBandwidth(int64 InEffectiveBps,int64 InThroughputBps,double InLatencyInSeconds)
```

[Разбор связанной реализации](symbols-0441.md#sym-440412)

<a id="sym-440643"></a>

## FElectraPlayer::HandlePlayerEventBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 208 · prototype

```
void FElectraPlayer::HandlePlayerEventBufferUtilization(const Metrics::FBufferStats & InBufferStats)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1157](symbols-0441.md#sym-440402)

<a id="sym-440644"></a>

## FElectraPlayer::HandlePlayerEventSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 209 · prototype

```
void FElectraPlayer::HandlePlayerEventSegmentDownload(const Metrics::FSegmentDownloadStats & InSegmentDownloadStats)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1163](symbols-0441.md#sym-440402)

<a id="sym-440645"></a>

## FElectraPlayer::HandlePlayerEventLicenseKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 210 · prototype

```
void FElectraPlayer::HandlePlayerEventLicenseKey(const Metrics::FLicenseKeyStats & InLicenseKeyStats)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1169](symbols-0441.md#sym-440402)

<a id="sym-440646"></a>

## FElectraPlayer::HandlePlayerEventDataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 211 · prototype

```
void FElectraPlayer::HandlePlayerEventDataAvailabilityChange(const Metrics::FDataAvailabilityChange & InDataAvailability)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1175](symbols-0441.md#sym-440402)

<a id="sym-440647"></a>

## FElectraPlayer::HandlePlayerEventVideoQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 212 · prototype

```
void FElectraPlayer::HandlePlayerEventVideoQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

[Разбор связанной реализации](symbols-0441.md#sym-440415)

<a id="sym-440648"></a>

## FElectraPlayer::HandlePlayerEventAudioQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 213 · prototype

```
void FElectraPlayer::HandlePlayerEventAudioQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

[Разбор связанной реализации](symbols-0441.md#sym-440416)

<a id="sym-440649"></a>

## FElectraPlayer::HandlePlayerEventCodecFormatChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 214 · prototype

```
void FElectraPlayer::HandlePlayerEventCodecFormatChange(const Electra::FStreamCodecInformation & InNewDecodingFormat)
```

[Разбор связанной реализации](symbols-0441.md#sym-440417)

<a id="sym-440650"></a>

## FElectraPlayer::HandlePlayerEventPrerollStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 215 · prototype

```
void FElectraPlayer::HandlePlayerEventPrerollStart()
```

[Разбор связанной реализации](symbols-0441.md#sym-440418)

<a id="sym-440651"></a>

## FElectraPlayer::HandlePlayerEventPrerollEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 216 · prototype

```
void FElectraPlayer::HandlePlayerEventPrerollEnd()
```

[Разбор связанной реализации](symbols-0441.md#sym-440419)

<a id="sym-440652"></a>

## FElectraPlayer::HandlePlayerEventPlaybackStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 217 · prototype

```
void FElectraPlayer::HandlePlayerEventPlaybackStart()
```

[Разбор связанной реализации](symbols-0441.md#sym-440420)

<a id="sym-440653"></a>

## FElectraPlayer::HandlePlayerEventPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 218 · prototype

```
void FElectraPlayer::HandlePlayerEventPlaybackPaused()
```

[Разбор связанной реализации](symbols-0441.md#sym-440421)

<a id="sym-440654"></a>

## FElectraPlayer::HandlePlayerEventPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 219 · prototype

```
void FElectraPlayer::HandlePlayerEventPlaybackResumed()
```

[Разбор связанной реализации](symbols-0441.md#sym-440422)

<a id="sym-440655"></a>

## FElectraPlayer::HandlePlayerEventPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 220 · prototype

```
void FElectraPlayer::HandlePlayerEventPlaybackEnded()
```

[Разбор связанной реализации](symbols-0441.md#sym-440423)

<a id="sym-440656"></a>

## FElectraPlayer::HandlePlayerEventJumpInPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 221 · prototype

```
void FElectraPlayer::HandlePlayerEventJumpInPlayPosition(const FTimeValue & InToNewTime,const FTimeValue & InFromTime,Metrics::ETimeJumpReason InTimejumpReason)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1229](symbols-0441.md#sym-440402)

<a id="sym-440657"></a>

## FElectraPlayer::HandlePlayerEventPlaybackStopped

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 222 · prototype

```
void FElectraPlayer::HandlePlayerEventPlaybackStopped()
```

[Разбор связанной реализации](symbols-0441.md#sym-440425)

<a id="sym-440658"></a>

## FElectraPlayer::HandlePlayerEventSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 223 · prototype

```
void FElectraPlayer::HandlePlayerEventSeekCompleted()
```

[Разбор связанной реализации](symbols-0441.md#sym-440426)

<a id="sym-440659"></a>

## FElectraPlayer::HandlePlayerMediaMetadataChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 224 · prototype

```
void FElectraPlayer::HandlePlayerMediaMetadataChanged(const TSharedPtrTS<Electra::FMetadataParser> & InMetadata)
```

[Разбор связанной реализации](symbols-0441.md#sym-440427)

<a id="sym-440660"></a>

## FElectraPlayer::HandlePlayerEventError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 225 · prototype

```
void FElectraPlayer::HandlePlayerEventError(const FString & InErrorReason)
```

[Разбор связанной реализации](symbols-0441.md#sym-440428)

<a id="sym-440661"></a>

## FElectraPlayer::HandlePlayerEventLogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 226 · prototype

```
void FElectraPlayer::HandlePlayerEventLogMessage(IInfoLog::ELevel InLogLevel,const FString & InLogMessage,int64 InPlayerWallclockMilliseconds)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0441.md#sym-440402)

<a id="sym-440662"></a>

## FElectraPlayer::HandlePlayerEventDroppedVideoFrame

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 227 · prototype

```
void FElectraPlayer::HandlePlayerEventDroppedVideoFrame(const Metrics::FFrameStats & InFrameStats)
```

[Разбор связанной реализации](symbols-0441.md#sym-440430)

<a id="sym-440663"></a>

## FElectraPlayer::HandlePlayerEventDroppedAudioFrame

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 228 · prototype

```
void FElectraPlayer::HandlePlayerEventDroppedAudioFrame(const Metrics::FFrameStats & InFrameStats)
```

[Разбор связанной реализации](symbols-0441.md#sym-440431)

<a id="sym-440664"></a>

## FElectraPlayer::MediaStateOnPreparingFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 229 · prototype

```
void FElectraPlayer::MediaStateOnPreparingFinished()
```

[Разбор связанной реализации](symbols-0441.md#sym-440440)

<a id="sym-440665"></a>

## FElectraPlayer::MediaStateOnPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 230 · prototype

```
bool FElectraPlayer::MediaStateOnPlay()
```

[Разбор связанной реализации](symbols-0441.md#sym-440441)

<a id="sym-440666"></a>

## FElectraPlayer::MediaStateOnPause

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 231 · prototype

```
bool FElectraPlayer::MediaStateOnPause()
```

[Разбор связанной реализации](symbols-0441.md#sym-440442)

<a id="sym-440667"></a>

## FElectraPlayer::MediaStateOnEndReached

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 232 · prototype

```
void FElectraPlayer::MediaStateOnEndReached()
```

[Разбор связанной реализации](symbols-0441.md#sym-440443)

<a id="sym-440668"></a>

## FElectraPlayer::MediaStateOnSeekFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 233 · prototype

```
void FElectraPlayer::MediaStateOnSeekFinished()
```

[Разбор связанной реализации](symbols-0441.md#sym-440444)

<a id="sym-440669"></a>

## FElectraPlayer::DECLARE_DELEGATE_TwoParams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 237 · prototype

```
FElectraPlayer::DECLARE_DELEGATE_TwoParams(FOnMediaPlayerEventReceivedDelegate,TSharedPtrTS<IAdaptiveStreamingPlayerAEMSEvent>,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode)
```

Явное объявление · строки 237–237

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMediaPlayerEventReceivedDelegate,TSharedPtrTS<IAdaptiveStreamingPlayerAEMSEvent>,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-440670"></a>

## FElectraPlayer::FAEMSEventReceiver::~FAEMSEventReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 241 · prototype

```
FElectraPlayer::FAEMSEventReceiver::~FAEMSEventReceiver()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440671"></a>

## FElectraPlayer::FAEMSEventReceiver::GetEventReceivedDelegate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 242 · function

```
FOnMediaPlayerEventReceivedDelegate & FElectraPlayer::FAEMSEventReceiver::GetEventReceivedDelegate()
```

Границы Ctags · строки 242–243

```
243 Возвращает EventReceivedDelegate
```

<a id="sym-440672"></a>

## FElectraPlayer::FAEMSEventReceiver::OnMediaPlayerEventReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 245 · function

```
void FElectraPlayer::FAEMSEventReceiver::OnMediaPlayerEventReceived(TSharedPtrTS<IAdaptiveStreamingPlayerAEMSEvent> InEvent,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

Передаёт управление EventReceivedDelegate.ExecuteIfBound с аргументами InEvent, InDispatchMode. Сам вызов записан как отдельная инструкция.

AST · строки 245–246

```
246 Вызывает EventReceivedDelegate.ExecuteIfBound(InEvent, InDispatchMode)
```

<a id="sym-440673"></a>

## FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::FAdaptiveStreamingPlayerResourceProvider

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 253 · function

```
FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::FAdaptiveStreamingPlayerResourceProvider(TWeakPtr<IElectraSafeMediaOptionInterface,ESPMode::ThreadSafe> InOptionInterface)
```

AST · строки 253–254

```
254 Записывает в OptionInterface значение MoveTemp(InOptionInterface)
```

<a id="sym-440674"></a>

## FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::~FAdaptiveStreamingPlayerResourceProvider

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 255 · prototype

```
FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::~FAdaptiveStreamingPlayerResourceProvider()
```

Явное объявление · строки 255–255

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440675"></a>

## FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ProvideStaticPlaybackDataForURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 257 · prototype

```
void FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ProvideStaticPlaybackDataForURL(TSharedPtr<IAdaptiveStreamingPlayerResourceRequest,ESPMode::ThreadSafe> InOutRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-440676"></a>

## FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ProcessPendingStaticResourceRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 259 · prototype

```
void FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ProcessPendingStaticResourceRequests()
```

[Разбор связанной реализации](symbols-0441.md#sym-440450)

<a id="sym-440677"></a>

## FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ClearPendingRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 260 · prototype

```
void FElectraPlayer::FAdaptiveStreamingPlayerResourceProvider::ClearPendingRequests()
```

[Разбор связанной реализации](symbols-0441.md#sym-440451)

<a id="sym-440678"></a>

## FElectraPlayer::FInternalPlayerImpl::DoCloseAsync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 273 · prototype

```
void FElectraPlayer::FInternalPlayerImpl::DoCloseAsync(TSharedPtr<FInternalPlayerImpl,ESPMode::ThreadSafe> && InPlayer,uint32 InPlayerID,TSharedPtr<IAsyncResourceReleaseNotification,ESPMode::ThreadSafe> InAsyncResourceReleaseNotification,bool bReleasePools,int64 TexturePoolDecoderID)
```

[Разбор связанной реализации](symbols-0441.md#sym-440390)

<a id="sym-440679"></a>

## FElectraPlayer::FPlaystartOptions::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 278 · function

```
void FElectraPlayer::FPlaystartOptions::Reset()
```

AST · строки 278–287

```
280 Вызывает TimeOffset.Reset()
281 Вызывает InitialVideoTrackAttributes.Reset()
282 Вызывает InitialAudioTrackAttributes.Reset()
283 Вызывает InitialSubtitleTrackAttributes.Reset()
284 Вызывает MaxVerticalStreamResolution.Reset()
285 Вызывает MaxBandwidthForStreaming.Reset()
286 Записывает в bDoNotPreload значение false
```

<a id="sym-440680"></a>

## FElectraPlayer::FVideoStreamFormat::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 299 · function

```
void FElectraPlayer::FVideoStreamFormat::Reset()
```

AST · строки 299–304

```
301 Записывает в Resolution значение FIntPoint::ZeroValue
302 Записывает в FrameRate значение 0.0
303 Записывает в Bitrate значение 0
```

<a id="sym-440681"></a>

## FElectraPlayer::FPlayerState::FPlayerState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 312 · function

```
FElectraPlayer::FPlayerState::FPlayerState()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 312–313

```
313 Вызывает Reset()
```

<a id="sym-440682"></a>

## FElectraPlayer::FPlayerState::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 319 · function

```
void FElectraPlayer::FPlayerState::Reset()
```

AST · строки 319–325

```
321 Вызывает IntendedPlayRate.Reset()
322 Записывает в CurrentPlayRate значение 0.0f
323 Записывает в State значение EMediaState::Closed
324 Записывает в Status значение EMediaStatus::None
```

<a id="sym-440683"></a>

## FElectraPlayer::FPlayerState::GetRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 327 · prototype

```
float FElectraPlayer::FPlayerState::GetRate() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440392)

<a id="sym-440684"></a>

## FElectraPlayer::FPlayerState::GetState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 328 · prototype

```
EMediaState FElectraPlayer::FPlayerState::GetState() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440393)

<a id="sym-440685"></a>

## FElectraPlayer::FPlayerState::GetStatus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 329 · prototype

```
EMediaStatus FElectraPlayer::FPlayerState::GetStatus() const
```

[Разбор связанной реализации](symbols-0441.md#sym-440394)

<a id="sym-440686"></a>

## FElectraPlayer::FPlayerState::SetIntendedPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 330 · prototype

```
void FElectraPlayer::FPlayerState::SetIntendedPlayRate(float InIntendedRate)
```

[Разбор связанной реализации](symbols-0441.md#sym-440395)

<a id="sym-440687"></a>

## FElectraPlayer::FPlayerState::SetPlayRateFromPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 331 · prototype

```
void FElectraPlayer::FPlayerState::SetPlayRateFromPlayer(float InCurrentPlayerPlayRate)
```

[Разбор связанной реализации](symbols-0441.md#sym-440396)

<a id="sym-440688"></a>

## FElectraPlayer::FPlayerMetricEventBase::FPlayerMetricEventBase

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 369 · function

```
FElectraPlayer::FPlayerMetricEventBase::FPlayerMetricEventBase(EType InType)
```

AST · строки 369–369

```
369 Инициализирует — : Type(InType)
369 Пустое тело функции.
```

<a id="sym-440689"></a>

## FElectraPlayer::FPlayerMetricEventBase::~FPlayerMetricEventBase

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 370 · prototype

```
FElectraPlayer::FPlayerMetricEventBase::~FPlayerMetricEventBase()
```

Явное объявление · строки 370–370

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440690"></a>

## FElectraPlayer::FPlayerMetricEvent_OpenSource::FPlayerMetricEvent_OpenSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 375 · function

```
FElectraPlayer::FPlayerMetricEvent_OpenSource::FPlayerMetricEvent_OpenSource(const FString & InURL)
```

AST · строки 375–375

```
375 Инициализирует — : FPlayerMetricEventBase(EType::OpenSource), URL(InURL)
375 Пустое тело функции.
```

<a id="sym-440691"></a>

## FElectraPlayer::FPlayerMetricEvent_ReceivedMainPlaylist::FPlayerMetricEvent_ReceivedMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 380 · function

```
FElectraPlayer::FPlayerMetricEvent_ReceivedMainPlaylist::FPlayerMetricEvent_ReceivedMainPlaylist(const FString & InEffectiveURL)
```

AST · строки 380–380

```
380 Инициализирует — : FPlayerMetricEventBase(EType::ReceivedMainPlaylist), EffectiveURL(InEffectiveURL)
380 Пустое тело функции.
```

<a id="sym-440692"></a>

## FElectraPlayer::FPlayerMetricEvent_PlaylistDownload::FPlayerMetricEvent_PlaylistDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 385 · function

```
FElectraPlayer::FPlayerMetricEvent_PlaylistDownload::FPlayerMetricEvent_PlaylistDownload(const Metrics::FPlaylistDownloadStats & InPlaylistDownloadStats)
```

AST · строки 385–385

```
385 Инициализирует — : FPlayerMetricEventBase(EType::PlaylistDownload), PlaylistDownloadStats(InPlaylistDownloadStats)
385 Пустое тело функции.
```

<a id="sym-440693"></a>

## FElectraPlayer::FPlayerMetricEvent_BufferingStart::FPlayerMetricEvent_BufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 390 · function

```
FElectraPlayer::FPlayerMetricEvent_BufferingStart::FPlayerMetricEvent_BufferingStart(Metrics::EBufferingReason InBufferingReason)
```

AST · строки 390–390

```
390 Инициализирует — : FPlayerMetricEventBase(EType::BufferingStart), BufferingReason(InBufferingReason)
390 Пустое тело функции.
```

<a id="sym-440694"></a>

## FElectraPlayer::FPlayerMetricEvent_BufferingEnd::FPlayerMetricEvent_BufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 395 · function

```
FElectraPlayer::FPlayerMetricEvent_BufferingEnd::FPlayerMetricEvent_BufferingEnd(Metrics::EBufferingReason InBufferingReason)
```

AST · строки 395–395

```
395 Инициализирует — : FPlayerMetricEventBase(EType::BufferingEnd), BufferingReason(InBufferingReason)
395 Пустое тело функции.
```

<a id="sym-440695"></a>

## FElectraPlayer::FPlayerMetricEvent_Bandwidth::FPlayerMetricEvent_Bandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 400 · function

```
FElectraPlayer::FPlayerMetricEvent_Bandwidth::FPlayerMetricEvent_Bandwidth(int64 InEffectiveBps,int64 InThroughputBps,double InLatencyInSeconds)
```

AST · строки 400–400

```
400 Инициализирует — : FPlayerMetricEventBase(EType::Bandwidth), EffectiveBps(InEffectiveBps), ThroughputBps(InThroughputBps), LatencyInSeconds(InLatencyInSeconds)
400 Пустое тело функции.
```

<a id="sym-440696"></a>

## FElectraPlayer::FPlayerMetricEvent_BufferUtilization::FPlayerMetricEvent_BufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 407 · function

```
FElectraPlayer::FPlayerMetricEvent_BufferUtilization::FPlayerMetricEvent_BufferUtilization(const Metrics::FBufferStats & InBufferStats)
```

AST · строки 407–407

```
407 Инициализирует — : FPlayerMetricEventBase(EType::BufferUtilization), BufferStats(InBufferStats)
407 Пустое тело функции.
```

<a id="sym-440697"></a>

## FElectraPlayer::FPlayerMetricEvent_SegmentDownload::FPlayerMetricEvent_SegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 412 · function

```
FElectraPlayer::FPlayerMetricEvent_SegmentDownload::FPlayerMetricEvent_SegmentDownload(const Metrics::FSegmentDownloadStats & InSegmentDownloadStats)
```

AST · строки 412–412

```
412 Инициализирует — : FPlayerMetricEventBase(EType::SegmentDownload), SegmentDownloadStats(InSegmentDownloadStats)
412 Пустое тело функции.
```

<a id="sym-440698"></a>

## FElectraPlayer::FPlayerMetricEvent_LicenseKey::FPlayerMetricEvent_LicenseKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 417 · function

```
FElectraPlayer::FPlayerMetricEvent_LicenseKey::FPlayerMetricEvent_LicenseKey(const Metrics::FLicenseKeyStats & InLicenseKeyStats)
```

AST · строки 417–417

```
417 Инициализирует — : FPlayerMetricEventBase(EType::LicenseKey), LicenseKeyStats(InLicenseKeyStats)
417 Пустое тело функции.
```

<a id="sym-440699"></a>

## FElectraPlayer::FPlayerMetricEvent_DataAvailabilityChange::FPlayerMetricEvent_DataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 422 · function

```
FElectraPlayer::FPlayerMetricEvent_DataAvailabilityChange::FPlayerMetricEvent_DataAvailabilityChange(const Metrics::FDataAvailabilityChange & InDataAvailability)
```

AST · строки 422–422

```
422 Инициализирует — : FPlayerMetricEventBase(EType::DataAvailabilityChange), DataAvailability(InDataAvailability)
422 Пустое тело функции.
```

<a id="sym-440700"></a>

## FElectraPlayer::FPlayerMetricEvent_VideoQualityChange::FPlayerMetricEvent_VideoQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 427 · function

```
FElectraPlayer::FPlayerMetricEvent_VideoQualityChange::FPlayerMetricEvent_VideoQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

AST · строки 427–427

```
427 Инициализирует — : FPlayerMetricEventBase(EType::VideoQualityChange), NewBitrate(InNewBitrate), PreviousBitrate(InPreviousBitrate), bIsDrasticDownswitch(bInIsDrasticDownswitch)
427 Пустое тело функции.
```

<a id="sym-440701"></a>

## FElectraPlayer::FPlayerMetricEvent_AudioQualityChange::FPlayerMetricEvent_AudioQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 434 · function

```
FElectraPlayer::FPlayerMetricEvent_AudioQualityChange::FPlayerMetricEvent_AudioQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

AST · строки 434–434

```
434 Инициализирует — : FPlayerMetricEventBase(EType::AudioQualityChange), NewBitrate(InNewBitrate), PreviousBitrate(InPreviousBitrate), bIsDrasticDownswitch(bInIsDrasticDownswitch)
434 Пустое тело функции.
```

<a id="sym-440702"></a>

## FElectraPlayer::FPlayerMetricEvent_CodecFormatChange::FPlayerMetricEvent_CodecFormatChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 441 · function

```
FElectraPlayer::FPlayerMetricEvent_CodecFormatChange::FPlayerMetricEvent_CodecFormatChange(const FStreamCodecInformation & InNewDecodingFormat)
```

AST · строки 441–441

```
441 Инициализирует — : FPlayerMetricEventBase(EType::CodecFormatChange), NewDecodingFormat(InNewDecodingFormat)
441 Пустое тело функции.
```

<a id="sym-440703"></a>

## FElectraPlayer::FPlayerMetricEvent_JumpInPlayPosition::FPlayerMetricEvent_JumpInPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 446 · function

```
FElectraPlayer::FPlayerMetricEvent_JumpInPlayPosition::FPlayerMetricEvent_JumpInPlayPosition(const FTimeValue & InToNewTime,const FTimeValue & InFromTime,Metrics::ETimeJumpReason InTimejumpReason)
```

AST · строки 446–446

```
446 Инициализирует — : FPlayerMetricEventBase(EType::JumpInPlayPosition), ToNewTime(InToNewTime), FromTime(InFromTime), TimejumpReason(InTimejumpReason)
446 Пустое тело функции.
```

<a id="sym-440704"></a>

## FElectraPlayer::FPlayerMetricEvent_MediaMetadataChange::FPlayerMetricEvent_MediaMetadataChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 453 · function

```
FElectraPlayer::FPlayerMetricEvent_MediaMetadataChange::FPlayerMetricEvent_MediaMetadataChange(const TSharedPtrTS<Electra::FMetadataParser> & InMetadata)
```

AST · строки 453–453

```
453 Инициализирует — : FPlayerMetricEventBase(EType::MediaMetadataChanged), NewMetadata(InMetadata)
453 Пустое тело функции.
```

<a id="sym-440705"></a>

## FElectraPlayer::FPlayerMetricEvent_Error::FPlayerMetricEvent_Error

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 458 · function

```
FElectraPlayer::FPlayerMetricEvent_Error::FPlayerMetricEvent_Error(const FString & InErrorReason)
```

AST · строки 458–458

```
458 Инициализирует — : FPlayerMetricEventBase(EType::Error), ErrorReason(InErrorReason)
458 Пустое тело функции.
```

<a id="sym-440706"></a>

## FElectraPlayer::FPlayerMetricEvent_LogMessage::FPlayerMetricEvent_LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 463 · function

```
FElectraPlayer::FPlayerMetricEvent_LogMessage::FPlayerMetricEvent_LogMessage(IInfoLog::ELevel InLogLevel,const FString & InLogMessage,int64 InPlayerWallclockMilliseconds)
```

AST · строки 463–463

```
463 Инициализирует — : FPlayerMetricEventBase(EType::LogMessage), LogLevel(InLogLevel), LogMessage(InLogMessage), PlayerWallclockMilliseconds(InPlayerWallclockMilliseconds)
463 Пустое тело функции.
```

<a id="sym-440707"></a>

## FElectraPlayer::FPlayerMetricEvent_DroppedFrame::FPlayerMetricEvent_DroppedFrame

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 470 · function

```
FElectraPlayer::FPlayerMetricEvent_DroppedFrame::FPlayerMetricEvent_DroppedFrame(EType InType,const Metrics::FFrameStats & InFrameStats)
```

AST · строки 470–470

```
470 Инициализирует — : FPlayerMetricEventBase(InType), FrameStats(InFrameStats)
470 Пустое тело функции.
```

<a id="sym-440708"></a>

## FElectraPlayer::FAverageValue::FAverageValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 486 · function

```
FElectraPlayer::FAverageValue::FAverageValue()
```

AST · строки 486–491

```
487 Инициализирует — : Samples(nullptr) , NumSamples(0) , MaxSamples(0)
490 Пустое тело функции.
```

<a id="sym-440709"></a>

## FElectraPlayer::FAverageValue::~FAverageValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 492 · function

```
FElectraPlayer::FAverageValue::~FAverageValue()
```

AST · строки 492–495

```
494 Операция — delete[] Samples
```

<a id="sym-440710"></a>

## FElectraPlayer::FAverageValue::SetNumSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 496 · function

```
void FElectraPlayer::FAverageValue::SetNumSamples(int32 InMaxSamples)
```

AST · строки 496–503

```
498 Вызывает check(InMaxSamples > 0)
499 Операция — delete[] Samples
500 Записывает в NumSamples значение 0
501 Записывает в MaxSamples значение InMaxSamples
502 Записывает в Samples значение new double[MaxSamples]
```

<a id="sym-440711"></a>

## FElectraPlayer::FAverageValue::AddValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 504 · function

```
void FElectraPlayer::FAverageValue::AddValue(double Value)
```

AST · строки 504–508

```
506 Записывает в Samples[NumSamples % MaxSamples] значение Value
507 Операция — ++NumSamples
```

<a id="sym-440712"></a>

## FElectraPlayer::FAverageValue::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 509 · function

```
void FElectraPlayer::FAverageValue::Reset()
```

Выполняет присваивание NumSamples из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 509–512

```
511 Записывает в NumSamples значение 0
```

<a id="sym-440713"></a>

## FElectraPlayer::FAverageValue::GetAverage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 513 · function

```
double FElectraPlayer::FAverageValue::GetAverage() const
```

AST · строки 513–527

```
515 Объявляет — double Avg = 0.0;
516 Если (NumSamples > 0)
518   Объявляет — double Sum = 0.0;
519   Объявляет — int32 Last = NumSamples <= MaxSamples ? NumSamples : MaxSamples;
520   Цикл — for (int32 i = 0; i < Last; ++i)
522     Обновляет Sum операцией += с Samples[i]
524   Записывает в Avg значение Sum / Last
526 Возвращает Avg
```

<a id="sym-440714"></a>

## FElectraPlayer::FStatistics::FBandwidth::FBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 538 · function

```
FElectraPlayer::FStatistics::FBandwidth::FBandwidth()
```

AST · строки 538–543

```
540 Вызывает Bandwidth.SetNumSamples(3)
541 Вызывает Latency.SetNumSamples(3)
542 Вызывает Reset()
```

<a id="sym-440715"></a>

## FElectraPlayer::FStatistics::FBandwidth::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 544 · function

```
void FElectraPlayer::FStatistics::FBandwidth::Reset()
```

AST · строки 544–548

```
546 Вызывает Bandwidth.Reset()
547 Вызывает Latency.Reset()
```

<a id="sym-440716"></a>

## FElectraPlayer::FStatistics::FBandwidth::AddSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 549 · function

```
void FElectraPlayer::FStatistics::FBandwidth::AddSample(double InBytesPerSecond,double InLatency)
```

AST · строки 549–553

```
551 Вызывает Bandwidth.AddValue(InBytesPerSecond)
552 Вызывает Latency.AddValue(InLatency)
```

<a id="sym-440717"></a>

## FElectraPlayer::FStatistics::FBandwidth::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 554 · function

```
double FElectraPlayer::FStatistics::FBandwidth::GetAverageBandwidth() const
```

Возвращает результат Bandwidth.GetAverage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает Bandwidth.GetAverage()
```

<a id="sym-440718"></a>

## FElectraPlayer::FStatistics::FBandwidth::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 558 · function

```
double FElectraPlayer::FStatistics::FBandwidth::GetAverageLatency() const
```

Возвращает результат Latency.GetAverage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает Latency.GetAverage()
```

<a id="sym-440719"></a>

## FElectraPlayer::FStatistics::FStatistics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 570 · function

```
FElectraPlayer::FStatistics::FStatistics()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 570–573

```
572 Вызывает Reset()
```

<a id="sym-440720"></a>

## FElectraPlayer::FStatistics::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 574 · function

```
void FElectraPlayer::FStatistics::Reset()
```

AST · строки 574–635

```
576 Вызывает InitialURL.Empty()
577 Вызывает CurrentlyActivePlaylistURL.Empty()
578 Вызывает LastError.Empty()
579 Записывает в LastState значение "Empty"
580 Записывает в TimeAtOpen значение -1.0
581 Записывает в TimeToLoadMainPlaylist значение -1.0
582 Записывает в TimeToLoadStreamPlaylists значение -1.0
583 Записывает в InitialBufferingDuration значение -1.0
584 Записывает в InitialVideoStreamBitrate значение 0
585 Записывает в InitialAudioStreamBitrate значение 0
586 Записывает в TimeAtPrerollBegin значение -1.0
587 Записывает в TimeForInitialPreroll значение -1.0
588 Записывает в NumTimesRebuffered значение 0
589 Записывает в NumTimesForwarded значение 0
590 Записывает в NumTimesRewound значение 0
591 Записывает в NumTimesLooped значение 0
592 Записывает в TimeAtBufferingBegin значение 0.0
593 Записывает в TotalRebufferingDuration значение 0.0
594 Записывает в LongestRebufferingDuration значение 0.0
595 Записывает в PlayPosAtStart значение -1.0
596 Записывает в PlayPosAtEnd значение -1.0
597 Записывает в NumVideoQualityUpswitches значение 0
598 Записывает в NumVideoQualityDownswitches значение 0
599 Записывает в NumVideoQualityDrasticDownswitches значение 0
600 Записывает в NumAudioQualityUpswitches значение 0
601 Записывает в NumAudioQualityDownswitches значение 0
602 Записывает в NumAudioQualityDrasticDownswitches значение 0
603 Записывает в NumVideoDatabytesStreamed значение 0
604 Записывает в NumAudioDatabytesStreamed значение 0
605 Записывает в NumSegmentDownloadsAborted значение 0
606 Записывает в CurrentlyActiveResolutionWidth значение 0
607 Записывает в CurrentlyActiveResolutionHeight значение 0
608 Вызывает VideoSegmentBitratesStreamed.Empty()
609 Вызывает AudioSegmentBitratesStreamed.Empty()
610 Вызывает VideoQualityPercentages.Empty()
611 Вызывает AudioQualityPercentages.Empty()
612 Записывает в NumVideoSegmentsStreamed значение 0
613 Записывает в NumAudioSegmentsStreamed значение 0
614 Вызывает InitialBufferingBandwidth.Reset()
615 Записывает в bIsInitiallyDownloading значение false
616 Записывает в bDidPlaybackEnd значение false
617 Вызывает MediaTimelineAtStart.Reset()
618 Вызывает MediaTimelineAtEnd.Reset()
619 Записывает в MediaDuration значение 0.0
620 Вызывает MessageHistoryBuffer.Empty()
621 Записывает в NumErr404 значение 0
622 Записывает в NumErr4xx значение 0
623 Записывает в NumErr5xx значение 0
624 Записывает в NumErrTimeouts значение 0
625 Записывает в NumErrConnDrops значение 0
626 Записывает в NumErrOther значение 0
627 Записывает в NumTotalAddedVideoFrames значение 0
628 Записывает в NumTotalDroppedVideoFrames значение 0
629 Записывает в AvgVideoDropsPerInterval значение 0
630 Записывает в MinVideoDropsPerInterval значение 0
631 Записывает в MaxVideoDropsPerInterval значение 0
632 Записывает в VideoDropIntervalMs значение 0
633 Записывает в VideoNumIntervals значение 0
634 Записывает в VideoNumIntervalsWithDrops значение 0
```

<a id="sym-440721"></a>

## FElectraPlayer::FStatistics::AddMessageToHistory

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayer.h, строка 636 · prototype

```
void FElectraPlayer::FStatistics::AddMessageToHistory(FString InMessage)
```

[Разбор связанной реализации](symbols-0441.md#sym-440432)

<a id="sym-440722"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayerRuntimeModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraPlayer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-440723"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayerRuntimeModule.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraPlayerStats)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-440724"></a>

## FElectraPlayerRuntimeModule::IsInitialized

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayerRuntimeModule.cpp, строка 26 · function

```
bool FElectraPlayerRuntimeModule::IsInitialized() const
```

AST · строки 26–29

```
28 Возвращает bInitialized
```

<a id="sym-440725"></a>

## FElectraPlayerRuntimeModule::StartupModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayerRuntimeModule.cpp, строка 31 · function

```
void FElectraPlayerRuntimeModule::StartupModule()
```

AST · строки 31–56

```
33 Вызывает LLM_SCOPE_BYNAME(TEXT("StartupModule"))
34 Вызывает check(!bInitialized)
37 Объявляет — Electra::Configuration ElectraConfig;
38 Объявляет — FString AnalyticsEventsFromIni;
39 Если (GConfig->GetString(TEXT("ElectraPlayer"), TEXT("AnalyticsEvents"), AnalyticsEventsFromIni, GEngineIni))
42   Объявляет — TArray<FString> EnabledAnalyticsEvents;
43   Вызывает AnalyticsEventsFromIni.ParseIntoArray(EnabledAnalyticsEvents, TEXT(","), /*bCullEmpty=*/true)
44   Перебор — for (auto EnabledEvent : EnabledAnalyticsEvents)
46     Вызывает EnabledEvent.TrimStartAndEndInline()
47     Вызывает ElectraConfig.EnabledAnalyticsEvents.Add(EnabledEvent, true)
50 Вызывает UE_LOGF(LogElectraPlayer, Verbose, "Found %d enabled ElectraPlayer analytic events.", ElectraConfig.EnabledAnalyticsEvents.Num())
53 Вызывает Electra::Startup(ElectraConfig)
55 Записывает в bInitialized значение true
```

<a id="sym-440726"></a>

## FElectraPlayerRuntimeModule::ShutdownModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayerRuntimeModule.cpp, строка 58 · function

```
void FElectraPlayerRuntimeModule::ShutdownModule()
```

AST · строки 58–77

```
60 Если (bInitialized)
64   Если (Electra::WaitForAllPlayersToHaveTerminated())
66     Вызывает Electra::Shutdown()
68   Иначе
70     Вызывает UE_LOGF(LogElectraPlayer, Warning, "Shutting down with active player instances. This could lead to problems.")
73     Вызывает Electra::Shutdown()
75   Записывает в bInitialized значение false
```

<a id="sym-440727"></a>

## IMPLEMENT_MODULE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/ElectraPlayerRuntimeModule.cpp, строка 83 · prototype

```
IMPLEMENT_MODULE(FElectraPlayerRuntimeModule,ElectraPlayerRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-440728"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraBufferReader,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-440729"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraBufferReader)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-440730"></a>

## Electra::FBufferedDataReader::CreateNewArea

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 18 · function

```
void Electra::FBufferedDataReader::CreateNewArea(int64 NumBytes,int64 FromOffset)
```

AST · строки 18–75

```
20 Если (TotalDataSize >= 0 && FromOffset + NumBytes > TotalDataSize)
22   Вызывает UE_LOGF(LogElectraBufferReader, VeryVerbose, "CreateNewArea(): clamp request to end of file size")
23   Записывает в NumBytes значение TotalDataSize - FromOffset
26 Объявляет — TUniquePtr<FArea> NewArea = MakeUnique<FArea>();
27 Записывает в NewArea->Data значение (const uint8*) FMemory::Malloc(NumBytes)
28 Если (NewArea->Data)
30   Записывает в NewArea->Size значение NumBytes
31   Записывает в NewArea->StartOffset значение FromOffset
32   Объявляет — int64 TotalSize = -1;
33   Объявляет — int64 NumRead = DataProvider->OnReadAssetData((void*) NewArea->Data, NumBytes, FromOffset, &TotalSize);
34   Вызывает UE_LOGF(LogElectraBufferReader, VeryVerbose, "CreateNewArea(): read %lld bytes from offset %lld; total file size = %lld, received %lld bytes", (long long int)NumBytes, (long long int)FromOffset, (long long int)TotalSize, (long long int)NumRead)
35   Если (TotalSize >= 0)
37     Записывает в TotalDataSize значение TotalSize
39   Если (NumRead >= 0)
41     Если (NumRead < NumBytes || (TotalSize >= 0 && FromOffset + NumRead >= TotalSize))
43       Записывает в NewArea->bEOS значение true
46     Перебор — for(auto &a : Areas)
48       Если (a->StartOffset < FromOffset)
50         Записывает в a->bEOS значение false
52       Иначе
54         Выходит из ближайшего цикла или switch — break;
57     Записывает в NewArea->Size значение NumRead
58     Записывает в BytesRemainingInArea значение NewArea->Size
59     Записывает в CurrentArea значение NewArea.Get()
60     Вызывает Areas.Emplace(MoveTemp(NewArea))
61     Вызывает Areas.Sort([](const TUniquePtr<FArea>& a, const TUniquePtr<FArea>& b) { return a->StartOffset < b->StartOffset; })
66   Иначе
68     Объявляет — IDataProvider::EError Error = static_cast<IDataProvider::EError>(NumRead);
69     Если (Error == IDataProvider::EError::Failed)
71       Вызывает LastError.SetError(UEMEDIA_ERROR_READ_ERROR).SetFacility(Facility::EFacility::BufferedDataReader).SetCode(EBufferedDataReaderError::ReadAssetDataFailed).SetMessage(TEXT("OnReadAssetData() failed"))
```

<a id="sym-440731"></a>

## Electra::FBufferedDataReader::CreateNewArea::__anon5c0dcbbf0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 62 · function

```
Electra::FBufferedDataReader::CreateNewArea::__anon5c0dcbbf0102(const TUniquePtr<FArea>& a, const TUniquePtr<FArea>& b)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает a->StartOffset < b->StartOffset
```

<a id="sym-440732"></a>

## Electra::FBufferedDataReader::EnlargeCurrentAreaBy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 78 · function

```
bool Electra::FBufferedDataReader::EnlargeCurrentAreaBy(int64 NumBytesToAdd)
```

AST · строки 78–153

```
81 Если (TotalDataSize >= 0 && CurrentArea->StartOffset + CurrentArea->Size + NumBytesToAdd > TotalDataSize)
83   Вызывает UE_LOGF(LogElectraBufferReader, VeryVerbose, "EnlargeCurrentAreaBy(): clamp request of %lld to %lld at end of file", (long long int)NumBytesToAdd, (long long int)(TotalDataSize - (CurrentArea->StartOffset + CurrentArea->Size)))
84   Записывает в NumBytesToAdd значение TotalDataSize - (CurrentArea->StartOffset + CurrentArea->Size)
88 Объявляет — int32 CurrentIndex = Areas.IndexOfByPredicate([&](const TUniquePtr<FArea>& e) { return e.Get() == CurrentArea; });
89 Вызывает check(CurrentIndex != INDEX_NONE)
90 Если (CurrentIndex == INDEX_NONE)
92   Возвращает false
94 Объявляет — FArea* Next = Areas.Num() > CurrentIndex+1 ? Areas[CurrentIndex+1].Get() : nullptr;
95 Объявляет — int64 ReallocSize = CurrentArea->Size + NumBytesToAdd;
97 Если (Next && CurrentArea->StartOffset + CurrentArea->Size + NumBytesToAdd >= Next->StartOffset)
99   Вызывает UE_LOGF(LogElectraBufferReader, VeryVerbose, "EnlargeCurrentAreaBy(): reaching into area of offset %lld, clamping", (long long int)Next->StartOffset)
102   Записывает в NumBytesToAdd значение Next->StartOffset - (CurrentArea->StartOffset + CurrentArea->Size)
104   Записывает в ReallocSize значение CurrentArea->Size + NumBytesToAdd + Next->Size
106 Иначе
109   Записывает в Next значение nullptr
112 Записывает в CurrentArea->Data значение (const uint8*) FMemory::Realloc((void*)CurrentArea->Data, ReallocSize)
113 Если (CurrentArea->Data)
115   Объявляет — int64 TotalSize = -1;
116   Объявляет — int64 NumRead = DataProvider->OnReadAssetData((void*)(CurrentArea->Data + CurrentArea->Size), NumBytesToAdd, CurrentArea->StartOffset + CurrentArea->Size, &TotalSize);
117   Вызывает UE_LOGF(LogElectraBufferReader, VeryVerbose, "CreateNewArea(): read %lld bytes from offset %lld; total file size = %lld, received %lld bytes", (long long int)NumBytesToAdd, (long long int)(CurrentArea->StartOffset + CurrentArea->Size), (long long int)TotalSize, (long long int)NumRead)
118   Если (TotalSize >= 0)
120     Записывает в TotalDataSize значение TotalSize
122   Если (NumRead >= 0)
124     Если (NumRead < NumBytesToAdd || (TotalSize >= 0 && CurrentArea->StartOffset + CurrentArea->Size + NumRead >= TotalSize))
126       Вызывает UE_LOGF(LogElectraBufferReader, VeryVerbose, "EnlargeCurrentAreaBy(): reached the end of the file")
127       Записывает в CurrentArea->bEOS значение true
129     Обновляет CurrentArea->Size операцией += с NumRead
130     Обновляет BytesRemainingInArea операцией += с NumRead
132     Если (Next)
134       Вызывает UE_LOGF(LogElectraBufferReader, VeryVerbose, "EnlargeCurrentAreaBy(): merging blocks from offsets %lld and %lld into one", (long long int)CurrentArea->StartOffset, (long long int)Next->StartOffset)
135       Вызывает FMemory::Memcpy((void*)(CurrentArea->Data + CurrentArea->Size), Next->Data, Next->Size)
136       Записывает в CurrentArea->bEOS значение Next->bEOS
137       Обновляет CurrentArea->Size операцией += с Next->Size
138       Обновляет BytesRemainingInArea операцией += с Next->Size
139       Вызывает Areas.RemoveAt(CurrentIndex + 1)
141     Возвращает true
143   Иначе
145     Объявляет — IDataProvider::EError Error = static_cast<IDataProvider::EError>(NumRead);
146     Если (Error == IDataProvider::EError::Failed)
148       Вызывает LastError.SetError(UEMEDIA_ERROR_READ_ERROR).SetFacility(Facility::EFacility::BufferedDataReader).SetCode(EBufferedDataReaderError::ReadAssetDataFailed).SetMessage(TEXT("OnReadAssetData() failed"))
152 Возвращает false
```

<a id="sym-440733"></a>

## Electra::FBufferedDataReader::EnlargeCurrentAreaBy::__anon5c0dcbbf0202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 88 · function

```
Electra::FBufferedDataReader::EnlargeCurrentAreaBy::__anon5c0dcbbf0202(const TUniquePtr<FArea>& e)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [&]
88 Возвращает e.Get() == CurrentArea
```

<a id="sym-440734"></a>

## Electra::FBufferedDataReader::PrepareToRead

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 155 · function

```
bool Electra::FBufferedDataReader::PrepareToRead(int64 NumBytes)
```

AST · строки 155–180

```
158 Если (!CurrentArea)
161   Вызывает CreateNewArea(NumBytes > kDefaultReadSize ? NumBytes: kDefaultReadSize, CurrentOffset)
162   Вызывает UpdateReadDataPointer()
163   Возвращает CurrentArea != nullptr
166 Цикл с условием — while(BytesRemainingInArea < NumBytes && !CurrentArea->bEOS)
169   Если (!EnlargeCurrentAreaBy((NumBytes > kDefaultReadSize ? NumBytes: kDefaultReadSize) - BytesRemainingInArea))
171     Возвращает false
174 Если (BytesRemainingInArea < NumBytes)
176   Возвращает false
178 Вызывает UpdateReadDataPointer()
179 Возвращает true
```

<a id="sym-440735"></a>

## Electra::FBufferedDataReader::IsAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 182 · function

```
bool Electra::FBufferedDataReader::IsAtEOS()
```

AST · строки 182–189

```
184 Если (CurrentArea)
186   Возвращает BytesRemainingInArea == 0 && CurrentArea->bEOS
188 Возвращает false
```

<a id="sym-440736"></a>

## Electra::FBufferedDataReader::SkipOver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 192 · function

```
bool Electra::FBufferedDataReader::SkipOver(int64 NumBytes)
```

AST · строки 192–210

```
194 Ветка препроцессора — #if 1
195   Возвращает SeekTo(CurrentOffset + NumBytes)
196   Ветка препроцессора — #else
197     Если (!PrepareToRead(NumBytes))
199       Возвращает false
201     Если (BytesRemainingInArea < NumBytes)
203       Вызывает LastError.SetError(UEMEDIA_ERROR_READ_ERROR).SetFacility(Facility::EFacility::BufferedDataReader).SetCode(EBufferedDataReaderError::FileTooShort).SetMessage(TEXT("File too short to skip requested amount of bytes"))
204       Возвращает false
206     Обновляет BytesRemainingInArea операцией -= с NumBytes
207     Обновляет CurrentOffset операцией += с NumBytes
208     Возвращает true
```

<a id="sym-440737"></a>

## Electra::FBufferedDataReader::ReadByteArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 213 · function

```
bool Electra::FBufferedDataReader::ReadByteArray(TArray<uint8> & OutValue,int64 NumBytes)
```

AST · строки 213–225

```
215 Если (!PrepareToRead(NumBytes))
217   Возвращает false
219 Записывает в NumBytes значение NumBytes <= BytesRemainingInArea ? NumBytes : BytesRemainingInArea
220 Вызывает OutValue.AddUninitialized(NumBytes)
221 Вызывает FMemory::Memcpy(OutValue.GetData(), ReadDataPointer, NumBytes)
222 Обновляет CurrentOffset операцией += с NumBytes
223 Обновляет BytesRemainingInArea операцией -= с NumBytes
224 Возвращает true
```

<a id="sym-440738"></a>

## Electra::FBufferedDataReader::PeekU8

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 227 · function

```
bool Electra::FBufferedDataReader::PeekU8(uint8 & OutValue)
```

AST · строки 227–235

```
229 Если (!PrepareToRead(sizeof(uint8)))
231   Возвращает false
233 Записывает в OutValue значение *ReadDataPointer
234 Возвращает true
```

<a id="sym-440739"></a>

## Electra::FBufferedDataReader::PeekU16BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 236 · function

```
bool Electra::FBufferedDataReader::PeekU16BE(uint16 & OutValue)
```

AST · строки 236–249

```
238 Если (!PrepareToRead(sizeof(uint16)))
240   Возвращает false
242 Объявляет — const uint16* rp = reinterpret_cast<const uint16*>(ReadDataPointer);
243 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
244   Записывает в OutValue значение Utils::EndianSwap(*rp)
245   Ветка препроцессора — #else
246     Записывает в OutValue значение *rp
248 Возвращает true
```

<a id="sym-440740"></a>

## Electra::FBufferedDataReader::PeekU32BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 250 · function

```
bool Electra::FBufferedDataReader::PeekU32BE(uint32 & OutValue)
```

AST · строки 250–263

```
252 Если (!PrepareToRead(sizeof(uint32)))
254   Возвращает false
256 Объявляет — const uint32* rp = reinterpret_cast<const uint32*>(ReadDataPointer);
257 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
258   Записывает в OutValue значение Utils::EndianSwap(*rp)
259   Ветка препроцессора — #else
260     Записывает в OutValue значение *rp
262 Возвращает true
```

<a id="sym-440741"></a>

## Electra::FBufferedDataReader::PeekU64BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 264 · function

```
bool Electra::FBufferedDataReader::PeekU64BE(uint64 & OutValue)
```

AST · строки 264–277

```
266 Если (!PrepareToRead(sizeof(uint64)))
268   Возвращает false
270 Объявляет — const uint64* rp = reinterpret_cast<const uint64*>(ReadDataPointer);
271 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
272   Записывает в OutValue значение Utils::EndianSwap(*rp)
273   Ветка препроцессора — #else
274     Записывает в OutValue значение *rp
276 Возвращает true
```

<a id="sym-440742"></a>

## Electra::FBufferedDataReader::PeekU16LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 278 · function

```
bool Electra::FBufferedDataReader::PeekU16LE(uint16 & OutValue)
```

AST · строки 278–291

```
280 Если (!PrepareToRead(sizeof(uint16)))
282   Возвращает false
284 Объявляет — const uint16* rp = reinterpret_cast<const uint16*>(ReadDataPointer);
285 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
286   Записывает в OutValue значение *rp
287   Ветка препроцессора — #else
288     Записывает в OutValue значение Utils::EndianSwap(*rp)
290 Возвращает true
```

<a id="sym-440743"></a>

## Electra::FBufferedDataReader::PeekU32LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 292 · function

```
bool Electra::FBufferedDataReader::PeekU32LE(uint32 & OutValue)
```

AST · строки 292–305

```
294 Если (!PrepareToRead(sizeof(uint32)))
296   Возвращает false
298 Объявляет — const uint32* rp = reinterpret_cast<const uint32*>(ReadDataPointer);
299 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
300   Записывает в OutValue значение *rp
301   Ветка препроцессора — #else
302     Записывает в OutValue значение Utils::EndianSwap(*rp)
304 Возвращает true
```

<a id="sym-440744"></a>

## Electra::FBufferedDataReader::PeekU64LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 306 · function

```
bool Electra::FBufferedDataReader::PeekU64LE(uint64 & OutValue)
```

AST · строки 306–319

```
308 Если (!PrepareToRead(sizeof(uint64)))
310   Возвращает false
312 Объявляет — const uint64* rp = reinterpret_cast<const uint64*>(ReadDataPointer);
313 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
314   Записывает в OutValue значение *rp
315   Ветка препроцессора — #else
316     Записывает в OutValue значение Utils::EndianSwap(*rp)
318 Возвращает true
```

<a id="sym-440745"></a>

## Electra::FBufferedDataReader::ReadU8

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 321 · function

```
bool Electra::FBufferedDataReader::ReadU8(uint8 & OutValue)
```

AST · строки 321–330

```
323 Если (PeekU8(OutValue))
325   Обновляет CurrentOffset операцией += с sizeof(uint8)
326   Обновляет BytesRemainingInArea операцией -= с sizeof(uint8)
327   Возвращает true
329 Возвращает false
```

<a id="sym-440746"></a>

## Electra::FBufferedDataReader::ReadU16LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 331 · function

```
bool Electra::FBufferedDataReader::ReadU16LE(uint16 & OutValue)
```

AST · строки 331–340

```
333 Если (PeekU16LE(OutValue))
335   Обновляет CurrentOffset операцией += с sizeof(uint16)
336   Обновляет BytesRemainingInArea операцией -= с sizeof(uint16)
337   Возвращает true
339 Возвращает false
```

<a id="sym-440747"></a>

## Electra::FBufferedDataReader::ReadU32LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 341 · function

```
bool Electra::FBufferedDataReader::ReadU32LE(uint32 & OutValue)
```

AST · строки 341–350

```
343 Если (PeekU32LE(OutValue))
345   Обновляет CurrentOffset операцией += с sizeof(uint32)
346   Обновляет BytesRemainingInArea операцией -= с sizeof(uint32)
347   Возвращает true
349 Возвращает false
```

<a id="sym-440748"></a>

## Electra::FBufferedDataReader::ReadU64LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 351 · function

```
bool Electra::FBufferedDataReader::ReadU64LE(uint64 & OutValue)
```

AST · строки 351–360

```
353 Если (PeekU64LE(OutValue))
355   Обновляет CurrentOffset операцией += с sizeof(uint64)
356   Обновляет BytesRemainingInArea операцией -= с sizeof(uint64)
357   Возвращает true
359 Возвращает false
```

<a id="sym-440749"></a>

## Electra::FBufferedDataReader::ReadU16BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 361 · function

```
bool Electra::FBufferedDataReader::ReadU16BE(uint16 & OutValue)
```

AST · строки 361–370

```
363 Если (PeekU16BE(OutValue))
365   Обновляет CurrentOffset операцией += с sizeof(uint16)
366   Обновляет BytesRemainingInArea операцией -= с sizeof(uint16)
367   Возвращает true
369 Возвращает false
```

<a id="sym-440750"></a>

## Electra::FBufferedDataReader::ReadU32BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 371 · function

```
bool Electra::FBufferedDataReader::ReadU32BE(uint32 & OutValue)
```

AST · строки 371–380

```
373 Если (PeekU32BE(OutValue))
375   Обновляет CurrentOffset операцией += с sizeof(uint32)
376   Обновляет BytesRemainingInArea операцией -= с sizeof(uint32)
377   Возвращает true
379 Возвращает false
```

<a id="sym-440751"></a>

## Electra::FBufferedDataReader::ReadU64BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 381 · function

```
bool Electra::FBufferedDataReader::ReadU64BE(uint64 & OutValue)
```

AST · строки 381–390

```
383 Если (PeekU64BE(OutValue))
385   Обновляет CurrentOffset операцией += с sizeof(uint64)
386   Обновляет BytesRemainingInArea операцией -= с sizeof(uint64)
387   Возвращает true
389 Возвращает false
```

<a id="sym-440752"></a>

## Electra::FBufferedDataReader::SeekTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.cpp, строка 392 · function

```
bool Electra::FBufferedDataReader::SeekTo(int64 AbsolutePosition)
```

AST · строки 392–429

```
394 Если (TotalDataSize >= 0 && AbsolutePosition > TotalDataSize)
396   Вызывает UE_LOGF(LogElectraBufferReader, VeryVerbose, "SeekTo(): Seeking beyond the end of the file")
397   Возвращает false
401 Объявляет — FArea* DestinationArea = nullptr;
402 Цикл — for(int32 i=0,iMax=Areas.Num(); i<iMax; ++i)
406   Если (AbsolutePosition >= Areas[i]->StartOffset && AbsolutePosition <= Areas[i]->StartOffset+Areas[i]->Size)
408     Записывает в DestinationArea значение Areas[i].Get()
409     Выходит из ближайшего цикла или switch — break;
412 Если (DestinationArea)
414   Записывает в CurrentArea значение DestinationArea
415   Записывает в CurrentOffset значение AbsolutePosition
416   Записывает в BytesRemainingInArea значение DestinationArea->StartOffset + DestinationArea->Size - AbsolutePosition
417   Вызывает UpdateReadDataPointer()
419 Иначе
423   Записывает в CurrentArea значение nullptr
424   Записывает в CurrentOffset значение AbsolutePosition
425   Записывает в BytesRemainingInArea значение 0
426   Записывает в ReadDataPointer значение nullptr
428 Возвращает true
```

<a id="sym-440753"></a>

## Electra::IGenericDataReader::~IGenericDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 15 · prototype

```
Electra::IGenericDataReader::~IGenericDataReader()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440754"></a>

## Electra::IGenericDataReader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 27 · prototype

```
int64 Electra::IGenericDataReader::ReadData(void * InDestinationBuffer,int64 InNumBytesToRead,int64 InFromOffset)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440755"></a>

## Electra::IGenericDataReader::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 32 · prototype

```
int64 Electra::IGenericDataReader::GetCurrentOffset() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440756"></a>

## Electra::IGenericDataReader::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 39 · prototype

```
int64 Electra::IGenericDataReader::GetTotalSize() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440757"></a>

## Electra::IGenericDataReader::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 46 · prototype

```
bool Electra::IGenericDataReader::HasReadBeenAborted() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440758"></a>

## Electra::IGenericDataReader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 53 · prototype

```
bool Electra::IGenericDataReader::HasReachedEOF() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440759"></a>

## Electra::FBufferedDataReader::IDataProvider::OnReadAssetData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 70 · prototype

```
int64 Electra::FBufferedDataReader::IDataProvider::OnReadAssetData(void * Destination,int64 NumBytes,int64 FromOffset,int64 * OutTotalSize)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440760"></a>

## Electra::FBufferedDataReader::FBufferedDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 73 · function

```
Electra::FBufferedDataReader::FBufferedDataReader(IDataProvider * InDataProvider)
```

AST · строки 73–75

```
74 Инициализирует — : DataProvider(InDataProvider)
75 Пустое тело функции.
```

<a id="sym-440761"></a>

## Electra::FBufferedDataReader::Failed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 77 · function

```
bool Electra::FBufferedDataReader::Failed() const
```

Возвращает результат LastError.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает LastError.IsSet()
```

<a id="sym-440762"></a>

## Electra::FBufferedDataReader::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 81 · function

```
FErrorDetail Electra::FBufferedDataReader::GetLastError() const
```

AST · строки 81–84

```
83 Возвращает LastError
```

<a id="sym-440763"></a>

## Electra::FBufferedDataReader::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 86 · function

```
int64 Electra::FBufferedDataReader::GetCurrentOffset() const
```

AST · строки 86–89

```
88 Возвращает CurrentOffset
```

<a id="sym-440764"></a>

## Electra::FBufferedDataReader::GetTotalDataSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 91 · function

```
int64 Electra::FBufferedDataReader::GetTotalDataSize() const
```

AST · строки 91–94

```
93 Возвращает TotalDataSize
```

<a id="sym-440765"></a>

## Electra::FBufferedDataReader::PrepareToRead

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 96 · prototype

```
bool Electra::FBufferedDataReader::PrepareToRead(int64 NumBytes)
```

[Разбор связанной реализации](symbols-0441.md#sym-440734)

<a id="sym-440766"></a>

## Electra::FBufferedDataReader::ReadU8

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 97 · prototype

```
bool Electra::FBufferedDataReader::ReadU8(uint8 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440745)

<a id="sym-440767"></a>

## Electra::FBufferedDataReader::ReadU16LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 98 · prototype

```
bool Electra::FBufferedDataReader::ReadU16LE(uint16 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440746)

<a id="sym-440768"></a>

## Electra::FBufferedDataReader::ReadU32LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 99 · prototype

```
bool Electra::FBufferedDataReader::ReadU32LE(uint32 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440747)

<a id="sym-440769"></a>

## Electra::FBufferedDataReader::ReadU64LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 100 · prototype

```
bool Electra::FBufferedDataReader::ReadU64LE(uint64 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440748)

<a id="sym-440770"></a>

## Electra::FBufferedDataReader::ReadU16BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 101 · prototype

```
bool Electra::FBufferedDataReader::ReadU16BE(uint16 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440749)

<a id="sym-440771"></a>

## Electra::FBufferedDataReader::ReadU32BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 102 · prototype

```
bool Electra::FBufferedDataReader::ReadU32BE(uint32 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440750)

<a id="sym-440772"></a>

## Electra::FBufferedDataReader::ReadU64BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 103 · prototype

```
bool Electra::FBufferedDataReader::ReadU64BE(uint64 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440751)

<a id="sym-440773"></a>

## Electra::FBufferedDataReader::PeekU8

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 104 · prototype

```
bool Electra::FBufferedDataReader::PeekU8(uint8 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440738)

<a id="sym-440774"></a>

## Electra::FBufferedDataReader::PeekU16LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 105 · prototype

```
bool Electra::FBufferedDataReader::PeekU16LE(uint16 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440742)

<a id="sym-440775"></a>

## Electra::FBufferedDataReader::PeekU32LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 106 · prototype

```
bool Electra::FBufferedDataReader::PeekU32LE(uint32 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440743)

<a id="sym-440776"></a>

## Electra::FBufferedDataReader::PeekU64LE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 107 · prototype

```
bool Electra::FBufferedDataReader::PeekU64LE(uint64 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440744)

<a id="sym-440777"></a>

## Electra::FBufferedDataReader::PeekU16BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 108 · prototype

```
bool Electra::FBufferedDataReader::PeekU16BE(uint16 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440739)

<a id="sym-440778"></a>

## Electra::FBufferedDataReader::PeekU32BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 109 · prototype

```
bool Electra::FBufferedDataReader::PeekU32BE(uint32 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440740)

<a id="sym-440779"></a>

## Electra::FBufferedDataReader::PeekU64BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 110 · prototype

```
bool Electra::FBufferedDataReader::PeekU64BE(uint64 & OutValue)
```

[Разбор связанной реализации](symbols-0441.md#sym-440741)

<a id="sym-440780"></a>

## Electra::FBufferedDataReader::SkipOver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 111 · prototype

```
bool Electra::FBufferedDataReader::SkipOver(int64 NumBytes)
```

[Разбор связанной реализации](symbols-0441.md#sym-440736)

<a id="sym-440781"></a>

## Electra::FBufferedDataReader::ReadByteArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 112 · prototype

```
bool Electra::FBufferedDataReader::ReadByteArray(TArray<uint8> & OutValue,int64 NumBytes)
```

[Разбор связанной реализации](symbols-0441.md#sym-440737)

<a id="sym-440782"></a>

## Electra::FBufferedDataReader::SeekTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 113 · prototype

```
bool Electra::FBufferedDataReader::SeekTo(int64 AbsolutePosition)
```

[Разбор связанной реализации](symbols-0441.md#sym-440752)

<a id="sym-440783"></a>

## Electra::FBufferedDataReader::IsAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 114 · prototype

```
bool Electra::FBufferedDataReader::IsAtEOS()
```

[Разбор связанной реализации](symbols-0441.md#sym-440735)

<a id="sym-440784"></a>

## Electra::FBufferedDataReader::FArea::~FArea

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 123 · function

```
Electra::FBufferedDataReader::FArea::~FArea()
```

AST · строки 123–126

```
125 Вызывает FMemory::Free((void*) Data)
```

<a id="sym-440785"></a>

## Electra::FBufferedDataReader::FindAreaForOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 133 · prototype

```
FArea * Electra::FBufferedDataReader::FindAreaForOffset(int64 Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-440786"></a>

## Electra::FBufferedDataReader::CreateNewArea

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 134 · prototype

```
void Electra::FBufferedDataReader::CreateNewArea(int64 NumBytes,int64 FromOffset)
```

[Разбор связанной реализации](symbols-0441.md#sym-440730)

<a id="sym-440787"></a>

## Electra::FBufferedDataReader::EnlargeCurrentAreaBy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 135 · prototype

```
bool Electra::FBufferedDataReader::EnlargeCurrentAreaBy(int64 NumBytesToAdd)
```

[Разбор связанной реализации](symbols-0441.md#sym-440732)

<a id="sym-440788"></a>

## Electra::FBufferedDataReader::UpdateReadDataPointer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/BufferedDataReader.h, строка 137 · function

```
void Electra::FBufferedDataReader::UpdateReadDataPointer()
```

AST · строки 137–140

```
139 Записывает в ReadDataPointer значение !CurrentArea ? nullptr : CurrentArea->Data + CurrentOffset - CurrentArea->StartOffset
```

<a id="sym-440789"></a>

## Electra::FAudioDecoderImpl::FAudioDecoderImpl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 50 · prototype

```
Electra::FAudioDecoderImpl::FAudioDecoderImpl()
```

[Разбор связанной реализации](symbols-0441.md#sym-440835)

<a id="sym-440790"></a>

## Electra::FAudioDecoderImpl::~FAudioDecoderImpl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 51 · prototype

```
Electra::FAudioDecoderImpl::~FAudioDecoderImpl()
```

[Разбор связанной реализации](symbols-0441.md#sym-440836)

<a id="sym-440791"></a>

## Electra::FAudioDecoderImpl::GetDecoderFactory

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 53 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> Electra::FAudioDecoderImpl::GetDecoderFactory(TMap<FString,FVariant> & OutAddtlCfg,const FCodecTypeFormat & InCodecTypeFormat)
```

[Разбор связанной реализации](symbols-0441.md#sym-440834)

<a id="sym-440792"></a>

## Electra::FAudioDecoderImpl::SetPlayerSessionServices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 55 · prototype

```
void Electra::FAudioDecoderImpl::SetPlayerSessionServices(IPlayerSessionServices * SessionServices)
```

[Разбор связанной реализации](symbols-0441.md#sym-440837)

<a id="sym-440793"></a>

## Electra::FAudioDecoderImpl::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 56 · prototype

```
void Electra::FAudioDecoderImpl::Open(TSharedPtrTS<FAccessUnit::CodecData> InCodecData)
```

[Разбор связанной реализации](symbols-0441.md#sym-440838)

<a id="sym-440794"></a>

## Electra::FAudioDecoderImpl::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 57 · prototype

```
void Electra::FAudioDecoderImpl::Close()
```

[Разбор связанной реализации](symbols-0441.md#sym-440839)

<a id="sym-440795"></a>

## Electra::FAudioDecoderImpl::DrainForCodecChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 58 · prototype

```
void Electra::FAudioDecoderImpl::DrainForCodecChange()
```

[Разбор связанной реализации](symbols-0441.md#sym-440840)

<a id="sym-440796"></a>

## Electra::FAudioDecoderImpl::SetOutputHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 59 · prototype

```
void Electra::FAudioDecoderImpl::SetOutputHandler(TSharedPtr<FOutputHandlerAudio,ESPMode::ThreadSafe> InOutputHandler)
```

[Разбор связанной реализации](symbols-0441.md#sym-440841)

<a id="sym-440797"></a>

## Electra::FAudioDecoderImpl::SuspendOrResumeDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 60 · prototype

```
void Electra::FAudioDecoderImpl::SuspendOrResumeDecoder(bool bSuspend,const FParamDict & InOptions)
```

[Разбор связанной реализации](symbols-0441.md#sym-440842)

<a id="sym-440798"></a>

## Electra::FAudioDecoderImpl::AUdataPushAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 61 · prototype

```
void Electra::FAudioDecoderImpl::AUdataPushAU(FAccessUnit * AccessUnit)
```

[Разбор связанной реализации](symbols-0441.md#sym-440843)

<a id="sym-440799"></a>

## Electra::FAudioDecoderImpl::AUdataPushEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 62 · prototype

```
void Electra::FAudioDecoderImpl::AUdataPushEOD()
```

[Разбор связанной реализации](symbols-0441.md#sym-440844)

<a id="sym-440800"></a>

## Electra::FAudioDecoderImpl::AUdataClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 63 · prototype

```
void Electra::FAudioDecoderImpl::AUdataClearEOD()
```

[Разбор связанной реализации](symbols-0441.md#sym-440845)

<a id="sym-440801"></a>

## Electra::FAudioDecoderImpl::AUdataFlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 64 · prototype

```
void Electra::FAudioDecoderImpl::AUdataFlushEverything()
```

[Разбор связанной реализации](symbols-0441.md#sym-440846)

<a id="sym-440802"></a>

## Electra::FAudioDecoderImpl::SetAUInputBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 65 · prototype

```
void Electra::FAudioDecoderImpl::SetAUInputBufferListener(IAccessUnitBufferListener * Listener)
```

[Разбор связанной реализации](symbols-0441.md#sym-440847)

<a id="sym-440803"></a>

## Electra::FAudioDecoderImpl::SetReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 66 · prototype

```
void Electra::FAudioDecoderImpl::SetReadyBufferListener(IDecoderOutputBufferListener * Listener)
```

[Разбор связанной реализации](symbols-0441.md#sym-440848)

<a id="sym-440804"></a>

## Electra::FAudioDecoderImpl::FDecoderInput::~FDecoderInput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 71 · function

```
Electra::FAudioDecoderImpl::FDecoderInput::~FDecoderInput()
```

Передаёт управление FAccessUnit::Release с аргументами AccessUnit. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает FAccessUnit::Release(AccessUnit)
```

<a id="sym-440805"></a>

## Electra::FAudioDecoderImpl::FCurrentOutputFormat::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 88 · function

```
void Electra::FAudioDecoderImpl::FCurrentOutputFormat::Reset()
```

AST · строки 88–92

```
90 Записывает в SampleRate значение 0
91 Записывает в NumChannels значение 0
```

<a id="sym-440806"></a>

## Electra::FAudioDecoderImpl::FRIEND_ENUM_CLASS_FLAGS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 112 · prototype

```
Electra::FAudioDecoderImpl::FRIEND_ENUM_CLASS_FLAGS(EAUChangeFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-440807"></a>

## Electra::FAudioDecoderImpl::StartThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 120 · prototype

```
void Electra::FAudioDecoderImpl::StartThread()
```

[Разбор связанной реализации](symbols-0441.md#sym-440849)

<a id="sym-440808"></a>

## Electra::FAudioDecoderImpl::StopThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 121 · prototype

```
void Electra::FAudioDecoderImpl::StopThread()
```

[Разбор связанной реализации](symbols-0441.md#sym-440850)

<a id="sym-440809"></a>

## Electra::FAudioDecoderImpl::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 122 · prototype

```
void Electra::FAudioDecoderImpl::WorkerThread()
```

[Разбор связанной реализации](symbols-0441.md#sym-440874)

<a id="sym-440810"></a>

## Electra::FAudioDecoderImpl::HandleApplicationHasEnteredForeground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 124 · prototype

```
void Electra::FAudioDecoderImpl::HandleApplicationHasEnteredForeground()
```

[Разбор связанной реализации](symbols-0441.md#sym-440857)

<a id="sym-440811"></a>

## Electra::FAudioDecoderImpl::HandleApplicationWillEnterBackground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 125 · prototype

```
void Electra::FAudioDecoderImpl::HandleApplicationWillEnterBackground()
```

[Разбор связанной реализации](symbols-0441.md#sym-440858)

<a id="sym-440812"></a>

## Electra::FAudioDecoderImpl::InternalDecoderCreate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 127 · prototype

```
bool Electra::FAudioDecoderImpl::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-0441.md#sym-440859)

<a id="sym-440813"></a>

## Electra::FAudioDecoderImpl::InternalDecoderDestroy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 128 · prototype

```
void Electra::FAudioDecoderImpl::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0441.md#sym-440862)

<a id="sym-440814"></a>

## Electra::FAudioDecoderImpl::CreateDecoderOutputPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 130 · prototype

```
void Electra::FAudioDecoderImpl::CreateDecoderOutputPool()
```

[Разбор связанной реализации](symbols-0441.md#sym-440851)

<a id="sym-440815"></a>

## Electra::FAudioDecoderImpl::DestroyDecoderOutputPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 131 · prototype

```
void Electra::FAudioDecoderImpl::DestroyDecoderOutputPool()
```

[Разбор связанной реализации](symbols-0441.md#sym-440852)

<a id="sym-440816"></a>

## Electra::FAudioDecoderImpl::ReturnUnusedOutputBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 133 · prototype

```
void Electra::FAudioDecoderImpl::ReturnUnusedOutputBuffer()
```

[Разбор связанной реализации](symbols-0441.md#sym-440863)

<a id="sym-440817"></a>

## Electra::FAudioDecoderImpl::NotifyReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 135 · prototype

```
void Electra::FAudioDecoderImpl::NotifyReadyBufferListener(bool bHaveOutput)
```

[Разбор связанной реализации](symbols-0441.md#sym-440853)

<a id="sym-440818"></a>

## Electra::FAudioDecoderImpl::CanReceiveOutputFrame

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 137 · function

```
bool Electra::FAudioDecoderImpl::CanReceiveOutputFrame()
```

AST · строки 137–145

```
139 Объявляет — bool bCanRcv = true;
140 Если (OutputHandler)
142   Записывает в bCanRcv значение OutputHandler->CanReceiveOutputSample()
144 Возвращает bCanRcv
```

<a id="sym-440819"></a>

## Electra::FAudioDecoderImpl::GetAndPrepareInputAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 147 · prototype

```
EAUChangeFlags Electra::FAudioDecoderImpl::GetAndPrepareInputAU()
```

[Разбор связанной реализации](symbols-0441.md#sym-440865)

<a id="sym-440820"></a>

## Electra::FAudioDecoderImpl::PrepareAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 148 · prototype

```
void Electra::FAudioDecoderImpl::PrepareAU(TSharedPtrTS<FDecoderInput> AU)
```

[Разбор связанной реализации](symbols-0441.md#sym-440864)

<a id="sym-440821"></a>

## Electra::FAudioDecoderImpl::IsCompatibleWith

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 149 · prototype

```
IElectraDecoder::ECSDCompatibility Electra::FAudioDecoderImpl::IsCompatibleWith()
```

[Разбор связанной реализации](symbols-0441.md#sym-440866)

<a id="sym-440822"></a>

## Electra::FAudioDecoderImpl::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 151 · prototype

```
bool Electra::FAudioDecoderImpl::PostError(int32 ApiReturnValue,const FString & Message,uint16 Code,UEMediaError Error=UEMEDIA_ERROR_OK)
```

[Разбор связанной реализации](symbols-0441.md#sym-440854)

<a id="sym-440823"></a>

## Electra::FAudioDecoderImpl::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 152 · prototype

```
bool Electra::FAudioDecoderImpl::PostError(const IElectraDecoder::FError & InDecoderError)
```

[Разбор связанной реализации](symbols-0441.md#sym-440855)

<a id="sym-440824"></a>

## Electra::FAudioDecoderImpl::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 153 · prototype

```
void Electra::FAudioDecoderImpl::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0441.md#sym-440856)

<a id="sym-440825"></a>

## Electra::FAudioDecoderImpl::HandleOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 155 · prototype

```
IElectraDecoder::EOutputStatus Electra::FAudioDecoderImpl::HandleOutput()
```

[Разбор связанной реализации](symbols-0441.md#sym-440867)

<a id="sym-440826"></a>

## Electra::FAudioDecoderImpl::HandleDecoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 156 · prototype

```
bool Electra::FAudioDecoderImpl::HandleDecoding()
```

[Разбор связанной реализации](symbols-0441.md#sym-440868)

<a id="sym-440827"></a>

## Electra::FAudioDecoderImpl::SendSilenceOrEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 157 · prototype

```
bool Electra::FAudioDecoderImpl::SendSilenceOrEOS(ESendMode InMode)
```

[Разбор связанной реализации](symbols-0441.md#sym-440870)

<a id="sym-440828"></a>

## Electra::FAudioDecoderImpl::StartDraining

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 158 · prototype

```
void Electra::FAudioDecoderImpl::StartDraining(EDecodingState InNextStateAfterDraining)
```

[Разбор связанной реализации](symbols-0441.md#sym-440871)

<a id="sym-440829"></a>

## Electra::FAudioDecoderImpl::CheckForFlush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 159 · prototype

```
bool Electra::FAudioDecoderImpl::CheckForFlush()
```

[Разбор связанной реализации](symbols-0441.md#sym-440872)

<a id="sym-440830"></a>

## Electra::FAudioDecoderImpl::CheckBackgrounding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 160 · prototype

```
bool Electra::FAudioDecoderImpl::CheckBackgrounding()
```

[Разбор связанной реализации](symbols-0441.md#sym-440873)

<a id="sym-440831"></a>

## Electra::ENUM_CLASS_FLAGS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 211 · prototype

```
Electra::ENUM_CLASS_FLAGS(FAudioDecoderImpl::EAUChangeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-440832"></a>

## Electra::IAudioDecoder::CanDecodeStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 218 · function

```
bool Electra::IAudioDecoder::CanDecodeStream(const FStreamCodecInformation & InCodecInfo)
```

AST · строки 218–223

```
220 Объявляет — Electra::FCodecTypeFormat ctf = InCodecInfo.ToCodecTypeFormat();
221 Объявляет — TMap<FString, FVariant> AddtlCfg;
222 Возвращает FAudioDecoderImpl::GetDecoderFactory(AddtlCfg, ctf).IsValid()
```

<a id="sym-440833"></a>

## Electra::IAudioDecoder::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 225 · function

```
IAudioDecoder * Electra::IAudioDecoder::Create()
```

AST · строки 225–228

```
227 Возвращает new FAudioDecoderImpl
```

<a id="sym-440834"></a>

## Electra::FAudioDecoderImpl::GetDecoderFactory

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 234 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> Electra::FAudioDecoderImpl::GetDecoderFactory(TMap<FString,FVariant> & OutAddtlCfg,const FCodecTypeFormat & InCodecTypeFormat)
```

AST · строки 234–243

```
236 Объявляет — IElectraCodecFactoryModule* FactoryModule = static_cast<IElectraCodecFactoryModule*>(FModuleManager::Get().GetModule(TEXT("ElectraCodecFactory")));
237 Если (!FactoryModule || !InCodecTypeFormat.Properties.IsType<FCodecTypeFormat::FAudio>())
239   Возвращает nullptr
241 Объявляет — TMap<FString, FVariant> NoAdditionalOptions;
242 Возвращает FactoryModule->GetBestDecoderFactoryForFormat(OutAddtlCfg, InCodecTypeFormat, NoAdditionalOptions)
```

<a id="sym-440835"></a>

## Electra::FAudioDecoderImpl::FAudioDecoderImpl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 246 · function

```
Electra::FAudioDecoderImpl::FAudioDecoderImpl()
```

AST · строки 246–249

```
247 Инициализирует — : FMediaThread("ElectraPlayer::Audio decoder")
248 Пустое тело функции.
```

<a id="sym-440836"></a>

## Electra::FAudioDecoderImpl::~FAudioDecoderImpl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 251 · function

```
Electra::FAudioDecoderImpl::~FAudioDecoderImpl()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает Close()
```

<a id="sym-440837"></a>

## Electra::FAudioDecoderImpl::SetPlayerSessionServices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 256 · function

```
void Electra::FAudioDecoderImpl::SetPlayerSessionServices(IPlayerSessionServices * InSessionServices)
```

Выполняет присваивание SessionServices из InSessionServices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–259

```
258 Записывает в SessionServices значение InSessionServices
```

<a id="sym-440838"></a>

## Electra::FAudioDecoderImpl::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 261 · function

```
void Electra::FAudioDecoderImpl::Open(TSharedPtrTS<FAccessUnit::CodecData> InCodecData)
```

AST · строки 261–265

```
263 Записывает в InitialCodecSpecificData значение InCodecData
264 Вызывает StartThread()
```

<a id="sym-440839"></a>

## Electra::FAudioDecoderImpl::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 267 · function

```
void Electra::FAudioDecoderImpl::Close()
```

Передаёт управление StopThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает StopThread()
```

<a id="sym-440840"></a>

## Electra::FAudioDecoderImpl::DrainForCodecChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 272 · function

```
void Electra::FAudioDecoderImpl::DrainForCodecChange()
```

Выполняет присваивание bDrainForCodecChange из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–275

```
274 Записывает в bDrainForCodecChange значение true
```

<a id="sym-440841"></a>

## Electra::FAudioDecoderImpl::SetOutputHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 277 · function

```
void Electra::FAudioDecoderImpl::SetOutputHandler(TSharedPtr<FOutputHandlerAudio,ESPMode::ThreadSafe> InOutputHandler)
```

Выполняет присваивание OutputHandler из InOutputHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в OutputHandler значение InOutputHandler
```

<a id="sym-440842"></a>

## Electra::FAudioDecoderImpl::SuspendOrResumeDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 282 · function

```
void Electra::FAudioDecoderImpl::SuspendOrResumeDecoder(bool bSuspend,const FParamDict & InOptions)
```

Передаёт управление check с аргументами !"This has not yet been implemented. Time to do so now.". Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает check(!"This has not yet been implemented. Time to do so now.")
```

<a id="sym-440843"></a>

## Electra::FAudioDecoderImpl::AUdataPushAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 287 · function

```
void Electra::FAudioDecoderImpl::AUdataPushAU(FAccessUnit * InAccessUnit)
```

AST · строки 287–294

```
289 Вызывает InAccessUnit->AddRef()
291 Объявляет — TSharedPtrTS<FDecoderInput> NextAU = MakeSharedTS<FDecoderInput>();
292 Записывает в NextAU->AccessUnit значение InAccessUnit
293 Вызывает NextAccessUnits.Enqueue(MoveTemp(NextAU))
```

<a id="sym-440844"></a>

## Electra::FAudioDecoderImpl::AUdataPushEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 296 · function

```
void Electra::FAudioDecoderImpl::AUdataPushEOD()
```

Передаёт управление NextAccessUnits.SetEOD без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает NextAccessUnits.SetEOD()
```

<a id="sym-440845"></a>

## Electra::FAudioDecoderImpl::AUdataClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 301 · function

```
void Electra::FAudioDecoderImpl::AUdataClearEOD()
```

Передаёт управление NextAccessUnits.ClearEOD без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает NextAccessUnits.ClearEOD()
```

<a id="sym-440846"></a>

## Electra::FAudioDecoderImpl::AUdataFlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 306 · function

```
void Electra::FAudioDecoderImpl::AUdataFlushEverything()
```

AST · строки 306–310

```
308 Вызывает FlushDecoderSignal.Signal()
309 Вызывает DecoderFlushedSignal.WaitAndReset()
```

<a id="sym-440847"></a>

## Electra::FAudioDecoderImpl::SetAUInputBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 312 · function

```
void Electra::FAudioDecoderImpl::SetAUInputBufferListener(IAccessUnitBufferListener * InListener)
```

AST · строки 312–316

```
314 Объявляет — FScopeLock lock(&ListenerMutex);
315 Записывает в InputBufferListener значение InListener
```

<a id="sym-440848"></a>

## Electra::FAudioDecoderImpl::SetReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 318 · function

```
void Electra::FAudioDecoderImpl::SetReadyBufferListener(IDecoderOutputBufferListener * InListener)
```

AST · строки 318–322

```
320 Объявляет — FScopeLock lock(&ListenerMutex);
321 Записывает в ReadyBufferListener значение InListener
```

<a id="sym-440849"></a>

## Electra::FAudioDecoderImpl::StartThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 324 · function

```
void Electra::FAudioDecoderImpl::StartThread()
```

AST · строки 324–328

```
326 Вызывает ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FAudioDecoderImpl::WorkerThread))
327 Записывает в bThreadStarted значение true
```

<a id="sym-440850"></a>

## Electra::FAudioDecoderImpl::StopThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 330 · function

```
void Electra::FAudioDecoderImpl::StopThread()
```

AST · строки 330–338

```
332 Если (bThreadStarted)
334   Вызывает TerminateThreadSignal.Signal()
335   Вызывает ThreadWaitDone()
336   Записывает в bThreadStarted значение false
```

<a id="sym-440851"></a>

## Electra::FAudioDecoderImpl::CreateDecoderOutputPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 340 · function

```
void Electra::FAudioDecoderImpl::CreateDecoderOutputPool()
```

AST · строки 340–355

```
342 Если (OutputHandler)
344   Объявляет — FParamDict poolOpts;
346   Объявляет — int64 NumOutputFrames = 8;
347   Вызывает poolOpts.Set(OutputHandlerOptionKeys::NumBuffers, FVariantValue(NumOutputFrames))
348   Если (OutputHandler->PreparePool(poolOpts))
350     Записывает в MaxOutputBuffers значение (int32) OutputHandler->GetPoolProperties().GetValue(OutputHandlerOptionKeys::NumBuffers).GetInt64()
351     Завершает вызов без значения
354 Вызывает PostError(0, TEXT("Failed to create sample pool"), ERRCODE_AUDIO_INTERNAL_COULD_NOT_CREATE_SAMPLE_POOL)
```

<a id="sym-440852"></a>

## Electra::FAudioDecoderImpl::DestroyDecoderOutputPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 357 · function

```
void Electra::FAudioDecoderImpl::DestroyDecoderOutputPool()
```

AST · строки 357–363

```
359 Если (OutputHandler)
361   Вызывает OutputHandler->ClosePool()
```

<a id="sym-440853"></a>

## Electra::FAudioDecoderImpl::NotifyReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 365 · function

```
void Electra::FAudioDecoderImpl::NotifyReadyBufferListener(bool bHaveOutput)
```

AST · строки 365–391

```
367 Если (ReadyBufferListener)
369   Объявляет — IDecoderOutputBufferListener::FDecodeReadyStats stats;
370   Записывает в stats.OutputBufferPoolSize значение MaxOutputBuffers
371   Если ((stats.NumElementsInDecoder = InDecoderInput.Num()) != 0)
373     Записывает в stats.InDecoderTimeRangePTS.Start значение InDecoderInput[0]->AccessUnit->PTS
374     Записывает в stats.InDecoderTimeRangePTS.End значение InDecoderInput.Last()->AccessUnit->PTS + InDecoderInput.Last()->AccessUnit->Duration
376   Если (CurrentAccessUnit)
378     Записывает в stats.InDecoderTimeRangePTS.Start значение Utils::Min(CurrentAccessUnit->AccessUnit->PTS, stats.InDecoderTimeRangePTS.Start.IsValid() ? stats.InDecoderTimeRangePTS.Start : FTimeValue::GetPositiveInfinity())
379     Записывает в stats.InDecoderTimeRangePTS.End значение Utils::Max(CurrentAccessUnit->AccessUnit->PTS + CurrentAccessUnit->AccessUnit->Duration, stats.InDecoderTimeRangePTS.End.IsValid() ? stats.InDecoderTimeRangePTS.End : FTimeValue::GetNegativeInfinity())
381   Вызывает stats.InDecoderTimeRangePTS.End.SetSequenceIndex(stats.InDecoderTimeRangePTS.Start.GetSequenceIndex())
382   Записывает в stats.bOutputStalled значение !bHaveOutput
383   Записывает в stats.bEODreached значение NextAccessUnits.ReachedEOD() && !CurrentOutputBuffer
384   Вызывает ListenerMutex.Lock()
385   Если (ReadyBufferListener)
387     Вызывает ReadyBufferListener->DecoderOutputReady(stats)
389   Вызывает ListenerMutex.Unlock()
```

<a id="sym-440854"></a>

## Electra::FAudioDecoderImpl::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 393 · function

```
bool Electra::FAudioDecoderImpl::PostError(int32 ApiReturnValue,const FString & Message,uint16 Code,UEMediaError Error)
```

AST · строки 393–407

```
395 Записывает в bError значение true
396 Если (SessionServices)
398   Объявляет — FErrorDetail err;
399   Вызывает err.SetError(Error != UEMEDIA_ERROR_OK ? Error : UEMEDIA_ERROR_DETAIL)
400   Вызывает err.SetFacility(Facility::EFacility::AudioDecoder)
401   Вызывает err.SetCode(Code)
402   Вызывает err.SetMessage(Message)
403   Вызывает err.SetPlatformMessage(FString::Printf(TEXT("%d (0x%08x)"), (int32) ApiReturnValue, (int32) ApiReturnValue))
404   Вызывает SessionServices->PostError(err)
406 Возвращает false
```

<a id="sym-440855"></a>

## Electra::FAudioDecoderImpl::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 409 · function

```
bool Electra::FAudioDecoderImpl::PostError(const IElectraDecoder::FError & InDecoderError)
```

AST · строки 409–423

```
411 Записывает в bError значение true
412 Если (SessionServices)
414   Объявляет — FErrorDetail err;
415   Вызывает err.SetError(UEMEDIA_ERROR_DETAIL)
416   Вызывает err.SetFacility(Facility::EFacility::AudioDecoder)
417   Вызывает err.SetCode(InDecoderError.GetCode())
418   Вызывает err.SetMessage(InDecoderError.GetMessage())
419   Вызывает err.SetPlatformMessage(FString::Printf(TEXT("%d (0x%08x)"), (int32) InDecoderError.GetSdkCode(), InDecoderError.GetSdkCode()))
420   Вызывает SessionServices->PostError(err)
422 Возвращает false
```

<a id="sym-440856"></a>

## Electra::FAudioDecoderImpl::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 425 · function

```
void Electra::FAudioDecoderImpl::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

AST · строки 425–431

```
427 Если (SessionServices)
429   Вызывает SessionServices->PostLog(Facility::EFacility::AudioDecoder, Level, Message)
```

<a id="sym-440857"></a>

## Electra::FAudioDecoderImpl::HandleApplicationHasEnteredForeground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 433 · function

```
void Electra::FAudioDecoderImpl::HandleApplicationHasEnteredForeground()
```

AST · строки 433–440

```
435 Объявляет — int32 Count = FPlatformAtomics::InterlockedDecrement(&ApplicationSuspendCount);
436 Если (Count == 0)
438   Вызывает ApplicationRunningSignal.Signal()
```

<a id="sym-440858"></a>

## Electra::FAudioDecoderImpl::HandleApplicationWillEnterBackground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 442 · function

```
void Electra::FAudioDecoderImpl::HandleApplicationWillEnterBackground()
```

AST · строки 442–449

```
444 Объявляет — int32 Count = FPlatformAtomics::InterlockedIncrement(&ApplicationSuspendCount);
445 Если (Count == 1)
447   Вызывает ApplicationRunningSignal.Reset()
```

<a id="sym-440859"></a>

## Electra::FAudioDecoderImpl::InternalDecoderCreate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 451 · function

```
bool Electra::FAudioDecoderImpl::InternalDecoderCreate()
```

AST · строки 451–510

```
453 Вызывает InternalDecoderDestroy()
455 Если (!CurrentCodecData.IsValid())
457   Возвращает PostError(0, TEXT("No CSD to create audio decoder with"), ERRCODE_AUDIO_INTERNAL_COULD_NOT_CREATE_DECODER)
460 Объявляет — FCodecTypeFormat CodecTypeFormat = CurrentCodecData->ParsedInfo.ToCodecTypeFormat();
461 Если (CodecTypeFormat.DCR.IsEmpty() && CurrentCodecData->RawCSD.Num())
463   Записывает в CodecTypeFormat.DCR значение CurrentCodecData->RawCSD
465 Если (CodecTypeFormat.CSD.IsEmpty() && CurrentCodecData->CodecSpecificData.Num())
467   Записывает в CodecTypeFormat.CSD значение CurrentCodecData->CodecSpecificData
470 Объявляет — TMap<FString, FVariant> AddtlCfg;
471 Объявляет — TSharedPtr<IElectraCodecFactory, ESPMode::ThreadSafe> Factory = GetDecoderFactory(AddtlCfg, CodecTypeFormat);
472 Если (!Factory.IsValid())
474   Возвращает PostError(-2, TEXT("No decoder factory found to create an audio decoder"), ERRCODE_AUDIO_INTERNAL_COULD_NOT_CREATE_DECODER)
476 Если (SessionServices)
478   Вызывает SessionServices->GetMediaInfoDictionary().Set(MediaInfoAudioDecoderProvider, FVariantValue(Factory->GetProviderInformation().GetName()))
481 Записывает в DecoderInstance значение Factory->CreateDecoder(CodecTypeFormat, AddtlCfg)
482 Если (!DecoderInstance.IsValid() || DecoderInstance->GetError().IsSet())
484   Вызывает InternalDecoderDestroy()
485   Возвращает PostError(-2, TEXT("Failed to create audio decoder"), ERRCODE_AUDIO_INTERNAL_COULD_NOT_CREATE_DECODER)
487 Если (DecoderInstance->GetType() != IElectraDecoder::EType::Audio)
489   Вызывает InternalDecoderDestroy()
490   Возвращает PostError(-2, TEXT("Created decoder is not an audio decoder!"), ERRCODE_AUDIO_INTERNAL_COULD_NOT_CREATE_DECODER)
493 Объявляет — TMap<FString, FVariant> Features;
494 Вызывает DecoderInstance->GetFeatures(Features)
495 Записывает в bIsAdaptiveDecoder значение ElectraDecodersUtil::GetVariantValueSafeI64(Features, IElectraDecoderFeature::IsAdaptive, 0) != 0
496 Записывает в bMustBeSuspendedInBackground значение MustSuspendDecodersInBackground(ElectraDecodersUtil::GetVariantValueSafeI64(Features, IElectraDecoderFeature::MustBeSuspendedInBackground, 0) != 0)
497 Если (bMustBeSuspendedInBackground)
499   Записывает в FGBGHandlers значение MakeSharedTS<FFGBGNotificationHandlers>()
500   Записывает в FGBGHandlers->WillEnterBackground значение [this]() { HandleApplicationWillEnterBackground(); }
501   Записывает в FGBGHandlers->HasEnteredForeground значение [this]() { HandleApplicationHasEnteredForeground(); }
502   Если (AddBGFGNotificationHandler(FGBGHandlers))
504     Вызывает HandleApplicationWillEnterBackground()
509 Возвращает true
```

<a id="sym-440860"></a>

## Electra::FAudioDecoderImpl::InternalDecoderCreate::__anonfbade61c0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 500 · function

```
Electra::FAudioDecoderImpl::InternalDecoderCreate::__anonfbade61c0102()
```

Лямбда AST · строки 500–500

```
500 Захват лямбды — [this]
500 Вызывает HandleApplicationWillEnterBackground()
```

<a id="sym-440861"></a>

## Electra::FAudioDecoderImpl::InternalDecoderCreate::__anonfbade61c0202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 501 · function

```
Electra::FAudioDecoderImpl::InternalDecoderCreate::__anonfbade61c0202()
```

Лямбда AST · строки 501–501

```
501 Захват лямбды — [this]
501 Вызывает HandleApplicationHasEnteredForeground()
```

<a id="sym-440862"></a>

## Electra::FAudioDecoderImpl::InternalDecoderDestroy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 512 · function

```
void Electra::FAudioDecoderImpl::InternalDecoderDestroy()
```

AST · строки 512–525

```
514 Если (FGBGHandlers.IsValid())
516   Вызывает RemoveBGFGNotificationHandler(FGBGHandlers)
517   Вызывает FGBGHandlers.Reset()
519 Если (DecoderInstance.IsValid())
521   Вызывает DecoderInstance->Close()
522   Вызывает DecoderInstance.Reset()
524 Записывает в bIsAdaptiveDecoder значение false
```

<a id="sym-440863"></a>

## Electra::FAudioDecoderImpl::ReturnUnusedOutputBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 527 · function

```
void Electra::FAudioDecoderImpl::ReturnUnusedOutputBuffer()
```

AST · строки 527–534

```
529 Если (CurrentOutputBuffer && OutputHandler)
531   Вызывает OutputHandler->ReturnOutputSample(CurrentOutputBuffer, FOutputHandlerAudio::EReturnSampleType::DontSendToQueue)
532   Вызывает CurrentOutputBuffer.Reset()
```

<a id="sym-440864"></a>

## Electra::FAudioDecoderImpl::PrepareAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 536 · function

```
void Electra::FAudioDecoderImpl::PrepareAU(TSharedPtrTS<FDecoderInput> AU)
```

AST · строки 536–582

```
538 Если (!AU->bHasBeenPrepared)
540   Записывает в AU->bHasBeenPrepared значение true
543   Объявляет — FTimeValue StartTime = AU->AccessUnit->PTS;
544   Объявляет — FTimeValue EndTime = AU->AccessUnit->PTS + AU->AccessUnit->Duration;
545   Записывает в AU->PTS значение StartTime.GetAsHNS()
546   Записывает в AU->EndPTS значение EndTime.GetAsHNS()
547   Вызывает AU->StartOverlapDuration.SetToZero()
548   Вызывает AU->EndOverlapDuration.SetToZero()
549   Если (AU->AccessUnit->EarliestPTS.IsValid())
552     Если (EndTime <= AU->AccessUnit->EarliestPTS)
554       Вызывает StartTime.SetToInvalid()
556     Иначе
556       Если (StartTime < AU->AccessUnit->EarliestPTS)
558         Записывает в AU->StartOverlapDuration значение AU->AccessUnit->EarliestPTS - StartTime
559         Записывает в StartTime значение AU->AccessUnit->EarliestPTS
562   Если (StartTime.IsValid() && AU->AccessUnit->LatestPTS.IsValid())
565     Если (StartTime >= AU->AccessUnit->LatestPTS)
567       Вызывает StartTime.SetToInvalid()
569     Иначе
569       Если (EndTime >= AU->AccessUnit->LatestPTS)
571         Записывает в AU->EndOverlapDuration значение EndTime - AU->AccessUnit->LatestPTS
572         Записывает в EndTime значение AU->AccessUnit->LatestPTS
575   Записывает в AU->AdjustedPTS значение StartTime
576   Записывает в AU->AdjustedDuration значение EndTime - StartTime
577   Если (AU->AdjustedDuration <= FTimeValue::GetZero())
579     Вызывает AU->AdjustedPTS.SetToInvalid()
```

<a id="sym-440865"></a>

## Electra::FAudioDecoderImpl::GetAndPrepareInputAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 584 · function

```
FAudioDecoderImpl::EAUChangeFlags Electra::FAudioDecoderImpl::GetAndPrepareInputAU()
```

AST · строки 584–700

```
586 Объявляет — EAUChangeFlags NewAUFlags = EAUChangeFlags::None;
589 Если (bDrainForCodecChange)
591   Возвращает EAUChangeFlags::CodecChange
595 Если (CurrentDecodingState == EDecodingState::Draining)
597   Возвращает NewAUFlags
601 Если (!CurrentAccessUnit.IsValid())
604   Если (InputBufferListener && NextAccessUnits.IsEmpty())
606     Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_AudioDecode)
607     Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, AudioDecode)
608     Объявляет — IAccessUnitBufferListener::FBufferStats stats;
609     Записывает в stats.bEODSignaled значение NextAccessUnits.GetEOD()
610     Записывает в stats.bEODReached значение NextAccessUnits.ReachedEOD()
611     Вызывает ListenerMutex.Lock()
612     Если (InputBufferListener)
614       Вызывает InputBufferListener->DecoderInputNeeded(stats)
616     Вызывает ListenerMutex.Unlock()
620   Если (NextAccessUnits.Wait(1000 * 10))
622     Вызывает NextAccessUnits.Dequeue(CurrentAccessUnit)
623     Если (CurrentAccessUnit.IsValid())
625       Вызывает PrepareAU(CurrentAccessUnit)
627       Если (CurrentAccessUnit->AccessUnit->bTrackChangeDiscontinuity || (!bInDummyDecodeMode && CurrentAccessUnit->AccessUnit->bIsDummyData) || (CurrentSequenceIndex.IsSet() && CurrentSequenceIndex.GetValue() != CurrentAccessUnit->AccessUnit->PTS.GetSequenceIndex()))
631         Обновляет NewAUFlags операцией |= с EAUChangeFlags::Discontinuity
633       Иначе
633         Если (DecoderConfig::bCheckForDTSTimejump && NextExpectedDTSHNS.IsSet() && NextExpectedDTSHNS.GetValue() > CurrentAccessUnit->AccessUnit->DTS.GetAsHNS() + DecoderConfig::BackwardsTimejumpThresholdHNS)
635           Если (DecoderConfig::bDrainDecoderOnDetectedBackwardsTimejump)
637             Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Audio timestamp jumped back unexpectedly by %.4fs. Draining the decoder before continuing."), (NextExpectedDTSHNS.GetValue() - CurrentAccessUnit->AccessUnit->DTS.GetAsHNS()) / 10000000.0))
638             Обновляет NewAUFlags операцией |= с EAUChangeFlags::Discontinuity
640           Иначе
642             Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Audio timestamp jumped back unexpectedly by %.4fs."), (NextExpectedDTSHNS.GetValue() - CurrentAccessUnit->AccessUnit->DTS.GetAsHNS()) / 10000000.0))
645         Иначе
645           Если (DecoderConfig::bCheckForDTSTimejump && NextExpectedDTSHNS.IsSet() && NextExpectedDTSHNS.GetValue() < CurrentAccessUnit->AccessUnit->DTS.GetAsHNS() - DecoderConfig::ForwardTimejumpThresholdHNS)
647             Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Audio timestamp jumped forward unexpectedly by %.4fs."), (CurrentAccessUnit->AccessUnit->DTS.GetAsHNS() - NextExpectedDTSHNS.GetValue()) / 10000000.0))
649       Записывает в CurrentSequenceIndex значение CurrentAccessUnit->AccessUnit->PTS.GetSequenceIndex()
650       Записывает в NextExpectedDTSHNS значение (CurrentAccessUnit->AccessUnit->DTS + CurrentAccessUnit->AccessUnit->Duration).GetAsHNS()
653       Если (CurrentCodecData.IsValid() && CurrentAccessUnit->AccessUnit->AUCodecData.IsValid() && CurrentCodecData->CodecSpecificData != CurrentAccessUnit->AccessUnit->AUCodecData->CodecSpecificData)
655         Если (!bIsAdaptiveDecoder)
657           Обновляет NewAUFlags операцией |= с EAUChangeFlags::CSDChanged
660       Если (CurrentCodecData != CurrentAccessUnit->AccessUnit->AUCodecData && CurrentAccessUnit->AccessUnit->AUCodecData.IsValid())
662         Записывает в CurrentCodecData значение CurrentAccessUnit->AccessUnit->AUCodecData
663         Вызывает CSDOptions.Empty()
665         Объявляет — FCodecTypeFormat ctf = CurrentCodecData->ParsedInfo.ToCodecTypeFormat();
666         Если (CurrentCodecData->RawCSD.Num())
668           Записывает в ctf.DCR значение CurrentCodecData->RawCSD
670         Если (CurrentCodecData->CodecSpecificData.Num())
672           Записывает в ctf.CSD значение CurrentCodecData->CodecSpecificData
675         Если (ctf.DCR.Num())
677           Вызывает CSDOptions.Emplace(TEXT("dcr"), FVariant(ctf.DCR))
679         Если (ctf.CSD.Num())
681           Вызывает CSDOptions.Emplace(TEXT("csd"), FVariant(ctf.CSD))
683         Перебор — for(auto &It : ctf.ExtraBoxes)
685           Объявляет — FString BoxName = MP4Utilities::Printable4CC(It.Key);
686           Вызывает CSDOptions.Emplace(BoxName, It.Value)
691       Если (bIsFirstAccessUnit)
693         Записывает в bIsFirstAccessUnit значение false
694         Записывает в NewAUFlags значение EAUChangeFlags::None
699 Возвращает NewAUFlags
```

<a id="sym-440866"></a>

## Electra::FAudioDecoderImpl::IsCompatibleWith

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 702 · function

```
IElectraDecoder::ECSDCompatibility Electra::FAudioDecoderImpl::IsCompatibleWith()
```

AST · строки 702–738

```
704 Объявляет — IElectraDecoder::ECSDCompatibility Compatibility = IElectraDecoder::ECSDCompatibility::Compatible;
705 Если (DecoderInstance.IsValid() && CurrentAccessUnit.IsValid())
707   Объявляет — TMap<FString, FVariant> TestCSDOptions;
708   Если (CurrentAccessUnit->AccessUnit->AUCodecData.IsValid())
711     Объявляет — FCodecTypeFormat ctf = CurrentAccessUnit->AccessUnit->AUCodecData->ParsedInfo.ToCodecTypeFormat();
712     Если (CurrentAccessUnit->AccessUnit->AUCodecData->RawCSD.Num())
714       Записывает в ctf.DCR значение CurrentAccessUnit->AccessUnit->AUCodecData->RawCSD
716     Если (CurrentAccessUnit->AccessUnit->AUCodecData->CodecSpecificData.Num())
718       Записывает в ctf.CSD значение CurrentAccessUnit->AccessUnit->AUCodecData->CodecSpecificData
721     Если (ctf.DCR.Num())
723       Вызывает TestCSDOptions.Emplace(TEXT("dcr"), FVariant(ctf.DCR))
725     Если (ctf.CSD.Num())
727       Вызывает TestCSDOptions.Emplace(TEXT("csd"), FVariant(ctf.CSD))
729     Перебор — for(auto &It : ctf.ExtraBoxes)
731       Объявляет — FString BoxName = MP4Utilities::Printable4CC(It.Key);
732       Вызывает TestCSDOptions.Emplace(BoxName, It.Value)
734     Записывает в Compatibility значение DecoderInstance->IsCompatibleWith(TestCSDOptions)
737 Возвращает Compatibility
```

<a id="sym-440867"></a>

## Electra::FAudioDecoderImpl::HandleOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 740 · function

```
IElectraDecoder::EOutputStatus Electra::FAudioDecoderImpl::HandleOutput()
```

AST · строки 740–905

```
742 Объявляет — IElectraDecoder::EOutputStatus OutputStatus = IElectraDecoder::EOutputStatus::Available;
743 Если (DecoderInstance.IsValid())
746   Цикл с условием — while(!TerminateThreadSignal.IsSignaled() && !FlushDecoderSignal.IsSignaled() && (OutputStatus = DecoderInstance->HaveOutput()) == IElectraDecoder::EOutputStatus::Available)
748     Если (CheckBackgrounding())
750       Переходит к следующей итерации — continue;
752     Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_AudioConvertOutput)
753     Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, AudioConvertOutput)
756     Если (!CanReceiveOutputFrame())
758       Вызывает NotifyReadyBufferListener(false)
759       Возвращает IElectraDecoder::EOutputStatus::TryAgainLater
763     Если (!CurrentOutputBuffer && OutputHandler)
765       Объявляет — IOutputHandlerBase::EBufferResult bufResult = OutputHandler->ObtainOutputSample(CurrentOutputBuffer);
766       Если (bufResult != IOutputHandlerBase::EBufferResult::Ok && bufResult != IOutputHandlerBase::EBufferResult::NoBuffer)
768         Вызывает PostError(0, TEXT("Failed to acquire sample buffer"), ERRCODE_AUDIO_INTERNAL_COULD_NOT_GET_SAMPLE_BUFFER)
769         Возвращает IElectraDecoder::EOutputStatus::Error
773     Если (!CurrentOutputBuffer)
775       Вызывает NotifyReadyBufferListener(false)
776       Возвращает IElectraDecoder::EOutputStatus::TryAgainLater
779     Вызывает NotifyReadyBufferListener(true)
781     Объявляет — TSharedPtr<IElectraDecoderAudioOutput, ESPMode::ThreadSafe> Output = StaticCastSharedPtr<IElectraDecoderAudioOutput>(DecoderInstance->GetOutput());
783     Если (!Output.IsValid())
785       Выходит из ближайшего цикла или switch — break;
787     Если (Output->GetType() != IElectraDecoderOutput::EType::Audio || !Output->IsInterleaved() || Output->GetSampleFormat() != IElectraDecoderAudioOutput::ESampleFormat::Float)
789       Вызывает PostError(0, TEXT("Could not get decoded output due to decoded format being unsupported"), ERRCODE_AUDIO_INTERNAL_UNSUPPORTED_OUTPUT_FORMAT)
790       Возвращает IElectraDecoder::EOutputStatus::Error
794     Объявляет — TSharedPtrTS<FDecoderInput> MatchingInput;
795     Если (InDecoderInput.Num())
798       Если (InDecoderInput[0]->PTS == Output->GetUserValue())
800         Записывает в MatchingInput значение InDecoderInput[0]
801         Вызывает InDecoderInput.RemoveAt(0)
803       Иначе
806         Цикл — for(int32 i=0; i<InDecoderInput.Num(); ++i)
808           Если (InDecoderInput[i]->PTS == Output->GetUserValue())
810             Записывает в MatchingInput значение InDecoderInput[i]
811             Вызывает InDecoderInput.RemoveAt(i)
812             Выходит из ближайшего цикла или switch — break;
814           Иначе
814             Если (InDecoderInput[i]->PTS + DecoderConfig::RemovalOfOldDecoderInputThresholdHNS < (int64)Output->GetUserValue())
816               Вызывает InDecoderInput.RemoveAt(i)
817               Операция — --i
822     Если (!MatchingInput.IsValid())
824       Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_AUDIO_INTERNAL_FAILED_TO_CONVERT_OUTPUT)
825       Возвращает IElectraDecoder::EOutputStatus::Error
828     Объявляет — const float* PCMBuffer = reinterpret_cast<const float*>(Output->GetData(0));
829     Объявляет — const int32 SamplingRate = Output->GetSampleRate();
830     Объявляет — const int32 NumberOfChannels = Output->GetNumChannels();
831     Объявляет — const int32 NumBytesPerFrame = Output->GetBytesPerFrame();
832     Объявляет — const int32 NumBytesPerSample = Output->GetBytesPerSample();
833     Объявляет — int32 NumSamplesProduced = Output->GetNumFrames();
834     Объявляет — int32 NumDecodedBytes = NumSamplesProduced * NumBytesPerFrame;
836     Записывает в CurrentOutputFormat.SampleRate значение SamplingRate
837     Записывает в CurrentOutputFormat.NumChannels значение NumberOfChannels
838     Если (!ChannelMapper.IsInitialized())
840       Если (NumberOfChannels)
842         Если (ChannelMapper.Initialize(Output))
846         Иначе
848           Вызывает PostError(0, TEXT("Failed to initialize audio channel mapper"), ERRCODE_AUDIO_INTERNAL_UNSUPPORTED_NUMBER_OF_CHANNELS)
849           Возвращает IElectraDecoder::EOutputStatus::Error
852       Иначе
854         Вызывает PostError(0, TEXT("Bad number (0) of decoded audio channels"), ERRCODE_AUDIO_INTERNAL_UNSUPPORTED_NUMBER_OF_CHANNELS)
855         Возвращает IElectraDecoder::EOutputStatus::Error
859     Объявляет — int32 ByteOffsetToFirstSample = 0;
860     Если (MatchingInput->StartOverlapDuration.GetAsHNS() || MatchingInput->EndOverlapDuration.GetAsHNS())
862       Объявляет — int32 SkipStartSampleNum = (int32) (MatchingInput->StartOverlapDuration.GetAsHNS() * SamplingRate / 10000000);
863       Объявляет — int32 SkipEndSampleNum = (int32) (MatchingInput->EndOverlapDuration.GetAsHNS() * SamplingRate / 10000000);
865       Если (SkipStartSampleNum + SkipEndSampleNum < NumSamplesProduced)
867         Записывает в ByteOffsetToFirstSample значение SkipStartSampleNum * NumBytesPerFrame
868         Обновляет NumSamplesProduced операцией -= с SkipStartSampleNum
869         Обновляет NumSamplesProduced операцией -= с SkipEndSampleNum
870         Обновляет NumDecodedBytes операцией -= с (SkipStartSampleNum + SkipEndSampleNum) * NumBytesPerFrame
872       Иначе
874         Записывает в NumSamplesProduced значение 0
875         Записывает в NumDecodedBytes значение 0
879     Объявляет — int32 NumDecodedSamplesPerChannel = NumDecodedBytes / NumBytesPerFrame;
880     Если (NumDecodedSamplesPerChannel)
882       Если (CurrentOutputBuffer->AllocateFor(EMediaAudioSampleFormat::Float, ChannelMapper.GetNumTargetChannels(), NumDecodedSamplesPerChannel))
884         Объявляет — FMediaTimeStamp PTS(MatchingInput->AdjustedPTS.GetAsTimespan(), MatchingInput->AdjustedPTS.GetSequenceIndex());
885         Объявляет — FTimeValue Duration;
886         Вызывает Duration.SetFromND(NumSamplesProduced, SamplingRate)
887         Вызывает CurrentOutputBuffer->SetParameters(SamplingRate, PTS, Duration.GetAsTimespan())
888         Вызывает ChannelMapper.MapChannels(CurrentOutputBuffer->GetWritableBuffer(), CurrentOutputBuffer->GetAllocatedSize(), AdvancePointer(PCMBuffer, ByteOffsetToFirstSample), NumDecodedBytes, NumDecodedSamplesPerChannel)
891       Вызывает OutputHandler->ReturnOutputSample(CurrentOutputBuffer, FOutputHandlerAudio::EReturnSampleType::SendToQueue)
892       Вызывает CurrentOutputBuffer.Reset()
894     Иначе
896       Вызывает ReturnUnusedOutputBuffer()
900 Иначе
900   Если (CurrentDecodingState == EDecodingState::Draining)
902     Записывает в OutputStatus значение IElectraDecoder::EOutputStatus::EndOfData
904 Возвращает OutputStatus
```

<a id="sym-440868"></a>

## Electra::FAudioDecoderImpl::HandleDecoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 907 · function

```
bool Electra::FAudioDecoderImpl::HandleDecoding()
```

AST · строки 907–979

```
909 Записывает в bDrainAfterDecode значение false
910 Если (CurrentAccessUnit.IsValid())
913   Если (!CurrentAccessUnit->AdjustedPTS.IsValid())
917     Записывает в bDrainAfterDecode значение CurrentAccessUnit->AccessUnit->bIsLastInPeriod && !bInDummyDecodeMode
918     Вызывает CurrentAccessUnit.Reset()
919     Возвращает true
922   Если ((bInDummyDecodeMode = CurrentAccessUnit->AccessUnit->bIsDummyData) == true)
924     Объявляет — bool bOk = SendSilenceOrEOS(ESendMode::SendSilence);
925     Вызывает CurrentAccessUnit.Reset()
926     Возвращает bOk
929   Если (!DecoderInstance.IsValid())
931     Если (!InternalDecoderCreate())
933       Возвращает false
937   Если (DecoderInstance.IsValid())
939     Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_AudioDecode)
940     Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, AudioDecode)
942     Объявляет — IElectraDecoder::FInputAccessUnit DecAU;
943     Записывает в DecAU.Data значение CurrentAccessUnit->AccessUnit->AUData
944     Записывает в DecAU.DataSize значение (int32) CurrentAccessUnit->AccessUnit->AUSize
945     Записывает в DecAU.DTS значение CurrentAccessUnit->AccessUnit->DTS.GetAsTimespan()
946     Записывает в DecAU.PTS значение CurrentAccessUnit->AccessUnit->PTS.GetAsTimespan()
947     Записывает в DecAU.Duration значение CurrentAccessUnit->AccessUnit->Duration.GetAsTimespan()
948     Записывает в DecAU.UserValue значение CurrentAccessUnit->PTS
949     Записывает в DecAU.Flags значение CurrentAccessUnit->AccessUnit->bIsSyncSample ? EElectraDecoderFlags::IsSyncSample : EElectraDecoderFlags::None
951     Объявляет — IElectraDecoder::EDecoderError DecErr = DecoderInstance->DecodeAccessUnit(DecAU, CSDOptions);
952     Если (DecErr == IElectraDecoder::EDecoderError::None)
954       Вызывает InDecoderInput.Emplace(CurrentAccessUnit)
955       Вызывает InDecoderInput.StableSort([](const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& a, const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& b) { return a->PTS < b->PTS; })
962       Записывает в bDrainAfterDecode значение CurrentAccessUnit->AccessUnit->bIsLastInPeriod
963       Вызывает CurrentAccessUnit.Reset()
965       Записывает в bIsDecoderClean значение false
967     Иначе
967       Если (DecErr == IElectraDecoder::EDecoderError::NoBuffer)
970         Возвращает true
972       Иначе
974         Возвращает PostError(DecoderInstance->GetError())
978 Возвращает true
```

<a id="sym-440869"></a>

## Electra::FAudioDecoderImpl::HandleDecoding::__anonfbade61c0302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 956 · function

```
Electra::FAudioDecoderImpl::HandleDecoding::__anonfbade61c0302(const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& a, const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& b)
```

Лямбда AST · строки 956–958

```
955 Захват лямбды — []
957 Возвращает a->PTS < b->PTS
```

<a id="sym-440870"></a>

## Electra::FAudioDecoderImpl::SendSilenceOrEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 982 · function

```
bool Electra::FAudioDecoderImpl::SendSilenceOrEOS(ESendMode InSendMode)
```

AST · строки 982–1052

```
985 Если (InSendMode == ESendMode::SendEOS)
987   Возвращает true
989 Вызывает check(CurrentAccessUnit.IsValid())
990 Вызывает check(bIsDecoderClean)
993 Цикл с условием — while(!TerminateThreadSignal.IsSignaled() && !FlushDecoderSignal.IsSignaled())
996   Объявляет — bool bCanRcv = CanReceiveOutputFrame();
997   Если (bCanRcv)
1000     Если (!CurrentOutputBuffer && OutputHandler)
1002       Объявляет — IOutputHandlerBase::EBufferResult bufResult = OutputHandler->ObtainOutputSample(CurrentOutputBuffer);
1003       Если (bufResult != IOutputHandlerBase::EBufferResult::Ok && bufResult != IOutputHandlerBase::EBufferResult::NoBuffer)
1005         Возвращает PostError(0, TEXT("Failed to acquire sample buffer"), ERRCODE_AUDIO_INTERNAL_COULD_NOT_GET_SAMPLE_BUFFER)
1009     Если (CurrentOutputBuffer)
1011       Вызывает NotifyReadyBufferListener(true)
1013       Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_AudioConvertOutput)
1014       Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, AudioConvertOutput)
1016       Объявляет — uint32 NumChannels = CurrentOutputFormat.NumChannels ? CurrentOutputFormat.NumChannels : 2;
1017       Объявляет — uint32 SampleRate = CurrentOutputFormat.SampleRate ? CurrentOutputFormat.SampleRate : 48000;
1018       Объявляет — uint32 SamplesPerBlock = CurrentAccessUnit->AdjustedDuration.IsValid() ? CurrentAccessUnit->AdjustedDuration.GetAsHNS() * SampleRate / 10000000 : 0;
1019       Объявляет — uint32 EmptySize = NumChannels * sizeof(float) * SamplesPerBlock;
1020       Если (EmptySize)
1022         Если (CurrentOutputBuffer->AllocateFor(EMediaAudioSampleFormat::Float, NumChannels, SamplesPerBlock))
1024           Объявляет — FMediaTimeStamp PTS(CurrentAccessUnit->AdjustedPTS.GetAsTimespan(), CurrentAccessUnit->AdjustedPTS.GetSequenceIndex());
1025           Объявляет — FTimeValue Duration;
1026           Вызывает Duration.SetFromND(SamplesPerBlock, SampleRate)
1027           Вызывает CurrentOutputBuffer->SetParameters(SampleRate, PTS, Duration.GetAsTimespan())
1028           Вызывает FMemory::Memzero(CurrentOutputBuffer->GetWritableBuffer(), CurrentOutputBuffer->GetAllocatedSize())
1030         Вызывает OutputHandler->ReturnOutputSample(CurrentOutputBuffer, FOutputHandlerAudio::EReturnSampleType::SendToQueue)
1031         Вызывает CurrentOutputBuffer.Reset()
1033       Иначе
1035         Вызывает ReturnUnusedOutputBuffer()
1037       Возвращает true
1039     Иначе
1041       Вызывает NotifyReadyBufferListener(false)
1042       Вызывает FMediaRunnable::SleepMilliseconds(10)
1045   Иначе
1047     Вызывает NotifyReadyBufferListener(false)
1048     Вызывает FMediaRunnable::SleepMilliseconds(10)
1051 Возвращает true
```

<a id="sym-440871"></a>

## Electra::FAudioDecoderImpl::StartDraining

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 1055 · function

```
void Electra::FAudioDecoderImpl::StartDraining(EDecodingState InNextStateAfterDraining)
```

AST · строки 1055–1075

```
1057 Если (CurrentDecodingState == EDecodingState::NormalDecoding)
1061   Если (!bIsDecoderClean && DecoderInstance.IsValid())
1063     Объявляет — IElectraDecoder::EDecoderError DecErr = DecoderInstance->SendEndOfData();
1064     Если (DecErr != IElectraDecoder::EDecoderError::None)
1066       Вызывает PostError(DecoderInstance->GetError())
1071   Записывает в CurrentDecodingState значение EDecodingState::Draining
1072   Записывает в NextDecodingStateAfterDrain значение InNextStateAfterDraining
1073   Записывает в bIsDecoderClean значение true
```

<a id="sym-440872"></a>

## Electra::FAudioDecoderImpl::CheckForFlush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 1078 · function

```
bool Electra::FAudioDecoderImpl::CheckForFlush()
```

AST · строки 1078–1105

```
1081 Если (FlushDecoderSignal.IsSignaled())
1083   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_AudioDecode)
1084   Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, AudioDecode)
1085   Если (DecoderInstance.IsValid())
1087     Вызывает DecoderInstance->Flush()
1089   Вызывает ReturnUnusedOutputBuffer()
1090   Вызывает NextAccessUnits.Empty()
1091   Вызывает InDecoderInput.Empty()
1092   Вызывает CurrentSequenceIndex.Reset()
1093   Вызывает NextExpectedDTSHNS.Reset()
1094   Вызывает CurrentAccessUnit.Reset()
1095   Вызывает CurrentOutputFormat.Reset()
1096   Записывает в bIsDecoderClean значение true
1097   Записывает в bInDummyDecodeMode значение false
1098   Записывает в CurrentDecodingState значение EDecodingState::NormalDecoding
1100   Вызывает FlushDecoderSignal.Reset()
1101   Вызывает DecoderFlushedSignal.Signal()
1102   Возвращает true
1104 Возвращает false
```

<a id="sym-440873"></a>

## Electra::FAudioDecoderImpl::CheckBackgrounding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 1107 · function

```
bool Electra::FAudioDecoderImpl::CheckBackgrounding()
```

AST · строки 1107–1129

```
1110 Если (!ApplicationRunningSignal.IsSignaled())
1112   Вызывает UE_LOGF(LogElectraPlayer, Log, "FAudioDecoderImpl(%p): OnSuspending", this)
1113   Если (DecoderInstance.IsValid())
1115     Вызывает DecoderInstance->Suspend()
1117   Вызывает ApplicationSuspendConfirmedSignal.Signal()
1118   Цикл с условием — while(!ApplicationRunningSignal.WaitTimeout(100 * 1000) && !TerminateThreadSignal.IsSignaled())
1121   Вызывает UE_LOGF(LogElectraPlayer, Log, "FAudioDecoderImpl(%p): OnResuming", this)
1122   Если (DecoderInstance.IsValid())
1124     Вызывает DecoderInstance->Resume()
1126   Возвращает true
1128 Возвращает false
```

<a id="sym-440874"></a>

## Electra::FAudioDecoderImpl::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.cpp, строка 1132 · function

```
void Electra::FAudioDecoderImpl::WorkerThread()
```

AST · строки 1132–1317

```
1134 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
1136 Вызывает ApplicationRunningSignal.Signal()
1137 Вызывает ApplicationSuspendConfirmedSignal.Reset()
1139 Записывает в bError значение false
1140 Вызывает CurrentOutputBuffer.Reset()
1141 Записывает в bIsFirstAccessUnit значение true
1142 Записывает в bInDummyDecodeMode значение false
1143 Записывает в bIsAdaptiveDecoder значение false
1144 Записывает в bDrainAfterDecode значение false
1145 Записывает в bIsDecoderClean значение true
1146 Записывает в CurrentDecodingState значение EDecodingState::NormalDecoding
1148 Вызывает CreateDecoderOutputPool()
1150 Цикл с условием — while(!TerminateThreadSignal.IsSignaled())
1152   Если (CheckBackgrounding())
1154     Переходит к следующей итерации — continue;
1158   Если (CheckForFlush())
1160     Переходит к следующей итерации — continue;
1164   Объявляет — EAUChangeFlags NewAUFlags = GetAndPrepareInputAU();
1166   Если (!bError)
1169     Если ((NewAUFlags & EAUChangeFlags::CSDChanged) != EAUChangeFlags::None)
1172       Если (!bIsAdaptiveDecoder)
1174         Объявляет — IElectraDecoder::ECSDCompatibility Compatibility = IsCompatibleWith();
1175         Если (Compatibility == IElectraDecoder::ECSDCompatibility::Drain || Compatibility == IElectraDecoder::ECSDCompatibility::DrainAndReset)
1177           Вызывает StartDraining(Compatibility == IElectraDecoder::ECSDCompatibility::Drain ? EDecodingState::NormalDecoding : EDecodingState::NeedsReset)
1182     Иначе
1182       Если ((NewAUFlags & EAUChangeFlags::Discontinuity) != EAUChangeFlags::None)
1184         Вызывает StartDraining(EDecodingState::NormalDecoding)
1187       Иначе
1187         Если ((NewAUFlags & EAUChangeFlags::CodecChange) != EAUChangeFlags::None)
1189           Вызывает StartDraining(EDecodingState::CodecChange)
1193     Если (CurrentDecodingState == EDecodingState::Draining)
1195       Объявляет — IElectraDecoder::EOutputStatus OS = HandleOutput();
1196       Если (OS == IElectraDecoder::EOutputStatus::Error)
1198         Записывает в bError значение true
1200       Иначе
1200         Если (OS == IElectraDecoder::EOutputStatus::TryAgainLater)
1202           Вызывает FMediaRunnable::SleepMilliseconds(10)
1204         Иначе
1204           Если (OS == IElectraDecoder::EOutputStatus::EndOfData || OS == IElectraDecoder::EOutputStatus::NeedInput)
1207             Если (OS == IElectraDecoder::EOutputStatus::EndOfData)
1209               Вызывает SendSilenceOrEOS(ESendMode::SendEOS)
1213             Вызывает InDecoderInput.Empty()
1214             Вызывает ChannelMapper.Reset()
1216             Записывает в CurrentDecodingState значение NextDecodingStateAfterDrain
1221     Если (CurrentDecodingState == EDecodingState::CodecChange)
1224       Выходит из ближайшего цикла или switch — break;
1228     Если (CurrentDecodingState == EDecodingState::NeedsReset)
1230       Если (DecoderInstance.IsValid())
1232         Если (!DecoderInstance->ResetToCleanStart())
1234           Вызывает InternalDecoderDestroy()
1237       Записывает в CurrentDecodingState значение EDecodingState::NormalDecoding
1241     Если (CurrentDecodingState == EDecodingState::NormalDecoding)
1243       Если (HandleOutput() == IElectraDecoder::EOutputStatus::TryAgainLater)
1245         Вызывает FMediaRunnable::SleepMilliseconds(10)
1247       Вызывает HandleDecoding()
1249       Если (bDrainAfterDecode)
1251         Вызывает StartDraining(EDecodingState::NormalDecoding)
1255       Если (NextAccessUnits.ReachedEOD())
1257         Если (bInDummyDecodeMode)
1259           Вызывает SendSilenceOrEOS(ESendMode::SendEOS)
1260           Записывает в CurrentDecodingState значение EDecodingState::NormalDecoding
1261           Записывает в bInDummyDecodeMode значение false
1263         Иначе
1263           Если (!bIsDecoderClean)
1265             Вызывает StartDraining(EDecodingState::NormalDecoding)
1267           Иначе
1269             Вызывает NotifyReadyBufferListener(true)
1270             Вызывает FMediaRunnable::SleepMilliseconds(10)
1275   Иначе
1277     Если (CurrentAccessUnit.IsValid() && CurrentAccessUnit->AccessUnit->Duration.IsValid())
1279       Вызывает FMediaRunnable::SleepMicroseconds(CurrentAccessUnit->AccessUnit->Duration.GetAsMicroseconds())
1281     Иначе
1283       Вызывает FMediaRunnable::SleepMilliseconds(10)
1285     Вызывает CurrentAccessUnit.Reset()
1289 Вызывает ReturnUnusedOutputBuffer()
1291 Вызывает InternalDecoderDestroy()
1292 Вызывает DestroyDecoderOutputPool()
1295 Вызывает NextAccessUnits.Empty()
1296 Вызывает InDecoderInput.Empty()
1297 Вызывает CurrentSequenceIndex.Reset()
1298 Вызывает NextExpectedDTSHNS.Reset()
1299 Вызывает CurrentOutputFormat.Reset()
1300 Вызывает CurrentCodecData.Reset()
1301 Вызывает ChannelMapper.Reset()
1304 Если (bDrainForCodecChange)
1307   Вызывает SessionServices->SendMessageToPlayer(FDecoderMessage::Create(FDecoderMessage::EReason::DrainingFinished, this, EStreamType::Audio))
1309   Цикл с условием — while(!TerminateThreadSignal.IsSignaled())
1311     Если (FlushDecoderSignal.WaitTimeoutAndReset(1000 * 10))
1313       Вызывает DecoderFlushedSignal.Signal()
```

<a id="sym-440875"></a>

## Electra::IAudioDecoder::CanDecodeStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 20 · prototype

```
bool Electra::IAudioDecoder::CanDecodeStream(const FStreamCodecInformation & InCodecInfo)
```

[Разбор связанной реализации](symbols-0441.md#sym-440832)

<a id="sym-440876"></a>

## Electra::IAudioDecoder::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 22 · prototype

```
IAudioDecoder * Electra::IAudioDecoder::Create()
```

[Разбор связанной реализации](symbols-0441.md#sym-440833)

<a id="sym-440877"></a>

## Electra::IAudioDecoder::~IAudioDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 24 · prototype

```
Electra::IAudioDecoder::~IAudioDecoder()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440878"></a>

## Electra::IAudioDecoder::SetOutputHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 26 · prototype

```
void Electra::IAudioDecoder::SetOutputHandler(TSharedPtr<FOutputHandlerAudio,ESPMode::ThreadSafe> InOutputHandler)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440879"></a>

## Electra::IAudioDecoder::SetPlayerSessionServices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 28 · prototype

```
void Electra::IAudioDecoder::SetPlayerSessionServices(IPlayerSessionServices * SessionServices)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440880"></a>

## Electra::IAudioDecoder::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 30 · prototype

```
void Electra::IAudioDecoder::Open(TSharedPtrTS<FAccessUnit::CodecData> InCodecData)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440881"></a>

## Electra::IAudioDecoder::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 31 · prototype

```
void Electra::IAudioDecoder::Close()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440882"></a>

## Electra::IAudioDecoder::DrainForCodecChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 32 · prototype

```
void Electra::IAudioDecoder::DrainForCodecChange()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440883"></a>

## Electra::IAudioDecoder::SuspendOrResumeDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 38 · prototype

```
void Electra::IAudioDecoder::SuspendOrResumeDecoder(bool bSuspend,const FParamDict & InOptions)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440884"></a>

## Electra::IAudioDecoder::AUdataPushAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 44 · prototype

```
void Electra::IAudioDecoder::AUdataPushAU(FAccessUnit * AccessUnit)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440885"></a>

## Electra::IAudioDecoder::AUdataPushEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 46 · prototype

```
void Electra::IAudioDecoder::AUdataPushEOD()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440886"></a>

## Electra::IAudioDecoder::AUdataClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 48 · prototype

```
void Electra::IAudioDecoder::AUdataClearEOD()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440887"></a>

## Electra::IAudioDecoder::AUdataFlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 50 · prototype

```
void Electra::IAudioDecoder::AUdataFlushEverything()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440888"></a>

## Electra::IAudioDecoder::SetAUInputBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 56 · prototype

```
void Electra::IAudioDecoder::SetAUInputBufferListener(IAccessUnitBufferListener * Listener)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440889"></a>

## Electra::IAudioDecoder::SetReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/AudioDecoder.h, строка 61 · prototype

```
void Electra::IAudioDecoder::SetReadyBufferListener(IDecoderOutputBufferListener * Listener)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440890"></a>

## Electra::IDecoderBase::~IDecoderBase

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 37 · prototype

```
Electra::IDecoderBase::~IDecoderBase()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440891"></a>

## Electra::IDecoderAUBufferDiags::~IDecoderAUBufferDiags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 48 · prototype

```
Electra::IDecoderAUBufferDiags::~IDecoderAUBufferDiags()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440892"></a>

## Electra::IDecoderAUBufferDiags::SetAUInputBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 49 · prototype

```
void Electra::IDecoderAUBufferDiags::SetAUInputBufferListener(IAccessUnitBufferListener * Listener)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440893"></a>

## Electra::IDecoderReadyBufferDiags::~IDecoderReadyBufferDiags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 59 · prototype

```
Electra::IDecoderReadyBufferDiags::~IDecoderReadyBufferDiags()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440894"></a>

## Electra::IDecoderReadyBufferDiags::SetReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 60 · prototype

```
void Electra::IDecoderReadyBufferDiags::SetReadyBufferListener(IDecoderOutputBufferListener * Listener)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440895"></a>

## Electra::FDecoderMessage::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 74 · function

```
TSharedPtrTS<IPlayerMessage> Electra::FDecoderMessage::Create(EReason InReason,IDecoderBase * InDecoderInstance,EStreamType InStreamType,FStreamCodecInformation::ECodec InCodec=FStreamCodecInformation::ECodec::Unknown)
```

AST · строки 74–78

```
76 Объявляет — TSharedPtrTS<FDecoderMessage> p(new FDecoderMessage(InReason, InDecoderInstance, InStreamType, InCodec));
77 Возвращает p
```

<a id="sym-440896"></a>

## Electra::FDecoderMessage::Type

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 80 · function

```
const FString & Electra::FDecoderMessage::Type()
```

Границы Ctags · строки 80–84

```
82 Объявляет — static FString TypeName("Decoder");
83 Возвращает TypeName
```

<a id="sym-440897"></a>

## Electra::FDecoderMessage::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 86 · function

```
const FString & Electra::FDecoderMessage::GetType() const
```

Возвращает результат Type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–89

```
88 Возвращает Type()
```

<a id="sym-440898"></a>

## Electra::FDecoderMessage::GetReason

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 91 · function

```
EReason Electra::FDecoderMessage::GetReason() const
```

AST · строки 91–94

```
93 Возвращает Reason
```

<a id="sym-440899"></a>

## Electra::FDecoderMessage::GetDecoderInstance

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 96 · function

```
IDecoderBase * Electra::FDecoderMessage::GetDecoderInstance() const
```

AST · строки 96–99

```
98 Возвращает DecoderInstance
```

<a id="sym-440900"></a>

## Electra::FDecoderMessage::GetStreamType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 101 · function

```
EStreamType Electra::FDecoderMessage::GetStreamType() const
```

AST · строки 101–104

```
103 Возвращает StreamType
```

<a id="sym-440901"></a>

## Electra::FDecoderMessage::GetCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 106 · function

```
FStreamCodecInformation::ECodec Electra::FDecoderMessage::GetCodec() const
```

AST · строки 106–109

```
108 Возвращает Codec
```

<a id="sym-440902"></a>

## Electra::FDecoderMessage::FDecoderMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/DecoderBase.h, строка 112 · function

```
Electra::FDecoderMessage::FDecoderMessage(EReason InReason,IDecoderBase * InDecoderInstance,EStreamType InStreamType,FStreamCodecInformation::ECodec InCodec)
```

AST · строки 112–118

```
113 Инициализирует — : Codec(InCodec) , DecoderInstance(InDecoderInstance) , StreamType(InStreamType) , Reason(InReason)
117 Пустое тело функции.
```

<a id="sym-440903"></a>

## Electra::FSubtitleDecoderPlugins::Get

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 29 · function

```
FSubtitleDecoderPlugins & Electra::FSubtitleDecoderPlugins::Get()
```

Границы Ctags · строки 29–34

```
31 Объявляет — static FSubtitleDecoderPlugins This;
32 Вызывает This.CollectSupportedDecoderPlugins()
33 Возвращает This
```

<a id="sym-440904"></a>

## Electra::FSubtitleDecoderPlugins::IsSupported

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 36 · prototype

```
bool Electra::FSubtitleDecoderPlugins::IsSupported(const FString & CodecName)
```

[Разбор связанной реализации](symbols-0441.md#sym-440908)

<a id="sym-440905"></a>

## Electra::FSubtitleDecoderPlugins::CreateDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 37 · prototype

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> Electra::FSubtitleDecoderPlugins::CreateDecoder(const FString & CodecName)
```

[Разбор связанной реализации](symbols-0441.md#sym-440909)

<a id="sym-440906"></a>

## Electra::FSubtitleDecoderPlugins::CollectSupportedDecoderPlugins

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 46 · prototype

```
void Electra::FSubtitleDecoderPlugins::CollectSupportedDecoderPlugins()
```

[Разбор связанной реализации](symbols-0441.md#sym-440907)

<a id="sym-440907"></a>

## Electra::FSubtitleDecoderPlugins::CollectSupportedDecoderPlugins

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 54 · function

```
void Electra::FSubtitleDecoderPlugins::CollectSupportedDecoderPlugins()
```

AST · строки 54–92

```
56 Объявляет — FScopeLock lock(&Lock);
57 Если (!bIsValidList)
60   Вызывает IModularFeatures::Get().LockModularFeatureList()
61   Объявляет — TArray<IElectraSubtitleModularFeature*> PluginImplementations = IModularFeatures::Get().GetModularFeatureImplementations<IElectraSubtitleModularFeature>(IElectraSubtitlesModule::GetModularFeatureName());
62   Вызывает IModularFeatures::Get().UnlockModularFeatureList()
63   Перебор — for(auto &Plugin : PluginImplementations)
65     Если (!Plugin)
67       Переходит к следующей итерации — continue;
70     Объявляет — TArray<FString> CodecNames;
71     Вызывает Plugin->GetSupportedFormats(CodecNames)
72     Перебор — for(auto &CodecName : CodecNames)
74       Объявляет — int32 Prio = Plugin->GetPriorityForFormat(CodecName);
75       Объявляет — bool bAdd = true;
76       Перебор — for(auto &cp : CodecPlugins)
78         Если (cp.Key.Equals(CodecName) && Prio < cp.Value.Priority)
80           Записывает в bAdd значение false
81           Выходит из ближайшего цикла или switch — break;
84       Если (bAdd)
86         Вызывает CodecPlugins.Emplace(CodecName, FCodecPlugin( {Plugin, Prio} ))
90   Записывает в bIsValidList значение true
```

<a id="sym-440908"></a>

## Electra::FSubtitleDecoderPlugins::IsSupported

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 94 · function

```
bool Electra::FSubtitleDecoderPlugins::IsSupported(const FString & CodecName)
```

AST · строки 94–99

```
96 Вызывает CollectSupportedDecoderPlugins()
97 Объявляет — FScopeLock lock(&Lock);
98 Возвращает CodecPlugins.Contains(CodecName)
```

<a id="sym-440909"></a>

## Electra::FSubtitleDecoderPlugins::CreateDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 101 · function

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> Electra::FSubtitleDecoderPlugins::CreateDecoder(const FString & CodecName)
```

AST · строки 101–111

```
103 Вызывает CollectSupportedDecoderPlugins()
104 Объявляет — FScopeLock lock(&Lock);
105 Объявляет — FCodecPlugin* Plugin = CodecPlugins.Find(CodecName);
106 Если (Plugin && Plugin->Plugin)
108   Возвращает Plugin->Plugin->CreateDecoderForFormat(CodecName)
110 Возвращает nullptr
```

<a id="sym-440910"></a>

## Electra::FSubtitleDecoder::IsSupported

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 127 · prototype

```
bool Electra::FSubtitleDecoder::IsSupported(const FString & MimeType,const FString & Codec)
```

[Разбор связанной реализации](symbols-0441.md#sym-440935)

<a id="sym-440911"></a>

## Electra::FSubtitleDecoder::FSubtitleDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 129 · prototype

```
Electra::FSubtitleDecoder::FSubtitleDecoder(TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> InPluginDecoder)
```

[Разбор связанной реализации](symbols-0441.md#sym-440936)

<a id="sym-440912"></a>

## Electra::FSubtitleDecoder::~FSubtitleDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 130 · prototype

```
Electra::FSubtitleDecoder::~FSubtitleDecoder()
```

[Разбор связанной реализации](symbols-0441.md#sym-440937)

<a id="sym-440913"></a>

## Electra::FSubtitleDecoder::SetPlayerSessionServices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 132 · prototype

```
void Electra::FSubtitleDecoder::SetPlayerSessionServices(IPlayerSessionServices * SessionServices)
```

[Разбор связанной реализации](symbols-0441.md#sym-440938)

<a id="sym-440914"></a>

## Electra::FSubtitleDecoder::SetMediaSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 133 · prototype

```
void Electra::FSubtitleDecoder::SetMediaSamples(TSharedPtr<FMediaSamples,ESPMode::ThreadSafe> InMediaSamples)
```

[Разбор связанной реализации](symbols-0441.md#sym-440939)

<a id="sym-440915"></a>

## Electra::FSubtitleDecoder::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 135 · prototype

```
void Electra::FSubtitleDecoder::Open(const FParamDict & Options)
```

[Разбор связанной реализации](symbols-0441.md#sym-440940)

<a id="sym-440916"></a>

## Electra::FSubtitleDecoder::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 136 · prototype

```
void Electra::FSubtitleDecoder::Close()
```

[Разбор связанной реализации](symbols-0441.md#sym-440941)

<a id="sym-440917"></a>

## Electra::FSubtitleDecoder::Start

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 137 · prototype

```
void Electra::FSubtitleDecoder::Start()
```

[Разбор связанной реализации](symbols-0441.md#sym-440942)

<a id="sym-440918"></a>

## Electra::FSubtitleDecoder::Stop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 138 · prototype

```
void Electra::FSubtitleDecoder::Stop()
```

[Разбор связанной реализации](symbols-0441.md#sym-440943)

<a id="sym-440919"></a>

## Electra::FSubtitleDecoder::UpdatePlaybackPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 139 · prototype

```
void Electra::FSubtitleDecoder::UpdatePlaybackPosition(FTimeValue InAbsolutePosition,FTimeValue InLocalPosition)
```

[Разбор связанной реализации](symbols-0441.md#sym-440944)

<a id="sym-440920"></a>

## Electra::FSubtitleDecoder::GetStreamedDeliveryTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 141 · prototype

```
FTimeValue Electra::FSubtitleDecoder::GetStreamedDeliveryTimeOffset()
```

[Разбор связанной реализации](symbols-0441.md#sym-440945)

<a id="sym-440921"></a>

## Electra::FSubtitleDecoder::AUdataPushAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 143 · prototype

```
void Electra::FSubtitleDecoder::AUdataPushAU(FAccessUnit * AccessUnit)
```

[Разбор связанной реализации](symbols-0441.md#sym-440948)

<a id="sym-440922"></a>

## Electra::FSubtitleDecoder::AUdataPushEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 144 · prototype

```
void Electra::FSubtitleDecoder::AUdataPushEOD()
```

[Разбор связанной реализации](symbols-0441.md#sym-440949)

<a id="sym-440923"></a>

## Electra::FSubtitleDecoder::AUdataClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 145 · prototype

```
void Electra::FSubtitleDecoder::AUdataClearEOD()
```

[Разбор связанной реализации](symbols-0441.md#sym-440950)

<a id="sym-440924"></a>

## Electra::FSubtitleDecoder::AUdataFlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 146 · prototype

```
void Electra::FSubtitleDecoder::AUdataFlushEverything()
```

[Разбор связанной реализации](symbols-0441.md#sym-440951)

<a id="sym-440925"></a>

## Electra::FSubtitleDecoder::SetIsSideloaded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 148 · function

```
void Electra::FSubtitleDecoder::SetIsSideloaded(bool bInIsSideloaded)
```

Выполняет присваивание CurrentConfig.bIsSideloaded из bInIsSideloaded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в CurrentConfig.bIsSideloaded значение bInIsSideloaded
```

<a id="sym-440926"></a>

## Electra::FSubtitleDecoder::SetSourceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 152 · function

```
void Electra::FSubtitleDecoder::SetSourceID(const FString & InID)
```

Выполняет присваивание CurrentConfig.SourceID из InID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в CurrentConfig.SourceID значение InID
```

<a id="sym-440927"></a>

## Electra::FSubtitleDecoder::SetCSD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 156 · function

```
void Electra::FSubtitleDecoder::SetCSD(const TArray<uint8> InRawCSD)
```

Выполняет присваивание CurrentConfig.RawCSD из InRawCSD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в CurrentConfig.RawCSD значение InRawCSD
```

<a id="sym-440928"></a>

## Electra::FSubtitleDecoder::SetCodecInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 160 · function

```
void Electra::FSubtitleDecoder::SetCodecInfo(const FStreamCodecInformation & InCodecInfo)
```

Выполняет присваивание CurrentConfig.CodecInfo из InCodecInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в CurrentConfig.CodecInfo значение InCodecInfo
```

<a id="sym-440929"></a>

## Electra::FSubtitleDecoder::ResetForTrackChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 165 · prototype

```
bool Electra::FSubtitleDecoder::ResetForTrackChange(FAccessUnit * AccessUnit)
```

[Разбор связанной реализации](symbols-0441.md#sym-440947)

<a id="sym-440930"></a>

## Electra::FSubtitleDecoder::OnDecodedSubtitleReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 169 · prototype

```
void Electra::FSubtitleDecoder::OnDecodedSubtitleReceived(ISubtitleDecoderOutputPtr DecodedSubtitle)
```

[Разбор связанной реализации](symbols-0441.md#sym-440946)

<a id="sym-440931"></a>

## Electra::FSubtitleDecoder::FlushSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 170 · prototype

```
void Electra::FSubtitleDecoder::FlushSamples()
```

[Разбор связанной реализации](symbols-0441.md#sym-440952)

<a id="sym-440932"></a>

## Electra::FSubtitleDecoder::FCurrentConfig::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 187 · function

```
void Electra::FSubtitleDecoder::FCurrentConfig::Reset()
```

AST · строки 187–193

```
189 Вызывает CodecInfo.Clear()
190 Вызывает RawCSD.Empty()
191 Вызывает SourceID.Empty()
192 Записывает в bIsSideloaded значение false
```

<a id="sym-440933"></a>

## Electra::ISubtitleDecoder::IsSupported

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 198 · function

```
bool Electra::ISubtitleDecoder::IsSupported(const FString & MimeType,const FString & Codec)
```

Возвращает результат FSubtitleDecoder::IsSupported с аргументами MimeType, Codec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает FSubtitleDecoder::IsSupported(MimeType, Codec)
```

<a id="sym-440934"></a>

## Electra::ISubtitleDecoder::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 203 · function

```
ISubtitleDecoder * Electra::ISubtitleDecoder::Create(FAccessUnit * AccessUnit)
```

AST · строки 203–230

```
205 Вызывает check(AccessUnit)
206 Если (AccessUnit && AccessUnit->AUCodecData.IsValid())
208   Объявляет — TSharedPtr<IElectraSubtitleDecoder, ESPMode::ThreadSafe> PluginDecoder;
211   Если (AccessUnit->bIsSideloaded)
213     Записывает в PluginDecoder значение FSubtitleDecoderPlugins::Get().CreateDecoder(AccessUnit->AUCodecData->ParsedInfo.GetMimeType())
215   Если (!PluginDecoder.IsValid())
217     Записывает в PluginDecoder значение FSubtitleDecoderPlugins::Get().CreateDecoder(AccessUnit->AUCodecData->ParsedInfo.GetCodecSpecifierRFC6381())
219   Если (PluginDecoder.IsValid())
221     Объявляет — FSubtitleDecoder* Decoder = new FSubtitleDecoder(MoveTemp(PluginDecoder));
222     Вызывает Decoder->SetIsSideloaded(AccessUnit->bIsSideloaded)
223     Вызывает Decoder->SetSourceID(AccessUnit->BufferSourceInfo.IsValid() ? AccessUnit->BufferSourceInfo->PeriodAdaptationSetID : FString())
224     Вызывает Decoder->SetCSD(AccessUnit->AUCodecData->RawCSD)
225     Вызывает Decoder->SetCodecInfo(AccessUnit->AUCodecData->ParsedInfo)
226     Возвращает Decoder
229 Возвращает nullptr
```

<a id="sym-440935"></a>

## Electra::FSubtitleDecoder::IsSupported

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 233 · function

```
bool Electra::FSubtitleDecoder::IsSupported(const FString & MimeType,const FString & Codec)
```

AST · строки 233–242

```
235 Если (MimeType.IsEmpty() && Codec.IsEmpty())
237   Возвращает false
239 Объявляет — bool bMime = MimeType.Len() ? FSubtitleDecoderPlugins::Get().IsSupported(MimeType) : false;
240 Объявляет — bool bCodec = Codec.Len() ? FSubtitleDecoderPlugins::Get().IsSupported(Codec) : false;
241 Возвращает bMime || bCodec
```

<a id="sym-440936"></a>

## Electra::FSubtitleDecoder::FSubtitleDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 245 · function

```
Electra::FSubtitleDecoder::FSubtitleDecoder(TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> InPluginDecoder)
```

AST · строки 245–249

```
246 Инициализирует — : PluginDecoder(InPluginDecoder)
248 Вызывает DeliveryOffset.SetToZero()
```

<a id="sym-440937"></a>

## Electra::FSubtitleDecoder::~FSubtitleDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 251 · function

```
Electra::FSubtitleDecoder::~FSubtitleDecoder()
```

AST · строки 251–253

```
252 Пустое тело функции.
```

<a id="sym-440938"></a>

## Electra::FSubtitleDecoder::SetPlayerSessionServices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 255 · function

```
void Electra::FSubtitleDecoder::SetPlayerSessionServices(IPlayerSessionServices * InSessionServices)
```

Выполняет присваивание PlayerSessionServices из InSessionServices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в PlayerSessionServices значение InSessionServices
```

<a id="sym-440939"></a>

## Electra::FSubtitleDecoder::SetMediaSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 260 · function

```
void Electra::FSubtitleDecoder::SetMediaSamples(TSharedPtr<FMediaSamples,ESPMode::ThreadSafe> InMediaSamples)
```

AST · строки 260–263

```
262 Записывает в CurrentMediaSamples значение MoveTemp(InMediaSamples)
```

<a id="sym-440940"></a>

## Electra::FSubtitleDecoder::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 265 · function

```
void Electra::FSubtitleDecoder::Open(const FParamDict & Options)
```

AST · строки 265–292

```
267 Вызывает check(PlayerSessionServices)
268 Вызывает check(PluginDecoder.IsValid())
269 Если (PluginDecoder.IsValid())
271   Записывает в PluginDecoderOptions значение Options
272   Объявляет — FParamDict Addtl(Options);
273   Вызывает Addtl.Set(SubtitleOptionKeys::Width, FVariantValue((int64) CurrentConfig.CodecInfo.GetResolution().Width))
274   Вызывает Addtl.Set(SubtitleOptionKeys::Height, FVariantValue((int64) CurrentConfig.CodecInfo.GetResolution().Height))
275   Вызывает Addtl.Set(SubtitleOptionKeys::OffsetX, FVariantValue((int64) CurrentConfig.CodecInfo.GetTranslation().GetX()))
276   Вызывает Addtl.Set(SubtitleOptionKeys::OffsetY, FVariantValue((int64) CurrentConfig.CodecInfo.GetTranslation().GetY()))
277   Вызывает Addtl.Set(SubtitleOptionKeys::Timescale, FVariantValue((int64) CurrentConfig.CodecInfo.GetFrameRate().GetDenominator()))
278   Если (PluginDecoder->InitializeStreamWithCSD(CurrentConfig.RawCSD, Addtl))
280     Записывает в DeliveryOffset значение PluginDecoder->GetStreamedDeliveryTimeOffset()
281     Записывает в ReceiveDelegateHandle значение PluginDecoder->GetParsedSubtitleReceiveDelegate().AddRaw(this, &FSubtitleDecoder::OnDecodedSubtitleReceived)
283   Иначе
285     Вызывает PlayerSessionServices->PostError(FErrorDetail().SetFacility(Facility::EFacility::SubtitleDecoder).SetCode(1).SetError(UEMEDIA_ERROR_INTERNAL).SetMessage(FString::Printf(TEXT("Subtitle decoder plugin failed to initialize with CSD"))))
288 Иначе
290   Вызывает PlayerSessionServices->PostError(FErrorDetail().SetFacility(Facility::EFacility::SubtitleDecoder).SetCode(1).SetError(UEMEDIA_ERROR_INTERNAL).SetMessage(FString::Printf(TEXT("No suitable subtitle decoder plugin found"))))
```

<a id="sym-440941"></a>

## Electra::FSubtitleDecoder::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 294 · function

```
void Electra::FSubtitleDecoder::Close()
```

AST · строки 294–305

```
296 Если (ReceiveDelegateHandle.IsValid())
298   Вызывает check(PluginDecoder.IsValid())
299   Вызывает PluginDecoder->GetParsedSubtitleReceiveDelegate().Remove(ReceiveDelegateHandle)
300   Вызывает ReceiveDelegateHandle.Reset()
302 Вызывает CurrentMediaSamples.Reset()
303 Вызывает PluginDecoder.Reset()
304 Вызывает CurrentConfig.Reset()
```

<a id="sym-440942"></a>

## Electra::FSubtitleDecoder::Start

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 307 · function

```
void Electra::FSubtitleDecoder::Start()
```

AST · строки 307–314

```
309 Если (PluginDecoder.IsValid())
311   Вызывает PluginDecoder->Start()
313 Записывает в bIsStarted значение true
```

<a id="sym-440943"></a>

## Electra::FSubtitleDecoder::Stop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 316 · function

```
void Electra::FSubtitleDecoder::Stop()
```

AST · строки 316–323

```
318 Если (PluginDecoder.IsValid())
320   Вызывает PluginDecoder->Stop()
322 Записывает в bIsStarted значение false
```

<a id="sym-440944"></a>

## Electra::FSubtitleDecoder::UpdatePlaybackPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 325 · function

```
void Electra::FSubtitleDecoder::UpdatePlaybackPosition(FTimeValue InAbsolutePosition,FTimeValue InLocalPosition)
```

AST · строки 325–331

```
327 Если (PluginDecoder.IsValid())
329   Вызывает PluginDecoder->UpdatePlaybackPosition(InAbsolutePosition, InLocalPosition)
```

<a id="sym-440945"></a>

## Electra::FSubtitleDecoder::GetStreamedDeliveryTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 334 · function

```
FTimeValue Electra::FSubtitleDecoder::GetStreamedDeliveryTimeOffset()
```

AST · строки 334–337

```
336 Возвращает DeliveryOffset
```

<a id="sym-440946"></a>

## Electra::FSubtitleDecoder::OnDecodedSubtitleReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 339 · function

```
void Electra::FSubtitleDecoder::OnDecodedSubtitleReceived(ISubtitleDecoderOutputPtr DecodedSubtitle)
```

AST · строки 339–356

```
341 Если (DecodedSubtitle.IsValid())
343   Объявляет — auto MediaSamples = CurrentMediaSamples;
344   Если (MediaSamples.IsValid())
346     Объявляет — FDecoderTimeStamp ts = DecodedSubtitle->GetTime();
347     Объявляет — FUTF8ToTCHAR cnv((const ANSICHAR*)DecodedSubtitle->GetData().GetData(), DecodedSubtitle->GetData().Num());
349     Объявляет — TSharedRef<FElectraSubtitleSample, ESPMode::ThreadSafe> SubtitleSample = MakeShared<FElectraSubtitleSample, ESPMode::ThreadSafe>();
350     Вызывает SubtitleSample->Timestamp.SetTimeAndIndexValue(ts.Time, ts.SequenceIndex)
351     Записывает в SubtitleSample->Duration значение DecodedSubtitle->GetDuration()
352     Записывает в SubtitleSample->Text значение FString::ConstructFromPtrSize(cnv.Get(), cnv.Length())
353     Вызывает MediaSamples->AddSubtitle(SubtitleSample)
```

<a id="sym-440947"></a>

## Electra::FSubtitleDecoder::ResetForTrackChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 359 · function

```
bool Electra::FSubtitleDecoder::ResetForTrackChange(FAccessUnit * AccessUnit)
```

AST · строки 359–419

```
361 Объявляет — bool bWasStarted = bIsStarted;
362 Вызывает Stop()
363 Если (PluginDecoder.IsValid())
365   Вызывает PluginDecoder->Flush()
367 Вызывает FlushSamples()
370 Если (AccessUnit && AccessUnit->AUCodecData.IsValid())
372   Объявляет — FString NewSourceID(AccessUnit->BufferSourceInfo.IsValid() ? AccessUnit->BufferSourceInfo->PeriodAdaptationSetID : FString());
373   Если (CurrentConfig.SourceID != NewSourceID || CurrentConfig.bIsSideloaded != AccessUnit->bIsSideloaded || CurrentConfig.RawCSD != AccessUnit->AUCodecData->RawCSD || !CurrentConfig.CodecInfo.Equals(AccessUnit->AUCodecData->ParsedInfo))
378     Объявляет — auto MediaSamples = CurrentMediaSamples;
379     Вызывает Close()
380     Если (AccessUnit && AccessUnit->AUCodecData.IsValid())
384       Если (AccessUnit->bIsSideloaded)
386         Записывает в PluginDecoder значение FSubtitleDecoderPlugins::Get().CreateDecoder(AccessUnit->AUCodecData->ParsedInfo.GetMimeType())
388       Если (!PluginDecoder.IsValid())
390         Записывает в PluginDecoder значение FSubtitleDecoderPlugins::Get().CreateDecoder(AccessUnit->AUCodecData->ParsedInfo.GetCodecSpecifierRFC6381())
392       Если (PluginDecoder.IsValid())
394         Вызывает SetIsSideloaded(AccessUnit->bIsSideloaded)
395         Вызывает SetSourceID(NewSourceID)
396         Вызывает SetCSD(AccessUnit->AUCodecData->RawCSD)
397         Вызывает SetCodecInfo(AccessUnit->AUCodecData->ParsedInfo)
398         Записывает в CurrentMediaSamples значение MoveTemp(MediaSamples)
399         Вызывает Open(PluginDecoderOptions)
400         Если (bWasStarted)
402           Вызывает Start()
404         Возвращает true
408   Иначе
411     Если (bWasStarted)
413       Вызывает Start()
415     Возвращает true
418 Возвращает false
```

<a id="sym-440948"></a>

## Electra::FSubtitleDecoder::AUdataPushAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 422 · function

```
void Electra::FSubtitleDecoder::AUdataPushAU(FAccessUnit * AccessUnit)
```

AST · строки 422–461

```
424 Если (PluginDecoder.IsValid())
426   Если (!AccessUnit->bIsDummyData)
428     Если (AccessUnit->bTrackChangeDiscontinuity)
430       Если (!ResetForTrackChange(AccessUnit))
432         Завершает вызов без значения
437     Объявляет — FParamDict Addtl;
438     Если (AccessUnit->BufferSourceInfo.IsValid())
440       Вызывает Addtl.Set(SubtitleOptionKeys::SourceID, FVariantValue(AccessUnit->BufferSourceInfo->PeriodAdaptationSetID))
442     Если (AccessUnit->AUCodecData.IsValid() && AccessUnit->AUCodecData->ParsedInfo.GetExtras().HaveKey(StreamCodecInformationOptions::PresentationTimeOffset))
444       Вызывает Addtl.Set(SubtitleOptionKeys::PresentationTimeOffset, AccessUnit->AUCodecData->ParsedInfo.GetExtras().GetValue(StreamCodecInformationOptions::PresentationTimeOffset))
447     Объявляет — FTimeValue PTS(AccessUnit->PTS);
448     Объявляет — FTimeValue Duration(AccessUnit->Duration);
452     Если (Duration.IsZero())
455       Вызывает Duration.SetFromMicroseconds(10)
456       Обновляет PTS операцией -= с Duration
458     Вызывает PluginDecoder->AddStreamedSubtitleData(TArray<uint8>((const uint8*)AccessUnit->AUData, (int32)AccessUnit->AUSize), PTS, Duration, Addtl)
```

<a id="sym-440949"></a>

## Electra::FSubtitleDecoder::AUdataPushEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 463 · function

```
void Electra::FSubtitleDecoder::AUdataPushEOD()
```

AST · строки 463–469

```
465 Если (PluginDecoder.IsValid())
467   Вызывает PluginDecoder->SignalStreamedSubtitleEOD()
```

<a id="sym-440950"></a>

## Electra::FSubtitleDecoder::AUdataClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 471 · function

```
void Electra::FSubtitleDecoder::AUdataClearEOD()
```

AST · строки 471–478

```
473 Если (PluginDecoder.IsValid())
```

<a id="sym-440951"></a>

## Electra::FSubtitleDecoder::AUdataFlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 480 · function

```
void Electra::FSubtitleDecoder::AUdataFlushEverything()
```

AST · строки 480–487

```
482 Если (PluginDecoder.IsValid())
484   Вызывает PluginDecoder->Flush()
486 Вызывает FlushSamples()
```

<a id="sym-440952"></a>

## Electra::FSubtitleDecoder::FlushSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.cpp, строка 489 · function

```
void Electra::FSubtitleDecoder::FlushSamples()
```

AST · строки 489–499

```
491 Объявляет — auto MediaSamples = CurrentMediaSamples;
492 Если (MediaSamples.IsValid())
494   Объявляет — TRange<FTimespan> AllTime(FTimespan::MinValue(), FTimespan::MaxValue());
495   Объявляет — TSharedPtr<IMediaOverlaySample, ESPMode::ThreadSafe> FlushSample;
496   Цикл с условием — while(MediaSamples->FetchSubtitle(AllTime, FlushSample))
```

<a id="sym-440953"></a>

## Electra::ISubtitleDecoder::IsSupported

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 23 · prototype

```
bool Electra::ISubtitleDecoder::IsSupported(const FString & MimeType,const FString & Codec)
```

[Разбор связанной реализации](symbols-0441.md#sym-440933)

<a id="sym-440954"></a>

## Electra::ISubtitleDecoder::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 25 · prototype

```
ISubtitleDecoder * Electra::ISubtitleDecoder::Create(FAccessUnit * AccessUnit)
```

[Разбор связанной реализации](symbols-0441.md#sym-440934)

<a id="sym-440955"></a>

## Electra::ISubtitleDecoder::~ISubtitleDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 27 · prototype

```
Electra::ISubtitleDecoder::~ISubtitleDecoder()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-440956"></a>

## Electra::ISubtitleDecoder::SetPlayerSessionServices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 32 · prototype

```
void Electra::ISubtitleDecoder::SetPlayerSessionServices(IPlayerSessionServices * SessionServices)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440957"></a>

## Electra::ISubtitleDecoder::SetMediaSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 33 · prototype

```
void Electra::ISubtitleDecoder::SetMediaSamples(TSharedPtr<FMediaSamples,ESPMode::ThreadSafe> InMediaSamples)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440958"></a>

## Electra::ISubtitleDecoder::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 34 · prototype

```
void Electra::ISubtitleDecoder::Open(const FParamDict & Options)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440959"></a>

## Electra::ISubtitleDecoder::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 35 · prototype

```
void Electra::ISubtitleDecoder::Close()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440960"></a>

## Electra::ISubtitleDecoder::Start

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 36 · prototype

```
void Electra::ISubtitleDecoder::Start()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440961"></a>

## Electra::ISubtitleDecoder::Stop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 37 · prototype

```
void Electra::ISubtitleDecoder::Stop()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440962"></a>

## Electra::ISubtitleDecoder::UpdatePlaybackPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 38 · prototype

```
void Electra::ISubtitleDecoder::UpdatePlaybackPosition(FTimeValue InAbsolutePosition,FTimeValue InLocalPosition)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440963"></a>

## Electra::ISubtitleDecoder::GetStreamedDeliveryTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 42 · prototype

```
FTimeValue Electra::ISubtitleDecoder::GetStreamedDeliveryTimeOffset()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440964"></a>

## Electra::ISubtitleDecoder::AUdataPushAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 49 · prototype

```
void Electra::ISubtitleDecoder::AUdataPushAU(FAccessUnit * AccessUnit)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440965"></a>

## Electra::ISubtitleDecoder::AUdataPushEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 51 · prototype

```
void Electra::ISubtitleDecoder::AUdataPushEOD()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440966"></a>

## Electra::ISubtitleDecoder::AUdataClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 53 · prototype

```
void Electra::ISubtitleDecoder::AUdataClearEOD()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440967"></a>

## Electra::ISubtitleDecoder::AUdataFlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/SubtitleDecoder.h, строка 55 · prototype

```
void Electra::ISubtitleDecoder::AUdataFlushEverything()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-440968"></a>

## Electra::FVideoDecoderImpl::FVideoDecoderImpl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 52 · prototype

```
Electra::FVideoDecoderImpl::FVideoDecoderImpl()
```

[Разбор связанной реализации](symbols-0442.md#sym-441015)

<a id="sym-440969"></a>

## Electra::FVideoDecoderImpl::~FVideoDecoderImpl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 53 · prototype

```
Electra::FVideoDecoderImpl::~FVideoDecoderImpl()
```

[Разбор связанной реализации](symbols-0442.md#sym-441016)

<a id="sym-440970"></a>

## Electra::FVideoDecoderImpl::GetDecoderFactory

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 55 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> Electra::FVideoDecoderImpl::GetDecoderFactory(TMap<FString,FVariant> & OutAddtlCfg,const FCodecTypeFormat & InCodecTypeFormat)
```

[Разбор связанной реализации](symbols-0442.md#sym-441014)

<a id="sym-440971"></a>

## Electra::FVideoDecoderImpl::SetPlayerSessionServices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 57 · prototype

```
void Electra::FVideoDecoderImpl::SetPlayerSessionServices(IPlayerSessionServices * SessionServices)
```

[Разбор связанной реализации](symbols-0442.md#sym-441017)

<a id="sym-440972"></a>

## Electra::FVideoDecoderImpl::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 58 · prototype

```
void Electra::FVideoDecoderImpl::Open(TSharedPtrTS<FAccessUnit::CodecData> InCodecData,FParamDict && InAdditionalOptions,const FStreamCodecInformation * InMaxStreamConfiguration)
```

[Разбор связанной реализации](symbols-0442.md#sym-441018)

<a id="sym-440973"></a>

## Electra::FVideoDecoderImpl::Reopen

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 59 · prototype

```
bool Electra::FVideoDecoderImpl::Reopen(TSharedPtrTS<FAccessUnit::CodecData> InCodecData,const FParamDict & InAdditionalOptions,const FStreamCodecInformation * InMaxStreamConfiguration)
```

[Разбор связанной реализации](symbols-0442.md#sym-441019)

<a id="sym-440974"></a>

## Electra::FVideoDecoderImpl::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 60 · prototype

```
void Electra::FVideoDecoderImpl::Close()
```

[Разбор связанной реализации](symbols-0442.md#sym-441020)

<a id="sym-440975"></a>

## Electra::FVideoDecoderImpl::DrainForCodecChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 61 · prototype

```
void Electra::FVideoDecoderImpl::DrainForCodecChange()
```

[Разбор связанной реализации](symbols-0442.md#sym-441021)

<a id="sym-440976"></a>

## Electra::FVideoDecoderImpl::SetOutputHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 62 · prototype

```
void Electra::FVideoDecoderImpl::SetOutputHandler(TSharedPtr<FOutputHandlerVideo,ESPMode::ThreadSafe> InOutputHandler)
```

[Разбор связанной реализации](symbols-0442.md#sym-441022)

<a id="sym-440977"></a>

## Electra::FVideoDecoderImpl::SuspendOrResumeDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 63 · prototype

```
void Electra::FVideoDecoderImpl::SuspendOrResumeDecoder(bool bSuspend,const FParamDict & InOptions)
```

[Разбор связанной реализации](symbols-0442.md#sym-441023)

<a id="sym-440978"></a>

## Electra::FVideoDecoderImpl::AUdataPushAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 64 · prototype

```
void Electra::FVideoDecoderImpl::AUdataPushAU(FAccessUnit * AccessUnit)
```

[Разбор связанной реализации](symbols-0442.md#sym-441024)

<a id="sym-440979"></a>

## Electra::FVideoDecoderImpl::AUdataPushEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 65 · prototype

```
void Electra::FVideoDecoderImpl::AUdataPushEOD()
```

[Разбор связанной реализации](symbols-0442.md#sym-441025)

<a id="sym-440980"></a>

## Electra::FVideoDecoderImpl::AUdataClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 66 · prototype

```
void Electra::FVideoDecoderImpl::AUdataClearEOD()
```

[Разбор связанной реализации](symbols-0442.md#sym-441026)

<a id="sym-440981"></a>

## Electra::FVideoDecoderImpl::AUdataFlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 67 · prototype

```
void Electra::FVideoDecoderImpl::AUdataFlushEverything()
```

[Разбор связанной реализации](symbols-0442.md#sym-441027)

<a id="sym-440982"></a>

## Electra::FVideoDecoderImpl::SetAUInputBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 68 · prototype

```
void Electra::FVideoDecoderImpl::SetAUInputBufferListener(IAccessUnitBufferListener * Listener)
```

[Разбор связанной реализации](symbols-0442.md#sym-441028)

<a id="sym-440983"></a>

## Electra::FVideoDecoderImpl::SetReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 69 · prototype

```
void Electra::FVideoDecoderImpl::SetReadyBufferListener(IDecoderOutputBufferListener * Listener)
```

[Разбор связанной реализации](symbols-0442.md#sym-441029)

<a id="sym-440984"></a>

## Electra::FVideoDecoderImpl::FDecoderInput::~FDecoderInput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 74 · function

```
Electra::FVideoDecoderImpl::FDecoderInput::~FDecoderInput()
```

Передаёт управление FAccessUnit::Release с аргументами AccessUnit. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FAccessUnit::Release(AccessUnit)
```

<a id="sym-440985"></a>

## Electra::FVideoDecoderImpl::FRIEND_ENUM_CLASS_FLAGS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 113 · prototype

```
Electra::FVideoDecoderImpl::FRIEND_ENUM_CLASS_FLAGS(EAUChangeFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-440986"></a>

## Electra::FVideoDecoderImpl::StartThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 115 · prototype

```
void Electra::FVideoDecoderImpl::StartThread()
```

[Разбор связанной реализации](symbols-0442.md#sym-441030)

<a id="sym-440987"></a>

## Electra::FVideoDecoderImpl::StopThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 116 · prototype

```
void Electra::FVideoDecoderImpl::StopThread()
```

[Разбор связанной реализации](symbols-0442.md#sym-441031)

<a id="sym-440988"></a>

## Electra::FVideoDecoderImpl::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 117 · prototype

```
void Electra::FVideoDecoderImpl::WorkerThread()
```

[Разбор связанной реализации](symbols-0442.md#sym-441056)

<a id="sym-440989"></a>

## Electra::FVideoDecoderImpl::HandleApplicationHasEnteredForeground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 119 · prototype

```
void Electra::FVideoDecoderImpl::HandleApplicationHasEnteredForeground()
```

[Разбор связанной реализации](symbols-0442.md#sym-441038)

<a id="sym-440990"></a>

## Electra::FVideoDecoderImpl::HandleApplicationWillEnterBackground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 120 · prototype

```
void Electra::FVideoDecoderImpl::HandleApplicationWillEnterBackground()
```

[Разбор связанной реализации](symbols-0442.md#sym-441039)

<a id="sym-440991"></a>

## Electra::FVideoDecoderImpl::InternalDecoderCreate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 122 · prototype

```
bool Electra::FVideoDecoderImpl::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-0442.md#sym-441040)

<a id="sym-440992"></a>

## Electra::FVideoDecoderImpl::InternalDecoderDestroy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 123 · prototype

```
void Electra::FVideoDecoderImpl::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0442.md#sym-441043)

<a id="sym-440993"></a>

## Electra::FVideoDecoderImpl::CreateDecoderOutputPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 125 · prototype

```
void Electra::FVideoDecoderImpl::CreateDecoderOutputPool()
```

[Разбор связанной реализации](symbols-0442.md#sym-441032)

<a id="sym-440994"></a>

## Electra::FVideoDecoderImpl::DestroyDecoderOutputPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 126 · prototype

```
void Electra::FVideoDecoderImpl::DestroyDecoderOutputPool()
```

[Разбор связанной реализации](symbols-0442.md#sym-441033)

<a id="sym-440995"></a>

## Electra::FVideoDecoderImpl::ReturnUnusedOutputBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 128 · prototype

```
void Electra::FVideoDecoderImpl::ReturnUnusedOutputBuffer()
```

[Разбор связанной реализации](symbols-0442.md#sym-441044)

<a id="sym-440996"></a>

## Electra::FVideoDecoderImpl::NotifyReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 130 · prototype

```
void Electra::FVideoDecoderImpl::NotifyReadyBufferListener(bool bHaveOutput)
```

[Разбор связанной реализации](symbols-0442.md#sym-441034)

<a id="sym-440997"></a>

## Electra::FVideoDecoderImpl::CanReceiveOutputFrame

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 132 · function

```
bool Electra::FVideoDecoderImpl::CanReceiveOutputFrame()
```

AST · строки 132–140

```
134 Объявляет — bool bCanRcv = true;
135 Если (OutputHandler)
137   Записывает в bCanRcv значение OutputHandler->CanReceiveOutputSample()
139 Возвращает bCanRcv
```

<a id="sym-440998"></a>

## Electra::FVideoDecoderImpl::GetAndPrepareInputAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 142 · prototype

```
EAUChangeFlags Electra::FVideoDecoderImpl::GetAndPrepareInputAU()
```

[Разбор связанной реализации](symbols-0442.md#sym-441046)

<a id="sym-440999"></a>

## Electra::FVideoDecoderImpl::PrepareAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 143 · prototype

```
EAUChangeFlags Electra::FVideoDecoderImpl::PrepareAU(TSharedPtrTS<FDecoderInput> AU)
```

[Разбор связанной реализации](symbols-0442.md#sym-441045)

<a id="sym-441000"></a>

## Electra::FVideoDecoderImpl::IsCompatibleWith

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 144 · prototype

```
IElectraDecoder::ECSDCompatibility Electra::FVideoDecoderImpl::IsCompatibleWith()
```

[Разбор связанной реализации](symbols-0442.md#sym-441047)

