# Записи 2015001–2016000

[По модулям](README.md) · [Предыдущий том](symbols-2015.md) · [Следующий том](symbols-2017.md)

<a id="sym-2015001"></a>

## webrtc::DefaultTemporalLayers::OnPacketLossRateUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 68 · prototype

```
void webrtc::DefaultTemporalLayers::OnPacketLossRateUpdate(float packet_loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015002"></a>

## webrtc::DefaultTemporalLayers::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 70 · prototype

```
void webrtc::DefaultTemporalLayers::OnRttUpdate(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015003"></a>

## webrtc::DefaultTemporalLayers::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 72 · prototype

```
void webrtc::DefaultTemporalLayers::OnLossNotification(const VideoEncoder::LossNotification & loss_notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015004"></a>

## webrtc::DefaultTemporalLayers::DependencyInfo::DependencyInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 78 · prototype

```
webrtc::DefaultTemporalLayers::DependencyInfo::DependencyInfo()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015005"></a>

## webrtc::DefaultTemporalLayers::DependencyInfo::DependencyInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 79 · function

```
webrtc::DefaultTemporalLayers::DependencyInfo::DependencyInfo(absl::string_view indication_symbols,Vp8FrameConfig frame_config)
```

AST · строки 79–83

```
81 Инициализирует — : decode_target_indications( webrtc_impl::StringToDecodeTargetIndications(indication_symbols)), frame_config(frame_config)
83 Пустое тело функции.
```

<a id="sym-2015006"></a>

## webrtc::DefaultTemporalLayers::PendingFrame::PendingFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 89 · prototype

```
webrtc::DefaultTemporalLayers::PendingFrame::PendingFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015007"></a>

## webrtc::DefaultTemporalLayers::PendingFrame::PendingFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 90 · prototype

```
webrtc::DefaultTemporalLayers::PendingFrame::PendingFrame(uint32_t timestamp,bool expired,uint8_t updated_buffers_mask,const DependencyInfo & dependency_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015008"></a>

## webrtc::DefaultTemporalLayers::GetDependencyInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 105 · prototype

```
std::vector<DependencyInfo> webrtc::DefaultTemporalLayers::GetDependencyInfo(size_t num_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015009"></a>

## webrtc::DefaultTemporalLayers::DetermineStaticBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 106 · prototype

```
std::bitset<kNumReferenceBuffers> webrtc::DefaultTemporalLayers::DetermineStaticBuffers(const std::vector<DependencyInfo> & temporal_pattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015010"></a>

## webrtc::DefaultTemporalLayers::IsSyncFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 108 · prototype

```
bool webrtc::DefaultTemporalLayers::IsSyncFrame(const Vp8FrameConfig & config) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015011"></a>

## webrtc::DefaultTemporalLayers::ValidateReferences

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 109 · prototype

```
void webrtc::DefaultTemporalLayers::ValidateReferences(Vp8FrameConfig::BufferFlags * flags,Vp8FrameConfig::Vp8BufferReference ref) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015012"></a>

## webrtc::DefaultTemporalLayers::UpdateSearchOrder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 111 · prototype

```
void webrtc::DefaultTemporalLayers::UpdateSearchOrder(Vp8FrameConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015013"></a>

## webrtc::DefaultTemporalLayers::NumFramesSinceBufferRefresh

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 112 · prototype

```
size_t webrtc::DefaultTemporalLayers::NumFramesSinceBufferRefresh(Vp8FrameConfig::Vp8BufferReference ref) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015014"></a>

## webrtc::DefaultTemporalLayers::ResetNumFramesSinceBufferRefresh

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 114 · prototype

```
void webrtc::DefaultTemporalLayers::ResetNumFramesSinceBufferRefresh(Vp8FrameConfig::Vp8BufferReference ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015015"></a>

## webrtc::DefaultTemporalLayers::CullPendingFramesBefore

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 115 · prototype

```
void webrtc::DefaultTemporalLayers::CullPendingFramesBefore(uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015016"></a>

## webrtc::DefaultTemporalLayers::GetTemplateStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 123 · prototype

```
FrameDependencyStructure webrtc::DefaultTemporalLayers::GetTemplateStructure(int num_layers) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015017"></a>

## webrtc::DefaultTemporalLayersChecker::DefaultTemporalLayersChecker

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 143 · prototype

```
webrtc::DefaultTemporalLayersChecker::DefaultTemporalLayersChecker(int number_of_temporal_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015018"></a>

## webrtc::DefaultTemporalLayersChecker::CheckTemporalConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 146 · prototype

```
bool webrtc::DefaultTemporalLayersChecker::CheckTemporalConfig(bool frame_is_keyframe,const Vp8FrameConfig & frame_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015019"></a>

## webrtc::DefaultTemporalLayersChecker::BufferState::BufferState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 151 · function

```
webrtc::DefaultTemporalLayersChecker::BufferState::BufferState()
```

AST · строки 151–152

```
152 Инициализирует — : is_updated_this_cycle(false), is_keyframe(true), pattern_idx(0)
152 Пустое тело функции.
```

<a id="sym-2015020"></a>

## webrtc::TemporalLayersChecker::TemporalLayersChecker

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/include/temporal_layers_checker.h, строка 28 · prototype

```
webrtc::TemporalLayersChecker::TemporalLayersChecker(int num_temporal_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015021"></a>

## webrtc::TemporalLayersChecker::~TemporalLayersChecker

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/include/temporal_layers_checker.h, строка 29 · function

```
webrtc::TemporalLayersChecker::~TemporalLayersChecker()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-2015022"></a>

## webrtc::TemporalLayersChecker::CheckTemporalConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/include/temporal_layers_checker.h, строка 31 · prototype

```
bool webrtc::TemporalLayersChecker::CheckTemporalConfig(bool frame_is_keyframe,const Vp8FrameConfig & frame_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015023"></a>

## webrtc::TemporalLayersChecker::CreateTemporalLayersChecker

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/include/temporal_layers_checker.h, строка 34 · prototype

```
std::unique_ptr<TemporalLayersChecker> webrtc::TemporalLayersChecker::CreateTemporalLayersChecker(Vp8TemporalLayersType type,int num_temporal_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015024"></a>

## webrtc::TemporalLayersChecker::BufferState::BufferState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/include/temporal_layers_checker.h, строка 40 · function

```
webrtc::TemporalLayersChecker::BufferState::BufferState()
```

AST · строки 40–40

```
40 Инициализирует — : is_keyframe(true), temporal_layer(0), sequence_number(0)
40 Пустое тело функции.
```

<a id="sym-2015025"></a>

## webrtc::TemporalLayersChecker::CheckAndUpdateBufferState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/include/temporal_layers_checker.h, строка 45 · prototype

```
bool webrtc::TemporalLayersChecker::CheckAndUpdateBufferState(BufferState * state,bool * need_sync,bool frame_is_keyframe,uint8_t temporal_layer,Vp8FrameConfig::BufferFlags flags,uint32_t sequence_number,uint32_t * lowest_sequence_referenced)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015026"></a>

## webrtc::VP8Encoder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/include/vp8.h, строка 39 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::VP8Encoder::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015027"></a>

## webrtc::VP8Encoder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/include/vp8.h, строка 40 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::VP8Encoder::Create(Settings settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015028"></a>

## webrtc::VP8Decoder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/include/vp8.h, строка 45 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::VP8Decoder::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015029"></a>

## webrtc::RTPVideoHeaderVP8::InitRTPVideoHeaderVP8

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/include/vp8_globals.h, строка 22 · function

```
void webrtc::RTPVideoHeaderVP8::InitRTPVideoHeaderVP8()
```

AST · строки 22–31

```
23 Записывает в nonReference значение false
24 Записывает в pictureId значение kNoPictureId
25 Записывает в tl0PicIdx значение kNoTl0PicIdx
26 Записывает в temporalIdx значение kNoTemporalIdx
27 Записывает в layerSync значение false
28 Записывает в keyIdx значение kNoKeyIdx
29 Записывает в partitionId значение 0
30 Записывает в beginningOfPartition значение false
```

<a id="sym-2015030"></a>

## webrtc::LibvpxVp8Decoder::LibvpxVp8Decoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_decoder.h, строка 29 · prototype

```
webrtc::LibvpxVp8Decoder::LibvpxVp8Decoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015031"></a>

## webrtc::LibvpxVp8Decoder::Configure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_decoder.h, строка 32 · prototype

```
bool webrtc::LibvpxVp8Decoder::Configure(const Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015032"></a>

## webrtc::LibvpxVp8Decoder::Decode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_decoder.h, строка 33 · prototype

```
int webrtc::LibvpxVp8Decoder::Decode(const EncodedImage & input_image,bool missing_frames,int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015033"></a>

## webrtc::LibvpxVp8Decoder::RegisterDecodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_decoder.h, строка 37 · prototype

```
int webrtc::LibvpxVp8Decoder::RegisterDecodeCompleteCallback(DecodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015034"></a>

## webrtc::LibvpxVp8Decoder::Release

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_decoder.h, строка 38 · prototype

```
int webrtc::LibvpxVp8Decoder::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015035"></a>

## webrtc::LibvpxVp8Decoder::GetDecoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_decoder.h, строка 40 · prototype

```
DecoderInfo webrtc::LibvpxVp8Decoder::GetDecoderInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015036"></a>

## webrtc::LibvpxVp8Decoder::ImplementationName

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_decoder.h, строка 41 · prototype

```
const char * webrtc::LibvpxVp8Decoder::ImplementationName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015037"></a>

## webrtc::LibvpxVp8Decoder::DeblockParams::DeblockParams

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_decoder.h, строка 44 · function

```
webrtc::LibvpxVp8Decoder::DeblockParams::DeblockParams()
```

AST · строки 44–44

```
44 Инициализирует — : max_level(6), degrade_qp(1), min_qp(0)
44 Пустое тело функции.
```

<a id="sym-2015038"></a>

## webrtc::LibvpxVp8Decoder::DeblockParams::DeblockParams

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_decoder.h, строка 45 · function

```
webrtc::LibvpxVp8Decoder::DeblockParams::DeblockParams(int max_level,int degrade_qp,int min_qp)
```

AST · строки 45–46

```
46 Инициализирует — : max_level(max_level), degrade_qp(degrade_qp), min_qp(min_qp)
46 Пустое тело функции.
```

<a id="sym-2015039"></a>

## webrtc::LibvpxVp8Decoder::ReturnFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_decoder.h, строка 54 · prototype

```
int webrtc::LibvpxVp8Decoder::ReturnFrame(const vpx_image_t * img,uint32_t timeStamp,int qp,const webrtc::ColorSpace * explicit_color_space)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015040"></a>

## webrtc::LibvpxVp8Encoder::LibvpxVp8Encoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 39 · prototype

```
webrtc::LibvpxVp8Encoder::LibvpxVp8Encoder(std::unique_ptr<LibvpxInterface> interface,VP8Encoder::Settings settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015041"></a>

## webrtc::LibvpxVp8Encoder::Release

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 43 · prototype

```
int webrtc::LibvpxVp8Encoder::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015042"></a>

## webrtc::LibvpxVp8Encoder::SetFecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 45 · prototype

```
void webrtc::LibvpxVp8Encoder::SetFecControllerOverride(FecControllerOverride * fec_controller_override)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015043"></a>

## webrtc::LibvpxVp8Encoder::InitEncode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 48 · prototype

```
int webrtc::LibvpxVp8Encoder::InitEncode(const VideoCodec * codec_settings,const VideoEncoder::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015044"></a>

## webrtc::LibvpxVp8Encoder::Encode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 51 · prototype

```
int webrtc::LibvpxVp8Encoder::Encode(const VideoFrame & input_image,const std::vector<VideoFrameType> * frame_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015045"></a>

## webrtc::LibvpxVp8Encoder::RegisterEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 54 · prototype

```
int webrtc::LibvpxVp8Encoder::RegisterEncodeCompleteCallback(EncodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015046"></a>

## webrtc::LibvpxVp8Encoder::SetRates

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 56 · prototype

```
void webrtc::LibvpxVp8Encoder::SetRates(const RateControlParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015047"></a>

## webrtc::LibvpxVp8Encoder::OnPacketLossRateUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 58 · prototype

```
void webrtc::LibvpxVp8Encoder::OnPacketLossRateUpdate(float packet_loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015048"></a>

## webrtc::LibvpxVp8Encoder::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 60 · prototype

```
void webrtc::LibvpxVp8Encoder::OnRttUpdate(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015049"></a>

## webrtc::LibvpxVp8Encoder::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 62 · prototype

```
void webrtc::LibvpxVp8Encoder::OnLossNotification(const LossNotification & loss_notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015050"></a>

## webrtc::LibvpxVp8Encoder::GetEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 64 · prototype

```
EncoderInfo webrtc::LibvpxVp8Encoder::GetEncoderInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015051"></a>

## webrtc::LibvpxVp8Encoder::EncodeFlags

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 66 · prototype

```
vpx_enc_frame_flags_t webrtc::LibvpxVp8Encoder::EncodeFlags(const Vp8FrameConfig & references)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015052"></a>

## webrtc::LibvpxVp8Encoder::GetCpuSpeed

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 70 · prototype

```
int webrtc::LibvpxVp8Encoder::GetCpuSpeed(int width,int height)
```

Комментарий исходника

```
Get the cpu_speed setting for encoder based on resolution and/or platform.
```

<a id="sym-2015053"></a>

## webrtc::LibvpxVp8Encoder::NumberOfThreads

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 73 · prototype

```
int webrtc::LibvpxVp8Encoder::NumberOfThreads(int width,int height,int number_of_cores)
```

Комментарий исходника

```
Determine number of encoder threads to use.
```

<a id="sym-2015054"></a>

## webrtc::LibvpxVp8Encoder::InitAndSetControlSettings

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 76 · prototype

```
int webrtc::LibvpxVp8Encoder::InitAndSetControlSettings()
```

Комментарий исходника

```
Call encoder initialize function and set control settings.
```

<a id="sym-2015055"></a>

## webrtc::LibvpxVp8Encoder::PopulateCodecSpecific

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 78 · prototype

```
void webrtc::LibvpxVp8Encoder::PopulateCodecSpecific(CodecSpecificInfo * codec_specific,const vpx_codec_cx_pkt & pkt,int stream_idx,int encoder_idx,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015056"></a>

## webrtc::LibvpxVp8Encoder::GetEncodedPartitions

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 84 · prototype

```
int webrtc::LibvpxVp8Encoder::GetEncodedPartitions(const VideoFrame & input_image,bool retransmission_allowed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015057"></a>

## webrtc::LibvpxVp8Encoder::SetStreamState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 88 · prototype

```
void webrtc::LibvpxVp8Encoder::SetStreamState(bool send_stream,int stream_idx)
```

Комментарий исходника

```
Set the stream state for stream `stream_idx`.
```

<a id="sym-2015058"></a>

## webrtc::LibvpxVp8Encoder::MaxIntraTarget

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 90 · prototype

```
uint32_t webrtc::LibvpxVp8Encoder::MaxIntraTarget(uint32_t optimal_buffer_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015059"></a>

## webrtc::LibvpxVp8Encoder::FrameDropThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 92 · prototype

```
uint32_t webrtc::LibvpxVp8Encoder::FrameDropThreshold(size_t spatial_idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015060"></a>

## webrtc::LibvpxVp8Encoder::SteadyStateSize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 94 · prototype

```
size_t webrtc::LibvpxVp8Encoder::SteadyStateSize(int sid,int tid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015061"></a>

## webrtc::LibvpxVp8Encoder::UpdateVpxConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 96 · prototype

```
bool webrtc::LibvpxVp8Encoder::UpdateVpxConfiguration(size_t stream_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015062"></a>

## webrtc::LibvpxVp8Encoder::MaybeUpdatePixelFormat

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 98 · prototype

```
void webrtc::LibvpxVp8Encoder::MaybeUpdatePixelFormat(vpx_img_fmt fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015063"></a>

## webrtc::LibvpxVp8Encoder::PrepareBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 104 · prototype

```
std::vector<rtc::scoped_refptr<VideoFrameBuffer>> webrtc::LibvpxVp8Encoder::PrepareBuffers(rtc::scoped_refptr<VideoFrameBuffer> buffer)
```

Комментарий исходника

```
Prepares `raw_image_` to reference image data of `buffer`, or of mapped or
scaled versions of `buffer`. Returns a list of buffers that got referenced
as a result, allowing the caller to keep references to them until after
encoding has finished. On failure to convert the buffer, an empty list is
returned.
```

<a id="sym-2015064"></a>

## webrtc::LibvpxVp8Encoder::ParseVariableFramerateConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/libvpx_vp8_encoder.h, строка 147 · prototype

```
VariableFramerateExperiment webrtc::LibvpxVp8Encoder::ParseVariableFramerateConfig(std::string group_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015065"></a>

## webrtc::ScreenshareLayers::ScreenshareLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 36 · prototype

```
webrtc::ScreenshareLayers::ScreenshareLayers(int num_temporal_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015066"></a>

## webrtc::ScreenshareLayers::SetQpLimits

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 39 · prototype

```
void webrtc::ScreenshareLayers::SetQpLimits(size_t stream_index,int min_qp,int max_qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015067"></a>

## webrtc::ScreenshareLayers::StreamCount

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 41 · prototype

```
size_t webrtc::ScreenshareLayers::StreamCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015068"></a>

## webrtc::ScreenshareLayers::SupportsEncoderFrameDropping

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 43 · prototype

```
bool webrtc::ScreenshareLayers::SupportsEncoderFrameDropping(size_t stream_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015069"></a>

## webrtc::ScreenshareLayers::NextFrameConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 47 · prototype

```
Vp8FrameConfig webrtc::ScreenshareLayers::NextFrameConfig(size_t stream_index,uint32_t rtp_timestamp)
```

Комментарий исходника

```
Returns the recommended VP8 encode flags needed. May refresh the decoder
and/or update the reference buffers.
```

<a id="sym-2015070"></a>

## webrtc::ScreenshareLayers::OnRatesUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 51 · prototype

```
void webrtc::ScreenshareLayers::OnRatesUpdated(size_t stream_index,const std::vector<uint32_t> & bitrates_bps,int framerate_fps)
```

Комментарий исходника

```
New target bitrate, per temporal layer.
```

<a id="sym-2015071"></a>

## webrtc::ScreenshareLayers::UpdateConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 55 · prototype

```
Vp8EncoderConfig webrtc::ScreenshareLayers::UpdateConfiguration(size_t stream_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015072"></a>

## webrtc::ScreenshareLayers::OnEncodeDone

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 57 · prototype

```
void webrtc::ScreenshareLayers::OnEncodeDone(size_t stream_index,uint32_t rtp_timestamp,size_t size_bytes,bool is_keyframe,int qp,CodecSpecificInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015073"></a>

## webrtc::ScreenshareLayers::OnFrameDropped

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 64 · prototype

```
void webrtc::ScreenshareLayers::OnFrameDropped(size_t stream_index,uint32_t rtp_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015074"></a>

## webrtc::ScreenshareLayers::OnPacketLossRateUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 66 · prototype

```
void webrtc::ScreenshareLayers::OnPacketLossRateUpdate(float packet_loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015075"></a>

## webrtc::ScreenshareLayers::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 68 · prototype

```
void webrtc::ScreenshareLayers::OnRttUpdate(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015076"></a>

## webrtc::ScreenshareLayers::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 70 · prototype

```
void webrtc::ScreenshareLayers::OnLossNotification(const VideoEncoder::LossNotification & loss_notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015077"></a>

## webrtc::ScreenshareLayers::DependencyInfo::DependencyInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 77 · prototype

```
webrtc::ScreenshareLayers::DependencyInfo::DependencyInfo()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015078"></a>

## webrtc::ScreenshareLayers::DependencyInfo::DependencyInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 78 · function

```
webrtc::ScreenshareLayers::DependencyInfo::DependencyInfo(absl::string_view indication_symbols,Vp8FrameConfig frame_config)
```

AST · строки 78–82

```
80 Инициализирует — : decode_target_indications( webrtc_impl::StringToDecodeTargetIndications(indication_symbols)), frame_config(frame_config)
82 Пустое тело функции.
```

<a id="sym-2015079"></a>

## webrtc::ScreenshareLayers::TimeToSync

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 88 · prototype

```
bool webrtc::ScreenshareLayers::TimeToSync(int64_t timestamp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015080"></a>

## webrtc::ScreenshareLayers::GetCodecTargetBitrateKbps

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 89 · prototype

```
uint32_t webrtc::ScreenshareLayers::GetCodecTargetBitrateKbps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015081"></a>

## webrtc::ScreenshareLayers::TemporalLayer::TemporalLayer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 118 · function

```
webrtc::ScreenshareLayers::TemporalLayer::TemporalLayer()
```

AST · строки 118–123

```
119 Инициализирует — : state(State::kNormal), enhanced_max_qp(-1), last_qp(-1), debt_bytes_(0), target_rate_kbps_(0)
123 Пустое тело функции.
```

<a id="sym-2015082"></a>

## webrtc::ScreenshareLayers::TemporalLayer::UpdateDebt

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 138 · prototype

```
void webrtc::ScreenshareLayers::TemporalLayer::UpdateDebt(int64_t delta_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015083"></a>

## webrtc::ScreenshareLayers::UpdateHistograms

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 141 · prototype

```
void webrtc::ScreenshareLayers::UpdateHistograms()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015084"></a>

## webrtc::ScreenshareLayers::GetTemplateStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/screenshare_layers.h, строка 142 · prototype

```
FrameDependencyStructure webrtc::ScreenshareLayers::GetTemplateStructure(int num_layers) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015085"></a>

## webrtc::VP8SupportsScalabilityMode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/vp8_scalability.h, строка 20 · prototype

```
bool webrtc::VP8SupportsScalabilityMode(ScalabilityMode scalability_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015086"></a>

## webrtc::SupportedVP9Codecs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9.h, строка 27 · prototype

```
std::vector<SdpVideoFormat> webrtc::SupportedVP9Codecs(bool add_scalability_modes=false)
```

Комментарий исходника

```
Returns a vector with all supported internal VP9 profiles that we can
negotiate in SDP, in order of preference.
```

<a id="sym-2015087"></a>

## webrtc::SupportedVP9DecoderCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9.h, строка 32 · prototype

```
std::vector<SdpVideoFormat> webrtc::SupportedVP9DecoderCodecs()
```

Комментарий исходника

```
Returns a vector with all supported internal VP9 decode profiles in order of
preference. These will be availble for receive-only connections.
```

<a id="sym-2015088"></a>

## webrtc::VP9Encoder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9.h, строка 38 · prototype

```
std::unique_ptr<VP9Encoder> webrtc::VP9Encoder::Create()
```

Комментарий исходника

```
Deprecated. Returns default implementation using VP9 Profile 0.
TODO(emircan): Remove once this is no longer used.
```

<a id="sym-2015089"></a>

## webrtc::VP9Encoder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9.h, строка 40 · prototype

```
std::unique_ptr<VP9Encoder> webrtc::VP9Encoder::Create(const cricket::VideoCodec & codec)
```

Комментарий исходника

```
Parses VP9 Profile from `codec` and returns the appropriate implementation.
```

<a id="sym-2015090"></a>

## webrtc::VP9Encoder::SupportsScalabilityMode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9.h, строка 41 · prototype

```
bool webrtc::VP9Encoder::SupportsScalabilityMode(ScalabilityMode scalability_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015091"></a>

## webrtc::VP9Encoder::~VP9Encoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9.h, строка 43 · function

```
webrtc::VP9Encoder::~VP9Encoder()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-2015092"></a>

## webrtc::VP9Decoder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9.h, строка 48 · prototype

```
std::unique_ptr<VP9Decoder> webrtc::VP9Decoder::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015093"></a>

## webrtc::VP9Decoder::~VP9Decoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9.h, строка 50 · function

```
webrtc::VP9Decoder::~VP9Decoder()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-2015094"></a>

## webrtc::GofInfoVP9::SetGofInfoVP9

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9_globals.h, строка 43 · function

```
void webrtc::GofInfoVP9::SetGofInfoVP9(TemporalStructureMode tm)
```

AST · строки 43–89

```
44 Выбор ветви — switch (tm)
45   Ветка kTemporalStructureMode1
46     Записывает в num_frames_in_gof значение 1
47     Записывает в temporal_idx[0] значение 0
48     Записывает в temporal_up_switch[0] значение true
49     Записывает в num_ref_pics[0] значение 1
50     Записывает в pid_diff[0][0] значение 1
51     Выходит из ближайшего цикла или switch — break;
52   Ветка kTemporalStructureMode2
53     Записывает в num_frames_in_gof значение 2
54     Записывает в temporal_idx[0] значение 0
55     Записывает в temporal_up_switch[0] значение true
56     Записывает в num_ref_pics[0] значение 1
57     Записывает в pid_diff[0][0] значение 2
59     Записывает в temporal_idx[1] значение 1
60     Записывает в temporal_up_switch[1] значение true
61     Записывает в num_ref_pics[1] значение 1
62     Записывает в pid_diff[1][0] значение 1
63     Выходит из ближайшего цикла или switch — break;
64   Ветка kTemporalStructureMode3
65     Записывает в num_frames_in_gof значение 4
66     Записывает в temporal_idx[0] значение 0
67     Записывает в temporal_up_switch[0] значение true
68     Записывает в num_ref_pics[0] значение 1
69     Записывает в pid_diff[0][0] значение 4
71     Записывает в temporal_idx[1] значение 2
72     Записывает в temporal_up_switch[1] значение true
73     Записывает в num_ref_pics[1] значение 1
74     Записывает в pid_diff[1][0] значение 1
76     Записывает в temporal_idx[2] значение 1
77     Записывает в temporal_up_switch[2] значение true
78     Записывает в num_ref_pics[2] значение 1
79     Записывает в pid_diff[2][0] значение 2
81     Записывает в temporal_idx[3] значение 2
82     Записывает в temporal_up_switch[3] значение true
83     Записывает в num_ref_pics[3] значение 1
84     Записывает в pid_diff[3][0] значение 1
85     Выходит из ближайшего цикла или switch — break;
86   Ветка default
87     Вызывает RTC_DCHECK_NOTREACHED()
```

<a id="sym-2015095"></a>

## webrtc::GofInfoVP9::CopyGofInfoVP9

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9_globals.h, строка 91 · function

```
void webrtc::GofInfoVP9::CopyGofInfoVP9(const GofInfoVP9 & src)
```

AST · строки 91–101

```
92 Записывает в num_frames_in_gof значение src.num_frames_in_gof
93 Цикл — for (size_t i = 0; i < num_frames_in_gof; ++i)
94   Записывает в temporal_idx[i] значение src.temporal_idx[i]
95   Записывает в temporal_up_switch[i] значение src.temporal_up_switch[i]
96   Записывает в num_ref_pics[i] значение src.num_ref_pics[i]
97   Цикл — for (uint8_t r = 0; r < num_ref_pics[i]; ++r)
98     Записывает в pid_diff[i][r] значение src.pid_diff[i][r]
```

<a id="sym-2015096"></a>

## webrtc::RTPVideoHeaderVP9::InitRTPVideoHeaderVP9

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/include/vp9_globals.h, строка 112 · function

```
void webrtc::RTPVideoHeaderVP9::InitRTPVideoHeaderVP9()
```

AST · строки 112–131

```
113 Записывает в inter_pic_predicted значение false
114 Записывает в flexible_mode значение false
115 Записывает в beginning_of_frame значение false
116 Записывает в end_of_frame значение false
117 Записывает в ss_data_available значение false
118 Записывает в non_ref_for_inter_layer_pred значение false
119 Записывает в picture_id значение kNoPictureId
120 Записывает в max_picture_id значение kMaxTwoBytePictureId
121 Записывает в tl0_pic_idx значение kNoTl0PicIdx
122 Записывает в temporal_idx значение kNoTemporalIdx
123 Записывает в spatial_idx значение kNoSpatialIdx
124 Записывает в temporal_up_switch значение false
125 Записывает в inter_layer_predicted значение false
126 Записывает в gof_idx значение kNoGofIdx
127 Записывает в num_ref_pics значение 0
128 Записывает в num_spatial_layers значение 1
129 Записывает в first_active_layer значение 0
130 Записывает в end_of_picture значение true
```

<a id="sym-2015097"></a>

## webrtc::LibvpxVp9Decoder::LibvpxVp9Decoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_decoder.h, строка 26 · prototype

```
webrtc::LibvpxVp9Decoder::LibvpxVp9Decoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015098"></a>

## webrtc::LibvpxVp9Decoder::~LibvpxVp9Decoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_decoder.h, строка 27 · prototype

```
webrtc::LibvpxVp9Decoder::~LibvpxVp9Decoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015099"></a>

## webrtc::LibvpxVp9Decoder::Configure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_decoder.h, строка 29 · prototype

```
bool webrtc::LibvpxVp9Decoder::Configure(const Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015100"></a>

## webrtc::LibvpxVp9Decoder::Decode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_decoder.h, строка 31 · prototype

```
int webrtc::LibvpxVp9Decoder::Decode(const EncodedImage & input_image,bool missing_frames,int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015101"></a>

## webrtc::LibvpxVp9Decoder::RegisterDecodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_decoder.h, строка 35 · prototype

```
int webrtc::LibvpxVp9Decoder::RegisterDecodeCompleteCallback(DecodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015102"></a>

## webrtc::LibvpxVp9Decoder::Release

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_decoder.h, строка 37 · prototype

```
int webrtc::LibvpxVp9Decoder::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015103"></a>

## webrtc::LibvpxVp9Decoder::GetDecoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_decoder.h, строка 39 · prototype

```
DecoderInfo webrtc::LibvpxVp9Decoder::GetDecoderInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015104"></a>

## webrtc::LibvpxVp9Decoder::ImplementationName

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_decoder.h, строка 40 · prototype

```
const char * webrtc::LibvpxVp9Decoder::ImplementationName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015105"></a>

## webrtc::LibvpxVp9Decoder::ReturnFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_decoder.h, строка 43 · prototype

```
int webrtc::LibvpxVp9Decoder::ReturnFrame(const vpx_image_t * img,uint32_t timestamp,int qp,const webrtc::ColorSpace * explicit_color_space)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015106"></a>

## webrtc::LibvpxVp9Encoder::LibvpxVp9Encoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 39 · prototype

```
webrtc::LibvpxVp9Encoder::LibvpxVp9Encoder(const cricket::VideoCodec & codec,std::unique_ptr<LibvpxInterface> interface,const FieldTrialsView & trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015107"></a>

## webrtc::LibvpxVp9Encoder::SetFecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 45 · prototype

```
void webrtc::LibvpxVp9Encoder::SetFecControllerOverride(FecControllerOverride * fec_controller_override)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015108"></a>

## webrtc::LibvpxVp9Encoder::Release

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 48 · prototype

```
int webrtc::LibvpxVp9Encoder::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015109"></a>

## webrtc::LibvpxVp9Encoder::InitEncode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 50 · prototype

```
int webrtc::LibvpxVp9Encoder::InitEncode(const VideoCodec * codec_settings,const Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015110"></a>

## webrtc::LibvpxVp9Encoder::Encode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 53 · prototype

```
int webrtc::LibvpxVp9Encoder::Encode(const VideoFrame & input_image,const std::vector<VideoFrameType> * frame_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015111"></a>

## webrtc::LibvpxVp9Encoder::RegisterEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 56 · prototype

```
int webrtc::LibvpxVp9Encoder::RegisterEncodeCompleteCallback(EncodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015112"></a>

## webrtc::LibvpxVp9Encoder::SetRates

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 58 · prototype

```
void webrtc::LibvpxVp9Encoder::SetRates(const RateControlParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015113"></a>

## webrtc::LibvpxVp9Encoder::GetEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 60 · prototype

```
EncoderInfo webrtc::LibvpxVp9Encoder::GetEncoderInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015114"></a>

## webrtc::LibvpxVp9Encoder::NumberOfThreads

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 64 · prototype

```
int webrtc::LibvpxVp9Encoder::NumberOfThreads(int width,int height,int number_of_cores)
```

Комментарий исходника

```
Determine number of encoder threads to use.
```

<a id="sym-2015115"></a>

## webrtc::LibvpxVp9Encoder::InitAndSetControlSettings

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 67 · prototype

```
int webrtc::LibvpxVp9Encoder::InitAndSetControlSettings(const VideoCodec * inst)
```

Комментарий исходника

```
Call encoder initialize function and set control settings.
```

<a id="sym-2015116"></a>

## webrtc::LibvpxVp9Encoder::PopulateCodecSpecific

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 69 · prototype

```
bool webrtc::LibvpxVp9Encoder::PopulateCodecSpecific(CodecSpecificInfo * codec_specific,absl::optional<int> * spatial_idx,absl::optional<int> * temporal_idx,const vpx_codec_cx_pkt & pkt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015117"></a>

## webrtc::LibvpxVp9Encoder::FillReferenceIndices

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 73 · prototype

```
void webrtc::LibvpxVp9Encoder::FillReferenceIndices(const vpx_codec_cx_pkt & pkt,size_t pic_num,bool inter_layer_predicted,CodecSpecificInfoVP9 * vp9_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015118"></a>

## webrtc::LibvpxVp9Encoder::UpdateReferenceBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 77 · prototype

```
void webrtc::LibvpxVp9Encoder::UpdateReferenceBuffers(const vpx_codec_cx_pkt & pkt,size_t pic_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015119"></a>

## webrtc::LibvpxVp9Encoder::SetReferences

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 78 · prototype

```
vpx_svc_ref_frame_config_t webrtc::LibvpxVp9Encoder::SetReferences(bool is_key_pic,int first_active_spatial_layer_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015120"></a>

## webrtc::LibvpxVp9Encoder::ExplicitlyConfiguredSpatialLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 81 · prototype

```
bool webrtc::LibvpxVp9Encoder::ExplicitlyConfiguredSpatialLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015121"></a>

## webrtc::LibvpxVp9Encoder::SetSvcRates

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 82 · prototype

```
bool webrtc::LibvpxVp9Encoder::SetSvcRates(const VideoBitrateAllocation & bitrate_allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015122"></a>

## webrtc::LibvpxVp9Encoder::EnableSpatialLayer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 86 · prototype

```
void webrtc::LibvpxVp9Encoder::EnableSpatialLayer(int sid)
```

Комментарий исходника

```
Configures which spatial layers libvpx should encode according to
configuration provided by svc_controller_.
```

<a id="sym-2015123"></a>

## webrtc::LibvpxVp9Encoder::DisableSpatialLayer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 87 · prototype

```
void webrtc::LibvpxVp9Encoder::DisableSpatialLayer(int sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015124"></a>

## webrtc::LibvpxVp9Encoder::SetActiveSpatialLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 88 · prototype

```
void webrtc::LibvpxVp9Encoder::SetActiveSpatialLayers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015125"></a>

## webrtc::LibvpxVp9Encoder::GetEncodedLayerFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 90 · prototype

```
void webrtc::LibvpxVp9Encoder::GetEncodedLayerFrame(const vpx_codec_cx_pkt * pkt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015126"></a>

## webrtc::LibvpxVp9Encoder::EncoderOutputCodedPacketCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 93 · prototype

```
void webrtc::LibvpxVp9Encoder::EncoderOutputCodedPacketCallback(vpx_codec_cx_pkt * pkt,void * user_data)
```

Комментарий исходника

```
Callback function for outputting packets per spatial layer.
```

<a id="sym-2015127"></a>

## webrtc::LibvpxVp9Encoder::DeliverBufferedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 96 · prototype

```
void webrtc::LibvpxVp9Encoder::DeliverBufferedFrame(bool end_of_picture)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015128"></a>

## webrtc::LibvpxVp9Encoder::DropFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 98 · prototype

```
bool webrtc::LibvpxVp9Encoder::DropFrame(uint8_t spatial_idx,uint32_t rtp_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015129"></a>

## webrtc::LibvpxVp9Encoder::MaxIntraTarget

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 106 · prototype

```
uint32_t webrtc::LibvpxVp9Encoder::MaxIntraTarget(uint32_t optimal_buffer_size)
```

Комментарий исходника

```
Determine maximum target for Intra frames

Input:
- optimal_buffer_size : Optimal buffer size
Return Value             : Max target size for Intra frames represented as
percentage of the per frame bandwidth
```

<a id="sym-2015130"></a>

## webrtc::LibvpxVp9Encoder::SteadyStateSize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 108 · prototype

```
size_t webrtc::LibvpxVp9Encoder::SteadyStateSize(int sid,int tid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015131"></a>

## webrtc::LibvpxVp9Encoder::MaybeRewrapRawWithFormat

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 110 · prototype

```
void webrtc::LibvpxVp9Encoder::MaybeRewrapRawWithFormat(vpx_img_fmt fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015132"></a>

## webrtc::LibvpxVp9Encoder::PrepareBufferForProfile0

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 115 · prototype

```
rtc::scoped_refptr<VideoFrameBuffer> webrtc::LibvpxVp9Encoder::PrepareBufferForProfile0(rtc::scoped_refptr<VideoFrameBuffer> buffer)
```

Комментарий исходника

```
Prepares `raw_` to reference image data of `buffer`, or of mapped or scaled
versions of `buffer`. Returns the buffer that got referenced as a result,
allowing the caller to keep a reference to it until after encoding has
finished. On failure to convert the buffer, null is returned.
```

<a id="sym-2015133"></a>

## webrtc::LibvpxVp9Encoder::RefFrameBuffer::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 159 · function

```
bool webrtc::LibvpxVp9Encoder::RefFrameBuffer::operator ==(const RefFrameBuffer & o)
```

AST · строки 159–162

```
160 Возвращает pic_num == o.pic_num && spatial_layer_id == o.spatial_layer_id && temporal_layer_id == o.temporal_layer_id
```

<a id="sym-2015134"></a>

## webrtc::LibvpxVp9Encoder::ParseVariableFramerateConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 185 · prototype

```
VariableFramerateExperiment webrtc::LibvpxVp9Encoder::ParseVariableFramerateConfig(const FieldTrialsView & trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015135"></a>

## webrtc::LibvpxVp9Encoder::ParseQualityScalerConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 194 · prototype

```
QualityScalerExperiment webrtc::LibvpxVp9Encoder::ParseQualityScalerConfig(const FieldTrialsView & trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015136"></a>

## webrtc::LibvpxVp9Encoder::UpdatePerformanceFlags

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 229 · prototype

```
void webrtc::LibvpxVp9Encoder::UpdatePerformanceFlags()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015137"></a>

## webrtc::LibvpxVp9Encoder::ParsePerformanceFlagsFromTrials

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 230 · prototype

```
PerformanceFlags webrtc::LibvpxVp9Encoder::ParsePerformanceFlagsFromTrials(const FieldTrialsView & trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015138"></a>

## webrtc::LibvpxVp9Encoder::GetDefaultPerformanceFlags

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/libvpx_vp9_encoder.h, строка 232 · prototype

```
PerformanceFlags webrtc::LibvpxVp9Encoder::GetDefaultPerformanceFlags()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015139"></a>

## webrtc::GetVp9SvcConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/svc_config.h, строка 24 · prototype

```
std::vector<SpatialLayer> webrtc::GetVp9SvcConfig(VideoCodec & video_codec)
```

Комментарий исходника

```
Uses scalability mode to configure spatial layers.
```

<a id="sym-2015140"></a>

## webrtc::GetSvcConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/svc_config.h, строка 26 · prototype

```
std::vector<SpatialLayer> webrtc::GetSvcConfig(size_t input_width,size_t input_height,float max_framerate_fps,size_t first_active_layer,size_t num_spatial_layers,size_t num_temporal_layers,bool is_screen_sharing,absl::optional<ScalableVideoController::StreamLayersConfig> config=absl::nullopt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015141"></a>

## webrtc::Vp9FrameBufferPool::Vp9FrameBuffer::GetData

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 71 · prototype

```
uint8_t * webrtc::Vp9FrameBufferPool::Vp9FrameBuffer::GetData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015142"></a>

## webrtc::Vp9FrameBufferPool::Vp9FrameBuffer::GetDataSize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 72 · prototype

```
size_t webrtc::Vp9FrameBufferPool::Vp9FrameBuffer::GetDataSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015143"></a>

## webrtc::Vp9FrameBufferPool::Vp9FrameBuffer::SetSize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 73 · prototype

```
void webrtc::Vp9FrameBufferPool::Vp9FrameBuffer::SetSize(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015144"></a>

## webrtc::Vp9FrameBufferPool::InitializeVpxUsePool

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 84 · prototype

```
bool webrtc::Vp9FrameBufferPool::InitializeVpxUsePool(vpx_codec_ctx * vpx_codec_context)
```

Комментарий исходника

```
Configures libvpx to, in the specified context, use this memory pool for
buffers used to decompress frames. This is only supported for VP9.
```

<a id="sym-2015145"></a>

## webrtc::Vp9FrameBufferPool::GetFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 89 · prototype

```
rtc::scoped_refptr<Vp9FrameBuffer> webrtc::Vp9FrameBufferPool::GetFrameBuffer(size_t min_size)
```

Комментарий исходника

```
Gets a frame buffer of at least `min_size`, recycling an available one or
creating a new one. When no longer referenced from the outside the buffer
becomes recyclable.
```

<a id="sym-2015146"></a>

## webrtc::Vp9FrameBufferPool::GetNumBuffersInUse

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 91 · prototype

```
int webrtc::Vp9FrameBufferPool::GetNumBuffersInUse() const
```

Комментарий исходника

```
Gets the number of buffers currently in use (not ready to be recycled).
```

<a id="sym-2015147"></a>

## webrtc::Vp9FrameBufferPool::Resize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 95 · prototype

```
bool webrtc::Vp9FrameBufferPool::Resize(size_t max_number_of_buffers)
```

Комментарий исходника

```
Changes the max amount of buffers in the pool to the new value.
Returns true if change was successful and false if the amount of already
allocated buffers is bigger than new value.
```

<a id="sym-2015148"></a>

## webrtc::Vp9FrameBufferPool::ClearPool

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 98 · prototype

```
void webrtc::Vp9FrameBufferPool::ClearPool()
```

Комментарий исходника

```
Releases allocated buffers, deleting available buffers. Buffers in use are
not deleted until they are no longer referenced.
```

<a id="sym-2015149"></a>

## webrtc::Vp9FrameBufferPool::VpxGetFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 108 · prototype

```
int32_t webrtc::Vp9FrameBufferPool::VpxGetFrameBuffer(void * user_priv,size_t min_size,vpx_codec_frame_buffer * fb)
```

Комментарий исходника

```
InitializeVpxUsePool configures libvpx to call this function when it needs
a new frame buffer. Parameters:
`user_priv` Private data passed to libvpx, InitializeVpxUsePool sets it up
to be a pointer to the pool.
`min_size`  Minimum size needed by libvpx (to decompress a frame).
`fb`        Pointer to the libvpx frame buffer object, this is updated to
use the pool's buffer.
Returns 0 on success. Returns < 0 on failure.
```

<a id="sym-2015150"></a>

## webrtc::Vp9FrameBufferPool::VpxReleaseFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 118 · prototype

```
int32_t webrtc::Vp9FrameBufferPool::VpxReleaseFrameBuffer(void * user_priv,vpx_codec_frame_buffer * fb)
```

Комментарий исходника

```
InitializeVpxUsePool configures libvpx to call this function when it has
finished using one of the pool's frame buffer. Parameters:
`user_priv` Private data passed to libvpx, InitializeVpxUsePool sets it up
to be a pointer to the pool.
`fb`        Pointer to the libvpx frame buffer object, its `priv` will be
a pointer to one of the pool's Vp9FrameBuffer.
```

<a id="sym-2015151"></a>

## webrtc::Vp9FrameBufferPool::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp9/vp9_frame_buffer_pool.h, строка 126 · prototype

```
std::vector<rtc::scoped_refptr<Vp9FrameBuffer>> allocated_buffers_ webrtc::Vp9FrameBufferPool::RTC_GUARDED_BY(buffers_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015152"></a>

## webrtc::VCMDecoderDatabase::VCMDecoderDatabase

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 29 · prototype

```
webrtc::VCMDecoderDatabase::VCMDecoderDatabase()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015153"></a>

## webrtc::VCMDecoderDatabase::VCMDecoderDatabase

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 30 · prototype

```
webrtc::VCMDecoderDatabase::VCMDecoderDatabase(const VCMDecoderDatabase &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015154"></a>

## webrtc::VCMDecoderDatabase::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 31 · prototype

```
VCMDecoderDatabase & webrtc::VCMDecoderDatabase::operator =(const VCMDecoderDatabase &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015155"></a>

## webrtc::VCMDecoderDatabase::~VCMDecoderDatabase

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 32 · prototype

```
webrtc::VCMDecoderDatabase::~VCMDecoderDatabase()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015156"></a>

## webrtc::VCMDecoderDatabase::DeregisterExternalDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 36 · prototype

```
void webrtc::VCMDecoderDatabase::DeregisterExternalDecoder(uint8_t payload_type)
```

Комментарий исходника

```
Returns a pointer to the previously registered decoder or nullptr if none
was registered for the `payload_type`.
```

<a id="sym-2015157"></a>

## webrtc::VCMDecoderDatabase::RegisterExternalDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 37 · prototype

```
void webrtc::VCMDecoderDatabase::RegisterExternalDecoder(uint8_t payload_type,std::unique_ptr<VideoDecoder> external_decoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015158"></a>

## webrtc::VCMDecoderDatabase::IsExternalDecoderRegistered

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 39 · prototype

```
bool webrtc::VCMDecoderDatabase::IsExternalDecoderRegistered(uint8_t payload_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015159"></a>

## webrtc::VCMDecoderDatabase::RegisterReceiveCodec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 41 · prototype

```
void webrtc::VCMDecoderDatabase::RegisterReceiveCodec(uint8_t payload_type,const VideoDecoder::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015160"></a>

## webrtc::VCMDecoderDatabase::DeregisterReceiveCodec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 43 · prototype

```
bool webrtc::VCMDecoderDatabase::DeregisterReceiveCodec(uint8_t payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015161"></a>

## webrtc::VCMDecoderDatabase::DeregisterReceiveCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 44 · prototype

```
void webrtc::VCMDecoderDatabase::DeregisterReceiveCodecs()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015162"></a>

## webrtc::VCMDecoderDatabase::GetDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 51 · prototype

```
VCMGenericDecoder * webrtc::VCMDecoderDatabase::GetDecoder(const VCMEncodedFrame & frame,VCMDecodedFrameCallback * decoded_frame_callback)
```

Комментарий исходника

```
Returns a decoder specified by frame.PayloadType. The decoded frame
callback of the decoder is set to `decoded_frame_callback`. If no such
decoder already exists an instance will be created and initialized.
nullptr is returned if no decoder with the specified payload type was found
and the function failed to create one.
```

<a id="sym-2015163"></a>

## webrtc::VCMDecoderDatabase::CreateAndInitDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 56 · prototype

```
void webrtc::VCMDecoderDatabase::CreateAndInitDecoder(const VCMEncodedFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015164"></a>

## webrtc::VCMDecoderDatabase::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 63 · prototype

```
absl::optional<VCMGenericDecoder> current_decoder_ webrtc::VCMDecoderDatabase::RTC_GUARDED_BY(decoder_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015165"></a>

## webrtc::VCMDecoderDatabase::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoder_database.h, строка 68 · prototype

```
std::map<uint8_t,std::unique_ptr<VideoDecoder>> decoders_ webrtc::VCMDecoderDatabase::RTC_GUARDED_BY(decoder_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015166"></a>

## webrtc::VCMDecodingState::VCMDecodingState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 33 · prototype

```
webrtc::VCMDecodingState::VCMDecodingState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015167"></a>

## webrtc::VCMDecodingState::~VCMDecodingState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 34 · prototype

```
webrtc::VCMDecodingState::~VCMDecodingState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015168"></a>

## webrtc::VCMDecodingState::IsOldFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 36 · prototype

```
bool webrtc::VCMDecodingState::IsOldFrame(const VCMFrameBuffer * frame) const
```

Комментарий исходника

```
Check for old frame
```

<a id="sym-2015169"></a>

## webrtc::VCMDecodingState::IsOldPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 38 · prototype

```
bool webrtc::VCMDecodingState::IsOldPacket(const VCMPacket * packet) const
```

Комментарий исходника

```
Check for old packet
```

<a id="sym-2015170"></a>

## webrtc::VCMDecodingState::ContinuousFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 41 · prototype

```
bool webrtc::VCMDecodingState::ContinuousFrame(const VCMFrameBuffer * frame) const
```

Комментарий исходника

```
Check for frame continuity based on current decoded state. Use best method
possible, i.e. temporal info, picture ID or sequence number.
```

<a id="sym-2015171"></a>

## webrtc::VCMDecodingState::SetState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 42 · prototype

```
void webrtc::VCMDecodingState::SetState(const VCMFrameBuffer * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015172"></a>

## webrtc::VCMDecodingState::CopyFrom

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 43 · prototype

```
void webrtc::VCMDecodingState::CopyFrom(const VCMDecodingState & state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015173"></a>

## webrtc::VCMDecodingState::UpdateEmptyFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 44 · prototype

```
bool webrtc::VCMDecodingState::UpdateEmptyFrame(const VCMFrameBuffer * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015174"></a>

## webrtc::VCMDecodingState::UpdateOldPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 48 · prototype

```
void webrtc::VCMDecodingState::UpdateOldPacket(const VCMPacket * packet)
```

Комментарий исходника

```
Update the sequence number if the timestamp matches current state and the
sequence number is higher than the current one. This accounts for packets
arriving late.
```

<a id="sym-2015175"></a>

## webrtc::VCMDecodingState::SetSeqNum

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 49 · prototype

```
void webrtc::VCMDecodingState::SetSeqNum(uint16_t new_seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015176"></a>

## webrtc::VCMDecodingState::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 50 · prototype

```
void webrtc::VCMDecodingState::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015177"></a>

## webrtc::VCMDecodingState::time_stamp

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 51 · prototype

```
uint32_t webrtc::VCMDecodingState::time_stamp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015178"></a>

## webrtc::VCMDecodingState::sequence_num

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 52 · prototype

```
uint16_t webrtc::VCMDecodingState::sequence_num() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015179"></a>

## webrtc::VCMDecodingState::in_initial_state

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 54 · prototype

```
bool webrtc::VCMDecodingState::in_initial_state() const
```

Комментарий исходника

```
Return true if at initial state.
```

<a id="sym-2015180"></a>

## webrtc::VCMDecodingState::full_sync

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 56 · prototype

```
bool webrtc::VCMDecodingState::full_sync() const
```

Комментарий исходника

```
Return true when sync is on - decode all layers.
```

<a id="sym-2015181"></a>

## webrtc::VCMDecodingState::UpdateSyncState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 59 · prototype

```
void webrtc::VCMDecodingState::UpdateSyncState(const VCMFrameBuffer * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015182"></a>

## webrtc::VCMDecodingState::ContinuousPictureId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 61 · prototype

```
bool webrtc::VCMDecodingState::ContinuousPictureId(int picture_id) const
```

Комментарий исходника

```
Designated continuity functions
```

<a id="sym-2015183"></a>

## webrtc::VCMDecodingState::ContinuousSeqNum

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 62 · prototype

```
bool webrtc::VCMDecodingState::ContinuousSeqNum(uint16_t seq_num) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015184"></a>

## webrtc::VCMDecodingState::ContinuousLayer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 63 · prototype

```
bool webrtc::VCMDecodingState::ContinuousLayer(int temporal_id,int tl0_pic_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015185"></a>

## webrtc::VCMDecodingState::ContinuousFrameRefs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 64 · prototype

```
bool webrtc::VCMDecodingState::ContinuousFrameRefs(const VCMFrameBuffer * frame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015186"></a>

## webrtc::VCMDecodingState::UsingPictureId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 65 · prototype

```
bool webrtc::VCMDecodingState::UsingPictureId(const VCMFrameBuffer * frame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015187"></a>

## webrtc::VCMDecodingState::UsingFlexibleMode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 66 · prototype

```
bool webrtc::VCMDecodingState::UsingFlexibleMode(const VCMFrameBuffer * frame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015188"></a>

## webrtc::VCMDecodingState::AheadOfFramesDecodedClearedTo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 67 · prototype

```
bool webrtc::VCMDecodingState::AheadOfFramesDecodedClearedTo(uint16_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015189"></a>

## webrtc::VCMDecodingState::HaveSpsAndPps

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/decoding_state.h, строка 68 · prototype

```
bool webrtc::VCMDecodingState::HaveSpsAndPps(const std::vector<NaluInfo> & nalus) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015190"></a>

## webrtc::VCMEncodedFrame::VCMEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 26 · prototype

```
webrtc::VCMEncodedFrame::VCMEncodedFrame()
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается VCMEncodedFrame(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2015191"></a>

## webrtc::VCMEncodedFrame::VCMEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 27 · prototype

```
webrtc::VCMEncodedFrame::VCMEncodedFrame(const VCMEncodedFrame &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015192"></a>

## webrtc::VCMEncodedFrame::~VCMEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 29 · prototype

```
webrtc::VCMEncodedFrame::~VCMEncodedFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015193"></a>

## webrtc::VCMEncodedFrame::SetRenderTime

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 33 · function

```
void webrtc::VCMEncodedFrame::SetRenderTime(const int64_t renderTimeMs)
```

Выполняет присваивание _renderTimeMs из renderTimeMs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–35

```
34 Записывает в _renderTimeMs значение renderTimeMs
```

<a id="sym-2015194"></a>

## webrtc::VCMEncodedFrame::PlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 37 · function

```
VideoPlayoutDelay webrtc::VCMEncodedFrame::PlayoutDelay() const
```

AST · строки 37–37

```
37 Возвращает playout_delay_
```

<a id="sym-2015195"></a>

## webrtc::VCMEncodedFrame::SetPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 39 · function

```
void webrtc::VCMEncodedFrame::SetPlayoutDelay(VideoPlayoutDelay playout_delay)
```

Выполняет присваивание playout_delay_ из playout_delay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–41

```
40 Записывает в playout_delay_ значение playout_delay
```

<a id="sym-2015196"></a>

## webrtc::VCMEncodedFrame::EncodedImage

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 46 · function

```
const webrtc::EncodedImage & webrtc::VCMEncodedFrame::EncodedImage() const
```

Границы Ctags · строки 46–48

```
47 Возвращает static_cast<const webrtc::EncodedImage&>(*this)
```

<a id="sym-2015197"></a>

## webrtc::VCMEncodedFrame::RenderTimeMs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 70 · function

```
int64_t webrtc::VCMEncodedFrame::RenderTimeMs() const
```

AST · строки 70–70

```
70 Возвращает _renderTimeMs
```

<a id="sym-2015198"></a>

## webrtc::VCMEncodedFrame::FrameType

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 74 · function

```
webrtc::VideoFrameType webrtc::VCMEncodedFrame::FrameType() const
```

AST · строки 74–74

```
74 Возвращает _frameType
```

<a id="sym-2015199"></a>

## webrtc::VCMEncodedFrame::SetFrameType

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 78 · function

```
void webrtc::VCMEncodedFrame::SetFrameType(webrtc::VideoFrameType frame_type)
```

Выполняет присваивание _frameType из frame_type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–80

```
79 Записывает в _frameType значение frame_type
```

<a id="sym-2015200"></a>

## webrtc::VCMEncodedFrame::rotation

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 84 · function

```
VideoRotation webrtc::VCMEncodedFrame::rotation() const
```

AST · строки 84–84

```
84 Возвращает rotation_
```

<a id="sym-2015201"></a>

## webrtc::VCMEncodedFrame::contentType

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 88 · function

```
VideoContentType webrtc::VCMEncodedFrame::contentType() const
```

AST · строки 88–88

```
88 Возвращает content_type_
```

<a id="sym-2015202"></a>

## webrtc::VCMEncodedFrame::video_timing

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 92 · function

```
EncodedImage::Timing webrtc::VCMEncodedFrame::video_timing() const
```

AST · строки 92–92

```
92 Возвращает timing_
```

<a id="sym-2015203"></a>

## webrtc::VCMEncodedFrame::video_timing_mutable

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 93 · function

```
EncodedImage::Timing * webrtc::VCMEncodedFrame::video_timing_mutable()
```

Применяет унарный оператор & к timing_ и возвращает результат.

AST · строки 93–93

```
93 Возвращает &timing_
```

<a id="sym-2015204"></a>

## webrtc::VCMEncodedFrame::MissingFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 97 · function

```
bool webrtc::VCMEncodedFrame::MissingFrame() const
```

AST · строки 97–97

```
97 Возвращает _missingFrame
```

<a id="sym-2015205"></a>

## webrtc::VCMEncodedFrame::PayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 101 · function

```
uint8_t webrtc::VCMEncodedFrame::PayloadType() const
```

AST · строки 101–101

```
101 Возвращает _payloadType
```

<a id="sym-2015206"></a>

## webrtc::VCMEncodedFrame::CodecSpecific

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 108 · function

```
const CodecSpecificInfo * webrtc::VCMEncodedFrame::CodecSpecific() const
```

Применяет унарный оператор & к _codecSpecificInfo и возвращает результат.

AST · строки 108–108

```
108 Возвращает &_codecSpecificInfo
```

<a id="sym-2015207"></a>

## webrtc::VCMEncodedFrame::SetCodecSpecific

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 109 · function

```
void webrtc::VCMEncodedFrame::SetCodecSpecific(const CodecSpecificInfo * codec_specific)
```

AST · строки 109–111

```
110 Записывает в _codecSpecificInfo значение *codec_specific
```

<a id="sym-2015208"></a>

## webrtc::VCMEncodedFrame::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 114 · prototype

```
void webrtc::VCMEncodedFrame::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015209"></a>

## webrtc::VCMEncodedFrame::CopyCodecSpecific

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/encoded_frame.h, строка 116 · prototype

```
void webrtc::VCMEncodedFrame::CopyCodecSpecific(const RTPVideoHeader * header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015210"></a>

## webrtc::EventWrapper::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/event_wrapper.h, строка 20 · prototype

```
EventWrapper * webrtc::EventWrapper::Create()
```

Комментарий исходника

```
Factory method. Constructor disabled.
```

<a id="sym-2015211"></a>

## webrtc::EventWrapper::~EventWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/event_wrapper.h, строка 22 · function

```
webrtc::EventWrapper::~EventWrapper()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-2015212"></a>

## webrtc::EventWrapper::Set

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/event_wrapper.h, строка 30 · prototype

```
bool webrtc::EventWrapper::Set()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015213"></a>

## webrtc::EventWrapper::Wait

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/event_wrapper.h, строка 42 · prototype

```
EventTypeWrapper webrtc::EventWrapper::Wait(int max_time_ms)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015214"></a>

## webrtc::FecControllerDefault::FecControllerDefault

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 30 · prototype

```
webrtc::FecControllerDefault::FecControllerDefault(Clock * clock,VCMProtectionCallback * protection_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015215"></a>

## webrtc::FecControllerDefault::FecControllerDefault

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 32 · prototype

```
webrtc::FecControllerDefault::FecControllerDefault(Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015216"></a>

## webrtc::FecControllerDefault::FecControllerDefault

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 35 · prototype

```
webrtc::FecControllerDefault::FecControllerDefault(const FecControllerDefault &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015217"></a>

## webrtc::FecControllerDefault::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 36 · prototype

```
FecControllerDefault & webrtc::FecControllerDefault::operator =(const FecControllerDefault &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015218"></a>

## webrtc::FecControllerDefault::SetProtectionCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 38 · prototype

```
void webrtc::FecControllerDefault::SetProtectionCallback(VCMProtectionCallback * protection_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015219"></a>

## webrtc::FecControllerDefault::SetProtectionMethod

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 40 · prototype

```
void webrtc::FecControllerDefault::SetProtectionMethod(bool enable_fec,bool enable_nack)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015220"></a>

## webrtc::FecControllerDefault::SetEncodingData

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 41 · prototype

```
void webrtc::FecControllerDefault::SetEncodingData(size_t width,size_t height,size_t num_temporal_layers,size_t max_payload_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015221"></a>

## webrtc::FecControllerDefault::UpdateFecRates

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 45 · prototype

```
uint32_t webrtc::FecControllerDefault::UpdateFecRates(uint32_t estimated_bitrate_bps,int actual_framerate_fps,uint8_t fraction_lost,std::vector<bool> loss_mask_vector,int64_t round_trip_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015222"></a>

## webrtc::FecControllerDefault::UpdateWithEncodedData

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 50 · prototype

```
void webrtc::FecControllerDefault::UpdateWithEncodedData(size_t encoded_image_length,VideoFrameType encoded_image_frametype)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015223"></a>

## webrtc::FecControllerDefault::UseLossVectorMask

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 52 · prototype

```
bool webrtc::FecControllerDefault::UseLossVectorMask()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015224"></a>

## webrtc::FecControllerDefault::GetProtectionOverheadRateThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 53 · prototype

```
float webrtc::FecControllerDefault::GetProtectionOverheadRateThreshold()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015225"></a>

## webrtc::FecControllerDefault::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 61 · prototype

```
std::unique_ptr<media_optimization::VCMLossProtectionLogic> loss_prot_logic_ webrtc::FecControllerDefault::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015226"></a>

## webrtc::FecControllerDefault::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/fec_controller_default.h, строка 62 · prototype

```
size_t max_payload_size_ webrtc::FecControllerDefault::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015227"></a>

## webrtc::VCMFrameBuffer::VCMFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 31 · prototype

```
webrtc::VCMFrameBuffer::VCMFrameBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015228"></a>

## webrtc::VCMFrameBuffer::~VCMFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 32 · prototype

```
webrtc::VCMFrameBuffer::~VCMFrameBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015229"></a>

## webrtc::VCMFrameBuffer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 34 · prototype

```
void webrtc::VCMFrameBuffer::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015230"></a>

## webrtc::VCMFrameBuffer::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 36 · prototype

```
VCMFrameBufferEnum webrtc::VCMFrameBuffer::InsertPacket(const VCMPacket & packet,int64_t timeInMs,const FrameData & frame_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015231"></a>

## webrtc::VCMFrameBuffer::GetState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 42 · prototype

```
VCMFrameBufferStateEnum webrtc::VCMFrameBuffer::GetState() const
```

Комментарий исходника

```
State
Get current state of frame
```

<a id="sym-2015232"></a>

## webrtc::VCMFrameBuffer::PrepareForDecode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 43 · prototype

```
void webrtc::VCMFrameBuffer::PrepareForDecode(bool continuous)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015233"></a>

## webrtc::VCMFrameBuffer::IsSessionComplete

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 45 · prototype

```
bool webrtc::VCMFrameBuffer::IsSessionComplete() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015234"></a>

## webrtc::VCMFrameBuffer::HaveFirstPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 46 · prototype

```
bool webrtc::VCMFrameBuffer::HaveFirstPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015235"></a>

## webrtc::VCMFrameBuffer::NumPackets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 47 · prototype

```
int webrtc::VCMFrameBuffer::NumPackets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015236"></a>

## webrtc::VCMFrameBuffer::GetLowSeqNum

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 51 · prototype

```
int32_t webrtc::VCMFrameBuffer::GetLowSeqNum() const
```

Комментарий исходника

```
Sequence numbers
Get lowest packet sequence number in frame
```

<a id="sym-2015237"></a>

## webrtc::VCMFrameBuffer::GetHighSeqNum

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 53 · prototype

```
int32_t webrtc::VCMFrameBuffer::GetHighSeqNum() const
```

Комментарий исходника

```
Get highest packet sequence number in frame
```

<a id="sym-2015238"></a>

## webrtc::VCMFrameBuffer::PictureId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 55 · prototype

```
int webrtc::VCMFrameBuffer::PictureId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015239"></a>

## webrtc::VCMFrameBuffer::TemporalId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 56 · prototype

```
int webrtc::VCMFrameBuffer::TemporalId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015240"></a>

## webrtc::VCMFrameBuffer::LayerSync

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 57 · prototype

```
bool webrtc::VCMFrameBuffer::LayerSync() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015241"></a>

## webrtc::VCMFrameBuffer::Tl0PicId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 58 · prototype

```
int webrtc::VCMFrameBuffer::Tl0PicId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015242"></a>

## webrtc::VCMFrameBuffer::GetNaluInfos

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 60 · prototype

```
std::vector<NaluInfo> webrtc::VCMFrameBuffer::GetNaluInfos() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015243"></a>

## webrtc::VCMFrameBuffer::SetGofInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 62 · prototype

```
void webrtc::VCMFrameBuffer::SetGofInfo(const GofInfoVP9 & gof_info,size_t idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015244"></a>

## webrtc::VCMFrameBuffer::IncrementNackCount

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 66 · prototype

```
void webrtc::VCMFrameBuffer::IncrementNackCount()
```

Комментарий исходника

```
Increments a counter to keep track of the number of packets of this frame
which were NACKed before they arrived.
```

<a id="sym-2015245"></a>

## webrtc::VCMFrameBuffer::GetNackCount

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 69 · prototype

```
int16_t webrtc::VCMFrameBuffer::GetNackCount() const
```

Комментарий исходника

```
Returns the number of packets of this frame which were NACKed before they
arrived.
```

<a id="sym-2015246"></a>

## webrtc::VCMFrameBuffer::LatestPacketTimeMs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 71 · prototype

```
int64_t webrtc::VCMFrameBuffer::LatestPacketTimeMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015247"></a>

## webrtc::VCMFrameBuffer::FrameType

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 73 · prototype

```
webrtc::VideoFrameType webrtc::VCMFrameBuffer::FrameType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015248"></a>

## webrtc::VCMFrameBuffer::SetState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer.h, строка 76 · prototype

```
void webrtc::VCMFrameBuffer::SetState(VCMFrameBufferStateEnum state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015249"></a>

## webrtc::video_coding::FrameBuffer::FrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 49 · prototype

```
webrtc::video_coding::FrameBuffer::FrameBuffer(Clock * clock,VCMTiming * timing,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015250"></a>

## webrtc::video_coding::FrameBuffer::FrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 53 · prototype

```
webrtc::video_coding::FrameBuffer::FrameBuffer()
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015251"></a>

## webrtc::video_coding::FrameBuffer::FrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 54 · prototype

```
webrtc::video_coding::FrameBuffer::FrameBuffer(const FrameBuffer &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015252"></a>

## webrtc::video_coding::FrameBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 55 · prototype

```
FrameBuffer & webrtc::video_coding::FrameBuffer::operator =(const FrameBuffer &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015253"></a>

## webrtc::video_coding::FrameBuffer::~FrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 57 · prototype

```
webrtc::video_coding::FrameBuffer::~FrameBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015254"></a>

## webrtc::video_coding::FrameBuffer::InsertFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 61 · prototype

```
int64_t webrtc::video_coding::FrameBuffer::InsertFrame(std::unique_ptr<EncodedFrame> frame)
```

Комментарий исходника

```
Insert a frame into the frame buffer. Returns the picture id
of the last continuous frame or -1 if there is no continuous frame.
```

<a id="sym-2015255"></a>

## webrtc::video_coding::FrameBuffer::NextFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 66 · prototype

```
void webrtc::video_coding::FrameBuffer::NextFrame(int64_t max_wait_time_ms,bool keyframe_required,TaskQueueBase * callback_queue,NextFrameCallback handler)
```

Комментарий исходника

```
Get the next frame for decoding. `handler` is invoked with the next frame
or with nullptr if no frame is ready for decoding after `max_wait_time_ms`.
```

<a id="sym-2015256"></a>

## webrtc::video_coding::FrameBuffer::SetProtectionMode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 75 · prototype

```
void webrtc::video_coding::FrameBuffer::SetProtectionMode(VCMVideoProtection mode)
```

Комментарий исходника

```
Tells the FrameBuffer which protection mode that is in use. Affects
the frame timing.
TODO(philipel): Remove this when new timing calculations has been
implemented.
```

<a id="sym-2015257"></a>

## webrtc::video_coding::FrameBuffer::Stop

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 79 · prototype

```
void webrtc::video_coding::FrameBuffer::Stop()
```

Комментарий исходника

```
Stop the frame buffer, causing any sleeping thread in NextFrame to
return immediately.
```

<a id="sym-2015258"></a>

## webrtc::video_coding::FrameBuffer::UpdateRtt

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 82 · prototype

```
void webrtc::video_coding::FrameBuffer::UpdateRtt(int64_t rtt_ms)
```

Комментарий исходника

```
Updates the RTT for jitter buffer estimation.
```

<a id="sym-2015259"></a>

## webrtc::video_coding::FrameBuffer::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 85 · prototype

```
void webrtc::video_coding::FrameBuffer::Clear()
```

Комментарий исходника

```
Clears the FrameBuffer, removing all the buffered frames.
```

<a id="sym-2015260"></a>

## webrtc::video_coding::FrameBuffer::Size

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 87 · prototype

```
int webrtc::video_coding::FrameBuffer::Size()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015261"></a>

## webrtc::video_coding::FrameBuffer::FrameInfo::FrameInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 91 · prototype

```
webrtc::video_coding::FrameBuffer::FrameInfo::FrameInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015262"></a>

## webrtc::video_coding::FrameBuffer::FrameInfo::FrameInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 92 · prototype

```
webrtc::video_coding::FrameBuffer::FrameInfo::FrameInfo(FrameInfo &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015263"></a>

## webrtc::video_coding::FrameBuffer::FrameInfo::~FrameInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 93 · prototype

```
webrtc::video_coding::FrameBuffer::FrameInfo::~FrameInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015264"></a>

## webrtc::video_coding::FrameBuffer::ValidReferences

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 120 · prototype

```
bool webrtc::video_coding::FrameBuffer::ValidReferences(const EncodedFrame & frame) const
```

Комментарий исходника

```
Check that the references of `frame` are valid.
```

<a id="sym-2015265"></a>

## webrtc::video_coding::FrameBuffer::FindNextFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 122 · prototype

```
int64_t webrtc::video_coding::FrameBuffer::FindNextFrame(Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015266"></a>

## webrtc::video_coding::FrameBuffer::GetNextFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 123 · prototype

```
std::unique_ptr<EncodedFrame> webrtc::video_coding::FrameBuffer::GetNextFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015267"></a>

## webrtc::video_coding::FrameBuffer::StartWaitForNextFrameOnQueue

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 126 · prototype

```
void webrtc::video_coding::FrameBuffer::StartWaitForNextFrameOnQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015268"></a>

## webrtc::video_coding::FrameBuffer::CancelCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 127 · prototype

```
void webrtc::video_coding::FrameBuffer::CancelCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015269"></a>

## webrtc::video_coding::FrameBuffer::PropagateContinuity

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 131 · prototype

```
void webrtc::video_coding::FrameBuffer::PropagateContinuity(FrameMap::iterator start)
```

Комментарий исходника

```
Update all directly dependent and indirectly dependent frames and mark
them as continuous if all their references has been fulfilled.
```

<a id="sym-2015270"></a>

## webrtc::video_coding::FrameBuffer::PropagateDecodability

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 135 · prototype

```
void webrtc::video_coding::FrameBuffer::PropagateDecodability(const FrameInfo & info)
```

Комментарий исходника

```
Marks the frame as decoded and updates all directly dependent frames.
```

<a id="sym-2015271"></a>

## webrtc::video_coding::FrameBuffer::UpdateFrameInfoWithIncomingFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 141 · prototype

```
bool webrtc::video_coding::FrameBuffer::UpdateFrameInfoWithIncomingFrame(const EncodedFrame & frame,FrameMap::iterator info)
```

Комментарий исходника

```
Update the corresponding FrameInfo of `frame` and all FrameInfos that
`frame` references.
Return false if `frame` will never be decodable, true otherwise.
```

<a id="sym-2015272"></a>

## webrtc::video_coding::FrameBuffer::ClearFramesAndHistory

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 145 · prototype

```
void webrtc::video_coding::FrameBuffer::ClearFramesAndHistory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015273"></a>

## webrtc::video_coding::FrameBuffer::CombineAndDeleteFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 151 · prototype

```
std::unique_ptr<EncodedFrame> webrtc::video_coding::FrameBuffer::CombineAndDeleteFrames(std::vector<std::unique_ptr<EncodedFrame>> frames) const
```

Комментарий исходника

```
The cleaner solution would be to have the NextFrame function return a
vector of frames, but until the decoding pipeline can support decoding
multiple frames at the same time we combine all frames to one frame and
return it. See bugs.webrtc.org/10064
```

<a id="sym-2015274"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 158 · prototype

```
FrameMap frames_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Stores only undecoded frames.
```

<a id="sym-2015275"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 159 · prototype

```
DecodedFramesHistory decoded_frames_history_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015276"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 164 · prototype

```
TaskQueueBase * callback_queue_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015277"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 165 · prototype

```
RepeatingTaskHandle callback_task_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015278"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 166 · prototype

```
NextFrameCallback frame_handler_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015279"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 167 · prototype

```
int64_t latest_return_time_ms_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015280"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 168 · prototype

```
bool keyframe_required_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015281"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 170 · prototype

```
JitterEstimator jitter_estimator_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015282"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 171 · prototype

```
VCMTiming * const timing_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015283"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 172 · prototype

```
InterFrameDelay inter_frame_delay_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015284"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 173 · prototype

```
absl::optional<int64_t> last_continuous_frame_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015285"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 174 · prototype

```
std::vector<FrameMap::iterator> frames_to_decode_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015286"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 175 · prototype

```
bool stopped_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015287"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 176 · prototype

```
VCMVideoProtection protection_mode_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015288"></a>

## webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_buffer2.h, строка 177 · prototype

```
int64_t last_log_non_decoded_ms_ webrtc::video_coding::FrameBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015289"></a>

## webrtc::FrameDependenciesCalculator::FrameDependenciesCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_dependencies_calculator.h, строка 28 · prototype

```
webrtc::FrameDependenciesCalculator::FrameDependenciesCalculator()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015290"></a>

## webrtc::FrameDependenciesCalculator::FrameDependenciesCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_dependencies_calculator.h, строка 29 · prototype

```
webrtc::FrameDependenciesCalculator::FrameDependenciesCalculator(const FrameDependenciesCalculator &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015291"></a>

## webrtc::FrameDependenciesCalculator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_dependencies_calculator.h, строка 30 · prototype

```
FrameDependenciesCalculator & webrtc::FrameDependenciesCalculator::operator =(const FrameDependenciesCalculator &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2015292"></a>

## webrtc::FrameDependenciesCalculator::FromBuffersUsage

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_dependencies_calculator.h, строка 34 · prototype

```
absl::InlinedVector<int64_t,5> webrtc::FrameDependenciesCalculator::FromBuffersUsage(int64_t frame_id,rtc::ArrayView<const CodecBufferUsage> buffers_usage)
```

Комментарий исходника

```
Calculates frame dependencies based on previous encoder buffer usage.
```

<a id="sym-2015293"></a>

## webrtc::FrameHasBadRenderTiming

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_helpers.h, строка 21 · prototype

```
bool webrtc::FrameHasBadRenderTiming(Timestamp render_time,Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015294"></a>

## webrtc::TargetVideoDelayIsTooLarge

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_helpers.h, строка 23 · prototype

```
bool webrtc::TargetVideoDelayIsTooLarge(TimeDelta target_video_delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015295"></a>

## webrtc::CombineAndDeleteFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_helpers.h, строка 25 · prototype

```
std::unique_ptr<EncodedFrame> webrtc::CombineAndDeleteFrames(absl::InlinedVector<std::unique_ptr<EncodedFrame>,4> frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015296"></a>

## webrtc::RtpFrameObject::RtpFrameObject

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 21 · prototype

```
webrtc::RtpFrameObject::RtpFrameObject(uint16_t first_seq_num,uint16_t last_seq_num,bool markerBit,int times_nacked,int64_t first_packet_received_time,int64_t last_packet_received_time,uint32_t rtp_timestamp,int64_t ntp_time_ms,const VideoSendTiming & timing,uint8_t payload_type,VideoCodecType codec,VideoRotation rotation,VideoContentType content_type,const RTPVideoHeader & video_header,const absl::optional<webrtc::ColorSpace> & color_space,RtpPacketInfos packet_infos,rtc::scoped_refptr<EncodedImageBuffer> image_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015297"></a>

## webrtc::RtpFrameObject::first_seq_num

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 40 · prototype

```
uint16_t webrtc::RtpFrameObject::first_seq_num() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015298"></a>

## webrtc::RtpFrameObject::last_seq_num

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 41 · prototype

```
uint16_t webrtc::RtpFrameObject::last_seq_num() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015299"></a>

## webrtc::RtpFrameObject::times_nacked

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 42 · prototype

```
int webrtc::RtpFrameObject::times_nacked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015300"></a>

## webrtc::RtpFrameObject::frame_type

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 43 · prototype

```
VideoFrameType webrtc::RtpFrameObject::frame_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015301"></a>

## webrtc::RtpFrameObject::codec_type

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 44 · prototype

```
VideoCodecType webrtc::RtpFrameObject::codec_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015302"></a>

## webrtc::RtpFrameObject::ReceivedTime

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 45 · prototype

```
int64_t webrtc::RtpFrameObject::ReceivedTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015303"></a>

## webrtc::RtpFrameObject::RenderTime

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 46 · prototype

```
int64_t webrtc::RtpFrameObject::RenderTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015304"></a>

## webrtc::RtpFrameObject::delayed_by_retransmission

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 47 · prototype

```
bool webrtc::RtpFrameObject::delayed_by_retransmission() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015305"></a>

## webrtc::RtpFrameObject::GetRtpVideoHeader

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 48 · prototype

```
const RTPVideoHeader & webrtc::RtpFrameObject::GetRtpVideoHeader() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015306"></a>

## webrtc::RtpFrameObject::mutable_data

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/frame_object.h, строка 50 · function

```
uint8_t * webrtc::RtpFrameObject::mutable_data()
```

Возвращает результат image_buffer_->data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает image_buffer_->data()
```

<a id="sym-2015307"></a>

## webrtc::FrameInfo::FrameInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 31 · prototype

```
webrtc::FrameInfo::FrameInfo()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015308"></a>

## webrtc::FrameInfo::FrameInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 32 · prototype

```
webrtc::FrameInfo::FrameInfo(const FrameInfo &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015309"></a>

## webrtc::FrameInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 33 · prototype

```
FrameInfo & webrtc::FrameInfo::operator =(const FrameInfo &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015310"></a>

## webrtc::FrameInfo::FrameInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 34 · prototype

```
webrtc::FrameInfo::FrameInfo(FrameInfo &&)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015311"></a>

## webrtc::FrameInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 35 · prototype

```
FrameInfo & webrtc::FrameInfo::operator =(FrameInfo &&)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2015312"></a>

## webrtc::VCMDecodedFrameCallback::VCMDecodedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 53 · prototype

```
webrtc::VCMDecodedFrameCallback::VCMDecodedFrameCallback(VCMTiming * timing,Clock * clock,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015313"></a>

## webrtc::VCMDecodedFrameCallback::SetUserReceiveCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 57 · prototype

```
void webrtc::VCMDecodedFrameCallback::SetUserReceiveCallback(VCMReceiveCallback * receiveCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015314"></a>

## webrtc::VCMDecodedFrameCallback::UserReceiveCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 58 · prototype

```
VCMReceiveCallback * webrtc::VCMDecodedFrameCallback::UserReceiveCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015315"></a>

## webrtc::VCMDecodedFrameCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 60 · prototype

```
int32_t webrtc::VCMDecodedFrameCallback::Decoded(VideoFrame & decodedImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015316"></a>

## webrtc::VCMDecodedFrameCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 61 · prototype

```
int32_t webrtc::VCMDecodedFrameCallback::Decoded(VideoFrame & decodedImage,int64_t decode_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015317"></a>

## webrtc::VCMDecodedFrameCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 62 · prototype

```
void webrtc::VCMDecodedFrameCallback::Decoded(VideoFrame & decodedImage,absl::optional<int32_t> decode_time_ms,absl::optional<uint8_t> qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015318"></a>

## webrtc::VCMDecodedFrameCallback::OnDecoderInfoChanged

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 66 · prototype

```
void webrtc::VCMDecodedFrameCallback::OnDecoderInfoChanged(const VideoDecoder::DecoderInfo & decoder_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015319"></a>

## webrtc::VCMDecodedFrameCallback::Map

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 68 · prototype

```
void webrtc::VCMDecodedFrameCallback::Map(FrameInfo frameInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015320"></a>

## webrtc::VCMDecodedFrameCallback::ClearTimestampMap

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 69 · prototype

```
void webrtc::VCMDecodedFrameCallback::ClearTimestampMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015321"></a>

## webrtc::VCMDecodedFrameCallback::FindFrameInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 72 · prototype

```
std::pair<absl::optional<FrameInfo>,size_t> webrtc::VCMDecodedFrameCallback::FindFrameInfo(uint32_t rtp_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015322"></a>

## webrtc::VCMDecodedFrameCallback::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 85 · prototype

```
std::deque<FrameInfo> frame_infos_ webrtc::VCMDecodedFrameCallback::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015323"></a>

## webrtc::VCMGenericDecoder::VCMGenericDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 91 · prototype

```
webrtc::VCMGenericDecoder::VCMGenericDecoder(VideoDecoder * decoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015324"></a>

## webrtc::VCMGenericDecoder::~VCMGenericDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 92 · prototype

```
webrtc::VCMGenericDecoder::~VCMGenericDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015325"></a>

## webrtc::VCMGenericDecoder::Configure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 97 · prototype

```
bool webrtc::VCMGenericDecoder::Configure(const VideoDecoder::Settings & settings)
```

Комментарий исходника

```
Initialize the decoder with the information from the `settings`
```

<a id="sym-2015326"></a>

## webrtc::VCMGenericDecoder::Decode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 104 · prototype

```
int32_t webrtc::VCMGenericDecoder::Decode(const VCMEncodedFrame & inputFrame,Timestamp now)
```

Комментарий исходника

```
Decode to a raw I420 frame,

inputVideoBuffer reference to encoded video frame
```

<a id="sym-2015327"></a>

## webrtc::VCMGenericDecoder::RegisterDecodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 109 · prototype

```
int32_t webrtc::VCMGenericDecoder::RegisterDecodeCompleteCallback(VCMDecodedFrameCallback * callback)
```

Комментарий исходника

```
Set decode callback. Deregistering while decoding is illegal.
```

<a id="sym-2015328"></a>

## webrtc::VCMGenericDecoder::IsSameDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/generic_decoder.h, строка 111 · function

```
bool webrtc::VCMGenericDecoder::IsSameDecoder(VideoDecoder * decoder) const
```

Результат определяет оператор == для левого операнда decoder_ и правого операнда decoder.

AST · строки 111–113

```
112 Возвращает decoder_ == decoder
```

<a id="sym-2015329"></a>

## webrtc::H264PacketBuffer::H264PacketBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_packet_buffer.h, строка 33 · prototype

```
webrtc::H264PacketBuffer::H264PacketBuffer(bool idr_only_keyframes_allowed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015330"></a>

## webrtc::H264PacketBuffer::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_packet_buffer.h, строка 36 · prototype

```
ABSL_MUST_USE_RESULT InsertResult webrtc::H264PacketBuffer::InsertPacket(std::unique_ptr<Packet> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015331"></a>

## webrtc::H264PacketBuffer::GetPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_packet_buffer.h, строка 41 · prototype

```
std::unique_ptr<Packet> & webrtc::H264PacketBuffer::GetPacket(int64_t unwrapped_seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015332"></a>

## webrtc::H264PacketBuffer::BeginningOfStream

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_packet_buffer.h, строка 42 · prototype

```
bool webrtc::H264PacketBuffer::BeginningOfStream(const Packet & packet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015333"></a>

## webrtc::H264PacketBuffer::FindFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_packet_buffer.h, строка 43 · prototype

```
std::vector<std::unique_ptr<Packet>> webrtc::H264PacketBuffer::FindFrames(int64_t unwrapped_seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015334"></a>

## webrtc::H264PacketBuffer::MaybeAssembleFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_packet_buffer.h, строка 44 · prototype

```
bool webrtc::H264PacketBuffer::MaybeAssembleFrame(int64_t start_seq_num_unwrapped,int64_t end_sequence_number_unwrapped,std::vector<std::unique_ptr<Packet>> & packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015335"></a>

## webrtc::H264SpropParameterSets::H264SpropParameterSets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sprop_parameter_sets.h, строка 22 · function

```
webrtc::H264SpropParameterSets::H264SpropParameterSets()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-2015336"></a>

## webrtc::H264SpropParameterSets::H264SpropParameterSets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sprop_parameter_sets.h, строка 24 · prototype

```
webrtc::H264SpropParameterSets::H264SpropParameterSets(const H264SpropParameterSets &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015337"></a>

## webrtc::H264SpropParameterSets::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sprop_parameter_sets.h, строка 25 · prototype

```
H264SpropParameterSets & webrtc::H264SpropParameterSets::operator =(const H264SpropParameterSets &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015338"></a>

## webrtc::H264SpropParameterSets::DecodeSprop

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sprop_parameter_sets.h, строка 27 · prototype

```
bool webrtc::H264SpropParameterSets::DecodeSprop(const std::string & sprop)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015339"></a>

## webrtc::H264SpropParameterSets::sps_nalu

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sprop_parameter_sets.h, строка 28 · function

```
const std::vector<uint8_t> & webrtc::H264SpropParameterSets::sps_nalu()
```

Границы Ctags · строки 28–28

```
28 Возвращает sps_
```

<a id="sym-2015340"></a>

## webrtc::H264SpropParameterSets::pps_nalu

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sprop_parameter_sets.h, строка 29 · function

```
const std::vector<uint8_t> & webrtc::H264SpropParameterSets::pps_nalu()
```

Границы Ctags · строки 29–29

```
29 Возвращает pps_
```

<a id="sym-2015341"></a>

## webrtc::video_coding::H264SpsPpsTracker::H264SpsPpsTracker

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 35 · prototype

```
webrtc::video_coding::H264SpsPpsTracker::H264SpsPpsTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015342"></a>

## webrtc::video_coding::H264SpsPpsTracker::~H264SpsPpsTracker

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 36 · prototype

```
webrtc::video_coding::H264SpsPpsTracker::~H264SpsPpsTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015343"></a>

## webrtc::video_coding::H264SpsPpsTracker::CopyAndFixBitstream

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 39 · prototype

```
FixedBitstream webrtc::video_coding::H264SpsPpsTracker::CopyAndFixBitstream(rtc::ArrayView<const uint8_t> bitstream,RTPVideoHeader * video_header)
```

Комментарий исходника

```
Returns fixed bitstream and modifies `video_header`.
```

<a id="sym-2015344"></a>

## webrtc::video_coding::H264SpsPpsTracker::InsertSpsPpsNalus

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 42 · prototype

```
void webrtc::video_coding::H264SpsPpsTracker::InsertSpsPpsNalus(const std::vector<uint8_t> & sps,const std::vector<uint8_t> & pps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015345"></a>

## webrtc::video_coding::H264SpsPpsTracker::PpsInfo::PpsInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 47 · prototype

```
webrtc::video_coding::H264SpsPpsTracker::PpsInfo::PpsInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015346"></a>

## webrtc::video_coding::H264SpsPpsTracker::PpsInfo::PpsInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 48 · prototype

```
webrtc::video_coding::H264SpsPpsTracker::PpsInfo::PpsInfo(PpsInfo && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015347"></a>

## webrtc::video_coding::H264SpsPpsTracker::PpsInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 49 · prototype

```
PpsInfo & webrtc::video_coding::H264SpsPpsTracker::PpsInfo::operator =(PpsInfo && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015348"></a>

## webrtc::video_coding::H264SpsPpsTracker::PpsInfo::~PpsInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 50 · prototype

```
webrtc::video_coding::H264SpsPpsTracker::PpsInfo::~PpsInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015349"></a>

## webrtc::video_coding::H264SpsPpsTracker::SpsInfo::SpsInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 58 · prototype

```
webrtc::video_coding::H264SpsPpsTracker::SpsInfo::SpsInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015350"></a>

## webrtc::video_coding::H264SpsPpsTracker::SpsInfo::SpsInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 59 · prototype

```
webrtc::video_coding::H264SpsPpsTracker::SpsInfo::SpsInfo(SpsInfo && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015351"></a>

## webrtc::video_coding::H264SpsPpsTracker::SpsInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 60 · prototype

```
SpsInfo & webrtc::video_coding::H264SpsPpsTracker::SpsInfo::operator =(SpsInfo && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015352"></a>

## webrtc::video_coding::H264SpsPpsTracker::SpsInfo::~SpsInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/h264_sps_pps_tracker.h, строка 61 · prototype

```
webrtc::video_coding::H264SpsPpsTracker::SpsInfo::~SpsInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015353"></a>

## webrtc::video_coding::Histogram::Histogram

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/histogram.h, строка 23 · prototype

```
webrtc::video_coding::Histogram::Histogram(size_t num_buckets,size_t max_num_values)
```

Комментарий исходника

```
A discrete histogram where every bucket with range [0, num_buckets).
Values greater or equal to num_buckets will be placed in the last bucket.
```

<a id="sym-2015354"></a>

## webrtc::video_coding::Histogram::Add

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/histogram.h, строка 27 · prototype

```
void webrtc::video_coding::Histogram::Add(size_t value)
```

Комментарий исходника

```
Add a value to the histogram. If there already is max_num_values in the
histogram then the oldest value will be replaced with the new value.
```

<a id="sym-2015355"></a>

## webrtc::video_coding::Histogram::InverseCdf

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/histogram.h, строка 31 · prototype

```
size_t webrtc::video_coding::Histogram::InverseCdf(float probability) const
```

Комментарий исходника

```
Calculates how many buckets have to be summed in order to accumulate at
least the given probability.
```

<a id="sym-2015356"></a>

## webrtc::video_coding::Histogram::NumValues

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/histogram.h, строка 34 · prototype

```
size_t webrtc::video_coding::Histogram::NumValues() const
```

Комментарий исходника

```
How many values that make up this histogram.
```

<a id="sym-2015357"></a>

## webrtc::VideoCodecInitializer::SetupCodec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_codec_initializer.h, строка 33 · prototype

```
bool webrtc::VideoCodecInitializer::SetupCodec(const VideoEncoderConfig & config,const std::vector<VideoStream> & streams,VideoCodec * codec)
```

Комментарий исходника

```
Takes a VideoEncoderConfig and the VideoStream configuration and
translates them into the old school VideoCodec type.
It also creates a VideoBitrateAllocator instance, suitable for the codec
type used. For instance, VP8 will create an allocator than can handle
simulcast and temporal layering.
GetBitrateAllocator is called implicitly from here, no need to call again.
```

<a id="sym-2015358"></a>

## webrtc::VideoCodecInitializer::VideoEncoderConfigToVideoCodec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_codec_initializer.h, строка 38 · prototype

```
VideoCodec webrtc::VideoCodecInitializer::VideoEncoderConfigToVideoCodec(const VideoEncoderConfig & config,const std::vector<VideoStream> & streams)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015359"></a>

## webrtc::CodecSpecificInfo::CodecSpecificInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_codec_interface.h, строка 106 · prototype

```
webrtc::CodecSpecificInfo::CodecSpecificInfo()
```

Вхождение вызова · строки 106–106

```
106 В теле другой функции вызывается CodecSpecificInfo(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2015360"></a>

## webrtc::CodecSpecificInfo::CodecSpecificInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_codec_interface.h, строка 107 · prototype

```
webrtc::CodecSpecificInfo::CodecSpecificInfo(const CodecSpecificInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015361"></a>

## webrtc::CodecSpecificInfo::~CodecSpecificInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_codec_interface.h, строка 108 · prototype

```
webrtc::CodecSpecificInfo::~CodecSpecificInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015362"></a>

## webrtc::VideoCodingModule::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 31 · prototype

```
VideoCodingModule * webrtc::VideoCodingModule::Create(Clock * clock,const FieldTrialsView * field_trials=nullptr)
```

Комментарий исходника

```
DEPRECATED.
```

<a id="sym-2015363"></a>

## webrtc::VideoCodingModule::~VideoCodingModule

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 35 · prototype

```
webrtc::VideoCodingModule::~VideoCodingModule()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015364"></a>

## webrtc::VideoCodingModule::RegisterReceiveCodec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 52 · prototype

```
void webrtc::VideoCodingModule::RegisterReceiveCodec(uint8_t payload_type,const VideoDecoder::Settings & settings)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015365"></a>

## webrtc::VideoCodingModule::RegisterExternalDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 60 · prototype

```
void webrtc::VideoCodingModule::RegisterExternalDecoder(VideoDecoder * externalDecoder,uint8_t payloadType)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015366"></a>

## webrtc::VideoCodingModule::RegisterReceiveCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 75 · prototype

```
int32_t webrtc::VideoCodingModule::RegisterReceiveCallback(VCMReceiveCallback * receiveCallback)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015367"></a>

## webrtc::VideoCodingModule::RegisterFrameTypeCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 91 · prototype

```
int32_t webrtc::VideoCodingModule::RegisterFrameTypeCallback(VCMFrameTypeCallback * frameTypeCallback)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015368"></a>

## webrtc::VideoCodingModule::RegisterPacketRequestCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 103 · prototype

```
int32_t webrtc::VideoCodingModule::RegisterPacketRequestCallback(VCMPacketRequestCallback * callback)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015369"></a>

## webrtc::VideoCodingModule::Decode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 113 · prototype

```
int32_t webrtc::VideoCodingModule::Decode(uint16_t maxWaitTimeMs=200)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015370"></a>

## webrtc::VideoCodingModule::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 129 · prototype

```
int32_t webrtc::VideoCodingModule::IncomingPacket(const uint8_t * incomingPayload,size_t payloadLength,const RTPHeader & rtp_header,const RTPVideoHeader & video_header)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015371"></a>

## webrtc::VideoCodingModule::SetNackSettings

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 140 · prototype

```
void webrtc::VideoCodingModule::SetNackSettings(size_t max_nack_list_size,int max_packet_age_to_nack,int max_incomplete_time_ms)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015372"></a>

## webrtc::VideoCodingModule::Process

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding.h, строка 145 · prototype

```
void webrtc::VideoCodingModule::Process()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015373"></a>

## webrtc::VCMReceiveCallback::FrameToRender

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 53 · prototype

```
int32_t webrtc::VCMReceiveCallback::FrameToRender(VideoFrame & videoFrame,absl::optional<uint8_t> qp,TimeDelta decode_time,VideoContentType content_type)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015374"></a>

## webrtc::VCMReceiveCallback::OnDroppedFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 58 · prototype

```
void webrtc::VCMReceiveCallback::OnDroppedFrames(uint32_t frames_dropped)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015375"></a>

## webrtc::VCMReceiveCallback::OnIncomingPayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 61 · prototype

```
void webrtc::VCMReceiveCallback::OnIncomingPayloadType(int payload_type)
```

Комментарий исходника

```
Called when the current receive codec changes.
```

<a id="sym-2015376"></a>

## webrtc::VCMReceiveCallback::OnDecoderInfoChanged

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 62 · prototype

```
void webrtc::VCMReceiveCallback::OnDecoderInfoChanged(const VideoDecoder::DecoderInfo & decoder_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015377"></a>

## webrtc::VCMReceiveCallback::~VCMReceiveCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 66 · function

```
webrtc::VCMReceiveCallback::~VCMReceiveCallback()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-2015378"></a>

## webrtc::VCMReceiveStatisticsCallback::OnCompleteFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 73 · prototype

```
void webrtc::VCMReceiveStatisticsCallback::OnCompleteFrame(bool is_keyframe,size_t size_bytes,VideoContentType content_type)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015379"></a>

## webrtc::VCMReceiveStatisticsCallback::OnDroppedFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 77 · prototype

```
void webrtc::VCMReceiveStatisticsCallback::OnDroppedFrames(uint32_t frames_dropped)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015380"></a>

## webrtc::VCMReceiveStatisticsCallback::OnFrameBufferTimingsUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 79 · prototype

```
void webrtc::VCMReceiveStatisticsCallback::OnFrameBufferTimingsUpdated(int max_decode_ms,int current_delay_ms,int target_delay_ms,int jitter_buffer_ms,int min_playout_delay_ms,int render_delay_ms)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015381"></a>

## webrtc::VCMReceiveStatisticsCallback::OnTimingFrameInfoUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 86 · prototype

```
void webrtc::VCMReceiveStatisticsCallback::OnTimingFrameInfoUpdated(const TimingFrameInfo & info)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015382"></a>

## webrtc::VCMReceiveStatisticsCallback::~VCMReceiveStatisticsCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 89 · function

```
webrtc::VCMReceiveStatisticsCallback::~VCMReceiveStatisticsCallback()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-2015383"></a>

## webrtc::VCMFrameTypeCallback::RequestKeyFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 97 · prototype

```
int32_t webrtc::VCMFrameTypeCallback::RequestKeyFrame()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015384"></a>

## webrtc::VCMFrameTypeCallback::~VCMFrameTypeCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 100 · function

```
webrtc::VCMFrameTypeCallback::~VCMFrameTypeCallback()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-2015385"></a>

## webrtc::VCMPacketRequestCallback::ResendPackets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 110 · prototype

```
int32_t webrtc::VCMPacketRequestCallback::ResendPackets(const uint16_t * sequenceNumbers,uint16_t length)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015386"></a>

## webrtc::VCMPacketRequestCallback::~VCMPacketRequestCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/include/video_coding_defines.h, строка 114 · function

```
webrtc::VCMPacketRequestCallback::~VCMPacketRequestCallback()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-2015387"></a>

## webrtc::VCMJitterSample::VCMJitterSample

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 44 · function

```
webrtc::VCMJitterSample::VCMJitterSample()
```

AST · строки 44–44

```
44 Инициализирует — : timestamp(0), frame_size(0), latest_packet_time(-1)
44 Пустое тело функции.
```

<a id="sym-2015388"></a>

## webrtc::TimestampLessThan::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 52 · function

```
bool webrtc::TimestampLessThan::operator ()(uint32_t timestamp1,uint32_t timestamp2) const
```

Возвращает результат IsNewerTimestamp с аргументами timestamp2, timestamp1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает IsNewerTimestamp(timestamp2, timestamp1)
```

<a id="sym-2015389"></a>

## webrtc::FrameList::InsertFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 60 · prototype

```
void webrtc::FrameList::InsertFrame(VCMFrameBuffer * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015390"></a>

## webrtc::FrameList::PopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 61 · prototype

```
VCMFrameBuffer * webrtc::FrameList::PopFrame(uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015391"></a>

## webrtc::FrameList::Front

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 62 · prototype

```
VCMFrameBuffer * webrtc::FrameList::Front() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015392"></a>

## webrtc::FrameList::Back

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 63 · prototype

```
VCMFrameBuffer * webrtc::FrameList::Back() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015393"></a>

## webrtc::FrameList::RecycleFramesUntilKeyFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 64 · prototype

```
int webrtc::FrameList::RecycleFramesUntilKeyFrame(FrameList::iterator * key_frame_it,UnorderedFrameList * free_frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015394"></a>

## webrtc::FrameList::CleanUpOldOrEmptyFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 66 · prototype

```
void webrtc::FrameList::CleanUpOldOrEmptyFrames(VCMDecodingState * decoding_state,UnorderedFrameList * free_frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015395"></a>

## webrtc::FrameList::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 68 · prototype

```
void webrtc::FrameList::Reset(UnorderedFrameList * free_frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015396"></a>

## webrtc::VCMJitterBuffer::VCMJitterBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 73 · prototype

```
webrtc::VCMJitterBuffer::VCMJitterBuffer(Clock * clock,std::unique_ptr<EventWrapper> event,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015397"></a>

## webrtc::VCMJitterBuffer::~VCMJitterBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 77 · prototype

```
webrtc::VCMJitterBuffer::~VCMJitterBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015398"></a>

## webrtc::VCMJitterBuffer::VCMJitterBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 79 · prototype

```
webrtc::VCMJitterBuffer::VCMJitterBuffer(const VCMJitterBuffer &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015399"></a>

## webrtc::VCMJitterBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 80 · prototype

```
VCMJitterBuffer & webrtc::VCMJitterBuffer::operator =(const VCMJitterBuffer &)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015400"></a>

## webrtc::VCMJitterBuffer::Start

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 83 · prototype

```
void webrtc::VCMJitterBuffer::Start()
```

Комментарий исходника

```
Initializes and starts jitter buffer.
```

<a id="sym-2015401"></a>

## webrtc::VCMJitterBuffer::Stop

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 86 · prototype

```
void webrtc::VCMJitterBuffer::Stop()
```

Комментарий исходника

```
Signals all internal events and stops the jitter buffer.
```

<a id="sym-2015402"></a>

## webrtc::VCMJitterBuffer::Running

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 89 · prototype

```
bool webrtc::VCMJitterBuffer::Running() const
```

Комментарий исходника

```
Returns true if the jitter buffer is running.
```

<a id="sym-2015403"></a>

## webrtc::VCMJitterBuffer::Flush

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 92 · prototype

```
void webrtc::VCMJitterBuffer::Flush()
```

Комментарий исходника

```
Empty the jitter buffer of all its data.
```

<a id="sym-2015404"></a>

## webrtc::VCMJitterBuffer::num_packets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 95 · prototype

```
int webrtc::VCMJitterBuffer::num_packets() const
```

Комментарий исходника

```
Gets number of packets received.
```

<a id="sym-2015405"></a>

## webrtc::VCMJitterBuffer::num_duplicated_packets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 98 · prototype

```
int webrtc::VCMJitterBuffer::num_duplicated_packets() const
```

Комментарий исходника

```
Gets number of duplicated packets received.
```

<a id="sym-2015406"></a>

## webrtc::VCMJitterBuffer::NextCompleteFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 102 · prototype

```
VCMEncodedFrame * webrtc::VCMJitterBuffer::NextCompleteFrame(uint32_t max_wait_time_ms)
```

Комментарий исходника

```
Wait `max_wait_time_ms` for a complete frame to arrive.
If found, a pointer to the frame is returned. Returns nullptr otherwise.
```

<a id="sym-2015407"></a>

## webrtc::VCMJitterBuffer::ExtractAndSetDecode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 106 · prototype

```
VCMEncodedFrame * webrtc::VCMJitterBuffer::ExtractAndSetDecode(uint32_t timestamp)
```

Комментарий исходника

```
Extract frame corresponding to input timestamp.
Frame will be set to a decoding state.
```

<a id="sym-2015408"></a>

## webrtc::VCMJitterBuffer::ReleaseFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 110 · prototype

```
void webrtc::VCMJitterBuffer::ReleaseFrame(VCMEncodedFrame * frame)
```

Комментарий исходника

```
Releases a frame returned from the jitter buffer, should be called when
done with decoding.
```

<a id="sym-2015409"></a>

## webrtc::VCMJitterBuffer::LastPacketTime

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 115 · prototype

```
int64_t webrtc::VCMJitterBuffer::LastPacketTime(const VCMEncodedFrame * frame,bool * retransmitted) const
```

Комментарий исходника

```
Returns the time in ms when the latest packet was inserted into the frame.
Retransmitted is set to true if any of the packets belonging to the frame
has been retransmitted.
```

<a id="sym-2015410"></a>

## webrtc::VCMJitterBuffer::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 121 · prototype

```
VCMFrameBufferEnum webrtc::VCMJitterBuffer::InsertPacket(const VCMPacket & packet,bool * retransmitted)
```

Комментарий исходника

```
Inserts a packet into a frame returned from GetFrame().
If the return value is <= 0, `frame` is invalidated and the pointer must
be dropped after this function returns.
```

<a id="sym-2015411"></a>

## webrtc::VCMJitterBuffer::EstimatedJitterMs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 124 · prototype

```
uint32_t webrtc::VCMJitterBuffer::EstimatedJitterMs()
```

Комментарий исходника

```
Returns the estimated jitter in milliseconds.
```

<a id="sym-2015412"></a>

## webrtc::VCMJitterBuffer::SetNackSettings

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 126 · prototype

```
void webrtc::VCMJitterBuffer::SetNackSettings(size_t max_nack_list_size,int max_packet_age_to_nack,int max_incomplete_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015413"></a>

## webrtc::VCMJitterBuffer::GetNackList

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 131 · prototype

```
std::vector<uint16_t> webrtc::VCMJitterBuffer::GetNackList(bool * request_key_frame)
```

Комментарий исходника

```
Returns a list of the sequence numbers currently missing.
```

<a id="sym-2015414"></a>

## webrtc::VCMJitterBuffer::SequenceNumberLessThan::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 136 · function

```
bool webrtc::VCMJitterBuffer::SequenceNumberLessThan::operator ()(const uint16_t & sequence_number1,const uint16_t & sequence_number2) const
```

Возвращает результат IsNewerSequenceNumber с аргументами sequence_number2, sequence_number1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает IsNewerSequenceNumber(sequence_number2, sequence_number1)
```

<a id="sym-2015415"></a>

## webrtc::VCMJitterBuffer::GetFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 147 · prototype

```
VCMFrameBufferEnum webrtc::VCMJitterBuffer::GetFrame(const VCMPacket & packet,VCMFrameBuffer ** frame,FrameList ** frame_list)
```

Комментарий исходника

```
Gets the frame assigned to the timestamp of the packet. May recycle
existing frames if no free frames are available. Returns an error code if
failing, or kNoError on success. `frame_list` contains which list the
packet was in, or NULL if it was not in a FrameList (a new frame).
```

<a id="sym-2015416"></a>

## webrtc::VCMJitterBuffer::IsContinuousInState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 154 · prototype

```
bool webrtc::VCMJitterBuffer::IsContinuousInState(const VCMFrameBuffer & frame,const VCMDecodingState & decoding_state) const
```

Комментарий исходника

```
Returns true if `frame` is continuous in `decoding_state`, not taking
decodable frames into account.
```

<a id="sym-2015417"></a>

## webrtc::VCMJitterBuffer::IsContinuous

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 159 · prototype

```
bool webrtc::VCMJitterBuffer::IsContinuous(const VCMFrameBuffer & frame) const
```

Комментарий исходника

```
Returns true if `frame` is continuous in the `last_decoded_state_`, taking
all decodable frames into account.
```

<a id="sym-2015418"></a>

## webrtc::VCMJitterBuffer::FindAndInsertContinuousFramesWithState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 164 · prototype

```
void webrtc::VCMJitterBuffer::FindAndInsertContinuousFramesWithState(const VCMDecodingState & decoded_state)
```

Комментарий исходника

```
Looks for frames in `incomplete_frames_` which are continuous in the
provided `decoded_state`. Starts the search from the timestamp of
`decoded_state`.
```

<a id="sym-2015419"></a>

## webrtc::VCMJitterBuffer::FindAndInsertContinuousFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 170 · prototype

```
void webrtc::VCMJitterBuffer::FindAndInsertContinuousFrames(const VCMFrameBuffer & new_frame)
```

Комментарий исходника

```
Looks for frames in `incomplete_frames_` which are continuous in
`last_decoded_state_` taking all decodable frames into account. Starts
the search from `new_frame`.
```

<a id="sym-2015420"></a>

## webrtc::VCMJitterBuffer::NextFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 172 · prototype

```
VCMFrameBuffer * webrtc::VCMJitterBuffer::NextFrame() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015421"></a>

## webrtc::VCMJitterBuffer::UpdateNackList

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 176 · prototype

```
bool webrtc::VCMJitterBuffer::UpdateNackList(uint16_t sequence_number)
```

Комментарий исходника

```
Returns true if the NACK list was updated to cover sequence numbers up to
`sequence_number`. If false a key frame is needed to get into a state where
we can continue decoding.
```

<a id="sym-2015422"></a>

## webrtc::VCMJitterBuffer::TooLargeNackList

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 178 · prototype

```
bool webrtc::VCMJitterBuffer::TooLargeNackList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015423"></a>

## webrtc::VCMJitterBuffer::HandleTooLargeNackList

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 181 · prototype

```
bool webrtc::VCMJitterBuffer::HandleTooLargeNackList()
```

Комментарий исходника

```
Returns true if the NACK list was reduced without problem. If false a key
frame is needed to get into a state where we can continue decoding.
```

<a id="sym-2015424"></a>

## webrtc::VCMJitterBuffer::MissingTooOldPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 182 · prototype

```
bool webrtc::VCMJitterBuffer::MissingTooOldPacket(uint16_t latest_sequence_number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015425"></a>

## webrtc::VCMJitterBuffer::HandleTooOldPackets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 187 · prototype

```
bool webrtc::VCMJitterBuffer::HandleTooOldPackets(uint16_t latest_sequence_number)
```

Комментарий исходника

```
Returns true if the too old packets was successfully removed from the NACK
list. If false, a key frame is needed to get into a state where we can
continue decoding.
```

<a id="sym-2015426"></a>

## webrtc::VCMJitterBuffer::DropPacketsFromNackList

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 190 · prototype

```
void webrtc::VCMJitterBuffer::DropPacketsFromNackList(uint16_t last_decoded_sequence_number)
```

Комментарий исходника

```
Drops all packets in the NACK list up until `last_decoded_sequence_number`.
```

<a id="sym-2015427"></a>

## webrtc::VCMJitterBuffer::GetEmptyFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 194 · prototype

```
VCMFrameBuffer * webrtc::VCMJitterBuffer::GetEmptyFrame()
```

Комментарий исходника

```
Gets an empty frame, creating a new frame if necessary (i.e. increases
jitter buffer size).
```

<a id="sym-2015428"></a>

## webrtc::VCMJitterBuffer::TryToIncreaseJitterBufferSize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 198 · prototype

```
bool webrtc::VCMJitterBuffer::TryToIncreaseJitterBufferSize()
```

Комментарий исходника

```
Attempts to increase the size of the jitter buffer. Returns true on
success, false otherwise.
```

<a id="sym-2015429"></a>

## webrtc::VCMJitterBuffer::RecycleFramesUntilKeyFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 202 · prototype

```
bool webrtc::VCMJitterBuffer::RecycleFramesUntilKeyFrame()
```

Комментарий исходника

```
Recycles oldest frames until a key frame is found. Used if jitter buffer is
completely full. Returns true if a key frame was found.
```

<a id="sym-2015430"></a>

## webrtc::VCMJitterBuffer::UpdateAveragePacketsPerFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 205 · prototype

```
void webrtc::VCMJitterBuffer::UpdateAveragePacketsPerFrame(int current_number_packets_)
```

Комментарий исходника

```
Update rolling average of packets per frame.
```

<a id="sym-2015431"></a>

## webrtc::VCMJitterBuffer::CleanUpOldOrEmptyFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 209 · prototype

```
void webrtc::VCMJitterBuffer::CleanUpOldOrEmptyFrames()
```

Комментарий исходника

```
Cleans the frame list in the JB from old/empty frames.
Should only be called prior to actual use.
```

<a id="sym-2015432"></a>

## webrtc::VCMJitterBuffer::IsPacketRetransmitted

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 212 · prototype

```
bool webrtc::VCMJitterBuffer::IsPacketRetransmitted(const VCMPacket & packet) const
```

Комментарий исходника

```
Returns true if `packet` is likely to have been retransmitted.
```

<a id="sym-2015433"></a>

## webrtc::VCMJitterBuffer::UpdateJitterEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 216 · prototype

```
void webrtc::VCMJitterBuffer::UpdateJitterEstimate(const VCMJitterSample & sample,bool incomplete_frame)
```

Комментарий исходника

```
The following three functions update the jitter estimate with the
payload size, receive time and RTP timestamp of a frame.
```

<a id="sym-2015434"></a>

## webrtc::VCMJitterBuffer::UpdateJitterEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 218 · prototype

```
void webrtc::VCMJitterBuffer::UpdateJitterEstimate(const VCMFrameBuffer & frame,bool incomplete_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015435"></a>

## webrtc::VCMJitterBuffer::UpdateJitterEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 219 · prototype

```
void webrtc::VCMJitterBuffer::UpdateJitterEstimate(int64_t latest_packet_time_ms,uint32_t timestamp,unsigned int frame_size,bool incomplete_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015436"></a>

## webrtc::VCMJitterBuffer::NonContinuousOrIncompleteDuration

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 224 · prototype

```
int webrtc::VCMJitterBuffer::NonContinuousOrIncompleteDuration()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015437"></a>

## webrtc::VCMJitterBuffer::EstimatedLowSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 226 · prototype

```
uint16_t webrtc::VCMJitterBuffer::EstimatedLowSequenceNumber(const VCMFrameBuffer & frame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015438"></a>

## webrtc::VCMJitterBuffer::RecycleFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 229 · prototype

```
void webrtc::VCMJitterBuffer::RecycleFrameBuffer(VCMFrameBuffer * frame)
```

Комментарий исходника

```
Reset frame buffer and return it to free_frames_.
```

<a id="sym-2015439"></a>

## webrtc::VCMJitterBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 240 · prototype

```
UnorderedFrameList free_frames_ webrtc::VCMJitterBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015440"></a>

## webrtc::VCMJitterBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 241 · prototype

```
FrameList decodable_frames_ webrtc::VCMJitterBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015441"></a>

## webrtc::VCMJitterBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 242 · prototype

```
FrameList incomplete_frames_ webrtc::VCMJitterBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015442"></a>

## webrtc::VCMJitterBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 243 · prototype

```
VCMDecodingState last_decoded_state_ webrtc::VCMJitterBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015443"></a>

## webrtc::VCMJitterBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 249 · prototype

```
int num_packets_ webrtc::VCMJitterBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Number of packets received.
```

<a id="sym-2015444"></a>

## webrtc::VCMJitterBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/jitter_buffer.h, строка 251 · prototype

```
int num_duplicated_packets_ webrtc::VCMJitterBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Number of duplicated packets received.
```

<a id="sym-2015445"></a>

## webrtc::LossNotificationController::LossNotificationController

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 34 · prototype

```
webrtc::LossNotificationController::LossNotificationController(KeyFrameRequestSender * key_frame_request_sender,LossNotificationSender * loss_notification_sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015446"></a>

## webrtc::LossNotificationController::~LossNotificationController

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 36 · prototype

```
webrtc::LossNotificationController::~LossNotificationController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015447"></a>

## webrtc::LossNotificationController::OnReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 40 · prototype

```
void webrtc::LossNotificationController::OnReceivedPacket(uint16_t rtp_seq_num,const FrameDetails * frame)
```

Комментарий исходника

```
An RTP packet was received from the network.
`frame` is non-null iff the packet is the first packet in the frame.
```

<a id="sym-2015448"></a>

## webrtc::LossNotificationController::OnAssembledFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 44 · prototype

```
void webrtc::LossNotificationController::OnAssembledFrame(uint16_t first_seq_num,int64_t frame_id,bool discardable,rtc::ArrayView<const int64_t> frame_dependencies)
```

Комментарий исходника

```
A frame was assembled from packets previously received.
(Should be called even if the frame was composed of a single packet.)
```

<a id="sym-2015449"></a>

## webrtc::LossNotificationController::DiscardOldInformation

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 50 · prototype

```
void webrtc::LossNotificationController::DiscardOldInformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015450"></a>

## webrtc::LossNotificationController::AllDependenciesDecodable

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 52 · prototype

```
bool webrtc::LossNotificationController::AllDependenciesDecodable(rtc::ArrayView<const int64_t> frame_dependencies) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015451"></a>

## webrtc::LossNotificationController::HandleLoss

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 69 · prototype

```
void webrtc::LossNotificationController::HandleLoss(uint16_t last_received_seq_num,bool decodability_flag)
```

Комментарий исходника

```
When the loss of a packet or the non-decodability of a frame is detected,
produces a key frame request or a loss notification.
1. `last_received_seq_num` is the last received sequence number.
2. `decodability_flag` refers to the frame associated with the last packet.
It is set to `true` if and only if all of that frame's dependencies are
known to be decodable, and the frame itself is not yet known to be
unassemblable (i.e. no earlier parts of it were lost).
Clarifications:
a. In a multi-packet frame, the first packet reveals the frame's
dependencies, but it is not yet known whether all parts of the
current frame will be received.
b. In a multi-packet frame, if the first packet is missed, the
dependencies are unknown, but it is known that the frame itself
is unassemblable.
```

<a id="sym-2015452"></a>

## webrtc::LossNotificationController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 72 · prototype

```
KeyFrameRequestSender * const key_frame_request_sender_ webrtc::LossNotificationController::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015453"></a>

## webrtc::LossNotificationController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 75 · prototype

```
LossNotificationSender * const loss_notification_sender_ webrtc::LossNotificationController::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015454"></a>

## webrtc::LossNotificationController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 79 · prototype

```
absl::optional<int64_t> last_received_frame_id_ webrtc::LossNotificationController::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015455"></a>

## webrtc::LossNotificationController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 83 · prototype

```
absl::optional<uint16_t> last_received_seq_num_ webrtc::LossNotificationController::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015456"></a>

## webrtc::LossNotificationController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 87 · prototype

```
bool current_frame_potentially_decodable_ webrtc::LossNotificationController::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Tracked in order to correctly report the potential-decodability of
multi-packet frames.
```

<a id="sym-2015457"></a>

## webrtc::LossNotificationController::FrameInfo::FrameInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 95 · function

```
webrtc::LossNotificationController::FrameInfo::FrameInfo(uint16_t first_seq_num)
```

AST · строки 95–95

```
95 Инициализирует — : first_seq_num(first_seq_num)
95 Пустое тело функции.
```

<a id="sym-2015458"></a>

## webrtc::LossNotificationController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 99 · prototype

```
absl::optional<FrameInfo> last_decodable_non_discardable_ webrtc::LossNotificationController::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015459"></a>

## webrtc::LossNotificationController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/loss_notification_controller.h, строка 104 · prototype

```
std::set<int64_t> decodable_frame_ids_ webrtc::LossNotificationController::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Track which frames are decodable. Later frames are also decodable if
all of their dependencies can be found in this container.
(Naturally, later frames must also be assemblable to be decodable.)
```

<a id="sym-2015460"></a>

## webrtc::media_optimization::VCMProtectionParameters::VCMProtectionParameters

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 51 · prototype

```
webrtc::media_optimization::VCMProtectionParameters::VCMProtectionParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015461"></a>

## webrtc::media_optimization::VCMLossProbabilitySample::VCMLossProbabilitySample

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 75 · function

```
webrtc::media_optimization::VCMLossProbabilitySample::VCMLossProbabilitySample()
```

AST · строки 75–75

```
75 Инициализирует — : lossPr255(0), timeMs(-1)
75 Пустое тело функции.
```

<a id="sym-2015462"></a>

## webrtc::media_optimization::VCMProtectionMethod::VCMProtectionMethod

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 83 · prototype

```
webrtc::media_optimization::VCMProtectionMethod::VCMProtectionMethod()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015463"></a>

## webrtc::media_optimization::VCMProtectionMethod::~VCMProtectionMethod

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 84 · prototype

```
webrtc::media_optimization::VCMProtectionMethod::~VCMProtectionMethod()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015464"></a>

## webrtc::media_optimization::VCMProtectionMethod::UpdateParameters

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 93 · prototype

```
bool webrtc::media_optimization::VCMProtectionMethod::UpdateParameters(const VCMProtectionParameters * parameters)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015465"></a>

## webrtc::media_optimization::VCMProtectionMethod::Type

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 98 · prototype

```
VCMProtectionMethodEnum webrtc::media_optimization::VCMProtectionMethod::Type() const
```

Комментарий исходника

```
Returns the protection type

Return value                 : The protection type
```

<a id="sym-2015466"></a>

## webrtc::media_optimization::VCMProtectionMethod::RequiredPacketLossER

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 104 · prototype

```
uint8_t webrtc::media_optimization::VCMProtectionMethod::RequiredPacketLossER()
```

Комментарий исходника

```
Returns the effective packet loss for ER, required by this protection
method

Return value                 : Required effective packet loss
```

<a id="sym-2015467"></a>

## webrtc::media_optimization::VCMProtectionMethod::RequiredProtectionFactorK

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 110 · prototype

```
uint8_t webrtc::media_optimization::VCMProtectionMethod::RequiredProtectionFactorK()
```

Комментарий исходника

```
Extracts the FEC protection factor for Key frame, required by this
protection method

Return value                 : Required protectionFactor for Key frame
```

<a id="sym-2015468"></a>

## webrtc::media_optimization::VCMProtectionMethod::RequiredProtectionFactorD

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 116 · prototype

```
uint8_t webrtc::media_optimization::VCMProtectionMethod::RequiredProtectionFactorD()
```

Комментарий исходника

```
Extracts the FEC protection factor for Delta frame, required by this
protection method

Return value                 : Required protectionFactor for delta frame
```

<a id="sym-2015469"></a>

## webrtc::media_optimization::VCMProtectionMethod::RequiredUepProtectionK

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 121 · prototype

```
bool webrtc::media_optimization::VCMProtectionMethod::RequiredUepProtectionK()
```

Комментарий исходника

```
Extracts whether the FEC Unequal protection (UEP) is used for Key frame.

Return value                 : Required Unequal protection on/off state.
```

<a id="sym-2015470"></a>

## webrtc::media_optimization::VCMProtectionMethod::RequiredUepProtectionD

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 127 · prototype

```
bool webrtc::media_optimization::VCMProtectionMethod::RequiredUepProtectionD()
```

Комментарий исходника

```
Extracts whether the the FEC Unequal protection (UEP) is used for Delta
frame.

Return value                 : Required Unequal protection on/off state.
```

<a id="sym-2015471"></a>

## webrtc::media_optimization::VCMProtectionMethod::MaxFramesFec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 129 · prototype

```
int webrtc::media_optimization::VCMProtectionMethod::MaxFramesFec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015472"></a>

## webrtc::media_optimization::VCMNackMethod::VCMNackMethod

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 147 · prototype

```
webrtc::media_optimization::VCMNackMethod::VCMNackMethod()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015473"></a>

## webrtc::media_optimization::VCMNackMethod::UpdateParameters

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 149 · prototype

```
bool webrtc::media_optimization::VCMNackMethod::UpdateParameters(const VCMProtectionParameters * parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015474"></a>

## webrtc::media_optimization::VCMNackMethod::EffectivePacketLoss

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 151 · prototype

```
bool webrtc::media_optimization::VCMNackMethod::EffectivePacketLoss(const VCMProtectionParameters * parameter)
```

Комментарий исходника

```
Get the effective packet loss
```

<a id="sym-2015475"></a>

## webrtc::media_optimization::VCMFecMethod::VCMFecMethod

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 156 · prototype

```
webrtc::media_optimization::VCMFecMethod::VCMFecMethod()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015476"></a>

## webrtc::media_optimization::VCMFecMethod::UpdateParameters

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 158 · prototype

```
bool webrtc::media_optimization::VCMFecMethod::UpdateParameters(const VCMProtectionParameters * parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015477"></a>

## webrtc::media_optimization::VCMFecMethod::EffectivePacketLoss

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 160 · prototype

```
bool webrtc::media_optimization::VCMFecMethod::EffectivePacketLoss(const VCMProtectionParameters * parameters)
```

Комментарий исходника

```
Get the effective packet loss for ER
```

<a id="sym-2015478"></a>

## webrtc::media_optimization::VCMFecMethod::ProtectionFactor

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 162 · prototype

```
bool webrtc::media_optimization::VCMFecMethod::ProtectionFactor(const VCMProtectionParameters * parameters)
```

Комментарий исходника

```
Get the FEC protection factors
```

<a id="sym-2015479"></a>

## webrtc::media_optimization::VCMFecMethod::BoostCodeRateKey

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 164 · prototype

```
uint8_t webrtc::media_optimization::VCMFecMethod::BoostCodeRateKey(uint8_t packetFrameDelta,uint8_t packetFrameKey) const
```

Комментарий исходника

```
Get the boost for key frame protection
```

<a id="sym-2015480"></a>

## webrtc::media_optimization::VCMFecMethod::ConvertFECRate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 167 · prototype

```
uint8_t webrtc::media_optimization::VCMFecMethod::ConvertFECRate(uint8_t codeRate) const
```

Комментарий исходника

```
Convert the rates: defined relative to total# packets or source# packets
```

<a id="sym-2015481"></a>

## webrtc::media_optimization::VCMFecMethod::AvgRecoveryFEC

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 169 · prototype

```
float webrtc::media_optimization::VCMFecMethod::AvgRecoveryFEC(const VCMProtectionParameters * parameters) const
```

Комментарий исходника

```
Get the average effective recovery from FEC: for random loss model
```

<a id="sym-2015482"></a>

## webrtc::media_optimization::VCMFecMethod::UpdateProtectionFactorD

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 171 · prototype

```
void webrtc::media_optimization::VCMFecMethod::UpdateProtectionFactorD(uint8_t protectionFactorD)
```

Комментарий исходника

```
Update FEC with protectionFactorD
```

<a id="sym-2015483"></a>

## webrtc::media_optimization::VCMFecMethod::UpdateProtectionFactorK

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 173 · prototype

```
void webrtc::media_optimization::VCMFecMethod::UpdateProtectionFactorK(uint8_t protectionFactorK)
```

Комментарий исходника

```
Update FEC with protectionFactorK
```

<a id="sym-2015484"></a>

## webrtc::media_optimization::VCMFecMethod::BitsPerFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 175 · prototype

```
int webrtc::media_optimization::VCMFecMethod::BitsPerFrame(const VCMProtectionParameters * parameters)
```

Комментарий исходника

```
Compute the bits per frame. Account for temporal layers when applicable.
```

<a id="sym-2015485"></a>

## webrtc::media_optimization::VCMNackFecMethod::VCMNackFecMethod

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 193 · prototype

```
webrtc::media_optimization::VCMNackFecMethod::VCMNackFecMethod(int64_t lowRttNackThresholdMs,int64_t highRttNackThresholdMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015486"></a>

## webrtc::media_optimization::VCMNackFecMethod::UpdateParameters

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 196 · prototype

```
bool webrtc::media_optimization::VCMNackFecMethod::UpdateParameters(const VCMProtectionParameters * parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015487"></a>

## webrtc::media_optimization::VCMNackFecMethod::EffectivePacketLoss

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 198 · prototype

```
bool webrtc::media_optimization::VCMNackFecMethod::EffectivePacketLoss(const VCMProtectionParameters * parameters)
```

Комментарий исходника

```
Get the effective packet loss for ER
```

<a id="sym-2015488"></a>

## webrtc::media_optimization::VCMNackFecMethod::ProtectionFactor

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 200 · prototype

```
bool webrtc::media_optimization::VCMNackFecMethod::ProtectionFactor(const VCMProtectionParameters * parameters)
```

Комментарий исходника

```
Get the protection factors
```

<a id="sym-2015489"></a>

## webrtc::media_optimization::VCMNackFecMethod::MaxFramesFec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 202 · prototype

```
int webrtc::media_optimization::VCMNackFecMethod::MaxFramesFec() const
```

Комментарий исходника

```
Get the max number of frames the FEC is allowed to be based on.
```

<a id="sym-2015490"></a>

## webrtc::media_optimization::VCMNackFecMethod::BitRateTooLowForFec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 204 · prototype

```
bool webrtc::media_optimization::VCMNackFecMethod::BitRateTooLowForFec(const VCMProtectionParameters * parameters)
```

Комментарий исходника

```
Turn off the FEC based on low bitrate and other factors.
```

<a id="sym-2015491"></a>

## webrtc::media_optimization::VCMNackFecMethod::ComputeMaxFramesFec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 207 · prototype

```
int webrtc::media_optimization::VCMNackFecMethod::ComputeMaxFramesFec(const VCMProtectionParameters * parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015492"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::VCMLossProtectionLogic

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 216 · prototype

```
webrtc::media_optimization::VCMLossProtectionLogic::VCMLossProtectionLogic(int64_t nowMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015493"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::~VCMLossProtectionLogic

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 217 · prototype

```
webrtc::media_optimization::VCMLossProtectionLogic::~VCMLossProtectionLogic()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015494"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::SetMethod

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 224 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::SetMethod(VCMProtectionMethodEnum newMethodType)
```

Комментарий исходника

```
Set the protection method to be used

Input:
- newMethodType    : New requested protection method type. If one
is already set, it will be deleted and replaced
```

<a id="sym-2015495"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdateRtt

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 230 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdateRtt(int64_t rtt)
```

Комментарий исходника

```
Update the round-trip time

Input:
- rtt           : Round-trip time in seconds.
```

<a id="sym-2015496"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdateFilteredLossPr

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 237 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdateFilteredLossPr(uint8_t packetLossEnc)
```

Комментарий исходника

```
Update the filtered packet loss.

Input:
- packetLossEnc :  The reported packet loss filtered
(max window or average)
```

<a id="sym-2015497"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdateBitRate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 243 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdateBitRate(float bitRate)
```

Комментарий исходника

```
Update the current target bit rate.

Input:
- bitRate          : The current target bit rate in kbits/s
```

<a id="sym-2015498"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdatePacketsPerFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 249 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdatePacketsPerFrame(float nPackets,int64_t nowMs)
```

Комментарий исходника

```
Update the number of packets per frame estimate, for delta frames

Input:
- nPackets         : Number of packets in the latest sent frame.
```

<a id="sym-2015499"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdatePacketsPerFrameKey

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 255 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdatePacketsPerFrameKey(float nPackets,int64_t nowMs)
```

Комментарий исходника

```
Update the number of packets per frame estimate, for key frames

Input:
- nPackets         : umber of packets in the latest sent frame.
```

<a id="sym-2015500"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdateKeyFrameSize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 261 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdateKeyFrameSize(float keyFrameSize)
```

Комментарий исходника

```
Update the keyFrameSize estimate

Input:
- keyFrameSize     : The size of the latest sent key frame.
```

<a id="sym-2015501"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdateFrameRate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 267 · function

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdateFrameRate(float frameRate)
```

Выполняет присваивание _frameRate из frameRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–267

```
267 Записывает в _frameRate значение frameRate
```

<a id="sym-2015502"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdateFrameSize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 274 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdateFrameSize(size_t width,size_t height)
```

Комментарий исходника

```
Update the frame size

Input:
- width        : The codec frame width.
- height       : The codec frame height.
```

<a id="sym-2015503"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdateNumLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 280 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdateNumLayers(int numLayers)
```

Комментарий исходника

```
Update the number of active layers

Input:
- numLayers    : Number of layers used.
```

<a id="sym-2015504"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdateFECRates

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 289 · function

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdateFECRates(uint8_t fecRateKey,uint8_t fecRateDelta)
```

AST · строки 289–292

```
290 Записывает в _fecRateKey значение fecRateKey
291 Записывает в _fecRateDelta значение fecRateDelta
```

<a id="sym-2015505"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdateMethod

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 297 · prototype

```
bool webrtc::media_optimization::VCMLossProtectionLogic::UpdateMethod()
```

Комментарий исходника

```
Update the protection methods with the current VCMProtectionParameters
and set the requested protection settings.
Return value     : Returns true on update
```

<a id="sym-2015506"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::SelectedMethod

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 302 · prototype

```
VCMProtectionMethod * webrtc::media_optimization::VCMLossProtectionLogic::SelectedMethod() const
```

Комментарий исходника

```
Returns the method currently selected.

Return value                 : The protection method currently selected.
```

<a id="sym-2015507"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::SelectedType

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 305 · prototype

```
VCMProtectionMethodEnum webrtc::media_optimization::VCMLossProtectionLogic::SelectedType() const
```

Комментарий исходника

```
Return the protection type of the currently selected method
```

<a id="sym-2015508"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::FilteredLoss

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 313 · prototype

```
uint8_t webrtc::media_optimization::VCMLossProtectionLogic::FilteredLoss(int64_t nowMs,FilterPacketLossMode filter_mode,uint8_t lossPr255)
```

Комментарий исходника

```
Return value                 : The filtered loss probability
```

<a id="sym-2015509"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 317 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::Reset(int64_t nowMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015510"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::Release

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 319 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015511"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::UpdateMaxLossHistory

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 323 · prototype

```
void webrtc::media_optimization::VCMLossProtectionLogic::UpdateMaxLossHistory(uint8_t lossPr255,int64_t now)
```

Комментарий исходника

```
Sets the available loss protection methods.
```

<a id="sym-2015512"></a>

## webrtc::media_optimization::VCMLossProtectionLogic::MaxFilteredLossPr

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/media_opt_util.h, строка 324 · prototype

```
uint8_t webrtc::media_optimization::VCMLossProtectionLogic::MaxFilteredLossPr(int64_t nowMs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015513"></a>

## webrtc::NackRequesterBase::~NackRequesterBase

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 37 · prototype

```
webrtc::NackRequesterBase::~NackRequesterBase()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015514"></a>

## webrtc::NackRequesterBase::ProcessNacks

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 38 · prototype

```
void webrtc::NackRequesterBase::ProcessNacks()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015515"></a>

## webrtc::NackPeriodicProcessor::NackPeriodicProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 44 · prototype

```
webrtc::NackPeriodicProcessor::NackPeriodicProcessor(TimeDelta update_interval=kUpdateInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015516"></a>

## webrtc::NackPeriodicProcessor::~NackPeriodicProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 45 · prototype

```
webrtc::NackPeriodicProcessor::~NackPeriodicProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015517"></a>

## webrtc::NackPeriodicProcessor::RegisterNackModule

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 46 · prototype

```
void webrtc::NackPeriodicProcessor::RegisterNackModule(NackRequesterBase * module)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015518"></a>

## webrtc::NackPeriodicProcessor::UnregisterNackModule

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 47 · prototype

```
void webrtc::NackPeriodicProcessor::UnregisterNackModule(NackRequesterBase * module)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015519"></a>

## webrtc::NackPeriodicProcessor::ProcessNackModules

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 50 · prototype

```
void webrtc::NackPeriodicProcessor::ProcessNackModules()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015520"></a>

## webrtc::NackPeriodicProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 53 · prototype

```
RepeatingTaskHandle repeating_task_ webrtc::NackPeriodicProcessor::RTC_GUARDED_BY(sequence_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015521"></a>

## webrtc::NackPeriodicProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 54 · prototype

```
std::vector<NackRequesterBase * > modules_ webrtc::NackPeriodicProcessor::RTC_GUARDED_BY(sequence_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015522"></a>

## webrtc::ScopedNackPeriodicProcessorRegistration::ScopedNackPeriodicProcessorRegistration

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 60 · prototype

```
webrtc::ScopedNackPeriodicProcessorRegistration::ScopedNackPeriodicProcessorRegistration(NackRequesterBase * module,NackPeriodicProcessor * processor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015523"></a>

## webrtc::ScopedNackPeriodicProcessorRegistration::~ScopedNackPeriodicProcessorRegistration

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 62 · prototype

```
webrtc::ScopedNackPeriodicProcessorRegistration::~ScopedNackPeriodicProcessorRegistration()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015524"></a>

## webrtc::NackRequester::NackRequester

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 71 · prototype

```
webrtc::NackRequester::NackRequester(TaskQueueBase * current_queue,NackPeriodicProcessor * periodic_processor,Clock * clock,NackSender * nack_sender,KeyFrameRequestSender * keyframe_request_sender,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015525"></a>

## webrtc::NackRequester::~NackRequester

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 77 · prototype

```
webrtc::NackRequester::~NackRequester()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015526"></a>

## webrtc::NackRequester::ProcessNacks

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 79 · prototype

```
void webrtc::NackRequester::ProcessNacks()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015527"></a>

## webrtc::NackRequester::OnReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 81 · prototype

```
int webrtc::NackRequester::OnReceivedPacket(uint16_t seq_num,bool is_keyframe)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015528"></a>

## webrtc::NackRequester::OnReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 82 · prototype

```
int webrtc::NackRequester::OnReceivedPacket(uint16_t seq_num,bool is_keyframe,bool is_recovered)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015529"></a>

## webrtc::NackRequester::ClearUpTo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 84 · prototype

```
void webrtc::NackRequester::ClearUpTo(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015530"></a>

## webrtc::NackRequester::UpdateRtt

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 85 · prototype

```
void webrtc::NackRequester::UpdateRtt(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015531"></a>

## webrtc::NackRequester::NackInfo::NackInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 96 · prototype

```
webrtc::NackRequester::NackInfo::NackInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015532"></a>

## webrtc::NackRequester::NackInfo::NackInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 97 · prototype

```
webrtc::NackRequester::NackInfo::NackInfo(uint16_t seq_num,uint16_t send_at_seq_num,Timestamp created_at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015533"></a>

## webrtc::NackRequester::AddPacketsToNack

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 108 · prototype

```
void webrtc::NackRequester::AddPacketsToNack(uint16_t seq_num_start,uint16_t seq_num_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015534"></a>

## webrtc::NackRequester::RemovePacketsUntilKeyFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 113 · prototype

```
bool webrtc::NackRequester::RemovePacketsUntilKeyFrame()
```

Комментарий исходника

```
Removes packets from the nack list until the next keyframe. Returns true
if packets were removed.
```

<a id="sym-2015535"></a>

## webrtc::NackRequester::GetNackBatch

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 115 · prototype

```
std::vector<uint16_t> webrtc::NackRequester::GetNackBatch(NackFilterOptions options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015536"></a>

## webrtc::NackRequester::UpdateReorderingStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 119 · prototype

```
void webrtc::NackRequester::UpdateReorderingStatistics(uint16_t seq_num)
```

Комментарий исходника

```
Update the reordering distribution.
```

<a id="sym-2015537"></a>

## webrtc::NackRequester::WaitNumberOfPackets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 124 · prototype

```
int webrtc::NackRequester::WaitNumberOfPackets(float probability) const
```

Комментарий исходника

```
Returns how many packets we have to wait in order to receive the packet
with probability `probabilty` or higher.
```

<a id="sym-2015538"></a>

## webrtc::NackRequester::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 136 · prototype

```
std::map<uint16_t,NackInfo,DescendingSeqNumComp<uint16_t>> nack_list_ webrtc::NackRequester::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015539"></a>

## webrtc::NackRequester::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 138 · prototype

```
std::set<uint16_t,DescendingSeqNumComp<uint16_t>> keyframe_list_ webrtc::NackRequester::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015540"></a>

## webrtc::NackRequester::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 140 · prototype

```
std::set<uint16_t,DescendingSeqNumComp<uint16_t>> recovered_list_ webrtc::NackRequester::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015541"></a>

## webrtc::NackRequester::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 141 · prototype

```
video_coding::Histogram reordering_histogram_ webrtc::NackRequester::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015542"></a>

## webrtc::NackRequester::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 142 · prototype

```
bool initialized_ webrtc::NackRequester::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015543"></a>

## webrtc::NackRequester::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 143 · prototype

```
TimeDelta rtt_ webrtc::NackRequester::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015544"></a>

## webrtc::NackRequester::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/nack_requester.h, строка 144 · prototype

```
uint16_t newest_seq_num_ webrtc::NackRequester::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015545"></a>

## webrtc::VCMPacket::VCMPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet.h, строка 38 · prototype

```
webrtc::VCMPacket::VCMPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015546"></a>

## webrtc::VCMPacket::VCMPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet.h, строка 40 · prototype

```
webrtc::VCMPacket::VCMPacket(const uint8_t * ptr,size_t size,const RTPHeader & rtp_header,const RTPVideoHeader & video_header,int64_t ntp_time_ms,Timestamp receive_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015547"></a>

## webrtc::VCMPacket::~VCMPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet.h, строка 47 · prototype

```
webrtc::VCMPacket::~VCMPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015548"></a>

## webrtc::VCMPacket::codec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet.h, строка 49 · function

```
VideoCodecType webrtc::VCMPacket::codec() const
```

AST · строки 49–49

```
49 Возвращает video_header.codec
```

<a id="sym-2015549"></a>

## webrtc::VCMPacket::width

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet.h, строка 50 · function

```
int webrtc::VCMPacket::width() const
```

AST · строки 50–50

```
50 Возвращает video_header.width
```

<a id="sym-2015550"></a>

## webrtc::VCMPacket::height

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet.h, строка 51 · function

```
int webrtc::VCMPacket::height() const
```

AST · строки 51–51

```
51 Возвращает video_header.height
```

<a id="sym-2015551"></a>

## webrtc::VCMPacket::is_first_packet_in_frame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet.h, строка 53 · function

```
bool webrtc::VCMPacket::is_first_packet_in_frame() const
```

AST · строки 53–55

```
54 Возвращает video_header.is_first_packet_in_frame
```

<a id="sym-2015552"></a>

## webrtc::VCMPacket::is_last_packet_in_frame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet.h, строка 56 · function

```
bool webrtc::VCMPacket::is_last_packet_in_frame() const
```

AST · строки 56–58

```
57 Возвращает video_header.is_last_packet_in_frame
```

<a id="sym-2015553"></a>

## webrtc::video_coding::PacketBuffer::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 35 · prototype

```
webrtc::video_coding::PacketBuffer::Packet::Packet()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015554"></a>

## webrtc::video_coding::PacketBuffer::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 36 · prototype

```
webrtc::video_coding::PacketBuffer::Packet::Packet(const RtpPacketReceived & rtp_packet,const RTPVideoHeader & video_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015555"></a>

## webrtc::video_coding::PacketBuffer::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 38 · prototype

```
webrtc::video_coding::PacketBuffer::Packet::Packet(const Packet &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015556"></a>

## webrtc::video_coding::PacketBuffer::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 39 · prototype

```
webrtc::video_coding::PacketBuffer::Packet::Packet(Packet &&)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015557"></a>

## webrtc::video_coding::PacketBuffer::Packet::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 40 · prototype

```
Packet & webrtc::video_coding::PacketBuffer::Packet::operator =(const Packet &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015558"></a>

## webrtc::video_coding::PacketBuffer::Packet::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 41 · prototype

```
Packet & webrtc::video_coding::PacketBuffer::Packet::operator =(Packet &&)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015559"></a>

## webrtc::video_coding::PacketBuffer::Packet::~Packet

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 42 · prototype

```
webrtc::video_coding::PacketBuffer::Packet::~Packet()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015560"></a>

## webrtc::video_coding::PacketBuffer::Packet::codec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 44 · function

```
VideoCodecType webrtc::video_coding::PacketBuffer::Packet::codec() const
```

AST · строки 44–44

```
44 Возвращает video_header.codec
```

<a id="sym-2015561"></a>

## webrtc::video_coding::PacketBuffer::Packet::width

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 45 · function

```
int webrtc::video_coding::PacketBuffer::Packet::width() const
```

AST · строки 45–45

```
45 Возвращает video_header.width
```

<a id="sym-2015562"></a>

## webrtc::video_coding::PacketBuffer::Packet::height

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 46 · function

```
int webrtc::video_coding::PacketBuffer::Packet::height() const
```

AST · строки 46–46

```
46 Возвращает video_header.height
```

<a id="sym-2015563"></a>

## webrtc::video_coding::PacketBuffer::Packet::is_first_packet_in_frame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 48 · function

```
bool webrtc::video_coding::PacketBuffer::Packet::is_first_packet_in_frame() const
```

AST · строки 48–50

```
49 Возвращает video_header.is_first_packet_in_frame
```

<a id="sym-2015564"></a>

## webrtc::video_coding::PacketBuffer::Packet::is_last_packet_in_frame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 51 · function

```
bool webrtc::video_coding::PacketBuffer::Packet::is_last_packet_in_frame() const
```

AST · строки 51–53

```
52 Возвращает video_header.is_last_packet_in_frame
```

<a id="sym-2015565"></a>

## webrtc::video_coding::PacketBuffer::PacketBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 75 · prototype

```
webrtc::video_coding::PacketBuffer::PacketBuffer(size_t start_buffer_size,size_t max_buffer_size)
```

Комментарий исходника

```
Both `start_buffer_size` and `max_buffer_size` must be a power of 2.
```

<a id="sym-2015566"></a>

## webrtc::video_coding::PacketBuffer::~PacketBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 76 · prototype

```
webrtc::video_coding::PacketBuffer::~PacketBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015567"></a>

## webrtc::video_coding::PacketBuffer::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 79 · prototype

```
ABSL_MUST_USE_RESULT InsertResult webrtc::video_coding::PacketBuffer::InsertPacket(std::unique_ptr<Packet> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015568"></a>

## webrtc::video_coding::PacketBuffer::InsertPadding

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 80 · prototype

```
ABSL_MUST_USE_RESULT InsertResult webrtc::video_coding::PacketBuffer::InsertPadding(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015569"></a>

## webrtc::video_coding::PacketBuffer::ClearTo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 81 · prototype

```
void webrtc::video_coding::PacketBuffer::ClearTo(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015570"></a>

## webrtc::video_coding::PacketBuffer::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 82 · prototype

```
void webrtc::video_coding::PacketBuffer::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015571"></a>

## webrtc::video_coding::PacketBuffer::ForceSpsPpsIdrIsH264Keyframe

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 84 · prototype

```
void webrtc::video_coding::PacketBuffer::ForceSpsPpsIdrIsH264Keyframe()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015572"></a>

## webrtc::video_coding::PacketBuffer::ResetSpsPpsIdrIsH264Keyframe

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 85 · prototype

```
void webrtc::video_coding::PacketBuffer::ResetSpsPpsIdrIsH264Keyframe()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015573"></a>

## webrtc::video_coding::PacketBuffer::ClearInternal

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 88 · prototype

```
void webrtc::video_coding::PacketBuffer::ClearInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015574"></a>

## webrtc::video_coding::PacketBuffer::ExpandBufferSize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 91 · prototype

```
bool webrtc::video_coding::PacketBuffer::ExpandBufferSize()
```

Комментарий исходника

```
Tries to expand the buffer.
```

<a id="sym-2015575"></a>

## webrtc::video_coding::PacketBuffer::PotentialNewFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 94 · prototype

```
bool webrtc::video_coding::PacketBuffer::PotentialNewFrame(uint16_t seq_num) const
```

Комментарий исходника

```
Test if all previous packets has arrived for the given sequence number.
```

<a id="sym-2015576"></a>

## webrtc::video_coding::PacketBuffer::FindFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 98 · prototype

```
std::vector<std::unique_ptr<Packet>> webrtc::video_coding::PacketBuffer::FindFrames(uint16_t seq_num)
```

Комментарий исходника

```
Test if all packets of a frame has arrived, and if so, returns packets to
create frames.
```

<a id="sym-2015577"></a>

## webrtc::video_coding::PacketBuffer::UpdateMissingPackets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/packet_buffer.h, строка 100 · prototype

```
void webrtc::video_coding::PacketBuffer::UpdateMissingPackets(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015578"></a>

## webrtc::VCMReceiver::VCMReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/receiver.h, строка 32 · prototype

```
webrtc::VCMReceiver::VCMReceiver(VCMTiming * timing,Clock * clock,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015579"></a>

## webrtc::VCMReceiver::VCMReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/receiver.h, строка 40 · prototype

```
webrtc::VCMReceiver::VCMReceiver(VCMTiming * timing,Clock * clock,std::unique_ptr<EventWrapper> receiver_event,std::unique_ptr<EventWrapper> jitter_buffer_event,const FieldTrialsView & field_trials)
```

Комментарий исходника

```
Using this constructor, you can specify a different event implemetation for
the jitter buffer. Useful for unit tests when you want to simulate incoming
packets, in which case the jitter buffer's wait event is different from
that of VCMReceiver itself.
```

<a id="sym-2015580"></a>

## webrtc::VCMReceiver::~VCMReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/receiver.h, строка 46 · prototype

```
webrtc::VCMReceiver::~VCMReceiver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015581"></a>

## webrtc::VCMReceiver::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/receiver.h, строка 48 · prototype

```
int32_t webrtc::VCMReceiver::InsertPacket(const VCMPacket & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015582"></a>

## webrtc::VCMReceiver::FrameForDecoding

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/receiver.h, строка 49 · prototype

```
VCMEncodedFrame * webrtc::VCMReceiver::FrameForDecoding(uint16_t max_wait_time_ms,bool prefer_late_decoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015583"></a>

## webrtc::VCMReceiver::ReleaseFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/receiver.h, строка 51 · prototype

```
void webrtc::VCMReceiver::ReleaseFrame(VCMEncodedFrame * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015584"></a>

## webrtc::VCMReceiver::SetNackSettings

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/receiver.h, строка 54 · prototype

```
void webrtc::VCMReceiver::SetNackSettings(size_t max_nack_list_size,int max_packet_age_to_nack,int max_incomplete_time_ms)
```

Комментарий исходника

```
NACK.
```

<a id="sym-2015585"></a>

## webrtc::VCMReceiver::NackList

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/receiver.h, строка 57 · prototype

```
std::vector<uint16_t> webrtc::VCMReceiver::NackList(bool * request_key_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015586"></a>

## webrtc::RtpFrameIdOnlyRefFinder::RtpFrameIdOnlyRefFinder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_frame_id_only_ref_finder.h, строка 25 · prototype

```
webrtc::RtpFrameIdOnlyRefFinder::RtpFrameIdOnlyRefFinder()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015587"></a>

## webrtc::RtpFrameIdOnlyRefFinder::ManageFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_frame_id_only_ref_finder.h, строка 27 · prototype

```
RtpFrameReferenceFinder::ReturnVector webrtc::RtpFrameIdOnlyRefFinder::ManageFrame(std::unique_ptr<RtpFrameObject> frame,int frame_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015588"></a>

## webrtc::RtpFrameReferenceFinder::RtpFrameReferenceFinder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_frame_reference_finder.h, строка 27 · prototype

```
webrtc::RtpFrameReferenceFinder::RtpFrameReferenceFinder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015589"></a>

## webrtc::RtpFrameReferenceFinder::RtpFrameReferenceFinder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_frame_reference_finder.h, строка 28 · prototype

```
webrtc::RtpFrameReferenceFinder::RtpFrameReferenceFinder(int64_t picture_id_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015590"></a>

## webrtc::RtpFrameReferenceFinder::~RtpFrameReferenceFinder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_frame_reference_finder.h, строка 29 · prototype

```
webrtc::RtpFrameReferenceFinder::~RtpFrameReferenceFinder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015591"></a>

## webrtc::RtpFrameReferenceFinder::ManageFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_frame_reference_finder.h, строка 38 · prototype

```
ReturnVector webrtc::RtpFrameReferenceFinder::ManageFrame(std::unique_ptr<RtpFrameObject> frame)
```

Комментарий исходника

```
The RtpFrameReferenceFinder will hold onto the frame until:
- the required information to determine its references has been received,
in which case it (and possibly other) frames are returned, or
- There are too many stashed frames (determined by `kMaxStashedFrames`),
in which case it gets dropped, or
- It gets cleared by ClearTo, in which case its dropped.
- The frame is old, in which case it also gets dropped.
```

<a id="sym-2015592"></a>

## webrtc::RtpFrameReferenceFinder::PaddingReceived

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_frame_reference_finder.h, строка 42 · prototype

```
ReturnVector webrtc::RtpFrameReferenceFinder::PaddingReceived(uint16_t seq_num)
```

Комментарий исходника

```
Notifies that padding has been received, which the reference finder
might need to calculate the references of a frame.
```

<a id="sym-2015593"></a>

## webrtc::RtpFrameReferenceFinder::ClearTo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_frame_reference_finder.h, строка 45 · prototype

```
void webrtc::RtpFrameReferenceFinder::ClearTo(uint16_t seq_num)
```

Комментарий исходника

```
Clear all stashed frames that include packets older than `seq_num`.
```

<a id="sym-2015594"></a>

## webrtc::RtpFrameReferenceFinder::AddPictureIdOffset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_frame_reference_finder.h, строка 48 · prototype

```
void webrtc::RtpFrameReferenceFinder::AddPictureIdOffset(ReturnVector & frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015595"></a>

## webrtc::RtpGenericFrameRefFinder::RtpGenericFrameRefFinder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_generic_ref_finder.h, строка 23 · prototype

```
webrtc::RtpGenericFrameRefFinder::RtpGenericFrameRefFinder()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015596"></a>

## webrtc::RtpGenericFrameRefFinder::ManageFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_generic_ref_finder.h, строка 25 · prototype

```
RtpFrameReferenceFinder::ReturnVector webrtc::RtpGenericFrameRefFinder::ManageFrame(std::unique_ptr<RtpFrameObject> frame,const RTPVideoHeader::GenericDescriptorInfo & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015597"></a>

## webrtc::RtpSeqNumOnlyRefFinder::RtpSeqNumOnlyRefFinder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_seq_num_only_ref_finder.h, строка 29 · prototype

```
webrtc::RtpSeqNumOnlyRefFinder::RtpSeqNumOnlyRefFinder()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015598"></a>

## webrtc::RtpSeqNumOnlyRefFinder::ManageFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_seq_num_only_ref_finder.h, строка 31 · prototype

```
RtpFrameReferenceFinder::ReturnVector webrtc::RtpSeqNumOnlyRefFinder::ManageFrame(std::unique_ptr<RtpFrameObject> frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015599"></a>

## webrtc::RtpSeqNumOnlyRefFinder::PaddingReceived

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_seq_num_only_ref_finder.h, строка 33 · prototype

```
RtpFrameReferenceFinder::ReturnVector webrtc::RtpSeqNumOnlyRefFinder::PaddingReceived(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015600"></a>

## webrtc::RtpSeqNumOnlyRefFinder::ClearTo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_seq_num_only_ref_finder.h, строка 34 · prototype

```
void webrtc::RtpSeqNumOnlyRefFinder::ClearTo(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015601"></a>

## webrtc::RtpSeqNumOnlyRefFinder::ManageFrameInternal

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_seq_num_only_ref_finder.h, строка 42 · prototype

```
FrameDecision webrtc::RtpSeqNumOnlyRefFinder::ManageFrameInternal(RtpFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015602"></a>

## webrtc::RtpSeqNumOnlyRefFinder::RetryStashedFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_seq_num_only_ref_finder.h, строка 43 · prototype

```
void webrtc::RtpSeqNumOnlyRefFinder::RetryStashedFrames(RtpFrameReferenceFinder::ReturnVector & res)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015603"></a>

## webrtc::RtpSeqNumOnlyRefFinder::UpdateLastPictureIdWithPadding

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_seq_num_only_ref_finder.h, строка 44 · prototype

```
void webrtc::RtpSeqNumOnlyRefFinder::UpdateLastPictureIdWithPadding(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015604"></a>

## webrtc::RtpVp8RefFinder::RtpVp8RefFinder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp8_ref_finder.h, строка 28 · prototype

```
webrtc::RtpVp8RefFinder::RtpVp8RefFinder()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015605"></a>

## webrtc::RtpVp8RefFinder::ManageFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp8_ref_finder.h, строка 30 · prototype

```
RtpFrameReferenceFinder::ReturnVector webrtc::RtpVp8RefFinder::ManageFrame(std::unique_ptr<RtpFrameObject> frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015606"></a>

## webrtc::RtpVp8RefFinder::ClearTo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp8_ref_finder.h, строка 32 · prototype

```
void webrtc::RtpVp8RefFinder::ClearTo(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015607"></a>

## webrtc::RtpVp8RefFinder::ManageFrameInternal

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp8_ref_finder.h, строка 48 · prototype

```
FrameDecision webrtc::RtpVp8RefFinder::ManageFrameInternal(RtpFrameObject * frame,const RTPVideoHeaderVP8 & codec_header,int64_t unwrapped_tl0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015608"></a>

## webrtc::RtpVp8RefFinder::RetryStashedFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp8_ref_finder.h, строка 51 · prototype

```
void webrtc::RtpVp8RefFinder::RetryStashedFrames(RtpFrameReferenceFinder::ReturnVector & res)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015609"></a>

## webrtc::RtpVp8RefFinder::UpdateLayerInfoVp8

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp8_ref_finder.h, строка 52 · prototype

```
void webrtc::RtpVp8RefFinder::UpdateLayerInfoVp8(RtpFrameObject * frame,int64_t unwrapped_tl0,uint8_t temporal_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015610"></a>

## webrtc::RtpVp8RefFinder::UnwrapPictureIds

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp8_ref_finder.h, строка 55 · prototype

```
void webrtc::RtpVp8RefFinder::UnwrapPictureIds(RtpFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015611"></a>

## webrtc::RtpVp9RefFinder::RtpVp9RefFinder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 28 · prototype

```
webrtc::RtpVp9RefFinder::RtpVp9RefFinder()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015612"></a>

## webrtc::RtpVp9RefFinder::ManageFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 30 · prototype

```
RtpFrameReferenceFinder::ReturnVector webrtc::RtpVp9RefFinder::ManageFrame(std::unique_ptr<RtpFrameObject> frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015613"></a>

## webrtc::RtpVp9RefFinder::ClearTo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 32 · prototype

```
void webrtc::RtpVp9RefFinder::ClearTo(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015614"></a>

## webrtc::RtpVp9RefFinder::GofInfo::GofInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 45 · function

```
webrtc::RtpVp9RefFinder::GofInfo::GofInfo(GofInfoVP9 * gof,uint16_t last_picture_id)
```

AST · строки 45–46

```
46 Инициализирует — : gof(gof), last_picture_id(last_picture_id)
46 Пустое тело функции.
```

<a id="sym-2015615"></a>

## webrtc::RtpVp9RefFinder::ManageFrameFlexible

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 56 · prototype

```
FrameDecision webrtc::RtpVp9RefFinder::ManageFrameFlexible(RtpFrameObject * frame,const RTPVideoHeaderVP9 & vp9_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015616"></a>

## webrtc::RtpVp9RefFinder::ManageFrameGof

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 58 · prototype

```
FrameDecision webrtc::RtpVp9RefFinder::ManageFrameGof(RtpFrameObject * frame,const RTPVideoHeaderVP9 & vp9_header,int64_t unwrapped_tl0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015617"></a>

## webrtc::RtpVp9RefFinder::RetryStashedFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 61 · prototype

```
void webrtc::RtpVp9RefFinder::RetryStashedFrames(RtpFrameReferenceFinder::ReturnVector & res)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015618"></a>

## webrtc::RtpVp9RefFinder::MissingRequiredFrameVp9

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 63 · prototype

```
bool webrtc::RtpVp9RefFinder::MissingRequiredFrameVp9(uint16_t picture_id,const GofInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015619"></a>

## webrtc::RtpVp9RefFinder::FrameReceivedVp9

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 65 · prototype

```
void webrtc::RtpVp9RefFinder::FrameReceivedVp9(uint16_t picture_id,GofInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015620"></a>

## webrtc::RtpVp9RefFinder::UpSwitchInIntervalVp9

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 66 · prototype

```
bool webrtc::RtpVp9RefFinder::UpSwitchInIntervalVp9(uint16_t picture_id,uint8_t temporal_idx,uint16_t pid_ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015621"></a>

## webrtc::RtpVp9RefFinder::FlattenFrameIdAndRefs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/rtp_vp9_ref_finder.h, строка 70 · prototype

```
void webrtc::RtpVp9RefFinder::FlattenFrameIdAndRefs(RtpFrameObject * frame,bool inter_layer_predicted)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015622"></a>

## webrtc::VCMSessionInfo::VCMSessionInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 35 · prototype

```
webrtc::VCMSessionInfo::VCMSessionInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015623"></a>

## webrtc::VCMSessionInfo::~VCMSessionInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 36 · prototype

```
webrtc::VCMSessionInfo::~VCMSessionInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015624"></a>

## webrtc::VCMSessionInfo::UpdateDataPointers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 38 · prototype

```
void webrtc::VCMSessionInfo::UpdateDataPointers(const uint8_t * old_base_ptr,const uint8_t * new_base_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015625"></a>

## webrtc::VCMSessionInfo::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 40 · prototype

```
void webrtc::VCMSessionInfo::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015626"></a>

## webrtc::VCMSessionInfo::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 41 · prototype

```
int webrtc::VCMSessionInfo::InsertPacket(const VCMPacket & packet,uint8_t * frame_buffer,const FrameData & frame_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015627"></a>

## webrtc::VCMSessionInfo::complete

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 44 · prototype

```
bool webrtc::VCMSessionInfo::complete() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015628"></a>

## webrtc::VCMSessionInfo::MakeDecodable

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 50 · prototype

```
size_t webrtc::VCMSessionInfo::MakeDecodable()
```

Комментарий исходника

```
Makes the frame decodable. I.e., only contain decodable NALUs. All
non-decodable NALUs will be deleted and packets will be moved to in
memory to remove any empty space.
Returns the number of bytes deleted from the session.
```

<a id="sym-2015629"></a>

## webrtc::VCMSessionInfo::SessionLength

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 52 · prototype

```
size_t webrtc::VCMSessionInfo::SessionLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015630"></a>

## webrtc::VCMSessionInfo::NumPackets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 53 · prototype

```
int webrtc::VCMSessionInfo::NumPackets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015631"></a>

## webrtc::VCMSessionInfo::HaveFirstPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 54 · prototype

```
bool webrtc::VCMSessionInfo::HaveFirstPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015632"></a>

## webrtc::VCMSessionInfo::HaveLastPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 55 · prototype

```
bool webrtc::VCMSessionInfo::HaveLastPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015633"></a>

## webrtc::VCMSessionInfo::FrameType

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 56 · function

```
webrtc::VideoFrameType webrtc::VCMSessionInfo::FrameType() const
```

AST · строки 56–56

```
56 Возвращает frame_type_
```

<a id="sym-2015634"></a>

## webrtc::VCMSessionInfo::LowSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 57 · prototype

```
int webrtc::VCMSessionInfo::LowSequenceNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015635"></a>

## webrtc::VCMSessionInfo::HighSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 60 · prototype

```
int webrtc::VCMSessionInfo::HighSequenceNumber() const
```

Комментарий исходника

```
Returns highest sequence number, media or empty.
```

<a id="sym-2015636"></a>

## webrtc::VCMSessionInfo::PictureId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 61 · prototype

```
int webrtc::VCMSessionInfo::PictureId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015637"></a>

## webrtc::VCMSessionInfo::TemporalId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 62 · prototype

```
int webrtc::VCMSessionInfo::TemporalId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015638"></a>

## webrtc::VCMSessionInfo::LayerSync

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 63 · prototype

```
bool webrtc::VCMSessionInfo::LayerSync() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015639"></a>

## webrtc::VCMSessionInfo::Tl0PicId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 64 · prototype

```
int webrtc::VCMSessionInfo::Tl0PicId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015640"></a>

## webrtc::VCMSessionInfo::GetNaluInfos

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 66 · prototype

```
std::vector<NaluInfo> webrtc::VCMSessionInfo::GetNaluInfos() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015641"></a>

## webrtc::VCMSessionInfo::SetGofInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 68 · prototype

```
void webrtc::VCMSessionInfo::SetGofInfo(const GofInfoVP9 & gof_info,size_t idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015642"></a>

## webrtc::VCMSessionInfo::InformOfEmptyPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 78 · prototype

```
void webrtc::VCMSessionInfo::InformOfEmptyPacket(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015643"></a>

## webrtc::VCMSessionInfo::FindNextPartitionBeginning

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 85 · prototype

```
PacketIterator webrtc::VCMSessionInfo::FindNextPartitionBeginning(PacketIterator it) const
```

Комментарий исходника

```
Finds the packet of the beginning of the next VP8 partition. If
none is found the returned iterator points to `packets_.end()`.
`it` is expected to point to the last packet of the previous partition,
or to the first packet of the frame. `packets_skipped` is incremented
for each packet found which doesn't have the beginning bit set.
```

<a id="sym-2015644"></a>

## webrtc::VCMSessionInfo::FindPartitionEnd

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 89 · prototype

```
PacketIterator webrtc::VCMSessionInfo::FindPartitionEnd(PacketIterator it) const
```

Комментарий исходника

```
Returns an iterator pointing to the last packet of the partition pointed to
by `it`.
```

<a id="sym-2015645"></a>

## webrtc::VCMSessionInfo::InSequence

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 90 · prototype

```
bool webrtc::VCMSessionInfo::InSequence(const PacketIterator & it,const PacketIterator & prev_it)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015646"></a>

## webrtc::VCMSessionInfo::InsertBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 92 · prototype

```
size_t webrtc::VCMSessionInfo::InsertBuffer(uint8_t * frame_buffer,PacketIterator packetIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015647"></a>

## webrtc::VCMSessionInfo::Insert

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 93 · prototype

```
size_t webrtc::VCMSessionInfo::Insert(const uint8_t * buffer,size_t length,bool insert_start_code,uint8_t * frame_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015648"></a>

## webrtc::VCMSessionInfo::ShiftSubsequentPackets

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 97 · prototype

```
void webrtc::VCMSessionInfo::ShiftSubsequentPackets(PacketIterator it,int steps_to_shift)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015649"></a>

## webrtc::VCMSessionInfo::FindNaluEnd

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 98 · prototype

```
PacketIterator webrtc::VCMSessionInfo::FindNaluEnd(PacketIterator packet_iter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015650"></a>

## webrtc::VCMSessionInfo::DeletePacketData

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 101 · prototype

```
size_t webrtc::VCMSessionInfo::DeletePacketData(PacketIterator start,PacketIterator end)
```

Комментарий исходника

```
Deletes the data of all packets between `start` and `end`, inclusively.
Note that this function doesn't delete the actual packets.
```

<a id="sym-2015651"></a>

## webrtc::VCMSessionInfo::UpdateCompleteSession

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/session_info.h, строка 102 · prototype

```
void webrtc::VCMSessionInfo::UpdateCompleteSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015652"></a>

## webrtc::CreateScalabilityStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/create_scalability_structure.h, строка 25 · prototype

```
std::unique_ptr<ScalableVideoController> webrtc::CreateScalabilityStructure(ScalabilityMode name)
```

Комментарий исходника

```
Creates a structure by name according to
https://w3c.github.io/webrtc-svc/#scalabilitymodes*
Returns nullptr for unknown name.
```

<a id="sym-2015653"></a>

## webrtc::ScalabilityStructureConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/create_scalability_structure.h, строка 31 · prototype

```
absl::optional<ScalableVideoController::StreamLayersConfig> webrtc::ScalabilityStructureConfig(ScalabilityMode name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015654"></a>

## webrtc::ScalabilityModeFromString

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_mode_util.h, строка 26 · prototype

```
absl::optional<ScalabilityMode> webrtc::ScalabilityModeFromString(absl::string_view scalability_mode_string)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015655"></a>

## webrtc::ScalabilityModeToInterLayerPredMode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_mode_util.h, строка 29 · prototype

```
InterLayerPredMode webrtc::ScalabilityModeToInterLayerPredMode(ScalabilityMode scalability_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015656"></a>

## webrtc::ScalabilityModeToNumSpatialLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_mode_util.h, строка 32 · prototype

```
int webrtc::ScalabilityModeToNumSpatialLayers(ScalabilityMode scalability_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015657"></a>

## webrtc::ScalabilityModeToNumTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_mode_util.h, строка 34 · prototype

```
int webrtc::ScalabilityModeToNumTemporalLayers(ScalabilityMode scalability_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015658"></a>

## webrtc::ScalabilityModeToResolutionRatio

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_mode_util.h, строка 36 · prototype

```
absl::optional<ScalabilityModeResolutionRatio> webrtc::ScalabilityModeToResolutionRatio(ScalabilityMode scalability_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015659"></a>

## webrtc::LimitNumSpatialLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_mode_util.h, строка 39 · prototype

```
ScalabilityMode webrtc::LimitNumSpatialLayers(ScalabilityMode scalability_mode,int max_spatial_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015660"></a>

## webrtc::ScalabilityStructureFullSvc::ScalabilityStructureFullSvc

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 28 · prototype

```
webrtc::ScalabilityStructureFullSvc::ScalabilityStructureFullSvc(int num_spatial_layers,int num_temporal_layers,ScalingFactor resolution_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015661"></a>

## webrtc::ScalabilityStructureFullSvc::StreamConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 33 · prototype

```
StreamLayersConfig webrtc::ScalabilityStructureFullSvc::StreamConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015662"></a>

## webrtc::ScalabilityStructureFullSvc::NextFrameConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 35 · prototype

```
std::vector<LayerFrameConfig> webrtc::ScalabilityStructureFullSvc::NextFrameConfig(bool restart)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015663"></a>

## webrtc::ScalabilityStructureFullSvc::OnEncodeDone

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 36 · prototype

```
GenericFrameInfo webrtc::ScalabilityStructureFullSvc::OnEncodeDone(const LayerFrameConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015664"></a>

## webrtc::ScalabilityStructureFullSvc::OnRatesUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 37 · prototype

```
void webrtc::ScalabilityStructureFullSvc::OnRatesUpdated(const VideoBitrateAllocation & bitrates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015665"></a>

## webrtc::ScalabilityStructureFullSvc::BufferIndex

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 54 · function

```
int webrtc::ScalabilityStructureFullSvc::BufferIndex(int sid,int tid) const
```

AST · строки 54–56

```
55 Возвращает tid * num_spatial_layers_ + sid
```

<a id="sym-2015666"></a>

## webrtc::ScalabilityStructureFullSvc::DecodeTargetIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 57 · function

```
bool webrtc::ScalabilityStructureFullSvc::DecodeTargetIsActive(int sid,int tid) const
```

AST · строки 57–59

```
58 Возвращает active_decode_targets_[sid * num_temporal_layers_ + tid]
```

<a id="sym-2015667"></a>

## webrtc::ScalabilityStructureFullSvc::SetDecodeTargetIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 60 · function

```
void webrtc::ScalabilityStructureFullSvc::SetDecodeTargetIsActive(int sid,int tid,bool value)
```

Передаёт управление active_decode_targets_.set с аргументами sid * num_temporal_layers_ + tid, value. Сам вызов записан как отдельная инструкция.

AST · строки 60–62

```
61 Вызывает active_decode_targets_.set(sid * num_temporal_layers_ + tid, value)
```

<a id="sym-2015668"></a>

## webrtc::ScalabilityStructureFullSvc::NextPattern

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 63 · prototype

```
FramePattern webrtc::ScalabilityStructureFullSvc::NextPattern() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015669"></a>

## webrtc::ScalabilityStructureFullSvc::TemporalLayerIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 64 · prototype

```
bool webrtc::ScalabilityStructureFullSvc::TemporalLayerIsActive(int tid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015670"></a>

## webrtc::ScalabilityStructureFullSvc::Dti

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 65 · prototype

```
DecodeTargetIndication webrtc::ScalabilityStructureFullSvc::Dti(int sid,int tid,const LayerFrameConfig & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015671"></a>

## webrtc::ScalabilityStructureL1T2::ScalabilityStructureL1T2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 85 · function

```
webrtc::ScalabilityStructureL1T2::ScalabilityStructureL1T2(ScalingFactor resolution_factor={})
```

AST · строки 85–86

```
86 Инициализирует — : ScalabilityStructureFullSvc(1, 2, resolution_factor)
86 Пустое тело функции.
```

<a id="sym-2015672"></a>

## webrtc::ScalabilityStructureL1T2::~ScalabilityStructureL1T2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 87 · prototype

```
webrtc::ScalabilityStructureL1T2::~ScalabilityStructureL1T2()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015673"></a>

## webrtc::ScalabilityStructureL1T2::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 89 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL1T2::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015674"></a>

## webrtc::ScalabilityStructureL1T3::ScalabilityStructureL1T3

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 100 · function

```
webrtc::ScalabilityStructureL1T3::ScalabilityStructureL1T3(ScalingFactor resolution_factor={})
```

AST · строки 100–101

```
101 Инициализирует — : ScalabilityStructureFullSvc(1, 3, resolution_factor)
101 Пустое тело функции.
```

<a id="sym-2015675"></a>

## webrtc::ScalabilityStructureL1T3::~ScalabilityStructureL1T3

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 102 · prototype

```
webrtc::ScalabilityStructureL1T3::~ScalabilityStructureL1T3()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015676"></a>

## webrtc::ScalabilityStructureL1T3::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 104 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL1T3::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015677"></a>

## webrtc::ScalabilityStructureL2T1::ScalabilityStructureL2T1

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 112 · function

```
webrtc::ScalabilityStructureL2T1::ScalabilityStructureL2T1(ScalingFactor resolution_factor={})
```

AST · строки 112–113

```
113 Инициализирует — : ScalabilityStructureFullSvc(2, 1, resolution_factor)
113 Пустое тело функции.
```

<a id="sym-2015678"></a>

## webrtc::ScalabilityStructureL2T1::~ScalabilityStructureL2T1

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 114 · prototype

```
webrtc::ScalabilityStructureL2T1::~ScalabilityStructureL2T1()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015679"></a>

## webrtc::ScalabilityStructureL2T1::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 116 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL2T1::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015680"></a>

## webrtc::ScalabilityStructureL2T2::ScalabilityStructureL2T2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 129 · function

```
webrtc::ScalabilityStructureL2T2::ScalabilityStructureL2T2(ScalingFactor resolution_factor={})
```

AST · строки 129–130

```
130 Инициализирует — : ScalabilityStructureFullSvc(2, 2, resolution_factor)
130 Пустое тело функции.
```

<a id="sym-2015681"></a>

## webrtc::ScalabilityStructureL2T2::~ScalabilityStructureL2T2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 131 · prototype

```
webrtc::ScalabilityStructureL2T2::~ScalabilityStructureL2T2()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015682"></a>

## webrtc::ScalabilityStructureL2T2::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 133 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL2T2::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015683"></a>

## webrtc::ScalabilityStructureL2T3::ScalabilityStructureL2T3

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 146 · function

```
webrtc::ScalabilityStructureL2T3::ScalabilityStructureL2T3(ScalingFactor resolution_factor={})
```

AST · строки 146–147

```
147 Инициализирует — : ScalabilityStructureFullSvc(2, 3, resolution_factor)
147 Пустое тело функции.
```

<a id="sym-2015684"></a>

## webrtc::ScalabilityStructureL2T3::~ScalabilityStructureL2T3

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 148 · prototype

```
webrtc::ScalabilityStructureL2T3::~ScalabilityStructureL2T3()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015685"></a>

## webrtc::ScalabilityStructureL2T3::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 150 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL2T3::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015686"></a>

## webrtc::ScalabilityStructureL3T1::ScalabilityStructureL3T1

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 161 · function

```
webrtc::ScalabilityStructureL3T1::ScalabilityStructureL3T1(ScalingFactor resolution_factor={})
```

AST · строки 161–162

```
162 Инициализирует — : ScalabilityStructureFullSvc(3, 1, resolution_factor)
162 Пустое тело функции.
```

<a id="sym-2015687"></a>

## webrtc::ScalabilityStructureL3T1::~ScalabilityStructureL3T1

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 163 · prototype

```
webrtc::ScalabilityStructureL3T1::~ScalabilityStructureL3T1()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015688"></a>

## webrtc::ScalabilityStructureL3T1::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 165 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL3T1::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015689"></a>

## webrtc::ScalabilityStructureL3T2::ScalabilityStructureL3T2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 171 · function

```
webrtc::ScalabilityStructureL3T2::ScalabilityStructureL3T2(ScalingFactor resolution_factor={})
```

AST · строки 171–172

```
172 Инициализирует — : ScalabilityStructureFullSvc(3, 2, resolution_factor)
172 Пустое тело функции.
```

<a id="sym-2015690"></a>

## webrtc::ScalabilityStructureL3T2::~ScalabilityStructureL3T2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 173 · prototype

```
webrtc::ScalabilityStructureL3T2::~ScalabilityStructureL3T2()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015691"></a>

## webrtc::ScalabilityStructureL3T2::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 175 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL3T2::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015692"></a>

## webrtc::ScalabilityStructureL3T3::ScalabilityStructureL3T3

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 181 · function

```
webrtc::ScalabilityStructureL3T3::ScalabilityStructureL3T3(ScalingFactor resolution_factor={})
```

AST · строки 181–182

```
182 Инициализирует — : ScalabilityStructureFullSvc(3, 3, resolution_factor)
182 Пустое тело функции.
```

<a id="sym-2015693"></a>

## webrtc::ScalabilityStructureL3T3::~ScalabilityStructureL3T3

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 183 · prototype

```
webrtc::ScalabilityStructureL3T3::~ScalabilityStructureL3T3()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015694"></a>

## webrtc::ScalabilityStructureL3T3::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_full_svc.h, строка 185 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL3T3::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015695"></a>

## webrtc::ScalabilityStructureKeySvc::ScalabilityStructureKeySvc

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 25 · prototype

```
webrtc::ScalabilityStructureKeySvc::ScalabilityStructureKeySvc(int num_spatial_layers,int num_temporal_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015696"></a>

## webrtc::ScalabilityStructureKeySvc::StreamConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 28 · prototype

```
StreamLayersConfig webrtc::ScalabilityStructureKeySvc::StreamConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015697"></a>

## webrtc::ScalabilityStructureKeySvc::NextFrameConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 30 · prototype

```
std::vector<LayerFrameConfig> webrtc::ScalabilityStructureKeySvc::NextFrameConfig(bool restart)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015698"></a>

## webrtc::ScalabilityStructureKeySvc::OnEncodeDone

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 31 · prototype

```
GenericFrameInfo webrtc::ScalabilityStructureKeySvc::OnEncodeDone(const LayerFrameConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015699"></a>

## webrtc::ScalabilityStructureKeySvc::OnRatesUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 32 · prototype

```
void webrtc::ScalabilityStructureKeySvc::OnRatesUpdated(const VideoBitrateAllocation & bitrates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015700"></a>

## webrtc::ScalabilityStructureKeySvc::BufferIndex

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 47 · function

```
int webrtc::ScalabilityStructureKeySvc::BufferIndex(int sid,int tid) const
```

AST · строки 47–49

```
48 Возвращает tid * num_spatial_layers_ + sid
```

<a id="sym-2015701"></a>

## webrtc::ScalabilityStructureKeySvc::DecodeTargetIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 50 · function

```
bool webrtc::ScalabilityStructureKeySvc::DecodeTargetIsActive(int sid,int tid) const
```

AST · строки 50–52

```
51 Возвращает active_decode_targets_[sid * num_temporal_layers_ + tid]
```

<a id="sym-2015702"></a>

## webrtc::ScalabilityStructureKeySvc::SetDecodeTargetIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 53 · function

```
void webrtc::ScalabilityStructureKeySvc::SetDecodeTargetIsActive(int sid,int tid,bool value)
```

Передаёт управление active_decode_targets_.set с аргументами sid * num_temporal_layers_ + tid, value. Сам вызов записан как отдельная инструкция.

AST · строки 53–55

```
54 Вызывает active_decode_targets_.set(sid * num_temporal_layers_ + tid, value)
```

<a id="sym-2015703"></a>

## webrtc::ScalabilityStructureKeySvc::TemporalLayerIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 56 · prototype

```
bool webrtc::ScalabilityStructureKeySvc::TemporalLayerIsActive(int tid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015704"></a>

## webrtc::ScalabilityStructureKeySvc::Dti

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 57 · prototype

```
DecodeTargetIndication webrtc::ScalabilityStructureKeySvc::Dti(int sid,int tid,const LayerFrameConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015705"></a>

## webrtc::ScalabilityStructureKeySvc::KeyframeConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 61 · prototype

```
std::vector<LayerFrameConfig> webrtc::ScalabilityStructureKeySvc::KeyframeConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015706"></a>

## webrtc::ScalabilityStructureKeySvc::T0Config

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 62 · prototype

```
std::vector<LayerFrameConfig> webrtc::ScalabilityStructureKeySvc::T0Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015707"></a>

## webrtc::ScalabilityStructureKeySvc::T1Config

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 63 · prototype

```
std::vector<LayerFrameConfig> webrtc::ScalabilityStructureKeySvc::T1Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015708"></a>

## webrtc::ScalabilityStructureKeySvc::T2Config

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 64 · prototype

```
std::vector<LayerFrameConfig> webrtc::ScalabilityStructureKeySvc::T2Config(FramePattern pattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015709"></a>

## webrtc::ScalabilityStructureKeySvc::NextPattern

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 66 · prototype

```
FramePattern webrtc::ScalabilityStructureKeySvc::NextPattern(FramePattern last_pattern) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015710"></a>

## webrtc::ScalabilityStructureL2T1Key::ScalabilityStructureL2T1Key

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 82 · function

```
webrtc::ScalabilityStructureL2T1Key::ScalabilityStructureL2T1Key()
```

AST · строки 82–82

```
82 Инициализирует — : ScalabilityStructureKeySvc(2, 1)
82 Пустое тело функции.
```

<a id="sym-2015711"></a>

## webrtc::ScalabilityStructureL2T1Key::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 85 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL2T1Key::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015712"></a>

## webrtc::ScalabilityStructureL2T2Key::ScalabilityStructureL2T2Key

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 98 · function

```
webrtc::ScalabilityStructureL2T2Key::ScalabilityStructureL2T2Key()
```

AST · строки 98–98

```
98 Инициализирует — : ScalabilityStructureKeySvc(2, 2)
98 Пустое тело функции.
```

<a id="sym-2015713"></a>

## webrtc::ScalabilityStructureL2T2Key::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 101 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL2T2Key::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015714"></a>

## webrtc::ScalabilityStructureL2T3Key::ScalabilityStructureL2T3Key

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 106 · function

```
webrtc::ScalabilityStructureL2T3Key::ScalabilityStructureL2T3Key()
```

AST · строки 106–106

```
106 Инициализирует — : ScalabilityStructureKeySvc(2, 3)
106 Пустое тело функции.
```

<a id="sym-2015715"></a>

## webrtc::ScalabilityStructureL2T3Key::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 109 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL2T3Key::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015716"></a>

## webrtc::ScalabilityStructureL3T1Key::ScalabilityStructureL3T1Key

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 114 · function

```
webrtc::ScalabilityStructureL3T1Key::ScalabilityStructureL3T1Key()
```

AST · строки 114–114

```
114 Инициализирует — : ScalabilityStructureKeySvc(3, 1)
114 Пустое тело функции.
```

<a id="sym-2015717"></a>

## webrtc::ScalabilityStructureL3T1Key::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 117 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL3T1Key::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015718"></a>

## webrtc::ScalabilityStructureL3T2Key::ScalabilityStructureL3T2Key

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 122 · function

```
webrtc::ScalabilityStructureL3T2Key::ScalabilityStructureL3T2Key()
```

AST · строки 122–122

```
122 Инициализирует — : ScalabilityStructureKeySvc(3, 2)
122 Пустое тело функции.
```

<a id="sym-2015719"></a>

## webrtc::ScalabilityStructureL3T2Key::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 125 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL3T2Key::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015720"></a>

## webrtc::ScalabilityStructureL3T3Key::ScalabilityStructureL3T3Key

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 130 · function

```
webrtc::ScalabilityStructureL3T3Key::ScalabilityStructureL3T3Key()
```

AST · строки 130–130

```
130 Инициализирует — : ScalabilityStructureKeySvc(3, 3)
130 Пустое тело функции.
```

<a id="sym-2015721"></a>

## webrtc::ScalabilityStructureL3T3Key::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_key_svc.h, строка 133 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL3T3Key::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015722"></a>

## webrtc::ScalabilityStructureL2T2KeyShift::StreamConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_l2t2_key_shift.h, строка 34 · prototype

```
StreamLayersConfig webrtc::ScalabilityStructureL2T2KeyShift::StreamConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015723"></a>

## webrtc::ScalabilityStructureL2T2KeyShift::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_l2t2_key_shift.h, строка 35 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureL2T2KeyShift::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015724"></a>

## webrtc::ScalabilityStructureL2T2KeyShift::NextFrameConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_l2t2_key_shift.h, строка 37 · prototype

```
std::vector<LayerFrameConfig> webrtc::ScalabilityStructureL2T2KeyShift::NextFrameConfig(bool restart)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015725"></a>

## webrtc::ScalabilityStructureL2T2KeyShift::OnEncodeDone

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_l2t2_key_shift.h, строка 38 · prototype

```
GenericFrameInfo webrtc::ScalabilityStructureL2T2KeyShift::OnEncodeDone(const LayerFrameConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015726"></a>

## webrtc::ScalabilityStructureL2T2KeyShift::OnRatesUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_l2t2_key_shift.h, строка 39 · prototype

```
void webrtc::ScalabilityStructureL2T2KeyShift::OnRatesUpdated(const VideoBitrateAllocation & bitrates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015727"></a>

## webrtc::ScalabilityStructureL2T2KeyShift::DecodeTargetIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_l2t2_key_shift.h, строка 51 · function

```
bool webrtc::ScalabilityStructureL2T2KeyShift::DecodeTargetIsActive(int sid,int tid) const
```

AST · строки 51–53

```
52 Возвращает active_decode_targets_[sid * kNumTemporalLayers + tid]
```

<a id="sym-2015728"></a>

## webrtc::ScalabilityStructureL2T2KeyShift::SetDecodeTargetIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_l2t2_key_shift.h, строка 54 · function

```
void webrtc::ScalabilityStructureL2T2KeyShift::SetDecodeTargetIsActive(int sid,int tid,bool value)
```

Передаёт управление active_decode_targets_.set с аргументами sid * kNumTemporalLayers + tid, value. Сам вызов записан как отдельная инструкция.

AST · строки 54–56

```
55 Вызывает active_decode_targets_.set(sid * kNumTemporalLayers + tid, value)
```

<a id="sym-2015729"></a>

## webrtc::ScalabilityStructureSimulcast::ScalabilityStructureSimulcast

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 30 · prototype

```
webrtc::ScalabilityStructureSimulcast::ScalabilityStructureSimulcast(int num_spatial_layers,int num_temporal_layers,ScalingFactor resolution_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015730"></a>

## webrtc::ScalabilityStructureSimulcast::StreamConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 35 · prototype

```
StreamLayersConfig webrtc::ScalabilityStructureSimulcast::StreamConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015731"></a>

## webrtc::ScalabilityStructureSimulcast::NextFrameConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 36 · prototype

```
std::vector<LayerFrameConfig> webrtc::ScalabilityStructureSimulcast::NextFrameConfig(bool restart)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015732"></a>

## webrtc::ScalabilityStructureSimulcast::OnEncodeDone

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 37 · prototype

```
GenericFrameInfo webrtc::ScalabilityStructureSimulcast::OnEncodeDone(const LayerFrameConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015733"></a>

## webrtc::ScalabilityStructureSimulcast::OnRatesUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 38 · prototype

```
void webrtc::ScalabilityStructureSimulcast::OnRatesUpdated(const VideoBitrateAllocation & bitrates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015734"></a>

## webrtc::ScalabilityStructureSimulcast::BufferIndex

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 52 · function

```
int webrtc::ScalabilityStructureSimulcast::BufferIndex(int sid,int tid) const
```

AST · строки 52–54

```
53 Возвращает tid * num_spatial_layers_ + sid
```

<a id="sym-2015735"></a>

## webrtc::ScalabilityStructureSimulcast::DecodeTargetIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 55 · function

```
bool webrtc::ScalabilityStructureSimulcast::DecodeTargetIsActive(int sid,int tid) const
```

AST · строки 55–57

```
56 Возвращает active_decode_targets_[sid * num_temporal_layers_ + tid]
```

<a id="sym-2015736"></a>

## webrtc::ScalabilityStructureSimulcast::SetDecodeTargetIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 58 · function

```
void webrtc::ScalabilityStructureSimulcast::SetDecodeTargetIsActive(int sid,int tid,bool value)
```

Передаёт управление active_decode_targets_.set с аргументами sid * num_temporal_layers_ + tid, value. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает active_decode_targets_.set(sid * num_temporal_layers_ + tid, value)
```

<a id="sym-2015737"></a>

## webrtc::ScalabilityStructureSimulcast::NextPattern

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 61 · prototype

```
FramePattern webrtc::ScalabilityStructureSimulcast::NextPattern() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015738"></a>

## webrtc::ScalabilityStructureSimulcast::TemporalLayerIsActive

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 62 · prototype

```
bool webrtc::ScalabilityStructureSimulcast::TemporalLayerIsActive(int tid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015739"></a>

## webrtc::ScalabilityStructureS2T1::ScalabilityStructureS2T1

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 79 · function

```
webrtc::ScalabilityStructureS2T1::ScalabilityStructureS2T1(ScalingFactor resolution_factor={})
```

AST · строки 79–80

```
80 Инициализирует — : ScalabilityStructureSimulcast(2, 1, resolution_factor)
80 Пустое тело функции.
```

<a id="sym-2015740"></a>

## webrtc::ScalabilityStructureS2T1::~ScalabilityStructureS2T1

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 81 · prototype

```
webrtc::ScalabilityStructureS2T1::~ScalabilityStructureS2T1()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015741"></a>

## webrtc::ScalabilityStructureS2T1::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 83 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureS2T1::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015742"></a>

## webrtc::ScalabilityStructureS2T2::ScalabilityStructureS2T2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 88 · function

```
webrtc::ScalabilityStructureS2T2::ScalabilityStructureS2T2(ScalingFactor resolution_factor={})
```

AST · строки 88–89

```
89 Инициализирует — : ScalabilityStructureSimulcast(2, 2, resolution_factor)
89 Пустое тело функции.
```

<a id="sym-2015743"></a>

## webrtc::ScalabilityStructureS2T2::~ScalabilityStructureS2T2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 90 · prototype

```
webrtc::ScalabilityStructureS2T2::~ScalabilityStructureS2T2()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015744"></a>

## webrtc::ScalabilityStructureS2T2::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 92 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureS2T2::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015745"></a>

## webrtc::ScalabilityStructureS2T3::ScalabilityStructureS2T3

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 109 · function

```
webrtc::ScalabilityStructureS2T3::ScalabilityStructureS2T3(ScalingFactor resolution_factor={})
```

AST · строки 109–110

```
110 Инициализирует — : ScalabilityStructureSimulcast(2, 3, resolution_factor)
110 Пустое тело функции.
```

<a id="sym-2015746"></a>

## webrtc::ScalabilityStructureS2T3::~ScalabilityStructureS2T3

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 111 · prototype

```
webrtc::ScalabilityStructureS2T3::~ScalabilityStructureS2T3()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015747"></a>

## webrtc::ScalabilityStructureS2T3::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 113 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureS2T3::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015748"></a>

## webrtc::ScalabilityStructureS3T1::ScalabilityStructureS3T1

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 118 · function

```
webrtc::ScalabilityStructureS3T1::ScalabilityStructureS3T1(ScalingFactor resolution_factor={})
```

AST · строки 118–119

```
119 Инициализирует — : ScalabilityStructureSimulcast(3, 1, resolution_factor)
119 Пустое тело функции.
```

<a id="sym-2015749"></a>

## webrtc::ScalabilityStructureS3T1::~ScalabilityStructureS3T1

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 120 · prototype

```
webrtc::ScalabilityStructureS3T1::~ScalabilityStructureS3T1()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015750"></a>

## webrtc::ScalabilityStructureS3T1::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 122 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureS3T1::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015751"></a>

## webrtc::ScalabilityStructureS3T2::ScalabilityStructureS3T2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 127 · function

```
webrtc::ScalabilityStructureS3T2::ScalabilityStructureS3T2(ScalingFactor resolution_factor={})
```

AST · строки 127–128

```
128 Инициализирует — : ScalabilityStructureSimulcast(3, 2, resolution_factor)
128 Пустое тело функции.
```

<a id="sym-2015752"></a>

## webrtc::ScalabilityStructureS3T2::~ScalabilityStructureS3T2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 129 · prototype

```
webrtc::ScalabilityStructureS3T2::~ScalabilityStructureS3T2()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015753"></a>

## webrtc::ScalabilityStructureS3T2::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 131 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureS3T2::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015754"></a>

## webrtc::ScalabilityStructureS3T3::ScalabilityStructureS3T3

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 136 · function

```
webrtc::ScalabilityStructureS3T3::ScalabilityStructureS3T3(ScalingFactor resolution_factor={})
```

AST · строки 136–137

```
137 Инициализирует — : ScalabilityStructureSimulcast(3, 3, resolution_factor)
137 Пустое тело функции.
```

<a id="sym-2015755"></a>

## webrtc::ScalabilityStructureS3T3::~ScalabilityStructureS3T3

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 138 · prototype

```
webrtc::ScalabilityStructureS3T3::~ScalabilityStructureS3T3()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015756"></a>

## webrtc::ScalabilityStructureS3T3::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_simulcast.h, строка 140 · prototype

```
FrameDependencyStructure webrtc::ScalabilityStructureS3T3::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015757"></a>

## webrtc::EnableTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_test_helpers.h, строка 29 · prototype

```
VideoBitrateAllocation webrtc::EnableTemporalLayers(int s0,int s1=0,int s2=0)
```

Комментарий исходника

```
Creates bitrate allocation with non-zero bitrate for given number of temporal
layers for each spatial layer.
```

<a id="sym-2015758"></a>

## webrtc::ScalabilityStructureWrapper::ScalabilityStructureWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_test_helpers.h, строка 33 · function

```
webrtc::ScalabilityStructureWrapper::ScalabilityStructureWrapper(ScalableVideoController & structure)
```

AST · строки 33–34

```
34 Инициализирует — : structure_controller_(structure)
34 Пустое тело функции.
```

<a id="sym-2015759"></a>

## webrtc::ScalabilityStructureWrapper::GenerateFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_test_helpers.h, строка 36 · function

```
std::vector<GenericFrameInfo> webrtc::ScalabilityStructureWrapper::GenerateFrames(int num_temporal_units)
```

AST · строки 36–40

```
37 Объявляет — std::vector<GenericFrameInfo> frames;
38 Вызывает GenerateFrames(num_temporal_units, frames)
39 Возвращает frames
```

<a id="sym-2015760"></a>

## webrtc::ScalabilityStructureWrapper::GenerateFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_test_helpers.h, строка 41 · prototype

```
void webrtc::ScalabilityStructureWrapper::GenerateFrames(int num_temporal_units,std::vector<GenericFrameInfo> & frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015761"></a>

## webrtc::ScalabilityStructureWrapper::FrameReferencesAreValid

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalability_structure_test_helpers.h, строка 47 · prototype

```
bool webrtc::ScalabilityStructureWrapper::FrameReferencesAreValid(rtc::ArrayView<const GenericFrameInfo> frames) const
```

Комментарий исходника

```
Returns false and ADD_FAILUREs for frames with invalid references.
In particular validates no frame frame reference to frame before frames[0].
In error messages frames are indexed starting with 0.
```

<a id="sym-2015762"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::Id

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 40 · prototype

```
LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::Id(int value)
```

[Разбор связанной реализации](symbols-2016.md#sym-2015780)

Комментарий исходника

```
Builders/setters.
```

<a id="sym-2015763"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::Keyframe

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 41 · prototype

```
LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::Keyframe()
```

[Разбор связанной реализации](symbols-2016.md#sym-2015781)

<a id="sym-2015764"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::S

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 42 · prototype

```
LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::S(int value)
```

[Разбор связанной реализации](symbols-2016.md#sym-2015782)

<a id="sym-2015765"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::T

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 43 · prototype

```
LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::T(int value)
```

[Разбор связанной реализации](symbols-2016.md#sym-2015783)

<a id="sym-2015766"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::Reference

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 44 · prototype

```
LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::Reference(int buffer_id)
```

[Разбор связанной реализации](symbols-2016.md#sym-2015784)

<a id="sym-2015767"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::Update

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 45 · prototype

```
LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::Update(int buffer_id)
```

[Разбор связанной реализации](symbols-2016.md#sym-2015785)

<a id="sym-2015768"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::ReferenceAndUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 46 · prototype

```
LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::ReferenceAndUpdate(int buffer_id)
```

[Разбор связанной реализации](symbols-2016.md#sym-2015786)

<a id="sym-2015769"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::Id

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 49 · function

```
int webrtc::ScalableVideoController::LayerFrameConfig::Id() const
```

AST · строки 49–49

```
49 Возвращает id_
```

<a id="sym-2015770"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::IsKeyframe

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 50 · function

```
bool webrtc::ScalableVideoController::LayerFrameConfig::IsKeyframe() const
```

AST · строки 50–50

```
50 Возвращает is_keyframe_
```

<a id="sym-2015771"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::SpatialId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 51 · function

```
int webrtc::ScalableVideoController::LayerFrameConfig::SpatialId() const
```

AST · строки 51–51

```
51 Возвращает spatial_id_
```

<a id="sym-2015772"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::TemporalId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 52 · function

```
int webrtc::ScalableVideoController::LayerFrameConfig::TemporalId() const
```

AST · строки 52–52

```
52 Возвращает temporal_id_
```

<a id="sym-2015773"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::Buffers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 53 · function

```
const absl::InlinedVector<CodecBufferUsage,kMaxEncoderBuffers> & webrtc::ScalableVideoController::LayerFrameConfig::Buffers() const
```

Границы Ctags · строки 53–56

```
55 Возвращает buffers_
```

<a id="sym-2015774"></a>

## webrtc::ScalableVideoController::~ScalableVideoController

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 77 · prototype

```
webrtc::ScalableVideoController::~ScalableVideoController()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015775"></a>

## webrtc::ScalableVideoController::StreamConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 80 · prototype

```
StreamLayersConfig webrtc::ScalableVideoController::StreamConfig() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015776"></a>

## webrtc::ScalableVideoController::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 84 · prototype

```
FrameDependencyStructure webrtc::ScalableVideoController::DependencyStructure() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015777"></a>

## webrtc::ScalableVideoController::OnRatesUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 89 · prototype

```
void webrtc::ScalableVideoController::OnRatesUpdated(const VideoBitrateAllocation & bitrates)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015778"></a>

## webrtc::ScalableVideoController::NextFrameConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 94 · prototype

```
std::vector<LayerFrameConfig> webrtc::ScalableVideoController::NextFrameConfig(bool restart)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015779"></a>

## webrtc::ScalableVideoController::OnEncodeDone

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 97 · prototype

```
GenericFrameInfo webrtc::ScalableVideoController::OnEncodeDone(const LayerFrameConfig & config)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015780"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::Id

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 102 · function

```
ScalableVideoController::LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::Id(int value)
```

Границы Ctags · строки 102–105

```
103 Записывает в id_ значение value
104 Возвращает *this
```

<a id="sym-2015781"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::Keyframe

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 107 · function

```
ScalableVideoController::LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::Keyframe()
```

Границы Ctags · строки 107–110

```
108 Записывает в is_keyframe_ значение true
109 Возвращает *this
```

<a id="sym-2015782"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::S

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 112 · function

```
ScalableVideoController::LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::S(int value)
```

Границы Ctags · строки 112–115

```
113 Записывает в spatial_id_ значение value
114 Возвращает *this
```

<a id="sym-2015783"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::T

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 117 · function

```
ScalableVideoController::LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::T(int value)
```

Границы Ctags · строки 117–120

```
118 Записывает в temporal_id_ значение value
119 Возвращает *this
```

<a id="sym-2015784"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::Reference

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 122 · function

```
ScalableVideoController::LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::Reference(int buffer_id)
```

Границы Ctags · строки 122–125

```
123 Вызывает buffers_.emplace_back(buffer_id, /*referenced=*/true, /*updated=*/false)
124 Возвращает *this
```

<a id="sym-2015785"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::Update

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 127 · function

```
ScalableVideoController::LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::Update(int buffer_id)
```

Границы Ctags · строки 127–130

```
128 Вызывает buffers_.emplace_back(buffer_id, /*referenced=*/false, /*updated=*/true)
129 Возвращает *this
```

<a id="sym-2015786"></a>

## webrtc::ScalableVideoController::LayerFrameConfig::ReferenceAndUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller.h, строка 132 · function

```
ScalableVideoController::LayerFrameConfig & webrtc::ScalableVideoController::LayerFrameConfig::ReferenceAndUpdate(int buffer_id)
```

Границы Ctags · строки 132–135

```
133 Вызывает buffers_.emplace_back(buffer_id, /*referenced=*/true, /*updated=*/true)
134 Возвращает *this
```

<a id="sym-2015787"></a>

## webrtc::ScalableVideoControllerNoLayering::StreamConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller_no_layering.h, строка 26 · prototype

```
StreamLayersConfig webrtc::ScalableVideoControllerNoLayering::StreamConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015788"></a>

## webrtc::ScalableVideoControllerNoLayering::DependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller_no_layering.h, строка 27 · prototype

```
FrameDependencyStructure webrtc::ScalableVideoControllerNoLayering::DependencyStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015789"></a>

## webrtc::ScalableVideoControllerNoLayering::NextFrameConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller_no_layering.h, строка 29 · prototype

```
std::vector<LayerFrameConfig> webrtc::ScalableVideoControllerNoLayering::NextFrameConfig(bool restart)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015790"></a>

## webrtc::ScalableVideoControllerNoLayering::OnEncodeDone

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller_no_layering.h, строка 30 · prototype

```
GenericFrameInfo webrtc::ScalableVideoControllerNoLayering::OnEncodeDone(const LayerFrameConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015791"></a>

## webrtc::ScalableVideoControllerNoLayering::OnRatesUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/scalable_video_controller_no_layering.h, строка 31 · prototype

```
void webrtc::ScalableVideoControllerNoLayering::OnRatesUpdated(const VideoBitrateAllocation & bitrates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015792"></a>

## webrtc::SvcRateAllocator::SvcRateAllocator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/svc_rate_allocator.h, строка 28 · prototype

```
webrtc::SvcRateAllocator::SvcRateAllocator(const VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015793"></a>

## webrtc::SvcRateAllocator::Allocate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/svc_rate_allocator.h, строка 30 · prototype

```
VideoBitrateAllocation webrtc::SvcRateAllocator::Allocate(VideoBitrateAllocationParameters parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015794"></a>

## webrtc::SvcRateAllocator::GetMaxBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/svc_rate_allocator.h, строка 33 · prototype

```
DataRate webrtc::SvcRateAllocator::GetMaxBitrate(const VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015795"></a>

## webrtc::SvcRateAllocator::GetPaddingBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/svc_rate_allocator.h, строка 34 · prototype

```
DataRate webrtc::SvcRateAllocator::GetPaddingBitrate(const VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015796"></a>

## webrtc::SvcRateAllocator::GetLayerStartBitrates

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/svc_rate_allocator.h, строка 35 · prototype

```
absl::InlinedVector<DataRate,kMaxSpatialLayers> webrtc::SvcRateAllocator::GetLayerStartBitrates(const VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015797"></a>

## webrtc::SvcRateAllocator::GetNumLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/svc_rate_allocator.h, строка 44 · prototype

```
NumLayers webrtc::SvcRateAllocator::GetNumLayers(const VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015798"></a>

## webrtc::SvcRateAllocator::GetAllocationNormalVideo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/svc_rate_allocator.h, строка 45 · prototype

```
VideoBitrateAllocation webrtc::SvcRateAllocator::GetAllocationNormalVideo(DataRate total_bitrate,size_t first_active_layer,size_t num_spatial_layers) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015799"></a>

## webrtc::SvcRateAllocator::GetAllocationScreenSharing

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/svc_rate_allocator.h, строка 50 · prototype

```
VideoBitrateAllocation webrtc::SvcRateAllocator::GetAllocationScreenSharing(DataRate total_bitrate,size_t first_active_layer,size_t num_spatial_layers) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015800"></a>

## webrtc::SvcRateAllocator::FindNumEnabledLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/svc/svc_rate_allocator.h, строка 57 · prototype

```
size_t webrtc::SvcRateAllocator::FindNumEnabledLayers(DataRate target_rate) const
```

Комментарий исходника

```
Returns the number of layers that are active and have enough bitrate to
actually be enabled.
```

<a id="sym-2015801"></a>

## webrtc::StreamGenerator::StreamGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 30 · prototype

```
webrtc::StreamGenerator::StreamGenerator(uint16_t start_seq_num,int64_t current_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015802"></a>

## webrtc::StreamGenerator::StreamGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 32 · prototype

```
webrtc::StreamGenerator::StreamGenerator(const StreamGenerator &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015803"></a>

## webrtc::StreamGenerator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 33 · prototype

```
StreamGenerator & webrtc::StreamGenerator::operator =(const StreamGenerator &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015804"></a>

## webrtc::StreamGenerator::Init

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 35 · prototype

```
void webrtc::StreamGenerator::Init(uint16_t start_seq_num,int64_t current_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015805"></a>

## webrtc::StreamGenerator::GenerateFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 40 · prototype

```
void webrtc::StreamGenerator::GenerateFrame(VideoFrameType type,int num_media_packets,int num_empty_packets,int64_t time_ms)
```

Комментарий исходника

```
`time_ms` denotes the timestamp you want to put on the frame, and the unit
is millisecond. GenerateFrame will translate `time_ms` into a 90kHz
timestamp and put it on the frame.
```

<a id="sym-2015806"></a>

## webrtc::StreamGenerator::PopPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 45 · prototype

```
bool webrtc::StreamGenerator::PopPacket(VCMPacket * packet,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015807"></a>

## webrtc::StreamGenerator::DropLastPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 46 · prototype

```
void webrtc::StreamGenerator::DropLastPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015808"></a>

## webrtc::StreamGenerator::GetPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 48 · prototype

```
bool webrtc::StreamGenerator::GetPacket(VCMPacket * packet,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015809"></a>

## webrtc::StreamGenerator::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 50 · prototype

```
bool webrtc::StreamGenerator::NextPacket(VCMPacket * packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015810"></a>

## webrtc::StreamGenerator::NextSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 52 · prototype

```
uint16_t webrtc::StreamGenerator::NextSequenceNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015811"></a>

## webrtc::StreamGenerator::PacketsRemaining

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 54 · prototype

```
int webrtc::StreamGenerator::PacketsRemaining() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015812"></a>

## webrtc::StreamGenerator::GeneratePacket

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 57 · prototype

```
VCMPacket webrtc::StreamGenerator::GeneratePacket(uint16_t sequence_number,uint32_t timestamp,unsigned int size,bool first_packet,bool marker_bit,VideoFrameType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015813"></a>

## webrtc::StreamGenerator::GetPacketIterator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/test/stream_generator.h, строка 64 · prototype

```
std::list<VCMPacket>::iterator webrtc::StreamGenerator::GetPacketIterator(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015814"></a>

## webrtc::CodecTimer::CodecTimer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/codec_timer.h, строка 22 · prototype

```
webrtc::CodecTimer::CodecTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015815"></a>

## webrtc::CodecTimer::~CodecTimer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/codec_timer.h, строка 23 · prototype

```
webrtc::CodecTimer::~CodecTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015816"></a>

## webrtc::CodecTimer::AddTiming

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/codec_timer.h, строка 26 · prototype

```
void webrtc::CodecTimer::AddTiming(int64_t new_decode_time_ms,int64_t now_ms)
```

Комментарий исходника

```
Add a new decode time to the filter.
```

<a id="sym-2015817"></a>

## webrtc::CodecTimer::RequiredDecodeTimeMs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/codec_timer.h, строка 30 · prototype

```
int64_t webrtc::CodecTimer::RequiredDecodeTimeMs() const
```

Комментарий исходника

```
Get the required decode time in ms. It is the 95th percentile observed
decode time within a time window.
```

<a id="sym-2015818"></a>

## webrtc::CodecTimer::Sample::Sample

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/codec_timer.h, строка 34 · prototype

```
webrtc::CodecTimer::Sample::Sample(int64_t decode_time_ms,int64_t sample_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015819"></a>

## webrtc::FrameDelayVariationKalmanFilter::FrameDelayVariationKalmanFilter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/frame_delay_variation_kalman_filter.h, строка 56 · prototype

```
webrtc::FrameDelayVariationKalmanFilter::FrameDelayVariationKalmanFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015820"></a>

## webrtc::FrameDelayVariationKalmanFilter::~FrameDelayVariationKalmanFilter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/frame_delay_variation_kalman_filter.h, строка 57 · prototype

```
webrtc::FrameDelayVariationKalmanFilter::~FrameDelayVariationKalmanFilter()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015821"></a>

## webrtc::FrameDelayVariationKalmanFilter::PredictAndUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/frame_delay_variation_kalman_filter.h, строка 79 · prototype

```
void webrtc::FrameDelayVariationKalmanFilter::PredictAndUpdate(double frame_delay_variation_ms,double frame_size_variation_bytes,double max_frame_size_bytes,double var_noise)
```

Комментарий исходника

```
Predicts and updates the filter, given a new pair of frame delay variation
and frame size variation.

Inputs:
`frame_delay_variation_ms`:
Frame delay variation as calculated by the `InterFrameDelay` estimator.

`frame_size_variation_bytes`:
Frame size variation, i.e., the current frame size minus the previous
frame size (in bytes). Note that this quantity may be negative.

`max_frame_size_bytes`:
Filtered largest frame size received since the last reset.

`var_noise`:
Variance of the estimated random jitter.

TODO(bugs.webrtc.org/14381): For now use doubles as input parameters as
units defined in api/units have insufficient underlying precision for
jitter estimation.
```

<a id="sym-2015822"></a>

## webrtc::FrameDelayVariationKalmanFilter::GetFrameDelayVariationEstimateSizeBased

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/frame_delay_variation_kalman_filter.h, строка 86 · prototype

```
double webrtc::FrameDelayVariationKalmanFilter::GetFrameDelayVariationEstimateSizeBased(double frame_size_variation_bytes) const
```

Комментарий исходника

```
Given a frame size variation, returns the estimated frame delay variation
explained by the link bandwidth alone.
```

<a id="sym-2015823"></a>

## webrtc::FrameDelayVariationKalmanFilter::GetFrameDelayVariationEstimateTotal

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/frame_delay_variation_kalman_filter.h, строка 91 · prototype

```
double webrtc::FrameDelayVariationKalmanFilter::GetFrameDelayVariationEstimateTotal(double frame_size_variation_bytes) const
```

Комментарий исходника

```
Given a frame size variation, returns the estimated frame delay variation
explained by both link bandwidth and link queuing delay buildup.
```

<a id="sym-2015824"></a>

## webrtc::InterFrameDelay::InterFrameDelay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/inter_frame_delay.h, строка 25 · prototype

```
webrtc::InterFrameDelay::InterFrameDelay()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015825"></a>

## webrtc::InterFrameDelay::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/inter_frame_delay.h, строка 28 · prototype

```
void webrtc::InterFrameDelay::Reset()
```

Комментарий исходника

```
Resets the estimate. Zeros are given as parameters.
```

<a id="sym-2015826"></a>

## webrtc::InterFrameDelay::CalculateDelay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/inter_frame_delay.h, строка 32 · prototype

```
absl::optional<TimeDelta> webrtc::InterFrameDelay::CalculateDelay(uint32_t rtp_timestamp,Timestamp now)
```

Комментарий исходника

```
Calculates the delay of a frame with the given timestamp.
This method is called when the frame is complete.
```

<a id="sym-2015827"></a>

## webrtc::JitterEstimator::Config::ParseAndValidate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 43 · prototype

```
Config webrtc::JitterEstimator::Config::ParseAndValidate(absl::string_view field_trial)
```

Комментарий исходника

```
Parses a field trial string and validates the values.
```

<a id="sym-2015828"></a>

## webrtc::JitterEstimator::Config::Parser

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 45 · function

```
std::unique_ptr<StructParametersParser> webrtc::JitterEstimator::Config::Parser()
```

Возвращает результат StructParametersParser::Create с аргументами  "avg_frame_size_median", &avg_frame_size_median, "max_frame_size_percentile", &max_frame_size_percentile, "frame_size_window", &frame_size_window, "num_stddev_delay_clamp", &num_stddev_delay_clamp, "num_stddev_delay_outlier", &num_stddev_delay_outlier, "num_stddev_size_outlier", &num_stddev_size_outlier, "congestion_rejection_factor", &congestion_rejection_factor, "estimate_noise_when_congested", &estimate_noise_when_congested. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–57

```
47 Возвращает StructParametersParser::Create( "avg_frame_size_median", &avg_frame_size_median, "max_frame_size_percentile", &max_frame_size_percentile, "frame_size_window", &frame_size_window, "num_stddev_delay_clamp", &num_stddev_delay_clamp, "num_stddev_delay_outlier", &num_stddev_delay_outlier, "num_stddev_size_outlier", &num_stddev_size_outlier, "congestion_rejection_factor", &congestion_rejection_factor, "estimate_noise_when_congested", &estimate_noise_when_congested)
```

<a id="sym-2015829"></a>

## webrtc::JitterEstimator::Config::MaxFrameSizePercentileEnabled

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 59 · function

```
bool webrtc::JitterEstimator::Config::MaxFrameSizePercentileEnabled() const
```

Возвращает результат max_frame_size_percentile.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает max_frame_size_percentile.has_value()
```

<a id="sym-2015830"></a>

## webrtc::JitterEstimator::JitterEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 108 · prototype

```
webrtc::JitterEstimator::JitterEstimator(Clock * clock,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015831"></a>

## webrtc::JitterEstimator::JitterEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 109 · prototype

```
webrtc::JitterEstimator::JitterEstimator(const JitterEstimator &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015832"></a>

## webrtc::JitterEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 110 · prototype

```
JitterEstimator & webrtc::JitterEstimator::operator =(const JitterEstimator &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015833"></a>

## webrtc::JitterEstimator::~JitterEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 111 · prototype

```
webrtc::JitterEstimator::~JitterEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015834"></a>

## webrtc::JitterEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 114 · prototype

```
void webrtc::JitterEstimator::Reset()
```

Комментарий исходника

```
Resets the estimate to the initial state.
```

<a id="sym-2015835"></a>

## webrtc::JitterEstimator::UpdateEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 121 · prototype

```
void webrtc::JitterEstimator::UpdateEstimate(TimeDelta frame_delay,DataSize frame_size)
```

Комментарий исходника

```
Updates the jitter estimate with the new data.

Input:
- frame_delay      : Delay-delta calculated by UTILDelayEstimate.
- frame_size       : Frame size of the current frame.
```

<a id="sym-2015836"></a>

## webrtc::JitterEstimator::GetJitterEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 130 · prototype

```
TimeDelta webrtc::JitterEstimator::GetJitterEstimate(double rtt_multiplier,absl::optional<TimeDelta> rtt_mult_add_cap)
```

Комментарий исходника

```
Returns the current jitter estimate and adds an RTT dependent term in cases
of retransmission.
Input:
- rtt_multiplier   : RTT param multiplier (when applicable).
- rtt_mult_add_cap : Multiplier cap from the RTTMultExperiment.

Return value              : Jitter estimate.
```

<a id="sym-2015837"></a>

## webrtc::JitterEstimator::FrameNacked

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 134 · prototype

```
void webrtc::JitterEstimator::FrameNacked()
```

Комментарий исходника

```
Updates the nack counter.
```

<a id="sym-2015838"></a>

## webrtc::JitterEstimator::UpdateRtt

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 140 · prototype

```
void webrtc::JitterEstimator::UpdateRtt(TimeDelta rtt)
```

Комментарий исходника

```
Updates the RTT filter.

Input:
- rtt          : Round trip time.
```

<a id="sym-2015839"></a>

## webrtc::JitterEstimator::GetConfigForTest

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 143 · prototype

```
Config webrtc::JitterEstimator::GetConfigForTest() const
```

Комментарий исходника

```
Returns the configuration. Only to be used by unit tests.
```

<a id="sym-2015840"></a>

## webrtc::JitterEstimator::EstimateRandomJitter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 151 · prototype

```
void webrtc::JitterEstimator::EstimateRandomJitter(double d_dT)
```

Комментарий исходника

```
Updates the random jitter estimate, i.e. the variance of the time
deviations from the line given by the Kalman filter.

Input:
- d_dT              : The deviation from the kalman estimate.
```

<a id="sym-2015841"></a>

## webrtc::JitterEstimator::NoiseThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 153 · prototype

```
double webrtc::JitterEstimator::NoiseThreshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015842"></a>

## webrtc::JitterEstimator::CalculateEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 158 · prototype

```
TimeDelta webrtc::JitterEstimator::CalculateEstimate()
```

Комментарий исходника

```
Calculates the current jitter estimate.

Return value                 : The current jitter estimate.
```

<a id="sym-2015843"></a>

## webrtc::JitterEstimator::PostProcessEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 161 · prototype

```
void webrtc::JitterEstimator::PostProcessEstimate()
```

Комментарий исходника

```
Post process the calculated estimate.
```

<a id="sym-2015844"></a>

## webrtc::JitterEstimator::GetFrameRate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/jitter_estimator.h, строка 164 · prototype

```
Frequency webrtc::JitterEstimator::GetFrameRate() const
```

Комментарий исходника

```
Returns the estimated incoming frame rate.
```

<a id="sym-2015845"></a>

## webrtc::RttFilter::RttFilter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/rtt_filter.h, строка 23 · prototype

```
webrtc::RttFilter::RttFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015846"></a>

## webrtc::RttFilter::RttFilter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/rtt_filter.h, строка 24 · prototype

```
webrtc::RttFilter::RttFilter(const RttFilter &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015847"></a>

## webrtc::RttFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/rtt_filter.h, строка 25 · prototype

```
RttFilter & webrtc::RttFilter::operator =(const RttFilter &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015848"></a>

## webrtc::RttFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/rtt_filter.h, строка 28 · prototype

```
void webrtc::RttFilter::Reset()
```

Комментарий исходника

```
Resets the filter.
```

<a id="sym-2015849"></a>

## webrtc::RttFilter::Update

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/rtt_filter.h, строка 30 · prototype

```
void webrtc::RttFilter::Update(TimeDelta rtt)
```

Комментарий исходника

```
Updates the filter with a new sample.
```

<a id="sym-2015850"></a>

## webrtc::RttFilter::Rtt

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/rtt_filter.h, строка 32 · prototype

```
TimeDelta webrtc::RttFilter::Rtt() const
```

Комментарий исходника

```
A getter function for the current RTT level.
```

<a id="sym-2015851"></a>

## webrtc::RttFilter::JumpDetection

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/rtt_filter.h, строка 45 · prototype

```
bool webrtc::RttFilter::JumpDetection(TimeDelta rtt)
```

Комментарий исходника

```
Detects RTT jumps by comparing the difference between
samples and average to the standard deviation.
Returns true if the long time statistics should be updated
and false otherwise
```

<a id="sym-2015852"></a>

## webrtc::RttFilter::DriftDetection

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/rtt_filter.h, строка 51 · prototype

```
bool webrtc::RttFilter::DriftDetection(TimeDelta rtt)
```

Комментарий исходника

```
Detects RTT drifts by comparing the difference between
max and average to the standard deviation.
Returns true if the long time statistics should be updated
and false otherwise
```

<a id="sym-2015853"></a>

## webrtc::RttFilter::ShortRttFilter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/rtt_filter.h, строка 54 · prototype

```
void webrtc::RttFilter::ShortRttFilter(const BufferList & buf)
```

Комментарий исходника

```
Computes the short time average and maximum of the vector buf.
```

<a id="sym-2015854"></a>

## webrtc::TimestampExtrapolator::TimestampExtrapolator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timestamp_extrapolator.h, строка 25 · prototype

```
webrtc::TimestampExtrapolator::TimestampExtrapolator(Timestamp start)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015855"></a>

## webrtc::TimestampExtrapolator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timestamp_extrapolator.h, строка 26 · prototype

```
void webrtc::TimestampExtrapolator::Update(Timestamp now,uint32_t ts90khz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015856"></a>

## webrtc::TimestampExtrapolator::ExtrapolateLocalTime

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timestamp_extrapolator.h, строка 27 · prototype

```
absl::optional<Timestamp> webrtc::TimestampExtrapolator::ExtrapolateLocalTime(uint32_t timestamp90khz) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015857"></a>

## webrtc::TimestampExtrapolator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timestamp_extrapolator.h, строка 28 · prototype

```
void webrtc::TimestampExtrapolator::Reset(Timestamp start)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015858"></a>

## webrtc::TimestampExtrapolator::CheckForWrapArounds

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timestamp_extrapolator.h, строка 31 · prototype

```
void webrtc::TimestampExtrapolator::CheckForWrapArounds(uint32_t ts90khz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015859"></a>

## webrtc::TimestampExtrapolator::DelayChangeDetection

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timestamp_extrapolator.h, строка 32 · prototype

```
bool webrtc::TimestampExtrapolator::DelayChangeDetection(double error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015860"></a>

## webrtc::VCMTiming::VCMTiming

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 35 · prototype

```
webrtc::VCMTiming::VCMTiming(Clock * clock,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015861"></a>

## webrtc::VCMTiming::~VCMTiming

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 36 · prototype

```
webrtc::VCMTiming::~VCMTiming()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2015862"></a>

## webrtc::VCMTiming::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 39 · prototype

```
void webrtc::VCMTiming::Reset()
```

Комментарий исходника

```
Resets the timing to the initial state.
```

<a id="sym-2015863"></a>

## webrtc::VCMTiming::set_render_delay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 42 · prototype

```
void webrtc::VCMTiming::set_render_delay(TimeDelta render_delay)
```

Комментарий исходника

```
Set the amount of time needed to render an image. Defaults to 10 ms.
```

<a id="sym-2015864"></a>

## webrtc::VCMTiming::SetJitterDelay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 46 · prototype

```
void webrtc::VCMTiming::SetJitterDelay(TimeDelta required_delay)
```

Комментарий исходника

```
Set the minimum time the video must be delayed on the receiver to
get the desired jitter buffer level.
```

<a id="sym-2015865"></a>

## webrtc::VCMTiming::min_playout_delay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 49 · prototype

```
TimeDelta webrtc::VCMTiming::min_playout_delay() const
```

Комментарий исходника

```
Set/get the minimum playout delay from capture to render.
```

<a id="sym-2015866"></a>

## webrtc::VCMTiming::set_min_playout_delay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 50 · prototype

```
void webrtc::VCMTiming::set_min_playout_delay(TimeDelta min_playout_delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015867"></a>

## webrtc::VCMTiming::set_max_playout_delay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 53 · prototype

```
void webrtc::VCMTiming::set_max_playout_delay(TimeDelta max_playout_delay)
```

Комментарий исходника

```
Set/get the maximum playout delay from capture to render in ms.
```

<a id="sym-2015868"></a>

## webrtc::VCMTiming::UpdateCurrentDelay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 58 · prototype

```
void webrtc::VCMTiming::UpdateCurrentDelay(uint32_t frame_timestamp)
```

Комментарий исходника

```
Increases or decreases the current delay to get closer to the target delay.
Calculates how long it has been since the previous call to this function,
and increases/decreases the delay in proportion to the time difference.
```

<a id="sym-2015869"></a>

## webrtc::VCMTiming::UpdateCurrentDelay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 64 · prototype

```
void webrtc::VCMTiming::UpdateCurrentDelay(Timestamp render_time,Timestamp actual_decode_time)
```

Комментарий исходника

```
Increases or decreases the current delay to get closer to the target delay.
Given the actual decode time in ms and the render time in ms for a frame,
this function calculates how late the frame is and increases the delay
accordingly.
```

<a id="sym-2015870"></a>

## webrtc::VCMTiming::StopDecodeTimer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 68 · prototype

```
void webrtc::VCMTiming::StopDecodeTimer(TimeDelta decode_time,Timestamp now)
```

Комментарий исходника

```
Stops the decoder timer, should be called when the decoder returns a frame
or when the decoded frame callback is called.
```

<a id="sym-2015871"></a>

## webrtc::VCMTiming::IncomingTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 72 · prototype

```
void webrtc::VCMTiming::IncomingTimestamp(uint32_t rtp_timestamp,Timestamp last_packet_time)
```

Комментарий исходника

```
Used to report that a frame is passed to decoding. Updates the timestamp
filter which is used to map between timestamps and receiver system time.
```

<a id="sym-2015872"></a>

## webrtc::VCMTiming::RenderTime

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 78 · prototype

```
Timestamp webrtc::VCMTiming::RenderTime(uint32_t frame_timestamp,Timestamp now) const
```

Комментарий исходника

```
Returns the receiver system time when the frame with timestamp
`frame_timestamp` should be rendered, assuming that the system time
currently is `now`.
```

<a id="sym-2015873"></a>

## webrtc::VCMTiming::MaxWaitingTime

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 87 · prototype

```
TimeDelta webrtc::VCMTiming::MaxWaitingTime(Timestamp render_time,Timestamp now,bool too_many_frames_queued) const
```

Комментарий исходника

```
Returns the maximum time in ms that we can wait for a frame to become
complete before we must pass it to the decoder. render_time==0 indicates
that the frames should be processed as quickly as possible, with possibly
only a small delay added to make sure that the decoder is not overloaded.
In this case, the parameter too_many_frames_queued is used to signal that
the decode queue is full and that the frame should be decoded as soon as
possible.
```

<a id="sym-2015874"></a>

## webrtc::VCMTiming::TargetVideoDelay

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 93 · prototype

```
TimeDelta webrtc::VCMTiming::TargetVideoDelay() const
```

Комментарий исходника

```
Returns the current target delay which is required delay + decode time +
render delay.
```

<a id="sym-2015875"></a>

## webrtc::VCMTiming::GetTimings

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 107 · prototype

```
VideoDelayTimings webrtc::VCMTiming::GetTimings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015876"></a>

## webrtc::VCMTiming::SetTimingFrameInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 109 · prototype

```
void webrtc::VCMTiming::SetTimingFrameInfo(const TimingFrameInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015877"></a>

## webrtc::VCMTiming::GetTimingFrameInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 110 · prototype

```
absl::optional<TimingFrameInfo> webrtc::VCMTiming::GetTimingFrameInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015878"></a>

## webrtc::VCMTiming::SetMaxCompositionDelayInFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 112 · prototype

```
void webrtc::VCMTiming::SetMaxCompositionDelayInFrames(absl::optional<int> max_composition_delay_in_frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015879"></a>

## webrtc::VCMTiming::RenderParameters

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 115 · prototype

```
VideoFrame::RenderParameters webrtc::VCMTiming::RenderParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015880"></a>

## webrtc::VCMTiming::SetLastDecodeScheduledTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 118 · prototype

```
void webrtc::VCMTiming::SetLastDecodeScheduledTimestamp(Timestamp last_decode_scheduled)
```

Комментарий исходника

```
Updates the last time a frame was scheduled for decoding.
```

<a id="sym-2015881"></a>

## webrtc::VCMTiming::RequiredDecodeTime

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 121 · prototype

```
TimeDelta webrtc::VCMTiming::RequiredDecodeTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015882"></a>

## webrtc::VCMTiming::RenderTimeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 122 · prototype

```
Timestamp webrtc::VCMTiming::RenderTimeInternal(uint32_t frame_timestamp,Timestamp now) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015883"></a>

## webrtc::VCMTiming::TargetDelayInternal

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 124 · prototype

```
TimeDelta webrtc::VCMTiming::TargetDelayInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015884"></a>

## webrtc::VCMTiming::UseLowLatencyRendering

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 125 · prototype

```
bool webrtc::VCMTiming::UseLowLatencyRendering() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015885"></a>

## webrtc::VCMTiming::RTC_PT_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 131 · prototype

```
const std::unique_ptr<TimestampExtrapolator> ts_extrapolator_ webrtc::VCMTiming::RTC_PT_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1754)

<a id="sym-2015886"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 132 · prototype

```
std::unique_ptr<CodecTimer> codec_timer_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015887"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 134 · prototype

```
TimeDelta render_delay_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015888"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 140 · prototype

```
TimeDelta min_playout_delay_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Best-effort playout delay range for frames from capture to render.
The receiver tries to keep the delay between `min_playout_delay_ms_`
and `max_playout_delay_ms_` taking the network jitter into account.
A special case is where min_playout_delay_ms_ = max_playout_delay_ms_ = 0,
in which case the receiver tries to play the frames as they arrive.
```

<a id="sym-2015889"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 141 · prototype

```
TimeDelta max_playout_delay_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015890"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 142 · prototype

```
TimeDelta jitter_delay_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015891"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 143 · prototype

```
TimeDelta current_delay_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015892"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 144 · prototype

```
uint32_t prev_frame_timestamp_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015893"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 145 · prototype

```
absl::optional<TimingFrameInfo> timing_frame_info_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015894"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 146 · prototype

```
size_t num_decoded_frames_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015895"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 147 · prototype

```
absl::optional<int> max_composition_delay_in_frames_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015896"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 152 · prototype

```
FieldTrialParameter<TimeDelta> zero_playout_delay_min_pacing_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015897"></a>

## webrtc::VCMTiming::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/timing/timing.h, строка 156 · prototype

```
Timestamp last_decode_scheduled_ webrtc::VCMTiming::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Timestamp at which the last frame was scheduled to be sent to the decoder.
Used only when the RTP header extension playout delay is set to min=0 ms
which is indicated by a render time set to 0.
```

<a id="sym-2015898"></a>

## webrtc::BandwidthQualityScalerUsageHandlerInterface::~BandwidthQualityScalerUsageHandlerInterface

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/bandwidth_quality_scaler.h, строка 36 · prototype

```
webrtc::BandwidthQualityScalerUsageHandlerInterface::~BandwidthQualityScalerUsageHandlerInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015899"></a>

## webrtc::BandwidthQualityScalerUsageHandlerInterface::OnReportUsageBandwidthHigh

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/bandwidth_quality_scaler.h, строка 38 · prototype

```
void webrtc::BandwidthQualityScalerUsageHandlerInterface::OnReportUsageBandwidthHigh()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015900"></a>

## webrtc::BandwidthQualityScalerUsageHandlerInterface::OnReportUsageBandwidthLow

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/bandwidth_quality_scaler.h, строка 39 · prototype

```
void webrtc::BandwidthQualityScalerUsageHandlerInterface::OnReportUsageBandwidthLow()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015901"></a>

## webrtc::BandwidthQualityScaler::BandwidthQualityScaler

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/bandwidth_quality_scaler.h, строка 49 · prototype

```
webrtc::BandwidthQualityScaler::BandwidthQualityScaler(BandwidthQualityScalerUsageHandlerInterface * handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015902"></a>

## webrtc::BandwidthQualityScaler::~BandwidthQualityScaler

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/bandwidth_quality_scaler.h, строка 51 · prototype

```
webrtc::BandwidthQualityScaler::~BandwidthQualityScaler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015903"></a>

## webrtc::BandwidthQualityScaler::ReportEncodeInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/bandwidth_quality_scaler.h, строка 53 · prototype

```
void webrtc::BandwidthQualityScaler::ReportEncodeInfo(int frame_size_bytes,int64_t time_sent_in_ms,uint32_t encoded_width,uint32_t encoded_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015904"></a>

## webrtc::BandwidthQualityScaler::SetResolutionBitrateLimits

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/bandwidth_quality_scaler.h, строка 61 · prototype

```
void webrtc::BandwidthQualityScaler::SetResolutionBitrateLimits(const std::vector<VideoEncoder::ResolutionBitrateLimits> & resolution_bitrate_limits)
```

Комментарий исходника

```
We prioritise to using the |resolution_bitrate_limits| provided by the
current decoder. If not provided, we will use the default data by
GetDefaultResolutionBitrateLimits().
```

<a id="sym-2015905"></a>

## webrtc::BandwidthQualityScaler::StartCheckForBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/bandwidth_quality_scaler.h, строка 77 · prototype

```
void webrtc::BandwidthQualityScaler::StartCheckForBitrate()
```

Комментарий исходника

```
We will periodically check encode bitrate, this function will make
resolution up or down decisions and report the decision to the adapter.
```

<a id="sym-2015906"></a>

## webrtc::BandwidthQualityScaler::CheckBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/bandwidth_quality_scaler.h, строка 78 · prototype

```
CheckBitrateResult webrtc::BandwidthQualityScaler::CheckBitrate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015907"></a>

## webrtc::video_coding::DecodedFramesHistory::DecodedFramesHistory

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/decoded_frames_history.h, строка 28 · prototype

```
webrtc::video_coding::DecodedFramesHistory::DecodedFramesHistory(size_t window_size)
```

Комментарий исходника

```
window_size - how much frames back to the past are actually remembered.
```

<a id="sym-2015908"></a>

## webrtc::video_coding::DecodedFramesHistory::~DecodedFramesHistory

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/decoded_frames_history.h, строка 29 · prototype

```
webrtc::video_coding::DecodedFramesHistory::~DecodedFramesHistory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015909"></a>

## webrtc::video_coding::DecodedFramesHistory::InsertDecoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/decoded_frames_history.h, строка 31 · prototype

```
void webrtc::video_coding::DecodedFramesHistory::InsertDecoded(int64_t frame_id,uint32_t timestamp)
```

Комментарий исходника

```
Called for each decoded frame. Assumes frame id's are non-decreasing.
```

<a id="sym-2015910"></a>

## webrtc::video_coding::DecodedFramesHistory::WasDecoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/decoded_frames_history.h, строка 34 · prototype

```
bool webrtc::video_coding::DecodedFramesHistory::WasDecoded(int64_t frame_id) const
```

Комментарий исходника

```
Query if the following (frame_id, spatial_id) pair was inserted before.
Should be at most less by window_size-1 than the last inserted frame id.
```

<a id="sym-2015911"></a>

## webrtc::video_coding::DecodedFramesHistory::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/decoded_frames_history.h, строка 36 · prototype

```
void webrtc::video_coding::DecodedFramesHistory::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015912"></a>

## webrtc::video_coding::DecodedFramesHistory::GetLastDecodedFrameId

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/decoded_frames_history.h, строка 38 · prototype

```
absl::optional<int64_t> webrtc::video_coding::DecodedFramesHistory::GetLastDecodedFrameId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015913"></a>

## webrtc::video_coding::DecodedFramesHistory::GetLastDecodedFrameTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/decoded_frames_history.h, строка 39 · prototype

```
absl::optional<uint32_t> webrtc::video_coding::DecodedFramesHistory::GetLastDecodedFrameTimestamp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015914"></a>

## webrtc::video_coding::DecodedFramesHistory::FrameIdToIndex

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/decoded_frames_history.h, строка 42 · prototype

```
int webrtc::video_coding::DecodedFramesHistory::FrameIdToIndex(int64_t frame_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015915"></a>

## webrtc::FrameDropper::FrameDropper

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/frame_dropper.h, строка 26 · prototype

```
webrtc::FrameDropper::FrameDropper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015916"></a>

## webrtc::FrameDropper::~FrameDropper

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/frame_dropper.h, строка 27 · prototype

```
webrtc::FrameDropper::~FrameDropper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015917"></a>

## webrtc::FrameDropper::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/frame_dropper.h, строка 30 · prototype

```
void webrtc::FrameDropper::Reset()
```

Комментарий исходника

```
Resets the FrameDropper to its initial state.
```

<a id="sym-2015918"></a>

## webrtc::FrameDropper::Enable

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/frame_dropper.h, строка 32 · prototype

```
void webrtc::FrameDropper::Enable(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015919"></a>

## webrtc::FrameDropper::DropFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/frame_dropper.h, строка 38 · prototype

```
bool webrtc::FrameDropper::DropFrame()
```

Комментарий исходника

```
Answers the question if it's time to drop a frame if we want to reach a
given frame rate. Must be called for every frame.

Return value     : True if we should drop the current frame.
```

<a id="sym-2015920"></a>

## webrtc::FrameDropper::Fill

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/frame_dropper.h, строка 48 · prototype

```
void webrtc::FrameDropper::Fill(size_t framesize_bytes,bool delta_frame)
```

Комментарий исходника

```
Updates the FrameDropper with the size of the latest encoded frame.
The FrameDropper calculates a new drop ratio (can be seen as the
probability to drop a frame) and updates its internal statistics.

Input:
- framesize_bytes    : The size of the latest frame returned
from the encoder.
- delta_frame        : True if the encoder returned a delta frame.
```

<a id="sym-2015921"></a>

## webrtc::FrameDropper::Leak

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/frame_dropper.h, строка 50 · prototype

```
void webrtc::FrameDropper::Leak(uint32_t input_framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015922"></a>

## webrtc::FrameDropper::SetRates

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/frame_dropper.h, строка 56 · prototype

```
void webrtc::FrameDropper::SetRates(float bitrate,float incoming_frame_rate)
```

Комментарий исходника

```
Sets the target bit rate and the frame rate produced by the camera.

Input:
- bitrate       : The target bit rate.
```

<a id="sym-2015923"></a>

## webrtc::FrameDropper::UpdateRatio

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/frame_dropper.h, строка 59 · prototype

```
void webrtc::FrameDropper::UpdateRatio()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015924"></a>

## webrtc::FrameDropper::CapAccumulator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/frame_dropper.h, строка 60 · prototype

```
void webrtc::FrameDropper::CapAccumulator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015925"></a>

## webrtc::FramerateControllerDeprecated::FramerateControllerDeprecated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/framerate_controller_deprecated.h, строка 24 · prototype

```
webrtc::FramerateControllerDeprecated::FramerateControllerDeprecated(float target_framerate_fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015926"></a>

## webrtc::FramerateControllerDeprecated::SetTargetRate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/framerate_controller_deprecated.h, строка 26 · prototype

```
void webrtc::FramerateControllerDeprecated::SetTargetRate(float target_framerate_fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015927"></a>

## webrtc::FramerateControllerDeprecated::GetTargetRate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/framerate_controller_deprecated.h, строка 27 · prototype

```
float webrtc::FramerateControllerDeprecated::GetTargetRate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015928"></a>

## webrtc::FramerateControllerDeprecated::DropFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/framerate_controller_deprecated.h, строка 30 · prototype

```
bool webrtc::FramerateControllerDeprecated::DropFrame(uint32_t timestamp_ms) const
```

Комментарий исходника

```
Advices user to drop next frame in order to reach target framerate.
```

<a id="sym-2015929"></a>

## webrtc::FramerateControllerDeprecated::AddFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/framerate_controller_deprecated.h, строка 32 · prototype

```
void webrtc::FramerateControllerDeprecated::AddFrame(uint32_t timestamp_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015930"></a>

## webrtc::FramerateControllerDeprecated::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/framerate_controller_deprecated.h, строка 34 · prototype

```
void webrtc::FramerateControllerDeprecated::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015931"></a>

## webrtc::FramerateControllerDeprecated::Rate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/framerate_controller_deprecated.h, строка 37 · prototype

```
absl::optional<float> webrtc::FramerateControllerDeprecated::Rate(uint32_t timestamp_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015932"></a>

## webrtc::IvfFileReader::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 27 · prototype

```
std::unique_ptr<IvfFileReader> webrtc::IvfFileReader::Create(FileWrapper file)
```

Комментарий исходника

```
Creates IvfFileReader. Returns nullptr if error acquired.
```

<a id="sym-2015933"></a>

## webrtc::IvfFileReader::~IvfFileReader

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 28 · prototype

```
webrtc::IvfFileReader::~IvfFileReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015934"></a>

## webrtc::IvfFileReader::IvfFileReader

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 30 · prototype

```
webrtc::IvfFileReader::IvfFileReader(const IvfFileReader &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015935"></a>

## webrtc::IvfFileReader::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 31 · prototype

```
IvfFileReader & webrtc::IvfFileReader::operator =(const IvfFileReader &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015936"></a>

## webrtc::IvfFileReader::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 34 · prototype

```
bool webrtc::IvfFileReader::Reset()
```

Комментарий исходника

```
Reinitializes reader. Returns false if any error acquired.
```

<a id="sym-2015937"></a>

## webrtc::IvfFileReader::GetVideoCodecType

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 38 · function

```
VideoCodecType webrtc::IvfFileReader::GetVideoCodecType() const
```

AST · строки 38–38

```
38 Возвращает codec_type_
```

<a id="sym-2015938"></a>

## webrtc::IvfFileReader::GetFramesCount

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 40 · function

```
size_t webrtc::IvfFileReader::GetFramesCount() const
```

AST · строки 40–40

```
40 Возвращает num_frames_
```

<a id="sym-2015939"></a>

## webrtc::IvfFileReader::NextFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 44 · prototype

```
absl::optional<EncodedImage> webrtc::IvfFileReader::NextFrame()
```

Комментарий исходника

```
Returns next frame or absl::nullopt if any error acquired. Always returns
absl::nullopt after first error was spotted.
```

<a id="sym-2015940"></a>

## webrtc::IvfFileReader::HasMoreFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 45 · function

```
bool webrtc::IvfFileReader::HasMoreFrames() const
```

Результат определяет оператор < для левого операнда num_read_frames_ и правого операнда num_frames_.

AST · строки 45–45

```
45 Возвращает num_read_frames_ < num_frames_
```

<a id="sym-2015941"></a>

## webrtc::IvfFileReader::HasError

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 46 · function

```
bool webrtc::IvfFileReader::HasError() const
```

AST · строки 46–46

```
46 Возвращает has_error_
```

<a id="sym-2015942"></a>

## webrtc::IvfFileReader::GetFrameWidth

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 48 · function

```
uint16_t webrtc::IvfFileReader::GetFrameWidth() const
```

AST · строки 48–48

```
48 Возвращает width_
```

<a id="sym-2015943"></a>

## webrtc::IvfFileReader::GetFrameHeight

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 49 · function

```
uint16_t webrtc::IvfFileReader::GetFrameHeight() const
```

AST · строки 49–49

```
49 Возвращает height_
```

<a id="sym-2015944"></a>

## webrtc::IvfFileReader::Close

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 51 · prototype

```
bool webrtc::IvfFileReader::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015945"></a>

## webrtc::IvfFileReader::IvfFileReader

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 59 · function

```
webrtc::IvfFileReader::IvfFileReader(FileWrapper file)
```

AST · строки 59–59

```
59 Инициализирует — : file_(std::move(file))
59 Пустое тело функции.
```

<a id="sym-2015946"></a>

## webrtc::IvfFileReader::ParseCodecType

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 64 · prototype

```
absl::optional<VideoCodecType> webrtc::IvfFileReader::ParseCodecType(uint8_t * buffer,size_t start_pos)
```

Комментарий исходника

```
Parses codec type from specified position of the buffer. Codec type
contains kCodecTypeBytesCount bytes and caller has to ensure that buffer
won't overflow.
```

<a id="sym-2015947"></a>

## webrtc::IvfFileReader::ReadNextFrameHeader

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_reader.h, строка 66 · prototype

```
absl::optional<FrameHeader> webrtc::IvfFileReader::ReadNextFrameHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015948"></a>

## webrtc::IvfFileWriter::Wrap

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_writer.h, строка 32 · prototype

```
std::unique_ptr<IvfFileWriter> webrtc::IvfFileWriter::Wrap(FileWrapper file,size_t byte_limit)
```

Комментарий исходника

```
Takes ownership of the file, which will be closed either through
Close or ~IvfFileWriter. If writing a frame would take the file above the
`byte_limit` the file will be closed, the write (and all future writes)
will fail. A `byte_limit` of 0 is equivalent to no limit.
```

<a id="sym-2015949"></a>

## webrtc::IvfFileWriter::~IvfFileWriter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_writer.h, строка 34 · prototype

```
webrtc::IvfFileWriter::~IvfFileWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015950"></a>

## webrtc::IvfFileWriter::IvfFileWriter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_writer.h, строка 36 · prototype

```
webrtc::IvfFileWriter::IvfFileWriter(const IvfFileWriter &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015951"></a>

## webrtc::IvfFileWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_writer.h, строка 37 · prototype

```
IvfFileWriter & webrtc::IvfFileWriter::operator =(const IvfFileWriter &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015952"></a>

## webrtc::IvfFileWriter::WriteFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_writer.h, строка 39 · prototype

```
bool webrtc::IvfFileWriter::WriteFrame(const EncodedImage & encoded_image,VideoCodecType codec_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015953"></a>

## webrtc::IvfFileWriter::Close

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_writer.h, строка 40 · prototype

```
bool webrtc::IvfFileWriter::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015954"></a>

## webrtc::IvfFileWriter::IvfFileWriter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_writer.h, строка 43 · prototype

```
webrtc::IvfFileWriter::IvfFileWriter(FileWrapper file,size_t byte_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015955"></a>

## webrtc::IvfFileWriter::WriteHeader

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_writer.h, строка 45 · prototype

```
bool webrtc::IvfFileWriter::WriteHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015956"></a>

## webrtc::IvfFileWriter::InitFromFirstFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_writer.h, строка 46 · prototype

```
bool webrtc::IvfFileWriter::InitFromFirstFrame(const EncodedImage & encoded_image,VideoCodecType codec_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015957"></a>

## webrtc::IvfFileWriter::WriteOneSpatialLayer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/ivf_file_writer.h, строка 48 · prototype

```
bool webrtc::IvfFileWriter::WriteOneSpatialLayer(int64_t timestamp,const uint8_t * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015958"></a>

## webrtc::QpParser::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/qp_parser.h, строка 23 · prototype

```
absl::optional<uint32_t> webrtc::QpParser::Parse(VideoCodecType codec_type,size_t spatial_idx,const uint8_t * frame_data,size_t frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015959"></a>

## webrtc::QpParser::H264QpParser::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/qp_parser.h, строка 32 · prototype

```
absl::optional<uint32_t> webrtc::QpParser::H264QpParser::Parse(const uint8_t * frame_data,size_t frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015960"></a>

## webrtc::QpParser::H264QpParser::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/qp_parser.h, строка 37 · prototype

```
H264BitstreamParser bitstream_parser_ webrtc::QpParser::H264QpParser::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2015961"></a>

## webrtc::QualityScaler::QualityScaler

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 42 · prototype

```
webrtc::QualityScaler::QualityScaler(QualityScalerQpUsageHandlerInterface * handler,VideoEncoder::QpThresholds thresholds)
```

Комментарий исходника

```
Construct a QualityScaler with given `thresholds` and `handler`.
This starts the quality scaler periodically checking what the average QP
has been recently.
```

<a id="sym-2015962"></a>

## webrtc::QualityScaler::~QualityScaler

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 44 · prototype

```
webrtc::QualityScaler::~QualityScaler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015963"></a>

## webrtc::QualityScaler::ReportDroppedFrameByMediaOpt

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 46 · prototype

```
void webrtc::QualityScaler::ReportDroppedFrameByMediaOpt()
```

Комментарий исходника

```
Should be called each time a frame is dropped at encoding.
```

<a id="sym-2015964"></a>

## webrtc::QualityScaler::ReportDroppedFrameByEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 47 · prototype

```
void webrtc::QualityScaler::ReportDroppedFrameByEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015965"></a>

## webrtc::QualityScaler::ReportQp

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 49 · prototype

```
void webrtc::QualityScaler::ReportQp(int qp,int64_t time_sent_us)
```

Комментарий исходника

```
Inform the QualityScaler of the last seen QP.
```

<a id="sym-2015966"></a>

## webrtc::QualityScaler::SetQpThresholds

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 51 · prototype

```
void webrtc::QualityScaler::SetQpThresholds(VideoEncoder::QpThresholds thresholds)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015967"></a>

## webrtc::QualityScaler::QpFastFilterLow

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 52 · prototype

```
bool webrtc::QualityScaler::QpFastFilterLow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015968"></a>

## webrtc::QualityScaler::QualityScaler

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 56 · prototype

```
webrtc::QualityScaler::QualityScaler(QualityScalerQpUsageHandlerInterface * handler,VideoEncoder::QpThresholds thresholds,int64_t sampling_period_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015969"></a>

## webrtc::QualityScaler::StartNextCheckQpTask

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 76 · prototype

```
void webrtc::QualityScaler::StartNextCheckQpTask()
```

Комментарий исходника

```
Starts checking for QP in a delayed task. When the resulting CheckQpTask
completes, it will invoke this method again, ensuring that we always
periodically check for QP. See CheckQpTask for more details. We never run
more than one CheckQpTask at a time.
```

<a id="sym-2015970"></a>

## webrtc::QualityScaler::CheckQp

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 78 · prototype

```
CheckQpResult webrtc::QualityScaler::CheckQp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015971"></a>

## webrtc::QualityScaler::ClearSamples

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 79 · prototype

```
void webrtc::QualityScaler::ClearSamples()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015972"></a>

## webrtc::QualityScalerQpUsageHandlerInterface::~QualityScalerQpUsageHandlerInterface

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 112 · prototype

```
webrtc::QualityScalerQpUsageHandlerInterface::~QualityScalerQpUsageHandlerInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015973"></a>

## webrtc::QualityScalerQpUsageHandlerInterface::OnReportQpUsageHigh

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 114 · prototype

```
void webrtc::QualityScalerQpUsageHandlerInterface::OnReportQpUsageHigh()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015974"></a>

## webrtc::QualityScalerQpUsageHandlerInterface::OnReportQpUsageLow

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/quality_scaler.h, строка 115 · prototype

```
void webrtc::QualityScalerQpUsageHandlerInterface::OnReportQpUsageLow()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2015975"></a>

## webrtc::SimulcastRateAllocator::SimulcastRateAllocator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 29 · prototype

```
webrtc::SimulcastRateAllocator::SimulcastRateAllocator(const VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015976"></a>

## webrtc::SimulcastRateAllocator::SimulcastRateAllocator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 32 · prototype

```
webrtc::SimulcastRateAllocator::SimulcastRateAllocator(const SimulcastRateAllocator &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2015977"></a>

## webrtc::SimulcastRateAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 33 · prototype

```
SimulcastRateAllocator & webrtc::SimulcastRateAllocator::operator =(const SimulcastRateAllocator &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2015978"></a>

## webrtc::SimulcastRateAllocator::Allocate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 35 · prototype

```
VideoBitrateAllocation webrtc::SimulcastRateAllocator::Allocate(VideoBitrateAllocationParameters parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015979"></a>

## webrtc::SimulcastRateAllocator::GetCodec

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 37 · prototype

```
const VideoCodec & webrtc::SimulcastRateAllocator::GetCodec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015980"></a>

## webrtc::SimulcastRateAllocator::GetTemporalRateAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 39 · prototype

```
float webrtc::SimulcastRateAllocator::GetTemporalRateAllocation(int num_layers,int temporal_id,bool base_heavy_tl3_alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015981"></a>

## webrtc::SimulcastRateAllocator::SetLegacyConferenceMode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 43 · prototype

```
void webrtc::SimulcastRateAllocator::SetLegacyConferenceMode(bool mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015982"></a>

## webrtc::SimulcastRateAllocator::DistributeAllocationToSimulcastLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 46 · prototype

```
void webrtc::SimulcastRateAllocator::DistributeAllocationToSimulcastLayers(DataRate total_bitrate,DataRate stable_bitrate,VideoBitrateAllocation * allocated_bitrates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015983"></a>

## webrtc::SimulcastRateAllocator::DistributeAllocationToTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 50 · prototype

```
void webrtc::SimulcastRateAllocator::DistributeAllocationToTemporalLayers(VideoBitrateAllocation * allocated_bitrates) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015984"></a>

## webrtc::SimulcastRateAllocator::DefaultTemporalLayerAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 52 · prototype

```
std::vector<uint32_t> webrtc::SimulcastRateAllocator::DefaultTemporalLayerAllocation(int bitrate_kbps,int max_bitrate_kbps,int simulcast_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015985"></a>

## webrtc::SimulcastRateAllocator::ScreenshareTemporalLayerAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 55 · prototype

```
std::vector<uint32_t> webrtc::SimulcastRateAllocator::ScreenshareTemporalLayerAllocation(int bitrate_kbps,int max_bitrate_kbps,int simulcast_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015986"></a>

## webrtc::SimulcastRateAllocator::NumTemporalStreams

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_rate_allocator.h, строка 59 · prototype

```
int webrtc::SimulcastRateAllocator::NumTemporalStreams(size_t simulcast_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2015987"></a>

## webrtc::test::SimulcastTestFixtureImpl::SimulcastTestFixtureImpl

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 31 · prototype

```
webrtc::test::SimulcastTestFixtureImpl::SimulcastTestFixtureImpl(std::unique_ptr<VideoEncoderFactory> encoder_factory,std::unique_ptr<VideoDecoderFactory> decoder_factory,SdpVideoFormat video_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2015988"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestKeyFrameRequestsOnAllStreams

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 37 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestKeyFrameRequestsOnAllStreams()
```

Комментарий исходника

```
Implements SimulcastTestFixture.
```

<a id="sym-2015989"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestPaddingAllStreams

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 38 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestPaddingAllStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015990"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestPaddingTwoStreams

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 39 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestPaddingTwoStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015991"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestPaddingTwoStreamsOneMaxedOut

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 40 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestPaddingTwoStreamsOneMaxedOut()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015992"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestPaddingOneStream

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 41 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestPaddingOneStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015993"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestPaddingOneStreamTwoMaxedOut

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 42 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestPaddingOneStreamTwoMaxedOut()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015994"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestSendAllStreams

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 43 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestSendAllStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015995"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestDisablingStreams

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 44 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestDisablingStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015996"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestActiveStreams

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 45 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestActiveStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015997"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestSwitchingToOneStream

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 46 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestSwitchingToOneStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015998"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestSwitchingToOneOddStream

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 47 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestSwitchingToOneOddStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2015999"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestSwitchingToOneSmallStream

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 48 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestSwitchingToOneSmallStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2016000"></a>

## webrtc::test::SimulcastTestFixtureImpl::TestSpatioTemporalLayers333PatternEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/utility/simulcast_test_fixture_impl.h, строка 49 · prototype

```
void webrtc::test::SimulcastTestFixtureImpl::TestSpatioTemporalLayers333PatternEncoder()
```

Реализация для этой записи пока не установлена.

