# Записи 1986001–1987000

[По модулям](README.md) · [Предыдущий том](symbols-1986.md) · [Следующий том](symbols-1988.md)

<a id="sym-1986001"></a>

## webrtc::voe::ChannelReceiveInterface::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 132 · prototype

```
int webrtc::voe::ChannelReceiveInterface::GetBaseMinimumPlayoutDelayMs() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986002"></a>

## webrtc::voe::ChannelReceiveInterface::GetSyncInfo

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 135 · prototype

```
absl::optional<Syncable::Info> webrtc::voe::ChannelReceiveInterface::GetSyncInfo() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986003"></a>

## webrtc::voe::ChannelReceiveInterface::RegisterReceiverCongestionControlObjects

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 137 · prototype

```
void webrtc::voe::ChannelReceiveInterface::RegisterReceiverCongestionControlObjects(PacketRouter * packet_router)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986004"></a>

## webrtc::voe::ChannelReceiveInterface::ResetReceiverCongestionControlObjects

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 139 · prototype

```
void webrtc::voe::ChannelReceiveInterface::ResetReceiverCongestionControlObjects()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986005"></a>

## webrtc::voe::ChannelReceiveInterface::GetRTCPStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 141 · prototype

```
CallReceiveStatistics webrtc::voe::ChannelReceiveInterface::GetRTCPStatistics() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986006"></a>

## webrtc::voe::ChannelReceiveInterface::SetNACKStatus

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 142 · prototype

```
void webrtc::voe::ChannelReceiveInterface::SetNACKStatus(bool enable,int max_packets)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986007"></a>

## webrtc::voe::ChannelReceiveInterface::SetNonSenderRttMeasurement

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 143 · prototype

```
void webrtc::voe::ChannelReceiveInterface::SetNonSenderRttMeasurement(bool enabled)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986008"></a>

## webrtc::voe::ChannelReceiveInterface::GetAudioFrameWithInfo

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 145 · prototype

```
AudioMixer::Source::AudioFrameInfo webrtc::voe::ChannelReceiveInterface::GetAudioFrameWithInfo(int sample_rate_hz,AudioFrame * audio_frame)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986009"></a>

## webrtc::voe::ChannelReceiveInterface::PreferredSampleRate

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 149 · prototype

```
int webrtc::voe::ChannelReceiveInterface::PreferredSampleRate() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986010"></a>

## webrtc::voe::ChannelReceiveInterface::SetSourceTracker

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 153 · prototype

```
void webrtc::voe::ChannelReceiveInterface::SetSourceTracker(SourceTracker * source_tracker)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986011"></a>

## webrtc::voe::ChannelReceiveInterface::SetAssociatedSendChannel

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 157 · prototype

```
void webrtc::voe::ChannelReceiveInterface::SetAssociatedSendChannel(const ChannelSendInterface * channel)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986012"></a>

## webrtc::voe::ChannelReceiveInterface::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 162 · prototype

```
void webrtc::voe::ChannelReceiveInterface::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986013"></a>

## webrtc::voe::ChannelReceiveInterface::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 166 · prototype

```
void webrtc::voe::ChannelReceiveInterface::SetFrameDecryptor(rtc::scoped_refptr<webrtc::FrameDecryptorInterface> frame_decryptor)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986014"></a>

## webrtc::voe::ChannelReceiveInterface::OnLocalSsrcChange

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 169 · prototype

```
void webrtc::voe::ChannelReceiveInterface::OnLocalSsrcChange(uint32_t local_ssrc)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986015"></a>

## webrtc::voe::ChannelReceiveInterface::GetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 170 · prototype

```
uint32_t webrtc::voe::ChannelReceiveInterface::GetLocalSsrc() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986016"></a>

## webrtc::voe::CreateChannelReceive

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 173 · prototype

```
std::unique_ptr<ChannelReceiveInterface> webrtc::voe::CreateChannelReceive(Clock * clock,NetEqFactory * neteq_factory,AudioDeviceModule * audio_device_module,Transport * rtcp_send_transport,RtcEventLog * rtc_event_log,uint32_t local_ssrc,uint32_t remote_ssrc,size_t jitter_buffer_max_packets,bool jitter_buffer_fast_playout,int jitter_buffer_min_delay_ms,bool enable_non_sender_rtt,rtc::scoped_refptr<AudioDecoderFactory> decoder_factory,absl::optional<AudioCodecPairId> codec_pair_id,rtc::scoped_refptr<FrameDecryptorInterface> frame_decryptor,const webrtc::CryptoOptions & crypto_options,rtc::scoped_refptr<FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986017"></a>

## webrtc::ChannelReceiveFrameTransformerDelegate::ChannelReceiveFrameTransformerDelegate

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive_frame_transformer_delegate.h, строка 32 · prototype

```
webrtc::ChannelReceiveFrameTransformerDelegate::ChannelReceiveFrameTransformerDelegate(ReceiveFrameCallback receive_frame_callback,rtc::scoped_refptr<FrameTransformerInterface> frame_transformer,TaskQueueBase * channel_receive_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986018"></a>

## webrtc::ChannelReceiveFrameTransformerDelegate::Init

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive_frame_transformer_delegate.h, строка 39 · prototype

```
void webrtc::ChannelReceiveFrameTransformerDelegate::Init()
```

Комментарий исходника

```
Registers `this` as callback for `frame_transformer_`, to get the
transformed frames.
```

<a id="sym-1986019"></a>

## webrtc::ChannelReceiveFrameTransformerDelegate::Reset

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive_frame_transformer_delegate.h, строка 45 · prototype

```
void webrtc::ChannelReceiveFrameTransformerDelegate::Reset()
```

Комментарий исходника

```
Unregisters and releases the `frame_transformer_` reference, and resets
`receive_frame_callback_` on `channel_receive_thread_`. Called from
ChannelReceive destructor to prevent running the callback on a dangling
channel.
```

<a id="sym-1986020"></a>

## webrtc::ChannelReceiveFrameTransformerDelegate::Transform

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive_frame_transformer_delegate.h, строка 49 · prototype

```
void webrtc::ChannelReceiveFrameTransformerDelegate::Transform(rtc::ArrayView<const uint8_t> packet,const RTPHeader & header,uint32_t ssrc)
```

Комментарий исходника

```
Delegates the call to FrameTransformerInterface::Transform, to transform
the frame asynchronously.
```

<a id="sym-1986021"></a>

## webrtc::ChannelReceiveFrameTransformerDelegate::OnTransformedFrame

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive_frame_transformer_delegate.h, строка 54 · prototype

```
void webrtc::ChannelReceiveFrameTransformerDelegate::OnTransformedFrame(std::unique_ptr<TransformableFrameInterface> frame)
```

Комментарий исходника

```
Implements TransformedFrameCallback. Can be called on any thread.
```

<a id="sym-1986022"></a>

## webrtc::ChannelReceiveFrameTransformerDelegate::ReceiveFrame

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive_frame_transformer_delegate.h, строка 59 · prototype

```
void webrtc::ChannelReceiveFrameTransformerDelegate::ReceiveFrame(std::unique_ptr<TransformableFrameInterface> frame) const
```

Комментарий исходника

```
Delegates the call to ChannelReceive::OnReceivedPayloadData on the
`channel_receive_thread_`, by calling `receive_frame_callback_`.
```

<a id="sym-1986023"></a>

## webrtc::ChannelReceiveFrameTransformerDelegate::~ChannelReceiveFrameTransformerDelegate

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive_frame_transformer_delegate.h, строка 62 · prototype

```
webrtc::ChannelReceiveFrameTransformerDelegate::~ChannelReceiveFrameTransformerDelegate()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986024"></a>

## webrtc::ChannelReceiveFrameTransformerDelegate::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive_frame_transformer_delegate.h, строка 67 · prototype

```
ReceiveFrameCallback receive_frame_callback_ webrtc::ChannelReceiveFrameTransformerDelegate::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1986025"></a>

## webrtc::ChannelReceiveFrameTransformerDelegate::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive_frame_transformer_delegate.h, строка 69 · prototype

```
rtc::scoped_refptr<FrameTransformerInterface> frame_transformer_ webrtc::ChannelReceiveFrameTransformerDelegate::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1986026"></a>

## webrtc::voe::ChannelSendInterface::~ChannelSendInterface

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 70 · prototype

```
webrtc::voe::ChannelSendInterface::~ChannelSendInterface()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986027"></a>

## webrtc::voe::ChannelSendInterface::ReceivedRTCPPacket

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 72 · prototype

```
void webrtc::voe::ChannelSendInterface::ReceivedRTCPPacket(const uint8_t * packet,size_t length)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986028"></a>

## webrtc::voe::ChannelSendInterface::GetRTCPStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 74 · prototype

```
CallSendStatistics webrtc::voe::ChannelSendInterface::GetRTCPStatistics() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986029"></a>

## webrtc::voe::ChannelSendInterface::SetEncoder

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 76 · prototype

```
void webrtc::voe::ChannelSendInterface::SetEncoder(int payload_type,std::unique_ptr<AudioEncoder> encoder)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986030"></a>

## webrtc::voe::ChannelSendInterface::ModifyEncoder

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 78 · prototype

```
void webrtc::voe::ChannelSendInterface::ModifyEncoder(rtc::FunctionView<void (std::unique_ptr<AudioEncoder> *)> modifier)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986031"></a>

## webrtc::voe::ChannelSendInterface::CallEncoder

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 80 · prototype

```
void webrtc::voe::ChannelSendInterface::CallEncoder(rtc::FunctionView<void (AudioEncoder *)> modifier)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986032"></a>

## webrtc::voe::ChannelSendInterface::SetRTCP_CNAME

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 83 · prototype

```
void webrtc::voe::ChannelSendInterface::SetRTCP_CNAME(absl::string_view c_name)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986033"></a>

## webrtc::voe::ChannelSendInterface::SetSendAudioLevelIndicationStatus

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 84 · prototype

```
void webrtc::voe::ChannelSendInterface::SetSendAudioLevelIndicationStatus(bool enable,int id)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986034"></a>

## webrtc::voe::ChannelSendInterface::RegisterSenderCongestionControlObjects

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 85 · prototype

```
void webrtc::voe::ChannelSendInterface::RegisterSenderCongestionControlObjects(RtpTransportControllerSendInterface * transport,RtcpBandwidthObserver * bandwidth_observer)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986035"></a>

## webrtc::voe::ChannelSendInterface::ResetSenderCongestionControlObjects

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 88 · prototype

```
void webrtc::voe::ChannelSendInterface::ResetSenderCongestionControlObjects()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986036"></a>

## webrtc::voe::ChannelSendInterface::GetRemoteRTCPReportBlocks

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 89 · prototype

```
std::vector<ReportBlock> webrtc::voe::ChannelSendInterface::GetRemoteRTCPReportBlocks() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986037"></a>

## webrtc::voe::ChannelSendInterface::GetANAStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 90 · prototype

```
ANAStats webrtc::voe::ChannelSendInterface::GetANAStatistics() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986038"></a>

## webrtc::voe::ChannelSendInterface::RegisterCngPayloadType

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 91 · prototype

```
void webrtc::voe::ChannelSendInterface::RegisterCngPayloadType(int payload_type,int payload_frequency)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986039"></a>

## webrtc::voe::ChannelSendInterface::SetSendTelephoneEventPayloadType

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 93 · prototype

```
void webrtc::voe::ChannelSendInterface::SetSendTelephoneEventPayloadType(int payload_type,int payload_frequency)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986040"></a>

## webrtc::voe::ChannelSendInterface::SendTelephoneEventOutband

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 95 · prototype

```
bool webrtc::voe::ChannelSendInterface::SendTelephoneEventOutband(int event,int duration_ms)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986041"></a>

## webrtc::voe::ChannelSendInterface::OnBitrateAllocation

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 96 · prototype

```
void webrtc::voe::ChannelSendInterface::OnBitrateAllocation(BitrateAllocationUpdate update)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986042"></a>

## webrtc::voe::ChannelSendInterface::GetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 97 · prototype

```
int webrtc::voe::ChannelSendInterface::GetTargetBitrate() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986043"></a>

## webrtc::voe::ChannelSendInterface::SetInputMute

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 98 · prototype

```
void webrtc::voe::ChannelSendInterface::SetInputMute(bool muted)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986044"></a>

## webrtc::voe::ChannelSendInterface::ProcessAndEncodeAudio

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 100 · prototype

```
void webrtc::voe::ChannelSendInterface::ProcessAndEncodeAudio(std::unique_ptr<AudioFrame> audio_frame)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986045"></a>

## webrtc::voe::ChannelSendInterface::GetRtpRtcp

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 102 · prototype

```
RtpRtcpInterface * webrtc::voe::ChannelSendInterface::GetRtpRtcp() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986046"></a>

## webrtc::voe::ChannelSendInterface::GetRTT

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 114 · prototype

```
int64_t webrtc::voe::ChannelSendInterface::GetRTT() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986047"></a>

## webrtc::voe::ChannelSendInterface::StartSend

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 115 · prototype

```
void webrtc::voe::ChannelSendInterface::StartSend()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986048"></a>

## webrtc::voe::ChannelSendInterface::StopSend

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 116 · prototype

```
void webrtc::voe::ChannelSendInterface::StopSend()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986049"></a>

## webrtc::voe::ChannelSendInterface::SetFrameEncryptor

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 119 · prototype

```
void webrtc::voe::ChannelSendInterface::SetFrameEncryptor(rtc::scoped_refptr<FrameEncryptorInterface> frame_encryptor)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986050"></a>

## webrtc::voe::ChannelSendInterface::SetEncoderToPacketizerFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 124 · prototype

```
void webrtc::voe::ChannelSendInterface::SetEncoderToPacketizerFrameTransformer(rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986051"></a>

## webrtc::voe::CreateChannelSend

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send.h, строка 129 · prototype

```
std::unique_ptr<ChannelSendInterface> webrtc::voe::CreateChannelSend(Clock * clock,TaskQueueFactory * task_queue_factory,Transport * rtp_transport,RtcpRttStats * rtcp_rtt_stats,RtcEventLog * rtc_event_log,FrameEncryptorInterface * frame_encryptor,const webrtc::CryptoOptions & crypto_options,bool extmap_allow_mixed,int rtcp_report_interval_ms,uint32_t ssrc,rtc::scoped_refptr<FrameTransformerInterface> frame_transformer,TransportFeedbackObserver * feedback_observer,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986052"></a>

## webrtc::ChannelSendFrameTransformerDelegate::ChannelSendFrameTransformerDelegate

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send_frame_transformer_delegate.h, строка 38 · prototype

```
webrtc::ChannelSendFrameTransformerDelegate::ChannelSendFrameTransformerDelegate(SendFrameCallback send_frame_callback,rtc::scoped_refptr<FrameTransformerInterface> frame_transformer,rtc::TaskQueue * encoder_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986053"></a>

## webrtc::ChannelSendFrameTransformerDelegate::Init

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send_frame_transformer_delegate.h, строка 45 · prototype

```
void webrtc::ChannelSendFrameTransformerDelegate::Init()
```

Комментарий исходника

```
Registers `this` as callback for `frame_transformer_`, to get the
transformed frames.
```

<a id="sym-1986054"></a>

## webrtc::ChannelSendFrameTransformerDelegate::Reset

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send_frame_transformer_delegate.h, строка 50 · prototype

```
void webrtc::ChannelSendFrameTransformerDelegate::Reset()
```

Комментарий исходника

```
Unregisters and releases the `frame_transformer_` reference, and resets
`send_frame_callback_` under lock. Called from ChannelSend destructor to
prevent running the callback on a dangling channel.
```

<a id="sym-1986055"></a>

## webrtc::ChannelSendFrameTransformerDelegate::Transform

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send_frame_transformer_delegate.h, строка 54 · prototype

```
void webrtc::ChannelSendFrameTransformerDelegate::Transform(AudioFrameType frame_type,uint8_t payload_type,uint32_t rtp_timestamp,uint32_t rtp_start_timestamp,const uint8_t * payload_data,size_t payload_size,int64_t absolute_capture_timestamp_ms,uint32_t ssrc)
```

Комментарий исходника

```
Delegates the call to FrameTransformerInterface::TransformFrame, to
transform the frame asynchronously.
```

<a id="sym-1986056"></a>

## webrtc::ChannelSendFrameTransformerDelegate::OnTransformedFrame

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send_frame_transformer_delegate.h, строка 64 · prototype

```
void webrtc::ChannelSendFrameTransformerDelegate::OnTransformedFrame(std::unique_ptr<TransformableFrameInterface> frame)
```

Комментарий исходника

```
Implements TransformedFrameCallback. Can be called on any thread.
```

<a id="sym-1986057"></a>

## webrtc::ChannelSendFrameTransformerDelegate::SendFrame

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send_frame_transformer_delegate.h, строка 69 · prototype

```
void webrtc::ChannelSendFrameTransformerDelegate::SendFrame(std::unique_ptr<TransformableFrameInterface> frame) const
```

Комментарий исходника

```
Delegates the call to ChannelSend::SendRtpAudio on the `encoder_queue_`,
by calling `send_audio_callback_`.
```

<a id="sym-1986058"></a>

## webrtc::ChannelSendFrameTransformerDelegate::~ChannelSendFrameTransformerDelegate

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send_frame_transformer_delegate.h, строка 72 · prototype

```
webrtc::ChannelSendFrameTransformerDelegate::~ChannelSendFrameTransformerDelegate()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986059"></a>

## webrtc::ChannelSendFrameTransformerDelegate::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send_frame_transformer_delegate.h, строка 76 · prototype

```
SendFrameCallback send_frame_callback_ webrtc::ChannelSendFrameTransformerDelegate::RTC_GUARDED_BY(send_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1986060"></a>

## webrtc::ChannelSendFrameTransformerDelegate::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/channel_send_frame_transformer_delegate.h, строка 78 · prototype

```
rtc::TaskQueue * encoder_queue_ webrtc::ChannelSendFrameTransformerDelegate::RTC_GUARDED_BY(send_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1986061"></a>

## webrtc::Q8ToFloat

Source/ThirdParty/WebRTC/5414/Include/audio/conversion.h, строка 20 · function

```
float webrtc::Q8ToFloat(uint32_t v)
```

AST · строки 20–22

```
21 Возвращает static_cast<float>(v) / (1 << 8)
```

<a id="sym-1986062"></a>

## webrtc::Q14ToFloat

Source/ThirdParty/WebRTC/5414/Include/audio/conversion.h, строка 25 · function

```
float webrtc::Q14ToFloat(uint32_t v)
```

AST · строки 25–27

```
26 Возвращает static_cast<float>(v) / (1 << 14)
```

<a id="sym-1986063"></a>

## webrtc::voe::RemixAndResample

Source/ThirdParty/WebRTC/5414/Include/audio/remix_resample.h, строка 27 · prototype

```
void webrtc::voe::RemixAndResample(const AudioFrame & src_frame,PushResampler<int16_t> * resampler,AudioFrame * dst_frame)
```

Комментарий исходника

```
Upmix or downmix and resample the audio to `dst_frame`. Expects `dst_frame`
to have its sample rate and channels members set to the desired values.
Updates the `samples_per_channel_` member accordingly.

This version has an AudioFrame `src_frame` as input and sets the output
`timestamp_`, `elapsed_time_ms_` and `ntp_time_ms_` members equals to the
input ones.
```

<a id="sym-1986064"></a>

## webrtc::voe::RemixAndResample

Source/ThirdParty/WebRTC/5414/Include/audio/remix_resample.h, строка 34 · prototype

```
void webrtc::voe::RemixAndResample(const int16_t * src_data,size_t samples_per_channel,size_t num_channels,int sample_rate_hz,PushResampler<int16_t> * resampler,AudioFrame * dst_frame)
```

Комментарий исходника

```
This version has a pointer to the samples `src_data` as input and receives
`samples_per_channel`, `num_channels` and `sample_rate_hz` of the data as
parameters.
```

<a id="sym-1986065"></a>

## webrtc::test::AudioBweTest::AudioBweTest

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 25 · prototype

```
webrtc::test::AudioBweTest::AudioBweTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986066"></a>

## webrtc::test::AudioBweTest::AudioInputFile

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 28 · prototype

```
std::string webrtc::test::AudioBweTest::AudioInputFile()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986067"></a>

## webrtc::test::AudioBweTest::GetNetworkPipeConfig

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 30 · prototype

```
BuiltInNetworkBehaviorConfig webrtc::test::AudioBweTest::GetNetworkPipeConfig()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986068"></a>

## webrtc::test::AudioBweTest::GetNumVideoStreams

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 32 · prototype

```
size_t webrtc::test::AudioBweTest::GetNumVideoStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986069"></a>

## webrtc::test::AudioBweTest::GetNumAudioStreams

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 33 · prototype

```
size_t webrtc::test::AudioBweTest::GetNumAudioStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986070"></a>

## webrtc::test::AudioBweTest::GetNumFlexfecStreams

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 34 · prototype

```
size_t webrtc::test::AudioBweTest::GetNumFlexfecStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986071"></a>

## webrtc::test::AudioBweTest::CreateCapturer

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 36 · prototype

```
std::unique_ptr<TestAudioDeviceModule::Capturer> webrtc::test::AudioBweTest::CreateCapturer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986072"></a>

## webrtc::test::AudioBweTest::OnFakeAudioDevicesCreated

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 38 · prototype

```
void webrtc::test::AudioBweTest::OnFakeAudioDevicesCreated(TestAudioDeviceModule * send_audio_device,TestAudioDeviceModule * recv_audio_device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986073"></a>

## webrtc::test::AudioBweTest::CreateSendTransport

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 42 · prototype

```
std::unique_ptr<test::PacketTransport> webrtc::test::AudioBweTest::CreateSendTransport(TaskQueueBase * task_queue,Call * sender_call)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986074"></a>

## webrtc::test::AudioBweTest::CreateReceiveTransport

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 45 · prototype

```
std::unique_ptr<test::PacketTransport> webrtc::test::AudioBweTest::CreateReceiveTransport(TaskQueueBase * task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986075"></a>

## webrtc::test::AudioBweTest::PerformTest

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_bwe_integration_test.h, строка 48 · prototype

```
void webrtc::test::AudioBweTest::PerformTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986076"></a>

## webrtc::test::AudioEndToEndTest::AudioEndToEndTest

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 26 · prototype

```
webrtc::test::AudioEndToEndTest::AudioEndToEndTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986077"></a>

## webrtc::test::AudioEndToEndTest::send_audio_device

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 29 · function

```
TestAudioDeviceModule * webrtc::test::AudioEndToEndTest::send_audio_device()
```

AST · строки 29–29

```
29 Возвращает send_audio_device_
```

<a id="sym-1986078"></a>

## webrtc::test::AudioEndToEndTest::send_stream

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 30 · function

```
const AudioSendStream * webrtc::test::AudioEndToEndTest::send_stream() const
```

AST · строки 30–30

```
30 Возвращает send_stream_
```

<a id="sym-1986079"></a>

## webrtc::test::AudioEndToEndTest::receive_stream

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 31 · function

```
const AudioReceiveStreamInterface * webrtc::test::AudioEndToEndTest::receive_stream() const
```

AST · строки 31–33

```
32 Возвращает receive_stream_
```

<a id="sym-1986080"></a>

## webrtc::test::AudioEndToEndTest::GetNetworkPipeConfig

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 35 · prototype

```
BuiltInNetworkBehaviorConfig webrtc::test::AudioEndToEndTest::GetNetworkPipeConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986081"></a>

## webrtc::test::AudioEndToEndTest::GetNumVideoStreams

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 37 · prototype

```
size_t webrtc::test::AudioEndToEndTest::GetNumVideoStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986082"></a>

## webrtc::test::AudioEndToEndTest::GetNumAudioStreams

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 38 · prototype

```
size_t webrtc::test::AudioEndToEndTest::GetNumAudioStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986083"></a>

## webrtc::test::AudioEndToEndTest::GetNumFlexfecStreams

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 39 · prototype

```
size_t webrtc::test::AudioEndToEndTest::GetNumFlexfecStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986084"></a>

## webrtc::test::AudioEndToEndTest::CreateCapturer

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 41 · prototype

```
std::unique_ptr<TestAudioDeviceModule::Capturer> webrtc::test::AudioEndToEndTest::CreateCapturer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986085"></a>

## webrtc::test::AudioEndToEndTest::CreateRenderer

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 42 · prototype

```
std::unique_ptr<TestAudioDeviceModule::Renderer> webrtc::test::AudioEndToEndTest::CreateRenderer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986086"></a>

## webrtc::test::AudioEndToEndTest::OnFakeAudioDevicesCreated

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 44 · prototype

```
void webrtc::test::AudioEndToEndTest::OnFakeAudioDevicesCreated(TestAudioDeviceModule * send_audio_device,TestAudioDeviceModule * recv_audio_device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986087"></a>

## webrtc::test::AudioEndToEndTest::CreateSendTransport

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 48 · prototype

```
std::unique_ptr<test::PacketTransport> webrtc::test::AudioEndToEndTest::CreateSendTransport(TaskQueueBase * task_queue,Call * sender_call)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986088"></a>

## webrtc::test::AudioEndToEndTest::CreateReceiveTransport

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 51 · prototype

```
std::unique_ptr<test::PacketTransport> webrtc::test::AudioEndToEndTest::CreateReceiveTransport(TaskQueueBase * task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986089"></a>

## webrtc::test::AudioEndToEndTest::ModifyAudioConfigs

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 54 · prototype

```
void webrtc::test::AudioEndToEndTest::ModifyAudioConfigs(AudioSendStream::Config * send_config,std::vector<AudioReceiveStreamInterface::Config> * receive_configs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986090"></a>

## webrtc::test::AudioEndToEndTest::OnAudioStreamsCreated

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 57 · prototype

```
void webrtc::test::AudioEndToEndTest::OnAudioStreamsCreated(AudioSendStream * send_stream,const std::vector<AudioReceiveStreamInterface * > & receive_streams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986091"></a>

## webrtc::test::AudioEndToEndTest::PerformTest

Source/ThirdParty/WebRTC/5414/Include/audio/test/audio_end_to_end_test.h, строка 61 · prototype

```
void webrtc::test::AudioEndToEndTest::PerformTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986092"></a>

## webrtc::AudioFrameOperations::Add

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 34 · prototype

```
void webrtc::AudioFrameOperations::Add(const AudioFrame & frame_to_add,AudioFrame * result_frame)
```

Комментарий исходника

```
Add samples in `frame_to_add` with samples in `result_frame`
putting the results in `results_frame`.  The fields
`vad_activity_` and `speech_type_` of the result frame are
updated. If `result_frame` is empty (`samples_per_channel_`==0),
the samples in `frame_to_add` are added to it.  The number of
channels and number of samples per channel must match except when
`result_frame` is empty.
```

<a id="sym-1986093"></a>

## webrtc::AudioFrameOperations::MonoToStereo

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 40 · prototype

```
ABSL_DEPRECATED ("bugs.webrtc.org/8649")int webrtc::AudioFrameOperations::MonoToStereo(AudioFrame * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986094"></a>

## webrtc::AudioFrameOperations::StereoToMono

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 46 · prototype

```
ABSL_DEPRECATED ("bugs.webrtc.org/8649")int webrtc::AudioFrameOperations::StereoToMono(AudioFrame * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986095"></a>

## webrtc::AudioFrameOperations::QuadToStereo

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 51 · prototype

```
void webrtc::AudioFrameOperations::QuadToStereo(const int16_t * src_audio,size_t samples_per_channel,int16_t * dst_audio)
```

Комментарий исходника

```
Downmixes 4 channels `src_audio` to stereo `dst_audio`. This is an in-place
operation, meaning `src_audio` and `dst_audio` may point to the same
buffer.
```

<a id="sym-1986096"></a>

## webrtc::AudioFrameOperations::QuadToStereo

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 57 · prototype

```
int webrtc::AudioFrameOperations::QuadToStereo(AudioFrame * frame)
```

Комментарий исходника

```
`frame.num_channels_` will be updated. This version checks that
`num_channels_` is 4 channels.
```

<a id="sym-1986097"></a>

## webrtc::AudioFrameOperations::DownmixChannels

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 63 · prototype

```
void webrtc::AudioFrameOperations::DownmixChannels(const int16_t * src_audio,size_t src_channels,size_t samples_per_channel,size_t dst_channels,int16_t * dst_audio)
```

Комментарий исходника

```
Downmixes `src_channels` `src_audio` to `dst_channels` `dst_audio`.
This is an in-place operation, meaning `src_audio` and `dst_audio`
may point to the same buffer. Supported channel combinations are
Stereo to Mono, Quad to Mono, and Quad to Stereo.
```

<a id="sym-1986098"></a>

## webrtc::AudioFrameOperations::DownmixChannels

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 72 · prototype

```
void webrtc::AudioFrameOperations::DownmixChannels(size_t dst_channels,AudioFrame * frame)
```

Комментарий исходника

```
`frame.num_channels_` will be updated. This version checks that
`num_channels_` and `dst_channels` are valid and performs relevant downmix.
Supported channel combinations are N channels to Mono, and Quad to Stereo.
```

<a id="sym-1986099"></a>

## webrtc::AudioFrameOperations::UpmixChannels

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 78 · prototype

```
void webrtc::AudioFrameOperations::UpmixChannels(size_t target_number_of_channels,AudioFrame * frame)
```

Комментарий исходника

```
`frame.num_channels_` will be updated. This version checks that
`num_channels_` and `dst_channels` are valid and performs relevant
downmix. Supported channel combinations are Mono to N
channels. The single channel is replicated.
```

<a id="sym-1986100"></a>

## webrtc::AudioFrameOperations::SwapStereoChannels

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 83 · prototype

```
void webrtc::AudioFrameOperations::SwapStereoChannels(AudioFrame * frame)
```

Комментарий исходника

```
Swap the left and right channels of `frame`. Fails silently if `frame` is
not stereo.
```

<a id="sym-1986101"></a>

## webrtc::AudioFrameOperations::Mute

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 90 · prototype

```
void webrtc::AudioFrameOperations::Mute(AudioFrame * frame,bool previous_frame_muted,bool current_frame_muted)
```

Комментарий исходника

```
Conditionally zero out contents of `frame` for implementing audio mute:
`previous_frame_muted` &&  `current_frame_muted` - Zero out whole frame.
`previous_frame_muted` && !`current_frame_muted` - Fade-in at frame start.
!`previous_frame_muted` &&  `current_frame_muted` - Fade-out at frame end.
!`previous_frame_muted` && !`current_frame_muted` - Leave frame untouched.
```

<a id="sym-1986102"></a>

## webrtc::AudioFrameOperations::Mute

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 95 · prototype

```
void webrtc::AudioFrameOperations::Mute(AudioFrame * frame)
```

Комментарий исходника

```
Zero out contents of frame.
```

<a id="sym-1986103"></a>

## webrtc::AudioFrameOperations::ApplyHalfGain

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 98 · prototype

```
void webrtc::AudioFrameOperations::ApplyHalfGain(AudioFrame * frame)
```

Комментарий исходника

```
Halve samples in `frame`.
```

<a id="sym-1986104"></a>

## webrtc::AudioFrameOperations::Scale

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 100 · prototype

```
int webrtc::AudioFrameOperations::Scale(float left,float right,AudioFrame * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986105"></a>

## webrtc::AudioFrameOperations::ScaleWithSat

Source/ThirdParty/WebRTC/5414/Include/audio/utility/audio_frame_operations.h, строка 102 · prototype

```
int webrtc::AudioFrameOperations::ScaleWithSat(float scale,AudioFrame * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986106"></a>

## webrtc::ChannelMixer::ChannelMixer

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixer.h, строка 38 · prototype

```
webrtc::ChannelMixer::ChannelMixer(ChannelLayout input_layout,ChannelLayout output_layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986107"></a>

## webrtc::ChannelMixer::~ChannelMixer

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixer.h, строка 39 · prototype

```
webrtc::ChannelMixer::~ChannelMixer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986108"></a>

## webrtc::ChannelMixer::Transform

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixer.h, строка 53 · prototype

```
void webrtc::ChannelMixer::Transform(AudioFrame * frame)
```

Комментарий исходника

```
Transforms all input channels corresponding to the selected `input_layout`
to the number of channels in the selected `output_layout`.
Example usage (downmix from stereo to mono):

ChannelMixer mixer(CHANNEL_LAYOUT_STEREO, CHANNEL_LAYOUT_MONO);
AudioFrame frame;
frame.samples_per_channel_ = 160;
frame.num_channels_ = 2;
EXPECT_EQ(2u, frame.channels());
mixer.Transform(&frame);
EXPECT_EQ(1u, frame.channels());
```

<a id="sym-1986109"></a>

## webrtc::ChannelMixer::IsUpMixing

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixer.h, строка 56 · function

```
bool webrtc::ChannelMixer::IsUpMixing() const
```

Результат определяет оператор > для левого операнда output_channels_ и правого операнда input_channels_.

AST · строки 56–56

```
56 Возвращает output_channels_ > input_channels_
```

<a id="sym-1986110"></a>

## webrtc::ChannelMixer::ChannelMixer

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixer.h, строка 80 · prototype

```
webrtc::ChannelMixer::ChannelMixer(const ChannelMixer & other)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1986111"></a>

## webrtc::ChannelMixer::operator =

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixer.h, строка 81 · prototype

```
ChannelMixer & webrtc::ChannelMixer::operator =(const ChannelMixer & other)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1986112"></a>

## webrtc::ChannelMixingMatrix::ChannelMixingMatrix

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 22 · prototype

```
webrtc::ChannelMixingMatrix::ChannelMixingMatrix(ChannelLayout input_layout,int input_channels,ChannelLayout output_layout,int output_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986113"></a>

## webrtc::ChannelMixingMatrix::~ChannelMixingMatrix

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 27 · prototype

```
webrtc::ChannelMixingMatrix::~ChannelMixingMatrix()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986114"></a>

## webrtc::ChannelMixingMatrix::CreateTransformationMatrix

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 36 · prototype

```
bool webrtc::ChannelMixingMatrix::CreateTransformationMatrix(std::vector<std::vector<float>> * matrix)
```

Комментарий исходника

```
Create the transformation matrix of input channels to output channels.
Updates the empty matrix with the transformation, and returns true
if the transformation is just a remapping of channels (no mixing).
The size of `matrix` is `output_channels` x `input_channels`, i.e., the
number of rows equals the number of output channels and the number of
columns corresponds to the number of input channels.
This file is derived from Chromium's media/base/channel_mixing_matrix.h.
```

<a id="sym-1986115"></a>

## webrtc::ChannelMixingMatrix::AccountFor

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 55 · prototype

```
void webrtc::ChannelMixingMatrix::AccountFor(Channels ch)
```

Комментарий исходника

```
Helper methods for managing unaccounted input channels.
```

<a id="sym-1986116"></a>

## webrtc::ChannelMixingMatrix::IsUnaccounted

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 56 · prototype

```
bool webrtc::ChannelMixingMatrix::IsUnaccounted(Channels ch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986117"></a>

## webrtc::ChannelMixingMatrix::HasInputChannel

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 60 · prototype

```
bool webrtc::ChannelMixingMatrix::HasInputChannel(Channels ch) const
```

Комментарий исходника

```
Helper methods for checking if `ch` exists in either `input_layout_` or
`output_layout_` respectively.
```

<a id="sym-1986118"></a>

## webrtc::ChannelMixingMatrix::HasOutputChannel

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 61 · prototype

```
bool webrtc::ChannelMixingMatrix::HasOutputChannel(Channels ch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986119"></a>

## webrtc::ChannelMixingMatrix::Mix

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 66 · prototype

```
void webrtc::ChannelMixingMatrix::Mix(Channels input_ch,Channels output_ch,float scale)
```

Комментарий исходника

```
Helper methods for updating `matrix_` with the proper value for
mixing `input_ch` into `output_ch`.  MixWithoutAccounting() does not
remove the channel from `unaccounted_inputs_`.
```

<a id="sym-1986120"></a>

## webrtc::ChannelMixingMatrix::MixWithoutAccounting

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 67 · prototype

```
void webrtc::ChannelMixingMatrix::MixWithoutAccounting(Channels input_ch,Channels output_ch,float scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986121"></a>

## webrtc::ChannelMixingMatrix::ChannelMixingMatrix

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 70 · prototype

```
webrtc::ChannelMixingMatrix::ChannelMixingMatrix(const ChannelMixingMatrix & other)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1986122"></a>

## webrtc::ChannelMixingMatrix::operator =

Source/ThirdParty/WebRTC/5414/Include/audio/utility/channel_mixing_matrix.h, строка 71 · prototype

```
ChannelMixingMatrix & webrtc::ChannelMixingMatrix::operator =(const ChannelMixingMatrix & other)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1986123"></a>

## webrtc::AudioChannel::AudioChannel

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 34 · prototype

```
webrtc::AudioChannel::AudioChannel(Transport * transport,uint32_t local_ssrc,TaskQueueFactory * task_queue_factory,AudioMixer * audio_mixer,rtc::scoped_refptr<AudioDecoderFactory> decoder_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986124"></a>

## webrtc::AudioChannel::SetId

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 43 · function

```
void webrtc::AudioChannel::SetId(ChannelId id)
```

Выполняет присваивание id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в id_ значение id
```

<a id="sym-1986125"></a>

## webrtc::AudioChannel::GetId

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 44 · function

```
ChannelId webrtc::AudioChannel::GetId() const
```

AST · строки 44–44

```
44 Возвращает id_
```

<a id="sym-1986126"></a>

## webrtc::AudioChannel::StartSend

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 49 · prototype

```
bool webrtc::AudioChannel::StartSend()
```

Комментарий исходника

```
APIs to start/stop audio channel on each direction.
StartSend/StartPlay returns false if encoder/decoders
have not been set, respectively.
```

<a id="sym-1986127"></a>

## webrtc::AudioChannel::StopSend

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 50 · prototype

```
void webrtc::AudioChannel::StopSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986128"></a>

## webrtc::AudioChannel::StartPlay

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 51 · prototype

```
bool webrtc::AudioChannel::StartPlay()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986129"></a>

## webrtc::AudioChannel::StopPlay

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 52 · prototype

```
void webrtc::AudioChannel::StopPlay()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986130"></a>

## webrtc::AudioChannel::IsSendingMedia

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 55 · function

```
bool webrtc::AudioChannel::IsSendingMedia() const
```

Возвращает результат egress_->IsSending без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает egress_->IsSending()
```

<a id="sym-1986131"></a>

## webrtc::AudioChannel::GetAudioSender

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 56 · function

```
AudioSender * webrtc::AudioChannel::GetAudioSender()
```

Возвращает результат egress_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает egress_.get()
```

<a id="sym-1986132"></a>

## webrtc::AudioChannel::SetEncoder

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 57 · function

```
void webrtc::AudioChannel::SetEncoder(int payload_type,const SdpAudioFormat & encoder_format,std::unique_ptr<AudioEncoder> encoder)
```

AST · строки 57–61

```
60 Вызывает egress_->SetEncoder(payload_type, encoder_format, std::move(encoder))
```

<a id="sym-1986133"></a>

## webrtc::AudioChannel::GetEncoderFormat

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 62 · function

```
absl::optional<SdpAudioFormat> webrtc::AudioChannel::GetEncoderFormat() const
```

Возвращает результат egress_->GetEncoderFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает egress_->GetEncoderFormat()
```

<a id="sym-1986134"></a>

## webrtc::AudioChannel::RegisterTelephoneEventType

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 65 · function

```
void webrtc::AudioChannel::RegisterTelephoneEventType(int rtp_payload_type,int sample_rate_hz)
```

Передаёт управление egress_->RegisterTelephoneEventType с аргументами rtp_payload_type, sample_rate_hz. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает egress_->RegisterTelephoneEventType(rtp_payload_type, sample_rate_hz)
```

<a id="sym-1986135"></a>

## webrtc::AudioChannel::SendTelephoneEvent

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 68 · function

```
bool webrtc::AudioChannel::SendTelephoneEvent(int dtmf_event,int duration_ms)
```

Возвращает результат egress_->SendTelephoneEvent с аргументами dtmf_event, duration_ms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает egress_->SendTelephoneEvent(dtmf_event, duration_ms)
```

<a id="sym-1986136"></a>

## webrtc::AudioChannel::SetMute

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 71 · function

```
void webrtc::AudioChannel::SetMute(bool enable)
```

Передаёт управление egress_->SetMute с аргументами enable. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает egress_->SetMute(enable)
```

<a id="sym-1986137"></a>

## webrtc::AudioChannel::IsPlaying

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 74 · function

```
bool webrtc::AudioChannel::IsPlaying() const
```

Возвращает результат ingress_->IsPlaying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает ingress_->IsPlaying()
```

<a id="sym-1986138"></a>

## webrtc::AudioChannel::ReceivedRTPPacket

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 75 · function

```
void webrtc::AudioChannel::ReceivedRTPPacket(rtc::ArrayView<const uint8_t> rtp_packet)
```

Передаёт управление ingress_->ReceivedRTPPacket с аргументами rtp_packet. Сам вызов записан как отдельная инструкция.

AST · строки 75–77

```
76 Вызывает ingress_->ReceivedRTPPacket(rtp_packet)
```

<a id="sym-1986139"></a>

## webrtc::AudioChannel::ReceivedRTCPPacket

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 78 · function

```
void webrtc::AudioChannel::ReceivedRTCPPacket(rtc::ArrayView<const uint8_t> rtcp_packet)
```

Передаёт управление ingress_->ReceivedRTCPPacket с аргументами rtcp_packet. Сам вызов записан как отдельная инструкция.

AST · строки 78–80

```
79 Вызывает ingress_->ReceivedRTCPPacket(rtcp_packet)
```

<a id="sym-1986140"></a>

## webrtc::AudioChannel::SetReceiveCodecs

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 81 · function

```
void webrtc::AudioChannel::SetReceiveCodecs(const std::map<int,SdpAudioFormat> & codecs)
```

Передаёт управление ingress_->SetReceiveCodecs с аргументами codecs. Сам вызов записан как отдельная инструкция.

AST · строки 81–83

```
82 Вызывает ingress_->SetReceiveCodecs(codecs)
```

<a id="sym-1986141"></a>

## webrtc::AudioChannel::GetIngressStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 84 · prototype

```
IngressStatistics webrtc::AudioChannel::GetIngressStatistics()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986142"></a>

## webrtc::AudioChannel::GetChannelStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 85 · prototype

```
ChannelStatistics webrtc::AudioChannel::GetChannelStatistics()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986143"></a>

## webrtc::AudioChannel::GetInputAudioLevel

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 91 · function

```
double webrtc::AudioChannel::GetInputAudioLevel() const
```

AST · строки 91–93

```
92 Возвращает egress_->GetInputAudioLevel() / 32767.0
```

<a id="sym-1986144"></a>

## webrtc::AudioChannel::GetInputTotalEnergy

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 94 · function

```
double webrtc::AudioChannel::GetInputTotalEnergy() const
```

Возвращает результат egress_->GetInputTotalEnergy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает egress_->GetInputTotalEnergy()
```

<a id="sym-1986145"></a>

## webrtc::AudioChannel::GetInputTotalDuration

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 95 · function

```
double webrtc::AudioChannel::GetInputTotalDuration() const
```

Возвращает результат egress_->GetInputTotalDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает egress_->GetInputTotalDuration()
```

<a id="sym-1986146"></a>

## webrtc::AudioChannel::GetOutputAudioLevel

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 98 · function

```
double webrtc::AudioChannel::GetOutputAudioLevel() const
```

AST · строки 98–100

```
99 Возвращает ingress_->GetOutputAudioLevel() / 32767.0
```

<a id="sym-1986147"></a>

## webrtc::AudioChannel::GetOutputTotalEnergy

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 101 · function

```
double webrtc::AudioChannel::GetOutputTotalEnergy() const
```

Возвращает результат ingress_->GetOutputTotalEnergy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает ingress_->GetOutputTotalEnergy()
```

<a id="sym-1986148"></a>

## webrtc::AudioChannel::GetOutputTotalDuration

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 104 · function

```
double webrtc::AudioChannel::GetOutputTotalDuration() const
```

Возвращает результат ingress_->GetOutputTotalDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–106

```
105 Возвращает ingress_->GetOutputTotalDuration()
```

<a id="sym-1986149"></a>

## webrtc::AudioChannel::SendRTCPReportForTesting

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_channel.h, строка 109 · function

```
void webrtc::AudioChannel::SendRTCPReportForTesting(RTCPPacketType type)
```

AST · строки 109–112

```
110 Объявляет — int32_t result = rtp_rtcp_->SendRTCP(type);
111 Вызывает RTC_DCHECK(result == 0)
```

<a id="sym-1986150"></a>

## webrtc::AudioEgress::AudioEgress

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 48 · prototype

```
webrtc::AudioEgress::AudioEgress(RtpRtcpInterface * rtp_rtcp,Clock * clock,TaskQueueFactory * task_queue_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986151"></a>

## webrtc::AudioEgress::SetEncoder

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 57 · prototype

```
void webrtc::AudioEgress::SetEncoder(int payload_type,const SdpAudioFormat & encoder_format,std::unique_ptr<AudioEncoder> encoder)
```

Комментарий исходника

```
Set the encoder format and payload type for AudioCodingModule.
It's possible to change the encoder type during its active usage.
`payload_type` must be the type that is negotiated with peer through
offer/answer.
```

<a id="sym-1986152"></a>

## webrtc::AudioEgress::StartSend

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 65 · prototype

```
bool webrtc::AudioEgress::StartSend()
```

Комментарий исходника

```
Start or stop sending operation of AudioEgress. This will start/stop
the RTP stack also causes encoder queue thread to start/stop
processing input audio samples. StartSend will return false if
a send codec has not been set.
```

<a id="sym-1986153"></a>

## webrtc::AudioEgress::StopSend

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 66 · prototype

```
void webrtc::AudioEgress::StopSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986154"></a>

## webrtc::AudioEgress::IsSending

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 70 · prototype

```
bool webrtc::AudioEgress::IsSending() const
```

Комментарий исходника

```
Query the state of the RTP stack. This returns true if StartSend()
called and false if StopSend() is called.
```

<a id="sym-1986155"></a>

## webrtc::AudioEgress::SetMute

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 73 · prototype

```
void webrtc::AudioEgress::SetMute(bool mute)
```

Комментарий исходника

```
Enable or disable Mute state.
```

<a id="sym-1986156"></a>

## webrtc::AudioEgress::GetEncoderFormat

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 77 · function

```
absl::optional<SdpAudioFormat> webrtc::AudioEgress::GetEncoderFormat() const
```

AST · строки 77–80

```
78 Объявляет — MutexLock lock(&lock_);
79 Возвращает encoder_format_
```

<a id="sym-1986157"></a>

## webrtc::AudioEgress::RegisterTelephoneEventType

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 83 · prototype

```
void webrtc::AudioEgress::RegisterTelephoneEventType(int rtp_payload_type,int sample_rate_hz)
```

Комментарий исходника

```
Register the payload type and sample rate for DTMF (RFC 4733) payload.
```

<a id="sym-1986158"></a>

## webrtc::AudioEgress::SendTelephoneEvent

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 91 · prototype

```
bool webrtc::AudioEgress::SendTelephoneEvent(int dtmf_event,int duration_ms)
```

Комментарий исходника

```
Send DTMF named event as specified by
https://tools.ietf.org/html/rfc4733#section-3.2
`duration_ms` specifies the duration of DTMF packets that will be emitted
in place of real RTP packets instead.
This will return true when requested dtmf event is successfully scheduled
otherwise false when the dtmf queue reached maximum of 20 events.
```

<a id="sym-1986159"></a>

## webrtc::AudioEgress::GetInputAudioLevel

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 95 · function

```
int webrtc::AudioEgress::GetInputAudioLevel() const
```

Возвращает результат input_audio_level_.LevelFullRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает input_audio_level_.LevelFullRange()
```

<a id="sym-1986160"></a>

## webrtc::AudioEgress::GetInputTotalEnergy

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 96 · function

```
double webrtc::AudioEgress::GetInputTotalEnergy() const
```

Возвращает результат input_audio_level_.TotalEnergy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает input_audio_level_.TotalEnergy()
```

<a id="sym-1986161"></a>

## webrtc::AudioEgress::GetInputTotalDuration

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 99 · function

```
double webrtc::AudioEgress::GetInputTotalDuration() const
```

Возвращает результат input_audio_level_.TotalDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–101

```
100 Возвращает input_audio_level_.TotalDuration()
```

<a id="sym-1986162"></a>

## webrtc::AudioEgress::SendAudioData

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 104 · prototype

```
void webrtc::AudioEgress::SendAudioData(std::unique_ptr<AudioFrame> audio_frame)
```

Комментарий исходника

```
Implementation of AudioSender interface.
```

<a id="sym-1986163"></a>

## webrtc::AudioEgress::SendData

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 107 · prototype

```
int32_t webrtc::AudioEgress::SendData(AudioFrameType frame_type,uint8_t payload_type,uint32_t timestamp,const uint8_t * payload_data,size_t payload_size)
```

Комментарий исходника

```
Implementation of AudioPacketizationCallback interface.
```

<a id="sym-1986164"></a>

## webrtc::AudioEgress::SetEncoderFormat

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 114 · function

```
void webrtc::AudioEgress::SetEncoderFormat(const SdpAudioFormat & encoder_format)
```

AST · строки 114–117

```
115 Объявляет — MutexLock lock(&lock_);
116 Записывает в encoder_format_ значение encoder_format
```

<a id="sym-1986165"></a>

## webrtc::AudioEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 122 · prototype

```
absl::optional<SdpAudioFormat> encoder_format_ webrtc::AudioEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Current encoder format selected by caller.
```

<a id="sym-1986166"></a>

## webrtc::AudioEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_egress.h, строка 149 · prototype

```
EncoderContext encoder_context_ webrtc::AudioEgress::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1986167"></a>

## webrtc::AudioIngress::AudioIngress

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 49 · prototype

```
webrtc::AudioIngress::AudioIngress(RtpRtcpInterface * rtp_rtcp,Clock * clock,ReceiveStatistics * receive_statistics,rtc::scoped_refptr<AudioDecoderFactory> decoder_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986168"></a>

## webrtc::AudioIngress::StartPlay

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 56 · prototype

```
bool webrtc::AudioIngress::StartPlay()
```

Комментарий исходника

```
Start or stop receiving operation of AudioIngress.
```

<a id="sym-1986169"></a>

## webrtc::AudioIngress::StopPlay

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 57 · function

```
void webrtc::AudioIngress::StopPlay()
```

AST · строки 57–60

```
58 Записывает в playing_ значение false
59 Вызывает output_audio_level_.ResetLevelFullRange()
```

<a id="sym-1986170"></a>

## webrtc::AudioIngress::IsPlaying

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 63 · function

```
bool webrtc::AudioIngress::IsPlaying() const
```

AST · строки 63–63

```
63 Возвращает playing_
```

<a id="sym-1986171"></a>

## webrtc::AudioIngress::SetReceiveCodecs

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 67 · prototype

```
void webrtc::AudioIngress::SetReceiveCodecs(const std::map<int,SdpAudioFormat> & codecs)
```

Комментарий исходника

```
Set the decoder formats and payload type for AcmReceiver where the
key type (int) of the map is the payload type of SdpAudioFormat.
```

<a id="sym-1986172"></a>

## webrtc::AudioIngress::ReceivedRTPPacket

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 70 · prototype

```
void webrtc::AudioIngress::ReceivedRTPPacket(rtc::ArrayView<const uint8_t> rtp_packet)
```

Комментарий исходника

```
APIs to handle received RTP/RTCP packets from caller.
```

<a id="sym-1986173"></a>

## webrtc::AudioIngress::ReceivedRTCPPacket

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 71 · prototype

```
void webrtc::AudioIngress::ReceivedRTCPPacket(rtc::ArrayView<const uint8_t> rtcp_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986174"></a>

## webrtc::AudioIngress::GetOutputAudioLevel

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 75 · function

```
int webrtc::AudioIngress::GetOutputAudioLevel() const
```

Возвращает результат output_audio_level_.LevelFullRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–77

```
76 Возвращает output_audio_level_.LevelFullRange()
```

<a id="sym-1986175"></a>

## webrtc::AudioIngress::GetOutputTotalEnergy

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 78 · function

```
double webrtc::AudioIngress::GetOutputTotalEnergy()
```

Возвращает результат output_audio_level_.TotalEnergy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает output_audio_level_.TotalEnergy()
```

<a id="sym-1986176"></a>

## webrtc::AudioIngress::GetOutputTotalDuration

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 79 · function

```
double webrtc::AudioIngress::GetOutputTotalDuration()
```

Возвращает результат output_audio_level_.TotalDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает output_audio_level_.TotalDuration()
```

<a id="sym-1986177"></a>

## webrtc::AudioIngress::GetNetworkStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 83 · function

```
NetworkStatistics webrtc::AudioIngress::GetNetworkStatistics() const
```

AST · строки 83–88

```
84 Объявляет — NetworkStatistics stats;
85 Вызывает acm_receiver_.GetNetworkStatistics(&stats, /*get_and_clear_legacy_stats=*/false)
87 Возвращает stats
```

<a id="sym-1986178"></a>

## webrtc::AudioIngress::GetChannelStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 90 · prototype

```
ChannelStatistics webrtc::AudioIngress::GetChannelStatistics()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986179"></a>

## webrtc::AudioIngress::GetAudioFrameWithInfo

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 93 · prototype

```
AudioMixer::Source::AudioFrameInfo webrtc::AudioIngress::GetAudioFrameWithInfo(int sampling_rate,AudioFrame * audio_frame)
```

Комментарий исходника

```
Implementation of AudioMixer::Source interface.
```

<a id="sym-1986180"></a>

## webrtc::AudioIngress::Ssrc

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 96 · function

```
int webrtc::AudioIngress::Ssrc() const
```

AST · строки 96–98

```
97 Возвращает rtc::dchecked_cast<int>(remote_ssrc_.load())
```

<a id="sym-1986181"></a>

## webrtc::AudioIngress::PreferredSampleRate

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 99 · function

```
int webrtc::AudioIngress::PreferredSampleRate() const
```

AST · строки 99–105

```
103 Возвращает std::max(acm_receiver_.last_packet_sample_rate_hz().value_or(0), acm_receiver_.last_output_sample_rate_hz())
```

<a id="sym-1986182"></a>

## webrtc::AudioIngress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 134 · prototype

```
RemoteNtpTimeEstimator ntp_estimator_ webrtc::AudioIngress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1986183"></a>

## webrtc::AudioIngress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 138 · prototype

```
std::map<int,int> receive_codec_info_ webrtc::AudioIngress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
For receiving RTP statistics, this tracks the sampling rate value
per payload type set when caller set via SetReceiveCodecs.
```

<a id="sym-1986184"></a>

## webrtc::AudioIngress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/voip/audio_ingress.h, строка 140 · prototype

```
rtc::TimestampWrapAroundHandler timestamp_wrap_handler_ webrtc::AudioIngress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1986185"></a>

## webrtc::MockTaskQueue::MockTaskQueue

Source/ThirdParty/WebRTC/5414/Include/audio/voip/test/mock_task_queue.h, строка 26 · function

```
webrtc::MockTaskQueue::MockTaskQueue()
```

AST · строки 26–26

```
26 Инициализирует — : current_(this)
26 Пустое тело функции.
```

<a id="sym-1986186"></a>

## webrtc::MockTaskQueue::Delete

Source/ThirdParty/WebRTC/5414/Include/audio/voip/test/mock_task_queue.h, строка 30 · function

```
void webrtc::MockTaskQueue::Delete()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1986187"></a>

## webrtc::MockTaskQueueFactory::MockTaskQueueFactory

Source/ThirdParty/WebRTC/5414/Include/audio/voip/test/mock_task_queue.h, строка 38 · function

```
webrtc::MockTaskQueueFactory::MockTaskQueueFactory(MockTaskQueue * task_queue)
```

AST · строки 38–39

```
39 Инициализирует — : task_queue_(task_queue)
39 Пустое тело функции.
```

<a id="sym-1986188"></a>

## webrtc::MockTaskQueueFactory::CreateTaskQueue

Source/ThirdParty/WebRTC/5414/Include/audio/voip/test/mock_task_queue.h, строка 41 · function

```
std::unique_ptr<TaskQueueBase,TaskQueueDeleter> webrtc::MockTaskQueueFactory::CreateTaskQueue(absl::string_view name,Priority priority) const
```

AST · строки 41–47

```
46 Возвращает std::unique_ptr<TaskQueueBase, TaskQueueDeleter>(task_queue_)
```

<a id="sym-1986189"></a>

## webrtc::VoipCore::VoipCore

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 56 · prototype

```
webrtc::VoipCore::VoipCore(rtc::scoped_refptr<AudioEncoderFactory> encoder_factory,rtc::scoped_refptr<AudioDecoderFactory> decoder_factory,std::unique_ptr<TaskQueueFactory> task_queue_factory,rtc::scoped_refptr<AudioDeviceModule> audio_device_module,rtc::scoped_refptr<AudioProcessing> audio_processing)
```

Комментарий исходника

```
Construct VoipCore with provided arguments.
```

<a id="sym-1986190"></a>

## webrtc::VoipCore::~VoipCore

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 61 · prototype

```
webrtc::VoipCore::~VoipCore()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986191"></a>

## webrtc::VoipCore::Base

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 64 · function

```
VoipBase & webrtc::VoipCore::Base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 64–64

```
64 Возвращает *this
```

<a id="sym-1986192"></a>

## webrtc::VoipCore::Network

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 65 · function

```
VoipNetwork & webrtc::VoipCore::Network()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 65–65

```
65 Возвращает *this
```

<a id="sym-1986193"></a>

## webrtc::VoipCore::Codec

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 66 · function

```
VoipCodec & webrtc::VoipCore::Codec()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 66–66

```
66 Возвращает *this
```

<a id="sym-1986194"></a>

## webrtc::VoipCore::Dtmf

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 67 · function

```
VoipDtmf & webrtc::VoipCore::Dtmf()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 67–67

```
67 Возвращает *this
```

<a id="sym-1986195"></a>

## webrtc::VoipCore::Statistics

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 68 · function

```
VoipStatistics & webrtc::VoipCore::Statistics()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 68–68

```
68 Возвращает *this
```

<a id="sym-1986196"></a>

## webrtc::VoipCore::VolumeControl

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 69 · function

```
VoipVolumeControl & webrtc::VoipCore::VolumeControl()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 69–69

```
69 Возвращает *this
```

<a id="sym-1986197"></a>

## webrtc::VoipCore::CreateChannel

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 72 · prototype

```
ChannelId webrtc::VoipCore::CreateChannel(Transport * transport,absl::optional<uint32_t> local_ssrc)
```

Комментарий исходника

```
Implements VoipBase interfaces.
```

<a id="sym-1986198"></a>

## webrtc::VoipCore::ReleaseChannel

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 74 · prototype

```
VoipResult webrtc::VoipCore::ReleaseChannel(ChannelId channel_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986199"></a>

## webrtc::VoipCore::StartSend

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 75 · prototype

```
VoipResult webrtc::VoipCore::StartSend(ChannelId channel_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986200"></a>

## webrtc::VoipCore::StopSend

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 76 · prototype

```
VoipResult webrtc::VoipCore::StopSend(ChannelId channel_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986201"></a>

## webrtc::VoipCore::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 77 · prototype

```
VoipResult webrtc::VoipCore::StartPlayout(ChannelId channel_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986202"></a>

## webrtc::VoipCore::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 78 · prototype

```
VoipResult webrtc::VoipCore::StopPlayout(ChannelId channel_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986203"></a>

## webrtc::VoipCore::ReceivedRTPPacket

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 81 · prototype

```
VoipResult webrtc::VoipCore::ReceivedRTPPacket(ChannelId channel_id,rtc::ArrayView<const uint8_t> rtp_packet)
```

Комментарий исходника

```
Implements VoipNetwork interfaces.
```

<a id="sym-1986204"></a>

## webrtc::VoipCore::ReceivedRTCPPacket

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 84 · prototype

```
VoipResult webrtc::VoipCore::ReceivedRTCPPacket(ChannelId channel_id,rtc::ArrayView<const uint8_t> rtcp_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986205"></a>

## webrtc::VoipCore::SetSendCodec

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 89 · prototype

```
VoipResult webrtc::VoipCore::SetSendCodec(ChannelId channel_id,int payload_type,const SdpAudioFormat & encoder_format)
```

Комментарий исходника

```
Implements VoipCodec interfaces.
```

<a id="sym-1986206"></a>

## webrtc::VoipCore::SetReceiveCodecs

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 92 · prototype

```
VoipResult webrtc::VoipCore::SetReceiveCodecs(ChannelId channel_id,const std::map<int,SdpAudioFormat> & decoder_specs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986207"></a>

## webrtc::VoipCore::RegisterTelephoneEventType

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 97 · prototype

```
VoipResult webrtc::VoipCore::RegisterTelephoneEventType(ChannelId channel_id,int rtp_payload_type,int sample_rate_hz)
```

Комментарий исходника

```
Implements VoipDtmf interfaces.
```

<a id="sym-1986208"></a>

## webrtc::VoipCore::SendDtmfEvent

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 100 · prototype

```
VoipResult webrtc::VoipCore::SendDtmfEvent(ChannelId channel_id,DtmfEvent dtmf_event,int duration_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986209"></a>

## webrtc::VoipCore::GetIngressStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 105 · prototype

```
VoipResult webrtc::VoipCore::GetIngressStatistics(ChannelId channel_id,IngressStatistics & ingress_stats)
```

Комментарий исходника

```
Implements VoipStatistics interfaces.
```

<a id="sym-1986210"></a>

## webrtc::VoipCore::GetChannelStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 107 · prototype

```
VoipResult webrtc::VoipCore::GetChannelStatistics(ChannelId channe_id,ChannelStatistics & channel_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986211"></a>

## webrtc::VoipCore::SetInputMuted

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 111 · prototype

```
VoipResult webrtc::VoipCore::SetInputMuted(ChannelId channel_id,bool enable)
```

Комментарий исходника

```
Implements VoipVolumeControl interfaces.
```

<a id="sym-1986212"></a>

## webrtc::VoipCore::GetInputVolumeInfo

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 112 · prototype

```
VoipResult webrtc::VoipCore::GetInputVolumeInfo(ChannelId channel_id,VolumeInfo & volume_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986213"></a>

## webrtc::VoipCore::GetOutputVolumeInfo

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 114 · prototype

```
VoipResult webrtc::VoipCore::GetOutputVolumeInfo(ChannelId channel_id,VolumeInfo & volume_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986214"></a>

## webrtc::VoipCore::InitializeIfNeeded

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 126 · prototype

```
bool webrtc::VoipCore::InitializeIfNeeded()
```

Комментарий исходника

```
Initialize ADM and default audio device if needed.
Returns true if ADM is successfully initialized or already in such state
(e.g called more than once). Returns false when ADM fails to initialize
which would presumably render further processing useless. Note that such
failure won't necessarily succeed in next initialization attempt as it
would mean changing the ADM implementation. From Android N and onwards, the
mobile app may not be able to gain microphone access when in background
mode. Therefore it would be better to delay the logic as late as possible.
```

<a id="sym-1986215"></a>

## webrtc::VoipCore::GetChannel

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 130 · prototype

```
rtc::scoped_refptr<AudioChannel> webrtc::VoipCore::GetChannel(ChannelId channel_id)
```

Комментарий исходника

```
Fetches the corresponding AudioChannel assigned with given `channel`.
Returns nullptr if not found.
```

<a id="sym-1986216"></a>

## webrtc::VoipCore::UpdateAudioTransportWithSenders

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 136 · prototype

```
bool webrtc::VoipCore::UpdateAudioTransportWithSenders()
```

Комментарий исходника

```
Updates AudioTransportImpl with a new set of actively sending AudioSender
(AudioEgress). This needs to be invoked whenever StartSend/StopSend is
involved by caller. Returns false when the selected audio device fails to
initialize where it can't expect to deliver any audio input sample.
```

<a id="sym-1986217"></a>

## webrtc::VoipCore::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 161 · prototype

```
int next_channel_id_ webrtc::VoipCore::RTC_GUARDED_BY(lock_)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986218"></a>

## webrtc::VoipCore::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 166 · prototype

```
std::unordered_map<ChannelId,rtc::scoped_refptr<AudioChannel>> channels_ webrtc::VoipCore::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1986219"></a>

## webrtc::VoipCore::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/voip/voip_core.h, строка 169 · prototype

```
bool initialized_ webrtc::VoipCore::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Boolean flag to ensure initialization only occurs once.
```

<a id="sym-1986220"></a>

## base::allocator::IsAllocatorInitialized

Source/ThirdParty/WebRTC/5414/Include/base/allocator/allocator_check.h, строка 13 · prototype

```
BASE_EXPORT bool base::allocator::IsAllocatorInitialized()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986221"></a>

## base::allocator::ReleaseFreeMemory

Source/ThirdParty/WebRTC/5414/Include/base/allocator/allocator_extension.h, строка 18 · prototype

```
BASE_EXPORT void base::allocator::ReleaseFreeMemory()
```

Комментарий исходника

```
Request that the allocator release any free memory it knows about to the
system.
```

<a id="sym-1986222"></a>

## base::allocator::dispatcher::InstallStandardAllocatorHooks

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/dispatcher.h, строка 15 · prototype

```
void BASE_EXPORT base::allocator::dispatcher::InstallStandardAllocatorHooks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986223"></a>

## base::allocator::dispatcher::RemoveStandardAllocatorHooksForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/dispatcher.h, строка 16 · prototype

```
void BASE_EXPORT base::allocator::dispatcher::RemoveStandardAllocatorHooksForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986224"></a>

## base::allocator::dispatcher::Dispatcher::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/dispatcher.h, строка 28 · prototype

```
Dispatcher & base::allocator::dispatcher::Dispatcher::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986225"></a>

## base::allocator::dispatcher::Dispatcher::Dispatcher

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/dispatcher.h, строка 30 · prototype

```
base::allocator::dispatcher::Dispatcher::Dispatcher()
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается Dispatcher(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1986226"></a>

## base::allocator::dispatcher::Dispatcher::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/dispatcher.h, строка 51 · function

```
void base::allocator::dispatcher::Dispatcher::Initialize(const std::tuple<ObserverTypes...> & observers)
```

AST · строки 51–55

```
54 Вызывает Initialize(internal::GetNotificationHooks(observers))
```

<a id="sym-1986227"></a>

## base::allocator::dispatcher::Dispatcher::InitializeForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/dispatcher.h, строка 61 · function

```
void base::allocator::dispatcher::Dispatcher::InitializeForTesting(ObserverType * observer)
```

AST · строки 61–63

```
62 Вызывает Initialize(std::make_tuple(observer))
```

<a id="sym-1986228"></a>

## base::allocator::dispatcher::Dispatcher::ResetForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/dispatcher.h, строка 65 · prototype

```
void base::allocator::dispatcher::Dispatcher::ResetForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986229"></a>

## base::allocator::dispatcher::Dispatcher::~Dispatcher

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/dispatcher.h, строка 72 · prototype

```
base::allocator::dispatcher::Dispatcher::~Dispatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986230"></a>

## base::allocator::dispatcher::Dispatcher::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/dispatcher.h, строка 74 · prototype

```
void base::allocator::dispatcher::Dispatcher::Initialize(const internal::DispatchData & dispatch_data)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 62](symbols-1987.md#sym-1986227)

<a id="sym-1986231"></a>

## base::allocator::dispatcher::internal::DoInitialize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 26 · function

```
void base::allocator::dispatcher::internal::DoInitialize(DispatcherType & dispatcher,CheckObserverPredicate check_observer,const VerifiedObservers & verified_observers,const UnverifiedObservers & unverified_observers,std::index_sequence<IndicesToSelect...> indices)
```

AST · строки 26–64

```
31 Если (CurrentIndex < std::tuple_size<UnverifiedObservers>::value)
33   Если (check_observer(std::get<CurrentIndex>(unverified_observers)))
36     Вызывает DoInitialize<CurrentIndex + 1>( dispatcher, check_observer, verified_observers, unverified_observers, std::index_sequence<IndicesToSelect..., CurrentIndex>{})
39   Иначе
42     Вызывает DoInitialize<CurrentIndex + 1>(dispatcher, check_observer, verified_observers, unverified_observers, indices)
46 Иначе
46   Если (CurrentIndex == std::tuple_size<UnverifiedObservers>::value)
51     Объявляет — auto observers = std::tuple_cat( verified_observers, std::make_tuple(std::get<IndicesToSelect>(unverified_observers)...));
57     Операция — static_assert(std::tuple_size<decltype(observers)>::value <= configuration::kMaximumNumberOfObservers);
59     Операция — static_assert(sizeof...(IndicesToSelect) <= configuration::kMaximumNumberOfOptionalObservers);
62     Вызывает dispatcher.Initialize(std::move(observers))
```

<a id="sym-1986232"></a>

## base::allocator::dispatcher::Initializer::Initializer

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 94 · prototype

```
base::allocator::dispatcher::Initializer::Initializer()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986233"></a>

## base::allocator::dispatcher::Initializer::Initializer

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 95 · function

```
base::allocator::dispatcher::Initializer::Initializer(MandatoryObservers mandatory_observers,OptionalObservers optional_observers)
```

AST · строки 95–98

```
97 Инициализирует — : mandatory_observers_(std::move(mandatory_observers)), optional_observers_(std::move(optional_observers))
98 Пустое тело функции.
```

<a id="sym-1986234"></a>

## base::allocator::dispatcher::Initializer::SetMandatoryObservers

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 109 · function

```
Initializer<std::tuple<NewMandatoryObservers * ...>,OptionalObservers> base::allocator::dispatcher::Initializer::SetMandatoryObservers(NewMandatoryObservers * ...mandatory_observers) const
```

Границы Ctags · строки 109–111

```
110 Возвращает {std::make_tuple(mandatory_observers...), GetOptionalObservers()}
```

<a id="sym-1986235"></a>

## base::allocator::dispatcher::Initializer::AddMandatoryObservers

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 126 · function

```
Initializer<TupleCat<MandatoryObservers,std::tuple<AdditionalMandatoryObservers * ...>>,OptionalObservers> base::allocator::dispatcher::Initializer::AddMandatoryObservers(AdditionalMandatoryObservers * ...additional_mandatory_observers) const
```

Границы Ctags · строки 126–131

```
128 Возвращает {std::tuple_cat(GetMandatoryObservers(), std::make_tuple(additional_mandatory_observers...)), GetOptionalObservers()}
```

<a id="sym-1986236"></a>

## base::allocator::dispatcher::Initializer::SetOptionalObservers

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 147 · function

```
Initializer<MandatoryObservers,std::tuple<NewOptionalObservers * ...>> base::allocator::dispatcher::Initializer::SetOptionalObservers(NewOptionalObservers * ...optional_observers) const
```

Границы Ctags · строки 147–149

```
148 Возвращает {GetMandatoryObservers(), std::make_tuple(optional_observers...)}
```

<a id="sym-1986237"></a>

## base::allocator::dispatcher::Initializer::AddOptionalObservers

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 170 · function

```
Initializer<MandatoryObservers,TupleCat<OptionalObservers,std::tuple<AdditionalOptionalObservers * ...>>> base::allocator::dispatcher::Initializer::AddOptionalObservers(AdditionalOptionalObservers * ...additional_optional_observers) const
```

Границы Ctags · строки 170–175

```
172 Возвращает {GetMandatoryObservers(), std::tuple_cat(GetOptionalObservers(), std::make_tuple(additional_optional_observers...))}
```

<a id="sym-1986238"></a>

## base::allocator::dispatcher::Initializer::DoInitialize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 180 · function

```
void base::allocator::dispatcher::Initializer::DoInitialize(DispatcherType & dispatcher) const
```

AST · строки 180–184

```
181 Вызывает internal::DoInitialize<0>(dispatcher, internal::IsValidObserver{}, GetMandatoryObservers(), GetOptionalObservers(), {})
```

<a id="sym-1986239"></a>

## base::allocator::dispatcher::Initializer::GetMandatoryObservers

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 186 · function

```
const MandatoryObservers & base::allocator::dispatcher::Initializer::GetMandatoryObservers() const
```

Границы Ctags · строки 186–188

```
187 Возвращает mandatory_observers_
```

<a id="sym-1986240"></a>

## base::allocator::dispatcher::Initializer::GetOptionalObservers

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 190 · function

```
const OptionalObservers & base::allocator::dispatcher::Initializer::GetOptionalObservers() const
```

Границы Ctags · строки 190–192

```
191 Возвращает optional_observers_
```

<a id="sym-1986241"></a>

## base::allocator::dispatcher::CreateInitializer

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/initializer.h, строка 200 · function

```
Initializer<> base::allocator::dispatcher::CreateInitializer()
```

AST · строки 200–202

```
201 Возвращает {}
```

<a id="sym-1986242"></a>

## base::allocator::dispatcher::internal::DispatchData::SetAllocationObserverHooks

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatch_data.h, строка 35 · prototype

```
DispatchData & base::allocator::dispatcher::internal::DispatchData::SetAllocationObserverHooks(AllocationObserverHook *,FreeObserverHook *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986243"></a>

## base::allocator::dispatcher::internal::DispatchData::GetAllocationObserverHook

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatch_data.h, строка 37 · prototype

```
AllocationObserverHook * base::allocator::dispatcher::internal::DispatchData::GetAllocationObserverHook() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986244"></a>

## base::allocator::dispatcher::internal::DispatchData::GetFreeObserverHook

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatch_data.h, строка 38 · prototype

```
FreeObserverHook * base::allocator::dispatcher::internal::DispatchData::GetFreeObserverHook() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986245"></a>

## base::allocator::dispatcher::internal::DispatchData::SetAllocatorDispatch

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatch_data.h, строка 48 · prototype

```
DispatchData & base::allocator::dispatcher::internal::DispatchData::SetAllocatorDispatch(AllocatorDispatch * allocator_dispatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986246"></a>

## base::allocator::dispatcher::internal::DispatchData::GetAllocatorDispatch

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatch_data.h, строка 49 · prototype

```
AllocatorDispatch * base::allocator::dispatcher::internal::DispatchData::GetAllocatorDispatch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1986247"></a>

## base::allocator::dispatcher::internal::PerformObserverCheck

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 36 · function

```
void base::allocator::dispatcher::internal::PerformObserverCheck(const std::tuple<ObserverTypes...> & observers,std::index_sequence<Indices...>,CheckObserverPredicate check_observer)
```

AST · строки 36–40

```
39 Операция — ((DCHECK(check_observer(std::get<Indices>(observers)))), ...)
```

<a id="sym-1986248"></a>

## base::allocator::dispatcher::internal::PerformAllocationNotification

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 43 · function

```
ALWAYS_INLINE void base::allocator::dispatcher::internal::PerformAllocationNotification(const std::tuple<ObserverTypes...> & observers,std::index_sequence<Indices...>,void * address,size_t size,AllocationSubsystem subSystem,const char * type_name)
```

AST · строки 43–53

```
50 Операция — ((std::get<Indices>(observers)->OnAllocation(address, size, subSystem, type_name)), ...)
```

<a id="sym-1986249"></a>

## base::allocator::dispatcher::internal::PerformFreeNotification

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 56 · function

```
ALWAYS_INLINE void base::allocator::dispatcher::internal::PerformFreeNotification(const std::tuple<ObserverTypes...> & observers,std::index_sequence<Indices...>,void * address)
```

AST · строки 56–61

```
60 Операция — ((std::get<Indices>(observers)->OnFree(address)), ...)
```

<a id="sym-1986250"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::GetNotificationHooks

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 77 · function

```
DispatchData base::allocator::dispatcher::internal::DispatcherImpl::GetNotificationHooks(std::tuple<ObserverTypes * ...> observers)
```

AST · строки 77–84

```
79 Записывает в s_observers значение std::move(observers)
81 Вызывает PerformObserverCheck(s_observers, AllObservers{}, IsValidObserver{})
83 Возвращает CreateDispatchData()
```

<a id="sym-1986251"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::CreateDispatchData

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 87 · function

```
DispatchData base::allocator::dispatcher::internal::DispatcherImpl::CreateDispatchData()
```

AST с фрагментами · строки 87–97

```
88 Возвращает DispatchData()
89 Ветка препроцессора — #if BUILDFLAG(USE_PARTITION_ALLOC)
90   Фрагмент с неоднозначным синтаксисом — .SetAllocationObserverHooks(&PartitionAllocatorAllocationHook, &PartitionAllocatorFreeHook)
93 Ветка препроцессора — #if BUILDFLAG(USE_ALLOCATOR_SHIM)
94   Фрагмент с неоднозначным синтаксисом — .SetAllocatorDispatch(&allocator_dispatch_)
96 Операция — ;
```

<a id="sym-1986252"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::PartitionAllocatorAllocationHook

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 100 · function

```
void base::allocator::dispatcher::internal::DispatcherImpl::PartitionAllocatorAllocationHook(void * address,size_t size,const char * type_name)
```

Передаёт управление DoNotifyAllocation с аргументами address, size, AllocationSubsystem::kPartitionAllocator, type_name. Сам вызов записан как отдельная инструкция.

AST · строки 100–105

```
103 Вызывает DoNotifyAllocation(address, size, AllocationSubsystem::kPartitionAllocator, type_name)
```

<a id="sym-1986253"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::PartitionAllocatorFreeHook

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 107 · function

```
void base::allocator::dispatcher::internal::DispatcherImpl::PartitionAllocatorFreeHook(void * address)
```

Передаёт управление DoNotifyFree с аргументами address. Сам вызов записан как отдельная инструкция.

AST · строки 107–109

```
108 Вызывает DoNotifyFree(address)
```

<a id="sym-1986254"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::AllocFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 113 · function

```
void * base::allocator::dispatcher::internal::DispatcherImpl::AllocFn(const AllocatorDispatch * self,size_t size,void * context)
```

AST · строки 113–122

```
116 Объявляет — ReentryGuard guard;
117 Объявляет — void* const address = self->next->alloc_function(self->next, size, context);
118 Если (LIKELY(guard))
119   Вызывает DoNotifyAllocation(address, size, AllocationSubsystem::kAllocatorShim)
121 Возвращает address
```

<a id="sym-1986255"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::AllocUncheckedFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 124 · function

```
void * base::allocator::dispatcher::internal::DispatcherImpl::AllocUncheckedFn(const AllocatorDispatch * self,size_t size,void * context)
```

AST · строки 124–134

```
127 Объявляет — ReentryGuard guard;
128 Объявляет — void* const address = self->next->alloc_unchecked_function(self->next, size, context);
130 Если (LIKELY(guard))
131   Вызывает DoNotifyAllocation(address, size, AllocationSubsystem::kAllocatorShim)
133 Возвращает address
```

<a id="sym-1986256"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::AllocZeroInitializedFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 136 · function

```
void * base::allocator::dispatcher::internal::DispatcherImpl::AllocZeroInitializedFn(const AllocatorDispatch * self,size_t n,size_t size,void * context)
```

AST · строки 136–148

```
140 Объявляет — ReentryGuard guard;
141 Объявляет — void* const address = self->next->alloc_zero_initialized_function( self->next, n, size, context);
143 Если (LIKELY(guard))
144   Вызывает DoNotifyAllocation(address, n * size, AllocationSubsystem::kAllocatorShim)
147 Возвращает address
```

<a id="sym-1986257"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::AllocAlignedFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 150 · function

```
void * base::allocator::dispatcher::internal::DispatcherImpl::AllocAlignedFn(const AllocatorDispatch * self,size_t alignment,size_t size,void * context)
```

AST · строки 150–161

```
154 Объявляет — ReentryGuard guard;
155 Объявляет — void* const address = self->next->alloc_aligned_function( self->next, alignment, size, context);
157 Если (LIKELY(guard))
158   Вызывает DoNotifyAllocation(address, size, AllocationSubsystem::kAllocatorShim)
160 Возвращает address
```

<a id="sym-1986258"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::ReallocFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 163 · function

```
void * base::allocator::dispatcher::internal::DispatcherImpl::ReallocFn(const AllocatorDispatch * self,void * address,size_t size,void * context)
```

AST · строки 163–182

```
167 Объявляет — ReentryGuard guard;
174 Вызывает DoNotifyFree(address)
175 Объявляет — void* const reallocated_address = self->next->realloc_function(self->next, address, size, context);
177 Если (LIKELY(guard))
178   Вызывает DoNotifyAllocation(reallocated_address, size, AllocationSubsystem::kAllocatorShim)
181 Возвращает reallocated_address
```

<a id="sym-1986259"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::FreeFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 184 · function

```
void base::allocator::dispatcher::internal::DispatcherImpl::FreeFn(const AllocatorDispatch * self,void * address,void * context)
```

AST · строки 184–196

```
194 Вызывает DoNotifyFree(address)
195 Вызывает self->next->free_function(self->next, address, context)
```

<a id="sym-1986260"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::GetSizeEstimateFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 198 · function

```
size_t base::allocator::dispatcher::internal::DispatcherImpl::GetSizeEstimateFn(const AllocatorDispatch * self,void * address,void * context)
```

Возвращает результат self->next->get_size_estimate_function с аргументами self->next, address, context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–202

```
201 Возвращает self->next->get_size_estimate_function(self->next, address, context)
```

<a id="sym-1986261"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::BatchMallocFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 204 · function

```
unsigned base::allocator::dispatcher::internal::DispatcherImpl::BatchMallocFn(const AllocatorDispatch * self,size_t size,void ** results,unsigned num_requested,void * context)
```

AST · строки 204–219

```
209 Объявляет — ReentryGuard guard;
210 Объявляет — unsigned const num_allocated = self->next->batch_malloc_function( self->next, size, results, num_requested, context);
212 Если (LIKELY(guard))
213   Цикл — for (unsigned i = 0; i < num_allocated; ++i)
214     Вызывает DoNotifyAllocation(results[i], size, AllocationSubsystem::kAllocatorShim)
218 Возвращает num_allocated
```

<a id="sym-1986262"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::BatchFreeFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 221 · function

```
void base::allocator::dispatcher::internal::DispatcherImpl::BatchFreeFn(const AllocatorDispatch * self,void ** to_be_freed,unsigned num_to_be_freed,void * context)
```

AST · строки 221–232

```
227 Цикл — for (unsigned i = 0; i < num_to_be_freed; ++i)
228   Вызывает DoNotifyFree(to_be_freed[i])
230 Вызывает self->next->batch_free_function(self->next, to_be_freed, num_to_be_freed, context)
```

<a id="sym-1986263"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::FreeDefiniteSizeFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 234 · function

```
void base::allocator::dispatcher::internal::DispatcherImpl::FreeDefiniteSizeFn(const AllocatorDispatch * self,void * address,size_t size,void * context)
```

AST · строки 234–242

```
240 Вызывает DoNotifyFree(address)
241 Вызывает self->next->free_definite_size_function(self->next, address, size, context)
```

<a id="sym-1986264"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::AlignedMallocFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 244 · function

```
void * base::allocator::dispatcher::internal::DispatcherImpl::AlignedMallocFn(const AllocatorDispatch * self,size_t size,size_t alignment,void * context)
```

AST · строки 244–255

```
248 Объявляет — ReentryGuard guard;
249 Объявляет — void* const address = self->next->aligned_malloc_function( self->next, size, alignment, context);
251 Если (LIKELY(guard))
252   Вызывает DoNotifyAllocation(address, size, AllocationSubsystem::kAllocatorShim)
254 Возвращает address
```

<a id="sym-1986265"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::AlignedReallocFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 257 · function

```
void * base::allocator::dispatcher::internal::DispatcherImpl::AlignedReallocFn(const AllocatorDispatch * self,void * address,size_t size,size_t alignment,void * context)
```

AST · строки 257–275

```
262 Объявляет — ReentryGuard guard;
268 Вызывает DoNotifyFree(address)
269 Записывает в address значение self->next->aligned_realloc_function(self->next, address, size, alignment, context)
271 Если (LIKELY(guard))
272   Вызывает DoNotifyAllocation(address, size, AllocationSubsystem::kAllocatorShim)
274 Возвращает address
```

<a id="sym-1986266"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::AlignedFreeFn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 277 · function

```
void base::allocator::dispatcher::internal::DispatcherImpl::AlignedFreeFn(const AllocatorDispatch * self,void * address,void * context)
```

AST · строки 277–284

```
282 Вызывает DoNotifyFree(address)
283 Вызывает self->next->aligned_free_function(self->next, address, context)
```

<a id="sym-1986267"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::DoNotifyAllocation

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 289 · function

```
ALWAYS_INLINE void base::allocator::dispatcher::internal::DispatcherImpl::DoNotifyAllocation(void * address,size_t size,AllocationSubsystem subSystem,const char * type_name=nullptr)
```

Передаёт управление PerformAllocationNotification с аргументами s_observers, AllObservers{}, address, size, subSystem, type_name. Сам вызов записан как отдельная инструкция.

AST · строки 289–296

```
294 Вызывает PerformAllocationNotification(s_observers, AllObservers{}, address, size, subSystem, type_name)
```

<a id="sym-1986268"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::DoNotifyFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 298 · function

```
ALWAYS_INLINE void base::allocator::dispatcher::internal::DispatcherImpl::DoNotifyFree(void * address)
```

Передаёт управление PerformFreeNotification с аргументами s_observers, AllObservers{}, address. Сам вызов записан как отдельная инструкция.

AST · строки 298–300

```
299 Вызывает PerformFreeNotification(s_observers, AllObservers{}, address)
```

<a id="sym-1986269"></a>

## base::allocator::dispatcher::internal::DispatcherImpl::GetNotificationHooks

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 332 · function

```
DispatchData base::allocator::dispatcher::internal::DispatcherImpl::GetNotificationHooks(std::tuple<>)
```

AST с фрагментами · строки 332–341

```
333 Возвращает DispatchData()
334 Ветка препроцессора — #if BUILDFLAG(USE_PARTITION_ALLOC)
335   Фрагмент с неоднозначным синтаксисом — .SetAllocationObserverHooks(nullptr, nullptr)
337 Ветка препроцессора — #if BUILDFLAG(USE_ALLOCATOR_SHIM)
338   Фрагмент с неоднозначным синтаксисом — .SetAllocatorDispatch(nullptr)
340 Операция — ;
```

<a id="sym-1986270"></a>

## base::allocator::dispatcher::internal::GetNotificationHooks

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/dispatcher_internal.h, строка 347 · function

```
DispatchData base::allocator::dispatcher::internal::GetNotificationHooks(std::tuple<ObserverTypes * ...> observers)
```

AST · строки 347–351

```
349 Возвращает DispatcherImpl<ObserverTypes...>::GetNotificationHooks( std::move(observers))
```

<a id="sym-1986271"></a>

## base::allocator::dispatcher::internal::LessEqual

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/tools.h, строка 12 · function

```
bool base::allocator::dispatcher::internal::LessEqual(size_t lhs,size_t rhs)
```

Результат определяет оператор <= для левого операнда lhs и правого операнда rhs.

AST · строки 12–14

```
13 Возвращает lhs <= rhs
```

<a id="sym-1986272"></a>

## base::allocator::dispatcher::internal::Equal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/tools.h, строка 16 · function

```
bool base::allocator::dispatcher::internal::Equal(size_t lhs,size_t rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 16–18

```
17 Возвращает lhs == rhs
```

<a id="sym-1986273"></a>

## base::allocator::dispatcher::internal::IsValidObserver::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/internal/tools.h, строка 22 · function

```
bool base::allocator::dispatcher::internal::IsValidObserver::operator ()(T const * ptr) const
```

Результат определяет оператор != для левого операнда ptr и правого операнда nullptr.

AST · строки 22–24

```
23 Возвращает ptr != nullptr
```

<a id="sym-1986274"></a>

## base::allocator::dispatcher::ReentryGuard::ReentryGuard

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/reentry_guard.h, строка 29 · function

```
base::allocator::dispatcher::ReentryGuard::ReentryGuard()
```

AST · строки 29–31

```
29 Инициализирует — : allowed_(!pthread_getspecific(entered_key_))
30 Вызывает pthread_setspecific(entered_key_, reinterpret_cast<void*>(true))
```

<a id="sym-1986275"></a>

## base::allocator::dispatcher::ReentryGuard::~ReentryGuard

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/reentry_guard.h, строка 33 · function

```
base::allocator::dispatcher::ReentryGuard::~ReentryGuard()
```

AST · строки 33–36

```
34 Если (LIKELY(allowed_))
35   Вызывает pthread_setspecific(entered_key_, nullptr)
```

<a id="sym-1986276"></a>

## base::allocator::dispatcher::ReentryGuard::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/reentry_guard.h, строка 38 · function

```
base::allocator::dispatcher::ReentryGuard::operator bool() const
```

Границы Ctags · строки 38–38

```
38 Возвращает allowed_
```

<a id="sym-1986277"></a>

## base::allocator::dispatcher::ReentryGuard::InitTLSSlot

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/reentry_guard.h, строка 44 · prototype

```
void base::allocator::dispatcher::ReentryGuard::InitTLSSlot()
```

Комментарий исходника

```
This function must be called in very early of the process start-up in
order to acquire a low TLS slot number because glibc TLS implementation
will require a malloc call to allocate storage for a higher slot number
(>= PTHREAD_KEY_2NDLEVEL_SIZE == 32).  c.f. heap_profiling::InitTLSSlot.
```

<a id="sym-1986278"></a>

## base::allocator::dispatcher::testing::DispatcherTest::DispatcherTest

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/testing/dispatcher_test.h, строка 18 · prototype

```
base::allocator::dispatcher::testing::DispatcherTest::DispatcherTest()
```

Комментарий исходника

```
Perform some commonly required initialization, at them moment
- Initialize the TLS slot for the ReentryGuard
```

<a id="sym-1986279"></a>

## base::allocator::dispatcher::testing::CreateTupleOfPointers

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/testing/tools.h, строка 37 · function

```
internal::DefineTupleFromSingleType<Size,Type * >::type base::allocator::dispatcher::testing::CreateTupleOfPointers(std::array<Type,Size> & items,std::index_sequence<Indices...>)
```

AST · строки 37–40

```
39 Возвращает std::make_tuple((&items[Indices])...)
```

<a id="sym-1986280"></a>

## base::allocator::dispatcher::testing::CreateTupleOfPointers

Source/ThirdParty/WebRTC/5414/Include/base/allocator/dispatcher/testing/tools.h, строка 44 · function

```
internal::DefineTupleFromSingleType<Size,Type * >::type base::allocator::dispatcher::testing::CreateTupleOfPointers(std::array<Type,Size> & items)
```

Возвращает результат CreateTupleOfPointers с аргументами items, std::make_index_sequence<Size>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает CreateTupleOfPointers(items, std::make_index_sequence<Size>{})
```

<a id="sym-1986281"></a>

## partition_alloc::EarlyMallocZoneRegistration

Source/ThirdParty/WebRTC/5414/Include/base/allocator/early_zone_registration_mac.h, строка 22 · prototype

```
void partition_alloc::EarlyMallocZoneRegistration()
```

Комментарий исходника

```
Must be called *once*, *before* the process becomes multi-threaded.
```

<a id="sym-1986282"></a>

## partition_alloc::AllowDoublePartitionAllocZoneRegistration

Source/ThirdParty/WebRTC/5414/Include/base/allocator/early_zone_registration_mac.h, строка 33 · prototype

```
void partition_alloc::AllowDoublePartitionAllocZoneRegistration()
```

Комментарий исходника

```
Tricks the registration code to believe that PartitionAlloc was not already
registered. This allows a future library load to register PartitionAlloc's
zone as well, rather than bailing out.

This is mutually exclusive with EarlyMallocZoneRegistation(), and should
ideally be removed. Indeed, by allowing two zones to be registered, we still
end up with a split heap, and more memory usage.

This is a hack for crbug.com/1274236.
```

<a id="sym-1986283"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 31 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocDanglingPtr)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
See /docs/dangling_ptr.md

Usage:
--enable-features=PartitionAllocDanglingPtr:mode/crash
--enable-features=PartitionAllocDanglingPtr:mode/log_signature
```

<a id="sym-1986284"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 49 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocPCScan)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986285"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 52 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocPCScanBrowserOnly)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986286"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 53 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocPCScanRendererOnly)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986287"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 54 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocBackupRefPtrControl)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986288"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 55 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocLargeThreadCacheSize)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986289"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 56 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocLargeEmptySlotSpanRing)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986290"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 98 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocBackupRefPtr)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986291"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 112 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocPCScanMUAwareScheduler)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986292"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 113 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocPCScanStackScanning)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986293"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 114 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocDCScan)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986294"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 115 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocPCScanImmediateFreeing)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986295"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 116 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocPCScanEagerClearing)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986296"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 117 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocSortActiveSlotSpans)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986297"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_features.h, строка 118 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kPartitionAllocUseAlternateDistribution)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1986298"></a>

## base::allocator::RegisterPCScanStatsReporter

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_support.h, строка 20 · prototype

```
BASE_EXPORT void base::allocator::RegisterPCScanStatsReporter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986299"></a>

## base::allocator::StartThreadCachePeriodicPurge

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_support.h, строка 24 · prototype

```
BASE_EXPORT void base::allocator::StartThreadCachePeriodicPurge()
```

Комментарий исходника

```
Starts a periodic timer on the current thread to purge all thread caches.
```

<a id="sym-1986300"></a>

## base::allocator::StartMemoryReclaimer

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_support.h, строка 26 · prototype

```
BASE_EXPORT void base::allocator::StartMemoryReclaimer(scoped_refptr<SequencedTaskRunner> task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986301"></a>

## base::allocator::ProposeSyntheticFinchTrials

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_support.h, строка 29 · prototype

```
BASE_EXPORT std::map<std::string,std::string> base::allocator::ProposeSyntheticFinchTrials()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986302"></a>

## base::allocator::InstallDanglingRawPtrChecks

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_support.h, строка 37 · prototype

```
BASE_EXPORT void base::allocator::InstallDanglingRawPtrChecks()
```

Комментарий исходника

```
Install handlers for when dangling raw_ptr(s) have been detected. This prints
two StackTraces. One where the memory is freed, one where the last dangling
raw_ptr stopped referencing it.

This is currently effective, only when compiled with
`enable_dangling_raw_ptr_checks` build flag.
```

<a id="sym-1986303"></a>

## base::allocator::InstallUnretainedDanglingRawPtrChecks

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_alloc_support.h, строка 38 · prototype

```
BASE_EXPORT void base::allocator::InstallUnretainedDanglingRawPtrChecks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986304"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_pool_manager.h, строка 49 · function

```
meta:class partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
(64bit version)
AddressPoolManager takes a reserved virtual address space and manages address
space allocation.

AddressPoolManager (currently) supports up to 3 pools. Each pool manages a
contiguous reserved address space. Alloc() takes a pool_handle and returns
address regions from the specified pool. Free() also takes a pool_handle and
returns the address region back to the manager.

(32bit version)
AddressPoolManager wraps AllocPages and FreePages and remembers allocated
address regions using bitmaps. IsManagedByPartitionAllocBRPPool and
IsManagedByPartitionAllocRegularPool use the bitmaps to judge whether a given
address is in a pool that supports BackupRefPtr or in a pool that doesn't.
All PartitionAlloc allocations must be in either of the pools.
```

<a id="sym-1986305"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_pool_manager_bitmap.h, строка 33 · function

```
meta:class partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
AddressPoolManagerBitmap is a set of bitmaps that track whether a given
address is in a pool that supports BackupRefPtr, or in a pool that doesn't
support it. All PartitionAlloc allocations must be in either of the pools.

This code is specific to 32-bit systems.
```

<a id="sym-1986306"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 19 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Calculates a random preferred mapping address. In calculating an address, we
balance good ASLR against not fragmenting the address space too badly.
```

<a id="sym-1986307"></a>

## partition_alloc::internal::AslrAddress

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 24 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::AslrAddress(uintptr_t mask)
```

AST · строки 24–26

```
25 Возвращает mask & PageAllocationGranularityBaseMask()
```

<a id="sym-1986308"></a>

## partition_alloc::internal::AslrMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 28 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::AslrMask(uintptr_t bits)
```

AST · строки 28–30

```
29 Возвращает AslrAddress((1ULL << bits) - 1ULL)
```

<a id="sym-1986309"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 49 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrAddress с аргументами 0x007fffffffffULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–51

```
50 Возвращает AslrAddress(0x007fffffffffULL)
```

<a id="sym-1986310"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 53 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0x7e8000000000ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает AslrAddress(0x7e8000000000ULL)
```

<a id="sym-1986311"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 63 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 47. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает AslrMask(47)
```

<a id="sym-1986312"></a>

## partition_alloc::internal::ASLRMaskBefore8_10

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 66 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMaskBefore8_10()
```

Возвращает результат AslrMask с аргументами 43. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает AslrMask(43)
```

<a id="sym-1986313"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 70 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

AST · строки 70–72

```
71 Возвращает 0x80000000ULL
```

<a id="sym-1986314"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 90 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 38. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает AslrMask(38)
```

<a id="sym-1986315"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 94 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0x10000000000ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–103

```
102 Возвращает AslrAddress(0x10000000000ULL)
```

<a id="sym-1986316"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 111 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 46. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–113

```
112 Возвращает AslrMask(46)
```

<a id="sym-1986317"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 114 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает AslrAddress(0)
```

<a id="sym-1986318"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 124 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 30. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает AslrMask(30)
```

<a id="sym-1986319"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 127 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0x20000000ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–129

```
128 Возвращает AslrAddress(0x20000000ULL)
```

<a id="sym-1986320"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 138 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 38. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–140

```
139 Возвращает AslrMask(38)
```

<a id="sym-1986321"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 142 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0x1000000000ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–144

```
143 Возвращает AslrAddress(0x1000000000ULL)
```

<a id="sym-1986322"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 150 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 38. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–152

```
151 Возвращает AslrMask(38)
```

<a id="sym-1986323"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 153 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0x1000000000ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает AslrAddress(0x1000000000ULL)
```

<a id="sym-1986324"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 166 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 30. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–168

```
167 Возвращает AslrMask(30)
```

<a id="sym-1986325"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 169 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0x400000000000ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–171

```
170 Возвращает AslrAddress(0x400000000000ULL)
```

<a id="sym-1986326"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 176 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 42. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–178

```
177 Возвращает AslrMask(42)
```

<a id="sym-1986327"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 179 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–181

```
180 Возвращает AslrAddress(0)
```

<a id="sym-1986328"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 186 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 46. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает AslrMask(46)
```

<a id="sym-1986329"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 189 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
190 Возвращает AslrAddress(0)
```

<a id="sym-1986330"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 200 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 40. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–202

```
201 Возвращает AslrMask(40)
```

<a id="sym-1986331"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 203 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–205

```
204 Возвращает AslrAddress(0)
```

<a id="sym-1986332"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 211 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 29. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–213

```
212 Возвращает AslrMask(29)
```

<a id="sym-1986333"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 214 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–216

```
215 Возвращает AslrAddress(0)
```

<a id="sym-1986334"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 222 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 30. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–224

```
223 Возвращает AslrMask(30)
```

<a id="sym-1986335"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 238 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0x80000000ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–240

```
239 Возвращает AslrAddress(0x80000000ULL)
```

<a id="sym-1986336"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 246 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0x90000000ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–248

```
247 Возвращает AslrAddress(0x90000000ULL)
```

<a id="sym-1986337"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 255 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0x20000000ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
256 Возвращает AslrAddress(0x20000000ULL)
```

<a id="sym-1986338"></a>

## partition_alloc::internal::ASLRMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 271 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLRMask()
```

Возвращает результат AslrMask с аргументами 30. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–273

```
272 Возвращает AslrMask(30)
```

<a id="sym-1986339"></a>

## partition_alloc::internal::ASLROffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_randomization.h, строка 274 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ASLROffset()
```

Возвращает результат AslrAddress с аргументами 0x20000000ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–276

```
275 Возвращает AslrAddress(0x20000000ULL)
```

<a id="sym-1986340"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/address_space_stats.h, строка 45 · function

```
meta:class partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Interface passed to `AddressPoolManager::DumpStats()` to mediate
for `AddressSpaceDumpProvider`.
```

<a id="sym-1986341"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/allocation_guard.h, строка 17 · function

```
meta:class partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Disallow allocations in the scope. Does not nest.
```

<a id="sym-1986342"></a>

## arm_bti_test_function

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/arm_bti_test_functions.h, строка 16 · prototype

```
int64_t arm_bti_test_function(int64_t)
```

Комментарий исходника

```
A valid BTI function. Jumping to this funtion should not cause any problem in
a BTI enabled environment.
```

<a id="sym-1986343"></a>

## arm_bti_test_function_invalid_offset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/arm_bti_test_functions.h, строка 22 · prototype

```
int64_t arm_bti_test_function_invalid_offset(int64_t)
```

Комментарий исходника

```
A function without proper BTI landing pad. Jumping here should crash the
program on systems which support BTI.
```

<a id="sym-1986344"></a>

## arm_bti_test_function_end

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/arm_bti_test_functions.h, строка 27 · prototype

```
void arm_bti_test_function_end(void)
```

Комментарий исходника

```
A simple function which immediately returns to sender.
```

<a id="sym-1986345"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 33 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986346"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 35 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986347"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 38 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986348"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 40 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986349"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 42 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986350"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 50 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986351"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 52 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986352"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 57 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986353"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 58 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986354"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 59 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986355"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/dangling_raw_ptr_checks.h, строка 61 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986356"></a>

## partition_alloc::internal::SwapOutProcessThreadCacheForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/extended_api.h, строка 17 · prototype

```
void partition_alloc::internal::SwapOutProcessThreadCacheForTesting(ThreadSafePartitionRoot * root)
```

Комментарий исходника

```
These two functions are unsafe to run if there are multiple threads running
in the process.

Disables the thread cache for the entire process, and replaces it with a
thread cache for |root|.
```

<a id="sym-1986357"></a>

## partition_alloc::internal::SwapInProcessThreadCacheForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/extended_api.h, строка 20 · prototype

```
void partition_alloc::internal::SwapInProcessThreadCacheForTesting(ThreadSafePartitionRoot * root)
```

Комментарий исходника

```
Disables the current thread cache, and replaces it with the default for the
process.
```

<a id="sym-1986358"></a>

## partition_alloc::internal::GetFreeSlotBitmapAddressForPointer

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap.h, строка 22 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::GetFreeSlotBitmapAddressForPointer(uintptr_t ptr)
```

AST · строки 22–25

```
23 Объявляет — uintptr_t super_page = ptr & kSuperPageBaseMask;
24 Возвращает SuperPageFreeSlotBitmapAddr(super_page)
```

<a id="sym-1986359"></a>

## partition_alloc::internal::GetFreeSlotBitmapCellPtrAndBitIndex

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap.h, строка 30 · function

```
PA_ALWAYS_INLINE std::pair<FreeSlotBitmapCellType *,size_t> partition_alloc::internal::GetFreeSlotBitmapCellPtrAndBitIndex(uintptr_t slot_start)
```

AST · строки 30–43

```
31 Объявляет — uintptr_t slot_superpage_offset = slot_start & kSuperPageOffsetMask;
32 Объявляет — uintptr_t superpage_bitmap_start = GetFreeSlotBitmapAddressForPointer(slot_start);
34 Объявляет — uintptr_t cell_addr = base::bits::AlignDown( superpage_bitmap_start + (slot_superpage_offset / kSmallestBucket) / CHAR_BIT, sizeof(FreeSlotBitmapCellType));
38 Вызывает PA_DCHECK(cell_addr < superpage_bitmap_start + kFreeSlotBitmapSize)
39 Объявляет — size_t bit_index = (slot_superpage_offset / kSmallestBucket) & kFreeSlotBitmapOffsetMask;
41 Вызывает PA_DCHECK(bit_index < kFreeSlotBitmapBitsPerCell)
42 Возвращает {reinterpret_cast<FreeSlotBitmapCellType*>(cell_addr), bit_index}
```

<a id="sym-1986360"></a>

## partition_alloc::internal::CellWithAOne

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap.h, строка 51 · function

```
PA_ALWAYS_INLINE FreeSlotBitmapCellType partition_alloc::internal::CellWithAOne(size_t n)
```

AST · строки 51–53

```
52 Возвращает static_cast<FreeSlotBitmapCellType>(1) << n
```

<a id="sym-1986361"></a>

## partition_alloc::internal::CellWithTrailingOnes

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap.h, строка 55 · function

```
PA_ALWAYS_INLINE FreeSlotBitmapCellType partition_alloc::internal::CellWithTrailingOnes(size_t n)
```

AST · строки 55–58

```
56 Возвращает (static_cast<FreeSlotBitmapCellType>(1) << n) - static_cast<FreeSlotBitmapCellType>(1)
```

<a id="sym-1986362"></a>

## partition_alloc::internal::FreeSlotBitmapSlotIsUsed

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap.h, строка 61 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::FreeSlotBitmapSlotIsUsed(uintptr_t slot_start)
```

AST · строки 61–64

```
62 Объявляет — auto [cell, bit_index] = GetFreeSlotBitmapCellPtrAndBitIndex(slot_start);
63 Возвращает (*cell & CellWithAOne(bit_index)) == 0
```

<a id="sym-1986363"></a>

## partition_alloc::internal::FreeSlotBitmapMarkSlotAsUsed

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap.h, строка 67 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::FreeSlotBitmapMarkSlotAsUsed(uintptr_t slot_start)
```

AST · строки 67–71

```
68 Вызывает PA_CHECK(!FreeSlotBitmapSlotIsUsed(slot_start))
69 Объявляет — auto [cell, bit_index] = GetFreeSlotBitmapCellPtrAndBitIndex(slot_start);
70 Обновляет *cell операцией &= с ~CellWithAOne(bit_index)
```

<a id="sym-1986364"></a>

## partition_alloc::internal::FreeSlotBitmapMarkSlotAsFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap.h, строка 74 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::FreeSlotBitmapMarkSlotAsFree(uintptr_t slot_start)
```

AST · строки 74–78

```
75 Вызывает PA_CHECK(FreeSlotBitmapSlotIsUsed(slot_start))
76 Объявляет — auto [cell, bit_index] = GetFreeSlotBitmapCellPtrAndBitIndex(slot_start);
77 Обновляет *cell операцией |= с CellWithAOne(bit_index)
```

<a id="sym-1986365"></a>

## partition_alloc::internal::FreeSlotBitmapReset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap.h, строка 83 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::FreeSlotBitmapReset(uintptr_t begin_addr,uintptr_t end_addr,uintptr_t slot_size)
```

AST · строки 83–134

```
86 Вызывает PA_DCHECK(begin_addr <= end_addr)
88 Вызывает PA_DCHECK((end_addr & (kSmallestBucket - 1)) == 0u)
89 Цикл — for (uintptr_t slot_start = begin_addr; slot_start < end_addr; slot_start += slot_size)
91   Объявляет — auto [cell, bit_index] = GetFreeSlotBitmapCellPtrAndBitIndex(slot_start);
92   Обновляет *cell операцией &= с ~CellWithAOne(bit_index)
95 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
97   Объявляет — auto [begin_cell, begin_bit_index] = GetFreeSlotBitmapCellPtrAndBitIndex(begin_addr);
99   Объявляет — auto [end_cell, end_bit_index] = GetFreeSlotBitmapCellPtrAndBitIndex(end_addr);
113   Если (begin_cell == end_cell)
114     Вызывает PA_DCHECK((*begin_cell & (~CellWithTrailingOnes(begin_bit_index) & CellWithTrailingOnes(end_bit_index))) == 0u)
118   Если (begin_bit_index != 0)
121     Вызывает PA_DCHECK((*begin_cell & ~CellWithTrailingOnes(begin_bit_index)) == 0u)
122     Операция — ++begin_cell
125   Если (end_bit_index != 0)
127     Вызывает PA_DCHECK((*end_cell & CellWithTrailingOnes(end_bit_index)) == 0u)
130   Цикл — for (FreeSlotBitmapCellType* cell = begin_cell; cell != end_cell; ++cell)
131     Вызывает PA_DCHECK(*cell == 0u)
```

<a id="sym-1986366"></a>

## partition_alloc::internal::ReservedFreeSlotBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap_constants.h, строка 31 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::ReservedFreeSlotBitmapSize()
```

AST · строки 31–37

```
32 Ветка препроцессора — #if BUILDFLAG(USE_FREESLOT_BITMAP)
33   Возвращает base::bits::AlignUp(kFreeSlotBitmapSize, PartitionPageSize())
34   Ветка препроцессора — #else
35     Возвращает 0
```

<a id="sym-1986367"></a>

## partition_alloc::internal::CommittedFreeSlotBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap_constants.h, строка 40 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::CommittedFreeSlotBitmapSize()
```

AST · строки 40–46

```
41 Ветка препроцессора — #if BUILDFLAG(USE_FREESLOT_BITMAP)
42   Возвращает base::bits::AlignUp(kFreeSlotBitmapSize, SystemPageSize())
43   Ветка препроцессора — #else
44     Возвращает 0
```

<a id="sym-1986368"></a>

## partition_alloc::internal::NumPartitionPagesPerFreeSlotBitmap

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap_constants.h, строка 49 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::NumPartitionPagesPerFreeSlotBitmap()
```

AST · строки 49–51

```
50 Возвращает ReservedFreeSlotBitmapSize() / PartitionPageSize()
```

<a id="sym-1986369"></a>

## partition_alloc::internal::SuperPageFreeSlotBitmapAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/freeslot_bitmap_constants.h, строка 54 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SuperPageFreeSlotBitmapAddr(uintptr_t super_page)
```

AST · строки 54–58

```
55 Вызывает PA_DCHECK(!(super_page % kSuperPageAlignment))
56 Возвращает super_page + PartitionPageSize() + (IsManagedByNormalBuckets(super_page) ? ReservedTagBitmapSize() : 0)
```

<a id="sym-1986370"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/gwp_asan_support.h, строка 110 · function

```
meta:class partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
This class allows GWP-ASan allocations to be backed by PartitionAlloc and,
consequently, protected by MiraclePtr.

GWP-ASan mainly operates at the system memory page granularity. During
process startup, it reserves a certain number of consecutive system pages.

The standard layout is as follows:

+-------------------+--------
|                   | ▲   ▲
|   system page 0   |(a) (c)
|                   | ▼   ▼
+-------------------+--------
|                   | ▲   ▲
|   system page 1   |(b)  |
|                   | ▼   |
+-------------------+--- (d)    (a) inaccessible
|                   | ▲   |     (b) accessible
|   system page 2   |(a)  |     (c) initial guard page
|                   | ▼   ▼     (d) allocation slot
+-------------------+--------
|                   | ▲   ▲
|   system page 3   |(b)  |
|                   | ▼   |
+-------------------+--- (d)
|                   | ▲   |
|   system page 4   |(a)  |
|                   | ▼   ▼
|-------------------|--------
|                   | ▲   ▲
|        ...        |(a) (d)

Unfortunately, PartitionAlloc can't provide GWP-ASan an arbitrary number of
consecutive allocation slots. Allocations need to be grouped into 2MB super
pages so that the allocation metadata can be easily located.

Below is the new layout:

+-----------------------------------
|                   |         ▲   ▲
|   system page 0   |         |   |
|                   |         |   |
+-------------------+         |   |
|                   |         |   |
|        ...        |        (e)  |
|                   |         |   |
+-------------------+-------  |   |
|                   | ▲   ▲   |   |
|  system page k-1  |(a) (c)  |   |
|                   | ▼   ▼   ▼   |
+-------------------+----------- (f)
|                   | ▲   ▲       |
|   system page k   |(b)  |       |
|                   | ▼   |       |
+-------------------+--- (d)      |
|                   | ▲   |       |
|  system page k+1  |(a)  |       |
|                   | ▼   ▼       |
+-------------------+-----------  |
|                   |             |    (a) inaccessible
|        ...        |             |    (b) accessible
|                   |             ▼    (c) initial guard page
+-----------------------------------   (d) allocation slot
|                   |         ▲   ▲    (e) super page metadata
|   system page m   |         |   |    (f) super page
|                   |         |   |    (g) pseudo allocation slot
+-------------------+-------  |   |
|                   |     ▲   |   |
|        ...        |     |  (e)  |
|                   |     |   |   |
+-------------------+--- (g)  |   |
|                   | ▲   |   |   |
| system page m+k-1 |(a)  |   |   |
|                   | ▼   ▼   ▼   |
+-------------------+----------- (f)
|                   | ▲   ▲       |
|  system page m+k  |(b)  |       |
|                   | ▼   |       |
+-------------------+--- (d)      |
|                   | ▲   |       |
| system page m+k+1 |(a)  |       |
|                   | ▼   ▼       |
+-------------------+-----------  |
|                   |             |
|        ...        |             |
|                   |             ▼
+-------------------+---------------

This means some allocation slots will be reserved to hold PA
metadata. We exclude these pseudo slots from the GWP-ASan free list so that
they are never used for anything other that storing the metadata.
```

<a id="sym-1986371"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/memory_reclaimer.h, строка 27 · function

```
meta:class partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Posts and handles memory reclaim tasks for PartitionAlloc.

PartitionAlloc users are responsible for scheduling and calling the
reclamation methods with their own timers / event loops.

Singleton as this runs as long as the process is alive, and
having multiple instances would be wasteful.
```

<a id="sym-1986372"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/oom.h, строка 25 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Terminates process. Should be called only for out of memory errors.
|size| is the size of the failed allocation, or 0 if not known.
Crash reporting classifies such crashes as OOM.
Must be allocation-safe.
```

<a id="sym-1986373"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/oom.h, строка 31 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Records the size of the allocation that caused the current OOM crash, for
consumption by Breakpad.
TODO: this can be removed when Breakpad is no longer supported.
```

<a id="sym-1986374"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/oom.h, строка 52 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
The crash is generated in a PA_NOINLINE function so that we can classify the
crash as an OOM solely by analyzing the stack trace. It is tagged as
PA_NOT_TAIL_CALLED to ensure that its parent function stays on the stack.
```

<a id="sym-1986375"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/oom_callback.h, строка 17 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Registers a callback to be invoked during an OOM_CRASH(). OOM_CRASH is
invoked by users of PageAllocator (including PartitionAlloc) to signify an
allocation failure from the platform.
```

<a id="sym-1986376"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/oom_callback.h, строка 21 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986377"></a>

## partition_alloc::PageAccessibilityConfiguration::PageAccessibilityConfiguration

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 37 · function

```
partition_alloc::PageAccessibilityConfiguration::PageAccessibilityConfiguration(Permissions permissions)
```

AST · строки 37–38

```
38 Инициализирует — : permissions(permissions), pkey(0)
38 Пустое тело функции.
```

<a id="sym-1986378"></a>

## partition_alloc::PageAccessibilityConfiguration::PageAccessibilityConfiguration

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 39 · function

```
partition_alloc::PageAccessibilityConfiguration::PageAccessibilityConfiguration(Permissions permissions,int pkey)
```

AST · строки 39–40

```
40 Инициализирует — : permissions(permissions), pkey(pkey)
40 Пустое тело функции.
```

<a id="sym-1986379"></a>

## partition_alloc::PageAccessibilityConfiguration::PageAccessibilityConfiguration

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 42 · function

```
partition_alloc::PageAccessibilityConfiguration::PageAccessibilityConfiguration(Permissions permissions)
```

AST · строки 42–43

```
43 Инициализирует — : permissions(permissions)
43 Пустое тело функции.
```

<a id="sym-1986380"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 76 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986381"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 105 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Allocates one or more pages.

The requested |address| is just a hint; the actual address returned may
differ. The returned address will be aligned to |align_offset| modulo |align|
bytes.

|length|, |align| and |align_offset| are in bytes, and must be a multiple of
|PageAllocationGranularity()|. |length| and |align| must be non-zero.
|align_offset| must be less than |align|. |align| must be a power of two.

If |address| is 0/nullptr, then a suitable and randomized address will be
chosen automatically.

|accessibility| controls the permission of the allocated pages.
PageAccessibilityConfiguration::kInaccessible means uncommitted.

|page_tag| is used on some platforms to identify the source of the
allocation. Use PageTag::kChromium as a catch-all category.

|file_descriptor_for_shared_alloc| is only used in mapping the shadow
pools to the same physical address as the real one in
PartitionAddressSpace::Init(). It should be ignored in other cases.

This call will return 0/nullptr if the allocation cannot be satisfied.
```

<a id="sym-1986382"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 111 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986383"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 117 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986384"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 123 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986385"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 139 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Frees one or more pages starting at |address| and continuing for |length|
bytes.

|address| and |length| must match a previous call to |AllocPages|. Therefore,
|address| must be aligned to |PageAllocationGranularity()| bytes, and
|length| must be a multiple of |PageAllocationGranularity()|.
```

<a id="sym-1986386"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 141 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986387"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 150 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Marks one or more system pages, starting at |address| with the given
|page_accessibility|. |length| must be a multiple of |SystemPageSize()|
bytes.

Returns true if the permission change succeeded. In most cases you must
|CHECK| the result.
```

<a id="sym-1986388"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 154 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986389"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 164 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Marks one or more system pages, starting at |address| with the given
|page_accessibility|. |length| must be a multiple of |SystemPageSize()|
bytes.

Performs a CHECK that the operation succeeds.
```

<a id="sym-1986390"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 168 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986391"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 205 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Decommits one or more system pages starting at |address| and continuing for
|length| bytes. |address| and |length| must be aligned to a system page
boundary.

This API will crash if the operation cannot be performed!

If disposition is PageAccessibilityDisposition::kRequireUpdate (recommended),
the decommitted pages will be made inaccessible before the call returns.
While it is always a programming error to access decommitted pages without
first recommitting them, callers may use
PageAccessibilityDisposition::kAllowKeepForPerf to allow the implementation
to skip changing permissions (use with care), for performance reasons (see
crrev.com/c/2567282 and crrev.com/c/2563038 for perf regressions encountered
in the past). Implementations may choose to always modify permissions, hence
accessing those pages may or may not trigger a fault.

Decommitting means that physical resources (RAM or swap/pagefile) backing the
allocated virtual address range may be released back to the system, but the
address space is still allocated to the process (possibly using up page table
entries or other accounting resources). There is no guarantee that the pages
are zeroed, unless |DecommittedMemoryIsAlwaysZeroed()| is true.

This operation may not be atomic on some platforms.

Note: "Committed memory" is a Windows Memory Subsystem concept that ensures
processes will not fault when touching a committed memory region. There is
no analogue in the POSIX & Fuchsia memory API where virtual memory pages are
best-effort allocated resources on the first touch. If
PageAccessibilityDisposition::kRequireUpdate disposition is used, this API
behaves in a platform-agnostic way by simulating the Windows "decommit" state
by both discarding the region (allowing the OS to avoid swap operations)
*and* changing the page protections so accesses fault.
```

<a id="sym-1986392"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 210 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986393"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 225 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Decommits one or more system pages starting at |address| and continuing for
|length| bytes. |address| and |length| must be aligned to a system page
boundary.

In contrast to |DecommitSystemPages|, this API guarantees that the pages are
zeroed and will always mark the region as inaccessible (the equivalent of
setting them to PageAccessibilityConfiguration::kInaccessible).

This API will crash if the operation cannot be performed.
```

<a id="sym-1986394"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 227 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986395"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 232 · function

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

Границы Ctags · строки 232–239

```
234 Ветка препроцессора — #if BUILDFLAG(IS_APPLE)
235   Возвращает false
236   Ветка препроцессора — #else
237     Возвращает true
```

<a id="sym-1986396"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 261 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
(Re)Commits one or more system pages, starting at |address| and continuing
for |length| bytes with the given |page_accessibility| (must not be
PageAccessibilityConfiguration::kInaccessible). |address| and |length|
must be aligned to a system page boundary.

This API will crash if the operation cannot be performed!

If disposition is PageAccessibilityConfiguration::kRequireUpdate, the calls
updates the pages to |page_accessibility|. This can be used regardless of
what disposition was used to decommit the pages.
PageAccessibilityConfiguration::kAllowKeepForPerf allows the implementation
to leave the page permissions, if that improves performance. This option can
only be used if the pages were previously accessible and decommitted with
that same option.

The memory will be zeroed when it is committed for the first time. However,
there is no such guarantee when memory is recommitted, unless
|DecommittedMemoryIsAlwaysZeroed()| is true.

This operation may not be atomic on some platforms.
```

<a id="sym-1986397"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 269 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Like RecommitSystemPages(), but returns false instead of crashing.
```

<a id="sym-1986398"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 296 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Discard one or more system pages starting at |address| and continuing for
|length| bytes. |length| must be a multiple of |SystemPageSize()|.

Discarding is a hint to the system that the page is no longer required. The
hint may:
- Do nothing.
- Discard the page immediately, freeing up physical pages.
- Discard the page at some time in the future in response to memory
pressure.

Only committed pages should be discarded. Discarding a page does not decommit
it, and it is valid to discard an already-discarded page. A read or write to
a discarded page will not fault.

Reading from a discarded page may return the original page content, or a page
full of zeroes.

Writing to a discarded page is the only guaranteed way to tell the system
that the page is required again. Once written to, the content of the page is
guaranteed stable once more. After being written to, the page content may be
based on the original page content, or a page of zeroes.
```

<a id="sym-1986399"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 298 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986400"></a>

## partition_alloc::RoundUpToSystemPage

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 304 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::RoundUpToSystemPage(uintptr_t address)
```

AST · строки 304–307

```
305 Возвращает (address + internal::SystemPageOffsetMask()) & internal::SystemPageBaseMask()
```

<a id="sym-1986401"></a>

## partition_alloc::RoundDownToSystemPage

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 312 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::RoundDownToSystemPage(uintptr_t address)
```

AST · строки 312–314

```
313 Возвращает address & internal::SystemPageBaseMask()
```

<a id="sym-1986402"></a>

## partition_alloc::RoundUpToPageAllocationGranularity

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 319 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::RoundUpToPageAllocationGranularity(uintptr_t address)
```

AST · строки 319–322

```
320 Возвращает (address + internal::PageAllocationGranularityOffsetMask()) & internal::PageAllocationGranularityBaseMask()
```

<a id="sym-1986403"></a>

## partition_alloc::RoundDownToPageAllocationGranularity

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 327 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE uintptr_t partition_alloc::RoundDownToPageAllocationGranularity(uintptr_t address)
```

AST · строки 327–329

```
328 Возвращает address & internal::PageAllocationGranularityBaseMask()
```

<a id="sym-1986404"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 335 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Reserves (at least) |size| bytes of address space, aligned to
|PageAllocationGranularity()|. This can be called early on to make it more
likely that large allocations will succeed. Returns true if the reservation
succeeded, false if the reservation failed or a reservation was already made.
```

<a id="sym-1986405"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 341 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Releases any reserved address space. |AllocPages| calls this automatically on
an allocation failure. External allocators may also call this on failure.

Returns true when an existing reservation was released.
```

<a id="sym-1986406"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 344 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Returns true if there is currently an address space reservation.
```

<a id="sym-1986407"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 348 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Returns |errno| (POSIX) or the result of |GetLastError| (Windows) when |mmap|
(POSIX) or |VirtualAlloc| (Windows) fails.
```

<a id="sym-1986408"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator.h, строка 353 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Returns the total amount of mapped pages from all clients of
PageAllocator. These pages may or may not be committed. This is mostly useful
to assess address space pressure.
```

<a id="sym-1986409"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_constants.h, строка 49 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986410"></a>

## partition_alloc::internal::PageAllocationGranularity

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_constants.h, строка 70 · prototype

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PageAllocationGranularity()
```

[Разбор связанной реализации](symbols-1987.md#sym-1986412)

<a id="sym-1986411"></a>

## partition_alloc::internal::PageAllocationGranularityShift

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_constants.h, строка 73 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PageAllocationGranularityShift()
```

AST · строки 73–97

```
74 Ветка препроцессора — #if BUILDFLAG(IS_WIN) || defined(ARCH_CPU_PPC64)
79   Возвращает 16
80   Ветка препроцессора — #elif defined(_MIPS_ARCH_LOONGSON) || defined(ARCH_CPU_LOONG64)
81     Возвращает 14
82     Ветка препроцессора — #elif BUILDFLAG(IS_APPLE) && defined(ARCH_CPU_64_BITS)
83       Возвращает static_cast<size_t>(vm_page_shift)
84       Ветка препроцессора — #elif BUILDFLAG(IS_LINUX) && defined(ARCH_CPU_ARM64)
87         Объявляет — size_t shift = page_characteristics.shift.load(std::memory_order_relaxed);
88         Если (PA_UNLIKELY(shift == 0))
89           Записывает в shift значение static_cast<size_t>( __builtin_ctz((unsigned int)PageAllocationGranularity()))
91           Вызывает page_characteristics.shift.store(shift, std::memory_order_relaxed)
93         Возвращает shift
94         Ветка препроцессора — #else
95           Возвращает 12
```

<a id="sym-1986412"></a>

## partition_alloc::internal::PageAllocationGranularity

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_constants.h, строка 100 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PageAllocationGranularity()
```

AST · строки 100–117

```
101 Ветка препроцессора — #if BUILDFLAG(IS_APPLE) && defined(ARCH_CPU_64_BITS)
104   Возвращает vm_page_size
105   Ветка препроцессора — #elif BUILDFLAG(IS_LINUX) && defined(ARCH_CPU_ARM64)
108     Объявляет — size_t size = page_characteristics.size.load(std::memory_order_relaxed);
109     Если (PA_UNLIKELY(size == 0))
110       Записывает в size значение static_cast<size_t>(getpagesize())
111       Вызывает page_characteristics.size.store(size, std::memory_order_relaxed)
113     Возвращает size
114     Ветка препроцессора — #else
115       Возвращает 1 << PageAllocationGranularityShift()
```

<a id="sym-1986413"></a>

## partition_alloc::internal::PageAllocationGranularityOffsetMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_constants.h, строка 120 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PageAllocationGranularityOffsetMask()
```

AST · строки 120–122

```
121 Возвращает PageAllocationGranularity() - 1
```

<a id="sym-1986414"></a>

## partition_alloc::internal::PageAllocationGranularityBaseMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_constants.h, строка 125 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PageAllocationGranularityBaseMask()
```

AST · строки 125–127

```
126 Возвращает ~PageAllocationGranularityOffsetMask()
```

<a id="sym-1986415"></a>

## partition_alloc::internal::SystemPageShift

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_constants.h, строка 130 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::SystemPageShift()
```

AST · строки 130–139

```
134 Ветка препроцессора — #if BUILDFLAG(IS_WIN)
135   Возвращает 12
136   Ветка препроцессора — #else
137     Возвращает PageAllocationGranularityShift()
```

<a id="sym-1986416"></a>

## partition_alloc::internal::SystemPageSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_constants.h, строка 142 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::SystemPageSize()
```

AST · строки 142–152

```
143 Ветка препроцессора — #if (BUILDFLAG(IS_APPLE) && defined(ARCH_CPU_64_BITS)) || \
148   Возвращает PageAllocationGranularity()
149   Ветка препроцессора — #else
150     Возвращает 1 << SystemPageShift()
```

<a id="sym-1986417"></a>

## partition_alloc::internal::SystemPageOffsetMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_constants.h, строка 155 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::SystemPageOffsetMask()
```

AST · строки 155–157

```
156 Возвращает SystemPageSize() - 1
```

<a id="sym-1986418"></a>

## partition_alloc::internal::SystemPageBaseMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_constants.h, строка 160 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::SystemPageBaseMask()
```

AST · строки 160–162

```
161 Возвращает ~SystemPageOffsetMask()
```

<a id="sym-1986419"></a>

## partition_alloc::internal::SystemAllocPages

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internal.h, строка 15 · prototype

```
uintptr_t partition_alloc::internal::SystemAllocPages(uintptr_t hint,size_t length,PageAccessibilityConfiguration accessibility,PageTag page_tag,int file_descriptor_for_shared_alloc=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986420"></a>

## partition_alloc::internal::__anoncd35896c0111::PageTagToName

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 30 · function

```
const char * partition_alloc::internal::__anoncd35896c0111::PageTagToName(PageTag tag)
```

AST · строки 30–44

```
31 Выбор ветви — switch (tag)
32   Ветка PageTag::kBlinkGC
33     Возвращает "cr_blink_gc"
34   Ветка PageTag::kPartitionAlloc
35     Возвращает "cr_partition_alloc"
36   Ветка PageTag::kChromium
37     Возвращает "cr_chromium"
38   Ветка PageTag::kV8
39     Возвращает "cr_v8"
40   Ветка default
41     Вызывает PA_DCHECK(false)
42     Возвращает ""
```

<a id="sym-1986421"></a>

## partition_alloc::internal::__anoncd35896c0111::PageAccessibilityToZxVmOptions

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 46 · function

```
zx_vm_option_t partition_alloc::internal::__anoncd35896c0111::PageAccessibilityToZxVmOptions(PageAccessibilityConfiguration accessibility)
```

AST · строки 46–65

```
48 Выбор ветви — switch (accessibility.permissions)
49   Ветка PageAccessibilityConfiguration::kRead
50     Возвращает ZX_VM_PERM_READ
51   Ветка PageAccessibilityConfiguration::kReadWrite
52   Ветка PageAccessibilityConfiguration::kReadWriteTagged
53     Возвращает ZX_VM_PERM_READ | ZX_VM_PERM_WRITE
54   Ветка PageAccessibilityConfiguration::kReadExecuteProtected
55   Ветка PageAccessibilityConfiguration::kReadExecute
56     Возвращает ZX_VM_PERM_READ | ZX_VM_PERM_EXECUTE
57   Ветка PageAccessibilityConfiguration::kReadWriteExecute
58     Возвращает ZX_VM_PERM_READ | ZX_VM_PERM_WRITE | ZX_VM_PERM_EXECUTE
59   Ветка default
60     Вызывает PA_NOTREACHED()
61     Операция — [[fallthrough]];
62   Ветка PageAccessibilityConfiguration::kInaccessible
63     Возвращает 0
```

<a id="sym-1986422"></a>

## partition_alloc::internal::SystemAllocPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 75 · function

```
uintptr_t partition_alloc::internal::SystemAllocPagesInternal(uintptr_t hint,size_t length,PageAccessibilityConfiguration accessibility,PageTag page_tag,int file_descriptor_for_shared_alloc)
```

AST · строки 75–126

```
81 Объявляет — zx::vmo vmo;
82 Объявляет — zx_status_t status = zx::vmo::create(length, 0, &vmo);
83 Если (status != ZX_OK)
84   Операция — PA_ZX_DLOG(INFO, status) << "zx_vmo_create"
85   Возвращает 0
88 Объявляет — const char* vmo_name = PageTagToName(page_tag);
89 Записывает в status значение vmo.set_property(ZX_PROP_NAME, vmo_name, strlen(vmo_name))
93 Вызывает PA_ZX_DCHECK(status == ZX_OK, status)
95 Если (page_tag == PageTag::kV8)
98   Записывает в status значение vmo.replace_as_executable(zx::resource(), &vmo)
99   Если (status != ZX_OK)
100     Операция — PA_ZX_DLOG(INFO, status) << "zx_vmo_replace_as_executable"
101     Возвращает 0
105 Объявляет — zx_vm_option_t options = PageAccessibilityToZxVmOptions(accessibility);
107 Объявляет — uint64_t vmar_offset = 0;
108 Если (hint)
109   Записывает в vmar_offset значение hint
110   Обновляет options операцией |= с ZX_VM_SPECIFIC
113 Объявляет — uint64_t address;
114 Записывает в status значение zx::vmar::root_self()->map(options, vmar_offset, vmo, /*vmo_offset=*/0, length, &address)
117 Если (status != ZX_OK)
119   Если (!hint)
120     Операция — PA_ZX_DLOG(ERROR, status) << "zx_vmar_map"
122   Возвращает 0
125 Возвращает address
```

<a id="sym-1986423"></a>

## partition_alloc::internal::TrimMappingInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 128 · function

```
uintptr_t partition_alloc::internal::TrimMappingInternal(uintptr_t base_address,size_t base_length,size_t trim_length,PageAccessibilityConfiguration accessibility,size_t pre_slack,size_t post_slack)
```

AST · строки 128–150

```
134 Вызывает PA_DCHECK(base_length == trim_length + pre_slack + post_slack)
137 Если (pre_slack)
138   Объявляет — zx_status_t status = zx::vmar::root_self()->unmap(base_address, pre_slack);
139   Вызывает PA_ZX_CHECK(status == ZX_OK, status)
143 Если (post_slack)
144   Объявляет — zx_status_t status = zx::vmar::root_self()->unmap( base_address + pre_slack + trim_length, post_slack);
146   Вызывает PA_ZX_CHECK(status == ZX_OK, status)
149 Возвращает base_address + pre_slack
```

<a id="sym-1986424"></a>

## partition_alloc::internal::TrySetSystemPagesAccessInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 152 · function

```
bool partition_alloc::internal::TrySetSystemPagesAccessInternal(uint64_t address,size_t length,PageAccessibilityConfiguration accessibility)
```

AST · строки 152–159

```
156 Объявляет — zx_status_t status = zx::vmar::root_self()->protect( PageAccessibilityToZxVmOptions(accessibility), address, length);
158 Возвращает status == ZX_OK
```

<a id="sym-1986425"></a>

## partition_alloc::internal::SetSystemPagesAccessInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 161 · function

```
void partition_alloc::internal::SetSystemPagesAccessInternal(uint64_t address,size_t length,PageAccessibilityConfiguration accessibility)
```

AST · строки 161–168

```
165 Объявляет — zx_status_t status = zx::vmar::root_self()->protect( PageAccessibilityToZxVmOptions(accessibility), address, length);
167 Вызывает PA_ZX_CHECK(status == ZX_OK, status)
```

<a id="sym-1986426"></a>

## partition_alloc::internal::FreePagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 170 · function

```
void partition_alloc::internal::FreePagesInternal(uint64_t address,size_t length)
```

AST · строки 170–173

```
171 Объявляет — zx_status_t status = zx::vmar::root_self()->unmap(address, length);
172 Вызывает PA_ZX_CHECK(status == ZX_OK, status)
```

<a id="sym-1986427"></a>

## partition_alloc::internal::DiscardSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 175 · function

```
void partition_alloc::internal::DiscardSystemPagesInternal(uint64_t address,size_t length)
```

AST · строки 175–181

```
178 Объявляет — zx_status_t status = zx::vmar::root_self()->op_range( ZX_VMO_OP_DECOMMIT, address, length, nullptr, 0);
180 Вызывает PA_ZX_CHECK(status == ZX_OK, status)
```

<a id="sym-1986428"></a>

## partition_alloc::internal::DecommitSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 183 · function

```
void partition_alloc::internal::DecommitSystemPagesInternal(uint64_t address,size_t length,PageAccessibilityDisposition accessibility_disposition)
```

AST · строки 183–197

```
187 Если (accessibility_disposition == PageAccessibilityDisposition::kRequireUpdate)
189   Вызывает SetSystemPagesAccess(address, length, PageAccessibilityConfiguration::kInaccessible)
196 Вызывает DiscardSystemPagesInternal(address, length)
```

<a id="sym-1986429"></a>

## partition_alloc::internal::DecommitAndZeroSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 199 · function

```
void partition_alloc::internal::DecommitAndZeroSystemPagesInternal(uintptr_t address,size_t length)
```

AST · строки 199–207

```
200 Вызывает SetSystemPagesAccess(address, length, PageAccessibilityConfiguration::kInaccessible)
206 Вызывает DiscardSystemPagesInternal(address, length)
```

<a id="sym-1986430"></a>

## partition_alloc::internal::RecommitSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 209 · function

```
void partition_alloc::internal::RecommitSystemPagesInternal(uintptr_t address,size_t length,PageAccessibilityConfiguration accessibility,PageAccessibilityDisposition accessibility_disposition)
```

AST · строки 209–221

```
217 Если (accessibility_disposition == PageAccessibilityDisposition::kRequireUpdate)
219   Вызывает SetSystemPagesAccess(address, length, accessibility)
```

<a id="sym-1986431"></a>

## partition_alloc::internal::TryRecommitSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_fuchsia.h, строка 223 · function

```
bool partition_alloc::internal::TryRecommitSystemPagesInternal(uintptr_t address,size_t length,PageAccessibilityConfiguration accessibility,PageAccessibilityDisposition accessibility_disposition)
```

AST · строки 223–236

```
231 Если (accessibility_disposition == PageAccessibilityDisposition::kRequireUpdate)
233   Возвращает TrySetSystemPagesAccess(address, length, accessibility)
235 Возвращает true
```

<a id="sym-1986432"></a>

## SecTaskGetCodeSignStatus

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 56 · prototype

```
uint32_t SecTaskGetCodeSignStatus(SecTaskRef task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986433"></a>

## partition_alloc::internal::__anon5f97537c0111::PageTagToName

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 66 · function

```
const char * partition_alloc::internal::__anon5f97537c0111::PageTagToName(PageTag tag)
```

AST · строки 66–86

```
73 Выбор ветви — switch (tag)
74   Ветка PageTag::kBlinkGC
75     Возвращает "blink_gc"
76   Ветка PageTag::kPartitionAlloc
77     Возвращает "partition_alloc"
78   Ветка PageTag::kChromium
79     Возвращает "chromium"
80   Ветка PageTag::kV8
81     Возвращает "v8"
82   Ветка default
83     Вызывает PA_DCHECK(false)
84     Возвращает ""
```

<a id="sym-1986434"></a>

## partition_alloc::internal::__anon5f97537c0111::UseMapJit

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 94 · function

```
bool partition_alloc::internal::__anon5f97537c0111::UseMapJit()
```

AST · строки 94–138

```
95 Если (!base::mac::IsAtLeastOS10_14())
101   Возвращает false
112 Объявляет — base::ScopedCFTypeRef<SecTaskRef> task( SecTaskCreateFromSelf(kCFAllocatorDefault));
114 Если (!task)
115   Возвращает true
118 Объявляет — uint32_t flags = SecTaskGetCodeSignStatus(task);
119 Если (!(flags & kSecCodeSignatureRuntime))
122   Возвращает true
130 Объявляет — base::ScopedCFTypeRef<CFTypeRef> jit_entitlement( SecTaskCopyValueForEntitlement( task.get(), CFSTR("com.apple.security.cs.allow-jit"), nullptr));
133 Если (!jit_entitlement)
134   Возвращает false
136 Возвращает base::mac::CFCast<CFBooleanRef>(jit_entitlement.get()) == kCFBooleanTrue
```

<a id="sym-1986435"></a>

## partition_alloc::internal::GetAccessFlags

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 147 · prototype

```
int partition_alloc::internal::GetAccessFlags(PageAccessibilityConfiguration accessibility)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986446)

<a id="sym-1986436"></a>

## partition_alloc::internal::SystemAllocPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 149 · function

```
uintptr_t partition_alloc::internal::SystemAllocPagesInternal(uintptr_t hint,size_t length,PageAccessibilityConfiguration accessibility,PageTag page_tag,int file_descriptor_for_shared_alloc)
```

AST · строки 149–198

```
154 Ветка препроцессора — #if BUILDFLAG(IS_APPLE)
157   Вызывает PA_DCHECK(PageTag::kFirst <= page_tag)
158   Вызывает PA_DCHECK(PageTag::kLast >= page_tag)
159   Объявляет — int fd = file_descriptor_for_shared_alloc == -1 ? VM_MAKE_TAG(static_cast<int>(page_tag)) : file_descriptor_for_shared_alloc;
162   Ветка препроцессора — #else
163     Объявляет — int fd = file_descriptor_for_shared_alloc;
166 Объявляет — int access_flag = GetAccessFlags(accessibility);
167 Объявляет — int map_flags = MAP_ANONYMOUS | MAP_PRIVATE;
169 Ветка препроцессора — #if BUILDFLAG(IS_MAC)
174   Объявляет — static const bool kUseMapJit = UseMapJit();
175   Если (page_tag == PageTag::kV8 && kUseMapJit)
176     Обновляет map_flags операцией |= с MAP_JIT
180 Объявляет — void* ret = mmap(reinterpret_cast<void*>(hint), length, access_flag, map_flags, fd, 0);
182 Если (ret == MAP_FAILED)
183   Записывает в s_allocPageErrorCode значение errno
184   Записывает в ret значение nullptr
187 Ветка препроцессора — #if BUILDFLAG(IS_ANDROID)
190   Если (ret)
192     Вызывает prctl(PR_SET_VMA, PR_SET_VMA_ANON_NAME, ret, length, PageTagToName(page_tag))
197 Возвращает reinterpret_cast<uintptr_t>(ret)
```

<a id="sym-1986437"></a>

## partition_alloc::internal::TrySetSystemPagesAccessInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 200 · function

```
bool partition_alloc::internal::TrySetSystemPagesAccessInternal(uintptr_t address,size_t length,PageAccessibilityConfiguration accessibility)
```

AST · строки 200–212

```
204 Ветка препроцессора — #if BUILDFLAG(ENABLE_PKEYS)
205   Возвращает 0 == base::PkeyMprotect(reinterpret_cast<void*>(address), length, GetAccessFlags(accessibility), accessibility.pkey)
208   Ветка препроцессора — #else
209     Возвращает 0 == PA_HANDLE_EINTR(mprotect(reinterpret_cast<void*>(address), length, GetAccessFlags(accessibility)))
```

<a id="sym-1986438"></a>

## partition_alloc::internal::SetSystemPagesAccessInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 214 · function

```
void partition_alloc::internal::SetSystemPagesAccessInternal(uintptr_t address,size_t length,PageAccessibilityConfiguration accessibility)
```

AST · строки 214–245

```
218 Объявляет — int access_flags = GetAccessFlags(accessibility);
219 Ветка препроцессора — #if BUILDFLAG(ENABLE_PKEYS)
220   Объявляет — int ret = base::PkeyMprotect(reinterpret_cast<void*>(address), length, GetAccessFlags(accessibility), accessibility.pkey);
223   Ветка препроцессора — #else
224     Объявляет — int ret = PA_HANDLE_EINTR(mprotect(reinterpret_cast<void*>(address), length, GetAccessFlags(accessibility)));
241 Если (ret == -1 && errno == ENOMEM && (access_flags & PROT_WRITE))
242   Вызывает OOM_CRASH(length)
244 Вызывает PA_PCHECK(0 == ret)
```

<a id="sym-1986439"></a>

## partition_alloc::internal::FreePagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 247 · function

```
void partition_alloc::internal::FreePagesInternal(uintptr_t address,size_t length)
```

AST · строки 247–249

```
248 Вызывает PA_PCHECK(0 == munmap(reinterpret_cast<void*>(address), length))
```

<a id="sym-1986440"></a>

## partition_alloc::internal::TrimMappingInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 251 · function

```
uintptr_t partition_alloc::internal::TrimMappingInternal(uintptr_t base_address,size_t base_length,size_t trim_length,PageAccessibilityConfiguration accessibility,size_t pre_slack,size_t post_slack)
```

AST · строки 251–268

```
257 Объявляет — uintptr_t ret = base_address;
260 Если (pre_slack)
261   Вызывает FreePages(base_address, pre_slack)
262   Записывает в ret значение base_address + pre_slack
264 Если (post_slack)
265   Вызывает FreePages(ret + trim_length, post_slack)
267 Возвращает ret
```

<a id="sym-1986441"></a>

## partition_alloc::internal::DecommitSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 270 · function

```
void partition_alloc::internal::DecommitSystemPagesInternal(uintptr_t address,size_t length,PageAccessibilityDisposition accessibility_disposition)
```

AST · строки 270–311

```
277 Вызывает DiscardSystemPages(address, length)
279 Объявляет — bool change_permissions = accessibility_disposition == PageAccessibilityDisposition::kRequireUpdate;
281 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
292   Если (!DecommittedMemoryIsAlwaysZeroed() && change_permissions)
294     Объявляет — size_t size = std::min(length, 2 * SystemPageSize());
295     Объявляет — void* ptr = reinterpret_cast<void*>(address);
296     Вызывает PA_CHECK(mprotect(ptr, size, PROT_WRITE) == 0)
297     Вызывает memset(ptr, 0xcc, size)
307 Если (change_permissions)
308   Вызывает SetSystemPagesAccess(address, length, PageAccessibilityConfiguration::kInaccessible)
```

<a id="sym-1986442"></a>

## partition_alloc::internal::DecommitAndZeroSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 313 · function

```
void partition_alloc::internal::DecommitAndZeroSystemPagesInternal(uintptr_t address,size_t length)
```

AST · строки 313–324

```
320 Объявляет — void* ptr = reinterpret_cast<void*>(address);
321 Объявляет — void* ret = mmap(ptr, length, PROT_NONE, MAP_FIXED | MAP_ANONYMOUS | MAP_PRIVATE, -1, 0);
323 Вызывает PA_CHECK(ptr == ret)
```

<a id="sym-1986443"></a>

## partition_alloc::internal::RecommitSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 326 · function

```
void partition_alloc::internal::RecommitSystemPagesInternal(uintptr_t address,size_t length,PageAccessibilityConfiguration accessibility,PageAccessibilityDisposition accessibility_disposition)
```

AST · строки 326–344

```
334 Если (accessibility_disposition == PageAccessibilityDisposition::kRequireUpdate)
336   Вызывает SetSystemPagesAccess(address, length, accessibility)
339 Ветка препроцессора — #if BUILDFLAG(IS_APPLE)
342   Вызывает madvise(reinterpret_cast<void*>(address), length, MADV_FREE_REUSE)
```

<a id="sym-1986444"></a>

## partition_alloc::internal::TryRecommitSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 346 · function

```
bool partition_alloc::internal::TryRecommitSystemPagesInternal(uintptr_t address,size_t length,PageAccessibilityConfiguration accessibility,PageAccessibilityDisposition accessibility_disposition)
```

AST · строки 346–368

```
354 Если (accessibility_disposition == PageAccessibilityDisposition::kRequireUpdate)
356   Объявляет — bool ok = TrySetSystemPagesAccess(address, length, accessibility);
357   Если (!ok)
358     Возвращает false
361 Ветка препроцессора — #if BUILDFLAG(IS_APPLE)
364   Вызывает madvise(reinterpret_cast<void*>(address), length, MADV_FREE_REUSE)
367 Возвращает true
```

<a id="sym-1986445"></a>

## partition_alloc::internal::DiscardSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_posix.h, строка 370 · function

```
void partition_alloc::internal::DiscardSystemPagesInternal(uintptr_t address,size_t length)
```

AST · строки 370–388

```
371 Объявляет — void* ptr = reinterpret_cast<void*>(address);
372 Ветка препроцессора — #if BUILDFLAG(IS_APPLE)
373   Объявляет — int ret = madvise(ptr, length, MADV_FREE_REUSABLE);
374   Если (ret)
376     Записывает в ret значение madvise(ptr, length, MADV_DONTNEED)
378   Вызывает PA_PCHECK(ret == 0)
379   Ветка препроцессора — #else
386     Вызывает PA_PCHECK(0 == madvise(ptr, length, MADV_DONTNEED))
```

<a id="sym-1986446"></a>

## partition_alloc::internal::GetAccessFlags

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 34 · function

```
int partition_alloc::internal::GetAccessFlags(PageAccessibilityConfiguration accessibility)
```

AST · строки 34–52

```
35 Выбор ветви — switch (accessibility.permissions)
36   Ветка PageAccessibilityConfiguration::kRead
37     Возвращает PAGE_READONLY
38   Ветка PageAccessibilityConfiguration::kReadWrite
39   Ветка PageAccessibilityConfiguration::kReadWriteTagged
40     Возвращает PAGE_READWRITE
41   Ветка PageAccessibilityConfiguration::kReadExecute
42   Ветка PageAccessibilityConfiguration::kReadExecuteProtected
43     Возвращает PAGE_EXECUTE_READ
44   Ветка PageAccessibilityConfiguration::kReadWriteExecute
45     Возвращает PAGE_EXECUTE_READWRITE
46   Ветка default
47     Вызывает PA_NOTREACHED()
48     Операция — [[fallthrough]];
49   Ветка PageAccessibilityConfiguration::kInaccessible
50     Возвращает PAGE_NOACCESS
```

<a id="sym-1986447"></a>

## partition_alloc::internal::SystemAllocPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 54 · function

```
uintptr_t partition_alloc::internal::SystemAllocPagesInternal(uintptr_t hint,size_t length,PageAccessibilityConfiguration accessibility,PageTag page_tag,int file_descriptor_for_shared_alloc)
```

AST · строки 54–71

```
60 Объявляет — DWORD access_flag = GetAccessFlags(accessibility);
61 Объявляет — const DWORD type_flags = (accessibility.permissions != PageAccessibilityConfiguration::kInaccessible) ? (MEM_RESERVE | MEM_COMMIT) : MEM_RESERVE;
65 Объявляет — void* ret = VirtualAlloc(reinterpret_cast<void*>(hint), length, type_flags, access_flag);
67 Если (ret == nullptr)
68   Записывает в s_allocPageErrorCode значение GetLastError()
70 Возвращает reinterpret_cast<uintptr_t>(ret)
```

<a id="sym-1986448"></a>

## partition_alloc::internal::TrimMappingInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 73 · function

```
uintptr_t partition_alloc::internal::TrimMappingInternal(uintptr_t base_address,size_t base_length,size_t trim_length,PageAccessibilityConfiguration accessibility,size_t pre_slack,size_t post_slack)
```

AST · строки 73–88

```
79 Объявляет — uintptr_t ret = base_address;
80 Если (pre_slack || post_slack)
83   Записывает в ret значение base_address + pre_slack
84   Вызывает FreePages(base_address, base_length)
85   Записывает в ret значение SystemAllocPages(ret, trim_length, accessibility, PageTag::kChromium)
87 Возвращает ret
```

<a id="sym-1986449"></a>

## partition_alloc::internal::TrySetSystemPagesAccessInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 90 · function

```
bool partition_alloc::internal::TrySetSystemPagesAccessInternal(uintptr_t address,size_t length,PageAccessibilityConfiguration accessibility)
```

AST · строки 90–100

```
94 Объявляет — void* ptr = reinterpret_cast<void*>(address);
95 Если (accessibility.permissions == PageAccessibilityConfiguration::kInaccessible)
97   Возвращает VirtualFree(ptr, length, MEM_DECOMMIT) != 0
98 Возвращает nullptr != VirtualAlloc(ptr, length, MEM_COMMIT, GetAccessFlags(accessibility))
```

<a id="sym-1986450"></a>

## partition_alloc::internal::SetSystemPagesAccessInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 102 · function

```
void partition_alloc::internal::SetSystemPagesAccessInternal(uintptr_t address,size_t length,PageAccessibilityConfiguration accessibility)
```

AST · строки 102–124

```
106 Объявляет — void* ptr = reinterpret_cast<void*>(address);
107 Если (accessibility.permissions == PageAccessibilityConfiguration::kInaccessible)
109   Если (!VirtualFree(ptr, length, MEM_DECOMMIT))
112     Вызывает PA_CHECK(static_cast<uint32_t>(ERROR_SUCCESS) == GetLastError())
114 Иначе
115   Если (!VirtualAlloc(ptr, length, MEM_COMMIT, GetAccessFlags(accessibility)))
116     Объявляет — int32_t error = GetLastError();
117     Если (error == ERROR_COMMITMENT_LIMIT)
118       Вызывает OOM_CRASH(length)
121     Вызывает PA_CHECK(ERROR_SUCCESS == error)
```

<a id="sym-1986451"></a>

## partition_alloc::internal::FreePagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 126 · function

```
void partition_alloc::internal::FreePagesInternal(uintptr_t address,size_t length)
```

AST · строки 126–128

```
127 Вызывает PA_CHECK(VirtualFree(reinterpret_cast<void*>(address), 0, MEM_RELEASE))
```

<a id="sym-1986452"></a>

## partition_alloc::internal::DecommitSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 130 · function

```
void partition_alloc::internal::DecommitSystemPagesInternal(uintptr_t address,size_t length,PageAccessibilityDisposition accessibility_disposition)
```

Передаёт управление SetSystemPagesAccess с аргументами address, length, PageAccessibilityConfiguration::kInaccessible. Сам вызов записан как отдельная инструкция.

AST · строки 130–138

```
136 Вызывает SetSystemPagesAccess(address, length, PageAccessibilityConfiguration::kInaccessible)
```

<a id="sym-1986453"></a>

## partition_alloc::internal::DecommitAndZeroSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 140 · function

```
void partition_alloc::internal::DecommitAndZeroSystemPagesInternal(uintptr_t address,size_t length)
```

AST · строки 140–150

```
149 Вызывает PA_CHECK(VirtualFree(reinterpret_cast<void*>(address), length, MEM_DECOMMIT))
```

<a id="sym-1986454"></a>

## partition_alloc::internal::RecommitSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 152 · function

```
void partition_alloc::internal::RecommitSystemPagesInternal(uintptr_t address,size_t length,PageAccessibilityConfiguration accessibility,PageAccessibilityDisposition accessibility_disposition)
```

Передаёт управление SetSystemPagesAccess с аргументами address, length, accessibility. Сам вызов записан как отдельная инструкция.

AST · строки 152–160

```
159 Вызывает SetSystemPagesAccess(address, length, accessibility)
```

<a id="sym-1986455"></a>

## partition_alloc::internal::TryRecommitSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 162 · function

```
bool partition_alloc::internal::TryRecommitSystemPagesInternal(uintptr_t address,size_t length,PageAccessibilityConfiguration accessibility,PageAccessibilityDisposition accessibility_disposition)
```

Возвращает результат TrySetSystemPagesAccess с аргументами address, length, accessibility. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–170

```
169 Возвращает TrySetSystemPagesAccess(address, length, accessibility)
```

<a id="sym-1986456"></a>

## partition_alloc::internal::DiscardSystemPagesInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/page_allocator_internals_win.h, строка 172 · function

```
void partition_alloc::internal::DiscardSystemPagesInternal(uintptr_t address,size_t length)
```

AST · строки 172–199

```
173 Если (s_discard_virtual_memory == reinterpret_cast<DiscardVirtualMemoryFunction>(-1))
178   Если (IsWindows8Point1OrGreater())
179     Записывает в s_discard_virtual_memory значение reinterpret_cast<DiscardVirtualMemoryFunction>(GetProcAddress( GetModuleHandle(L"Kernel32.dll"), "DiscardVirtualMemory"))
182   Иначе
183     Записывает в s_discard_virtual_memory значение nullptr
187 Объявляет — void* ptr = reinterpret_cast<void*>(address);
190 Объявляет — DWORD ret = 1;
191 Если (s_discard_virtual_memory)
192   Записывает в ret значение s_discard_virtual_memory(ptr, length)
196 Если (ret)
197   Вызывает PA_CHECK(VirtualAlloc(ptr, length, MEM_RESET, PAGE_READWRITE))
```

<a id="sym-1986457"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_address_space.h, строка 36 · function

```
meta:class partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Manages PartitionAlloc address space, which is split into pools.
See `glossary.md`.
```

<a id="sym-1986458"></a>

## partition_alloc::internal::SecureMemset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc-inl.h, строка 38 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::SecureMemset(void * ptr,uint8_t value,size_t size)
```

AST · строки 38–47

```
39 Вызывает memset(ptr, value, size)
41 Ветка препроцессора — #if !defined(COMPILER_MSVC) || defined(__clang__)
45   Операция — __asm__ __volatile__("" : : "r"(ptr) : "memory")
```

<a id="sym-1986459"></a>

## partition_alloc::internal::DebugMemset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc-inl.h, строка 54 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::DebugMemset(void * ptr,int value,size_t size)
```

AST · строки 54–61

```
59 Объявляет — size_t size_to_memset = std::min(size, size_t{1} << 19);
60 Вызывает memset(ptr, value, size_to_memset)
```

<a id="sym-1986460"></a>

## partition_alloc::internal::RandomPeriod

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc-inl.h, строка 68 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::RandomPeriod()
```

AST · строки 68–77

```
69 Объявляет — static thread_local uint8_t counter = 0;
70 Если (PA_UNLIKELY(counter == 0))
72   Записывает в counter значение static_cast<uint8_t>(RandomValue())
75 Операция — counter--
76 Возвращает counter == 0
```

<a id="sym-1986461"></a>

## partition_alloc::internal::ObjectInnerPtr2Addr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc-inl.h, строка 80 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ObjectInnerPtr2Addr(const void * ptr)
```

Возвращает результат UntagPtr с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–82

```
81 Возвращает UntagPtr(ptr)
```

<a id="sym-1986462"></a>

## partition_alloc::internal::ObjectPtr2Addr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc-inl.h, строка 83 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::ObjectPtr2Addr(const void * object)
```

Возвращает результат ObjectInnerPtr2Addr с аргументами object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает ObjectInnerPtr2Addr(object)
```

<a id="sym-1986463"></a>

## partition_alloc::internal::SlotStartAddr2Ptr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc-inl.h, строка 87 · function

```
PA_ALWAYS_INLINE void * partition_alloc::internal::SlotStartAddr2Ptr(uintptr_t slot_start)
```

Возвращает результат TagAddr с аргументами slot_start. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает TagAddr(slot_start)
```

<a id="sym-1986464"></a>

## partition_alloc::internal::SlotStartPtr2Addr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc-inl.h, строка 91 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SlotStartPtr2Addr(const void * slot_start)
```

Возвращает результат UntagPtr с аргументами slot_start. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает UntagPtr(slot_start)
```

<a id="sym-1986465"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc.h, строка 46 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986466"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc.h, строка 48 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

<a id="sym-1986467"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc.h, строка 53 · function

```
meta:struct partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986468"></a>

## partition_alloc::internal::base::AtomicRefCount::AtomicRefCount

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/atomic_ref_count.h, строка 17 · function

```
partition_alloc::internal::base::AtomicRefCount::AtomicRefCount()
```

AST · строки 17–17

```
17 Инициализирует — : ref_count_(0)
17 Пустое тело функции.
```

<a id="sym-1986469"></a>

## partition_alloc::internal::base::AtomicRefCount::AtomicRefCount

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/atomic_ref_count.h, строка 18 · function

```
partition_alloc::internal::base::AtomicRefCount::AtomicRefCount(int initial_value)
```

AST · строки 18–19

```
19 Инициализирует — : ref_count_(initial_value)
19 Пустое тело функции.
```

<a id="sym-1986470"></a>

## partition_alloc::internal::base::AtomicRefCount::Increment

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/atomic_ref_count.h, строка 23 · function

```
int partition_alloc::internal::base::AtomicRefCount::Increment()
```

Возвращает результат Increment с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает Increment(1)
```

<a id="sym-1986471"></a>

## partition_alloc::internal::base::AtomicRefCount::Increment

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/atomic_ref_count.h, строка 27 · function

```
int partition_alloc::internal::base::AtomicRefCount::Increment(int increment)
```

Возвращает результат ref_count_.fetch_add с аргументами increment, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает ref_count_.fetch_add(increment, std::memory_order_relaxed)
```

<a id="sym-1986472"></a>

## partition_alloc::internal::base::AtomicRefCount::Decrement

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/atomic_ref_count.h, строка 34 · function

```
bool partition_alloc::internal::base::AtomicRefCount::Decrement()
```

AST · строки 34–40

```
39 Возвращает ref_count_.fetch_sub(1, std::memory_order_acq_rel) != 1
```

<a id="sym-1986473"></a>

## partition_alloc::internal::base::AtomicRefCount::IsOne

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/atomic_ref_count.h, строка 48 · function

```
bool partition_alloc::internal::base::AtomicRefCount::IsOne() const
```

AST · строки 48–48

```
48 Возвращает ref_count_.load(std::memory_order_acquire) == 1
```

<a id="sym-1986474"></a>

## partition_alloc::internal::base::AtomicRefCount::IsZero

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/atomic_ref_count.h, строка 53 · function

```
bool partition_alloc::internal::base::AtomicRefCount::IsZero() const
```

AST · строки 53–55

```
54 Возвращает ref_count_.load(std::memory_order_acquire) == 0
```

<a id="sym-1986475"></a>

## partition_alloc::internal::base::AtomicRefCount::SubtleRefCountForDebug

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/atomic_ref_count.h, строка 59 · function

```
int partition_alloc::internal::base::AtomicRefCount::SubtleRefCountForDebug() const
```

Возвращает результат ref_count_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает ref_count_.load(std::memory_order_relaxed)
```

<a id="sym-1986476"></a>

## partition_alloc::internal::base::bit_cast

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bit_cast.h, строка 28 · function

```
Dest partition_alloc::internal::base::bit_cast(const Source & source)
```

AST · строки 28–44

```
29 Ветка препроцессора — #if PA_HAS_BUILTIN(__builtin_bit_cast)
31   Возвращает __builtin_bit_cast(Dest, source)
32   Ветка препроцессора — #else
33     Операция — static_assert(sizeof(Dest) == sizeof(Source), "bit_cast requires source and destination to be the same size");
35     Операция — static_assert(std::is_trivially_copyable_v<Dest>, "bit_cast requires the destination type to be copyable");
37     Операция — static_assert(std::is_trivially_copyable_v<Source>, "bit_cast requires the source type to be copyable");
40     Объявляет — Dest dest;
41     Вызывает memcpy(&dest, &source, sizeof(dest))
42     Возвращает dest
```

<a id="sym-1986477"></a>

## partition_alloc::internal::base::bits::IsPowerOfTwo

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bits.h, строка 24 · function

```
bool partition_alloc::internal::base::bits::IsPowerOfTwo(T value)
```

AST · строки 24–32

```
31 Возвращает value > 0 && (value & (value - 1)) == 0
```

<a id="sym-1986478"></a>

## partition_alloc::internal::base::bits::AlignDown

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bits.h, строка 35 · function

```
size_t partition_alloc::internal::base::bits::AlignDown(size_t size,size_t alignment)
```

AST · строки 35–38

```
36 Вызывает PA_DCHECK(IsPowerOfTwo(alignment))
37 Возвращает size & ~(alignment - 1)
```

<a id="sym-1986479"></a>

## partition_alloc::internal::base::bits::AlignDown

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bits.h, строка 43 · function

```
T * partition_alloc::internal::base::bits::AlignDown(T * ptr,size_t alignment)
```

AST · строки 43–46

```
44 Возвращает reinterpret_cast<T*>( AlignDown(reinterpret_cast<size_t>(ptr), alignment))
```

<a id="sym-1986480"></a>

## partition_alloc::internal::base::bits::AlignUp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bits.h, строка 49 · function

```
size_t partition_alloc::internal::base::bits::AlignUp(size_t size,size_t alignment)
```

AST · строки 49–52

```
50 Вызывает PA_DCHECK(IsPowerOfTwo(alignment))
51 Возвращает (size + alignment - 1) & ~(alignment - 1)
```

<a id="sym-1986481"></a>

## partition_alloc::internal::base::bits::AlignUp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bits.h, строка 57 · function

```
T * partition_alloc::internal::base::bits::AlignUp(T * ptr,size_t alignment)
```

AST · строки 57–60

```
58 Возвращает reinterpret_cast<T*>( AlignUp(reinterpret_cast<size_t>(ptr), alignment))
```

<a id="sym-1986482"></a>

## partition_alloc::internal::base::bits::CountLeadingZeroBits

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bits.h, строка 82 · function

```
PA_ALWAYS_INLINE typename std::enable_if<std::is_unsigned<T>::value && sizeof (T)<=8,int>::type partition_alloc::internal::base::bits::CountLeadingZeroBits(T value)
```

AST · строки 82–102

```
83 Операция — static_assert(bits > 0, "invalid instantiation");
84 Ветка препроцессора — #if defined(COMPILER_MSVC) && !defined(__clang__)
87   Если (PA_LIKELY(value))
88     Объявляет — int leading_zeros = 0;
89     Объявляет — constexpr T kMostSignificantBitMask = 1ull << (bits - 1);
90     Цикл — for (; !(value & kMostSignificantBitMask); value <<= 1, ++leading_zeros)
92     Возвращает leading_zeros
94   Возвращает bits
95   Ветка препроцессора — #else
96     Возвращает PA_LIKELY(value) ? bits == 64 ? __builtin_clzll(static_cast<uint64_t>(value)) : __builtin_clz(static_cast<uint32_t>(value)) - (32 - bits) : bits
```

<a id="sym-1986483"></a>

## partition_alloc::internal::base::bits::CountTrailingZeroBits

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bits.h, строка 108 · function

```
PA_ALWAYS_INLINE typename std::enable_if<std::is_unsigned<T>::value && sizeof (T)<=8,int>::type partition_alloc::internal::base::bits::CountTrailingZeroBits(T value)
```

AST · строки 108–127

```
109 Ветка препроцессора — #if defined(COMPILER_MSVC) && !defined(__clang__)
112   Если (PA_LIKELY(value))
113     Объявляет — int trailing_zeros = 0;
114     Объявляет — constexpr T kLeastSignificantBitMask = 1ull;
115     Цикл — for (; !(value & kLeastSignificantBitMask); value >>= 1, ++trailing_zeros)
117     Возвращает trailing_zeros
119   Возвращает bits
121   Ветка препроцессора — #else
122     Возвращает PA_LIKELY(value) ? bits == 64 ? __builtin_ctzll(static_cast<uint64_t>(value)) : __builtin_ctz(static_cast<uint32_t>(value)) : bits
```

<a id="sym-1986484"></a>

## partition_alloc::internal::base::bits::Log2Floor

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bits.h, строка 134 · function

```
int partition_alloc::internal::base::bits::Log2Floor(uint32_t n)
```

AST · строки 134–136

```
135 Возвращает 31 - CountLeadingZeroBits(n)
```

<a id="sym-1986485"></a>

## partition_alloc::internal::base::bits::Log2Ceiling

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bits.h, строка 139 · function

```
int partition_alloc::internal::base::bits::Log2Ceiling(uint32_t n)
```

AST · строки 139–144

```
143 Возвращает (n ? 32 : -1) - CountLeadingZeroBits(n - 1)
```

<a id="sym-1986486"></a>

## partition_alloc::internal::base::bits::LeftmostBit

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/bits.h, строка 149 · function

```
T partition_alloc::internal::base::bits::LeftmostBit()
```

AST · строки 149–154

```
150 Операция — static_assert(std::is_integral<T>::value, "This function can only be used with integral types.");
152 Объявляет — T one(1u);
153 Возвращает one << ((CHAR_BIT * sizeof(T) - 1))
```

<a id="sym-1986487"></a>

## partition_alloc::internal::logging::VoidifyStream::VoidifyStream

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/check.h, строка 46 · prototype

```
partition_alloc::internal::logging::VoidifyStream::VoidifyStream()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986488"></a>

## partition_alloc::internal::logging::VoidifyStream::VoidifyStream

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/check.h, строка 47 · function

```
partition_alloc::internal::logging::VoidifyStream::VoidifyStream(bool ignored)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1986489"></a>

## partition_alloc::internal::logging::VoidifyStream::operator &

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/check.h, строка 50 · function

```
void partition_alloc::internal::logging::VoidifyStream::operator &(std::ostream &)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1986490"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/check.h, строка 65 · prototype

```
partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986491"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/check.h, строка 70 · function

```
meta:class partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Class used for raising a check error upon destruction.
```

<a id="sym-1986492"></a>

## partition_alloc::internal::AnalyzerNoReturn

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/compiler_specific.h, строка 288 · function

```
bool partition_alloc::internal::AnalyzerNoReturn()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 288–290

```
289 Возвращает false
```

<a id="sym-1986493"></a>

## partition_alloc::internal::AnalyzerAssumeTrue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/compiler_specific.h, строка 292 · function

```
bool partition_alloc::internal::AnalyzerAssumeTrue(bool arg)
```

AST · строки 292–296

```
295 Возвращает arg || AnalyzerNoReturn()
```

<a id="sym-1986494"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/cpu.h, строка 15 · function

```
meta:class partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Query information about the processor.
```

<a id="sym-1986495"></a>

## partition_alloc::internal::base::clamp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/cxx17_backports.h, строка 23 · function

```
const T & partition_alloc::internal::base::clamp(const T & v,const T & lo,const T & hi,Compare comp)
```

Границы Ctags · строки 23–26

```
24 Вызывает PA_CHECK(!comp(hi, lo))
25 Возвращает comp(v, lo) ? lo : comp(hi, v) ? hi : v
```

<a id="sym-1986496"></a>

## partition_alloc::internal::base::clamp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/cxx17_backports.h, строка 29 · function

```
const T & partition_alloc::internal::base::clamp(const T & v,const T & lo,const T & hi)
```

Возвращает результат base::clamp с аргументами v, lo, hi, std::less<T>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–31

```
30 Возвращает base::clamp(v, lo, hi, std::less<T>{})
```

<a id="sym-1986497"></a>

## partition_alloc::internal::base::debug::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/debug/alias.h, строка 74 · prototype

```
void partition_alloc::internal::base::debug::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986498"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/files/file_path.h, строка 133 · function

```
meta:class partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
An abstraction to isolate users from the differences between native
pathnames on different platforms.
```

<a id="sym-1986499"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/files/file_util.h, строка 30 · prototype

```
partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Read exactly |bytes| bytes from file descriptor |fd|, storing the result
in |buffer|. This function is protected against EINTR and partial reads.
Returns true iff |bytes| bytes have been successfully read from |fd|.
```

<a id="sym-1986500"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/logging.h, строка 145 · prototype

```
partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Sets the log level. Anything at or above this level will be written to the
log file/displayed to the user (if applicable). Anything below this level
will be silently ignored. The log level defaults to 0 (everything is logged
up to level INFO) if this function is not called.
Note that log messages for VLOG(x) are logged at level -x, so setting
the min log level to negative values enables verbose logging.
```

<a id="sym-1986501"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/logging.h, строка 148 · prototype

```
partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Gets the current log level.
```

<a id="sym-1986502"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/logging.h, строка 151 · prototype

```
partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Used by PA_LOG_IS_ON to lazy-evaluate stream arguments.
```

<a id="sym-1986503"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/logging.h, строка 154 · prototype

```
partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Gets the PA_VLOG default verbosity level.
```

<a id="sym-1986504"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/logging.h, строка 165 · prototype

```
partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986505"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/logging.h, строка 167 · prototype

```
partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986506"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/logging.h, строка 345 · prototype

```
partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986507"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/logging.h, строка 405 · prototype

```
partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986508"></a>

## partition_alloc::internal::logging::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/logging.h, строка 422 · function

```
meta:class partition_alloc::internal::logging::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
This class more or less represents a particular log message.  You
create an instance of LogMessage and then stream stuff to it.
When you finish streaming to it, ~LogMessage is called and the
full message gets streamed to the appropriate destination.

You shouldn't actually use LogMessage's constructor to log things,
though.  You should use the PA_LOG() macro (and variants thereof)
above.
```

<a id="sym-1986509"></a>

## partition_alloc::internal::base::mac::CFCast

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 29 · prototype

```
T partition_alloc::internal::base::mac::CFCast(const CFTypeRef & cf_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986510"></a>

## partition_alloc::internal::base::mac::CFCastStrict

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 32 · prototype

```
T partition_alloc::internal::base::mac::CFCastStrict(const CFTypeRef & cf_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986511"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 41 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFArray)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986512"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 42 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFBag)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986513"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 43 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFBoolean)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986514"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 44 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFData)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986515"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 45 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFDate)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986516"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 46 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFDictionary)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986517"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 47 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFNull)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986518"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 48 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFNumber)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986519"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 49 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFSet)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986520"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 50 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFString)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986521"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 51 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFURL)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986522"></a>

## partition_alloc::internal::base::mac::PA_CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/foundation_util.h, строка 52 · prototype

```
partition_alloc::internal::base::mac::PA_CF_CAST_DECL(CFUUID)
```

[Одноимённые определения макроса](macros.md#macro-1628)

<a id="sym-1986523"></a>

## partition_alloc::internal::base::mac::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/mac_util.h, строка 21 · prototype

```
partition_alloc::internal::base::mac::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Returns the system's macOS major and minor version numbers combined into an
integer value. For example, for macOS Sierra this returns 1012, and for macOS
Big Sur it returns 1100. Note that the accuracy returned by this function is
as granular as the major version number of Darwin.
```

<a id="sym-1986524"></a>

## partition_alloc::internal::base::mac::IsOSLaterThan13_DontCallThis

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/mac_util.h, строка 115 · function

```
partition_alloc::internal::base::mac::IsOSLaterThan13_DontCallThis()
```

AST · строки 115–117

```
116 Возвращает !IsAtMostOS13()
```

<a id="sym-1986525"></a>

## partition_alloc::internal::base::internal::ScopedCFTypeRefTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_cftyperef.h, строка 32 · function

```
CFT partition_alloc::internal::base::internal::ScopedCFTypeRefTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-1986526"></a>

## partition_alloc::internal::base::internal::ScopedCFTypeRefTraits::Retain

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_cftyperef.h, строка 33 · function

```
CFT partition_alloc::internal::base::internal::ScopedCFTypeRefTraits::Retain(CFT object)
```

AST · строки 33–36

```
34 Вызывает CFRetain(object)
35 Возвращает object
```

<a id="sym-1986527"></a>

## partition_alloc::internal::base::internal::ScopedCFTypeRefTraits::Release

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_cftyperef.h, строка 37 · function

```
void partition_alloc::internal::base::internal::ScopedCFTypeRefTraits::Release(CFT object)
```

Передаёт управление CFRelease с аргументами object. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает CFRelease(object)
```

<a id="sym-1986528"></a>

## partition_alloc::internal::base::ScopedTypeRef::ScopedTypeRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 55 · function

```
partition_alloc::internal::base::ScopedTypeRef::ScopedTypeRef(element_type object=Traits::InvalidValue (),base::scoped_policy::OwnershipPolicy policy=base::scoped_policy::ASSUME)
```

AST · строки 55–61

```
58 Инициализирует — : object_(object)
59 Если (object_ && policy == base::scoped_policy::RETAIN)
60   Записывает в object_ значение Traits::Retain(object_)
```

<a id="sym-1986529"></a>

## partition_alloc::internal::base::ScopedTypeRef::ScopedTypeRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 63 · function

```
partition_alloc::internal::base::ScopedTypeRef::ScopedTypeRef(const ScopedTypeRef<T,Traits> & that)
```

AST · строки 63–66

```
63 Инициализирует — : object_(that.object_)
64 Если (object_)
65   Записывает в object_ значение Traits::Retain(object_)
```

<a id="sym-1986530"></a>

## partition_alloc::internal::base::ScopedTypeRef::ScopedTypeRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 70 · function

```
partition_alloc::internal::base::ScopedTypeRef::ScopedTypeRef(const ScopedTypeRef<R,RTraits> & that_as_subclass)
```

AST · строки 70–74

```
71 Инициализирует — : object_(that_as_subclass.get())
72 Если (object_)
73   Записывает в object_ значение Traits::Retain(object_)
```

<a id="sym-1986531"></a>

## partition_alloc::internal::base::ScopedTypeRef::ScopedTypeRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 76 · function

```
partition_alloc::internal::base::ScopedTypeRef::ScopedTypeRef(ScopedTypeRef<T,Traits> && that)
```

AST · строки 76–78

```
76 Инициализирует — : object_(that.object_)
77 Записывает в that.object_ значение Traits::InvalidValue()
```

<a id="sym-1986532"></a>

## partition_alloc::internal::base::ScopedTypeRef::~ScopedTypeRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 80 · function

```
partition_alloc::internal::base::ScopedTypeRef::~ScopedTypeRef()
```

AST · строки 80–83

```
81 Если (object_)
82   Вызывает Traits::Release(object_)
```

<a id="sym-1986533"></a>

## partition_alloc::internal::base::ScopedTypeRef::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 85 · function

```
ScopedTypeRef & partition_alloc::internal::base::ScopedTypeRef::operator =(const ScopedTypeRef<T,Traits> & that)
```

Границы Ctags · строки 85–88

```
86 Вызывает reset(that.get(), base::scoped_policy::RETAIN)
87 Возвращает *this
```

<a id="sym-1986534"></a>

## partition_alloc::internal::base::ScopedTypeRef::InitializeInto

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 93 · function

```
element_type * partition_alloc::internal::base::ScopedTypeRef::InitializeInto()
```

AST · строки 93–96

```
94 Вызывает PA_DCHECK(!object_)
95 Возвращает &object_
```

<a id="sym-1986535"></a>

## partition_alloc::internal::base::ScopedTypeRef::reset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 98 · function

```
void partition_alloc::internal::base::ScopedTypeRef::reset(const ScopedTypeRef<T,Traits> & that)
```

AST · строки 98–100

```
99 Вызывает reset(that.get(), base::scoped_policy::RETAIN)
```

<a id="sym-1986536"></a>

## partition_alloc::internal::base::ScopedTypeRef::reset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 102 · function

```
void partition_alloc::internal::base::ScopedTypeRef::reset(element_type object=Traits::InvalidValue (),base::scoped_policy::OwnershipPolicy policy=base::scoped_policy::ASSUME)
```

AST · строки 102–110

```
105 Если (object && policy == base::scoped_policy::RETAIN)
106   Записывает в object значение Traits::Retain(object)
107 Если (object_)
108   Вызывает Traits::Release(object_)
109 Записывает в object_ значение object
```

<a id="sym-1986537"></a>

## partition_alloc::internal::base::ScopedTypeRef::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 112 · function

```
bool partition_alloc::internal::base::ScopedTypeRef::operator ==(const ScopedTypeRef & that) const
```

Результат определяет оператор == для левого операнда object_ и правого операнда that.object_.

AST · строки 112–114

```
113 Возвращает object_ == that.object_
```

<a id="sym-1986538"></a>

## partition_alloc::internal::base::ScopedTypeRef::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 116 · function

```
bool partition_alloc::internal::base::ScopedTypeRef::operator !=(const ScopedTypeRef & that) const
```

Результат определяет оператор != для левого операнда object_ и правого операнда that.object_.

AST · строки 116–118

```
117 Возвращает object_ != that.object_
```

<a id="sym-1986539"></a>

## partition_alloc::internal::base::ScopedTypeRef::operator element_type

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 120 · function

```
partition_alloc::internal::base::ScopedTypeRef::operator element_type() const
```

Границы Ctags · строки 120–120

```
120 Возвращает object_
```

<a id="sym-1986540"></a>

## partition_alloc::internal::base::ScopedTypeRef::get

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 122 · function

```
element_type partition_alloc::internal::base::ScopedTypeRef::get() const
```

AST · строки 122–122

```
122 Возвращает object_
```

<a id="sym-1986541"></a>

## partition_alloc::internal::base::ScopedTypeRef::swap

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 124 · function

```
void partition_alloc::internal::base::ScopedTypeRef::swap(ScopedTypeRef & that)
```

AST · строки 124–128

```
125 Объявляет — element_type temp = that.object_;
126 Записывает в that.object_ значение object_
127 Записывает в object_ значение temp
```

<a id="sym-1986542"></a>

## partition_alloc::internal::base::ScopedTypeRef::release

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/mac/scoped_typeref.h, строка 133 · function

```
element_type partition_alloc::internal::base::ScopedTypeRef::release()
```

AST · строки 133–137

```
134 Объявляет — element_type temp = object_;
135 Записывает в object_ значение Traits::InvalidValue()
136 Возвращает temp
```

<a id="sym-1986543"></a>

## partition_alloc::internal::base::subtle::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/ref_counted.h, строка 19 · function

```
meta:class partition_alloc::internal::base::subtle::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986544"></a>

## partition_alloc::internal::base::AdoptRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 28 · prototype

```
scoped_refptr<T> partition_alloc::internal::base::AdoptRef(T * t)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986549)

<a id="sym-1986545"></a>

## partition_alloc::internal::base::subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 41 · function

```
bool partition_alloc::internal::base::subtle::IsRefCountPreferenceOverridden(const T *,const RefCountedThreadSafe<U,V> *)
```

AST · строки 41–46

```
44 Возвращает !std::is_same<std::decay_t<decltype(T::kRefCountPreference)>, std::decay_t<decltype(U::kRefCountPreference)>>::value
```

<a id="sym-1986546"></a>

## partition_alloc::internal::base::subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 48 · function

```
bool partition_alloc::internal::base::subtle::IsRefCountPreferenceOverridden(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–50

```
49 Возвращает false
```

<a id="sym-1986547"></a>

## partition_alloc::internal::base::subtle::AssertRefCountBaseMatches

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 53 · function

```
void partition_alloc::internal::base::subtle::AssertRefCountBaseMatches(const T *,const RefCountedThreadSafe<U,V> *)
```

AST · строки 53–58

```
55 Операция — static_assert( std::is_base_of_v<U, T>, "T implements RefCountedThreadSafe<U>, but U is not a base of T.");
```

<a id="sym-1986548"></a>

## partition_alloc::internal::base::subtle::AssertRefCountBaseMatches

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 60 · function

```
void partition_alloc::internal::base::subtle::AssertRefCountBaseMatches(...)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1986549"></a>

## partition_alloc::internal::base::AdoptRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 68 · function

```
scoped_refptr<T> partition_alloc::internal::base::AdoptRef(T * obj)
```

AST · строки 68–77

```
69 Операция — using Tag = std::decay_t<decltype(T::kRefCountPreference)>;
70 Операция — static_assert(std::is_same<subtle::StartRefCountFromOneTag, Tag>::value, "Use AdoptRef only if the reference count starts from one.");
73 Вызывает PA_DCHECK(obj)
74 Вызывает PA_DCHECK(obj->HasOneRef())
75 Вызывает obj->Adopted()
76 Возвращает scoped_refptr<T>(obj, subtle::kAdoptRefTag)
```

<a id="sym-1986550"></a>

## partition_alloc::internal::base::subtle::AdoptRefIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 82 · function

```
scoped_refptr<T> partition_alloc::internal::base::subtle::AdoptRefIfNeeded(T * obj,StartRefCountFromZeroTag)
```

AST · строки 82–84

```
83 Возвращает scoped_refptr<T>(obj)
```

<a id="sym-1986551"></a>

## partition_alloc::internal::base::subtle::AdoptRefIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 87 · function

```
scoped_refptr<T> partition_alloc::internal::base::subtle::AdoptRefIfNeeded(T * obj,StartRefCountFromOneTag)
```

Возвращает результат AdoptRef с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает AdoptRef(obj)
```

<a id="sym-1986552"></a>

## partition_alloc::internal::base::MakeRefCounted

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 96 · function

```
scoped_refptr<T> partition_alloc::internal::base::MakeRefCounted(Args &&...args)
```

AST · строки 96–99

```
97 Объявляет — T* obj = new T(std::forward<Args>(args)...);
98 Возвращает subtle::AdoptRefIfNeeded(obj, T::kRefCountPreference)
```

<a id="sym-1986553"></a>

## partition_alloc::internal::base::WrapRefCounted

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 104 · function

```
scoped_refptr<T> partition_alloc::internal::base::WrapRefCounted(T * t)
```

AST · строки 104–106

```
105 Возвращает scoped_refptr<T>(t)
```

<a id="sym-1986554"></a>

## partition_alloc::internal::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 177 · prototype

```
partition_alloc::internal::scoped_refptr::scoped_refptr()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986555"></a>

## partition_alloc::internal::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 180 · function

```
partition_alloc::internal::scoped_refptr::scoped_refptr(std::nullptr_t)
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1986556"></a>

## partition_alloc::internal::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 188 · function

```
partition_alloc::internal::scoped_refptr::scoped_refptr(T * p)
```

AST · строки 188–191

```
188 Инициализирует — : ptr_(p)
189 Если (ptr_)
190   Вызывает AddRef(ptr_)
```

<a id="sym-1986557"></a>

## partition_alloc::internal::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 195 · function

```
partition_alloc::internal::scoped_refptr::scoped_refptr(const scoped_refptr & r)
```

AST · строки 195–195

```
195 Инициализирует — : scoped_refptr(r.ptr_)
195 Пустое тело функции.
```

<a id="sym-1986558"></a>

## partition_alloc::internal::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 201 · function

```
partition_alloc::internal::scoped_refptr::scoped_refptr(const scoped_refptr<U> & r)
```

AST · строки 201–201

```
201 Инициализирует — : scoped_refptr(r.ptr_)
201 Пустое тело функции.
```

<a id="sym-1986559"></a>

## partition_alloc::internal::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 205 · function

```
partition_alloc::internal::scoped_refptr::scoped_refptr(scoped_refptr && r)
```

AST · строки 205–205

```
205 Инициализирует — : ptr_(r.ptr_)
205 Записывает в r.ptr_ значение nullptr
```

<a id="sym-1986560"></a>

## partition_alloc::internal::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 211 · function

```
partition_alloc::internal::scoped_refptr::scoped_refptr(scoped_refptr<U> && r)
```

AST · строки 211–213

```
211 Инициализирует — : ptr_(r.ptr_)
212 Записывает в r.ptr_ значение nullptr
```

<a id="sym-1986561"></a>

## partition_alloc::internal::scoped_refptr::~scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 215 · function

```
partition_alloc::internal::scoped_refptr::~scoped_refptr()
```

AST · строки 215–223

```
216 Операция — static_assert(!base::subtle::IsRefCountPreferenceOverridden( static_cast<T*>(nullptr), static_cast<T*>(nullptr)), "It's unsafe to override the ref count preference." " Please remove REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE" " from subclasses.");
221 Если (ptr_)
222   Вызывает Release(ptr_)
```

<a id="sym-1986562"></a>

## partition_alloc::internal::scoped_refptr::get

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 225 · function

```
T * partition_alloc::internal::scoped_refptr::get() const
```

AST · строки 225–225

```
225 Возвращает ptr_
```

<a id="sym-1986563"></a>

## partition_alloc::internal::scoped_refptr::operator *

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 227 · function

```
T & partition_alloc::internal::scoped_refptr::operator *() const
```

Границы Ctags · строки 227–230

```
228 Вызывает PA_DCHECK(ptr_)
229 Возвращает *ptr_
```

<a id="sym-1986564"></a>

## partition_alloc::internal::scoped_refptr::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 232 · function

```
T * partition_alloc::internal::scoped_refptr::operator ->() const
```

AST · строки 232–235

```
233 Вызывает PA_DCHECK(ptr_)
234 Возвращает ptr_
```

<a id="sym-1986565"></a>

## partition_alloc::internal::scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 237 · function

```
scoped_refptr & partition_alloc::internal::scoped_refptr::operator =(std::nullptr_t)
```

Границы Ctags · строки 237–240

```
238 Вызывает reset()
239 Возвращает *this
```

<a id="sym-1986566"></a>

## partition_alloc::internal::scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 242 · function

```
scoped_refptr & partition_alloc::internal::scoped_refptr::operator =(T * p)
```

Границы Ctags · строки 242–242

```
242 Возвращает *this = scoped_refptr(p)
```

<a id="sym-1986567"></a>

## partition_alloc::internal::scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 245 · function

```
scoped_refptr & partition_alloc::internal::scoped_refptr::operator =(scoped_refptr r)
```

Границы Ctags · строки 245–248

```
246 Вызывает swap(r)
247 Возвращает *this
```

<a id="sym-1986568"></a>

## partition_alloc::internal::scoped_refptr::reset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 252 · function

```
void partition_alloc::internal::scoped_refptr::reset()
```

AST · строки 252–252

```
252 Вызывает scoped_refptr().swap(*this)
```

<a id="sym-1986569"></a>

## partition_alloc::internal::scoped_refptr::release

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 256 · prototype

```
T * partition_alloc::internal::scoped_refptr::release()
```

[Разбор связанной реализации](symbols-1987.md#sym-1986578)

Комментарий исходника

```
Returns the owned pointer (if any), releasing ownership to the caller. The
caller is responsible for managing the lifetime of the reference.
```

<a id="sym-1986570"></a>

## partition_alloc::internal::scoped_refptr::swap

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 258 · function

```
void partition_alloc::internal::scoped_refptr::swap(scoped_refptr & r)
```

Передаёт управление std::swap с аргументами ptr_, r.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 258–258

```
258 Вызывает std::swap(ptr_, r.ptr_)
```

<a id="sym-1986571"></a>

## partition_alloc::internal::scoped_refptr::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 260 · function

```
partition_alloc::internal::scoped_refptr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 260–260

```
260 Возвращает ptr_ != nullptr
```

<a id="sym-1986572"></a>

## partition_alloc::internal::scoped_refptr::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 263 · function

```
bool partition_alloc::internal::scoped_refptr::operator ==(const scoped_refptr<U> & rhs) const
```

AST · строки 263–265

```
264 Возвращает ptr_ == rhs.get()
```

<a id="sym-1986573"></a>

## partition_alloc::internal::scoped_refptr::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 268 · function

```
bool partition_alloc::internal::scoped_refptr::operator !=(const scoped_refptr<U> & rhs) const
```

AST · строки 268–270

```
269 Возвращает !operator==(rhs)
```

<a id="sym-1986574"></a>

## partition_alloc::internal::scoped_refptr::operator <

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 273 · function

```
bool partition_alloc::internal::scoped_refptr::operator <(const scoped_refptr<U> & rhs) const
```

AST · строки 273–275

```
274 Возвращает ptr_ < rhs.get()
```

<a id="sym-1986575"></a>

## partition_alloc::internal::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 284 · function

```
partition_alloc::internal::scoped_refptr::scoped_refptr(T * p,base::subtle::AdoptRefTag)
```

AST · строки 284–284

```
284 Инициализирует — : ptr_(p)
284 Пустое тело функции.
```

<a id="sym-1986576"></a>

## partition_alloc::internal::scoped_refptr::AddRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 294 · prototype

```
void partition_alloc::internal::scoped_refptr::AddRef(T * ptr)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986579)

Комментарий исходника

```
Non-inline helpers to allow:
class Opaque;
extern template class scoped_refptr<Opaque>;
Otherwise the compiler will complain that Opaque is an incomplete type.
```

<a id="sym-1986577"></a>

## partition_alloc::internal::scoped_refptr::Release

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 295 · prototype

```
void partition_alloc::internal::scoped_refptr::Release(T * ptr)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986580)

<a id="sym-1986578"></a>

## partition_alloc::internal::scoped_refptr::release

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 299 · function

```
T * partition_alloc::internal::scoped_refptr::release()
```

AST · строки 299–303

```
300 Объявляет — T* ptr = ptr_;
301 Записывает в ptr_ значение nullptr
302 Возвращает ptr
```

<a id="sym-1986579"></a>

## partition_alloc::internal::scoped_refptr::AddRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 307 · function

```
void partition_alloc::internal::scoped_refptr::AddRef(T * ptr)
```

AST · строки 307–310

```
308 Вызывает base::subtle::AssertRefCountBaseMatches(ptr, ptr)
309 Вызывает ptr->AddRef()
```

<a id="sym-1986580"></a>

## partition_alloc::internal::scoped_refptr::Release

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 314 · function

```
void partition_alloc::internal::scoped_refptr::Release(T * ptr)
```

AST · строки 314–317

```
315 Вызывает base::subtle::AssertRefCountBaseMatches(ptr, ptr)
316 Вызывает ptr->Release()
```

<a id="sym-1986581"></a>

## partition_alloc::internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 320 · function

```
bool partition_alloc::internal::operator ==(const scoped_refptr<T> & lhs,const U * rhs)
```

AST · строки 320–322

```
321 Возвращает lhs.get() == rhs
```

<a id="sym-1986582"></a>

## partition_alloc::internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 325 · function

```
bool partition_alloc::internal::operator ==(const T * lhs,const scoped_refptr<U> & rhs)
```

AST · строки 325–327

```
326 Возвращает lhs == rhs.get()
```

<a id="sym-1986583"></a>

## partition_alloc::internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 330 · function

```
bool partition_alloc::internal::operator ==(const scoped_refptr<T> & lhs,std::nullptr_t null)
```

AST · строки 330–332

```
331 Возвращает !static_cast<bool>(lhs)
```

<a id="sym-1986584"></a>

## partition_alloc::internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 335 · function

```
bool partition_alloc::internal::operator ==(std::nullptr_t null,const scoped_refptr<T> & rhs)
```

AST · строки 335–337

```
336 Возвращает !static_cast<bool>(rhs)
```

<a id="sym-1986585"></a>

## partition_alloc::internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 340 · function

```
bool partition_alloc::internal::operator !=(const scoped_refptr<T> & lhs,const U * rhs)
```

AST · строки 340–342

```
341 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1986586"></a>

## partition_alloc::internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 345 · function

```
bool partition_alloc::internal::operator !=(const T * lhs,const scoped_refptr<U> & rhs)
```

AST · строки 345–347

```
346 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1986587"></a>

## partition_alloc::internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 350 · function

```
bool partition_alloc::internal::operator !=(const scoped_refptr<T> & lhs,std::nullptr_t null)
```

AST · строки 350–352

```
351 Возвращает !operator==(lhs, null)
```

<a id="sym-1986588"></a>

## partition_alloc::internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 355 · function

```
bool partition_alloc::internal::operator !=(std::nullptr_t null,const scoped_refptr<T> & rhs)
```

AST · строки 355–357

```
356 Возвращает !operator==(null, rhs)
```

<a id="sym-1986589"></a>

## partition_alloc::internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 360 · function

```
std::ostream & partition_alloc::internal::operator <<(std::ostream & out,const scoped_refptr<T> & p)
```

Границы Ctags · строки 360–362

```
361 Возвращает out << p.get()
```

<a id="sym-1986590"></a>

## partition_alloc::internal::swap

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/memory/scoped_refptr.h, строка 365 · function

```
void partition_alloc::internal::swap(scoped_refptr<T> & lhs,scoped_refptr<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 365–367

```
366 Вызывает lhs.swap(rhs)
```

<a id="sym-1986591"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/native_library.h, строка 49 · function

```
meta:struct partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

Границы Ctags · строки 49–62

```
50 Ветка препроцессора — #if BUILDFLAG(IS_WIN)
51   Вложенное определение — NativeLibraryLoadError() : code(0) {}
55 Объявляет — std::string ToString() const;
57 Ветка препроцессора — #if BUILDFLAG(IS_WIN)
58   Объявляет — DWORD code;
59   Ветка препроцессора — #elif BUILDFLAG(IS_POSIX) || BUILDFLAG(IS_FUCHSIA)
60     Объявляет — std::string message;
```

<a id="sym-1986592"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/native_library.h, строка 64 · function

```
meta:struct partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

Границы Ctags · строки 64–74

```
65 Вложенное определение — NativeLibraryOptions() = default;
66 Вложенное определение — NativeLibraryOptions(const NativeLibraryOptions& options) = default;
73 Объявляет — bool prefer_own_symbols = false;
```

<a id="sym-1986593"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/native_library.h, строка 79 · prototype

```
partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Loads a native library from disk.  Release it with UnloadNativeLibrary when
you're done.  Returns NULL on failure.
If |error| is not NULL, it may be filled in on load error.
```

<a id="sym-1986594"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/native_library.h, строка 86 · prototype

```
partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Loads a native library from disk.  Release it with UnloadNativeLibrary when
you're done.  Returns NULL on failure.
If |error| is not NULL, it may be filled in on load error.
```

<a id="sym-1986595"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/native_library.h, строка 92 · prototype

```
partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Gets a function pointer from a native library.
```

<a id="sym-1986596"></a>

## partition_alloc::internal::base::NoDestructor::NoDestructor

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 87 · function

```
partition_alloc::internal::base::NoDestructor::NoDestructor(Args &&...args)
```

AST · строки 87–89

```
88 Операция — new (storage_) T(std::forward<Args>(args)...)
```

<a id="sym-1986597"></a>

## partition_alloc::internal::base::NoDestructor::NoDestructor

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 93 · function

```
partition_alloc::internal::base::NoDestructor::NoDestructor(const T & x)
```

AST · строки 93–93

```
93 Операция — new (storage_) T(x)
```

<a id="sym-1986598"></a>

## partition_alloc::internal::base::NoDestructor::NoDestructor

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 94 · function

```
partition_alloc::internal::base::NoDestructor::NoDestructor(T && x)
```

AST · строки 94–94

```
94 Операция — new (storage_) T(std::move(x))
```

<a id="sym-1986599"></a>

## partition_alloc::internal::base::NoDestructor::NoDestructor

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 96 · prototype

```
partition_alloc::internal::base::NoDestructor::NoDestructor(const NoDestructor &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1986600"></a>

## partition_alloc::internal::base::NoDestructor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 97 · prototype

```
NoDestructor & partition_alloc::internal::base::NoDestructor::operator =(const NoDestructor &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1986601"></a>

## partition_alloc::internal::base::NoDestructor::~NoDestructor

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 99 · prototype

```
partition_alloc::internal::base::NoDestructor::~NoDestructor()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986602"></a>

## partition_alloc::internal::base::NoDestructor::operator *

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 101 · function

```
const T & partition_alloc::internal::base::NoDestructor::operator *() const
```

Границы Ctags · строки 101–101

```
101 Возвращает *get()
```

<a id="sym-1986603"></a>

## partition_alloc::internal::base::NoDestructor::operator *

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 102 · function

```
T & partition_alloc::internal::base::NoDestructor::operator *()
```

Границы Ctags · строки 102–102

```
102 Возвращает *get()
```

<a id="sym-1986604"></a>

## partition_alloc::internal::base::NoDestructor::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 104 · function

```
const T * partition_alloc::internal::base::NoDestructor::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает get()
```

<a id="sym-1986605"></a>

## partition_alloc::internal::base::NoDestructor::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 105 · function

```
T * partition_alloc::internal::base::NoDestructor::operator ->()
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает get()
```

<a id="sym-1986606"></a>

## partition_alloc::internal::base::NoDestructor::get

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 107 · function

```
const T * partition_alloc::internal::base::NoDestructor::get() const
```

AST · строки 107–107

```
107 Возвращает reinterpret_cast<const T*>(storage_)
```

<a id="sym-1986607"></a>

## partition_alloc::internal::base::NoDestructor::get

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/no_destructor.h, строка 108 · function

```
T * partition_alloc::internal::base::NoDestructor::get()
```

AST · строки 108–108

```
108 Возвращает reinterpret_cast<T*>(storage_)
```

<a id="sym-1986608"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 29 · prototype

```
partition_alloc::internal::base::internal::CheckedNumeric::CheckedNumeric()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986609"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 33 · function

```
partition_alloc::internal::base::internal::CheckedNumeric::CheckedNumeric(const CheckedNumeric<Src> & rhs)
```

AST · строки 33–34

```
34 Инициализирует — : state_(rhs.state_.value(), rhs.IsValid())
34 Пустое тело функции.
```

<a id="sym-1986610"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 39 · function

```
partition_alloc::internal::base::internal::CheckedNumeric::CheckedNumeric(Src value)
```

AST · строки 39–42

```
40 Инициализирует — : state_(value)
41 Операция — static_assert(UnderlyingType<Src>::is_numeric, "Argument must be numeric.");
```

<a id="sym-1986611"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 47 · function

```
partition_alloc::internal::base::internal::CheckedNumeric::CheckedNumeric(StrictNumeric<Src> value)
```

AST · строки 47–49

```
49 Инициализирует — : state_(static_cast<Src>(value))
49 Пустое тело функции.
```

<a id="sym-1986612"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 55 · function

```
bool partition_alloc::internal::base::internal::CheckedNumeric::IsValid() const
```

AST · строки 55–58

```
56 Возвращает state_.is_valid() && IsValueInRangeForNumericType<Dst>(state_.value())
```

<a id="sym-1986613"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::AssignIfValid

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 70 · function

```
bool partition_alloc::internal::base::internal::CheckedNumeric::AssignIfValid(Dst * result) const
```

AST · строки 70–74

```
71 Возвращает PA_BASE_NUMERICS_LIKELY(IsValid<Dst>()) ? ((*result = static_cast<Dst>(state_.value())), true) : false
```

<a id="sym-1986614"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::ValueOrDie

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 85 · function

```
StrictNumeric<Dst> partition_alloc::internal::base::internal::CheckedNumeric::ValueOrDie() const
```

AST · строки 85–89

```
86 Возвращает PA_BASE_NUMERICS_LIKELY(IsValid<Dst>()) ? static_cast<Dst>(state_.value()) : CheckHandler::template HandleFailure<Dst>()
```

<a id="sym-1986615"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::ValueOrDefault

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 98 · function

```
StrictNumeric<Dst> partition_alloc::internal::base::internal::CheckedNumeric::ValueOrDefault(const Src default_value) const
```

AST · строки 98–102

```
99 Возвращает PA_BASE_NUMERICS_LIKELY(IsValid<Dst>()) ? static_cast<Dst>(state_.value()) : checked_cast<Dst>(default_value)
```

<a id="sym-1986616"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::Cast

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 108 · function

```
CheckedNumeric<typename UnderlyingType<Dst>::type> partition_alloc::internal::base::internal::CheckedNumeric::Cast() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 108–110

```
109 Возвращает *this
```

<a id="sym-1986617"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator +=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 120 · prototype

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator +=(const Src rhs)
```

Комментарий исходника

```
Prototypes for the supported arithmetic operator overloads.
```

<a id="sym-1986618"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator -=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 122 · prototype

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator -=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986619"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator *=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 124 · prototype

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator *=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986620"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator /=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 126 · prototype

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator /=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986621"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator %=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 128 · prototype

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator %=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986622"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator <<=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 130 · prototype

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator <<=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986623"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator >>=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 132 · prototype

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator >>=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986624"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator &=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 134 · prototype

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator &=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986625"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator |=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 136 · prototype

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator |=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986626"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator ^=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 138 · prototype

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator ^=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986627"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator -

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 140 · function

```
CheckedNumeric partition_alloc::internal::base::internal::CheckedNumeric::operator -() const
```

AST · строки 140–152

```
142 Если (!PA_IsConstantEvaluated() && std::is_signed<T>::value && std::is_floating_point<T>::value)
144   Возвращает FastRuntimeNegate()
147 Объявляет — const bool is_valid = IsValid() && (!std::is_signed<T>::value || std::is_floating_point<T>::value || NegateWrapper(state_.value()) != std::numeric_limits<T>::lowest());
151 Возвращает CheckedNumeric<T>(NegateWrapper(state_.value()), is_valid)
```

<a id="sym-1986628"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator ~

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 154 · function

```
CheckedNumeric partition_alloc::internal::base::internal::CheckedNumeric::operator ~() const
```

AST · строки 154–157

```
155 Возвращает CheckedNumeric<decltype(InvertWrapper(T()))>( InvertWrapper(state_.value()), IsValid())
```

<a id="sym-1986629"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::Abs

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 159 · function

```
CheckedNumeric partition_alloc::internal::base::internal::CheckedNumeric::Abs() const
```

AST · строки 159–161

```
160 Возвращает !IsValueNegative(state_.value()) ? *this : -*this
```

<a id="sym-1986630"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::Max

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 164 · function

```
CheckedNumeric<typename MathWrapper<CheckedMaxOp,T,U>::type> partition_alloc::internal::base::internal::CheckedNumeric::Max(const U rhs) const
```

Возвращает результат CheckMax с аргументами *this, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает CheckMax(*this, rhs)
```

<a id="sym-1986631"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::Min

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 170 · function

```
CheckedNumeric<typename MathWrapper<CheckedMinOp,T,U>::type> partition_alloc::internal::base::internal::CheckedNumeric::Min(const U rhs) const
```

Возвращает результат CheckMin с аргументами *this, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает CheckMin(*this, rhs)
```

<a id="sym-1986632"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::UnsignedAbs

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 179 · function

```
CheckedNumeric<typename UnsignedOrFloatForSize<T>::type> partition_alloc::internal::base::internal::CheckedNumeric::UnsignedAbs() const
```

AST · строки 179–182

```
180 Возвращает CheckedNumeric<typename UnsignedOrFloatForSize<T>::type>( SafeUnsignedAbs(state_.value()), state_.is_valid())
```

<a id="sym-1986633"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 184 · function

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator ++()
```

Границы Ctags · строки 184–187

```
185 Обновляет *this операцией += с 1
186 Возвращает *this
```

<a id="sym-1986634"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 189 · function

```
CheckedNumeric partition_alloc::internal::base::internal::CheckedNumeric::operator ++(int)
```

AST · строки 189–193

```
190 Объявляет — CheckedNumeric value = *this;
191 Обновляет *this операцией += с 1
192 Возвращает value
```

<a id="sym-1986635"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator --

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 195 · function

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::operator --()
```

Границы Ctags · строки 195–198

```
196 Обновляет *this операцией -= с 1
197 Возвращает *this
```

<a id="sym-1986636"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::operator --

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 200 · function

```
CheckedNumeric partition_alloc::internal::base::internal::CheckedNumeric::operator --(int)
```

AST · строки 200–205

```
202 Объявляет — const CheckedNumeric value = *this;
203 Обновляет *this операцией -= с 1
204 Возвращает value
```

<a id="sym-1986637"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::MathOp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 212 · function

```
CheckedNumeric partition_alloc::internal::base::internal::CheckedNumeric::MathOp(const L lhs,const R rhs)
```

AST · строки 212–219

```
213 Операция — using Math = typename MathWrapper<M, L, R>::math;
214 Объявляет — T result = 0;
215 Объявляет — const bool is_valid = Wrapper<L>::is_valid(lhs) && Wrapper<R>::is_valid(rhs) && Math::Do(Wrapper<L>::value(lhs), Wrapper<R>::value(rhs), &result);
218 Возвращает CheckedNumeric<T>(result, is_valid)
```

<a id="sym-1986638"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::MathOp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 223 · function

```
CheckedNumeric & partition_alloc::internal::base::internal::CheckedNumeric::MathOp(const R rhs)
```

Границы Ctags · строки 223–231

```
224 Операция — using Math = typename MathWrapper<M, T, R>::math;
225 Объявляет — T result = 0;
226 Объявляет — const bool is_valid = state_.is_valid() && Wrapper<R>::is_valid(rhs) && Math::Do(state_.value(), Wrapper<R>::value(rhs), &result);
229 Записывает в *this значение CheckedNumeric<T>(result, is_valid)
230 Возвращает *this
```

<a id="sym-1986639"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::FastRuntimeNegate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 236 · function

```
CheckedNumeric partition_alloc::internal::base::internal::CheckedNumeric::FastRuntimeNegate() const
```

AST · строки 236–240

```
237 Объявляет — T result;
238 Объявляет — const bool success = CheckedSubOp<T, T>::Do(T(0), state_.value(), &result);
239 Возвращает CheckedNumeric<T>(result, IsValid() && success)
```

<a id="sym-1986640"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 243 · function

```
partition_alloc::internal::base::internal::CheckedNumeric::CheckedNumeric(Src value,bool is_valid)
```

AST · строки 243–244

```
244 Инициализирует — : state_(value, is_valid)
244 Пустое тело функции.
```

<a id="sym-1986641"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 250 · function

```
bool partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::is_valid(Src)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-1986642"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::value

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 251 · function

```
Src partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::value(Src value)
```

AST · строки 251–251

```
251 Возвращает value
```

<a id="sym-1986643"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 256 · function

```
bool partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::is_valid(const CheckedNumeric<Src> v)
```

Возвращает результат v.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–258

```
257 Возвращает v.IsValid()
```

<a id="sym-1986644"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::value

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 259 · function

```
Src partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::value(const CheckedNumeric<Src> v)
```

Возвращает результат v.state_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–261

```
260 Возвращает v.state_.value()
```

<a id="sym-1986645"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 266 · function

```
bool partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::is_valid(const StrictNumeric<Src>)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 266–266

```
266 Возвращает true
```

<a id="sym-1986646"></a>

## partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::value

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 267 · function

```
Src partition_alloc::internal::base::internal::CheckedNumeric::Wrapper::value(const StrictNumeric<Src> v)
```

AST · строки 267–269

```
268 Возвращает static_cast<Src>(v)
```

<a id="sym-1986647"></a>

## partition_alloc::internal::base::internal::IsValidForType

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 275 · function

```
bool partition_alloc::internal::base::internal::IsValidForType(const CheckedNumeric<Src> value)
```

AST · строки 275–277

```
276 Возвращает value.template IsValid<Dst>()
```

<a id="sym-1986648"></a>

## partition_alloc::internal::base::internal::ValueOrDieForType

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 280 · function

```
StrictNumeric<Dst> partition_alloc::internal::base::internal::ValueOrDieForType(const CheckedNumeric<Src> value)
```

AST · строки 280–283

```
282 Возвращает value.template ValueOrDie<Dst>()
```

<a id="sym-1986649"></a>

## partition_alloc::internal::base::internal::ValueOrDefaultForType

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 286 · function

```
StrictNumeric<Dst> partition_alloc::internal::base::internal::ValueOrDefaultForType(const CheckedNumeric<Src> value,const Default default_value)
```

AST · строки 286–290

```
289 Возвращает value.template ValueOrDefault<Dst>(default_value)
```

<a id="sym-1986650"></a>

## partition_alloc::internal::base::internal::MakeCheckedNum

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 295 · function

```
CheckedNumeric<typename UnderlyingType<T>::type> partition_alloc::internal::base::internal::MakeCheckedNum(const T value)
```

AST · строки 295–298

```
297 Возвращает value
```

<a id="sym-1986651"></a>

## partition_alloc::internal::base::internal::CheckMathOp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 304 · function

```
CheckedNumeric<typename MathWrapper<M,L,R>::type> partition_alloc::internal::base::internal::CheckMathOp(const L lhs,const R rhs)
```

AST · строки 304–310

```
307 Операция — using Math = typename MathWrapper<M, L, R>::math;
308 Возвращает CheckedNumeric<typename Math::result_type>::template MathOp<M>(lhs, rhs)
```

<a id="sym-1986652"></a>

## partition_alloc::internal::base::internal::CheckMathOp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 317 · function

```
auto partition_alloc::internal::base::internal::CheckMathOp(const L lhs,const R rhs,const Args...args)
```

AST · строки 317–319

```
318 Возвращает CheckMathOp<M>(CheckMathOp<M>(lhs, rhs), args...)
```

<a id="sym-1986653"></a>

## partition_alloc::internal::base::internal::operator -

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math.h, строка 346 · function

```
L * partition_alloc::internal::base::internal::operator -(L * lhs,const StrictNumeric<R> rhs)
```

AST · строки 346–351

```
347 Объявляет — const uintptr_t result = CheckSub(reinterpret_cast<uintptr_t>(lhs), CheckMul(sizeof(L), static_cast<R>(rhs))) .template ValueOrDie<uintptr_t>();
350 Возвращает reinterpret_cast<L*>(result)
```

<a id="sym-1986654"></a>

## partition_alloc::internal::base::internal::CheckedAddImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 23 · function

```
bool partition_alloc::internal::base::internal::CheckedAddImpl(T x,T y,T * result)
```

AST · строки 23–40

```
24 Операция — static_assert(std::is_integral<T>::value, "Type must be integral");
27 Операция — using UnsignedDst = typename std::make_unsigned<T>::type;
28 Операция — using SignedDst = typename std::make_signed<T>::type;
29 Объявляет — const UnsignedDst ux = static_cast<UnsignedDst>(x);
30 Объявляет — const UnsignedDst uy = static_cast<UnsignedDst>(y);
31 Объявляет — const UnsignedDst uresult = static_cast<UnsignedDst>(ux + uy);
34 Если (std::is_signed<T>::value ? static_cast<SignedDst>((uresult ^ ux) & (uresult ^ uy)) < 0 : uresult < uy)
37   Возвращает false
38 Записывает в *result значение static_cast<T>(uresult)
39 Возвращает true
```

<a id="sym-1986655"></a>

## partition_alloc::internal::base::internal::CheckedAddOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 52 · function

```
bool partition_alloc::internal::base::internal::CheckedAddOp::Do(T x,U y,V * result)
```

AST · строки 52–83

```
53 Если (CheckedAddFastOp<T, U>::is_supported)
54   Возвращает CheckedAddFastOp<T, U>::Do(x, y, result)
57 Операция — using FastPromotion = typename FastIntegerArithmeticPromotion<T, U>::type;
58 Операция — using Promotion = typename std::conditional<(IntegerBitsPlusSign<FastPromotion>::value > IntegerBitsPlusSign<intptr_t>::value), typename BigEnoughPromotion<T, U>::type, FastPromotion>::type;
65 Если (PA_BASE_NUMERICS_UNLIKELY( !IsValueInRangeForNumericType<Promotion>(x) || !IsValueInRangeForNumericType<Promotion>(y)))
68   Возвращает false
71 Объявляет — Promotion presult = {};
72 Объявляет — bool is_valid = true;
73 Если (IsIntegerArithmeticSafe<Promotion, T, U>::value)
74   Записывает в presult значение static_cast<Promotion>(x) + static_cast<Promotion>(y)
75 Иначе
76   Записывает в is_valid значение CheckedAddImpl(static_cast<Promotion>(x), static_cast<Promotion>(y), &presult)
79 Если (!is_valid || !IsValueInRangeForNumericType<V>(presult))
80   Возвращает false
81 Записывает в *result значение static_cast<V>(presult)
82 Возвращает true
```

<a id="sym-1986656"></a>

## partition_alloc::internal::base::internal::CheckedSubImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 87 · function

```
bool partition_alloc::internal::base::internal::CheckedSubImpl(T x,T y,T * result)
```

AST · строки 87–104

```
88 Операция — static_assert(std::is_integral<T>::value, "Type must be integral");
91 Операция — using UnsignedDst = typename std::make_unsigned<T>::type;
92 Операция — using SignedDst = typename std::make_signed<T>::type;
93 Объявляет — const UnsignedDst ux = static_cast<UnsignedDst>(x);
94 Объявляет — const UnsignedDst uy = static_cast<UnsignedDst>(y);
95 Объявляет — const UnsignedDst uresult = static_cast<UnsignedDst>(ux - uy);
98 Если (std::is_signed<T>::value ? static_cast<SignedDst>((uresult ^ ux) & (ux ^ uy)) < 0 : x < y)
101   Возвращает false
102 Записывает в *result значение static_cast<T>(uresult)
103 Возвращает true
```

<a id="sym-1986657"></a>

## partition_alloc::internal::base::internal::CheckedSubOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 116 · function

```
bool partition_alloc::internal::base::internal::CheckedSubOp::Do(T x,U y,V * result)
```

AST · строки 116–147

```
117 Если (CheckedSubFastOp<T, U>::is_supported)
118   Возвращает CheckedSubFastOp<T, U>::Do(x, y, result)
121 Операция — using FastPromotion = typename FastIntegerArithmeticPromotion<T, U>::type;
122 Операция — using Promotion = typename std::conditional<(IntegerBitsPlusSign<FastPromotion>::value > IntegerBitsPlusSign<intptr_t>::value), typename BigEnoughPromotion<T, U>::type, FastPromotion>::type;
129 Если (PA_BASE_NUMERICS_UNLIKELY( !IsValueInRangeForNumericType<Promotion>(x) || !IsValueInRangeForNumericType<Promotion>(y)))
132   Возвращает false
135 Объявляет — Promotion presult = {};
136 Объявляет — bool is_valid = true;
137 Если (IsIntegerArithmeticSafe<Promotion, T, U>::value)
138   Записывает в presult значение static_cast<Promotion>(x) - static_cast<Promotion>(y)
139 Иначе
140   Записывает в is_valid значение CheckedSubImpl(static_cast<Promotion>(x), static_cast<Promotion>(y), &presult)
143 Если (!is_valid || !IsValueInRangeForNumericType<V>(presult))
144   Возвращает false
145 Записывает в *result значение static_cast<V>(presult)
146 Возвращает true
```

<a id="sym-1986658"></a>

## partition_alloc::internal::base::internal::CheckedMulImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 151 · function

```
bool partition_alloc::internal::base::internal::CheckedMulImpl(T x,T y,T * result)
```

AST · строки 151–170

```
152 Операция — static_assert(std::is_integral<T>::value, "Type must be integral");
155 Операция — using UnsignedDst = typename std::make_unsigned<T>::type;
156 Операция — using SignedDst = typename std::make_signed<T>::type;
157 Объявляет — const UnsignedDst ux = SafeUnsignedAbs(x);
158 Объявляет — const UnsignedDst uy = SafeUnsignedAbs(y);
159 Объявляет — const UnsignedDst uresult = static_cast<UnsignedDst>(ux * uy);
160 Объявляет — const bool is_negative = std::is_signed<T>::value && static_cast<SignedDst>(x ^ y) < 0;
165 Если (uy > UnsignedDst(!std::is_signed<T>::value || is_negative) && ux > (std::numeric_limits<T>::max() + UnsignedDst(is_negative)) / uy)
167   Возвращает false
168 Записывает в *result значение static_cast<T>(is_negative ? 0 - uresult : uresult)
169 Возвращает true
```

<a id="sym-1986659"></a>

## partition_alloc::internal::base::internal::CheckedMulOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 182 · function

```
bool partition_alloc::internal::base::internal::CheckedMulOp::Do(T x,U y,V * result)
```

AST · строки 182–211

```
183 Если (CheckedMulFastOp<T, U>::is_supported)
184   Возвращает CheckedMulFastOp<T, U>::Do(x, y, result)
186 Операция — using Promotion = typename FastIntegerArithmeticPromotion<T, U>::type;
188 Если (PA_BASE_NUMERICS_UNLIKELY( (!IsValueInRangeForNumericType<Promotion>(x) || !IsValueInRangeForNumericType<Promotion>(y)) && x && y))
192   Возвращает false
195 Объявляет — Promotion presult = {};
196 Объявляет — bool is_valid = true;
197 Если (CheckedMulFastOp<Promotion, Promotion>::is_supported)
199   Записывает в is_valid значение CheckedMulFastOp<Promotion, Promotion>::Do( static_cast<Promotion>(x), static_cast<Promotion>(y), &presult)
201 Иначе
201   Если (IsIntegerArithmeticSafe<Promotion, T, U>::value)
202     Записывает в presult значение static_cast<Promotion>(x) * static_cast<Promotion>(y)
203   Иначе
204     Записывает в is_valid значение CheckedMulImpl(static_cast<Promotion>(x), static_cast<Promotion>(y), &presult)
207 Если (!is_valid || !IsValueInRangeForNumericType<V>(presult))
208   Возвращает false
209 Записывает в *result значение static_cast<V>(presult)
210 Возвращает true
```

<a id="sym-1986660"></a>

## partition_alloc::internal::base::internal::CheckedDivOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 226 · function

```
bool partition_alloc::internal::base::internal::CheckedDivOp::Do(T x,U y,V * result)
```

AST · строки 226–255

```
227 Если (PA_BASE_NUMERICS_UNLIKELY(!y))
228   Возвращает false
232 Операция — using Promotion = typename BigEnoughPromotion<T, U>::type;
233 Если (PA_BASE_NUMERICS_UNLIKELY( (std::is_signed<T>::value && std::is_signed<U>::value && IsTypeInRangeForNumericType<T, Promotion>::value && static_cast<Promotion>(x) == std::numeric_limits<Promotion>::lowest() && y == static_cast<U>(-1))))
239   Возвращает false
243 Если (PA_BASE_NUMERICS_UNLIKELY( (!IsValueInRangeForNumericType<Promotion>(x) || !IsValueInRangeForNumericType<Promotion>(y)) && x))
247   Возвращает false
250 Объявляет — const Promotion presult = Promotion(x) / Promotion(y);
251 Если (!IsValueInRangeForNumericType<V>(presult))
252   Возвращает false
253 Записывает в *result значение static_cast<V>(presult)
254 Возвращает true
```

<a id="sym-1986661"></a>

## partition_alloc::internal::base::internal::CheckedModOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 268 · function

```
bool partition_alloc::internal::base::internal::CheckedModOp::Do(T x,U y,V * result)
```

AST · строки 268–289

```
269 Если (PA_BASE_NUMERICS_UNLIKELY(!y))
270   Возвращает false
272 Операция — using Promotion = typename BigEnoughPromotion<T, U>::type;
273 Если (PA_BASE_NUMERICS_UNLIKELY( (std::is_signed<T>::value && std::is_signed<U>::value && IsTypeInRangeForNumericType<T, Promotion>::value && static_cast<Promotion>(x) == std::numeric_limits<Promotion>::lowest() && y == static_cast<U>(-1))))
279   Записывает в *result значение 0
280   Возвращает true
283 Объявляет — const Promotion presult = static_cast<Promotion>(x) % static_cast<Promotion>(y);
285 Если (!IsValueInRangeForNumericType<V>(presult))
286   Возвращает false
287 Записывает в *result значение static_cast<Promotion>(presult)
288 Возвращает true
```

<a id="sym-1986662"></a>

## partition_alloc::internal::base::internal::CheckedLshOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 305 · function

```
bool partition_alloc::internal::base::internal::CheckedLshOp::Do(T x,U shift,V * result)
```

AST · строки 305–322

```
307 Если (PA_BASE_NUMERICS_LIKELY( !IsValueNegative(x) && as_unsigned(shift) < as_unsigned(std::numeric_limits<T>::digits)))
311   Записывает в *result значение static_cast<V>(as_unsigned(x) << shift)
313   Возвращает *result >> shift == x
317 Если (!std::is_signed<T>::value || x || as_unsigned(shift) != as_unsigned(std::numeric_limits<T>::digits))
319   Возвращает false
320 Записывает в *result значение 0
321 Возвращает true
```

<a id="sym-1986663"></a>

## partition_alloc::internal::base::internal::CheckedRshOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 338 · function

```
bool partition_alloc::internal::base::internal::CheckedRshOp::Do(T x,U shift,V * result)
```

AST · строки 338–350

```
340 Если (PA_BASE_NUMERICS_UNLIKELY(as_unsigned(shift) >= IntegerBitsPlusSign<T>::value))
342   Возвращает false
345 Объявляет — const T tmp = x >> shift;
346 Если (!IsValueInRangeForNumericType<V>(tmp))
347   Возвращает false
348 Записывает в *result значение static_cast<V>(tmp)
349 Возвращает true
```

<a id="sym-1986664"></a>

## partition_alloc::internal::base::internal::CheckedAndOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 365 · function

```
bool partition_alloc::internal::base::internal::CheckedAndOp::Do(T x,U y,V * result)
```

AST · строки 365–372

```
366 Объявляет — const result_type tmp = static_cast<result_type>(x) & static_cast<result_type>(y);
368 Если (!IsValueInRangeForNumericType<V>(tmp))
369   Возвращает false
370 Записывает в *result значение static_cast<V>(tmp)
371 Возвращает true
```

<a id="sym-1986665"></a>

## partition_alloc::internal::base::internal::CheckedOrOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 387 · function

```
bool partition_alloc::internal::base::internal::CheckedOrOp::Do(T x,U y,V * result)
```

AST · строки 387–394

```
388 Объявляет — const result_type tmp = static_cast<result_type>(x) | static_cast<result_type>(y);
390 Если (!IsValueInRangeForNumericType<V>(tmp))
391   Возвращает false
392 Записывает в *result значение static_cast<V>(tmp)
393 Возвращает true
```

<a id="sym-1986666"></a>

## partition_alloc::internal::base::internal::CheckedXorOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 409 · function

```
bool partition_alloc::internal::base::internal::CheckedXorOp::Do(T x,U y,V * result)
```

AST · строки 409–416

```
410 Объявляет — const result_type tmp = static_cast<result_type>(x) ^ static_cast<result_type>(y);
412 Если (!IsValueInRangeForNumericType<V>(tmp))
413   Возвращает false
414 Записывает в *result значение static_cast<V>(tmp)
415 Возвращает true
```

<a id="sym-1986667"></a>

## partition_alloc::internal::base::internal::CheckedMaxOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 432 · function

```
bool partition_alloc::internal::base::internal::CheckedMaxOp::Do(T x,U y,V * result)
```

AST · строки 432–440

```
433 Объявляет — const result_type tmp = IsGreater<T, U>::Test(x, y) ? static_cast<result_type>(x) : static_cast<result_type>(y);
436 Если (!IsValueInRangeForNumericType<V>(tmp))
437   Возвращает false
438 Записывает в *result значение static_cast<V>(tmp)
439 Возвращает true
```

<a id="sym-1986668"></a>

## partition_alloc::internal::base::internal::CheckedMinOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 456 · function

```
bool partition_alloc::internal::base::internal::CheckedMinOp::Do(T x,U y,V * result)
```

AST · строки 456–464

```
457 Объявляет — const result_type tmp = IsLess<T, U>::Test(x, y) ? static_cast<result_type>(x) : static_cast<result_type>(y);
460 Если (!IsValueInRangeForNumericType<V>(tmp))
461   Возвращает false
462 Записывает в *result значение static_cast<V>(tmp)
463 Возвращает true
```

<a id="sym-1986669"></a>

## partition_alloc::internal::base::internal::CheckedNumericState::CheckedNumericState

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 521 · function

```
partition_alloc::internal::base::internal::CheckedNumericState::CheckedNumericState(Src value=0,bool is_valid=true)
```

AST · строки 521–525

```
522 Инициализирует — : is_valid_(is_valid && IsValueInRangeForNumericType<T>(value)), value_(WellDefinedConversionOrZero(value, is_valid_))
524 Операция — static_assert(std::is_arithmetic<Src>::value, "Argument must be numeric.");
```

<a id="sym-1986670"></a>

## partition_alloc::internal::base::internal::CheckedNumericState::CheckedNumericState

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 528 · function

```
partition_alloc::internal::base::internal::CheckedNumericState::CheckedNumericState(const CheckedNumericState<Src> & rhs)
```

AST · строки 528–529

```
529 Инициализирует — : CheckedNumericState(rhs.value(), rhs.is_valid())
529 Пустое тело функции.
```

<a id="sym-1986671"></a>

## partition_alloc::internal::base::internal::CheckedNumericState::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 531 · function

```
bool partition_alloc::internal::base::internal::CheckedNumericState::is_valid() const
```

AST · строки 531–531

```
531 Возвращает is_valid_
```

<a id="sym-1986672"></a>

## partition_alloc::internal::base::internal::CheckedNumericState::value

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 533 · function

```
T partition_alloc::internal::base::internal::CheckedNumericState::value() const
```

AST · строки 533–533

```
533 Возвращает value_
```

<a id="sym-1986673"></a>

## partition_alloc::internal::base::internal::CheckedNumericState::WellDefinedConversionOrZero

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 538 · function

```
T partition_alloc::internal::base::internal::CheckedNumericState::WellDefinedConversionOrZero(Src value,bool is_valid)
```

AST · строки 538–543

```
539 Операция — using SrcType = typename internal::UnderlyingType<Src>::type;
540 Возвращает (std::is_integral<SrcType>::value || is_valid) ? static_cast<T>(value) : 0
```

<a id="sym-1986674"></a>

## partition_alloc::internal::base::internal::CheckedNumericState::CheckedNumericState

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 557 · function

```
partition_alloc::internal::base::internal::CheckedNumericState::CheckedNumericState(Src value=0.0,bool is_valid=true)
```

AST · строки 557–560

```
558 Инициализирует — : value_(WellDefinedConversionOrNaN( value, is_valid && IsValueInRangeForNumericType<T>(value)))
560 Пустое тело функции.
```

<a id="sym-1986675"></a>

## partition_alloc::internal::base::internal::CheckedNumericState::CheckedNumericState

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 563 · function

```
partition_alloc::internal::base::internal::CheckedNumericState::CheckedNumericState(const CheckedNumericState<Src> & rhs)
```

AST · строки 563–564

```
564 Инициализирует — : CheckedNumericState(rhs.value(), rhs.is_valid())
564 Пустое тело функции.
```

<a id="sym-1986676"></a>

## partition_alloc::internal::base::internal::CheckedNumericState::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 566 · function

```
bool partition_alloc::internal::base::internal::CheckedNumericState::is_valid() const
```

AST · строки 566–572

```
568 Возвращает PA_IsConstantEvaluated() ? value_ <= std::numeric_limits<T>::max() && value_ >= std::numeric_limits<T>::lowest() : std::isfinite(value_)
```

<a id="sym-1986677"></a>

## partition_alloc::internal::base::internal::CheckedNumericState::value

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 574 · function

```
T partition_alloc::internal::base::internal::CheckedNumericState::value() const
```

AST · строки 574–574

```
574 Возвращает value_
```

<a id="sym-1986678"></a>

## partition_alloc::internal::base::internal::CheckedNumericState::WellDefinedConversionOrNaN

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/checked_math_impl.h, строка 579 · function

```
T partition_alloc::internal::base::internal::CheckedNumericState::WellDefinedConversionOrNaN(Src value,bool is_valid)
```

AST · строки 579–586

```
580 Операция — using SrcType = typename internal::UnderlyingType<Src>::type;
581 Возвращает (StaticDstRangeRelationToSrcRange<T, SrcType>::value == NUMERIC_RANGE_CONTAINED || is_valid) ? static_cast<T>(value) : std::numeric_limits<T>::quiet_NaN()
```

<a id="sym-1986679"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::ClampedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 26 · function

```
partition_alloc::internal::base::internal::ClampedNumeric::ClampedNumeric()
```

AST · строки 26–26

```
26 Инициализирует — : value_(0)
26 Пустое тело функции.
```

<a id="sym-1986680"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::ClampedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 30 · function

```
partition_alloc::internal::base::internal::ClampedNumeric::ClampedNumeric(const ClampedNumeric<Src> & rhs)
```

AST · строки 30–31

```
31 Инициализирует — : value_(saturated_cast<T>(rhs.value_))
31 Пустое тело функции.
```

<a id="sym-1986681"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::ClampedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 39 · function

```
partition_alloc::internal::base::internal::ClampedNumeric::ClampedNumeric(Src value)
```

AST · строки 39–42

```
40 Инициализирует — : value_(saturated_cast<T>(value))
41 Операция — static_assert(UnderlyingType<Src>::is_numeric, "Argument must be numeric.");
```

<a id="sym-1986682"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::ClampedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 47 · function

```
partition_alloc::internal::base::internal::ClampedNumeric::ClampedNumeric(StrictNumeric<Src> value)
```

AST · строки 47–49

```
49 Инициализирует — : value_(saturated_cast<T>(static_cast<Src>(value)))
49 Пустое тело функции.
```

<a id="sym-1986683"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::Cast

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 54 · function

```
ClampedNumeric<typename UnderlyingType<Dst>::type> partition_alloc::internal::base::internal::ClampedNumeric::Cast() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 54–56

```
55 Возвращает *this
```

<a id="sym-1986684"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator +=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 60 · prototype

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator +=(const Src rhs)
```

Комментарий исходника

```
Prototypes for the supported arithmetic operator overloads.
```

<a id="sym-1986685"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator -=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 62 · prototype

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator -=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986686"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator *=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 64 · prototype

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator *=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986687"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator /=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 66 · prototype

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator /=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986688"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator %=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 68 · prototype

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator %=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986689"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator <<=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 70 · prototype

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator <<=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986690"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator >>=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 72 · prototype

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator >>=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986691"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator &=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 74 · prototype

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator &=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986692"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator |=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 76 · prototype

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator |=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986693"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator ^=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 78 · prototype

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator ^=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986694"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator -

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 80 · function

```
ClampedNumeric partition_alloc::internal::base::internal::ClampedNumeric::operator -() const
```

AST · строки 80–84

```
83 Возвращает ClampedNumeric<T>(SaturatedNegWrapper(value_))
```

<a id="sym-1986695"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator ~

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 86 · function

```
ClampedNumeric partition_alloc::internal::base::internal::ClampedNumeric::operator ~() const
```

AST · строки 86–88

```
87 Возвращает ClampedNumeric<decltype(InvertWrapper(T()))>(InvertWrapper(value_))
```

<a id="sym-1986696"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::Abs

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 90 · function

```
ClampedNumeric partition_alloc::internal::base::internal::ClampedNumeric::Abs() const
```

AST · строки 90–94

```
93 Возвращает ClampedNumeric<T>(SaturatedAbsWrapper(value_))
```

<a id="sym-1986697"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::Max

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 97 · function

```
ClampedNumeric<typename MathWrapper<ClampedMaxOp,T,U>::type> partition_alloc::internal::base::internal::ClampedNumeric::Max(const U rhs) const
```

AST · строки 97–102

```
99 Операция — using result_type = typename MathWrapper<ClampedMaxOp, T, U>::type;
100 Возвращает ClampedNumeric<result_type>( ClampedMaxOp<T, U>::Do(value_, Wrapper<U>::value(rhs)))
```

<a id="sym-1986698"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::Min

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 105 · function

```
ClampedNumeric<typename MathWrapper<ClampedMinOp,T,U>::type> partition_alloc::internal::base::internal::ClampedNumeric::Min(const U rhs) const
```

AST · строки 105–110

```
107 Операция — using result_type = typename MathWrapper<ClampedMinOp, T, U>::type;
108 Возвращает ClampedNumeric<result_type>( ClampedMinOp<T, U>::Do(value_, Wrapper<U>::value(rhs)))
```

<a id="sym-1986699"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::UnsignedAbs

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 116 · function

```
ClampedNumeric<typename UnsignedOrFloatForSize<T>::type> partition_alloc::internal::base::internal::ClampedNumeric::UnsignedAbs() const
```

AST · строки 116–119

```
117 Возвращает ClampedNumeric<typename UnsignedOrFloatForSize<T>::type>( SafeUnsignedAbs(value_))
```

<a id="sym-1986700"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 121 · function

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator ++()
```

Границы Ctags · строки 121–124

```
122 Обновляет *this операцией += с 1
123 Возвращает *this
```

<a id="sym-1986701"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 126 · function

```
ClampedNumeric partition_alloc::internal::base::internal::ClampedNumeric::operator ++(int)
```

AST · строки 126–130

```
127 Объявляет — ClampedNumeric value = *this;
128 Обновляет *this операцией += с 1
129 Возвращает value
```

<a id="sym-1986702"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator --

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 132 · function

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::operator --()
```

Границы Ctags · строки 132–135

```
133 Обновляет *this операцией -= с 1
134 Возвращает *this
```

<a id="sym-1986703"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator --

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 137 · function

```
ClampedNumeric partition_alloc::internal::base::internal::ClampedNumeric::operator --(int)
```

AST · строки 137–141

```
138 Объявляет — ClampedNumeric value = *this;
139 Обновляет *this операцией -= с 1
140 Возвращает value
```

<a id="sym-1986704"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::MathOp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 148 · function

```
ClampedNumeric partition_alloc::internal::base::internal::ClampedNumeric::MathOp(const L lhs,const R rhs)
```

AST · строки 148–152

```
149 Операция — using Math = typename MathWrapper<M, L, R>::math;
150 Возвращает ClampedNumeric<T>( Math::template Do<T>(Wrapper<L>::value(lhs), Wrapper<R>::value(rhs)))
```

<a id="sym-1986705"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::MathOp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 156 · function

```
ClampedNumeric & partition_alloc::internal::base::internal::ClampedNumeric::MathOp(const R rhs)
```

Границы Ctags · строки 156–161

```
157 Операция — using Math = typename MathWrapper<M, T, R>::math;
158 Записывает в *this значение ClampedNumeric<T>(Math::template Do<T>(value_, Wrapper<R>::value(rhs)))
160 Возвращает *this
```

<a id="sym-1986706"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::operator Dst

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 164 · function

```
partition_alloc::internal::base::internal::ClampedNumeric::operator Dst() const
```

Границы Ctags · строки 164–167

```
165 Возвращает saturated_cast<typename ArithmeticOrUnderlyingEnum<Dst>::type>( value_)
```

<a id="sym-1986707"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::RawValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 172 · function

```
T partition_alloc::internal::base::internal::ClampedNumeric::RawValue() const
```

AST · строки 172–172

```
172 Возвращает value_
```

<a id="sym-1986708"></a>

## partition_alloc::internal::base::internal::ClampedNumeric::Wrapper::value

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 181 · function

```
UnderlyingType<Src>::type partition_alloc::internal::base::internal::ClampedNumeric::Wrapper::value(Src value)
```

AST · строки 181–183

```
182 Возвращает value
```

<a id="sym-1986709"></a>

## partition_alloc::internal::base::internal::MakeClampedNum

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 190 · function

```
ClampedNumeric<typename UnderlyingType<T>::type> partition_alloc::internal::base::internal::MakeClampedNum(const T value)
```

AST · строки 190–193

```
192 Возвращает value
```

<a id="sym-1986710"></a>

## partition_alloc::internal::base::internal::ClampMathOp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 199 · function

```
ClampedNumeric<typename MathWrapper<M,L,R>::type> partition_alloc::internal::base::internal::ClampMathOp(const L lhs,const R rhs)
```

AST · строки 199–205

```
202 Операция — using Math = typename MathWrapper<M, L, R>::math;
203 Возвращает ClampedNumeric<typename Math::result_type>::template MathOp<M>(lhs, rhs)
```

<a id="sym-1986711"></a>

## partition_alloc::internal::base::internal::ClampMathOp

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math.h, строка 212 · function

```
auto partition_alloc::internal::base::internal::ClampMathOp(const L lhs,const R rhs,const Args...args)
```

AST · строки 212–214

```
213 Возвращает ClampMathOp<M>(ClampMathOp<M>(lhs, rhs), args...)
```

<a id="sym-1986712"></a>

## partition_alloc::internal::base::internal::SaturatedNegWrapper

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 26 · function

```
T partition_alloc::internal::base::internal::SaturatedNegWrapper(T value)
```

AST · строки 26–32

```
27 Возвращает PA_IsConstantEvaluated() || !ClampedNegFastOp<T>::is_supported ? (NegateWrapper(value) != std::numeric_limits<T>::lowest() ? NegateWrapper(value) : std::numeric_limits<T>::max()) : ClampedNegFastOp<T>::Do(value)
```

<a id="sym-1986713"></a>

## partition_alloc::internal::base::internal::SaturatedNegWrapper

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 37 · function

```
T partition_alloc::internal::base::internal::SaturatedNegWrapper(T value)
```

Возвращает результат T с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает T(0)
```

<a id="sym-1986714"></a>

## partition_alloc::internal::base::internal::SaturatedNegWrapper

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 44 · function

```
T partition_alloc::internal::base::internal::SaturatedNegWrapper(T value)
```

AST · строки 44–46

```
45 Возвращает -value
```

<a id="sym-1986715"></a>

## partition_alloc::internal::base::internal::SaturatedAbsWrapper

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 50 · function

```
T partition_alloc::internal::base::internal::SaturatedAbsWrapper(T value)
```

AST · строки 50–62

```
59 Возвращает static_cast<T>( SafeUnsignedAbs(value) - IsValueNegative<T>(static_cast<T>(SafeUnsignedAbs(value))))
```

<a id="sym-1986716"></a>

## partition_alloc::internal::base::internal::SaturatedAbsWrapper

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 67 · function

```
T partition_alloc::internal::base::internal::SaturatedAbsWrapper(T value)
```

AST · строки 67–69

```
68 Возвращает value < 0 ? -value : value
```

<a id="sym-1986717"></a>

## partition_alloc::internal::base::internal::ClampedAddOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 81 · function

```
V partition_alloc::internal::base::internal::ClampedAddOp::Do(T x,U y)
```

AST · строки 81–94

```
82 Если (!PA_IsConstantEvaluated() && ClampedAddFastOp<T, U>::is_supported)
83   Возвращает ClampedAddFastOp<T, U>::template Do<V>(x, y)
85 Операция — static_assert(std::is_same<V, result_type>::value || IsTypeInRangeForNumericType<U, V>::value, "The saturation result cannot be determined from the " "provided types.");
89 Объявляет — const V saturated = CommonMaxOrMin<V>(IsValueNegative(y));
90 Объявляет — V result = {};
91 Возвращает PA_BASE_NUMERICS_LIKELY((CheckedAddOp<T, U>::Do(x, y, &result))) ? result : saturated
```

<a id="sym-1986718"></a>

## partition_alloc::internal::base::internal::ClampedSubOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 107 · function

```
V partition_alloc::internal::base::internal::ClampedSubOp::Do(T x,U y)
```

AST · строки 107–120

```
108 Если (!PA_IsConstantEvaluated() && ClampedSubFastOp<T, U>::is_supported)
109   Возвращает ClampedSubFastOp<T, U>::template Do<V>(x, y)
111 Операция — static_assert(std::is_same<V, result_type>::value || IsTypeInRangeForNumericType<U, V>::value, "The saturation result cannot be determined from the " "provided types.");
115 Объявляет — const V saturated = CommonMaxOrMin<V>(!IsValueNegative(y));
116 Объявляет — V result = {};
117 Возвращает PA_BASE_NUMERICS_LIKELY((CheckedSubOp<T, U>::Do(x, y, &result))) ? result : saturated
```

<a id="sym-1986719"></a>

## partition_alloc::internal::base::internal::ClampedMulOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 133 · function

```
V partition_alloc::internal::base::internal::ClampedMulOp::Do(T x,U y)
```

AST · строки 133–143

```
134 Если (!PA_IsConstantEvaluated() && ClampedMulFastOp<T, U>::is_supported)
135   Возвращает ClampedMulFastOp<T, U>::template Do<V>(x, y)
137 Объявляет — V result = {};
138 Объявляет — const V saturated = CommonMaxOrMin<V>(IsValueNegative(x) ^ IsValueNegative(y));
140 Возвращает PA_BASE_NUMERICS_LIKELY((CheckedMulOp<T, U>::Do(x, y, &result))) ? result : saturated
```

<a id="sym-1986720"></a>

## partition_alloc::internal::base::internal::ClampedDivOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 156 · function

```
V partition_alloc::internal::base::internal::ClampedDivOp::Do(T x,U y)
```

AST · строки 156–163

```
157 Объявляет — V result = {};
158 Если (PA_BASE_NUMERICS_LIKELY((CheckedDivOp<T, U>::Do(x, y, &result))))
159   Возвращает result
161 Возвращает x ? CommonMaxOrMin<V>(IsValueNegative(x) ^ IsValueNegative(y)) : SaturationDefaultLimits<V>::NaN()
```

<a id="sym-1986721"></a>

## partition_alloc::internal::base::internal::ClampedModOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 176 · function

```
V partition_alloc::internal::base::internal::ClampedModOp::Do(T x,U y)
```

AST · строки 176–181

```
177 Объявляет — V result = {};
178 Возвращает PA_BASE_NUMERICS_LIKELY((CheckedModOp<T, U>::Do(x, y, &result))) ? result : x
```

<a id="sym-1986722"></a>

## partition_alloc::internal::base::internal::ClampedLshOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 196 · function

```
V partition_alloc::internal::base::internal::ClampedLshOp::Do(T x,U shift)
```

AST · строки 196–206

```
197 Операция — static_assert(!std::is_signed<U>::value, "Shift value must be unsigned.");
198 Если (PA_BASE_NUMERICS_LIKELY(shift < std::numeric_limits<T>::digits))
200   Объявляет — V result = static_cast<V>(as_unsigned(x) << shift);
202   Если (PA_BASE_NUMERICS_LIKELY(result >> shift == x))
203     Возвращает result
205 Возвращает x ? CommonMaxOrMin<V>(IsValueNegative(x)) : 0
```

<a id="sym-1986723"></a>

## partition_alloc::internal::base::internal::ClampedRshOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 220 · function

```
V partition_alloc::internal::base::internal::ClampedRshOp::Do(T x,U shift)
```

AST · строки 220–227

```
221 Операция — static_assert(!std::is_signed<U>::value, "Shift value must be unsigned.");
223 Объявляет — const V saturated = as_unsigned(V(0)) - IsValueNegative(x);
224 Возвращает PA_BASE_NUMERICS_LIKELY(shift < IntegerBitsPlusSign<T>::value) ? saturated_cast<V>(x >> shift) : saturated
```

<a id="sym-1986724"></a>

## partition_alloc::internal::base::internal::ClampedAndOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 241 · function

```
V partition_alloc::internal::base::internal::ClampedAndOp::Do(T x,U y)
```

AST · строки 241–243

```
242 Возвращает static_cast<result_type>(x) & static_cast<result_type>(y)
```

<a id="sym-1986725"></a>

## partition_alloc::internal::base::internal::ClampedOrOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 258 · function

```
V partition_alloc::internal::base::internal::ClampedOrOp::Do(T x,U y)
```

AST · строки 258–260

```
259 Возвращает static_cast<result_type>(x) | static_cast<result_type>(y)
```

<a id="sym-1986726"></a>

## partition_alloc::internal::base::internal::ClampedXorOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 275 · function

```
V partition_alloc::internal::base::internal::ClampedXorOp::Do(T x,U y)
```

AST · строки 275–277

```
276 Возвращает static_cast<result_type>(x) ^ static_cast<result_type>(y)
```

<a id="sym-1986727"></a>

## partition_alloc::internal::base::internal::ClampedMaxOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 291 · function

```
V partition_alloc::internal::base::internal::ClampedMaxOp::Do(T x,U y)
```

AST · строки 291–294

```
292 Возвращает IsGreater<T, U>::Test(x, y) ? saturated_cast<V>(x) : saturated_cast<V>(y)
```

<a id="sym-1986728"></a>

## partition_alloc::internal::base::internal::ClampedMinOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/clamped_math_impl.h, строка 308 · function

```
V partition_alloc::internal::base::internal::ClampedMinOp::Do(T x,U y)
```

AST · строки 308–311

```
309 Возвращает IsLess<T, U>::Test(x, y) ? saturated_cast<V>(x) : saturated_cast<V>(y)
```

<a id="sym-1986729"></a>

## partition_alloc::internal::base::internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/ostream_operators.h, строка 19 · function

```
std::ostream & partition_alloc::internal::base::internal::operator <<(std::ostream & os,const StrictNumeric<T> & value)
```

Границы Ctags · строки 19–22

```
20 Операция — os << static_cast<T>(value)
21 Возвращает os
```

<a id="sym-1986730"></a>

## partition_alloc::internal::base::internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/ostream_operators.h, строка 26 · function

```
std::ostream & partition_alloc::internal::base::internal::operator <<(std::ostream & os,const ClampedNumeric<T> & value)
```

Границы Ctags · строки 26–29

```
27 Операция — os << static_cast<T>(value)
28 Возвращает os
```

<a id="sym-1986731"></a>

## partition_alloc::internal::base::IsApproximatelyEqual

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/ranges.h, строка 14 · function

```
bool partition_alloc::internal::base::IsApproximatelyEqual(T lhs,T rhs,T tolerance)
```

AST · строки 14–17

```
15 Операция — static_assert(std::is_arithmetic<T>::value, "Argument must be arithmetic");
16 Возвращает std::abs(rhs - lhs) <= tolerance
```

<a id="sym-1986732"></a>

## partition_alloc::internal::base::internal::SaturateFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 34 · function

```
Dst partition_alloc::internal::base::internal::SaturateFastAsmOp::Do(Src)
```

AST · строки 34–37

```
36 Возвращает CheckOnFailure::template HandleFailure<Dst>()
```

<a id="sym-1986733"></a>

## partition_alloc::internal::base::internal::IsValueInRangeFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 47 · function

```
bool partition_alloc::internal::base::internal::IsValueInRangeFastOp::Do(Src value)
```

AST · строки 47–50

```
49 Возвращает CheckOnFailure::template HandleFailure<bool>()
```

<a id="sym-1986734"></a>

## partition_alloc::internal::base::internal::IsValueInRangeFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 64 · function

```
bool partition_alloc::internal::base::internal::IsValueInRangeFastOp::Do(Src value)
```

AST · строки 64–68

```
67 Возвращает value == static_cast<Dst>(value)
```

<a id="sym-1986735"></a>

## partition_alloc::internal::base::internal::IsValueInRangeFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 82 · function

```
bool partition_alloc::internal::base::internal::IsValueInRangeFastOp::Do(Src value)
```

AST · строки 82–86

```
85 Возвращает as_unsigned(value) <= as_unsigned(CommonMax<Src, Dst>())
```

<a id="sym-1986736"></a>

## partition_alloc::internal::base::internal::IsValueInRangeForNumericType

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 92 · function

```
bool partition_alloc::internal::base::internal::IsValueInRangeForNumericType(Src value)
```

AST · строки 92–100

```
93 Операция — using SrcType = typename internal::UnderlyingType<Src>::type;
94 Возвращает internal::IsValueInRangeFastOp<Dst, SrcType>::is_supported ? internal::IsValueInRangeFastOp<Dst, SrcType>::Do( static_cast<SrcType>(value)) : internal::DstRangeRelationToSrcRange<Dst>( static_cast<SrcType>(value)) .IsValid()
```

<a id="sym-1986737"></a>

## partition_alloc::internal::base::internal::checked_cast

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 108 · function

```
Dst partition_alloc::internal::base::internal::checked_cast(Src value)
```

AST · строки 108–115

```
111 Операция — using SrcType = typename internal::UnderlyingType<Src>::type;
112 Возвращает PA_BASE_NUMERICS_LIKELY((IsValueInRangeForNumericType<Dst>(value))) ? static_cast<Dst>(static_cast<SrcType>(value)) : CheckHandler::template HandleFailure<Dst>()
```

<a id="sym-1986738"></a>

## partition_alloc::internal::base::internal::SaturationDefaultLimits::NaN

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 122 · function

```
T partition_alloc::internal::base::internal::SaturationDefaultLimits::NaN()
```

AST · строки 122–126

```
123 Возвращает std::numeric_limits<T>::has_quiet_NaN ? std::numeric_limits<T>::quiet_NaN() : T()
```

<a id="sym-1986739"></a>

## partition_alloc::internal::base::internal::SaturationDefaultLimits::Overflow

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 128 · function

```
T partition_alloc::internal::base::internal::SaturationDefaultLimits::Overflow()
```

AST · строки 128–132

```
129 Возвращает std::numeric_limits<T>::has_infinity ? std::numeric_limits<T>::infinity() : std::numeric_limits<T>::max()
```

<a id="sym-1986740"></a>

## partition_alloc::internal::base::internal::SaturationDefaultLimits::Underflow

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 134 · function

```
T partition_alloc::internal::base::internal::SaturationDefaultLimits::Underflow()
```

AST · строки 134–138

```
135 Возвращает std::numeric_limits<T>::has_infinity ? std::numeric_limits<T>::infinity() * -1 : std::numeric_limits<T>::lowest()
```

<a id="sym-1986741"></a>

## partition_alloc::internal::base::internal::saturated_cast_impl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 142 · function

```
Dst partition_alloc::internal::base::internal::saturated_cast_impl(Src value,RangeCheck constraint)
```

AST · строки 142–152

```
145 Возвращает !constraint.IsOverflowFlagSet() ? (!constraint.IsUnderflowFlagSet() ? static_cast<Dst>(value) : S<Dst>::Underflow()) // Skip this check for integral Src, which cannot be NaN. : (std::is_integral<Src>::value || !constraint.IsUnderflowFlagSet() ? S<Dst>::Overflow() : S<Dst>::NaN())
```

<a id="sym-1986742"></a>

## partition_alloc::internal::base::internal::SaturateFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 160 · function

```
Dst partition_alloc::internal::base::internal::SaturateFastOp::Do(Src value)
```

AST · строки 160–163

```
162 Возвращает CheckOnFailure::template HandleFailure<Dst>()
```

<a id="sym-1986743"></a>

## partition_alloc::internal::base::internal::SaturateFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 174 · function

```
Dst partition_alloc::internal::base::internal::SaturateFastOp::Do(Src value)
```

AST · строки 174–176

```
175 Возвращает SaturateFastAsmOp<Dst, Src>::Do(value)
```

<a id="sym-1986744"></a>

## partition_alloc::internal::base::internal::SaturateFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 187 · function

```
Dst partition_alloc::internal::base::internal::SaturateFastOp::Do(Src value)
```

AST · строки 187–197

```
191 Объявляет — const Dst saturated = CommonMaxOrMin<Dst, Src>( IsMaxInRangeForNumericType<Dst, Src>() || (!IsMinInRangeForNumericType<Dst, Src>() && IsValueNegative(value)));
194 Возвращает PA_BASE_NUMERICS_LIKELY(IsValueInRangeForNumericType<Dst>(value)) ? static_cast<Dst>(value) : saturated
```

<a id="sym-1986745"></a>

## partition_alloc::internal::base::internal::saturated_cast

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 207 · function

```
Dst partition_alloc::internal::base::internal::saturated_cast(Src value)
```

AST · строки 207–218

```
208 Операция — using SrcType = typename UnderlyingType<Src>::type;
209 Возвращает !PA_IsConstantEvaluated() && SaturateFastOp<Dst, SrcType>::is_supported && std::is_same<SaturationHandler<Dst>, SaturationDefaultLimits<Dst>>::value ? SaturateFastOp<Dst, SrcType>::Do(static_cast<SrcType>(value)) : saturated_cast_impl<Dst, SaturationHandler, SrcType>( static_cast<SrcType>(value), DstRangeRelationToSrcRange<Dst, SaturationHandler, SrcType>( static_cast<SrcType>(value)))
```

<a id="sym-1986746"></a>

## partition_alloc::internal::base::internal::strict_cast

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 224 · function

```
Dst partition_alloc::internal::base::internal::strict_cast(Src value)
```

AST · строки 224–241

```
225 Операция — using SrcType = typename UnderlyingType<Src>::type;
226 Операция — static_assert(UnderlyingType<Src>::is_numeric, "Argument must be numeric.");
227 Операция — static_assert(std::is_arithmetic<Dst>::value, "Result must be numeric.");
235 Операция — static_assert(StaticDstRangeRelationToSrcRange<Dst, SrcType>::value == NUMERIC_RANGE_CONTAINED, "The source type is out of range for the destination type. " "Please see strict_cast<> comments for more information.");
240 Возвращает static_cast<Dst>(static_cast<SrcType>(value))
```

<a id="sym-1986747"></a>

## partition_alloc::internal::base::internal::StrictNumeric::StrictNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 275 · function

```
partition_alloc::internal::base::internal::StrictNumeric::StrictNumeric()
```

AST · строки 275–275

```
275 Инициализирует — : value_(0)
275 Пустое тело функции.
```

<a id="sym-1986748"></a>

## partition_alloc::internal::base::internal::StrictNumeric::StrictNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 279 · function

```
partition_alloc::internal::base::internal::StrictNumeric::StrictNumeric(const StrictNumeric<Src> & rhs)
```

AST · строки 279–280

```
280 Инициализирует — : value_(strict_cast<T>(rhs.value_))
280 Пустое тело функции.
```

<a id="sym-1986749"></a>

## partition_alloc::internal::base::internal::StrictNumeric::StrictNumeric

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 285 · function

```
partition_alloc::internal::base::internal::StrictNumeric::StrictNumeric(Src value)
```

AST · строки 285–286

```
286 Инициализирует — : value_(strict_cast<T>(value))
286 Пустое тело функции.
```

<a id="sym-1986750"></a>

## partition_alloc::internal::base::internal::StrictNumeric::operator Dst

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 303 · function

```
partition_alloc::internal::base::internal::StrictNumeric::operator Dst() const
```

Границы Ctags · строки 303–305

```
304 Возвращает static_cast<typename ArithmeticOrUnderlyingEnum<Dst>::type>(value_)
```

<a id="sym-1986751"></a>

## partition_alloc::internal::base::internal::MakeStrictNum

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions.h, строка 314 · function

```
StrictNumeric<typename UnderlyingType<T>::type> partition_alloc::internal::base::internal::MakeStrictNum(const T value)
```

AST · строки 314–317

```
316 Возвращает value
```

<a id="sym-1986752"></a>

## partition_alloc::internal::base::internal::SaturateFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_arm_impl.h, строка 26 · function

```
Dst partition_alloc::internal::base::internal::SaturateFastAsmOp::Do(Src value)
```

AST · строки 26–44

```
27 Объявляет — int32_t src = value;
28 Объявляет — typename std::conditional<std::is_signed<Dst>::value, int32_t, uint32_t>::type result;
30 Если (std::is_signed<Dst>::value)
31   Операция — asm("ssat %[dst], %[shift], %[src]" : [dst] "=r"(result) : [src] "r"(src), [shift] "n"(IntegerBitsPlusSign<Dst>::value <= 32 ? IntegerBitsPlusSign<Dst>::value : 32))
36 Иначе
37   Операция — asm("usat %[dst], %[shift], %[src]" : [dst] "=r"(result) : [src] "r"(src), [shift] "n"(IntegerBitsPlusSign<Dst>::value < 32 ? IntegerBitsPlusSign<Dst>::value : 31))
43 Возвращает static_cast<Dst>(result)
```

<a id="sym-1986753"></a>

## partition_alloc::internal::base::internal::IsValueNegative

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 51 · function

```
bool partition_alloc::internal::base::internal::IsValueNegative(T value)
```

AST · строки 51–54

```
52 Операция — static_assert(std::is_arithmetic<T>::value, "Argument must be numeric.");
53 Возвращает value < 0
```

<a id="sym-1986754"></a>

## partition_alloc::internal::base::internal::IsValueNegative

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 58 · function

```
bool partition_alloc::internal::base::internal::IsValueNegative(T)
```

AST · строки 58–61

```
59 Операция — static_assert(std::is_arithmetic<T>::value, "Argument must be numeric.");
60 Возвращает false
```

<a id="sym-1986755"></a>

## partition_alloc::internal::base::internal::ConditionalNegate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 67 · function

```
std::make_signed<T>::type partition_alloc::internal::base::internal::ConditionalNegate(T x,bool is_negative)
```

AST · строки 67–76

```
70 Операция — static_assert(std::is_integral<T>::value, "Type must be integral");
71 Операция — using SignedT = typename std::make_signed<T>::type;
72 Операция — using UnsignedT = typename std::make_unsigned<T>::type;
73 Возвращает static_cast<SignedT>((static_cast<UnsignedT>(x) ^ static_cast<UnsignedT>(-SignedT(is_negative))) + is_negative)
```

<a id="sym-1986756"></a>

## partition_alloc::internal::base::internal::SafeUnsignedAbs

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 80 · function

```
std::make_unsigned<T>::type partition_alloc::internal::base::internal::SafeUnsignedAbs(T value)
```

AST · строки 80–86

```
81 Операция — static_assert(std::is_integral<T>::value, "Type must be integral");
82 Операция — using UnsignedT = typename std::make_unsigned<T>::type;
83 Возвращает IsValueNegative(value) ? static_cast<UnsignedT>(0u - static_cast<UnsignedT>(value)) : static_cast<UnsignedT>(value)
```

<a id="sym-1986757"></a>

## partition_alloc::internal::base::internal::CheckOnFailure::HandleFailure

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 106 · function

```
T partition_alloc::internal::base::internal::CheckOnFailure::HandleFailure()
```

AST · строки 106–115

```
107 Ветка препроцессора — #if defined(_MSC_VER)
108   Вызывает __debugbreak()
109   Ветка препроцессора — #elif defined(__GNUC__) || defined(__clang__)
110     Вызывает __builtin_trap()
111     Ветка препроцессора — #else
112       Операция — ((void)(*(volatile char*)0 = 0))
114 Возвращает T()
```

<a id="sym-1986758"></a>

## partition_alloc::internal::base::internal::RangeCheck::RangeCheck

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 182 · function

```
partition_alloc::internal::base::internal::RangeCheck::RangeCheck(bool is_in_lower_bound,bool is_in_upper_bound)
```

AST · строки 182–183

```
183 Инициализирует — : is_underflow_(!is_in_lower_bound), is_overflow_(!is_in_upper_bound)
183 Пустое тело функции.
```

<a id="sym-1986759"></a>

## partition_alloc::internal::base::internal::RangeCheck::RangeCheck

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 184 · function

```
partition_alloc::internal::base::internal::RangeCheck::RangeCheck()
```

AST · строки 184–184

```
184 Инициализирует — : is_underflow_(false), is_overflow_(false)
184 Пустое тело функции.
```

<a id="sym-1986760"></a>

## partition_alloc::internal::base::internal::RangeCheck::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 185 · function

```
bool partition_alloc::internal::base::internal::RangeCheck::IsValid() const
```

AST · строки 185–185

```
185 Возвращает !is_overflow_ && !is_underflow_
```

<a id="sym-1986761"></a>

## partition_alloc::internal::base::internal::RangeCheck::IsInvalid

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 186 · function

```
bool partition_alloc::internal::base::internal::RangeCheck::IsInvalid() const
```

AST · строки 186–186

```
186 Возвращает is_overflow_ && is_underflow_
```

<a id="sym-1986762"></a>

## partition_alloc::internal::base::internal::RangeCheck::IsOverflow

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 187 · function

```
bool partition_alloc::internal::base::internal::RangeCheck::IsOverflow() const
```

AST · строки 187–187

```
187 Возвращает is_overflow_ && !is_underflow_
```

<a id="sym-1986763"></a>

## partition_alloc::internal::base::internal::RangeCheck::IsUnderflow

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 188 · function

```
bool partition_alloc::internal::base::internal::RangeCheck::IsUnderflow() const
```

AST · строки 188–188

```
188 Возвращает !is_overflow_ && is_underflow_
```

<a id="sym-1986764"></a>

## partition_alloc::internal::base::internal::RangeCheck::IsOverflowFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 189 · function

```
bool partition_alloc::internal::base::internal::RangeCheck::IsOverflowFlagSet() const
```

AST · строки 189–189

```
189 Возвращает is_overflow_
```

<a id="sym-1986765"></a>

## partition_alloc::internal::base::internal::RangeCheck::IsUnderflowFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 190 · function

```
bool partition_alloc::internal::base::internal::RangeCheck::IsUnderflowFlagSet() const
```

AST · строки 190–190

```
190 Возвращает is_underflow_
```

<a id="sym-1986766"></a>

## partition_alloc::internal::base::internal::RangeCheck::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 191 · function

```
bool partition_alloc::internal::base::internal::RangeCheck::operator ==(const RangeCheck rhs) const
```

AST · строки 191–194

```
192 Возвращает is_underflow_ == rhs.is_underflow_ && is_overflow_ == rhs.is_overflow_
```

<a id="sym-1986767"></a>

## partition_alloc::internal::base::internal::RangeCheck::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 195 · function

```
bool partition_alloc::internal::base::internal::RangeCheck::operator !=(const RangeCheck rhs) const
```

AST · строки 195–197

```
196 Возвращает !(*this == rhs)
```

<a id="sym-1986768"></a>

## partition_alloc::internal::base::internal::NarrowingRange::Adjust

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 244 · function

```
T partition_alloc::internal::base::internal::NarrowingRange::Adjust(T value)
```

AST · строки 244–251

```
245 Операция — static_assert(std::is_same<T, Dst>::value, "");
246 Операция — static_assert(kShift < DstLimits::digits, "");
247 Операция — using UnsignedDst = typename std::make_unsigned_t<T>;
248 Возвращает static_cast<T>(ConditionalNegate( SafeUnsignedAbs(value) & ~((UnsignedDst{1} << kShift) - UnsignedDst{1}), IsValueNegative(value)))
```

<a id="sym-1986769"></a>

## partition_alloc::internal::base::internal::NarrowingRange::Adjust

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 256 · function

```
T partition_alloc::internal::base::internal::NarrowingRange::Adjust(T value)
```

AST · строки 256–260

```
257 Операция — static_assert(std::is_same<T, Dst>::value, "");
258 Операция — static_assert(kShift == 0, "");
259 Возвращает value
```

<a id="sym-1986770"></a>

## partition_alloc::internal::base::internal::NarrowingRange::max

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 262 · function

```
Dst partition_alloc::internal::base::internal::NarrowingRange::max()
```

AST · строки 262–262

```
262 Возвращает Adjust(Bounds<Dst>::max())
```

<a id="sym-1986771"></a>

## partition_alloc::internal::base::internal::NarrowingRange::lowest

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 263 · function

```
Dst partition_alloc::internal::base::internal::NarrowingRange::lowest()
```

AST · строки 263–263

```
263 Возвращает Adjust(Bounds<Dst>::lowest())
```

<a id="sym-1986772"></a>

## partition_alloc::internal::base::internal::DstRangeRelationToSrcRangeImpl::Check

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 297 · function

```
RangeCheck partition_alloc::internal::base::internal::DstRangeRelationToSrcRangeImpl::Check(Src value)
```

AST · строки 297–305

```
298 Операция — using SrcLimits = std::numeric_limits<Src>;
299 Операция — using DstLimits = NarrowingRange<Dst, Src, Bounds>;
300 Возвращает RangeCheck( static_cast<Dst>(SrcLimits::lowest()) >= DstLimits::lowest() || static_cast<Dst>(value) >= DstLimits::lowest(), static_cast<Dst>(SrcLimits::max()) <= DstLimits::max() || static_cast<Dst>(value) <= DstLimits::max())
```

<a id="sym-1986773"></a>

## partition_alloc::internal::base::internal::DstRangeRelationToSrcRangeImpl::Check

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 317 · function

```
RangeCheck partition_alloc::internal::base::internal::DstRangeRelationToSrcRangeImpl::Check(Src value)
```

AST · строки 317–320

```
318 Операция — using DstLimits = NarrowingRange<Dst, Src, Bounds>;
319 Возвращает RangeCheck(value >= DstLimits::lowest(), value <= DstLimits::max())
```

<a id="sym-1986774"></a>

## partition_alloc::internal::base::internal::DstRangeRelationToSrcRangeImpl::Check

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 332 · function

```
RangeCheck partition_alloc::internal::base::internal::DstRangeRelationToSrcRangeImpl::Check(Src value)
```

AST · строки 332–337

```
333 Операция — using DstLimits = NarrowingRange<Dst, Src, Bounds>;
334 Возвращает RangeCheck( DstLimits::lowest() == Dst(0) || value >= DstLimits::lowest(), value <= DstLimits::max())
```

<a id="sym-1986775"></a>

## partition_alloc::internal::base::internal::DstRangeRelationToSrcRangeImpl::Check

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 348 · function

```
RangeCheck partition_alloc::internal::base::internal::DstRangeRelationToSrcRangeImpl::Check(Src value)
```

AST · строки 348–356

```
349 Операция — using DstLimits = NarrowingRange<Dst, Src, Bounds>;
350 Операция — using Promotion = decltype(Src() + Dst());
351 Возвращает RangeCheck(DstLimits::lowest() <= Dst(0) || static_cast<Promotion>(value) >= static_cast<Promotion>(DstLimits::lowest()), static_cast<Promotion>(value) <= static_cast<Promotion>(DstLimits::max()))
```

<a id="sym-1986776"></a>

## partition_alloc::internal::base::internal::DstRangeRelationToSrcRangeImpl::Check

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 368 · function

```
RangeCheck partition_alloc::internal::base::internal::DstRangeRelationToSrcRangeImpl::Check(Src value)
```

AST · строки 368–387

```
369 Операция — using SrcLimits = std::numeric_limits<Src>;
370 Операция — using DstLimits = NarrowingRange<Dst, Src, Bounds>;
371 Операция — using Promotion = decltype(Src() + Dst());
372 Объявляет — bool ge_zero = false;
375 Если (std::is_floating_point<Src>::value)
376   Записывает в ge_zero значение value > Src(-1)
377 Иначе
378   Записывает в ge_zero значение value >= Src(0)
380 Возвращает RangeCheck( ge_zero && (DstLimits::lowest() == 0 || static_cast<Dst>(value) >= DstLimits::lowest()), static_cast<Promotion>(SrcLimits::max()) <= static_cast<Promotion>(DstLimits::max()) || static_cast<Promotion>(value) <= static_cast<Promotion>(DstLimits::max()))
```

<a id="sym-1986777"></a>

## partition_alloc::internal::base::internal::DstRangeRelationToSrcRange

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 400 · function

```
RangeCheck partition_alloc::internal::base::internal::DstRangeRelationToSrcRange(Src value)
```

AST · строки 400–405

```
401 Операция — static_assert(std::is_arithmetic<Src>::value, "Argument must be numeric.");
402 Операция — static_assert(std::is_arithmetic<Dst>::value, "Result must be numeric.");
403 Операция — static_assert(Bounds<Dst>::lowest() < Bounds<Dst>::max(), "");
404 Возвращает DstRangeRelationToSrcRangeImpl<Dst, Src, Bounds>::Check(value)
```

<a id="sym-1986778"></a>

## partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 418 · prototype

```
partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN(int8_t)
```

[Одноимённые определения макроса](macros.md#macro-1630)

<a id="sym-1986779"></a>

## partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 419 · prototype

```
partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN(uint8_t)
```

[Одноимённые определения макроса](macros.md#macro-1630)

<a id="sym-1986780"></a>

## partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 420 · prototype

```
partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN(int16_t)
```

[Одноимённые определения макроса](macros.md#macro-1630)

<a id="sym-1986781"></a>

## partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 421 · prototype

```
partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN(uint16_t)
```

[Одноимённые определения макроса](macros.md#macro-1630)

<a id="sym-1986782"></a>

## partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 422 · prototype

```
partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN(int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1630)

<a id="sym-1986783"></a>

## partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 423 · prototype

```
partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN(uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1630)

<a id="sym-1986784"></a>

## partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 424 · prototype

```
partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN(int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1630)

<a id="sym-1986785"></a>

## partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 425 · prototype

```
partition_alloc::internal::base::internal::PA_INTEGER_FOR_DIGITS_AND_SIGN(uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1630)

<a id="sym-1986786"></a>

## partition_alloc::internal::base::internal::as_signed

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 670 · function

```
std::make_signed<typename base::internal::UnderlyingType<Src>::type>::type partition_alloc::internal::base::internal::as_signed(const Src value)
```

AST · строки 670–674

```
671 Операция — static_assert(std::is_integral<decltype(as_signed(value))>::value, "Argument must be a signed or unsigned integer type.");
673 Возвращает static_cast<decltype(as_signed(value))>(value)
```

<a id="sym-1986787"></a>

## partition_alloc::internal::base::internal::as_unsigned

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 682 · function

```
std::make_unsigned<typename base::internal::UnderlyingType<Src>::type>::type partition_alloc::internal::base::internal::as_unsigned(const Src value)
```

AST · строки 682–686

```
683 Операция — static_assert(std::is_integral<decltype(as_unsigned(value))>::value, "Argument must be a signed or unsigned integer type.");
685 Возвращает static_cast<decltype(as_unsigned(value))>(value)
```

<a id="sym-1986788"></a>

## partition_alloc::internal::base::internal::IsLessImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 689 · function

```
bool partition_alloc::internal::base::internal::IsLessImpl(const L lhs,const R rhs,const RangeCheck l_range,const RangeCheck r_range)
```

AST · строки 689–696

```
693 Возвращает l_range.IsUnderflow() || r_range.IsOverflow() || (l_range == r_range && static_cast<decltype(lhs + rhs)>(lhs) < static_cast<decltype(lhs + rhs)>(rhs))
```

<a id="sym-1986789"></a>

## partition_alloc::internal::base::internal::IsLess::Test

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 702 · function

```
bool partition_alloc::internal::base::internal::IsLess::Test(const L lhs,const R rhs)
```

AST · строки 702–705

```
703 Возвращает IsLessImpl(lhs, rhs, DstRangeRelationToSrcRange<R>(lhs), DstRangeRelationToSrcRange<L>(rhs))
```

<a id="sym-1986790"></a>

## partition_alloc::internal::base::internal::IsLessOrEqualImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 709 · function

```
bool partition_alloc::internal::base::internal::IsLessOrEqualImpl(const L lhs,const R rhs,const RangeCheck l_range,const RangeCheck r_range)
```

AST · строки 709–716

```
713 Возвращает l_range.IsUnderflow() || r_range.IsOverflow() || (l_range == r_range && static_cast<decltype(lhs + rhs)>(lhs) <= static_cast<decltype(lhs + rhs)>(rhs))
```

<a id="sym-1986791"></a>

## partition_alloc::internal::base::internal::IsLessOrEqual::Test

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 722 · function

```
bool partition_alloc::internal::base::internal::IsLessOrEqual::Test(const L lhs,const R rhs)
```

AST · строки 722–725

```
723 Возвращает IsLessOrEqualImpl(lhs, rhs, DstRangeRelationToSrcRange<R>(lhs), DstRangeRelationToSrcRange<L>(rhs))
```

<a id="sym-1986792"></a>

## partition_alloc::internal::base::internal::IsGreaterImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 729 · function

```
bool partition_alloc::internal::base::internal::IsGreaterImpl(const L lhs,const R rhs,const RangeCheck l_range,const RangeCheck r_range)
```

AST · строки 729–736

```
733 Возвращает l_range.IsOverflow() || r_range.IsUnderflow() || (l_range == r_range && static_cast<decltype(lhs + rhs)>(lhs) > static_cast<decltype(lhs + rhs)>(rhs))
```

<a id="sym-1986793"></a>

## partition_alloc::internal::base::internal::IsGreater::Test

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 742 · function

```
bool partition_alloc::internal::base::internal::IsGreater::Test(const L lhs,const R rhs)
```

AST · строки 742–745

```
743 Возвращает IsGreaterImpl(lhs, rhs, DstRangeRelationToSrcRange<R>(lhs), DstRangeRelationToSrcRange<L>(rhs))
```

<a id="sym-1986794"></a>

## partition_alloc::internal::base::internal::IsGreaterOrEqualImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 749 · function

```
bool partition_alloc::internal::base::internal::IsGreaterOrEqualImpl(const L lhs,const R rhs,const RangeCheck l_range,const RangeCheck r_range)
```

AST · строки 749–756

```
753 Возвращает l_range.IsOverflow() || r_range.IsUnderflow() || (l_range == r_range && static_cast<decltype(lhs + rhs)>(lhs) >= static_cast<decltype(lhs + rhs)>(rhs))
```

<a id="sym-1986795"></a>

## partition_alloc::internal::base::internal::IsGreaterOrEqual::Test

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 762 · function

```
bool partition_alloc::internal::base::internal::IsGreaterOrEqual::Test(const L lhs,const R rhs)
```

AST · строки 762–765

```
763 Возвращает IsGreaterOrEqualImpl(lhs, rhs, DstRangeRelationToSrcRange<R>(lhs), DstRangeRelationToSrcRange<L>(rhs))
```

<a id="sym-1986796"></a>

## partition_alloc::internal::base::internal::IsEqual::Test

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 772 · function

```
bool partition_alloc::internal::base::internal::IsEqual::Test(const L lhs,const R rhs)
```

AST · строки 772–777

```
773 Возвращает DstRangeRelationToSrcRange<R>(lhs) == DstRangeRelationToSrcRange<L>(rhs) && static_cast<decltype(lhs + rhs)>(lhs) == static_cast<decltype(lhs + rhs)>(rhs)
```

<a id="sym-1986797"></a>

## partition_alloc::internal::base::internal::IsNotEqual::Test

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 784 · function

```
bool partition_alloc::internal::base::internal::IsNotEqual::Test(const L lhs,const R rhs)
```

AST · строки 784–789

```
785 Возвращает DstRangeRelationToSrcRange<R>(lhs) != DstRangeRelationToSrcRange<L>(rhs) || static_cast<decltype(lhs + rhs)>(lhs) != static_cast<decltype(lhs + rhs)>(rhs)
```

<a id="sym-1986798"></a>

## partition_alloc::internal::base::internal::SafeCompare

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 795 · function

```
bool partition_alloc::internal::base::internal::SafeCompare(const L lhs,const R rhs)
```

AST · строки 795–807

```
796 Операция — static_assert(std::is_arithmetic<L>::value && std::is_arithmetic<R>::value, "Types must be numeric.");
798 Операция — using Promotion = BigEnoughPromotion<L, R>;
799 Операция — using BigType = typename Promotion::type;
800 Возвращает Promotion::is_contained // Force to a larger type for speed if both are contained. ? C<BigType, BigType>::Test( static_cast<BigType>(static_cast<L>(lhs)), static_cast<BigType>(static_cast<R>(rhs))) // Let the template functions figure it out for mixed types. : C<L, R>::Test(lhs, rhs)
```

<a id="sym-1986799"></a>

## partition_alloc::internal::base::internal::IsMaxInRangeForNumericType

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 810 · function

```
bool partition_alloc::internal::base::internal::IsMaxInRangeForNumericType()
```

AST · строки 810–813

```
811 Возвращает IsGreaterOrEqual<Dst, Src>::Test(std::numeric_limits<Dst>::max(), std::numeric_limits<Src>::max())
```

<a id="sym-1986800"></a>

## partition_alloc::internal::base::internal::IsMinInRangeForNumericType

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 816 · function

```
bool partition_alloc::internal::base::internal::IsMinInRangeForNumericType()
```

AST · строки 816–819

```
817 Возвращает IsLessOrEqual<Dst, Src>::Test(std::numeric_limits<Dst>::lowest(), std::numeric_limits<Src>::lowest())
```

<a id="sym-1986801"></a>

## partition_alloc::internal::base::internal::CommonMax

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 822 · function

```
Dst partition_alloc::internal::base::internal::CommonMax()
```

AST · строки 822–826

```
823 Возвращает !IsMaxInRangeForNumericType<Dst, Src>() ? Dst(std::numeric_limits<Dst>::max()) : Dst(std::numeric_limits<Src>::max())
```

<a id="sym-1986802"></a>

## partition_alloc::internal::base::internal::CommonMin

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 829 · function

```
Dst partition_alloc::internal::base::internal::CommonMin()
```

AST · строки 829–833

```
830 Возвращает !IsMinInRangeForNumericType<Dst, Src>() ? Dst(std::numeric_limits<Dst>::lowest()) : Dst(std::numeric_limits<Src>::lowest())
```

<a id="sym-1986803"></a>

## partition_alloc::internal::base::internal::CommonMaxOrMin

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_conversions_impl.h, строка 839 · function

```
Dst partition_alloc::internal::base::internal::CommonMaxOrMin(bool is_min)
```

AST · строки 839–841

```
840 Возвращает is_min ? CommonMin<Dst, Src>() : CommonMax<Dst, Src>()
```

<a id="sym-1986804"></a>

## partition_alloc::internal::base::internal::CheckedMulFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_arm_impl.h, строка 33 · function

```
bool partition_alloc::internal::base::internal::CheckedMulFastAsmOp::Do(T x,U y,V * result)
```

AST · строки 33–42

```
34 Операция — using Promotion = typename FastIntegerArithmeticPromotion<T, U>::type;
35 Объявляет — Promotion presult;
37 Записывает в presult значение static_cast<Promotion>(x) * static_cast<Promotion>(y)
38 Если (!IsValueInRangeForNumericType<V>(presult))
39   Возвращает false
40 Записывает в *result значение static_cast<V>(presult)
41 Возвращает true
```

<a id="sym-1986805"></a>

## partition_alloc::internal::base::internal::ClampedAddFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_arm_impl.h, строка 54 · function

```
V partition_alloc::internal::base::internal::ClampedAddFastAsmOp::Do(T x,U y)
```

AST · строки 54–68

```
57 Если (IsIntegerArithmeticSafe<int, T, U>::value)
58   Возвращает saturated_cast<V>(x + y)
60 Объявляет — int32_t result;
61 Объявляет — int32_t x_i32 = checked_cast<int32_t>(x);
62 Объявляет — int32_t y_i32 = checked_cast<int32_t>(y);
64 Операция — asm("qadd %[result], %[first], %[second]" : [result] "=r"(result) : [first] "r"(x_i32), [second] "r"(y_i32))
67 Возвращает saturated_cast<V>(result)
```

<a id="sym-1986806"></a>

## partition_alloc::internal::base::internal::ClampedSubFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_arm_impl.h, строка 80 · function

```
V partition_alloc::internal::base::internal::ClampedSubFastAsmOp::Do(T x,U y)
```

AST · строки 80–94

```
83 Если (IsIntegerArithmeticSafe<int, T, U>::value)
84   Возвращает saturated_cast<V>(x - y)
86 Объявляет — int32_t result;
87 Объявляет — int32_t x_i32 = checked_cast<int32_t>(x);
88 Объявляет — int32_t y_i32 = checked_cast<int32_t>(y);
90 Операция — asm("qsub %[result], %[first], %[second]" : [result] "=r"(result) : [first] "r"(x_i32), [second] "r"(y_i32))
93 Возвращает saturated_cast<V>(result)
```

<a id="sym-1986807"></a>

## partition_alloc::internal::base::internal::ClampedMulFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_arm_impl.h, строка 103 · function

```
V partition_alloc::internal::base::internal::ClampedMulFastAsmOp::Do(T x,U y)
```

AST · строки 103–118

```
106 Если (!IsIntegerArithmeticSafe<int32_t, T, U>::value && !IsIntegerArithmeticSafe<uint32_t, T, U>::value)
108   Объявляет — V result;
109   Возвращает CheckedMulFastAsmOp<T, U>::Do(x, y, &result) ? result : CommonMaxOrMin<V>(IsValueNegative(x) ^ IsValueNegative(y))
114 Вызывает assert((FastIntegerArithmeticPromotion<T, U>::is_contained))
115 Операция — using Promotion = typename FastIntegerArithmeticPromotion<T, U>::type;
116 Возвращает saturated_cast<V>(static_cast<Promotion>(x) * static_cast<Promotion>(y))
```

<a id="sym-1986808"></a>

## partition_alloc::internal::base::internal::CheckedMulFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 30 · function

```
bool partition_alloc::internal::base::internal::CheckedMulFastAsmOp::Do(T,U,V *)
```

AST · строки 30–33

```
32 Возвращает CheckOnFailure::template HandleFailure<bool>()
```

<a id="sym-1986809"></a>

## partition_alloc::internal::base::internal::ClampedAddFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 40 · function

```
V partition_alloc::internal::base::internal::ClampedAddFastAsmOp::Do(T,U)
```

AST · строки 40–43

```
42 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1986810"></a>

## partition_alloc::internal::base::internal::ClampedSubFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 50 · function

```
V partition_alloc::internal::base::internal::ClampedSubFastAsmOp::Do(T,U)
```

AST · строки 50–53

```
52 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1986811"></a>

## partition_alloc::internal::base::internal::ClampedMulFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 60 · function

```
V partition_alloc::internal::base::internal::ClampedMulFastAsmOp::Do(T,U)
```

AST · строки 60–63

```
62 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1986812"></a>

## partition_alloc::internal::base::internal::CheckedAddFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 72 · function

```
bool partition_alloc::internal::base::internal::CheckedAddFastOp::Do(T x,U y,V * result)
```

AST · строки 72–74

```
73 Возвращает !__builtin_add_overflow(x, y, result)
```

<a id="sym-1986813"></a>

## partition_alloc::internal::base::internal::CheckedSubFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 81 · function

```
bool partition_alloc::internal::base::internal::CheckedSubFastOp::Do(T x,U y,V * result)
```

AST · строки 81–83

```
82 Возвращает !__builtin_sub_overflow(x, y, result)
```

<a id="sym-1986814"></a>

## partition_alloc::internal::base::internal::CheckedMulFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 102 · function

```
bool partition_alloc::internal::base::internal::CheckedMulFastOp::Do(T x,U y,V * result)
```

AST · строки 102–106

```
103 Возвращает CheckedMulFastAsmOp<T, U>::is_supported ? CheckedMulFastAsmOp<T, U>::Do(x, y, result) : !__builtin_mul_overflow(x, y, result)
```

<a id="sym-1986815"></a>

## partition_alloc::internal::base::internal::ClampedAddFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 113 · function

```
V partition_alloc::internal::base::internal::ClampedAddFastOp::Do(T x,U y)
```

AST · строки 113–115

```
114 Возвращает ClampedAddFastAsmOp<T, U>::template Do<V>(x, y)
```

<a id="sym-1986816"></a>

## partition_alloc::internal::base::internal::ClampedSubFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 122 · function

```
V partition_alloc::internal::base::internal::ClampedSubFastOp::Do(T x,U y)
```

AST · строки 122–124

```
123 Возвращает ClampedSubFastAsmOp<T, U>::template Do<V>(x, y)
```

<a id="sym-1986817"></a>

## partition_alloc::internal::base::internal::ClampedMulFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 131 · function

```
V partition_alloc::internal::base::internal::ClampedMulFastOp::Do(T x,U y)
```

AST · строки 131–133

```
132 Возвращает ClampedMulFastAsmOp<T, U>::template Do<V>(x, y)
```

<a id="sym-1986818"></a>

## partition_alloc::internal::base::internal::ClampedNegFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_clang_gcc_impl.h, строка 139 · function

```
T partition_alloc::internal::base::internal::ClampedNegFastOp::Do(T value)
```

AST · строки 139–150

```
141 Если (!ClampedSubFastAsmOp<T, T>::is_supported)
142   Объявляет — T result;
143   Возвращает !__builtin_sub_overflow(T(0), value, &result) ? result : std::numeric_limits<T>::max()
149 Возвращает ClampedSubFastOp<T, T>::template Do<T>(T(0), value)
```

<a id="sym-1986819"></a>

## partition_alloc::internal::base::internal::CheckedAddFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 45 · function

```
bool partition_alloc::internal::base::internal::CheckedAddFastOp::Do(T,U,V *)
```

AST · строки 45–48

```
47 Возвращает CheckOnFailure::template HandleFailure<bool>()
```

<a id="sym-1986820"></a>

## partition_alloc::internal::base::internal::CheckedSubFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 55 · function

```
bool partition_alloc::internal::base::internal::CheckedSubFastOp::Do(T,U,V *)
```

AST · строки 55–58

```
57 Возвращает CheckOnFailure::template HandleFailure<bool>()
```

<a id="sym-1986821"></a>

## partition_alloc::internal::base::internal::CheckedMulFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 65 · function

```
bool partition_alloc::internal::base::internal::CheckedMulFastOp::Do(T,U,V *)
```

AST · строки 65–68

```
67 Возвращает CheckOnFailure::template HandleFailure<bool>()
```

<a id="sym-1986822"></a>

## partition_alloc::internal::base::internal::ClampedAddFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 75 · function

```
V partition_alloc::internal::base::internal::ClampedAddFastOp::Do(T,U)
```

AST · строки 75–78

```
77 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1986823"></a>

## partition_alloc::internal::base::internal::ClampedSubFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 85 · function

```
V partition_alloc::internal::base::internal::ClampedSubFastOp::Do(T,U)
```

AST · строки 85–88

```
87 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1986824"></a>

## partition_alloc::internal::base::internal::ClampedMulFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 95 · function

```
V partition_alloc::internal::base::internal::ClampedMulFastOp::Do(T,U)
```

AST · строки 95–98

```
97 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1986825"></a>

## partition_alloc::internal::base::internal::ClampedNegFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 104 · function

```
T partition_alloc::internal::base::internal::ClampedNegFastOp::Do(T)
```

AST · строки 104–107

```
106 Возвращает CheckOnFailure::template HandleFailure<T>()
```

<a id="sym-1986826"></a>

## partition_alloc::internal::base::internal::NegateWrapper

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 138 · function

```
T partition_alloc::internal::base::internal::NegateWrapper(T value)
```

AST · строки 138–142

```
139 Операция — using UnsignedT = typename std::make_unsigned<T>::type;
141 Возвращает static_cast<T>(UnsignedT(0) - static_cast<UnsignedT>(value))
```

<a id="sym-1986827"></a>

## partition_alloc::internal::base::internal::NegateWrapper

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 147 · function

```
T partition_alloc::internal::base::internal::NegateWrapper(T value)
```

AST · строки 147–149

```
148 Возвращает -value
```

<a id="sym-1986828"></a>

## partition_alloc::internal::base::internal::InvertWrapper

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 153 · function

```
std::make_unsigned<T>::type partition_alloc::internal::base::internal::InvertWrapper(T value)
```

AST · строки 153–155

```
154 Возвращает ~value
```

<a id="sym-1986829"></a>

## partition_alloc::internal::base::internal::AbsWrapper

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 159 · function

```
T partition_alloc::internal::base::internal::AbsWrapper(T value)
```

AST · строки 159–161

```
160 Возвращает static_cast<T>(SafeUnsignedAbs(value))
```

<a id="sym-1986830"></a>

## partition_alloc::internal::base::internal::AbsWrapper

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/numerics/safe_math_shared_impl.h, строка 166 · function

```
T partition_alloc::internal::base::internal::AbsWrapper(T value)
```

AST · строки 166–168

```
167 Возвращает value < 0 ? -value : value
```

<a id="sym-1986831"></a>

## partition_alloc::internal::base::CPUHasPkeySupport

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/pkey.h, строка 20 · prototype

```
bool partition_alloc::internal::base::CPUHasPkeySupport()
```

Комментарий исходника

```
Check if the CPU supports pkeys.
```

<a id="sym-1986832"></a>

## partition_alloc::internal::base::PkeyMprotect

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/pkey.h, строка 24 · prototype

```
int partition_alloc::internal::base::PkeyMprotect(void * addr,size_t len,int prot,int pkey)
```

Комментарий исходника

```
A wrapper around pkey_mprotect that falls back to regular mprotect if the
CPU/kernel doesn't support it (and pkey is 0).
```

<a id="sym-1986833"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/posix/safe_strerror.h, строка 33 · prototype

```
partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Thread-safe strerror function with dependable semantics that never fails.
It will write the string form of error "err" to buffer buf of length len.
If there is an error calling the OS's strerror_r() function then a message to
that effect will be printed into buf, truncating if necessary. The final
result is always null-terminated. The value of errno is never changed.

Use this instead of strerror_r().
```

<a id="sym-1986834"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/posix/safe_strerror.h, строка 42 · prototype

```
partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Calls safe_strerror_r with a buffer of suitable size and returns the result
in a C++ string.

Use this instead of strerror(). Note though that safe_strerror_r will be
more robust in the case of heap corruption errors, since it doesn't need to
allocate a string.
```

<a id="sym-1986835"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/rand_util.h, строка 23 · prototype

```
partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Returns a random number in range [0, UINT64_MAX]. Thread-safe.
```

<a id="sym-1986836"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/rand_util.h, строка 26 · prototype

```
partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Returns a random number in range [0, range).  Thread-safe.
```

<a id="sym-1986837"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/rand_util.h, строка 33 · prototype

```
partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Fills |output_length| bytes of |output| with random data. Thread-safe.

Although implementations are required to use a cryptographically secure
random number source, code outside of base/ that relies on this should use
crypto::RandBytes instead to ensure the requirement is easily discoverable.
```

<a id="sym-1986838"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/rand_util.h, строка 62 · function

```
meta:class partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Fast, insecure pseudo-random number generator.

WARNING: This is not the generator you are looking for. This has significant
caveats:
- It is non-cryptographic, so easy to miuse
- It is neither fork() nor clone()-safe.
- Synchronization is up to the client.

Always prefer base::Rand*() above, unless you have a use case where its
overhead is too high, or system calls are disallowed.

Performance: As of 2021, rough overhead on Linux on a desktop machine of
base::RandUint64() is ~800ns per call (it performs a system call). On Windows
it is lower. On the same machine, this generator's cost is ~2ns per call,
regardless of platform.

This is different from |Rand*()| above as it is guaranteed to never make a
system call to generate a new number, except to seed it.  This should *never*
be used for cryptographic applications, and is not thread-safe.

It is seeded using base::RandUint64() in the constructor, meaning that it
doesn't need to be seeded. It can be re-seeded though, with
ReseedForTesting(). Its period is long enough that it should not need to be
re-seeded during use.

Uses the XorShift128+ generator under the hood.
```

<a id="sym-1986839"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/scoped_clear_last_error.h, строка 23 · function

```
meta:class partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Common implementation of ScopedClearLastError for all platforms. Use
ScopedClearLastError instead.
```

<a id="sym-1986840"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/strings/stringprintf.h, строка 24 · prototype

```
partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Return a C++ string given printf-like input.
```

<a id="sym-1986841"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/system/sys_info.h, строка 14 · function

```
meta:class partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986842"></a>

## partition_alloc::internal::thread_safety_analysis::ts_unchecked_read

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/thread_annotations.h, строка 236 · function

```
const T & partition_alloc::internal::thread_safety_analysis::ts_unchecked_read(const T & v)
```

Границы Ctags · строки 236–238

```
237 Возвращает v
```

<a id="sym-1986843"></a>

## partition_alloc::internal::thread_safety_analysis::ts_unchecked_read

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/thread_annotations.h, строка 241 · function

```
T & partition_alloc::internal::thread_safety_analysis::ts_unchecked_read(T & v)
```

Границы Ctags · строки 241–243

```
242 Возвращает v
```

<a id="sym-1986844"></a>

## partition_alloc::internal::base::PlatformThreadHandle::PlatformThreadHandle

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread.h, строка 55 · function

```
partition_alloc::internal::base::PlatformThreadHandle::PlatformThreadHandle()
```

AST · строки 55–55

```
55 Инициализирует — : handle_(0)
55 Пустое тело функции.
```

<a id="sym-1986845"></a>

## partition_alloc::internal::base::PlatformThreadHandle::PlatformThreadHandle

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread.h, строка 57 · function

```
partition_alloc::internal::base::PlatformThreadHandle::PlatformThreadHandle(Handle handle)
```

AST · строки 57–57

```
57 Инициализирует — : handle_(handle)
57 Пустое тело функции.
```

<a id="sym-1986846"></a>

## partition_alloc::internal::base::PlatformThreadHandle::is_equal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread.h, строка 59 · function

```
bool partition_alloc::internal::base::PlatformThreadHandle::is_equal(const PlatformThreadHandle & other) const
```

Результат определяет оператор == для левого операнда handle_ и правого операнда other.handle_.

AST · строки 59–61

```
60 Возвращает handle_ == other.handle_
```

<a id="sym-1986847"></a>

## partition_alloc::internal::base::PlatformThreadHandle::is_null

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread.h, строка 63 · function

```
bool partition_alloc::internal::base::PlatformThreadHandle::is_null() const
```

Возвращает результат применения оператора ! к handle_.

AST · строки 63–63

```
63 Возвращает !handle_
```

<a id="sym-1986848"></a>

## partition_alloc::internal::base::PlatformThreadHandle::platform_handle

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread.h, строка 65 · function

```
Handle partition_alloc::internal::base::PlatformThreadHandle::platform_handle() const
```

AST · строки 65–65

```
65 Возвращает handle_
```

<a id="sym-1986849"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread.h, строка 76 · function

```
meta:class partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
A namespace for low-level thread functions.
```

<a id="sym-1986850"></a>

## partition_alloc::internal::base::PlatformThreadForTesting::Delegate::ThreadMain

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_for_testing.h, строка 29 · prototype

```
void partition_alloc::internal::base::PlatformThreadForTesting::Delegate::ThreadMain()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986851"></a>

## partition_alloc::internal::base::PlatformThreadForTesting::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_for_testing.h, строка 32 · prototype

```
partition_alloc::internal::base::PlatformThreadForTesting::Delegate::~Delegate()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986852"></a>

## partition_alloc::internal::base::PlatformThreadForTesting::PlatformThreadForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_for_testing.h, строка 35 · prototype

```
partition_alloc::internal::base::PlatformThreadForTesting::PlatformThreadForTesting()
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1986853"></a>

## partition_alloc::internal::base::PlatformThreadForTesting::PlatformThreadForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_for_testing.h, строка 36 · prototype

```
partition_alloc::internal::base::PlatformThreadForTesting::PlatformThreadForTesting(const PlatformThreadForTesting &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1986854"></a>

## partition_alloc::internal::base::PlatformThreadForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_for_testing.h, строка 37 · prototype

```
PlatformThreadForTesting & partition_alloc::internal::base::PlatformThreadForTesting::operator =(const PlatformThreadForTesting &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1986855"></a>

## partition_alloc::internal::base::PlatformThreadForTesting::YieldCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_for_testing.h, строка 46 · prototype

```
void partition_alloc::internal::base::PlatformThreadForTesting::YieldCurrentThread()
```

Комментарий исходника

```
Yield the current thread so another thread can be scheduled.

Note: this is likely not the right call to make in most situations. If this
is part of a spin loop, consider base::Lock, which likely has better tail
latency. Yielding the thread has different effects depending on the
platform, system load, etc., and can result in yielding the CPU for less
than 1us, or many tens of ms.
```

<a id="sym-1986856"></a>

## partition_alloc::internal::base::PlatformThreadForTesting::Create

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_for_testing.h, строка 56 · prototype

```
bool partition_alloc::internal::base::PlatformThreadForTesting::Create(size_t stack_size,Delegate * delegate,PlatformThreadHandle * thread_handle)
```

Комментарий исходника

```
Creates a new thread.  The `stack_size` parameter can be 0 to indicate
that the default stack size should be used.  Upon success,
`*thread_handle` will be assigned a handle to the newly created thread,
and `delegate`'s ThreadMain method will be executed on the newly created
thread.
NOTE: When you are done with the thread handle, you must call Join to
release system resources associated with the thread.  You must ensure that
the Delegate object outlives the thread.
```

<a id="sym-1986857"></a>

## partition_alloc::internal::base::PlatformThreadForTesting::Join

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_for_testing.h, строка 63 · prototype

```
void partition_alloc::internal::base::PlatformThreadForTesting::Join(PlatformThreadHandle thread_handle)
```

Комментарий исходника

```
Joins with a thread created via the Create function.  This function blocks
the caller until the designated thread exits.  This will invalidate
`thread_handle`.
```

<a id="sym-1986858"></a>

## partition_alloc::internal::base::PlatformThreadForTesting::GetDefaultThreadStackSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_for_testing.h, строка 68 · prototype

```
size_t partition_alloc::internal::base::PlatformThreadForTesting::GetDefaultThreadStackSize()
```

Комментарий исходника

```
Returns the default thread stack size set by chrome. If we do not
explicitly set default size then returns 0.
```

<a id="sym-1986859"></a>

## partition_alloc::internal::base::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_internal_posix.h, строка 19 · prototype

```
partition_alloc::internal::base::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Current thread id is cached in thread local storage for performance reasons.
In some rare cases it's important to invalidate that cache explicitly (e.g.
after going through clone() syscall which does not call pthread_atfork()
handlers).
This can only be called when the process is single-threaded.
```

<a id="sym-1986860"></a>

## partition_alloc::internal::base::PlatformThreadRef::PlatformThreadRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_ref.h, строка 43 · prototype

```
partition_alloc::internal::base::PlatformThreadRef::PlatformThreadRef()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986861"></a>

## partition_alloc::internal::base::PlatformThreadRef::PlatformThreadRef

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_ref.h, строка 44 · function

```
partition_alloc::internal::base::PlatformThreadRef::PlatformThreadRef(RefType id)
```

AST · строки 44–44

```
44 Инициализирует — : id_(id)
44 Пустое тело функции.
```

<a id="sym-1986862"></a>

## partition_alloc::internal::base::PlatformThreadRef::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_ref.h, строка 46 · function

```
bool partition_alloc::internal::base::PlatformThreadRef::operator ==(PlatformThreadRef other) const
```

Результат определяет оператор == для левого операнда id_ и правого операнда other.id_.

AST · строки 46–46

```
46 Возвращает id_ == other.id_
```

<a id="sym-1986863"></a>

## partition_alloc::internal::base::PlatformThreadRef::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_ref.h, строка 47 · function

```
bool partition_alloc::internal::base::PlatformThreadRef::operator !=(PlatformThreadRef other) const
```

Результат определяет оператор != для левого операнда id_ и правого операнда other.id_.

AST · строки 47–47

```
47 Возвращает id_ != other.id_
```

<a id="sym-1986864"></a>

## partition_alloc::internal::base::PlatformThreadRef::is_null

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/threading/platform_thread_ref.h, строка 49 · function

```
bool partition_alloc::internal::base::PlatformThreadRef::is_null() const
```

Результат определяет оператор == для левого операнда id_ и правого операнда 0.

AST · строки 49–49

```
49 Возвращает id_ == 0
```

<a id="sym-1986865"></a>

## partition_alloc::internal::base::Microseconds

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/time/time.h, строка 115 · prototype

```
TimeDelta partition_alloc::internal::base::Microseconds(T n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986866"></a>

## partition_alloc::internal::base::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/time/time.h, строка 123 · function

```
meta:class partition_alloc::internal::base::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986867"></a>

## partition_alloc::internal::base::subtle::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/time/time_override.h, строка 34 · function

```
meta:class partition_alloc::internal::base::subtle::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Override the return value of Time::Now and Time::NowFromSystemTime /
TimeTicks::Now / ThreadTicks::Now to emulate time, e.g. for tests or to
modify progression of time. It is recommended that the override be set while
single-threaded and before the first call to Now() to avoid threading issues
and inconsistencies in returned values. Overriding time while other threads
are running is very subtle and should be reserved for developer only use
cases (e.g. virtual time in devtools) where any flakiness caused by a racy
time update isn't surprising. Instantiating a ScopedTimeClockOverrides while
other threads are running might break their expectation that TimeTicks and
ThreadTicks increase monotonically. Nested overrides are not allowed.
```

<a id="sym-1986868"></a>

## partition_alloc::internal::base::StrongAlias::StrongAlias

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 75 · prototype

```
partition_alloc::internal::base::StrongAlias::StrongAlias()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1986869"></a>

## partition_alloc::internal::base::StrongAlias::StrongAlias

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 76 · function

```
partition_alloc::internal::base::StrongAlias::StrongAlias(const UnderlyingType & v)
```

AST · строки 76–76

```
76 Инициализирует — : value_(v)
76 Пустое тело функции.
```

<a id="sym-1986870"></a>

## partition_alloc::internal::base::StrongAlias::StrongAlias

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 77 · function

```
partition_alloc::internal::base::StrongAlias::StrongAlias(UnderlyingType && v)
```

AST · строки 77–78

```
78 Инициализирует — : value_(std::move(v))
78 Пустое тело функции.
```

<a id="sym-1986871"></a>

## partition_alloc::internal::base::StrongAlias::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 80 · function

```
UnderlyingType * partition_alloc::internal::base::StrongAlias::operator ->()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 80–80

```
80 Возвращает &value_
```

<a id="sym-1986872"></a>

## partition_alloc::internal::base::StrongAlias::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 81 · function

```
const UnderlyingType * partition_alloc::internal::base::StrongAlias::operator ->() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 81–81

```
81 Возвращает &value_
```

<a id="sym-1986873"></a>

## partition_alloc::internal::base::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 83 · function

```
UnderlyingType & partition_alloc::internal::base::StrongAlias::operator *()
```

Границы Ctags · строки 83–83

```
83 Возвращает value_
```

<a id="sym-1986874"></a>

## partition_alloc::internal::base::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 84 · function

```
const UnderlyingType & partition_alloc::internal::base::StrongAlias::operator *() const
```

Границы Ctags · строки 84–84

```
84 Возвращает value_
```

<a id="sym-1986875"></a>

## partition_alloc::internal::base::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 85 · function

```
UnderlyingType && partition_alloc::internal::base::StrongAlias::operator *()
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает std::move(value_)
```

<a id="sym-1986876"></a>

## partition_alloc::internal::base::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 86 · function

```
const UnderlyingType && partition_alloc::internal::base::StrongAlias::operator *() const
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–88

```
87 Возвращает std::move(value_)
```

<a id="sym-1986877"></a>

## partition_alloc::internal::base::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 90 · function

```
UnderlyingType & partition_alloc::internal::base::StrongAlias::value()
```

Границы Ctags · строки 90–90

```
90 Возвращает value_
```

<a id="sym-1986878"></a>

## partition_alloc::internal::base::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 91 · function

```
const UnderlyingType & partition_alloc::internal::base::StrongAlias::value() const
```

Границы Ctags · строки 91–91

```
91 Возвращает value_
```

<a id="sym-1986879"></a>

## partition_alloc::internal::base::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 92 · function

```
UnderlyingType && partition_alloc::internal::base::StrongAlias::value()
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–92

```
92 Возвращает std::move(value_)
```

<a id="sym-1986880"></a>

## partition_alloc::internal::base::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 93 · function

```
const UnderlyingType && partition_alloc::internal::base::StrongAlias::value() const
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–93

```
93 Возвращает std::move(value_)
```

<a id="sym-1986881"></a>

## partition_alloc::internal::base::StrongAlias::operator const UnderlyingType&

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 95 · function

```
partition_alloc::internal::base::StrongAlias::operator const UnderlyingType&() const
```

Границы Ctags · строки 95–95

```
95 Возвращает value_
```

<a id="sym-1986882"></a>

## partition_alloc::internal::base::StrongAlias::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 97 · function

```
bool partition_alloc::internal::base::StrongAlias::operator ==(const StrongAlias & other) const
```

Результат определяет оператор == для левого операнда value_ и правого операнда other.value_.

AST · строки 97–99

```
98 Возвращает value_ == other.value_
```

<a id="sym-1986883"></a>

## partition_alloc::internal::base::StrongAlias::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 100 · function

```
bool partition_alloc::internal::base::StrongAlias::operator !=(const StrongAlias & other) const
```

Результат определяет оператор != для левого операнда value_ и правого операнда other.value_.

AST · строки 100–102

```
101 Возвращает value_ != other.value_
```

<a id="sym-1986884"></a>

## partition_alloc::internal::base::StrongAlias::operator <

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 103 · function

```
bool partition_alloc::internal::base::StrongAlias::operator <(const StrongAlias & other) const
```

Результат определяет оператор < для левого операнда value_ и правого операнда other.value_.

AST · строки 103–105

```
104 Возвращает value_ < other.value_
```

<a id="sym-1986885"></a>

## partition_alloc::internal::base::StrongAlias::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 106 · function

```
bool partition_alloc::internal::base::StrongAlias::operator <=(const StrongAlias & other) const
```

Результат определяет оператор <= для левого операнда value_ и правого операнда other.value_.

AST · строки 106–108

```
107 Возвращает value_ <= other.value_
```

<a id="sym-1986886"></a>

## partition_alloc::internal::base::StrongAlias::operator >

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 109 · function

```
bool partition_alloc::internal::base::StrongAlias::operator >(const StrongAlias & other) const
```

Результат определяет оператор > для левого операнда value_ и правого операнда other.value_.

AST · строки 109–111

```
110 Возвращает value_ > other.value_
```

<a id="sym-1986887"></a>

## partition_alloc::internal::base::StrongAlias::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 112 · function

```
bool partition_alloc::internal::base::StrongAlias::operator >=(const StrongAlias & other) const
```

Результат определяет оператор >= для левого операнда value_ и правого операнда other.value_.

AST · строки 112–114

```
113 Возвращает value_ >= other.value_
```

<a id="sym-1986888"></a>

## partition_alloc::internal::base::StrongAlias::Hasher::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/types/strong_alias.h, строка 130 · function

```
result_type partition_alloc::internal::base::StrongAlias::Hasher::operator ()(const argument_type & id) const
```

AST · строки 130–132

```
131 Возвращает std::hash<UnderlyingType>()(id.value())
```

<a id="sym-1986889"></a>

## ReleaseSRWLockExclusive

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/win/windows_types.h, строка 70 · prototype

```
ReleaseSRWLockExclusive(_Inout_ PSRWLOCK SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986890"></a>

## TryAcquireSRWLockExclusive

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/win/windows_types.h, строка 71 · prototype

```
WINBASEAPI BOOLEAN WINAPI TryAcquireSRWLockExclusive(_Inout_ PSRWLOCK SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986891"></a>

## TlsGetValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/win/windows_types.h, строка 74 · prototype

```
WINBASEAPI LPVOID WINAPI TlsGetValue(_In_ DWORD dwTlsIndex)
```

Комментарий исходника

```
Needed for thread_local_storage.h
```

<a id="sym-1986892"></a>

## TlsSetValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/win/windows_types.h, строка 76 · prototype

```
WINBASEAPI BOOL WINAPI TlsSetValue(_In_ DWORD dwTlsIndex,_In_opt_ LPVOID lpTlsValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986893"></a>

## GetLastError

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/win/windows_types.h, строка 80 · prototype

```
GetLastError(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986894"></a>

## SetLastError

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_base/win/windows_types.h, строка 82 · prototype

```
WINBASEAPI VOID WINAPI SetLastError(_In_ DWORD dwErrCode)
```

[Одноимённые определения макроса](macros.md#macro-1850)

<a id="sym-1986895"></a>

## partition_alloc::internal::DebugKv::DebugKv

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_check.h, строка 128 · function

```
partition_alloc::internal::DebugKv::DebugKv(const char * key,uint64_t value)
```

AST · строки 128–140

```
128 Инициализирует — : v(value)
131 Цикл — for (int index = 0; index < 8; index++)
132   Записывает в k[index] значение ' '
135 Цикл — for (int index = 0; index < 8; index++)
136   Записывает в k[index] значение key[index]
137   Если (key[index] == '\0')
138     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1986896"></a>

## partition_alloc::internal::PartitionPageShift

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 85 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionPageShift()
```

AST · строки 85–87

```
86 Возвращает 16
```

<a id="sym-1986897"></a>

## partition_alloc::internal::PartitionPageShift

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 90 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionPageShift()
```

AST · строки 90–92

```
91 Возвращает 18
```

<a id="sym-1986898"></a>

## partition_alloc::internal::PartitionPageShift

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 96 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionPageShift()
```

AST · строки 96–98

```
97 Возвращает PageAllocationGranularityShift() + 2
```

<a id="sym-1986899"></a>

## partition_alloc::internal::PartitionPageShift

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 101 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionPageShift()
```

AST · строки 101–103

```
102 Возвращает 14
```

<a id="sym-1986900"></a>

## partition_alloc::internal::PartitionPageSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 106 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionPageSize()
```

AST · строки 106–108

```
107 Возвращает 1 << PartitionPageShift()
```

<a id="sym-1986901"></a>

## partition_alloc::internal::PartitionPageOffsetMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 110 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionPageOffsetMask()
```

AST · строки 110–112

```
111 Возвращает PartitionPageSize() - 1
```

<a id="sym-1986902"></a>

## partition_alloc::internal::PartitionPageBaseMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 114 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionPageBaseMask()
```

AST · строки 114–116

```
115 Возвращает ~PartitionPageOffsetMask()
```

<a id="sym-1986903"></a>

## partition_alloc::internal::NumSystemPagesPerPartitionPage

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 134 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::NumSystemPagesPerPartitionPage()
```

AST · строки 134–136

```
135 Возвращает PartitionPageSize() >> SystemPageShift()
```

<a id="sym-1986904"></a>

## partition_alloc::internal::MaxSystemPagesPerRegularSlotSpan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 139 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::MaxSystemPagesPerRegularSlotSpan()
```

AST · строки 139–142

```
140 Возвращает NumSystemPagesPerPartitionPage() * kMaxPartitionPagesPerRegularSlotSpan
```

<a id="sym-1986905"></a>

## partition_alloc::internal::MaxRegularSlotSpanSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 145 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::MaxRegularSlotSpanSize()
```

AST · строки 145–147

```
146 Возвращает kMaxPartitionPagesPerRegularSlotSpan << PartitionPageShift()
```

<a id="sym-1986906"></a>

## partition_alloc::internal::HasOverflowTag

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 299 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::HasOverflowTag(void * object)
```

AST · строки 299–305

```
301 Объявляет — constexpr uintptr_t kOverflowTag = 0x0f00000000000000uLL;
302 Операция — static_assert((kOverflowTag & kPtrTagMask) != 0, "Overflow tag must be in tag bits");
304 Возвращает (reinterpret_cast<uintptr_t>(object) & kPtrTagMask) == kOverflowTag
```

<a id="sym-1986907"></a>

## partition_alloc::internal::NumPartitionPagesPerSuperPage

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 309 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::NumPartitionPagesPerSuperPage()
```

AST · строки 309–311

```
310 Возвращает kSuperPageSize >> PartitionPageShift()
```

<a id="sym-1986908"></a>

## partition_alloc::internal::MaxSuperPagesInPool

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 313 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::MaxSuperPagesInPool()
```

AST · строки 313–315

```
314 Возвращает kMaxSuperPagesInPool
```

<a id="sym-1986909"></a>

## partition_alloc::internal::DirectMapAllocationGranularity

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 320 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::DirectMapAllocationGranularity()
```

AST · строки 320–322

```
321 Возвращает kSuperPageSize
```

<a id="sym-1986910"></a>

## partition_alloc::internal::DirectMapAllocationGranularityShift

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 324 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::DirectMapAllocationGranularityShift()
```

AST · строки 324–326

```
325 Возвращает kSuperPageShift
```

<a id="sym-1986911"></a>

## partition_alloc::internal::DirectMapAllocationGranularity

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 333 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::DirectMapAllocationGranularity()
```

AST · строки 333–335

```
334 Возвращает std::max(PageAllocationGranularity(), PartitionPageSize())
```

<a id="sym-1986912"></a>

## partition_alloc::internal::DirectMapAllocationGranularityShift

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 338 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::DirectMapAllocationGranularityShift()
```

AST · строки 338–340

```
339 Возвращает std::max(PageAllocationGranularityShift(), PartitionPageShift())
```

<a id="sym-1986913"></a>

## partition_alloc::internal::DirectMapAllocationGranularityOffsetMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 344 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::DirectMapAllocationGranularityOffsetMask()
```

AST · строки 344–346

```
345 Возвращает DirectMapAllocationGranularity() - 1
```

<a id="sym-1986914"></a>

## partition_alloc::internal::MaxDirectMapped

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_constants.h, строка 391 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::MaxDirectMapped()
```

AST · строки 391–395

```
394 Возвращает (1UL << 31) - kSuperPageSize
```

<a id="sym-1986915"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_forward.h, строка 43 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1986916"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_alloc_hooks.h, строка 17 · function

```
meta:class partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
PartitionAlloc supports setting hooks to observe allocations/frees as they
occur as well as 'override' hooks that allow overriding those operations.
```

<a id="sym-1986917"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 23 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Visible for testing.
```

<a id="sym-1986918"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 28 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Visible for testing.
```

<a id="sym-1986919"></a>

## partition_alloc::internal::PartitionBucket::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 66 · prototype

```
partition_alloc::internal::PartitionBucket::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Public API.
```

<a id="sym-1986920"></a>

## partition_alloc::internal::PartitionBucket::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 76 · prototype

```
partition_alloc::internal::PartitionBucket::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Sets |is_already_zeroed| to true if the allocation was satisfied by
requesting (a) new page(s) from the operating system, or false otherwise.
This enables an optimization for when callers use
|AllocFlags::kZeroFill|: there is no need to call memset on fresh
pages; the OS has already zeroed them. (See
|PartitionRoot::AllocFromBucket|.)

Note the matching Free() functions are in SlotSpanMetadata.
```

<a id="sym-1986921"></a>

## partition_alloc::internal::PartitionBucket::CanStoreRawSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 84 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::PartitionBucket::CanStoreRawSize() const
```

AST · строки 84–97

```
90 Если (PA_LIKELY(slot_size <= MaxRegularSlotSpanSize()))
91   Возвращает false
93 Вызывает PA_DCHECK((slot_size % SystemPageSize()) == 0)
94 Вызывает PA_DCHECK(is_direct_mapped() || get_slots_per_span() == 1)
96 Возвращает true
```

<a id="sym-1986922"></a>

## partition_alloc::internal::PartitionBucket::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 101 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::PartitionBucket::is_valid() const
```

Результат определяет оператор != для левого операнда active_slot_spans_head и правого операнда nullptr.

AST · строки 101–103

```
102 Возвращает active_slot_spans_head != nullptr
```

<a id="sym-1986923"></a>

## partition_alloc::internal::PartitionBucket::is_direct_mapped

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 104 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::PartitionBucket::is_direct_mapped() const
```

Возвращает результат применения оператора ! к num_system_pages_per_slot_span.

AST · строки 104–106

```
105 Возвращает !num_system_pages_per_slot_span
```

<a id="sym-1986924"></a>

## partition_alloc::internal::PartitionBucket::get_bytes_per_span

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 107 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionBucket::get_bytes_per_span() const
```

AST · строки 107–113

```
110 Операция — static_assert(kPartitionNumSystemPagesPerSlotSpanBits <= 8, "");
111 Возвращает static_cast<size_t>(num_system_pages_per_slot_span) << SystemPageShift()
```

<a id="sym-1986925"></a>

## partition_alloc::internal::PartitionBucket::get_slots_per_span

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 114 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionBucket::get_slots_per_span() const
```

AST · строки 114–118

```
115 Объявляет — size_t ret = GetSlotNumber(get_bytes_per_span());
116 Вызывает PA_DCHECK(ret <= SlotSpanMetadata<thread_safe>::kMaxSlotsPerSlotSpan)
117 Возвращает ret
```

<a id="sym-1986926"></a>

## partition_alloc::internal::PartitionBucket::get_pages_per_slot_span

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 122 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionBucket::get_pages_per_slot_span() const
```

AST · строки 122–127

```
124 Возвращает (num_system_pages_per_slot_span + (NumSystemPagesPerPartitionPage() - 1)) / NumSystemPagesPerPartitionPage()
```

<a id="sym-1986927"></a>

## partition_alloc::internal::PartitionBucket::SetNewActiveSlotSpan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 139 · prototype

```
bool partition_alloc::internal::PartitionBucket::SetNewActiveSlotSpan()
```

Комментарий исходника

```
This helper function scans a bucket's active slot span list for a suitable
new active slot span.  When it finds a suitable new active slot span (one
that has free slots and is not empty), it is set as the new active slot
span. If there is no suitable new active slot span, the current active slot
span is set to SlotSpanMetadata::get_sentinel_slot_span(). As potential
slot spans are scanned, they are tidied up according to their state. Empty
slot spans are swept on to the empty list, decommitted slot spans on to the
decommitted list and full slot spans are unlinked from any list.

This is where the guts of the bucket maintenance is done!
```

<a id="sym-1986928"></a>

## partition_alloc::internal::PartitionBucket::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 144 · prototype

```
partition_alloc::internal::PartitionBucket::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Walks the entire active slot span list, and perform regular maintenance,
where empty, decommitted and full slot spans are moved to their
steady-state place.
```

<a id="sym-1986929"></a>

## partition_alloc::internal::PartitionBucket::GetSlotNumber

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 147 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::PartitionBucket::GetSlotNumber(size_t offset_in_slot_span) const
```

AST · строки 147–157

```
149 Вызывает PA_DCHECK(offset_in_slot_span <= kMaxBucketed)
150 Вызывает PA_DCHECK(slot_size <= kMaxBucketed)
152 Объявляет — const size_t offset_in_slot = ((offset_in_slot_span * slot_size_reciprocal) >> kReciprocalShift);
154 Вызывает PA_DCHECK(offset_in_slot_span / slot_size == offset_in_slot)
156 Возвращает offset_in_slot
```

<a id="sym-1986930"></a>

## partition_alloc::internal::PartitionBucket::SortSlotSpanFreelists

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 160 · prototype

```
void partition_alloc::internal::PartitionBucket::SortSlotSpanFreelists()
```

Комментарий исходника

```
Sort the freelists of all slot spans.
```

<a id="sym-1986931"></a>

## partition_alloc::internal::PartitionBucket::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 162 · prototype

```
partition_alloc::internal::PartitionBucket::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Sort the active slot span list in ascending freelist length.
```

<a id="sym-1986932"></a>

## partition_alloc::internal::PartitionBucket::AllocNewSuperPageSpanForGwpAsan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 167 · prototype

```
uintptr_t partition_alloc::internal::PartitionBucket::AllocNewSuperPageSpanForGwpAsan(PartitionRoot<thread_safe> * root,size_t super_page_count,unsigned int flags)
```

Комментарий исходника

```
We need `AllocNewSuperPageSpan` and `InitializeSlotSpan` to stay
PA_ALWAYS_INLINE for speed, but we also need to use them from a separate
compilation unit.
```

<a id="sym-1986933"></a>

## partition_alloc::internal::PartitionBucket::InitializeSlotSpanForGwpAsan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 171 · prototype

```
void partition_alloc::internal::PartitionBucket::InitializeSlotSpanForGwpAsan(SlotSpanMetadata<thread_safe> * slot_span)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986934"></a>

## partition_alloc::internal::PartitionBucket::AllocNewSuperPageSpan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 176 · prototype

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::PartitionBucket::AllocNewSuperPageSpan(PartitionRoot<thread_safe> * root,size_t super_page_count,unsigned int flags)
```

Комментарий исходника

```
Allocates several consecutive super pages. Returns the address of the first
super page.
```

<a id="sym-1986935"></a>

## partition_alloc::internal::PartitionBucket::AllocNewSlotSpan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 184 · prototype

```
PA_ALWAYS_INLINE SlotSpanMetadata<thread_safe> * partition_alloc::internal::PartitionBucket::AllocNewSlotSpan(PartitionRoot<thread_safe> * root,unsigned int flags,size_t slot_span_alignment)
```

Комментарий исходника

```
Allocates a new slot span with size |num_partition_pages| from the
current extent. Metadata within this slot span will be initialized.
Returns nullptr on error.
```

<a id="sym-1986936"></a>

## partition_alloc::internal::PartitionBucket::AllocNewSuperPage

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 192 · prototype

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::PartitionBucket::AllocNewSuperPage(PartitionRoot<thread_safe> * root,unsigned int flags)
```

Комментарий исходника

```
Allocates a new super page from the current extent, if possible. All
slot-spans will be in the decommitted state. Returns the address of the
super page's payload, or 0 on error.
```

<a id="sym-1986937"></a>

## partition_alloc::internal::PartitionBucket::InitializeSlotSpan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 203 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionBucket::InitializeSlotSpan(SlotSpanMetadata<thread_safe> * slot_span)
```

Комментарий исходника

```
Each bucket allocates a slot span when it runs out of slots.
A slot span's size is equal to get_pages_per_slot_span() number of
partition pages. This function initializes all PartitionPage within the
span to point to the first PartitionPage which holds all the metadata
for the span (in PartitionPage::SlotSpanMetadata) and registers this bucket
as the owner of the span. It does NOT put the slots into the bucket's
freelist.
```

<a id="sym-1986938"></a>

## partition_alloc::internal::PartitionBucket::InitializeSuperPage

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 207 · prototype

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::PartitionBucket::InitializeSuperPage(PartitionRoot<thread_safe> * root,uintptr_t super_page,uintptr_t requested_address)
```

Комментарий исходника

```
Initializes a super page. Returns the address of the super page's payload.
```

<a id="sym-1986939"></a>

## partition_alloc::internal::PartitionBucket::ProvisionMoreSlotsAndAllocOne

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket.h, строка 221 · prototype

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::PartitionBucket::ProvisionMoreSlotsAndAllocOne(PartitionRoot<thread_safe> * root,SlotSpanMetadata<thread_safe> * slot_span)
```

Реализация для этой записи пока не установлена.

<a id="sym-1986940"></a>

## partition_alloc::internal::OrderIndexShift

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 27 · function

```
uint8_t partition_alloc::internal::OrderIndexShift(uint8_t order)
```

AST · строки 27–32

```
28 Если (order < kNumBucketsPerOrderBits + 1)
29   Возвращает 0
31 Возвращает order - (kNumBucketsPerOrderBits + 1)
```

<a id="sym-1986941"></a>

## partition_alloc::internal::OrderSubIndexMask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 34 · function

```
size_t partition_alloc::internal::OrderSubIndexMask(uint8_t order)
```

AST · строки 34–40

```
35 Если (order == kBitsPerSizeT)
36   Возвращает static_cast<size_t>(-1) >> (kNumBucketsPerOrderBits + 1)
38 Возвращает ((static_cast<size_t>(1) << order) - 1) >> (kNumBucketsPerOrderBits + 1)
```

<a id="sym-1986942"></a>

## partition_alloc::internal::BucketIndexLookup::GetIndexForDenserBuckets

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 107 · prototype

```
PA_ALWAYS_INLINE uint16_t partition_alloc::internal::BucketIndexLookup::GetIndexForDenserBuckets(size_t size)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986952)

<a id="sym-1986943"></a>

## partition_alloc::internal::BucketIndexLookup::GetIndexFor8Buckets

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 109 · prototype

```
PA_ALWAYS_INLINE uint16_t partition_alloc::internal::BucketIndexLookup::GetIndexFor8Buckets(size_t size)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986951)

<a id="sym-1986944"></a>

## partition_alloc::internal::BucketIndexLookup::GetIndex

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 110 · prototype

```
PA_ALWAYS_INLINE uint16_t partition_alloc::internal::BucketIndexLookup::GetIndex(size_t size)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986953)

<a id="sym-1986945"></a>

## partition_alloc::internal::BucketIndexLookup::BucketIndexLookup

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 112 · function

```
partition_alloc::internal::BucketIndexLookup::BucketIndexLookup()
```

AST · строки 112–171

```
113 Объявляет — constexpr uint16_t sentinel_bucket_index = kNumBuckets;
115 Вызывает InitBucketSizes()
117 Объявляет — uint16_t* bucket_index_ptr = &bucket_index_lookup_[0];
118 Объявляет — uint16_t bucket_index = 0;
122 Цикл — for (uint8_t order = 0; order < kMinBucketedOrder; ++order)
123   Цикл — for (uint16_t j = 0; j < kNumBucketsPerOrder; ++j)
124     Записывает в *bucket_index_ptr++ значение 0
129 Цикл — for (uint8_t order = kMinBucketedOrder; order <= kMaxBucketedOrder; ++order)
131   Объявляет — size_t size = static_cast<size_t>(1) << (order - 1);
132   Объявляет — size_t current_increment = size >> kNumBucketsPerOrderBits;
133   Цикл — for (uint16_t j = 0; j < kNumBucketsPerOrder; ++j)
134     Записывает в *bucket_index_ptr++ значение bucket_index
143     Если (size % kAlignment != 0)
144       Вызывает PA_DCHECK(bucket_sizes_[bucket_index] > size)
147     Иначе
148       Вызывает PA_DCHECK(bucket_sizes_[bucket_index] == size)
149       Операция — bucket_index++
152     Обновляет size операцией += с current_increment
157 Цикл — for (uint8_t order = kMaxBucketedOrder + 1; order <= kBitsPerSizeT; ++order)
159   Цикл — for (uint16_t j = 0; j < kNumBucketsPerOrder; ++j)
160     Записывает в *bucket_index_ptr++ значение sentinel_bucket_index
165 Вызывает PA_DCHECK(bucket_index < kNumBuckets)
166 Вызывает PA_DCHECK(bucket_index_ptr == bucket_index_lookup_ + ((kBitsPerSizeT + 1) * kNumBucketsPerOrder))
170 Записывает в *bucket_index_ptr значение sentinel_bucket_index
```

<a id="sym-1986946"></a>

## partition_alloc::internal::BucketIndexLookup::bucket_sizes

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 172 · function

```
const size_t * partition_alloc::internal::BucketIndexLookup::bucket_sizes() const
```

AST · строки 172–172

```
172 Возвращает &bucket_sizes_[0]
```

<a id="sym-1986947"></a>

## partition_alloc::internal::BucketIndexLookup::InitBucketSizes

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 175 · function

```
void partition_alloc::internal::BucketIndexLookup::InitBucketSizes()
```

AST · строки 175–195

```
176 Объявляет — size_t current_size = kSmallestBucket;
177 Объявляет — size_t current_increment = kSmallestBucket >> kNumBucketsPerOrderBits;
178 Объявляет — size_t* bucket_size = &bucket_sizes_[0];
179 Цикл — for (size_t i = 0; i < kNumBucketedOrders; ++i)
180   Цикл — for (size_t j = 0; j < kNumBucketsPerOrder; ++j)
182     Если (current_size % kAlignment == 0)
183       Записывает в *bucket_size значение current_size
184       Операция — ++bucket_size
186     Обновляет current_size операцией += с current_increment
188   Обновляет current_increment операцией <<= с 1
192 Цикл с условием — while (bucket_size < bucket_sizes_ + kNumBuckets)
193   Записывает в *(bucket_size++) значение kInvalidBucketSize
```

<a id="sym-1986948"></a>

## partition_alloc::internal::RoundUpToPowerOfTwo

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 207 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::RoundUpToPowerOfTwo(size_t size)
```

AST · строки 207–211

```
208 Объявляет — const size_t n = 1 << base::bits::Log2Ceiling(static_cast<uint32_t>(size));
209 Вызывает PA_DCHECK(size <= n)
210 Возвращает n
```

<a id="sym-1986949"></a>

## partition_alloc::internal::RoundUpSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 213 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::RoundUpSize(size_t size)
```

AST · строки 213–223

```
214 Объявляет — const size_t next_power = RoundUpToPowerOfTwo(size);
215 Объявляет — const size_t prev_power = next_power >> 1;
216 Вызывает PA_DCHECK(size <= next_power)
217 Вызывает PA_DCHECK(prev_power < size)
218 Если (size <= prev_power * 5 / 4)
219   Возвращает prev_power * 5 / 4
220 Иначе
221   Возвращает next_power
```

<a id="sym-1986950"></a>

## partition_alloc::internal::RoundUpToOdd

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 225 · function

```
PA_ALWAYS_INLINE uint16_t partition_alloc::internal::RoundUpToOdd(uint16_t size)
```

AST · строки 225–227

```
226 Возвращает (size % 2 == 0) + size
```

<a id="sym-1986951"></a>

## partition_alloc::internal::BucketIndexLookup::GetIndexFor8Buckets

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 230 · function

```
PA_ALWAYS_INLINE uint16_t partition_alloc::internal::BucketIndexLookup::GetIndexFor8Buckets(size_t size)
```

AST · строки 230–249

```
234 Объявляет — constexpr BucketIndexLookup lookup{};
235 Объявляет — const size_t order = kBitsPerSizeT - static_cast<size_t>(base::bits::CountLeadingZeroBits(size));
240 Объявляет — const size_t order_index = (size >> kOrderIndexShift[order]) & (kNumBucketsPerOrder - 1);
243 Объявляет — const size_t sub_order_index = size & kOrderSubIndexMask[order];
244 Объявляет — const uint16_t index = lookup.bucket_index_lookup_[(order << kNumBucketsPerOrderBits) + order_index + !!sub_order_index];
247 Вызывает PA_DCHECK(index <= kNumBuckets)
248 Возвращает index
```

<a id="sym-1986952"></a>

## partition_alloc::internal::BucketIndexLookup::GetIndexForDenserBuckets

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 252 · function

```
PA_ALWAYS_INLINE uint16_t partition_alloc::internal::BucketIndexLookup::GetIndexForDenserBuckets(size_t size)
```

AST · строки 252–269

```
254 Объявляет — const auto index = GetIndexFor8Buckets(size);
264 Если (size > kAlignment * kNumBucketsPerOrder && index < GetIndexFor8Buckets(kMaxBucketed))
266   Возвращает RoundUpToOdd(index)
267 Иначе
268   Возвращает index
```

<a id="sym-1986953"></a>

## partition_alloc::internal::BucketIndexLookup::GetIndex

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_bucket_lookup.h, строка 272 · function

```
PA_ALWAYS_INLINE uint16_t partition_alloc::internal::BucketIndexLookup::GetIndex(size_t size)
```

AST · строки 272–294

```
291 Если (1 << 8 < size && size < kHighThresholdForAlternateDistribution)
292   Возвращает BucketIndexLookup::GetIndexForDenserBuckets(RoundUpSize(size))
293 Возвращает BucketIndexLookup::GetIndexForDenserBuckets(size)
```

<a id="sym-1986954"></a>

## partition_alloc::internal::PartitionCookieCheckValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_cookie.h, строка 25 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionCookieCheckValue(unsigned char * cookie_ptr)
```

AST · строки 25–28

```
26 Цикл — for (size_t i = 0; i < kCookieSize; ++i, ++cookie_ptr)
27   Вызывает PA_DCHECK(*cookie_ptr == kCookieValue[i])
```

<a id="sym-1986955"></a>

## partition_alloc::internal::PartitionCookieWriteValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_cookie.h, строка 30 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionCookieWriteValue(unsigned char * cookie_ptr)
```

AST · строки 30–33

```
31 Цикл — for (size_t i = 0; i < kCookieSize; ++i, ++cookie_ptr)
32   Записывает в *cookie_ptr значение kCookieValue[i]
```

<a id="sym-1986956"></a>

## partition_alloc::internal::PartitionCookieCheckValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_cookie.h, строка 39 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionCookieCheckValue(unsigned char * address)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1986957"></a>

## partition_alloc::internal::PartitionCookieWriteValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_cookie.h, строка 41 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionCookieWriteValue(unsigned char * cookie_ptr)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1986958"></a>

## partition_alloc::internal::PartitionDirectMapExtent::FromSlotSpan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_direct_map_extent.h, строка 28 · prototype

```
PA_ALWAYS_INLINE PartitionDirectMapExtent<thread_safe> * partition_alloc::internal::PartitionDirectMapExtent::FromSlotSpan(SlotSpanMetadata<thread_safe> * slot_span)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986961)

<a id="sym-1986959"></a>

## partition_alloc::internal::PartitionDirectMapMetadata::FromSlotSpan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_direct_map_extent.h, строка 48 · prototype

```
PA_ALWAYS_INLINE PartitionDirectMapMetadata<thread_safe> * partition_alloc::internal::PartitionDirectMapMetadata::FromSlotSpan(SlotSpanMetadata<thread_safe> * slot_span)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986960)

<a id="sym-1986960"></a>

## partition_alloc::internal::PartitionDirectMapMetadata::FromSlotSpan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_direct_map_extent.h, строка 54 · function

```
PA_ALWAYS_INLINE PartitionDirectMapMetadata<thread_safe> * partition_alloc::internal::PartitionDirectMapMetadata::FromSlotSpan(SlotSpanMetadata<thread_safe> * slot_span)
```

AST · строки 54–62

```
56 Вызывает PA_DCHECK(slot_span->bucket->is_direct_mapped())
58 Объявляет — auto* metadata = reinterpret_cast<PartitionDirectMapMetadata<thread_safe>*>(slot_span);
60 Вызывает PA_DCHECK(&metadata->page.slot_span_metadata == slot_span)
61 Возвращает metadata
```

<a id="sym-1986961"></a>

## partition_alloc::internal::PartitionDirectMapExtent::FromSlotSpan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_direct_map_extent.h, строка 66 · function

```
PA_ALWAYS_INLINE PartitionDirectMapExtent<thread_safe> * partition_alloc::internal::PartitionDirectMapExtent::FromSlotSpan(SlotSpanMetadata<thread_safe> * slot_span)
```

AST · строки 66–71

```
68 Вызывает PA_DCHECK(slot_span->bucket->is_direct_mapped())
69 Возвращает &PartitionDirectMapMetadata<thread_safe>::FromSlotSpan(slot_span) ->direct_map_extent
```

<a id="sym-1986962"></a>

## partition_alloc::internal::__anon5eb7fac60111::FreelistCorruptionDetected

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 32 · function

```
PA_NOINLINE void partition_alloc::internal::__anon5eb7fac60111::FreelistCorruptionDetected(size_t extra)
```

AST · строки 32–36

```
34 Вызывает PA_DEBUG_DATA_ON_STACK("extra", extra)
35 Вызывает PA_IMMEDIATE_CRASH()
```

<a id="sym-1986963"></a>

## partition_alloc::internal::EncodedPartitionFreelistEntryPtr::EncodedPartitionFreelistEntryPtr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 44 · function

```
PA_ALWAYS_INLINE  partition_alloc::internal::EncodedPartitionFreelistEntryPtr::EncodedPartitionFreelistEntryPtr(std::nullptr_t)
```

AST · строки 44–46

```
46 Инициализирует — : encoded_(Transform(0))
46 Пустое тело функции.
```

<a id="sym-1986964"></a>

## partition_alloc::internal::EncodedPartitionFreelistEntryPtr::EncodedPartitionFreelistEntryPtr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 47 · function

```
PA_ALWAYS_INLINE partition_alloc::internal::EncodedPartitionFreelistEntryPtr::EncodedPartitionFreelistEntryPtr(void * ptr)
```

AST · строки 47–49

```
49 Инициализирует — : encoded_(Transform(reinterpret_cast<uintptr_t>(ptr)))
49 Пустое тело функции.
```

<a id="sym-1986965"></a>

## partition_alloc::internal::EncodedPartitionFreelistEntryPtr::Decode

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 51 · function

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::EncodedPartitionFreelistEntryPtr::Decode() const
```

AST · строки 51–53

```
52 Возвращает reinterpret_cast<PartitionFreelistEntry*>(Transform(encoded_))
```

<a id="sym-1986966"></a>

## partition_alloc::internal::EncodedPartitionFreelistEntryPtr::Inverted

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 55 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::EncodedPartitionFreelistEntryPtr::Inverted() const
```

AST · строки 55–55

```
55 Возвращает ~encoded_
```

<a id="sym-1986967"></a>

## partition_alloc::internal::EncodedPartitionFreelistEntryPtr::Override

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 57 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::EncodedPartitionFreelistEntryPtr::Override(uintptr_t encoded)
```

Выполняет присваивание encoded_ из encoded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–59

```
58 Записывает в encoded_ значение encoded
```

<a id="sym-1986968"></a>

## partition_alloc::internal::EncodedPartitionFreelistEntryPtr::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 61 · function

```
PA_ALWAYS_INLINE  partition_alloc::internal::EncodedPartitionFreelistEntryPtr::operator bool() const
```

Границы Ctags · строки 61–61

```
61 Возвращает encoded_
```

<a id="sym-1986969"></a>

## partition_alloc::internal::EncodedPartitionFreelistEntryPtr::Transform

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 65 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::EncodedPartitionFreelistEntryPtr::Transform(uintptr_t address)
```

AST · строки 65–81

```
75 Ветка препроцессора — #if defined(ARCH_CPU_BIG_ENDIAN)
76   Объявляет — uintptr_t transformed = ~address;
77   Ветка препроцессора — #else
78     Объявляет — uintptr_t transformed = ReverseBytes(address);
80 Возвращает transformed
```

<a id="sym-1986970"></a>

## partition_alloc::internal::PartitionFreelistEntry::PartitionFreelistEntry

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 93 · function

```
partition_alloc::internal::PartitionFreelistEntry::PartitionFreelistEntry(std::nullptr_t)
```

AST · строки 93–100

```
94 Инициализирует — : encoded_next_(EncodedPartitionFreelistEntryPtr(nullptr)) #if defined(PA_HAS_FREELIST_SHADOW_ENTRY) , shadow_(encoded_next_.Inverted())
99 Пустое тело функции.
```

<a id="sym-1986971"></a>

## partition_alloc::internal::PartitionFreelistEntry::PartitionFreelistEntry

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 101 · function

```
partition_alloc::internal::PartitionFreelistEntry::PartitionFreelistEntry(PartitionFreelistEntry * next)
```

Границы Ctags · строки 101–108

```
107 Пустое тело функции.
```

<a id="sym-1986972"></a>

## partition_alloc::internal::PartitionFreelistEntry::PartitionFreelistEntry

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 110 · function

```
partition_alloc::internal::PartitionFreelistEntry::PartitionFreelistEntry(void * next,bool make_shadow_match)
```

Границы Ctags · строки 110–117

```
116 Пустое тело функции.
```

<a id="sym-1986973"></a>

## partition_alloc::internal::PartitionFreelistEntry::~PartitionFreelistEntry

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 120 · prototype

```
partition_alloc::internal::PartitionFreelistEntry::~PartitionFreelistEntry()
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1986974"></a>

## partition_alloc::internal::PartitionFreelistEntry::EmplaceAndInitNull

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 124 · function

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::PartitionFreelistEntry::EmplaceAndInitNull(void * slot_start_tagged)
```

Границы Ctags · строки 124–129

```
127 Объявляет — auto* entry = new (slot_start_tagged) PartitionFreelistEntry(nullptr);
128 Возвращает entry
```

<a id="sym-1986975"></a>

## partition_alloc::internal::PartitionFreelistEntry::EmplaceAndInitNull

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 130 · function

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::PartitionFreelistEntry::EmplaceAndInitNull(uintptr_t slot_start)
```

Границы Ctags · строки 130–133

```
132 Возвращает EmplaceAndInitNull(SlotStartAddr2Ptr(slot_start))
```

<a id="sym-1986976"></a>

## partition_alloc::internal::PartitionFreelistEntry::EmplaceAndInitForThreadCache

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 141 · function

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::PartitionFreelistEntry::EmplaceAndInitForThreadCache(uintptr_t slot_start,PartitionFreelistEntry * next)
```

Границы Ctags · строки 141–147

```
144 Объявляет — auto* entry = new (SlotStartAddr2Ptr(slot_start)) PartitionFreelistEntry(next);
146 Возвращает entry
```

<a id="sym-1986977"></a>

## partition_alloc::internal::PartitionFreelistEntry::EmplaceAndInitForTest

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 154 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionFreelistEntry::EmplaceAndInitForTest(uintptr_t slot_start,void * next,bool make_shadow_match)
```

AST · строки 154–159

```
157 Операция — new (SlotStartAddr2Ptr(slot_start)) PartitionFreelistEntry(next, make_shadow_match)
```

<a id="sym-1986978"></a>

## partition_alloc::internal::PartitionFreelistEntry::CorruptNextForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 161 · function

```
void partition_alloc::internal::PartitionFreelistEntry::CorruptNextForTesting(uintptr_t v)
```

AST · строки 161–164

```
163 Вызывает encoded_next_.Override(EncodedPartitionFreelistEntryPtr::Transform(v))
```

<a id="sym-1986979"></a>

## partition_alloc::internal::PartitionFreelistEntry::GetNextForThreadCache

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 169 · prototype

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::PartitionFreelistEntry::GetNextForThreadCache(size_t extra) const
```

[Разбор связанной реализации](symbols-1987.md#sym-1986989)

Комментарий исходника

```
Puts |extra| on the stack before crashing in case of memory
corruption. Meant to be used to report the failed allocation size.
```

<a id="sym-1986980"></a>

## partition_alloc::internal::PartitionFreelistEntry::GetNext

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 171 · prototype

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::PartitionFreelistEntry::GetNext(size_t extra) const
```

[Разбор связанной реализации](symbols-1987.md#sym-1986990)

<a id="sym-1986981"></a>

## partition_alloc::internal::PartitionFreelistEntry::CheckFreeList

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 173 · function

```
PA_NOINLINE void partition_alloc::internal::PartitionFreelistEntry::CheckFreeList(size_t extra) const
```

AST · строки 173–177

```
174 Цикл — for (auto* entry = this; entry; entry = entry->GetNext(extra))
```

<a id="sym-1986982"></a>

## partition_alloc::internal::PartitionFreelistEntry::CheckFreeListForThreadCache

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 179 · function

```
PA_NOINLINE void partition_alloc::internal::PartitionFreelistEntry::CheckFreeListForThreadCache(size_t extra) const
```

AST · строки 179–184

```
180 Цикл — for (auto* entry = this; entry; entry = entry->GetNextForThreadCache<true>(extra))
```

<a id="sym-1986983"></a>

## partition_alloc::internal::PartitionFreelistEntry::SetNext

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 186 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionFreelistEntry::SetNext(PartitionFreelistEntry * entry)
```

AST · строки 186–205

```
190 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
194   Если (PA_UNLIKELY(entry && (SlotStartPtr2Addr(this) & kSuperPageBaseMask) != (SlotStartPtr2Addr(entry) & kSuperPageBaseMask)))
197     Вызывает FreelistCorruptionDetected(0)
201 Записывает в encoded_next_ значение EncodedPartitionFreelistEntryPtr(entry)
202 Ветка препроцессора — #if defined(PA_HAS_FREELIST_SHADOW_ENTRY)
203   Записывает в shadow_ значение encoded_next_.Inverted()
```

<a id="sym-1986984"></a>

## partition_alloc::internal::PartitionFreelistEntry::ClearForAllocation

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 210 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::PartitionFreelistEntry::ClearForAllocation()
```

AST · строки 210–216

```
211 Вызывает encoded_next_.Override(0)
212 Ветка препроцессора — #if defined(PA_HAS_FREELIST_SHADOW_ENTRY)
213   Записывает в shadow_ значение 0
215 Возвращает SlotStartPtr2Addr(this)
```

<a id="sym-1986985"></a>

## partition_alloc::internal::PartitionFreelistEntry::IsEncodedNextPtrZero

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 218 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::PartitionFreelistEntry::IsEncodedNextPtrZero() const
```

Возвращает результат применения оператора ! к encoded_next_.

AST · строки 218–220

```
219 Возвращает !encoded_next_
```

<a id="sym-1986986"></a>

## partition_alloc::internal::PartitionFreelistEntry::GetNextInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 224 · prototype

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::PartitionFreelistEntry::GetNextInternal(size_t extra,bool for_thread_cache) const
```

[Разбор связанной реализации](symbols-1987.md#sym-1986988)

<a id="sym-1986987"></a>

## partition_alloc::internal::PartitionFreelistEntry::IsSane

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 228 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::PartitionFreelistEntry::IsSane(const PartitionFreelistEntry * here,const PartitionFreelistEntry * next,bool for_thread_cache)
```

AST · строки 228–270

```
239 Объявляет — uintptr_t here_address = SlotStartPtr2Addr(here);
240 Объявляет — uintptr_t next_address = SlotStartPtr2Addr(next);
242 Ветка препроцессора — #if defined(PA_HAS_FREELIST_SHADOW_ENTRY)
243   Объявляет — bool shadow_ptr_ok = here->encoded_next_.Inverted() == here->shadow_;
244   Ветка препроцессора — #else
245     Объявляет — bool shadow_ptr_ok = true;
248 Объявляет — bool same_superpage = (here_address & kSuperPageBaseMask) == (next_address & kSuperPageBaseMask);
250 Ветка препроцессора — #if BUILDFLAG(USE_FREESLOT_BITMAP)
251   Объявляет — bool marked_as_free_in_bitmap = for_thread_cache ? true : !FreeSlotBitmapSlotIsUsed(reinterpret_cast<uintptr_t>(next));
255   Ветка препроцессора — #else
256     Объявляет — bool marked_as_free_in_bitmap = true;
262 Объявляет — bool not_in_metadata = (next_address & kSuperPageOffsetMask) >= PartitionPageSize();
265 Если (for_thread_cache)
266   Возвращает shadow_ptr_ok & not_in_metadata
267 Иначе
268   Возвращает shadow_ptr_ok & same_superpage & marked_as_free_in_bitmap & not_in_metadata
```

<a id="sym-1986988"></a>

## partition_alloc::internal::PartitionFreelistEntry::GetNextInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 298 · function

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::PartitionFreelistEntry::GetNextInternal(size_t extra,bool for_thread_cache) const
```

AST · строки 298–332

```
302 Если (IsEncodedNextPtrZero())
303   Возвращает nullptr
305 Объявляет — auto* ret = encoded_next_.Decode();
308 Если (PA_UNLIKELY(!IsSane(this, ret, for_thread_cache)))
309   Если (crash_on_corruption)
312     Вызывает PA_DEBUG_DATA_ON_STACK("first", static_cast<size_t>(encoded_next_.encoded_))
314     Ветка препроцессора — #if defined(PA_HAS_FREELIST_SHADOW_ENTRY)
315       Вызывает PA_DEBUG_DATA_ON_STACK("second", static_cast<size_t>(shadow_))
317     Вызывает FreelistCorruptionDetected(extra)
318   Иначе
319     Возвращает nullptr
329 Вызывает PA_PREFETCH(ret)
331 Возвращает ret
```

<a id="sym-1986989"></a>

## partition_alloc::internal::PartitionFreelistEntry::GetNextForThreadCache

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 336 · function

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::PartitionFreelistEntry::GetNextForThreadCache(size_t extra) const
```

AST · строки 336–338

```
337 Возвращает GetNextInternal<crash_on_corruption>(extra, true)
```

<a id="sym-1986990"></a>

## partition_alloc::internal::PartitionFreelistEntry::GetNext

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_freelist_entry.h, строка 340 · function

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::PartitionFreelistEntry::GetNext(size_t extra) const
```

AST · строки 340–343

```
342 Возвращает GetNextInternal<true>(extra, false)
```

<a id="sym-1986991"></a>

## partition_alloc::internal::Lock::Lock

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_lock.h, строка 24 · prototype

```
partition_alloc::internal::Lock::Lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1986992"></a>

## partition_alloc::internal::Lock::Acquire

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_lock.h, строка 25 · function

```
void partition_alloc::internal::Lock::Acquire()
```

Границы Ctags · строки 25–60

```
26 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
34   Объявляет — base::PlatformThreadRef current_thread = base::PlatformThread::CurrentRef();
35   Если (!lock_.Try())
48     Если (PA_UNLIKELY(owning_thread_ref_.load(std::memory_order_acquire) == current_thread))
52       Вызывает PA_IMMEDIATE_CRASH()
54     Вызывает lock_.Acquire()
56   Вызывает owning_thread_ref_.store(current_thread, std::memory_order_release)
57   Ветка препроцессора — #else
58     Вызывает lock_.Acquire()
```

<a id="sym-1986993"></a>

## partition_alloc::internal::Lock::Release

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_lock.h, строка 62 · function

```
void partition_alloc::internal::Lock::Release()
```

Границы Ctags · строки 62–68

```
63 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
64   Вызывает owning_thread_ref_.store(base::PlatformThreadRef(), std::memory_order_release)
67 Вызывает lock_.Release()
```

<a id="sym-1986994"></a>

## partition_alloc::internal::Lock::AssertAcquired

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_lock.h, строка 69 · function

```
void partition_alloc::internal::Lock::AssertAcquired() const
```

Границы Ctags · строки 69–75

```
70 Вызывает lock_.AssertAcquired()
71 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
72   Вызывает PA_DCHECK(owning_thread_ref_.load(std ::memory_order_acquire) == base::PlatformThread::CurrentRef())
```

<a id="sym-1986995"></a>

## partition_alloc::internal::Lock::Reinit

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_lock.h, строка 77 · function

```
void partition_alloc::internal::Lock::Reinit()
```

Границы Ctags · строки 77–84

```
78 Вызывает lock_.AssertAcquired()
79 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
80   Вызывает owning_thread_ref_.store(base::PlatformThreadRef(), std::memory_order_release)
83 Вызывает lock_.Reinit()
```

<a id="sym-1986996"></a>

## partition_alloc::internal::ScopedGuard::PA_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_lock.h, строка 99 · function

```
Lock & lock partition_alloc::internal::ScopedGuard::PA_EXCLUSIVE_LOCK_FUNCTION(lock)
```

AST · строки 99–102

```
100 Инициализирует — : lock_(lock)
101 Вызывает lock_.Acquire()
```

<a id="sym-1986997"></a>

## partition_alloc::internal::ScopedGuard::PA_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_lock.h, строка 103 · function

```
~ScopedGuard () partition_alloc::internal::ScopedGuard::PA_UNLOCK_FUNCTION()
```

Передаёт управление lock_.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает lock_.Release()
```

<a id="sym-1986998"></a>

## partition_alloc::internal::ScopedUnlockGuard::PA_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_lock.h, строка 111 · function

```
Lock & lock partition_alloc::internal::ScopedUnlockGuard::PA_UNLOCK_FUNCTION(lock)
```

AST · строки 111–114

```
112 Инициализирует — : lock_(lock)
113 Вызывает lock_.Release()
```

<a id="sym-1986999"></a>

## partition_alloc::internal::ScopedUnlockGuard::PA_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_lock.h, строка 115 · function

```
~ScopedUnlockGuard () partition_alloc::internal::ScopedUnlockGuard::PA_EXCLUSIVE_LOCK_FUNCTION()
```

Передаёт управление lock_.Acquire без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает lock_.Acquire()
```

<a id="sym-1987000"></a>

## partition_alloc::internal::Lock::Lock

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_lock.h, строка 121 · prototype

```
partition_alloc::internal::Lock::Lock()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

