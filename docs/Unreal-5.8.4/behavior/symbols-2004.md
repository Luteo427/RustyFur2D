# Записи 2003001–2004000

[По модулям](README.md) · [Предыдущий том](symbols-2003.md) · [Следующий том](symbols-2005.md)

<a id="sym-2003001"></a>

## webrtc::RtpDemuxer::RtpDemuxer

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 120 · prototype

```
webrtc::RtpDemuxer::RtpDemuxer(bool use_mid=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003002"></a>

## webrtc::RtpDemuxer::~RtpDemuxer

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 121 · prototype

```
webrtc::RtpDemuxer::~RtpDemuxer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003003"></a>

## webrtc::RtpDemuxer::RtpDemuxer

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 123 · prototype

```
webrtc::RtpDemuxer::RtpDemuxer(const RtpDemuxer &)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003004"></a>

## webrtc::RtpDemuxer::operator =

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 124 · prototype

```
void webrtc::RtpDemuxer::operator =(const RtpDemuxer &)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003005"></a>

## webrtc::RtpDemuxer::AddSink

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 136 · prototype

```
bool webrtc::RtpDemuxer::AddSink(const RtpDemuxerCriteria & criteria,RtpPacketSinkInterface * sink)
```

Комментарий исходника

```
Registers a sink that will be notified when RTP packets match its given
criteria according to the algorithm described in the class description.
Returns true if the sink was successfully added.
Returns false in the following situations:
- Only MID is specified and the MID is already registered.
- Only RSID is specified and the RSID is already registered.
- Both MID and RSID is specified and the (MID, RSID) pair is already
registered.
- Any of the criteria SSRCs are already registered.
If false is returned, no changes are made to the demuxer state.
```

<a id="sym-2003006"></a>

## webrtc::RtpDemuxer::AddSink

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 144 · prototype

```
bool webrtc::RtpDemuxer::AddSink(uint32_t ssrc,RtpPacketSinkInterface * sink)
```

Комментарий исходника

```
Registers a sink. Multiple SSRCs may be mapped to the same sink, but
each SSRC may only be mapped to one sink. The return value reports
whether the association has been recorded or rejected. Rejection may occur
if the SSRC has already been associated with a sink. The previously added
sink is *not* forgotten.
```

<a id="sym-2003007"></a>

## webrtc::RtpDemuxer::AddSink

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 148 · prototype

```
void webrtc::RtpDemuxer::AddSink(absl::string_view rsid,RtpPacketSinkInterface * sink)
```

Комментарий исходника

```
Registers a sink's association to an RSID. Only one sink may be associated
with a given RSID. Null pointer is not allowed.
```

<a id="sym-2003008"></a>

## webrtc::RtpDemuxer::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 152 · prototype

```
bool webrtc::RtpDemuxer::RemoveSink(const RtpPacketSinkInterface * sink)
```

Комментарий исходника

```
Removes a sink. Return value reports if anything was actually removed.
Null pointer is not allowed.
```

<a id="sym-2003009"></a>

## webrtc::RtpDemuxer::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 156 · prototype

```
bool webrtc::RtpDemuxer::OnRtpPacket(const RtpPacketReceived & packet)
```

Комментарий исходника

```
Demuxes the given packet and forwards it to the chosen sink. Returns true
if the packet was forwarded and false if the packet was dropped.
```

<a id="sym-2003010"></a>

## webrtc::RtpDemuxer::CriteriaWouldConflict

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 161 · prototype

```
bool webrtc::RtpDemuxer::CriteriaWouldConflict(const RtpDemuxerCriteria & criteria) const
```

Комментарий исходника

```
Returns true if adding a sink with the given criteria would cause conflicts
with the existing criteria and should be rejected.
```

<a id="sym-2003011"></a>

## webrtc::RtpDemuxer::ResolveSink

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 167 · prototype

```
RtpPacketSinkInterface * webrtc::RtpDemuxer::ResolveSink(const RtpPacketReceived & packet)
```

Комментарий исходника

```
Runs the demux algorithm on the given packet and returns the sink that
should receive the packet.
Will record any SSRC<->ID associations along the way.
If the packet should be dropped, this method returns null.
```

<a id="sym-2003012"></a>

## webrtc::RtpDemuxer::ResolveSinkByMid

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 170 · prototype

```
RtpPacketSinkInterface * webrtc::RtpDemuxer::ResolveSinkByMid(absl::string_view mid,uint32_t ssrc)
```

Комментарий исходника

```
Used by the ResolveSink algorithm.
```

<a id="sym-2003013"></a>

## webrtc::RtpDemuxer::ResolveSinkByMidRsid

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 172 · prototype

```
RtpPacketSinkInterface * webrtc::RtpDemuxer::ResolveSinkByMidRsid(absl::string_view mid,absl::string_view rsid,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003014"></a>

## webrtc::RtpDemuxer::ResolveSinkByRsid

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 175 · prototype

```
RtpPacketSinkInterface * webrtc::RtpDemuxer::ResolveSinkByRsid(absl::string_view rsid,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003015"></a>

## webrtc::RtpDemuxer::ResolveSinkByPayloadType

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 177 · prototype

```
RtpPacketSinkInterface * webrtc::RtpDemuxer::ResolveSinkByPayloadType(uint8_t payload_type,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003016"></a>

## webrtc::RtpDemuxer::RefreshKnownMids

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 182 · prototype

```
void webrtc::RtpDemuxer::RefreshKnownMids()
```

Комментарий исходника

```
Regenerate the known_mids_ set from information in the sink_by_mid_ and
sink_by_mid_and_rsid_ maps.
```

<a id="sym-2003017"></a>

## webrtc::RtpDemuxer::AddSsrcSinkBinding

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 211 · prototype

```
void webrtc::RtpDemuxer::AddSsrcSinkBinding(uint32_t ssrc,RtpPacketSinkInterface * sink)
```

Комментарий исходника

```
Adds a binding from the SSRC to the given sink.
```

<a id="sym-2003018"></a>

## webrtc::RtpPacketSinkInterface::~RtpPacketSinkInterface

Source/ThirdParty/WebRTC/5414/Include/call/rtp_packet_sink_interface.h, строка 20 · prototype

```
webrtc::RtpPacketSinkInterface::~RtpPacketSinkInterface()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003019"></a>

## webrtc::RtpPacketSinkInterface::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/call/rtp_packet_sink_interface.h, строка 21 · prototype

```
void webrtc::RtpPacketSinkInterface::OnRtpPacket(const RtpPacketReceived & packet)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003020"></a>

## webrtc::RtpPayloadParams::RtpPayloadParams

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 33 · prototype

```
webrtc::RtpPayloadParams::RtpPayloadParams(uint32_t ssrc,const RtpPayloadState * state,const FieldTrialsView & trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003021"></a>

## webrtc::RtpPayloadParams::RtpPayloadParams

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 36 · prototype

```
webrtc::RtpPayloadParams::RtpPayloadParams(const RtpPayloadParams & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003022"></a>

## webrtc::RtpPayloadParams::~RtpPayloadParams

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 37 · prototype

```
webrtc::RtpPayloadParams::~RtpPayloadParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003023"></a>

## webrtc::RtpPayloadParams::GetRtpVideoHeader

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 39 · prototype

```
RTPVideoHeader webrtc::RtpPayloadParams::GetRtpVideoHeader(const EncodedImage & image,const CodecSpecificInfo * codec_specific_info,int64_t shared_frame_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003024"></a>

## webrtc::RtpPayloadParams::GenericStructure

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 45 · prototype

```
absl::optional<FrameDependencyStructure> webrtc::RtpPayloadParams::GenericStructure(const CodecSpecificInfo * codec_specific_info)
```

Комментарий исходника

```
Returns structure that aligns with simulated generic info generated by
`GetRtpVideoHeader` for the `codec_specific_info`
```

<a id="sym-2003025"></a>

## webrtc::RtpPayloadParams::ssrc

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 48 · prototype

```
uint32_t webrtc::RtpPayloadParams::ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003026"></a>

## webrtc::RtpPayloadParams::state

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 50 · prototype

```
RtpPayloadState webrtc::RtpPayloadParams::state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003027"></a>

## webrtc::RtpPayloadParams::SetCodecSpecific

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 53 · prototype

```
void webrtc::RtpPayloadParams::SetCodecSpecific(RTPVideoHeader * rtp_video_header,bool first_frame_in_picture)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003028"></a>

## webrtc::RtpPayloadParams::GenericDescriptorFromFrameInfo

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 55 · prototype

```
RTPVideoHeader::GenericDescriptorInfo webrtc::RtpPayloadParams::GenericDescriptorFromFrameInfo(const GenericFrameInfo & frame_info,int64_t frame_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003029"></a>

## webrtc::RtpPayloadParams::SetGeneric

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 58 · prototype

```
void webrtc::RtpPayloadParams::SetGeneric(const CodecSpecificInfo * codec_specific_info,int64_t frame_id,bool is_keyframe,RTPVideoHeader * rtp_video_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003030"></a>

## webrtc::RtpPayloadParams::Vp8ToGeneric

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 63 · prototype

```
void webrtc::RtpPayloadParams::Vp8ToGeneric(const CodecSpecificInfoVP8 & vp8_info,int64_t shared_frame_id,bool is_keyframe,RTPVideoHeader * rtp_video_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003031"></a>

## webrtc::RtpPayloadParams::Vp9ToGeneric

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 68 · prototype

```
void webrtc::RtpPayloadParams::Vp9ToGeneric(const CodecSpecificInfoVP9 & vp9_info,int64_t shared_frame_id,RTPVideoHeader & rtp_video_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003032"></a>

## webrtc::RtpPayloadParams::H264ToGeneric

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 72 · prototype

```
void webrtc::RtpPayloadParams::H264ToGeneric(const CodecSpecificInfoH264 & h264_info,int64_t shared_frame_id,bool is_keyframe,RTPVideoHeader * rtp_video_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003033"></a>

## webrtc::RtpPayloadParams::GenericToGeneric

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 77 · prototype

```
void webrtc::RtpPayloadParams::GenericToGeneric(int64_t shared_frame_id,bool is_keyframe,RTPVideoHeader * rtp_video_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003034"></a>

## webrtc::RtpPayloadParams::SetDependenciesVp8Deprecated

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 84 · prototype

```
void webrtc::RtpPayloadParams::SetDependenciesVp8Deprecated(const CodecSpecificInfoVP8 & vp8_info,int64_t shared_frame_id,bool is_keyframe,int spatial_index,int temporal_index,bool layer_sync,RTPVideoHeader::GenericDescriptorInfo * generic)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/10242): Delete SetDependenciesVp8Deprecated() and move
the logic in SetDependenciesVp8New() into Vp8ToGeneric() once all hardware
wrappers have been updated.
```

<a id="sym-2003035"></a>

## webrtc::RtpPayloadParams::SetDependenciesVp8New

Source/ThirdParty/WebRTC/5414/Include/call/rtp_payload_params.h, строка 92 · prototype

```
void webrtc::RtpPayloadParams::SetDependenciesVp8New(const CodecSpecificInfoVP8 & vp8_info,int64_t shared_frame_id,bool is_keyframe,bool layer_sync,RTPVideoHeader::GenericDescriptorInfo * generic)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003036"></a>

## webrtc::RtpStreamReceiverController::RtpStreamReceiverController

Source/ThirdParty/WebRTC/5414/Include/call/rtp_stream_receiver_controller.h, строка 30 · prototype

```
webrtc::RtpStreamReceiverController::RtpStreamReceiverController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003037"></a>

## webrtc::RtpStreamReceiverController::CreateReceiver

Source/ThirdParty/WebRTC/5414/Include/call/rtp_stream_receiver_controller.h, строка 34 · prototype

```
std::unique_ptr<RtpStreamReceiverInterface> webrtc::RtpStreamReceiverController::CreateReceiver(uint32_t ssrc,RtpPacketSinkInterface * sink)
```

Комментарий исходника

```
Implements RtpStreamReceiverControllerInterface.
```

<a id="sym-2003038"></a>

## webrtc::RtpStreamReceiverController::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/call/rtp_stream_receiver_controller.h, строка 39 · prototype

```
bool webrtc::RtpStreamReceiverController::OnRtpPacket(const RtpPacketReceived & packet)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/7135): Not yet responsible for parsing.
```

<a id="sym-2003039"></a>

## webrtc::RtpStreamReceiverController::Receiver::Receiver

Source/ThirdParty/WebRTC/5414/Include/call/rtp_stream_receiver_controller.h, строка 44 · prototype

```
webrtc::RtpStreamReceiverController::Receiver::Receiver(RtpStreamReceiverController * controller,uint32_t ssrc,RtpPacketSinkInterface * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003040"></a>

## webrtc::RtpStreamReceiverController::AddSink

Source/ThirdParty/WebRTC/5414/Include/call/rtp_stream_receiver_controller.h, строка 56 · prototype

```
bool webrtc::RtpStreamReceiverController::AddSink(uint32_t ssrc,RtpPacketSinkInterface * sink)
```

Комментарий исходника

```
Thread-safe wrappers for the corresponding RtpDemuxer methods.
```

<a id="sym-2003041"></a>

## webrtc::RtpStreamReceiverController::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/call/rtp_stream_receiver_controller.h, строка 57 · prototype

```
bool webrtc::RtpStreamReceiverController::RemoveSink(const RtpPacketSinkInterface * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003042"></a>

## webrtc::RtpStreamReceiverInterface::~RtpStreamReceiverInterface

Source/ThirdParty/WebRTC/5414/Include/call/rtp_stream_receiver_controller_interface.h, строка 28 · function

```
webrtc::RtpStreamReceiverInterface::~RtpStreamReceiverInterface()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-2003043"></a>

## webrtc::RtpStreamReceiverControllerInterface::~RtpStreamReceiverControllerInterface

Source/ThirdParty/WebRTC/5414/Include/call/rtp_stream_receiver_controller_interface.h, строка 34 · function

```
webrtc::RtpStreamReceiverControllerInterface::~RtpStreamReceiverControllerInterface()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2003044"></a>

## webrtc::RtpStreamReceiverControllerInterface::CreateReceiver

Source/ThirdParty/WebRTC/5414/Include/call/rtp_stream_receiver_controller_interface.h, строка 36 · prototype

```
std::unique_ptr<RtpStreamReceiverInterface> webrtc::RtpStreamReceiverControllerInterface::CreateReceiver(uint32_t ssrc,RtpPacketSinkInterface * sink)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003045"></a>

## webrtc::RtpTransportControllerSend::RtpTransportControllerSend

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 53 · prototype

```
webrtc::RtpTransportControllerSend::RtpTransportControllerSend(Clock * clock,RtcEventLog * event_log,NetworkStatePredictorFactoryInterface * predictor_factory,NetworkControllerFactoryInterface * controller_factory,const BitrateConstraints & bitrate_config,TaskQueueFactory * task_queue_factory,const FieldTrialsView & trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003046"></a>

## webrtc::RtpTransportControllerSend::RtpTransportControllerSend

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 63 · prototype

```
webrtc::RtpTransportControllerSend::RtpTransportControllerSend(const RtpTransportControllerSend &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003047"></a>

## webrtc::RtpTransportControllerSend::operator =

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 64 · prototype

```
RtpTransportControllerSend & webrtc::RtpTransportControllerSend::operator =(const RtpTransportControllerSend &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003048"></a>

## webrtc::RtpTransportControllerSend::CreateRtpVideoSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 68 · prototype

```
RtpVideoSenderInterface * webrtc::RtpTransportControllerSend::CreateRtpVideoSender(const std::map<uint32_t,RtpState> & suspended_ssrcs,const std::map<uint32_t,RtpPayloadState> & states,const RtpConfig & rtp_config,int rtcp_report_interval_ms,Transport * send_transport,const RtpSenderObservers & observers,RtcEventLog * event_log,std::unique_ptr<FecController> fec_controller,const RtpSenderFrameEncryptionConfig & frame_encryption_config,rtc::scoped_refptr<FrameTransformerInterface> frame_transformer)
```

Комментарий исходника

```
TODO(tommi): Change to std::unique_ptr<>.
```

<a id="sym-2003049"></a>

## webrtc::RtpTransportControllerSend::DestroyRtpVideoSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 80 · prototype

```
void webrtc::RtpTransportControllerSend::DestroyRtpVideoSender(RtpVideoSenderInterface * rtp_video_sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003050"></a>

## webrtc::RtpTransportControllerSend::GetWorkerQueue

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 84 · prototype

```
MaybeWorkerThread * webrtc::RtpTransportControllerSend::GetWorkerQueue()
```

Комментарий исходника

```
Implements RtpTransportControllerSendInterface
```

<a id="sym-2003051"></a>

## webrtc::RtpTransportControllerSend::packet_router

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 85 · prototype

```
PacketRouter * webrtc::RtpTransportControllerSend::packet_router()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003052"></a>

## webrtc::RtpTransportControllerSend::network_state_estimate_observer

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 87 · prototype

```
NetworkStateEstimateObserver * webrtc::RtpTransportControllerSend::network_state_estimate_observer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003053"></a>

## webrtc::RtpTransportControllerSend::transport_feedback_observer

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 88 · prototype

```
TransportFeedbackObserver * webrtc::RtpTransportControllerSend::transport_feedback_observer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003054"></a>

## webrtc::RtpTransportControllerSend::packet_sender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 89 · prototype

```
RtpPacketSender * webrtc::RtpTransportControllerSend::packet_sender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003055"></a>

## webrtc::RtpTransportControllerSend::SetAllocatedSendBitrateLimits

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 91 · prototype

```
void webrtc::RtpTransportControllerSend::SetAllocatedSendBitrateLimits(BitrateAllocationLimits limits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003056"></a>

## webrtc::RtpTransportControllerSend::SetPacingFactor

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 93 · prototype

```
void webrtc::RtpTransportControllerSend::SetPacingFactor(float pacing_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003057"></a>

## webrtc::RtpTransportControllerSend::SetQueueTimeLimit

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 94 · prototype

```
void webrtc::RtpTransportControllerSend::SetQueueTimeLimit(int limit_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003058"></a>

## webrtc::RtpTransportControllerSend::GetStreamFeedbackProvider

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 95 · prototype

```
StreamFeedbackProvider * webrtc::RtpTransportControllerSend::GetStreamFeedbackProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003059"></a>

## webrtc::RtpTransportControllerSend::RegisterTargetTransferRateObserver

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 96 · prototype

```
void webrtc::RtpTransportControllerSend::RegisterTargetTransferRateObserver(TargetTransferRateObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003060"></a>

## webrtc::RtpTransportControllerSend::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 98 · prototype

```
void webrtc::RtpTransportControllerSend::OnNetworkRouteChanged(absl::string_view transport_name,const rtc::NetworkRoute & network_route)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003061"></a>

## webrtc::RtpTransportControllerSend::OnNetworkAvailability

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 100 · prototype

```
void webrtc::RtpTransportControllerSend::OnNetworkAvailability(bool network_available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003062"></a>

## webrtc::RtpTransportControllerSend::GetBandwidthObserver

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 101 · prototype

```
RtcpBandwidthObserver * webrtc::RtpTransportControllerSend::GetBandwidthObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003063"></a>

## webrtc::RtpTransportControllerSend::GetPacerQueuingDelayMs

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 102 · prototype

```
int64_t webrtc::RtpTransportControllerSend::GetPacerQueuingDelayMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003064"></a>

## webrtc::RtpTransportControllerSend::GetFirstPacketTime

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 103 · prototype

```
absl::optional<Timestamp> webrtc::RtpTransportControllerSend::GetFirstPacketTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003065"></a>

## webrtc::RtpTransportControllerSend::EnablePeriodicAlrProbing

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 104 · prototype

```
void webrtc::RtpTransportControllerSend::EnablePeriodicAlrProbing(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003066"></a>

## webrtc::RtpTransportControllerSend::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 105 · prototype

```
void webrtc::RtpTransportControllerSend::OnSentPacket(const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003067"></a>

## webrtc::RtpTransportControllerSend::OnReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 106 · prototype

```
void webrtc::RtpTransportControllerSend::OnReceivedPacket(const ReceivedPacket & packet_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003068"></a>

## webrtc::RtpTransportControllerSend::SetSdpBitrateParameters

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 108 · prototype

```
void webrtc::RtpTransportControllerSend::SetSdpBitrateParameters(const BitrateConstraints & constraints)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003069"></a>

## webrtc::RtpTransportControllerSend::SetClientBitratePreferences

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 109 · prototype

```
void webrtc::RtpTransportControllerSend::SetClientBitratePreferences(const BitrateSettings & preferences)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003070"></a>

## webrtc::RtpTransportControllerSend::OnTransportOverheadChanged

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 111 · prototype

```
void webrtc::RtpTransportControllerSend::OnTransportOverheadChanged(size_t transport_overhead_bytes_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003071"></a>

## webrtc::RtpTransportControllerSend::AccountForAudioPacketsInPacedSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 114 · prototype

```
void webrtc::RtpTransportControllerSend::AccountForAudioPacketsInPacedSender(bool account_for_audio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003072"></a>

## webrtc::RtpTransportControllerSend::IncludeOverheadInPacedSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 115 · prototype

```
void webrtc::RtpTransportControllerSend::IncludeOverheadInPacedSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003073"></a>

## webrtc::RtpTransportControllerSend::EnsureStarted

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 116 · prototype

```
void webrtc::RtpTransportControllerSend::EnsureStarted()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003074"></a>

## webrtc::RtpTransportControllerSend::OnReceivedEstimatedBitrate

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 119 · prototype

```
void webrtc::RtpTransportControllerSend::OnReceivedEstimatedBitrate(uint32_t bitrate)
```

Комментарий исходника

```
Implements RtcpBandwidthObserver interface
```

<a id="sym-2003075"></a>

## webrtc::RtpTransportControllerSend::OnReceivedRtcpReceiverReport

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 120 · prototype

```
void webrtc::RtpTransportControllerSend::OnReceivedRtcpReceiverReport(const ReportBlockList & report_blocks,int64_t rtt,int64_t now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003076"></a>

## webrtc::RtpTransportControllerSend::OnAddPacket

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 125 · prototype

```
void webrtc::RtpTransportControllerSend::OnAddPacket(const RtpPacketSendInfo & packet_info)
```

Комментарий исходника

```
Implements TransportFeedbackObserver interface
```

<a id="sym-2003077"></a>

## webrtc::RtpTransportControllerSend::OnTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 126 · prototype

```
void webrtc::RtpTransportControllerSend::OnTransportFeedback(const rtcp::TransportFeedback & feedback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003078"></a>

## webrtc::RtpTransportControllerSend::OnRemoteNetworkEstimate

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 129 · prototype

```
void webrtc::RtpTransportControllerSend::OnRemoteNetworkEstimate(NetworkStateEstimate estimate)
```

Комментарий исходника

```
Implements NetworkStateEstimateObserver interface
```

<a id="sym-2003079"></a>

## webrtc::RtpTransportControllerSend::PacerSettings::PacerSettings

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 133 · prototype

```
webrtc::RtpTransportControllerSend::PacerSettings::PacerSettings(const FieldTrialsView & trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003080"></a>

## webrtc::RtpTransportControllerSend::MaybeCreateControllers

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 139 · prototype

```
void webrtc::RtpTransportControllerSend::MaybeCreateControllers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003081"></a>

## webrtc::RtpTransportControllerSend::UpdateInitialConstraints

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 140 · prototype

```
void webrtc::RtpTransportControllerSend::UpdateInitialConstraints(TargetRateConstraints new_contraints)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003082"></a>

## webrtc::RtpTransportControllerSend::StartProcessPeriodicTasks

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 143 · prototype

```
void webrtc::RtpTransportControllerSend::StartProcessPeriodicTasks()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003083"></a>

## webrtc::RtpTransportControllerSend::UpdateControllerWithTimeInterval

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 144 · prototype

```
void webrtc::RtpTransportControllerSend::UpdateControllerWithTimeInterval()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003084"></a>

## webrtc::RtpTransportControllerSend::ApplyOrLiftRelayCap

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 146 · prototype

```
absl::optional<BitrateConstraints> webrtc::RtpTransportControllerSend::ApplyOrLiftRelayCap(bool is_relayed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003085"></a>

## webrtc::RtpTransportControllerSend::IsRelevantRouteChange

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 147 · prototype

```
bool webrtc::RtpTransportControllerSend::IsRelevantRouteChange(const rtc::NetworkRoute & old_route,const rtc::NetworkRoute & new_route) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003086"></a>

## webrtc::RtpTransportControllerSend::UpdateBitrateConstraints

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 149 · prototype

```
void webrtc::RtpTransportControllerSend::UpdateBitrateConstraints(const BitrateConstraints & updated)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003087"></a>

## webrtc::RtpTransportControllerSend::UpdateStreamsConfig

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 150 · prototype

```
void webrtc::RtpTransportControllerSend::UpdateStreamsConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003088"></a>

## webrtc::RtpTransportControllerSend::OnReceivedRtcpReceiverReportBlocks

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 151 · prototype

```
void webrtc::RtpTransportControllerSend::OnReceivedRtcpReceiverReportBlocks(const ReportBlockList & report_blocks,int64_t now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003089"></a>

## webrtc::RtpTransportControllerSend::PostUpdates

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 154 · prototype

```
void webrtc::RtpTransportControllerSend::PostUpdates(NetworkControlUpdate update)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003090"></a>

## webrtc::RtpTransportControllerSend::UpdateControlState

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 155 · prototype

```
void webrtc::RtpTransportControllerSend::UpdateControlState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003091"></a>

## webrtc::RtpTransportControllerSend::UpdateCongestedState

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 156 · prototype

```
void webrtc::RtpTransportControllerSend::UpdateCongestedState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003092"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 171 · prototype

```
TargetTransferRateObserver * observer_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003093"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 175 · prototype

```
TransportFeedbackAdapter transport_feedback_adapter_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003094"></a>

## webrtc::RtpTransportControllerSend::RTC_PT_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 178 · prototype

```
NetworkControllerFactoryInterface * const controller_factory_override_ webrtc::RtpTransportControllerSend::RTC_PT_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1754)

<a id="sym-2003095"></a>

## webrtc::RtpTransportControllerSend::RTC_PT_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 180 · prototype

```
const std::unique_ptr<NetworkControllerFactoryInterface> controller_factory_fallback_ webrtc::RtpTransportControllerSend::RTC_PT_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1754)

<a id="sym-2003096"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 183 · prototype

```
std::unique_ptr<CongestionControlHandler> control_handler_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003097"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 186 · prototype

```
std::unique_ptr<NetworkControllerInterface> controller_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003098"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 188 · prototype

```
TimeDelta process_interval_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003099"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 191 · prototype

```
std::map<uint32_t,RTCPReportBlock> last_report_blocks_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003100"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 192 · prototype

```
Timestamp last_report_block_time_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003101"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 194 · prototype

```
NetworkControllerConfig initial_config_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003102"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 195 · prototype

```
StreamsConfig streams_config_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003103"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 202 · prototype

```
size_t transport_overhead_bytes_per_packet_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003104"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 203 · prototype

```
bool network_available_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003105"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 204 · prototype

```
RepeatingTaskHandle pacer_queue_update_task_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003106"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 205 · prototype

```
RepeatingTaskHandle controller_task_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003107"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 207 · prototype

```
DataSize congestion_window_size_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003108"></a>

## webrtc::RtpTransportControllerSend::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send.h, строка 208 · prototype

```
bool is_congested_ webrtc::RtpTransportControllerSend::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003109"></a>

## webrtc::RtpTransportControllerSendFactory::Create

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_factory.h, строка 24 · function

```
std::unique_ptr<RtpTransportControllerSendInterface> webrtc::RtpTransportControllerSendFactory::Create(const RtpTransportConfig & config,Clock * clock)
```

AST · строки 24–32

```
27 Вызывает RTC_CHECK(config.trials)
28 Возвращает std::make_unique<RtpTransportControllerSend>( clock, config.event_log, config.network_state_predictor_factory, config.network_controller_factory, config.bitrate_config, config.task_queue_factory, *config.trials)
```

<a id="sym-2003110"></a>

## webrtc::RtpTransportControllerSendFactory::~RtpTransportControllerSendFactory

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_factory.h, строка 34 · function

```
webrtc::RtpTransportControllerSendFactory::~RtpTransportControllerSendFactory()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2003111"></a>

## webrtc::RtpTransportControllerSendFactoryInterface::Create

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_factory_interface.h, строка 23 · prototype

```
std::unique_ptr<RtpTransportControllerSendInterface> webrtc::RtpTransportControllerSendFactoryInterface::Create(const RtpTransportConfig & config,Clock * clock)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003112"></a>

## webrtc::RtpTransportControllerSendFactoryInterface::~RtpTransportControllerSendFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_factory_interface.h, строка 27 · function

```
webrtc::RtpTransportControllerSendFactoryInterface::~RtpTransportControllerSendFactoryInterface()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2003113"></a>

## webrtc::RtpTransportControllerSendInterface::~RtpTransportControllerSendInterface

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 96 · function

```
webrtc::RtpTransportControllerSendInterface::~RtpTransportControllerSendInterface()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-2003114"></a>

## webrtc::RtpTransportControllerSendInterface::GetWorkerQueue

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 99 · prototype

```
MaybeWorkerThread * webrtc::RtpTransportControllerSendInterface::GetWorkerQueue()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003115"></a>

## webrtc::RtpTransportControllerSendInterface::packet_router

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 100 · prototype

```
PacketRouter * webrtc::RtpTransportControllerSendInterface::packet_router()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003116"></a>

## webrtc::RtpTransportControllerSendInterface::CreateRtpVideoSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 102 · prototype

```
RtpVideoSenderInterface * webrtc::RtpTransportControllerSendInterface::CreateRtpVideoSender(const std::map<uint32_t,RtpState> & suspended_ssrcs,const std::map<uint32_t,RtpPayloadState> & states,const RtpConfig & rtp_config,int rtcp_report_interval_ms,Transport * send_transport,const RtpSenderObservers & observers,RtcEventLog * event_log,std::unique_ptr<FecController> fec_controller,const RtpSenderFrameEncryptionConfig & frame_encryption_config,rtc::scoped_refptr<FrameTransformerInterface> frame_transformer)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003117"></a>

## webrtc::RtpTransportControllerSendInterface::DestroyRtpVideoSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 114 · prototype

```
void webrtc::RtpTransportControllerSendInterface::DestroyRtpVideoSender(RtpVideoSenderInterface * rtp_video_sender)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003118"></a>

## webrtc::RtpTransportControllerSendInterface::network_state_estimate_observer

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 117 · prototype

```
NetworkStateEstimateObserver * webrtc::RtpTransportControllerSendInterface::network_state_estimate_observer()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003119"></a>

## webrtc::RtpTransportControllerSendInterface::transport_feedback_observer

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 118 · prototype

```
TransportFeedbackObserver * webrtc::RtpTransportControllerSendInterface::transport_feedback_observer()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003120"></a>

## webrtc::RtpTransportControllerSendInterface::packet_sender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 120 · prototype

```
RtpPacketSender * webrtc::RtpTransportControllerSendInterface::packet_sender()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003121"></a>

## webrtc::RtpTransportControllerSendInterface::SetAllocatedSendBitrateLimits

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 124 · prototype

```
void webrtc::RtpTransportControllerSendInterface::SetAllocatedSendBitrateLimits(BitrateAllocationLimits limits)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003122"></a>

## webrtc::RtpTransportControllerSendInterface::SetPacingFactor

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 127 · prototype

```
void webrtc::RtpTransportControllerSendInterface::SetPacingFactor(float pacing_factor)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003123"></a>

## webrtc::RtpTransportControllerSendInterface::SetQueueTimeLimit

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 128 · prototype

```
void webrtc::RtpTransportControllerSendInterface::SetQueueTimeLimit(int limit_ms)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003124"></a>

## webrtc::RtpTransportControllerSendInterface::GetStreamFeedbackProvider

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 130 · prototype

```
StreamFeedbackProvider * webrtc::RtpTransportControllerSendInterface::GetStreamFeedbackProvider()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003125"></a>

## webrtc::RtpTransportControllerSendInterface::RegisterTargetTransferRateObserver

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 131 · prototype

```
void webrtc::RtpTransportControllerSendInterface::RegisterTargetTransferRateObserver(TargetTransferRateObserver * observer)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003126"></a>

## webrtc::RtpTransportControllerSendInterface::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 133 · prototype

```
void webrtc::RtpTransportControllerSendInterface::OnNetworkRouteChanged(absl::string_view transport_name,const rtc::NetworkRoute & network_route)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003127"></a>

## webrtc::RtpTransportControllerSendInterface::OnNetworkAvailability

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 136 · prototype

```
void webrtc::RtpTransportControllerSendInterface::OnNetworkAvailability(bool network_available)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003128"></a>

## webrtc::RtpTransportControllerSendInterface::GetBandwidthObserver

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 137 · prototype

```
RtcpBandwidthObserver * webrtc::RtpTransportControllerSendInterface::GetBandwidthObserver()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003129"></a>

## webrtc::RtpTransportControllerSendInterface::GetPacerQueuingDelayMs

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 138 · prototype

```
int64_t webrtc::RtpTransportControllerSendInterface::GetPacerQueuingDelayMs() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003130"></a>

## webrtc::RtpTransportControllerSendInterface::GetFirstPacketTime

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 139 · prototype

```
absl::optional<Timestamp> webrtc::RtpTransportControllerSendInterface::GetFirstPacketTime() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003131"></a>

## webrtc::RtpTransportControllerSendInterface::EnablePeriodicAlrProbing

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 140 · prototype

```
void webrtc::RtpTransportControllerSendInterface::EnablePeriodicAlrProbing(bool enable)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003132"></a>

## webrtc::RtpTransportControllerSendInterface::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 146 · prototype

```
void webrtc::RtpTransportControllerSendInterface::OnSentPacket(const rtc::SentPacket & sent_packet)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003133"></a>

## webrtc::RtpTransportControllerSendInterface::OnReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 148 · prototype

```
void webrtc::RtpTransportControllerSendInterface::OnReceivedPacket(const ReceivedPacket & received_packet)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003134"></a>

## webrtc::RtpTransportControllerSendInterface::SetSdpBitrateParameters

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 150 · prototype

```
void webrtc::RtpTransportControllerSendInterface::SetSdpBitrateParameters(const BitrateConstraints & constraints)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003135"></a>

## webrtc::RtpTransportControllerSendInterface::SetClientBitratePreferences

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 152 · prototype

```
void webrtc::RtpTransportControllerSendInterface::SetClientBitratePreferences(const BitrateSettings & preferences)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003136"></a>

## webrtc::RtpTransportControllerSendInterface::OnTransportOverheadChanged

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 155 · prototype

```
void webrtc::RtpTransportControllerSendInterface::OnTransportOverheadChanged(size_t transport_overhead_per_packet)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003137"></a>

## webrtc::RtpTransportControllerSendInterface::AccountForAudioPacketsInPacedSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 158 · prototype

```
void webrtc::RtpTransportControllerSendInterface::AccountForAudioPacketsInPacedSender(bool account_for_audio)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003138"></a>

## webrtc::RtpTransportControllerSendInterface::IncludeOverheadInPacedSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 159 · prototype

```
void webrtc::RtpTransportControllerSendInterface::IncludeOverheadInPacedSender()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003139"></a>

## webrtc::RtpTransportControllerSendInterface::EnsureStarted

Source/ThirdParty/WebRTC/5414/Include/call/rtp_transport_controller_send_interface.h, строка 161 · prototype

```
void webrtc::RtpTransportControllerSendInterface::EnsureStarted()
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003140"></a>

## webrtc::webrtc_internal_rtp_video_sender::RtpStreamSender::RtpStreamSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 53 · prototype

```
webrtc::webrtc_internal_rtp_video_sender::RtpStreamSender::RtpStreamSender(std::unique_ptr<ModuleRtpRtcpImpl2> rtp_rtcp,std::unique_ptr<RTPSenderVideo> sender_video,std::unique_ptr<VideoFecGenerator> fec_generator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003141"></a>

## webrtc::webrtc_internal_rtp_video_sender::RtpStreamSender::~RtpStreamSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 56 · prototype

```
webrtc::webrtc_internal_rtp_video_sender::RtpStreamSender::~RtpStreamSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003142"></a>

## webrtc::webrtc_internal_rtp_video_sender::RtpStreamSender::RtpStreamSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 58 · prototype

```
webrtc::webrtc_internal_rtp_video_sender::RtpStreamSender::RtpStreamSender(RtpStreamSender &&)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003143"></a>

## webrtc::webrtc_internal_rtp_video_sender::RtpStreamSender::operator =

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 59 · prototype

```
RtpStreamSender & webrtc::webrtc_internal_rtp_video_sender::RtpStreamSender::operator =(RtpStreamSender &&)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2003144"></a>

## webrtc::RtpVideoSender::RtpVideoSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 76 · prototype

```
webrtc::RtpVideoSender::RtpVideoSender(Clock * clock,const std::map<uint32_t,RtpState> & suspended_ssrcs,const std::map<uint32_t,RtpPayloadState> & states,const RtpConfig & rtp_config,int rtcp_report_interval_ms,Transport * send_transport,const RtpSenderObservers & observers,RtpTransportControllerSendInterface * transport,RtcEventLog * event_log,RateLimiter * retransmission_limiter,std::unique_ptr<FecController> fec_controller,FrameEncryptorInterface * frame_encryptor,const CryptoOptions & crypto_options,rtc::scoped_refptr<FrameTransformerInterface> frame_transformer,const FieldTrialsView & field_trials,TaskQueueFactory * task_queue_factory)
```

Комментарий исходника

```
Rtp modules are assumed to be sorted in simulcast index order.
```

<a id="sym-2003145"></a>

## webrtc::RtpVideoSender::RtpVideoSender

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 95 · prototype

```
webrtc::RtpVideoSender::RtpVideoSender(const RtpVideoSender &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003146"></a>

## webrtc::RtpVideoSender::operator =

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 96 · prototype

```
RtpVideoSender & webrtc::RtpVideoSender::operator =(const RtpVideoSender &)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003147"></a>

## webrtc::RtpVideoSender::SetActive

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 100 · prototype

```
void webrtc::RtpVideoSender::SetActive(bool active)
```

Комментарий исходника

```
RtpVideoSender will only route packets if being active, all packets will be
dropped otherwise.
```

<a id="sym-2003148"></a>

## webrtc::RtpVideoSender::SetActiveModules

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 103 · prototype

```
void webrtc::RtpVideoSender::SetActiveModules(std::vector<bool> active_modules)
```

Комментарий исходника

```
Sets the sending status of the rtp modules and appropriately sets the
payload router to active if any rtp modules are active.
```

<a id="sym-2003149"></a>

## webrtc::RtpVideoSender::IsActive

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 105 · prototype

```
bool webrtc::RtpVideoSender::IsActive()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003150"></a>

## webrtc::RtpVideoSender::OnNetworkAvailability

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 107 · prototype

```
void webrtc::RtpVideoSender::OnNetworkAvailability(bool network_available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003151"></a>

## webrtc::RtpVideoSender::GetRtpStates

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 109 · prototype

```
std::map<uint32_t,RtpState> webrtc::RtpVideoSender::GetRtpStates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003152"></a>

## webrtc::RtpVideoSender::GetRtpPayloadStates

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 111 · prototype

```
std::map<uint32_t,RtpPayloadState> webrtc::RtpVideoSender::GetRtpPayloadStates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003153"></a>

## webrtc::RtpVideoSender::DeliverRtcp

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 114 · prototype

```
void webrtc::RtpVideoSender::DeliverRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003154"></a>

## webrtc::RtpVideoSender::ProtectionRequest

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 118 · prototype

```
int webrtc::RtpVideoSender::ProtectionRequest(const FecProtectionParams * delta_params,const FecProtectionParams * key_params,uint32_t * sent_video_rate_bps,uint32_t * sent_nack_rate_bps,uint32_t * sent_fec_rate_bps)
```

Комментарий исходника

```
Implements webrtc::VCMProtectionCallback.
```

<a id="sym-2003155"></a>

## webrtc::RtpVideoSender::SetFecAllowed

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 126 · prototype

```
void webrtc::RtpVideoSender::SetFecAllowed(bool fec_allowed)
```

Комментарий исходника

```
Implements FecControllerOverride.
```

<a id="sym-2003156"></a>

## webrtc::RtpVideoSender::OnEncodedImage

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 130 · prototype

```
EncodedImageCallback::Result webrtc::RtpVideoSender::OnEncodedImage(const EncodedImage & encoded_image,const CodecSpecificInfo * codec_specific_info)
```

Комментарий исходника

```
Implements EncodedImageCallback.
Returns 0 if the packet was routed / sent, -1 otherwise.
```

<a id="sym-2003157"></a>

## webrtc::RtpVideoSender::OnBitrateAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 135 · prototype

```
void webrtc::RtpVideoSender::OnBitrateAllocationUpdated(const VideoBitrateAllocation & bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003158"></a>

## webrtc::RtpVideoSender::OnVideoLayersAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 137 · prototype

```
void webrtc::RtpVideoSender::OnVideoLayersAllocationUpdated(const VideoLayersAllocation & layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003159"></a>

## webrtc::RtpVideoSender::OnTransportOverheadChanged

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 139 · prototype

```
void webrtc::RtpVideoSender::OnTransportOverheadChanged(size_t transport_overhead_bytes_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003160"></a>

## webrtc::RtpVideoSender::OnBitrateUpdated

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 141 · prototype

```
void webrtc::RtpVideoSender::OnBitrateUpdated(BitrateAllocationUpdate update,int framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003161"></a>

## webrtc::RtpVideoSender::GetPayloadBitrateBps

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 143 · prototype

```
uint32_t webrtc::RtpVideoSender::GetPayloadBitrateBps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003162"></a>

## webrtc::RtpVideoSender::GetProtectionBitrateBps

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 144 · prototype

```
uint32_t webrtc::RtpVideoSender::GetProtectionBitrateBps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003163"></a>

## webrtc::RtpVideoSender::SetEncodingData

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 145 · prototype

```
void webrtc::RtpVideoSender::SetEncodingData(size_t width,size_t height,size_t num_temporal_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003164"></a>

## webrtc::RtpVideoSender::GetSentRtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 148 · prototype

```
std::vector<RtpSequenceNumberMap::Info> webrtc::RtpVideoSender::GetSentRtpPacketInfos(uint32_t ssrc,rtc::ArrayView<const uint16_t> sequence_numbers) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003165"></a>

## webrtc::RtpVideoSender::OnPacketFeedbackVector

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 154 · prototype

```
void webrtc::RtpVideoSender::OnPacketFeedbackVector(std::vector<StreamPacketInfo> packet_feedback_vector)
```

Комментарий исходника

```
From StreamFeedbackObserver.
```

<a id="sym-2003166"></a>

## webrtc::RtpVideoSender::IsActiveLocked

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 159 · prototype

```
bool webrtc::RtpVideoSender::IsActiveLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003167"></a>

## webrtc::RtpVideoSender::SetActiveModulesLocked

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 160 · prototype

```
void webrtc::RtpVideoSender::SetActiveModulesLocked(std::vector<bool> active_modules)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003168"></a>

## webrtc::RtpVideoSender::UpdateModuleSendingState

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 162 · prototype

```
void webrtc::RtpVideoSender::UpdateModuleSendingState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003169"></a>

## webrtc::RtpVideoSender::ConfigureProtection

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 163 · prototype

```
void webrtc::RtpVideoSender::ConfigureProtection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003170"></a>

## webrtc::RtpVideoSender::ConfigureSsrcs

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 164 · prototype

```
void webrtc::RtpVideoSender::ConfigureSsrcs(const std::map<uint32_t,RtpState> & suspended_ssrcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003171"></a>

## webrtc::RtpVideoSender::NackEnabled

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 165 · prototype

```
bool webrtc::RtpVideoSender::NackEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003172"></a>

## webrtc::RtpVideoSender::GetPacketizationOverheadRate

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 166 · prototype

```
uint32_t webrtc::RtpVideoSender::GetPacketizationOverheadRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003173"></a>

## webrtc::RtpVideoSender::CalculateOverheadRate

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 167 · prototype

```
DataRate webrtc::RtpVideoSender::CalculateOverheadRate(DataRate data_rate,DataSize packet_size,DataSize overhead_per_packet,Frequency framerate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003174"></a>

## webrtc::RtpVideoSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 184 · prototype

```
bool active_ webrtc::RtpVideoSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003175"></a>

## webrtc::RtpVideoSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 185 · prototype

```
bool registered_for_feedback_ webrtc::RtpVideoSender::RTC_GUARDED_BY(transport_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003176"></a>

## webrtc::RtpVideoSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 188 · prototype

```
bool fec_allowed_ webrtc::RtpVideoSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003177"></a>

## webrtc::RtpVideoSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 202 · prototype

```
std::vector<RtpPayloadParams> params_ webrtc::RtpVideoSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003178"></a>

## webrtc::RtpVideoSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 204 · prototype

```
size_t transport_overhead_bytes_per_packet_ webrtc::RtpVideoSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003179"></a>

## webrtc::RtpVideoSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 208 · prototype

```
std::vector<bool> loss_mask_vector_ webrtc::RtpVideoSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003180"></a>

## webrtc::RtpVideoSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender.h, строка 210 · prototype

```
std::vector<FrameCounts> frame_counts_ webrtc::RtpVideoSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003181"></a>

## webrtc::RtpVideoSenderInterface::SetActive

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 36 · prototype

```
void webrtc::RtpVideoSenderInterface::SetActive(bool active)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003182"></a>

## webrtc::RtpVideoSenderInterface::SetActiveModules

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 39 · prototype

```
void webrtc::RtpVideoSenderInterface::SetActiveModules(std::vector<bool> active_modules)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003183"></a>

## webrtc::RtpVideoSenderInterface::IsActive

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 40 · prototype

```
bool webrtc::RtpVideoSenderInterface::IsActive()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003184"></a>

## webrtc::RtpVideoSenderInterface::OnNetworkAvailability

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 42 · prototype

```
void webrtc::RtpVideoSenderInterface::OnNetworkAvailability(bool network_available)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003185"></a>

## webrtc::RtpVideoSenderInterface::GetRtpStates

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 43 · prototype

```
std::map<uint32_t,RtpState> webrtc::RtpVideoSenderInterface::GetRtpStates() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003186"></a>

## webrtc::RtpVideoSenderInterface::GetRtpPayloadStates

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 44 · prototype

```
std::map<uint32_t,RtpPayloadState> webrtc::RtpVideoSenderInterface::GetRtpPayloadStates() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003187"></a>

## webrtc::RtpVideoSenderInterface::DeliverRtcp

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 46 · prototype

```
void webrtc::RtpVideoSenderInterface::DeliverRtcp(const uint8_t * packet,size_t length)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003188"></a>

## webrtc::RtpVideoSenderInterface::OnBitrateAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 48 · prototype

```
void webrtc::RtpVideoSenderInterface::OnBitrateAllocationUpdated(const VideoBitrateAllocation & bitrate)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003189"></a>

## webrtc::RtpVideoSenderInterface::OnVideoLayersAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 50 · prototype

```
void webrtc::RtpVideoSenderInterface::OnVideoLayersAllocationUpdated(const VideoLayersAllocation & allocation)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003190"></a>

## webrtc::RtpVideoSenderInterface::OnBitrateUpdated

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 52 · prototype

```
void webrtc::RtpVideoSenderInterface::OnBitrateUpdated(BitrateAllocationUpdate update,int framerate)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003191"></a>

## webrtc::RtpVideoSenderInterface::OnTransportOverheadChanged

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 54 · prototype

```
void webrtc::RtpVideoSenderInterface::OnTransportOverheadChanged(size_t transport_overhead_bytes_per_packet)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003192"></a>

## webrtc::RtpVideoSenderInterface::GetPayloadBitrateBps

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 56 · prototype

```
uint32_t webrtc::RtpVideoSenderInterface::GetPayloadBitrateBps() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003193"></a>

## webrtc::RtpVideoSenderInterface::GetProtectionBitrateBps

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 57 · prototype

```
uint32_t webrtc::RtpVideoSenderInterface::GetProtectionBitrateBps() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003194"></a>

## webrtc::RtpVideoSenderInterface::SetEncodingData

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 58 · prototype

```
void webrtc::RtpVideoSenderInterface::SetEncodingData(size_t width,size_t height,size_t num_temporal_layers)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003195"></a>

## webrtc::RtpVideoSenderInterface::GetSentRtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 61 · prototype

```
std::vector<RtpSequenceNumberMap::Info> webrtc::RtpVideoSenderInterface::GetSentRtpPacketInfos(uint32_t ssrc,rtc::ArrayView<const uint16_t> sequence_numbers) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003196"></a>

## webrtc::RtpVideoSenderInterface::SetFecAllowed

Source/ThirdParty/WebRTC/5414/Include/call/rtp_video_sender_interface.h, строка 66 · prototype

```
void webrtc::RtpVideoSenderInterface::SetFecAllowed(bool fec_allowed)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003197"></a>

## webrtc::RtxReceiveStream::RtxReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/rtx_receive_stream.h, строка 29 · prototype

```
webrtc::RtxReceiveStream::RtxReceiveStream(RtpPacketSinkInterface * media_sink,std::map<int,int> associated_payload_types,uint32_t media_ssrc,ReceiveStatistics * rtp_receive_statistics=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003198"></a>

## webrtc::RtxReceiveStream::SetAssociatedPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/call/rtx_receive_stream.h, строка 41 · prototype

```
void webrtc::RtxReceiveStream::SetAssociatedPayloadTypes(std::map<int,int> associated_payload_types)
```

Комментарий исходника

```
Update payload types post construction. Must be called from the same
calling context as `OnRtpPacket` is called on.
```

<a id="sym-2003199"></a>

## webrtc::RtxReceiveStream::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/call/rtx_receive_stream.h, строка 44 · prototype

```
void webrtc::RtxReceiveStream::OnRtpPacket(const RtpPacketReceived & packet)
```

Комментарий исходника

```
RtpPacketSinkInterface.
```

<a id="sym-2003200"></a>

## webrtc::SimulatedNetwork::SimulatedNetwork

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 42 · prototype

```
webrtc::SimulatedNetwork::SimulatedNetwork(Config config,uint64_t random_seed=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003201"></a>

## webrtc::SimulatedNetwork::SetConfig

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 52 · prototype

```
void webrtc::SimulatedNetwork::SetConfig(const Config & config)
```

Комментарий исходника

```
Sets a new configuration. This will affect packets that will be sent with
EnqueuePacket but also packets in the network that have not left the
network emulation. Packets that are ready to be retrieved by
DequeueDeliverablePackets are not affected by the new configuration.
TODO(bugs.webrtc.org/14525): Fix SetConfig and make it apply only to the
part of the packet that is currently being sent (instead of applying to
all of it).
```

<a id="sym-2003202"></a>

## webrtc::SimulatedNetwork::UpdateConfig

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 53 · prototype

```
void webrtc::SimulatedNetwork::UpdateConfig(std::function<void (BuiltInNetworkBehaviorConfig *)> config_modifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003203"></a>

## webrtc::SimulatedNetwork::PauseTransmissionUntil

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 55 · prototype

```
void webrtc::SimulatedNetwork::PauseTransmissionUntil(int64_t until_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003204"></a>

## webrtc::SimulatedNetwork::EnqueuePacket

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 58 · prototype

```
bool webrtc::SimulatedNetwork::EnqueuePacket(PacketInFlightInfo packet)
```

Комментарий исходника

```
NetworkBehaviorInterface
```

<a id="sym-2003205"></a>

## webrtc::SimulatedNetwork::DequeueDeliverablePackets

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 59 · prototype

```
std::vector<PacketDeliveryInfo> webrtc::SimulatedNetwork::DequeueDeliverablePackets(int64_t receive_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003206"></a>

## webrtc::SimulatedNetwork::NextDeliveryTimeUs

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 62 · prototype

```
absl::optional<int64_t> webrtc::SimulatedNetwork::NextDeliveryTimeUs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003207"></a>

## webrtc::SimulatedNetwork::UpdateCapacityQueue

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 84 · prototype

```
void webrtc::SimulatedNetwork::UpdateCapacityQueue(ConfigState state,int64_t time_now_us)
```

Комментарий исходника

```
Moves packets from capacity- to delay link.
```

<a id="sym-2003208"></a>

## webrtc::SimulatedNetwork::GetConfigState

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 86 · prototype

```
ConfigState webrtc::SimulatedNetwork::GetConfigState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003209"></a>

## webrtc::SimulatedNetwork::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 104 · prototype

```
std::queue<PacketInfo> capacity_link_ webrtc::SimulatedNetwork::RTC_GUARDED_BY(process_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Models the capacity of the network by rejecting packets if the queue is
full and keeping them in the queue until they are ready to exit (according
to the link capacity, which cannot be violated, e.g. a 1 kbps link will
only be able to deliver 1000 bits per second).

Invariant:
The head of the `capacity_link_` has arrival_time_us correctly set to the
time when the packet is supposed to be delivered (without accounting
potential packet loss or potential extra delay and without accounting for a
new configuration of the network, which requires a re-computation of the
arrival_time_us).
```

<a id="sym-2003210"></a>

## webrtc::SimulatedNetwork::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 109 · prototype

```
std::deque<PacketInfo> delay_link_ webrtc::SimulatedNetwork::RTC_GUARDED_BY(process_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Models the extra delay of the network (see `queue_delay_ms`
and `delay_standard_deviation_ms` in BuiltInNetworkBehaviorConfig), packets
in the `delay_link_` have technically already left the network and don't
use its capacity but they are not delivered yet.
```

<a id="sym-2003211"></a>

## webrtc::SimulatedNetwork::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 114 · prototype

```
absl::optional<int64_t> next_process_time_us_ webrtc::SimulatedNetwork::RTC_GUARDED_BY(process_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003212"></a>

## webrtc::SimulatedNetwork::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 116 · prototype

```
ConfigState config_state_ webrtc::SimulatedNetwork::RTC_GUARDED_BY(config_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003213"></a>

## webrtc::SimulatedNetwork::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/simulated_network.h, строка 118 · prototype

```
Random random_ webrtc::SimulatedNetwork::RTC_GUARDED_BY(process_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2003214"></a>

## webrtc::SimulatedPacketReceiverInterface::SetReceiver

Source/ThirdParty/WebRTC/5414/Include/call/simulated_packet_receiver.h, строка 25 · prototype

```
void webrtc::SimulatedPacketReceiverInterface::SetReceiver(PacketReceiver * receiver)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003215"></a>

## webrtc::SimulatedPacketReceiverInterface::AverageDelay

Source/ThirdParty/WebRTC/5414/Include/call/simulated_packet_receiver.h, строка 28 · prototype

```
int webrtc::SimulatedPacketReceiverInterface::AverageDelay()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003216"></a>

## webrtc::SimulatedPacketReceiverInterface::Process

Source/ThirdParty/WebRTC/5414/Include/call/simulated_packet_receiver.h, строка 32 · prototype

```
void webrtc::SimulatedPacketReceiverInterface::Process()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003217"></a>

## webrtc::SimulatedPacketReceiverInterface::TimeUntilNextProcess

Source/ThirdParty/WebRTC/5414/Include/call/simulated_packet_receiver.h, строка 37 · prototype

```
absl::optional<int64_t> webrtc::SimulatedPacketReceiverInterface::TimeUntilNextProcess()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003218"></a>

## webrtc::Syncable::~Syncable

Source/ThirdParty/WebRTC/5414/Include/call/syncable.h, строка 34 · prototype

```
webrtc::Syncable::~Syncable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003219"></a>

## webrtc::Syncable::id

Source/ThirdParty/WebRTC/5414/Include/call/syncable.h, строка 36 · prototype

```
uint32_t webrtc::Syncable::id() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003220"></a>

## webrtc::Syncable::GetInfo

Source/ThirdParty/WebRTC/5414/Include/call/syncable.h, строка 37 · prototype

```
absl::optional<Info> webrtc::Syncable::GetInfo() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003221"></a>

## webrtc::Syncable::GetPlayoutRtpTimestamp

Source/ThirdParty/WebRTC/5414/Include/call/syncable.h, строка 38 · prototype

```
bool webrtc::Syncable::GetPlayoutRtpTimestamp(uint32_t * rtp_timestamp,int64_t * time_ms) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003222"></a>

## webrtc::Syncable::SetMinimumPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/call/syncable.h, строка 40 · prototype

```
bool webrtc::Syncable::SetMinimumPlayoutDelay(int delay_ms)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003223"></a>

## webrtc::Syncable::SetEstimatedPlayoutNtpTimestampMs

Source/ThirdParty/WebRTC/5414/Include/call/syncable.h, строка 41 · prototype

```
void webrtc::Syncable::SetEstimatedPlayoutNtpTimestampMs(int64_t ntp_timestamp_ms,int64_t time_ms)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003224"></a>

## webrtc::test::MockAudioSendStream::SendAudioData

Source/ThirdParty/WebRTC/5414/Include/call/test/mock_audio_send_stream.h, строка 32 · function

```
void webrtc::test::MockAudioSendStream::SendAudioData(std::unique_ptr<webrtc::AudioFrame> audio_frame)
```

AST · строки 32–34

```
33 Вызывает SendAudioDataForMock(audio_frame.get())
```

<a id="sym-2003225"></a>

## webrtc::LoadWebRTCVersionInRegister

Source/ThirdParty/WebRTC/5414/Include/call/version.h, строка 21 · prototype

```
void webrtc::LoadWebRTCVersionInRegister()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003226"></a>

## webrtc::VideoReceiveStreamInterface::RecordingState::RecordingState

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 46 · prototype

```
webrtc::VideoReceiveStreamInterface::RecordingState::RecordingState()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003227"></a>

## webrtc::VideoReceiveStreamInterface::RecordingState::RecordingState

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 47 · function

```
webrtc::VideoReceiveStreamInterface::RecordingState::RecordingState(std::function<void (const RecordableEncodedFrame &)> callback)
```

AST · строки 47–49

```
49 Инициализирует — : callback(std::move(callback))
49 Пустое тело функции.
```

<a id="sym-2003228"></a>

## webrtc::VideoReceiveStreamInterface::Decoder::Decoder

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 62 · prototype

```
webrtc::VideoReceiveStreamInterface::Decoder::Decoder(SdpVideoFormat video_format,int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003229"></a>

## webrtc::VideoReceiveStreamInterface::Decoder::Decoder

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 63 · prototype

```
webrtc::VideoReceiveStreamInterface::Decoder::Decoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003230"></a>

## webrtc::VideoReceiveStreamInterface::Decoder::Decoder

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 64 · prototype

```
webrtc::VideoReceiveStreamInterface::Decoder::Decoder(const Decoder &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003231"></a>

## webrtc::VideoReceiveStreamInterface::Decoder::~Decoder

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 65 · prototype

```
webrtc::VideoReceiveStreamInterface::Decoder::~Decoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003232"></a>

## webrtc::VideoReceiveStreamInterface::Decoder::operator ==

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 67 · prototype

```
bool webrtc::VideoReceiveStreamInterface::Decoder::operator ==(const Decoder & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003233"></a>

## webrtc::VideoReceiveStreamInterface::Decoder::ToString

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 69 · prototype

```
std::string webrtc::VideoReceiveStreamInterface::Decoder::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003234"></a>

## webrtc::VideoReceiveStreamInterface::Stats::Stats

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 79 · prototype

```
webrtc::VideoReceiveStreamInterface::Stats::Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003235"></a>

## webrtc::VideoReceiveStreamInterface::Stats::~Stats

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 80 · prototype

```
webrtc::VideoReceiveStreamInterface::Stats::~Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003236"></a>

## webrtc::VideoReceiveStreamInterface::Stats::ToString

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 81 · prototype

```
std::string webrtc::VideoReceiveStreamInterface::Stats::ToString(int64_t time_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003237"></a>

## webrtc::VideoReceiveStreamInterface::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 158 · prototype

```
webrtc::VideoReceiveStreamInterface::Config::Config(const Config &)
```

Употребления имени в той же области · [строка 170](symbols-2004.md#sym-2003244)

Комментарий исходника

```
Access to the copy constructor is private to force use of the Copy()
method for those exceptional cases where we do use it.
```

<a id="sym-2003238"></a>

## webrtc::VideoReceiveStreamInterface::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 161 · prototype

```
webrtc::VideoReceiveStreamInterface::Config::Config()
```

Явное объявление · строки 161–161

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003239"></a>

## webrtc::VideoReceiveStreamInterface::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 162 · prototype

```
webrtc::VideoReceiveStreamInterface::Config::Config(Config &&)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 170](symbols-2004.md#sym-2003244)

<a id="sym-2003240"></a>

## webrtc::VideoReceiveStreamInterface::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 163 · prototype

```
webrtc::VideoReceiveStreamInterface::Config::Config(Transport * rtcp_send_transport,VideoDecoderFactory * decoder_factory=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 170](symbols-2004.md#sym-2003244)

<a id="sym-2003241"></a>

## webrtc::VideoReceiveStreamInterface::Config::operator =

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 165 · prototype

```
Config & webrtc::VideoReceiveStreamInterface::Config::operator =(Config &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003242"></a>

## webrtc::VideoReceiveStreamInterface::Config::operator =

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 166 · prototype

```
Config & webrtc::VideoReceiveStreamInterface::Config::operator =(const Config &)
```

Явное объявление · строки 166–166

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003243"></a>

## webrtc::VideoReceiveStreamInterface::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 167 · prototype

```
webrtc::VideoReceiveStreamInterface::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003244"></a>

## webrtc::VideoReceiveStreamInterface::Config::Copy

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 170 · function

```
Config webrtc::VideoReceiveStreamInterface::Config::Copy() const
```

Возвращает результат Config с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает Config(*this)
```

<a id="sym-2003245"></a>

## webrtc::VideoReceiveStreamInterface::Config::ToString

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 172 · prototype

```
std::string webrtc::VideoReceiveStreamInterface::Config::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003246"></a>

## webrtc::VideoReceiveStreamInterface::Config::Rtp::Rtp

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 182 · prototype

```
webrtc::VideoReceiveStreamInterface::Config::Rtp::Rtp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003247"></a>

## webrtc::VideoReceiveStreamInterface::Config::Rtp::Rtp

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 183 · prototype

```
webrtc::VideoReceiveStreamInterface::Config::Rtp::Rtp(const Rtp &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003248"></a>

## webrtc::VideoReceiveStreamInterface::Config::Rtp::~Rtp

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 184 · prototype

```
webrtc::VideoReceiveStreamInterface::Config::Rtp::~Rtp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003249"></a>

## webrtc::VideoReceiveStreamInterface::Config::Rtp::ToString

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 185 · prototype

```
std::string webrtc::VideoReceiveStreamInterface::Config::Rtp::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003250"></a>

## webrtc::VideoReceiveStreamInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 263 · prototype

```
Stats webrtc::VideoReceiveStreamInterface::GetStats() const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003251"></a>

## webrtc::VideoReceiveStreamInterface::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 269 · prototype

```
bool webrtc::VideoReceiveStreamInterface::SetBaseMinimumPlayoutDelayMs(int delay_ms)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003252"></a>

## webrtc::VideoReceiveStreamInterface::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 272 · prototype

```
int webrtc::VideoReceiveStreamInterface::GetBaseMinimumPlayoutDelayMs() const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003253"></a>

## webrtc::VideoReceiveStreamInterface::SetAndGetRecordingState

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 283 · prototype

```
RecordingState webrtc::VideoReceiveStreamInterface::SetAndGetRecordingState(RecordingState state,bool generate_key_frame)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003254"></a>

## webrtc::VideoReceiveStreamInterface::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 287 · prototype

```
void webrtc::VideoReceiveStreamInterface::GenerateKeyFrame()
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003255"></a>

## webrtc::VideoReceiveStreamInterface::SetRtcpMode

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 289 · prototype

```
void webrtc::VideoReceiveStreamInterface::SetRtcpMode(RtcpMode mode)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003256"></a>

## webrtc::VideoReceiveStreamInterface::SetFlexFecProtection

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 296 · prototype

```
void webrtc::VideoReceiveStreamInterface::SetFlexFecProtection(RtpPacketSinkInterface * flexfec_sink)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003257"></a>

## webrtc::VideoReceiveStreamInterface::SetLossNotificationEnabled

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 300 · prototype

```
void webrtc::VideoReceiveStreamInterface::SetLossNotificationEnabled(bool enabled)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003258"></a>

## webrtc::VideoReceiveStreamInterface::SetNackHistory

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 305 · prototype

```
void webrtc::VideoReceiveStreamInterface::SetNackHistory(TimeDelta history)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003259"></a>

## webrtc::VideoReceiveStreamInterface::SetProtectionPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 307 · prototype

```
void webrtc::VideoReceiveStreamInterface::SetProtectionPayloadTypes(int red_payload_type,int ulpfec_payload_type)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003260"></a>

## webrtc::VideoReceiveStreamInterface::SetRtcpXr

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 310 · prototype

```
void webrtc::VideoReceiveStreamInterface::SetRtcpXr(Config::Rtp::RtcpXr rtcp_xr)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003261"></a>

## webrtc::VideoReceiveStreamInterface::SetAssociatedPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 312 · prototype

```
void webrtc::VideoReceiveStreamInterface::SetAssociatedPayloadTypes(std::map<int,int> associated_payload_types)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003262"></a>

## webrtc::VideoReceiveStreamInterface::~VideoReceiveStreamInterface

Source/ThirdParty/WebRTC/5414/Include/call/video_receive_stream.h, строка 316 · function

```
webrtc::VideoReceiveStreamInterface::~VideoReceiveStreamInterface()
```

AST · строки 316–316

```
316 Пустое тело функции.
```

<a id="sym-2003263"></a>

## webrtc::VideoSendStream::StreamStats::StreamStats

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 64 · prototype

```
webrtc::VideoSendStream::StreamStats::StreamStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003264"></a>

## webrtc::VideoSendStream::StreamStats::~StreamStats

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 65 · prototype

```
webrtc::VideoSendStream::StreamStats::~StreamStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003265"></a>

## webrtc::VideoSendStream::StreamStats::ToString

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 67 · prototype

```
std::string webrtc::VideoSendStream::StreamStats::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003266"></a>

## webrtc::VideoSendStream::Stats::Stats

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 98 · prototype

```
webrtc::VideoSendStream::Stats::Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003267"></a>

## webrtc::VideoSendStream::Stats::~Stats

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 99 · prototype

```
webrtc::VideoSendStream::Stats::~Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003268"></a>

## webrtc::VideoSendStream::Stats::ToString

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 100 · prototype

```
std::string webrtc::VideoSendStream::Stats::ToString(int64_t time_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003269"></a>

## webrtc::VideoSendStream::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 149 · prototype

```
webrtc::VideoSendStream::Config::Config()
```

Явное объявление · строки 149–149

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003270"></a>

## webrtc::VideoSendStream::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 150 · prototype

```
webrtc::VideoSendStream::Config::Config(Config &&)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 159](symbols-2004.md#sym-2003275)

<a id="sym-2003271"></a>

## webrtc::VideoSendStream::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 151 · prototype

```
webrtc::VideoSendStream::Config::Config(Transport * send_transport)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 159](symbols-2004.md#sym-2003275)

<a id="sym-2003272"></a>

## webrtc::VideoSendStream::Config::operator =

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 153 · prototype

```
Config & webrtc::VideoSendStream::Config::operator =(Config &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003273"></a>

## webrtc::VideoSendStream::Config::operator =

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 154 · prototype

```
Config & webrtc::VideoSendStream::Config::operator =(const Config &)
```

Явное объявление · строки 154–154

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003274"></a>

## webrtc::VideoSendStream::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 156 · prototype

```
webrtc::VideoSendStream::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003275"></a>

## webrtc::VideoSendStream::Config::Copy

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 159 · function

```
Config webrtc::VideoSendStream::Config::Copy() const
```

Возвращает результат Config с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает Config(*this)
```

<a id="sym-2003276"></a>

## webrtc::VideoSendStream::Config::ToString

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 161 · prototype

```
std::string webrtc::VideoSendStream::Config::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003277"></a>

## webrtc::VideoSendStream::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 208 · prototype

```
webrtc::VideoSendStream::Config::Config(const Config &)
```

Употребления имени в той же области · [строка 159](symbols-2004.md#sym-2003275)

Комментарий исходника

```
Access to the copy constructor is private to force use of the Copy()
method for those exceptional cases where we do use it.
```

<a id="sym-2003278"></a>

## webrtc::VideoSendStream::UpdateActiveSimulcastLayers

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 218 · prototype

```
void webrtc::VideoSendStream::UpdateActiveSimulcastLayers(std::vector<bool> active_layers)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003279"></a>

## webrtc::VideoSendStream::Start

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 222 · prototype

```
void webrtc::VideoSendStream::Start()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003280"></a>

## webrtc::VideoSendStream::Stop

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 225 · prototype

```
void webrtc::VideoSendStream::Stop()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003281"></a>

## webrtc::VideoSendStream::started

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 234 · prototype

```
bool webrtc::VideoSendStream::started()
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003282"></a>

## webrtc::VideoSendStream::AddAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 241 · prototype

```
void webrtc::VideoSendStream::AddAdaptationResource(rtc::scoped_refptr<Resource> resource)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003283"></a>

## webrtc::VideoSendStream::GetAdaptationResources

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 243 · prototype

```
std::vector<rtc::scoped_refptr<Resource>> webrtc::VideoSendStream::GetAdaptationResources()
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003284"></a>

## webrtc::VideoSendStream::SetSource

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 245 · prototype

```
void webrtc::VideoSendStream::SetSource(rtc::VideoSourceInterface<webrtc::VideoFrame> * source,const DegradationPreference & degradation_preference)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003285"></a>

## webrtc::VideoSendStream::ReconfigureVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 252 · prototype

```
void webrtc::VideoSendStream::ReconfigureVideoEncoder(VideoEncoderConfig config)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003286"></a>

## webrtc::VideoSendStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 254 · prototype

```
Stats webrtc::VideoSendStream::GetStats()
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003287"></a>

## webrtc::VideoSendStream::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 256 · prototype

```
void webrtc::VideoSendStream::GenerateKeyFrame(const std::vector<std::string> & rids)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003288"></a>

## webrtc::VideoSendStream::~VideoSendStream

Source/ThirdParty/WebRTC/5414/Include/call/video_send_stream.h, строка 259 · function

```
webrtc::VideoSendStream::~VideoSendStream()
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-2003289"></a>

## webrtc::AudioConverter::Create

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 30 · prototype

```
std::unique_ptr<AudioConverter> webrtc::AudioConverter::Create(size_t src_channels,size_t src_frames,size_t dst_channels,size_t dst_frames)
```

Комментарий исходника

```
Returns a new AudioConverter, which will use the supplied format for its
lifetime. Caller is responsible for the memory.
```

<a id="sym-2003290"></a>

## webrtc::AudioConverter::~AudioConverter

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 34 · function

```
webrtc::AudioConverter::~AudioConverter()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2003291"></a>

## webrtc::AudioConverter::AudioConverter

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 36 · prototype

```
webrtc::AudioConverter::AudioConverter(const AudioConverter &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003292"></a>

## webrtc::AudioConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 37 · prototype

```
AudioConverter & webrtc::AudioConverter::operator =(const AudioConverter &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003293"></a>

## webrtc::AudioConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 43 · prototype

```
void webrtc::AudioConverter::Convert(const float * const * src,size_t src_size,float * const * dst,size_t dst_capacity)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003294"></a>

## webrtc::AudioConverter::src_channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 48 · function

```
size_t webrtc::AudioConverter::src_channels() const
```

AST · строки 48–48

```
48 Возвращает src_channels_
```

<a id="sym-2003295"></a>

## webrtc::AudioConverter::src_frames

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 49 · function

```
size_t webrtc::AudioConverter::src_frames() const
```

AST · строки 49–49

```
49 Возвращает src_frames_
```

<a id="sym-2003296"></a>

## webrtc::AudioConverter::dst_channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 50 · function

```
size_t webrtc::AudioConverter::dst_channels() const
```

AST · строки 50–50

```
50 Возвращает dst_channels_
```

<a id="sym-2003297"></a>

## webrtc::AudioConverter::dst_frames

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 51 · function

```
size_t webrtc::AudioConverter::dst_frames() const
```

AST · строки 51–51

```
51 Возвращает dst_frames_
```

<a id="sym-2003298"></a>

## webrtc::AudioConverter::AudioConverter

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 54 · prototype

```
webrtc::AudioConverter::AudioConverter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003299"></a>

## webrtc::AudioConverter::AudioConverter

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 55 · prototype

```
webrtc::AudioConverter::AudioConverter(size_t src_channels,size_t src_frames,size_t dst_channels,size_t dst_frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003300"></a>

## webrtc::AudioConverter::CheckSizes

Source/ThirdParty/WebRTC/5414/Include/common_audio/audio_converter.h, строка 61 · prototype

```
void webrtc::AudioConverter::CheckSizes(size_t src_size,size_t dst_capacity) const
```

Комментарий исходника

```
Helper to RTC_CHECK that inputs are correctly sized.
```

<a id="sym-2003301"></a>

## webrtc::ChannelBuffer::ChannelBuffer

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 45 · function

```
webrtc::ChannelBuffer::ChannelBuffer(size_t num_frames,size_t num_channels,size_t num_bands=1)
```

AST · строки 45–78

```
46 Инициализирует — : data_(new T[num_frames * num_channels]()), channels_(new T*[num_channels * num_bands]), bands_(new T*[num_channels * num_bands]), num_frames_(num_frames), num_frames_per_band_(num_frames / num_bands), num_allocated_channels_(num_channels), num_channels_(num_channels), num_bands_(num_bands), bands_view_(num_allocated_channels_, std::vector<rtc::ArrayView<T>>(num_bands_)), channels_view_( num_bands_, std::vector<rtc::ArrayView<T>>(num_allocated_channels_))
60 Объявляет — auto* bands_view = const_cast<std::vector<std::vector<rtc::ArrayView<T>>>*>(&bands_view_);
62 Объявляет — auto* channels_view = const_cast<std::vector<std::vector<rtc::ArrayView<T>>>*>( &channels_view_);
66 Цикл — for (size_t ch = 0; ch < num_allocated_channels_; ++ch)
67   Цикл — for (size_t band = 0; band < num_bands_; ++band)
68     Записывает в (*channels_view)[band][ch] значение rtc::ArrayView<T>( &data_[ch * num_frames_ + band * num_frames_per_band_], num_frames_per_band_)
71     Записывает в (*bands_view)[ch][band] значение channels_view_[band][ch]
72     Записывает в channels_[band * num_allocated_channels_ + ch] значение channels_view_[band][ch].data()
74     Записывает в bands_[ch * num_bands_ + band] значение channels_[band * num_allocated_channels_ + ch]
```

<a id="sym-2003302"></a>

## webrtc::ChannelBuffer::channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 93 · function

```
const T * const * webrtc::ChannelBuffer::channels(size_t band=0) const
```

AST · строки 93–96

```
94 Вызывает RTC_DCHECK_LT(band, num_bands_)
95 Возвращает &channels_[band * num_allocated_channels_]
```

<a id="sym-2003303"></a>

## webrtc::ChannelBuffer::channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 97 · function

```
T * const * webrtc::ChannelBuffer::channels(size_t band=0)
```

AST · строки 97–100

```
98 Объявляет — const ChannelBuffer<T>* t = this;
99 Возвращает const_cast<T* const*>(t->channels(band))
```

<a id="sym-2003304"></a>

## webrtc::ChannelBuffer::channels_view

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 101 · function

```
rtc::ArrayView<const rtc::ArrayView<T>> webrtc::ChannelBuffer::channels_view(size_t band=0)
```

Возвращает результат индексирования channels_view_ значением band. Проверка допустимости индекса внутри оператора [] зависит от типа channels_view_.

AST · строки 101–103

```
102 Возвращает channels_view_[band]
```

<a id="sym-2003305"></a>

## webrtc::ChannelBuffer::channels_view

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 104 · function

```
rtc::ArrayView<const rtc::ArrayView<T>> webrtc::ChannelBuffer::channels_view(size_t band=0) const
```

Возвращает результат индексирования channels_view_ значением band. Проверка допустимости индекса внутри оператора [] зависит от типа channels_view_.

AST · строки 104–106

```
105 Возвращает channels_view_[band]
```

<a id="sym-2003306"></a>

## webrtc::ChannelBuffer::bands

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 115 · function

```
const T * const * webrtc::ChannelBuffer::bands(size_t channel) const
```

AST · строки 115–119

```
116 Вызывает RTC_DCHECK_LT(channel, num_channels_)
117 Вызывает RTC_DCHECK_GE(channel, 0)
118 Возвращает &bands_[channel * num_bands_]
```

<a id="sym-2003307"></a>

## webrtc::ChannelBuffer::bands

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 120 · function

```
T * const * webrtc::ChannelBuffer::bands(size_t channel)
```

AST · строки 120–123

```
121 Объявляет — const ChannelBuffer<T>* t = this;
122 Возвращает const_cast<T* const*>(t->bands(channel))
```

<a id="sym-2003308"></a>

## webrtc::ChannelBuffer::bands_view

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 125 · function

```
rtc::ArrayView<const rtc::ArrayView<T>> webrtc::ChannelBuffer::bands_view(size_t channel)
```

Возвращает результат индексирования bands_view_ значением channel. Проверка допустимости индекса внутри оператора [] зависит от типа bands_view_.

AST · строки 125–127

```
126 Возвращает bands_view_[channel]
```

<a id="sym-2003309"></a>

## webrtc::ChannelBuffer::bands_view

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 128 · function

```
rtc::ArrayView<const rtc::ArrayView<T>> webrtc::ChannelBuffer::bands_view(size_t channel) const
```

Возвращает результат индексирования bands_view_ значением channel. Проверка допустимости индекса внутри оператора [] зависит от типа bands_view_.

AST · строки 128–130

```
129 Возвращает bands_view_[channel]
```

<a id="sym-2003310"></a>

## webrtc::ChannelBuffer::Slice

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 134 · function

```
const T * const * webrtc::ChannelBuffer::Slice(T ** slice,size_t start_frame) const
```

AST · строки 134–139

```
135 Вызывает RTC_DCHECK_LT(start_frame, num_frames_)
136 Цикл — for (size_t i = 0; i < num_channels_; ++i)
137   Записывает в slice[i] значение &channels_[i][start_frame]
138 Возвращает slice
```

<a id="sym-2003311"></a>

## webrtc::ChannelBuffer::Slice

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 140 · function

```
T ** webrtc::ChannelBuffer::Slice(T ** slice,size_t start_frame)
```

AST · строки 140–143

```
141 Объявляет — const ChannelBuffer<T>* t = this;
142 Возвращает const_cast<T**>(t->Slice(slice, start_frame))
```

<a id="sym-2003312"></a>

## webrtc::ChannelBuffer::num_frames

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 145 · function

```
size_t webrtc::ChannelBuffer::num_frames() const
```

AST · строки 145–145

```
145 Возвращает num_frames_
```

<a id="sym-2003313"></a>

## webrtc::ChannelBuffer::num_frames_per_band

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 146 · function

```
size_t webrtc::ChannelBuffer::num_frames_per_band() const
```

AST · строки 146–146

```
146 Возвращает num_frames_per_band_
```

<a id="sym-2003314"></a>

## webrtc::ChannelBuffer::num_channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 147 · function

```
size_t webrtc::ChannelBuffer::num_channels() const
```

AST · строки 147–147

```
147 Возвращает num_channels_
```

<a id="sym-2003315"></a>

## webrtc::ChannelBuffer::num_bands

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 148 · function

```
size_t webrtc::ChannelBuffer::num_bands() const
```

AST · строки 148–148

```
148 Возвращает num_bands_
```

<a id="sym-2003316"></a>

## webrtc::ChannelBuffer::size

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 149 · function

```
size_t webrtc::ChannelBuffer::size() const
```

AST · строки 149–149

```
149 Возвращает num_frames_ * num_allocated_channels_
```

<a id="sym-2003317"></a>

## webrtc::ChannelBuffer::set_num_channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 151 · function

```
void webrtc::ChannelBuffer::set_num_channels(size_t num_channels)
```

AST · строки 151–154

```
152 Вызывает RTC_DCHECK_LE(num_channels, num_allocated_channels_)
153 Записывает в num_channels_ значение num_channels
```

<a id="sym-2003318"></a>

## webrtc::ChannelBuffer::SetDataForTesting

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 156 · function

```
void webrtc::ChannelBuffer::SetDataForTesting(const T * data,size_t size)
```

AST · строки 156–159

```
157 Вызывает RTC_CHECK_EQ(size, this->size())
158 Вызывает memcpy(data_.get(), data, size * sizeof(*data))
```

<a id="sym-2003319"></a>

## webrtc::IFChannelBuffer::IFChannelBuffer

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 184 · prototype

```
webrtc::IFChannelBuffer::IFChannelBuffer(size_t num_frames,size_t num_channels,size_t num_bands=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003320"></a>

## webrtc::IFChannelBuffer::~IFChannelBuffer

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 185 · prototype

```
webrtc::IFChannelBuffer::~IFChannelBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003321"></a>

## webrtc::IFChannelBuffer::ibuf

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 187 · prototype

```
ChannelBuffer<int16_t> * webrtc::IFChannelBuffer::ibuf()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003322"></a>

## webrtc::IFChannelBuffer::fbuf

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 188 · prototype

```
ChannelBuffer<float> * webrtc::IFChannelBuffer::fbuf()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003323"></a>

## webrtc::IFChannelBuffer::ibuf_const

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 189 · prototype

```
const ChannelBuffer<int16_t> * webrtc::IFChannelBuffer::ibuf_const() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003324"></a>

## webrtc::IFChannelBuffer::fbuf_const

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 190 · prototype

```
const ChannelBuffer<float> * webrtc::IFChannelBuffer::fbuf_const() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003325"></a>

## webrtc::IFChannelBuffer::num_frames

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 192 · function

```
size_t webrtc::IFChannelBuffer::num_frames() const
```

Возвращает результат ibuf_.num_frames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает ibuf_.num_frames()
```

<a id="sym-2003326"></a>

## webrtc::IFChannelBuffer::num_frames_per_band

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 193 · function

```
size_t webrtc::IFChannelBuffer::num_frames_per_band() const
```

Возвращает результат ibuf_.num_frames_per_band без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает ibuf_.num_frames_per_band()
```

<a id="sym-2003327"></a>

## webrtc::IFChannelBuffer::num_channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 194 · function

```
size_t webrtc::IFChannelBuffer::num_channels() const
```

AST · строки 194–196

```
195 Возвращает ivalid_ ? ibuf_.num_channels() : fbuf_.num_channels()
```

<a id="sym-2003328"></a>

## webrtc::IFChannelBuffer::set_num_channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 197 · function

```
void webrtc::IFChannelBuffer::set_num_channels(size_t num_channels)
```

AST · строки 197–200

```
198 Вызывает ibuf_.set_num_channels(num_channels)
199 Вызывает fbuf_.set_num_channels(num_channels)
```

<a id="sym-2003329"></a>

## webrtc::IFChannelBuffer::num_bands

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 201 · function

```
size_t webrtc::IFChannelBuffer::num_bands() const
```

Возвращает результат ibuf_.num_bands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает ibuf_.num_bands()
```

<a id="sym-2003330"></a>

## webrtc::IFChannelBuffer::RefreshF

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 204 · prototype

```
void webrtc::IFChannelBuffer::RefreshF() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003331"></a>

## webrtc::IFChannelBuffer::RefreshI

Source/ThirdParty/WebRTC/5414/Include/common_audio/channel_buffer.h, строка 205 · prototype

```
void webrtc::IFChannelBuffer::RefreshI() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003332"></a>

## webrtc::FIRFilter::~FIRFilter

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter.h, строка 21 · function

```
webrtc::FIRFilter::~FIRFilter()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-2003333"></a>

## webrtc::FIRFilter::Filter

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter.h, строка 25 · prototype

```
void webrtc::FIRFilter::Filter(const float * in,size_t length,float * out)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003334"></a>

## webrtc::FIRFilterAVX2::FIRFilterAVX2

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter_avx2.h, строка 25 · prototype

```
webrtc::FIRFilterAVX2::FIRFilterAVX2(const float * coefficients,size_t coefficients_length,size_t max_input_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003335"></a>

## webrtc::FIRFilterAVX2::Filter

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter_avx2.h, строка 30 · prototype

```
void webrtc::FIRFilterAVX2::Filter(const float * in,size_t length,float * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003336"></a>

## webrtc::FIRFilterC::FIRFilterC

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter_c.h, строка 24 · prototype

```
webrtc::FIRFilterC::FIRFilterC(const float * coefficients,size_t coefficients_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003337"></a>

## webrtc::FIRFilterC::Filter

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter_c.h, строка 27 · prototype

```
void webrtc::FIRFilterC::Filter(const float * in,size_t length,float * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003338"></a>

## webrtc::CreateFirFilter

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter_factory.h, строка 26 · prototype

```
FIRFilter * webrtc::CreateFirFilter(const float * coefficients,size_t coefficients_length,size_t max_input_length)
```

Комментарий исходника

```
Creates a filter with the given coefficients. All initial state values will
be zeros.
The length of the chunks fed to the filter should never be greater than
`max_input_length`. This is needed because, when vectorizing it is
necessary to concatenate the input after the state, and resizing this array
dynamically is expensive.
```

<a id="sym-2003339"></a>

## webrtc::FIRFilterNEON::FIRFilterNEON

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter_neon.h, строка 23 · prototype

```
webrtc::FIRFilterNEON::FIRFilterNEON(const float * coefficients,size_t coefficients_length,size_t max_input_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003340"></a>

## webrtc::FIRFilterNEON::Filter

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter_neon.h, строка 28 · prototype

```
void webrtc::FIRFilterNEON::Filter(const float * in,size_t length,float * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003341"></a>

## webrtc::FIRFilterSSE2::FIRFilterSSE2

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter_sse.h, строка 25 · prototype

```
webrtc::FIRFilterSSE2::FIRFilterSSE2(const float * coefficients,size_t coefficients_length,size_t max_input_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003342"></a>

## webrtc::FIRFilterSSE2::Filter

Source/ThirdParty/WebRTC/5414/Include/common_audio/fir_filter_sse.h, строка 30 · prototype

```
void webrtc::FIRFilterSSE2::Filter(const float * in,size_t length,float * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003343"></a>

## webrtc::S16ToFloat

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 35 · function

```
float webrtc::S16ToFloat(int16_t v)
```

AST · строки 35–38

```
36 Объявляет — constexpr float kScaling = 1.f / 32768.f;
37 Возвращает v * kScaling
```

<a id="sym-2003344"></a>

## webrtc::FloatS16ToS16

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 40 · function

```
int16_t webrtc::FloatS16ToS16(float v)
```

AST · строки 40–44

```
41 Записывает в v значение std::min(v, 32767.f)
42 Записывает в v значение std::max(v, -32768.f)
43 Возвращает static_cast<int16_t>(v + std::copysign(0.5f, v))
```

<a id="sym-2003345"></a>

## webrtc::FloatToS16

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 46 · function

```
int16_t webrtc::FloatToS16(float v)
```

AST · строки 46–51

```
47 Обновляет v операцией *= с 32768.f
48 Записывает в v значение std::min(v, 32767.f)
49 Записывает в v значение std::max(v, -32768.f)
50 Возвращает static_cast<int16_t>(v + std::copysign(0.5f, v))
```

<a id="sym-2003346"></a>

## webrtc::FloatToFloatS16

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 53 · function

```
float webrtc::FloatToFloatS16(float v)
```

AST · строки 53–57

```
54 Записывает в v значение std::min(v, 1.f)
55 Записывает в v значение std::max(v, -1.f)
56 Возвращает v * 32768.f
```

<a id="sym-2003347"></a>

## webrtc::FloatS16ToFloat

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 59 · function

```
float webrtc::FloatS16ToFloat(float v)
```

AST · строки 59–64

```
60 Записывает в v значение std::min(v, 32768.f)
61 Записывает в v значение std::max(v, -32768.f)
62 Объявляет — constexpr float kScaling = 1.f / 32768.f;
63 Возвращает v * kScaling
```

<a id="sym-2003348"></a>

## webrtc::FloatToS16

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 66 · prototype

```
void webrtc::FloatToS16(const float * src,size_t size,int16_t * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003349"></a>

## webrtc::S16ToFloat

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 67 · prototype

```
void webrtc::S16ToFloat(const int16_t * src,size_t size,float * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003350"></a>

## webrtc::S16ToFloatS16

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 68 · prototype

```
void webrtc::S16ToFloatS16(const int16_t * src,size_t size,float * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003351"></a>

## webrtc::FloatS16ToS16

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 69 · prototype

```
void webrtc::FloatS16ToS16(const float * src,size_t size,int16_t * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003352"></a>

## webrtc::FloatToFloatS16

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 70 · prototype

```
void webrtc::FloatToFloatS16(const float * src,size_t size,float * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003353"></a>

## webrtc::FloatS16ToFloat

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 71 · prototype

```
void webrtc::FloatS16ToFloat(const float * src,size_t size,float * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003354"></a>

## webrtc::DbToRatio

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 73 · function

```
float webrtc::DbToRatio(float v)
```

Возвращает результат std::pow с аргументами 10.0f, v / 20.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–75

```
74 Возвращает std::pow(10.0f, v / 20.0f)
```

<a id="sym-2003355"></a>

## webrtc::DbfsToFloatS16

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 77 · function

```
float webrtc::DbfsToFloatS16(float v)
```

AST · строки 77–80

```
78 Объявляет — static constexpr float kMaximumAbsFloatS16 = -limits_int16::min();
79 Возвращает DbToRatio(v) * kMaximumAbsFloatS16
```

<a id="sym-2003356"></a>

## webrtc::FloatS16ToDbfs

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 82 · function

```
float webrtc::FloatS16ToDbfs(float v)
```

AST · строки 82–92

```
83 Вызывает RTC_DCHECK_GE(v, 0)
86 Объявляет — static constexpr float kMinDbfs = -90.30899869919436f;
87 Если (v <= 1.0f)
88   Возвращает kMinDbfs
91 Возвращает 20.0f * std::log10(v) + kMinDbfs
```

<a id="sym-2003357"></a>

## webrtc::CopyAudioIfNeeded

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 98 · function

```
void webrtc::CopyAudioIfNeeded(const T * const * src,int num_frames,int num_channels,T * const * dest)
```

AST · строки 98–107

```
102 Цикл — for (int i = 0; i < num_channels; ++i)
103   Если (src[i] != dest[i])
104     Вызывает std::copy(src[i], src[i] + num_frames, dest[i])
```

<a id="sym-2003358"></a>

## webrtc::Deinterleave

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 114 · function

```
void webrtc::Deinterleave(const T * interleaved,size_t samples_per_channel,size_t num_channels,T * const * deinterleaved)
```

AST · строки 114–126

```
118 Цикл — for (size_t i = 0; i < num_channels; ++i)
119   Объявляет — T* channel = deinterleaved[i];
120   Объявляет — size_t interleaved_idx = i;
121   Цикл — for (size_t j = 0; j < samples_per_channel; ++j)
122     Записывает в channel[j] значение interleaved[interleaved_idx]
123     Обновляет interleaved_idx операцией += с num_channels
```

<a id="sym-2003359"></a>

## webrtc::Interleave

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 132 · function

```
void webrtc::Interleave(const T * const * deinterleaved,size_t samples_per_channel,size_t num_channels,T * interleaved)
```

AST · строки 132–144

```
136 Цикл — for (size_t i = 0; i < num_channels; ++i)
137   Объявляет — const T* channel = deinterleaved[i];
138   Объявляет — size_t interleaved_idx = i;
139   Цикл — for (size_t j = 0; j < samples_per_channel; ++j)
140     Записывает в interleaved[interleaved_idx] значение channel[j]
141     Обновляет interleaved_idx операцией += с num_channels
```

<a id="sym-2003360"></a>

## webrtc::UpmixMonoToInterleaved

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 150 · function

```
void webrtc::UpmixMonoToInterleaved(const T * mono,int num_frames,int num_channels,T * interleaved)
```

AST · строки 150–160

```
154 Объявляет — int interleaved_idx = 0;
155 Цикл — for (int i = 0; i < num_frames; ++i)
156   Цикл — for (int j = 0; j < num_channels; ++j)
157     Записывает в interleaved[interleaved_idx++] значение mono[i]
```

<a id="sym-2003361"></a>

## webrtc::DownmixToMono

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 163 · function

```
void webrtc::DownmixToMono(const T * const * input_channels,size_t num_frames,int num_channels,T * out)
```

AST · строки 163–174

```
167 Цикл — for (size_t i = 0; i < num_frames; ++i)
168   Объявляет — Intermediate value = input_channels[0][i];
169   Цикл — for (int j = 1; j < num_channels; ++j)
170     Обновляет value операцией += с input_channels[j][i]
172   Записывает в out[i] значение value / num_channels
```

<a id="sym-2003362"></a>

## webrtc::DownmixInterleavedToMonoImpl

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 179 · function

```
void webrtc::DownmixInterleavedToMonoImpl(const T * interleaved,size_t num_frames,int num_channels,T * deinterleaved)
```

AST · строки 179–198

```
183 Вызывает RTC_DCHECK_GT(num_channels, 0)
184 Вызывает RTC_DCHECK_GT(num_frames, 0)
186 Объявляет — const T* const end = interleaved + num_frames * num_channels;
188 Цикл с условием — while (interleaved < end)
189   Объявляет — const T* const frame_end = interleaved + num_channels;
191   Объявляет — Intermediate value = *interleaved++;
192   Цикл с условием — while (interleaved < frame_end)
193     Обновляет value операцией += с *interleaved++
196   Записывает в *deinterleaved++ значение value / num_channels
```

<a id="sym-2003363"></a>

## webrtc::DownmixInterleavedToMono

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 201 · prototype

```
void webrtc::DownmixInterleavedToMono(const T * interleaved,size_t num_frames,int num_channels,T * deinterleaved)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003364"></a>

## webrtc::DownmixInterleavedToMono

Source/ThirdParty/WebRTC/5414/Include/common_audio/include/audio_util.h, строка 207 · prototype

```
void webrtc::DownmixInterleavedToMono(const int16_t * interleaved,size_t num_frames,int num_channels,int16_t * deinterleaved)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003365"></a>

## webrtc::RealFourier::Create

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier.h, строка 39 · prototype

```
std::unique_ptr<RealFourier> webrtc::RealFourier::Create(int fft_order)
```

Комментарий исходника

```
Construct a wrapper instance for the given input order, which must be
between 1 and kMaxFftOrder, inclusively.
```

<a id="sym-2003366"></a>

## webrtc::RealFourier::~RealFourier

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier.h, строка 40 · function

```
webrtc::RealFourier::~RealFourier()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-2003367"></a>

## webrtc::RealFourier::FftOrder

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier.h, строка 44 · prototype

```
int webrtc::RealFourier::FftOrder(size_t length)
```

Комментарий исходника

```
Helper to compute the smallest FFT order (a power of 2) which will contain
the given input length.
```

<a id="sym-2003368"></a>

## webrtc::RealFourier::FftLength

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier.h, строка 47 · prototype

```
size_t webrtc::RealFourier::FftLength(int order)
```

Комментарий исходника

```
Helper to compute the input length from the FFT order.
```

<a id="sym-2003369"></a>

## webrtc::RealFourier::ComplexLength

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier.h, строка 51 · prototype

```
size_t webrtc::RealFourier::ComplexLength(int order)
```

Комментарий исходника

```
Helper to compute the exact length, in complex floats, of the transform
output (i.e. |2^order / 2 + 1|).
```

<a id="sym-2003370"></a>

## webrtc::RealFourier::AllocRealBuffer

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier.h, строка 57 · prototype

```
fft_real_scoper webrtc::RealFourier::AllocRealBuffer(int count)
```

Комментарий исходника

```
Buffer allocation helpers. The buffers are large enough to hold `count`
floats/complexes and suitably aligned for use by the implementation.
The returned scopers are set up with proper deleters; the caller owns
the allocated memory.
```

<a id="sym-2003371"></a>

## webrtc::RealFourier::AllocCplxBuffer

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier.h, строка 58 · prototype

```
fft_cplx_scoper webrtc::RealFourier::AllocCplxBuffer(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003372"></a>

## webrtc::RealFourier::Forward

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier.h, строка 65 · prototype

```
void webrtc::RealFourier::Forward(const float * src,std::complex<float> * dest) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003373"></a>

## webrtc::RealFourier::Inverse

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier.h, строка 69 · prototype

```
void webrtc::RealFourier::Inverse(const std::complex<float> * src,float * dest) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003374"></a>

## webrtc::RealFourier::order

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier.h, строка 71 · prototype

```
int webrtc::RealFourier::order() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003375"></a>

## webrtc::RealFourierOoura::RealFourierOoura

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier_ooura.h, строка 25 · prototype

```
webrtc::RealFourierOoura::RealFourierOoura(int fft_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003376"></a>

## webrtc::RealFourierOoura::Forward

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier_ooura.h, строка 28 · prototype

```
void webrtc::RealFourierOoura::Forward(const float * src,std::complex<float> * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003377"></a>

## webrtc::RealFourierOoura::Inverse

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier_ooura.h, строка 29 · prototype

```
void webrtc::RealFourierOoura::Inverse(const std::complex<float> * src,float * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003378"></a>

## webrtc::RealFourierOoura::order

Source/ThirdParty/WebRTC/5414/Include/common_audio/real_fourier_ooura.h, строка 31 · prototype

```
int webrtc::RealFourierOoura::order() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003379"></a>

## webrtc::PushResampler::PushResampler

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/push_resampler.h, строка 26 · prototype

```
webrtc::PushResampler::PushResampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003380"></a>

## webrtc::PushResampler::~PushResampler

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/push_resampler.h, строка 27 · prototype

```
webrtc::PushResampler::~PushResampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003381"></a>

## webrtc::PushResampler::InitializeIfNeeded

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/push_resampler.h, строка 31 · prototype

```
int webrtc::PushResampler::InitializeIfNeeded(int src_sample_rate_hz,int dst_sample_rate_hz,size_t num_channels)
```

Комментарий исходника

```
Must be called whenever the parameters change. Free to be called at any
time as it is a no-op if parameters have not changed since the last call.
```

<a id="sym-2003382"></a>

## webrtc::PushResampler::Resample

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/push_resampler.h, строка 37 · prototype

```
int webrtc::PushResampler::Resample(const T * src,size_t src_length,T * dst,size_t dst_capacity)
```

Комментарий исходника

```
Returns the total number of samples provided in destination (e.g. 32 kHz,
2 channel audio gives 640 samples).
```

<a id="sym-2003383"></a>

## webrtc::Resampler::Resampler

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/resampler.h, строка 26 · prototype

```
webrtc::Resampler::Resampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003384"></a>

## webrtc::Resampler::Resampler

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/resampler.h, строка 27 · prototype

```
webrtc::Resampler::Resampler(int inFreq,int outFreq,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003385"></a>

## webrtc::Resampler::~Resampler

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/resampler.h, строка 28 · prototype

```
webrtc::Resampler::~Resampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003386"></a>

## webrtc::Resampler::Reset

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/resampler.h, строка 31 · prototype

```
int webrtc::Resampler::Reset(int inFreq,int outFreq,size_t num_channels)
```

Комментарий исходника

```
Reset all states
```

<a id="sym-2003387"></a>

## webrtc::Resampler::ResetIfNeeded

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/resampler.h, строка 34 · prototype

```
int webrtc::Resampler::ResetIfNeeded(int inFreq,int outFreq,size_t num_channels)
```

Комментарий исходника

```
Reset all states if any parameter has changed
```

<a id="sym-2003388"></a>

## webrtc::Resampler::Push

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/resampler.h, строка 37 · prototype

```
int webrtc::Resampler::Push(const int16_t * samplesIn,size_t lengthIn,int16_t * samplesOut,size_t maxLen,size_t & outLen)
```

Комментарий исходника

```
Resample samplesIn to samplesOut.
```

<a id="sym-2003389"></a>

## webrtc::Resampler::ComputeResamplerMode

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/include/resampler.h, строка 70 · prototype

```
int webrtc::Resampler::ComputeResamplerMode(int in_freq_hz,int out_freq_hz,ResamplerMode * mode)
```

Комментарий исходника

```
Computes the resampler mode for a given sampling frequency pair.
Returns -1 for unsupported frequency pairs.
```

<a id="sym-2003390"></a>

## webrtc::PushSincResampler::PushSincResampler

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/push_sinc_resampler.h, строка 32 · prototype

```
webrtc::PushSincResampler::PushSincResampler(size_t source_frames,size_t destination_frames)
```

Комментарий исходника

```
Provide the size of the source and destination blocks in samples. These
must correspond to the same time duration (typically 10 ms) as the sample
ratio is inferred from them.
```

<a id="sym-2003391"></a>

## webrtc::PushSincResampler::PushSincResampler

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/push_sinc_resampler.h, строка 35 · prototype

```
webrtc::PushSincResampler::PushSincResampler(const PushSincResampler &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003392"></a>

## webrtc::PushSincResampler::operator =

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/push_sinc_resampler.h, строка 36 · prototype

```
PushSincResampler & webrtc::PushSincResampler::operator =(const PushSincResampler &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003393"></a>

## webrtc::PushSincResampler::Resample

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/push_sinc_resampler.h, строка 43 · prototype

```
size_t webrtc::PushSincResampler::Resample(const int16_t * source,size_t source_frames,int16_t * destination,size_t destination_capacity)
```

Комментарий исходника

```
Perform the resampling. `source_frames` must always equal the
`source_frames` provided at construction. `destination_capacity` must be
at least as large as `destination_frames`. Returns the number of samples
provided in destination (for convenience, since this will always be equal
to `destination_frames`).
```

<a id="sym-2003394"></a>

## webrtc::PushSincResampler::Resample

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/push_sinc_resampler.h, строка 47 · prototype

```
size_t webrtc::PushSincResampler::Resample(const float * source,size_t source_frames,float * destination,size_t destination_capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003395"></a>

## webrtc::PushSincResampler::AlgorithmicDelaySeconds

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/push_sinc_resampler.h, строка 54 · function

```
float webrtc::PushSincResampler::AlgorithmicDelaySeconds(int source_rate_hz)
```

AST · строки 54–56

```
55 Возвращает 1.f / source_rate_hz * SincResampler::kKernelSize / 2
```

<a id="sym-2003396"></a>

## webrtc::PushSincResampler::Run

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/push_sinc_resampler.h, строка 60 · prototype

```
void webrtc::PushSincResampler::Run(size_t frames,float * destination)
```

Комментарий исходника

```
Implements SincResamplerCallback.
```

<a id="sym-2003397"></a>

## webrtc::PushSincResampler::get_resampler_for_testing

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/push_sinc_resampler.h, строка 64 · function

```
SincResampler * webrtc::PushSincResampler::get_resampler_for_testing()
```

Возвращает результат resampler_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает resampler_.get()
```

<a id="sym-2003398"></a>

## webrtc::SincResamplerCallback::~SincResamplerCallback

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 32 · function

```
webrtc::SincResamplerCallback::~SincResamplerCallback()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-2003399"></a>

## webrtc::SincResamplerCallback::Run

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 33 · prototype

```
void webrtc::SincResamplerCallback::Run(size_t frames,float * destination)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003400"></a>

## webrtc::SincResampler::SincResampler

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 61 · prototype

```
webrtc::SincResampler::SincResampler(double io_sample_rate_ratio,size_t request_frames,SincResamplerCallback * read_cb)
```

Комментарий исходника

```
Constructs a SincResampler with the specified `read_cb`, which is used to
acquire audio data for resampling.  `io_sample_rate_ratio` is the ratio
of input / output sample rates.  `request_frames` controls the size in
frames of the buffer requested by each `read_cb` call.  The value must be
greater than kKernelSize.  Specify kDefaultRequestSize if there are no
request size constraints.
```

<a id="sym-2003401"></a>

## webrtc::SincResampler::~SincResampler

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 64 · prototype

```
webrtc::SincResampler::~SincResampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003402"></a>

## webrtc::SincResampler::SincResampler

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 66 · prototype

```
webrtc::SincResampler::SincResampler(const SincResampler &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003403"></a>

## webrtc::SincResampler::operator =

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 67 · prototype

```
SincResampler & webrtc::SincResampler::operator =(const SincResampler &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003404"></a>

## webrtc::SincResampler::Resample

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 70 · prototype

```
void webrtc::SincResampler::Resample(size_t frames,float * destination)
```

Комментарий исходника

```
Resample `frames` of data from `read_cb_` into `destination`.
```

<a id="sym-2003405"></a>

## webrtc::SincResampler::ChunkSize

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 74 · prototype

```
size_t webrtc::SincResampler::ChunkSize() const
```

Комментарий исходника

```
The maximum size in frames that guarantees Resample() will only make a
single call to `read_cb_` for more data.
```

<a id="sym-2003406"></a>

## webrtc::SincResampler::request_frames

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 76 · function

```
size_t webrtc::SincResampler::request_frames() const
```

AST · строки 76–76

```
76 Возвращает request_frames_
```

<a id="sym-2003407"></a>

## webrtc::SincResampler::Flush

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 80 · prototype

```
void webrtc::SincResampler::Flush()
```

Комментарий исходника

```
Flush all buffered data and reset internal indices.  Not thread safe, do
not call while Resample() is in progress.
```

<a id="sym-2003408"></a>

## webrtc::SincResampler::SetRatio

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 88 · prototype

```
void webrtc::SincResampler::SetRatio(double io_sample_rate_ratio)
```

Комментарий исходника

```
Update `io_sample_rate_ratio_`.  SetRatio() will cause a reconstruction of
the kernels used for resampling.  Not thread safe, do not call while
Resample() is in progress.

TODO(ajm): Use this in PushSincResampler rather than reconstructing
SincResampler.  We would also need a way to update `request_frames_`.
```

<a id="sym-2003409"></a>

## webrtc::SincResampler::get_kernel_for_testing

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 90 · function

```
float * webrtc::SincResampler::get_kernel_for_testing()
```

Возвращает результат kernel_storage_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает kernel_storage_.get()
```

<a id="sym-2003410"></a>

## webrtc::SincResampler::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 93 · prototype

```
webrtc::SincResampler::FRIEND_TEST_ALL_PREFIXES(SincResamplerTest,Convolve)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2003411"></a>

## webrtc::SincResampler::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 94 · prototype

```
webrtc::SincResampler::FRIEND_TEST_ALL_PREFIXES(SincResamplerTest,ConvolveBenchmark)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2003412"></a>

## webrtc::SincResampler::InitializeKernel

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 96 · prototype

```
void webrtc::SincResampler::InitializeKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003413"></a>

## webrtc::SincResampler::UpdateRegions

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 97 · prototype

```
void webrtc::SincResampler::UpdateRegions(bool second_load)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003414"></a>

## webrtc::SincResampler::InitializeCPUSpecificFeatures

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 103 · prototype

```
void webrtc::SincResampler::InitializeCPUSpecificFeatures()
```

Комментарий исходника

```
Selects runtime specific CPU features like SSE.  Must be called before
using SincResampler.
TODO(ajm): Currently managed by the class internally. See the note with
`convolve_proc_` below.
```

<a id="sym-2003415"></a>

## webrtc::SincResampler::Convolve_C

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 108 · prototype

```
float webrtc::SincResampler::Convolve_C(const float * input_ptr,const float * k1,const float * k2,double kernel_interpolation_factor)
```

Комментарий исходника

```
Compute convolution of `k1` and `k2` over `input_ptr`, resultant sums are
linearly interpolated using `kernel_interpolation_factor`.  On x86 and ARM
the underlying implementation is chosen at run time.
```

<a id="sym-2003416"></a>

## webrtc::SincResampler::Convolve_SSE

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 113 · prototype

```
float webrtc::SincResampler::Convolve_SSE(const float * input_ptr,const float * k1,const float * k2,double kernel_interpolation_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003417"></a>

## webrtc::SincResampler::Convolve_AVX2

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 117 · prototype

```
float webrtc::SincResampler::Convolve_AVX2(const float * input_ptr,const float * k1,const float * k2,double kernel_interpolation_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003418"></a>

## webrtc::SincResampler::Convolve_NEON

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinc_resampler.h, строка 122 · prototype

```
float webrtc::SincResampler::Convolve_NEON(const float * input_ptr,const float * k1,const float * k2,double kernel_interpolation_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003419"></a>

## webrtc::SinusoidalLinearChirpSource::SinusoidalLinearChirpSource

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinusoidal_linear_chirp_source.h, строка 28 · prototype

```
webrtc::SinusoidalLinearChirpSource::SinusoidalLinearChirpSource(int sample_rate,size_t samples,double max_frequency,double delay_samples)
```

Комментарий исходника

```
`delay_samples` can be used to insert a fractional sample delay into the
source.  It will produce zeros until non-negative time is reached.
```

<a id="sym-2003420"></a>

## webrtc::SinusoidalLinearChirpSource::~SinusoidalLinearChirpSource

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinusoidal_linear_chirp_source.h, строка 33 · function

```
webrtc::SinusoidalLinearChirpSource::~SinusoidalLinearChirpSource()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-2003421"></a>

## webrtc::SinusoidalLinearChirpSource::SinusoidalLinearChirpSource

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinusoidal_linear_chirp_source.h, строка 35 · prototype

```
webrtc::SinusoidalLinearChirpSource::SinusoidalLinearChirpSource(const SinusoidalLinearChirpSource &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003422"></a>

## webrtc::SinusoidalLinearChirpSource::operator =

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinusoidal_linear_chirp_source.h, строка 36 · prototype

```
SinusoidalLinearChirpSource & webrtc::SinusoidalLinearChirpSource::operator =(const SinusoidalLinearChirpSource &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003423"></a>

## webrtc::SinusoidalLinearChirpSource::Run

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinusoidal_linear_chirp_source.h, строка 39 · prototype

```
void webrtc::SinusoidalLinearChirpSource::Run(size_t frames,float * destination)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003424"></a>

## webrtc::SinusoidalLinearChirpSource::Frequency

Source/ThirdParty/WebRTC/5414/Include/common_audio/resampler/sinusoidal_linear_chirp_source.h, строка 41 · prototype

```
double webrtc::SinusoidalLinearChirpSource::Frequency(size_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003425"></a>

## WebRtc_CreateBuffer

Source/ThirdParty/WebRTC/5414/Include/common_audio/ring_buffer.h, строка 37 · prototype

```
RingBuffer * WebRtc_CreateBuffer(size_t element_count,size_t element_size)
```

Комментарий исходника

```
Creates and initializes the buffer. Returns null on failure.
```

<a id="sym-2003426"></a>

## WebRtc_InitBuffer

Source/ThirdParty/WebRTC/5414/Include/common_audio/ring_buffer.h, строка 38 · prototype

```
void WebRtc_InitBuffer(RingBuffer * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003427"></a>

## WebRtc_FreeBuffer

Source/ThirdParty/WebRTC/5414/Include/common_audio/ring_buffer.h, строка 39 · prototype

```
void WebRtc_FreeBuffer(void * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003428"></a>

## WebRtc_ReadBuffer

Source/ThirdParty/WebRTC/5414/Include/common_audio/ring_buffer.h, строка 52 · prototype

```
size_t WebRtc_ReadBuffer(RingBuffer * handle,void ** data_ptr,void * data,size_t element_count)
```

Комментарий исходника

```
Reads data from the buffer. Returns the number of elements that were read.
The `data_ptr` will point to the address where the read data is located.
If no data can be read, `data_ptr` is set to `NULL`. If all data can be read
without buffer wrap around then `data_ptr` will point to the location in the
buffer. Otherwise, the data will be copied to `data` (memory allocation done
by the user) and `data_ptr` points to the address of `data`. `data_ptr` is
only guaranteed to be valid until the next call to WebRtc_WriteBuffer().

To force a copying to `data`, pass a null `data_ptr`.

Returns number of elements read.
```

<a id="sym-2003429"></a>

## WebRtc_WriteBuffer

Source/ThirdParty/WebRTC/5414/Include/common_audio/ring_buffer.h, строка 58 · prototype

```
size_t WebRtc_WriteBuffer(RingBuffer * handle,const void * data,size_t element_count)
```

Комментарий исходника

```
Writes `data` to buffer and returns the number of elements written.
```

<a id="sym-2003430"></a>

## WebRtc_MoveReadPtr

Source/ThirdParty/WebRTC/5414/Include/common_audio/ring_buffer.h, строка 67 · prototype

```
int WebRtc_MoveReadPtr(RingBuffer * handle,int element_count)
```

Комментарий исходника

```
Moves the buffer read position and returns the number of elements moved.
Positive `element_count` moves the read position towards the write position,
that is, flushing the buffer. Negative `element_count` moves the read
position away from the the write position, that is, stuffing the buffer.
Returns number of elements moved.
```

<a id="sym-2003431"></a>

## WebRtc_available_read

Source/ThirdParty/WebRTC/5414/Include/common_audio/ring_buffer.h, строка 70 · prototype

```
size_t WebRtc_available_read(const RingBuffer * handle)
```

Комментарий исходника

```
Returns number of available elements to read.
```

<a id="sym-2003432"></a>

## WebRtc_available_write

Source/ThirdParty/WebRTC/5414/Include/common_audio/ring_buffer.h, строка 73 · prototype

```
size_t WebRtc_available_write(const RingBuffer * handle)
```

Комментарий исходника

```
Returns number of available elements for write.
```

<a id="sym-2003433"></a>

## WebRtcSpl_DotProductWithScale

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/dot_product_with_scale.h, строка 32 · prototype

```
int32_t WebRtcSpl_DotProductWithScale(const int16_t * vector1,const int16_t * vector2,size_t length,int scaling)
```

Комментарий исходника

```
Calculates the dot product between two (int16_t) vectors.

Input:
- vector1       : Vector 1
- vector2       : Vector 2
- vector_length : Number of samples used in the dot product
- scaling       : The number of right bit shifts to apply on each term
during calculation to avoid overflow, i.e., the
output will be in Q(-`scaling`)

Return value         : The dot product in Q(-scaling)
```

<a id="sym-2003434"></a>

## WebRtcSpl_CreateRealFFT

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/real_fft.h, строка 26 · prototype

```
struct:RealFFT * WebRtcSpl_CreateRealFFT(int order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003435"></a>

## WebRtcSpl_FreeRealFFT

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/real_fft.h, строка 27 · prototype

```
void WebRtcSpl_FreeRealFFT(struct RealFFT * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003436"></a>

## WebRtcSpl_RealForwardFFT

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/real_fft.h, строка 60 · prototype

```
int WebRtcSpl_RealForwardFFT(struct RealFFT * self,const int16_t * real_data_in,int16_t * complex_data_out)
```

Комментарий исходника

```
Compute an FFT for a real-valued signal of length of 2^order,
where 1 < order <= MAX_FFT_ORDER. Transform length is determined by the
specification structure, which must be initialized prior to calling the FFT
function with WebRtcSpl_CreateRealFFT().
The relationship between the input and output sequences can
be expressed in terms of the DFT, i.e.:
x[n] = (2^(-scalefactor)/N)  . SUM[k=0,...,N-1] X[k].e^(jnk.2.pi/N)
n=0,1,2,...N-1
N=2^order.
The conjugate-symmetric output sequence is represented using a CCS vector,
which is of length N+2, and is organized as follows:
Index:      0  1  2  3  4  5   . . .   N-2       N-1       N       N+1
Component:  R0 0  R1 I1 R2 I2  . . .   R[N/2-1]  I[N/2-1]  R[N/2]  0
where R[n] and I[n], respectively, denote the real and imaginary components
for FFT bin 'n'. Bins  are numbered from 0 to N/2, where N is the FFT length.
Bin index 0 corresponds to the DC component, and bin index N/2 corresponds to
the foldover frequency.

Input Arguments:
self - pointer to preallocated and initialized FFT specification structure.
real_data_in - the input signal. For an ARM Neon platform, it must be
aligned on a 32-byte boundary.

Output Arguments:
complex_data_out - the output complex signal with (2^order + 2) 16-bit
elements. For an ARM Neon platform, it must be different
from real_data_in, and aligned on a 32-byte boundary.

Return Value:
0  - FFT calculation is successful.
-1 - Error with bad arguments (null pointers).
```

<a id="sym-2003437"></a>

## WebRtcSpl_RealInverseFFT

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/real_fft.h, строка 88 · prototype

```
int WebRtcSpl_RealInverseFFT(struct RealFFT * self,const int16_t * complex_data_in,int16_t * real_data_out)
```

Комментарий исходника

```
Compute the inverse FFT for a conjugate-symmetric input sequence of length of
2^order, where 1 < order <= MAX_FFT_ORDER. Transform length is determined by
the specification structure, which must be initialized prior to calling the
FFT function with WebRtcSpl_CreateRealFFT().
For a transform of length M, the input sequence is represented using a packed
CCS vector of length M+2, which is explained in the comments for
WebRtcSpl_RealForwardFFTC above.

Input Arguments:
self - pointer to preallocated and initialized FFT specification structure.
complex_data_in - the input complex signal with (2^order + 2) 16-bit
elements. For an ARM Neon platform, it must be aligned on
a 32-byte boundary.

Output Arguments:
real_data_out - the output real signal. For an ARM Neon platform, it must
be different to complex_data_in, and aligned on a 32-byte
boundary.

Return Value:
0 or a positive number - a value that the elements in the `real_data_out`
should be shifted left with in order to get
correct physical values.
-1 - Error with bad arguments (null pointers).
```

<a id="sym-2003438"></a>

## WebRtcSpl_GetScalingSquare

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 103 · prototype

```
int16_t WebRtcSpl_GetScalingSquare(int16_t * in_vector,size_t in_vector_length,size_t times)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003439"></a>

## WebRtcSpl_MemSetW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 109 · prototype

```
void WebRtcSpl_MemSetW16(int16_t * vector,int16_t set_value,size_t vector_length)
```

Комментарий исходника

```
Copy and set operations. Implementation in copy_set_operations.c.
Descriptions at bottom of file.
```

<a id="sym-2003440"></a>

## WebRtcSpl_MemSetW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 112 · prototype

```
void WebRtcSpl_MemSetW32(int32_t * vector,int32_t set_value,size_t vector_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003441"></a>

## WebRtcSpl_MemCpyReversedOrder

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 115 · prototype

```
void WebRtcSpl_MemCpyReversedOrder(int16_t * out_vector,int16_t * in_vector,size_t vector_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003442"></a>

## WebRtcSpl_CopyFromEndW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 118 · prototype

```
void WebRtcSpl_CopyFromEndW16(const int16_t * in_vector,size_t in_vector_length,size_t samples,int16_t * out_vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003443"></a>

## WebRtcSpl_ZerosArrayW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 122 · prototype

```
void WebRtcSpl_ZerosArrayW16(int16_t * vector,size_t vector_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003444"></a>

## WebRtcSpl_ZerosArrayW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 123 · prototype

```
void WebRtcSpl_ZerosArrayW32(int32_t * vector,size_t vector_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003445"></a>

## WebRtcSpl_MaxAbsValueW16C

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 138 · prototype

```
int16_t WebRtcSpl_MaxAbsValueW16C(const int16_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003446"></a>

## WebRtcSpl_MaxAbsValueW16Neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 140 · prototype

```
int16_t WebRtcSpl_MaxAbsValueW16Neon(const int16_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003447"></a>

## WebRtcSpl_MaxAbsValueW16_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 143 · prototype

```
int16_t WebRtcSpl_MaxAbsValueW16_mips(const int16_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003448"></a>

## WebRtcSpl_MaxAbsValueW32C

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 155 · prototype

```
int32_t WebRtcSpl_MaxAbsValueW32C(const int32_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003449"></a>

## WebRtcSpl_MaxAbsValueW32Neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 157 · prototype

```
int32_t WebRtcSpl_MaxAbsValueW32Neon(const int32_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003450"></a>

## WebRtcSpl_MaxAbsValueW32_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 160 · prototype

```
int32_t WebRtcSpl_MaxAbsValueW32_mips(const int32_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003451"></a>

## WebRtcSpl_MaxValueW16C

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 172 · prototype

```
int16_t WebRtcSpl_MaxValueW16C(const int16_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003452"></a>

## WebRtcSpl_MaxValueW16Neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 174 · prototype

```
int16_t WebRtcSpl_MaxValueW16Neon(const int16_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003453"></a>

## WebRtcSpl_MaxValueW16_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 177 · prototype

```
int16_t WebRtcSpl_MaxValueW16_mips(const int16_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003454"></a>

## WebRtcSpl_MaxValueW32C

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 189 · prototype

```
int32_t WebRtcSpl_MaxValueW32C(const int32_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003455"></a>

## WebRtcSpl_MaxValueW32Neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 191 · prototype

```
int32_t WebRtcSpl_MaxValueW32Neon(const int32_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003456"></a>

## WebRtcSpl_MaxValueW32_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 194 · prototype

```
int32_t WebRtcSpl_MaxValueW32_mips(const int32_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003457"></a>

## WebRtcSpl_MinValueW16C

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 206 · prototype

```
int16_t WebRtcSpl_MinValueW16C(const int16_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003458"></a>

## WebRtcSpl_MinValueW16Neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 208 · prototype

```
int16_t WebRtcSpl_MinValueW16Neon(const int16_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003459"></a>

## WebRtcSpl_MinValueW16_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 211 · prototype

```
int16_t WebRtcSpl_MinValueW16_mips(const int16_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003460"></a>

## WebRtcSpl_MinValueW32C

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 223 · prototype

```
int32_t WebRtcSpl_MinValueW32C(const int32_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003461"></a>

## WebRtcSpl_MinValueW32Neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 225 · prototype

```
int32_t WebRtcSpl_MinValueW32Neon(const int32_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003462"></a>

## WebRtcSpl_MinValueW32_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 228 · prototype

```
int32_t WebRtcSpl_MinValueW32_mips(const int32_t * vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003463"></a>

## WebRtcSpl_MinMaxW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 239 · prototype

```
void WebRtcSpl_MinMaxW16(const int16_t * vector,size_t length,int16_t * min_val,int16_t * max_val)
```

Комментарий исходника

```
Returns both the minimum and maximum values of a 16-bit vector.

Input:
- vector : 16-bit input vector.
- length : Number of samples in vector.
Ouput:
- max_val : Maximum sample value in `vector`.
- min_val : Minimum sample value in `vector`.
```

<a id="sym-2003464"></a>

## WebRtcSpl_MinMaxW16Neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 244 · prototype

```
void WebRtcSpl_MinMaxW16Neon(const int16_t * vector,size_t length,int16_t * min_val,int16_t * max_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003465"></a>

## WebRtcSpl_MaxAbsIndexW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 260 · prototype

```
size_t WebRtcSpl_MaxAbsIndexW16(const int16_t * vector,size_t length)
```

Комментарий исходника

```
Returns the vector index to the largest absolute value of a 16-bit vector.

Input:
- vector : 16-bit input vector.
- length : Number of samples in vector.

Return value  : Index to the maximum absolute value in vector.
If there are multiple equal maxima, return the index of the
first. -32768 will always have precedence over 32767 (despite
-32768 presenting an int16 absolute value of 32767).
```

<a id="sym-2003466"></a>

## WebRtcSpl_MaxAbsElementW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 271 · prototype

```
int16_t WebRtcSpl_MaxAbsElementW16(const int16_t * vector,size_t length)
```

Комментарий исходника

```
Returns the element with the largest absolute value of a 16-bit vector. Note
that this function can return a negative value.

Input:
- vector : 16-bit input vector.
- length : Number of samples in vector.

Return value  : The element with the largest absolute value. Note that this
may be a negative value.
```

<a id="sym-2003467"></a>

## WebRtcSpl_MaxIndexW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 281 · prototype

```
size_t WebRtcSpl_MaxIndexW16(const int16_t * vector,size_t length)
```

Комментарий исходника

```
Returns the vector index to the maximum sample value of a 16-bit vector.

Input:
- vector : 16-bit input vector.
- length : Number of samples in vector.

Return value  : Index to the maximum value in vector (if multiple
indexes have the maximum, return the first).
```

<a id="sym-2003468"></a>

## WebRtcSpl_MaxIndexW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 291 · prototype

```
size_t WebRtcSpl_MaxIndexW32(const int32_t * vector,size_t length)
```

Комментарий исходника

```
Returns the vector index to the maximum sample value of a 32-bit vector.

Input:
- vector : 32-bit input vector.
- length : Number of samples in vector.

Return value  : Index to the maximum value in vector (if multiple
indexes have the maximum, return the first).
```

<a id="sym-2003469"></a>

## WebRtcSpl_MinIndexW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 301 · prototype

```
size_t WebRtcSpl_MinIndexW16(const int16_t * vector,size_t length)
```

Комментарий исходника

```
Returns the vector index to the minimum sample value of a 16-bit vector.

Input:
- vector : 16-bit input vector.
- length : Number of samples in vector.

Return value  : Index to the mimimum value in vector  (if multiple
indexes have the minimum, return the first).
```

<a id="sym-2003470"></a>

## WebRtcSpl_MinIndexW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 311 · prototype

```
size_t WebRtcSpl_MinIndexW32(const int32_t * vector,size_t length)
```

Комментарий исходника

```
Returns the vector index to the minimum sample value of a 32-bit vector.

Input:
- vector : 32-bit input vector.
- length : Number of samples in vector.

Return value  : Index to the mimimum value in vector  (if multiple
indexes have the minimum, return the first).
```

<a id="sym-2003471"></a>

## WebRtcSpl_VectorBitShiftW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 317 · prototype

```
void WebRtcSpl_VectorBitShiftW16(int16_t * out_vector,size_t vector_length,const int16_t * in_vector,int16_t right_shifts)
```

Комментарий исходника

```
Vector scaling operations. Implementation in vector_scaling_operations.c.
Description at bottom of file.
```

<a id="sym-2003472"></a>

## WebRtcSpl_VectorBitShiftW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 321 · prototype

```
void WebRtcSpl_VectorBitShiftW32(int32_t * out_vector,size_t vector_length,const int32_t * in_vector,int16_t right_shifts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003473"></a>

## WebRtcSpl_VectorBitShiftW32ToW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 325 · prototype

```
void WebRtcSpl_VectorBitShiftW32ToW16(int16_t * out_vector,size_t vector_length,const int32_t * in_vector,int right_shifts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003474"></a>

## WebRtcSpl_ScaleVector

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 329 · prototype

```
void WebRtcSpl_ScaleVector(const int16_t * in_vector,int16_t * out_vector,int16_t gain,size_t vector_length,int16_t right_shifts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003475"></a>

## WebRtcSpl_ScaleVectorWithSat

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 334 · prototype

```
void WebRtcSpl_ScaleVectorWithSat(const int16_t * in_vector,int16_t * out_vector,int16_t gain,size_t vector_length,int16_t right_shifts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003476"></a>

## WebRtcSpl_ScaleAndAddVectors

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 339 · prototype

```
void WebRtcSpl_ScaleAndAddVectors(const int16_t * in_vector1,int16_t gain1,int right_shifts1,const int16_t * in_vector2,int16_t gain2,int right_shifts2,int16_t * out_vector,size_t vector_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003477"></a>

## WebRtcSpl_ScaleAndAddVectorsWithRoundC

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 374 · prototype

```
int WebRtcSpl_ScaleAndAddVectorsWithRoundC(const int16_t * in_vector1,int16_t in_vector1_scale,const int16_t * in_vector2,int16_t in_vector2_scale,int right_shifts,int16_t * out_vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003478"></a>

## WebRtcSpl_ScaleAndAddVectorsWithRound_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 382 · prototype

```
int WebRtcSpl_ScaleAndAddVectorsWithRound_mips(const int16_t * in_vector1,int16_t in_vector1_scale,const int16_t * in_vector2,int16_t in_vector2_scale,int right_shifts,int16_t * out_vector,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003479"></a>

## WebRtcSpl_ReverseOrderMultArrayElements

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 394 · prototype

```
void WebRtcSpl_ReverseOrderMultArrayElements(int16_t * out_vector,const int16_t * in_vector,const int16_t * window,size_t vector_length,int16_t right_shifts)
```

Комментарий исходника

```
iLBC specific functions. Implementations in ilbc_specific_functions.c.
Description at bottom of file.
```

<a id="sym-2003480"></a>

## WebRtcSpl_ElementwiseVectorMult

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 399 · prototype

```
void WebRtcSpl_ElementwiseVectorMult(int16_t * out_vector,const int16_t * in_vector,const int16_t * window,size_t vector_length,int16_t right_shifts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003481"></a>

## WebRtcSpl_AddVectorsAndShift

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 404 · prototype

```
void WebRtcSpl_AddVectorsAndShift(int16_t * out_vector,const int16_t * in_vector1,const int16_t * in_vector2,size_t vector_length,int16_t right_shifts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003482"></a>

## WebRtcSpl_AddAffineVectorToVector

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 409 · prototype

```
void WebRtcSpl_AddAffineVectorToVector(int16_t * out_vector,const int16_t * in_vector,int16_t gain,int32_t add_constant,int16_t right_shifts,size_t vector_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003483"></a>

## WebRtcSpl_AffineTransformVector

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 415 · prototype

```
void WebRtcSpl_AffineTransformVector(int16_t * out_vector,const int16_t * in_vector,int16_t gain,int32_t add_constant,int16_t right_shifts,size_t vector_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003484"></a>

## WebRtcSpl_AutoCorrelation

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 442 · prototype

```
size_t WebRtcSpl_AutoCorrelation(const int16_t * in_vector,size_t in_vector_length,size_t order,int32_t * result,int * scale)
```

Комментарий исходника

```
A 32-bit fix-point implementation of auto-correlation computation

Input:
- in_vector        : Vector to calculate autocorrelation upon
- in_vector_length : Length (in samples) of `vector`
- order            : The order up to which the autocorrelation should be
calculated

Output:
- result           : auto-correlation values (values should be seen
relative to each other since the absolute values
might have been down shifted to avoid overflow)

- scale            : The number of left shifts required to obtain the
auto-correlation in Q0

Return value            : Number of samples in `result`, i.e. (order+1)
```

<a id="sym-2003485"></a>

## WebRtcSpl_LevinsonDurbin

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 460 · prototype

```
int16_t WebRtcSpl_LevinsonDurbin(const int32_t * auto_corr,int16_t * lpc_coef,int16_t * refl_coef,size_t order)
```

Комментарий исходника

```
A 32-bit fix-point implementation of the Levinson-Durbin algorithm that
does NOT use the 64 bit class

Input:
- auto_corr : Vector with autocorrelation values of length >= `order`+1
- order     : The LPC filter order (support up to order 20)

Output:
- lpc_coef  : lpc_coef[0..order] LPC coefficients in Q12
- refl_coef : refl_coef[0...order-1]| Reflection coefficients in Q15

Return value     : 1 for stable 0 for unstable
```

<a id="sym-2003486"></a>

## WebRtcSpl_ReflCoefToLpc

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 479 · prototype

```
void WebRtcSpl_ReflCoefToLpc(const int16_t * refl_coef,int use_order,int16_t * lpc_coef)
```

Комментарий исходника

```
Converts reflection coefficients `refl_coef` to LPC coefficients `lpc_coef`.
This version is a 16 bit operation.

NOTE: The 16 bit refl_coef -> lpc_coef conversion might result in a
"slightly unstable" filter (i.e., a pole just outside the unit circle) in
"rare" cases even if the reflection coefficients are stable.

Input:
- refl_coef : Reflection coefficients in Q15 that should be converted
to LPC coefficients
- use_order : Number of coefficients in `refl_coef`

Output:
- lpc_coef  : LPC coefficients in Q12
```

<a id="sym-2003487"></a>

## WebRtcSpl_LpcToReflCoef

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 494 · prototype

```
void WebRtcSpl_LpcToReflCoef(int16_t * lpc_coef,int use_order,int16_t * refl_coef)
```

Комментарий исходника

```
Converts LPC coefficients `lpc_coef` to reflection coefficients `refl_coef`.
This version is a 16 bit operation.
The conversion is implemented by the step-down algorithm.

Input:
- lpc_coef  : LPC coefficients in Q12, that should be converted to
reflection coefficients
- use_order : Number of coefficients in `lpc_coef`

Output:
- refl_coef : Reflection coefficients in Q15.
```

<a id="sym-2003488"></a>

## WebRtcSpl_AutoCorrToReflCoef

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 506 · prototype

```
void WebRtcSpl_AutoCorrToReflCoef(const int32_t * auto_corr,int use_order,int16_t * refl_coef)
```

Комментарий исходника

```
Calculates reflection coefficients (16 bit) from auto-correlation values

Input:
- auto_corr : Auto-correlation values
- use_order : Number of coefficients wanted be calculated

Output:
- refl_coef : Reflection coefficients in Q15.
```

<a id="sym-2003489"></a>

## WebRtcSpl_CrossCorrelationC

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 541 · prototype

```
void WebRtcSpl_CrossCorrelationC(int32_t * cross_correlation,const int16_t * seq1,const int16_t * seq2,size_t dim_seq,size_t dim_cross_correlation,int right_shifts,int step_seq2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003490"></a>

## WebRtcSpl_CrossCorrelationNeon

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 549 · prototype

```
void WebRtcSpl_CrossCorrelationNeon(int32_t * cross_correlation,const int16_t * seq1,const int16_t * seq2,size_t dim_seq,size_t dim_cross_correlation,int right_shifts,int step_seq2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003491"></a>

## WebRtcSpl_CrossCorrelation_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 558 · prototype

```
void WebRtcSpl_CrossCorrelation_mips(int32_t * cross_correlation,const int16_t * seq1,const int16_t * seq2,size_t dim_seq,size_t dim_cross_correlation,int right_shifts,int step_seq2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003492"></a>

## WebRtcSpl_GetHanningWindow

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 575 · prototype

```
void WebRtcSpl_GetHanningWindow(int16_t * window,size_t size)
```

Комментарий исходника

```
Creates (the first half of) a Hanning window. Size must be at least 1 and
at most 512.

Input:
- size      : Length of the requested Hanning window (1 to 512)

Output:
- window    : Hanning vector in Q14.
```

<a id="sym-2003493"></a>

## WebRtcSpl_SqrtOfOneMinusXSquared

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 586 · prototype

```
void WebRtcSpl_SqrtOfOneMinusXSquared(int16_t * in_vector,size_t vector_length,int16_t * out_vector)
```

Комментарий исходника

```
Calculates y[k] = sqrt(1 - x[k]^2) for each element of the input vector
`in_vector`. Input and output values are in Q15.

Inputs:
- in_vector     : Values to calculate sqrt(1 - x^2) of
- vector_length : Length of vector `in_vector`

Output:
- out_vector    : Output values in Q15
```

<a id="sym-2003494"></a>

## WebRtcSpl_RandU

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 593 · prototype

```
int16_t WebRtcSpl_RandU(uint32_t * seed)
```

Комментарий исходника

```
Randomization functions. Implementations collected in
randomization_functions.c and descriptions at bottom of this file.
```

<a id="sym-2003495"></a>

## WebRtcSpl_RandN

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 594 · prototype

```
int16_t WebRtcSpl_RandN(uint32_t * seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003496"></a>

## WebRtcSpl_RandUArray

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 595 · prototype

```
int16_t WebRtcSpl_RandUArray(int16_t * vector,int16_t vector_length,uint32_t * seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003497"></a>

## WebRtcSpl_Sqrt

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 601 · prototype

```
int32_t WebRtcSpl_Sqrt(int32_t value)
```

Комментарий исходника

```
Math functions
```

<a id="sym-2003498"></a>

## WebRtcSpl_DivU32U16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 605 · prototype

```
uint32_t WebRtcSpl_DivU32U16(uint32_t num,uint16_t den)
```

Комментарий исходника

```
Divisions. Implementations collected in division_operations.c and
descriptions at bottom of this file.
```

<a id="sym-2003499"></a>

## WebRtcSpl_DivW32W16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 606 · prototype

```
int32_t WebRtcSpl_DivW32W16(int32_t num,int16_t den)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003500"></a>

## WebRtcSpl_DivW32W16ResW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 607 · prototype

```
int16_t WebRtcSpl_DivW32W16ResW16(int32_t num,int16_t den)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003501"></a>

## WebRtcSpl_DivResultInQ31

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 608 · prototype

```
int32_t WebRtcSpl_DivResultInQ31(int32_t num,int32_t den)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003502"></a>

## WebRtcSpl_DivW32HiLow

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 609 · prototype

```
int32_t WebRtcSpl_DivW32HiLow(int32_t num,int16_t den_hi,int16_t den_low)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003503"></a>

## WebRtcSpl_Energy

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 612 · prototype

```
int32_t WebRtcSpl_Energy(int16_t * vector,size_t vector_length,int * scale_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003504"></a>

## WebRtcSpl_FilterAR

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 617 · prototype

```
size_t WebRtcSpl_FilterAR(const int16_t * ar_coef,size_t ar_coef_length,const int16_t * in_vector,size_t in_vector_length,int16_t * filter_state,size_t filter_state_length,int16_t * filter_state_low,size_t filter_state_low_length,int16_t * out_vector,int16_t * out_vector_low,size_t out_vector_low_length)
```

Комментарий исходника

```
Filter operations.
```

<a id="sym-2003505"></a>

## WebRtcSpl_FilterMAFastQ12

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 643 · prototype

```
void WebRtcSpl_FilterMAFastQ12(const int16_t * in_vector,int16_t * out_vector,const int16_t * ma_coef,size_t ma_coef_length,size_t vector_length)
```

Комментарий исходника

```
WebRtcSpl_FilterMAFastQ12(...)

Performs a MA filtering on a vector in Q12

Input:
- in_vector         : Input samples (state in positions
in_vector[-order] .. in_vector[-1])
- ma_coef           : Filter coefficients (in Q12)
- ma_coef_length    : Number of B coefficients (order+1)
- vector_length     : Number of samples to be filtered

Output:
- out_vector        : Filtered samples
```

<a id="sym-2003506"></a>

## WebRtcSpl_FilterARFastQ12

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 659 · prototype

```
void WebRtcSpl_FilterARFastQ12(const int16_t * data_in,int16_t * data_out,const int16_t * __restrict coefficients,size_t coefficients_length,size_t data_length)
```

Комментарий исходника

```
Performs a AR filtering on a vector in Q12
Input:
- data_in            : Input samples
- data_out           : State information in positions
data_out[-order] .. data_out[-1]
- coefficients       : Filter coefficients (in Q12)
- coefficients_length: Number of coefficients (order+1)
- data_length        : Number of samples to be filtered
Output:
- data_out           : Filtered samples
```

<a id="sym-2003507"></a>

## WebRtcSpl_DownsampleFastC

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 690 · prototype

```
int WebRtcSpl_DownsampleFastC(const int16_t * data_in,size_t data_in_length,int16_t * data_out,size_t data_out_length,const int16_t * __restrict coefficients,size_t coefficients_length,int factor,size_t delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003508"></a>

## WebRtcSpl_DownsampleFastNeon

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 699 · prototype

```
int WebRtcSpl_DownsampleFastNeon(const int16_t * data_in,size_t data_in_length,int16_t * data_out,size_t data_out_length,const int16_t * __restrict coefficients,size_t coefficients_length,int factor,size_t delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003509"></a>

## WebRtcSpl_DownsampleFast_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 709 · prototype

```
int WebRtcSpl_DownsampleFast_mips(const int16_t * data_in,size_t data_in_length,int16_t * data_out,size_t data_out_length,const int16_t * __restrict coefficients,size_t coefficients_length,int factor,size_t delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003510"></a>

## WebRtcSpl_ComplexFFT

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 723 · prototype

```
int WebRtcSpl_ComplexFFT(int16_t vector[],int stages,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003511"></a>

## WebRtcSpl_ComplexIFFT

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 724 · prototype

```
int WebRtcSpl_ComplexIFFT(int16_t vector[],int stages,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003512"></a>

## WebRtcSpl_ComplexBitReverse

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 740 · prototype

```
void WebRtcSpl_ComplexBitReverse(int16_t * __restrict complex_data,int stages)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003513"></a>

## WebRtcSpl_Resample22khzTo16khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 768 · prototype

```
void WebRtcSpl_Resample22khzTo16khz(const int16_t * in,int16_t * out,WebRtcSpl_State22khzTo16khz * state,int32_t * tmpmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003514"></a>

## WebRtcSpl_ResetResample22khzTo16khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 773 · prototype

```
void WebRtcSpl_ResetResample22khzTo16khz(WebRtcSpl_State22khzTo16khz * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003515"></a>

## WebRtcSpl_Resample16khzTo22khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 781 · prototype

```
void WebRtcSpl_Resample16khzTo22khz(const int16_t * in,int16_t * out,WebRtcSpl_State16khzTo22khz * state,int32_t * tmpmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003516"></a>

## WebRtcSpl_ResetResample16khzTo22khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 786 · prototype

```
void WebRtcSpl_ResetResample16khzTo22khz(WebRtcSpl_State16khzTo22khz * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003517"></a>

## WebRtcSpl_Resample22khzTo8khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 795 · prototype

```
void WebRtcSpl_Resample22khzTo8khz(const int16_t * in,int16_t * out,WebRtcSpl_State22khzTo8khz * state,int32_t * tmpmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003518"></a>

## WebRtcSpl_ResetResample22khzTo8khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 800 · prototype

```
void WebRtcSpl_ResetResample22khzTo8khz(WebRtcSpl_State22khzTo8khz * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003519"></a>

## WebRtcSpl_Resample8khzTo22khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 809 · prototype

```
void WebRtcSpl_Resample8khzTo22khz(const int16_t * in,int16_t * out,WebRtcSpl_State8khzTo22khz * state,int32_t * tmpmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003520"></a>

## WebRtcSpl_ResetResample8khzTo22khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 814 · prototype

```
void WebRtcSpl_ResetResample8khzTo22khz(WebRtcSpl_State8khzTo22khz * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003521"></a>

## WebRtcSpl_Resample48khzTo32khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 827 · prototype

```
void WebRtcSpl_Resample48khzTo32khz(const int32_t * In,int32_t * Out,size_t K)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003522"></a>

## WebRtcSpl_Resample32khzTo24khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 829 · prototype

```
void WebRtcSpl_Resample32khzTo24khz(const int32_t * In,int32_t * Out,size_t K)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003523"></a>

## WebRtcSpl_Resample44khzTo32khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 831 · prototype

```
void WebRtcSpl_Resample44khzTo32khz(const int32_t * In,int32_t * Out,size_t K)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003524"></a>

## WebRtcSpl_Resample48khzTo16khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 850 · prototype

```
void WebRtcSpl_Resample48khzTo16khz(const int16_t * in,int16_t * out,WebRtcSpl_State48khzTo16khz * state,int32_t * tmpmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003525"></a>

## WebRtcSpl_ResetResample48khzTo16khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 855 · prototype

```
void WebRtcSpl_ResetResample48khzTo16khz(WebRtcSpl_State48khzTo16khz * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003526"></a>

## WebRtcSpl_Resample16khzTo48khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 863 · prototype

```
void WebRtcSpl_Resample16khzTo48khz(const int16_t * in,int16_t * out,WebRtcSpl_State16khzTo48khz * state,int32_t * tmpmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003527"></a>

## WebRtcSpl_ResetResample16khzTo48khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 868 · prototype

```
void WebRtcSpl_ResetResample16khzTo48khz(WebRtcSpl_State16khzTo48khz * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003528"></a>

## WebRtcSpl_Resample48khzTo8khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 877 · prototype

```
void WebRtcSpl_Resample48khzTo8khz(const int16_t * in,int16_t * out,WebRtcSpl_State48khzTo8khz * state,int32_t * tmpmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003529"></a>

## WebRtcSpl_ResetResample48khzTo8khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 882 · prototype

```
void WebRtcSpl_ResetResample48khzTo8khz(WebRtcSpl_State48khzTo8khz * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003530"></a>

## WebRtcSpl_Resample8khzTo48khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 891 · prototype

```
void WebRtcSpl_Resample8khzTo48khz(const int16_t * in,int16_t * out,WebRtcSpl_State8khzTo48khz * state,int32_t * tmpmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003531"></a>

## WebRtcSpl_ResetResample8khzTo48khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 896 · prototype

```
void WebRtcSpl_ResetResample8khzTo48khz(WebRtcSpl_State8khzTo48khz * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003532"></a>

## WebRtcSpl_DownsampleBy2

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 905 · prototype

```
void WebRtcSpl_DownsampleBy2(const int16_t * in,size_t len,int16_t * out,int32_t * filtState)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003533"></a>

## WebRtcSpl_UpsampleBy2

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 910 · prototype

```
void WebRtcSpl_UpsampleBy2(const int16_t * in,size_t len,int16_t * out,int32_t * filtState)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003534"></a>

## WebRtcSpl_AnalysisQMF

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 918 · prototype

```
void WebRtcSpl_AnalysisQMF(const int16_t * in_data,size_t in_data_length,int16_t * low_band,int16_t * high_band,int32_t * filter_state1,int32_t * filter_state2)
```

Комментарий исходника

```
**********************************************************
END OF RESAMPLING FUNCTIONS
**********************************************************
```

<a id="sym-2003535"></a>

## WebRtcSpl_SynthesisQMF

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/signal_processing_library.h, строка 924 · prototype

```
void WebRtcSpl_SynthesisQMF(const int16_t * low_band,const int16_t * high_band,size_t band_length,int16_t * out_data,int32_t * filter_state1,int32_t * filter_state2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003536"></a>

## WebRtcSpl_CountLeadingZeros32_NotBuiltin

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 24 · function

```
int WebRtcSpl_CountLeadingZeros32_NotBuiltin(uint32_t n)
```

AST · строки 24–38

```
28 Обновляет n операцией |= с n >> 1
29 Обновляет n операцией |= с n >> 2
30 Обновляет n операцией |= с n >> 4
31 Обновляет n операцией |= с n >> 8
32 Обновляет n операцией |= с n >> 16
37 Возвращает kWebRtcSpl_CountLeadingZeros32_Table[(n * 0x8c0b2891) >> 26]
```

<a id="sym-2003537"></a>

## WebRtcSpl_CountLeadingZeros64_NotBuiltin

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 41 · function

```
int WebRtcSpl_CountLeadingZeros64_NotBuiltin(uint64_t n)
```

AST · строки 41–45

```
42 Объявляет — const int leading_zeros = n >> 32 == 0 ? 32 : 0;
43 Возвращает leading_zeros + WebRtcSpl_CountLeadingZeros32_NotBuiltin( (uint32_t)(n >> (32 - leading_zeros)))
```

<a id="sym-2003538"></a>

## WebRtcSpl_CountLeadingZeros32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 48 · function

```
int WebRtcSpl_CountLeadingZeros32(uint32_t n)
```

AST · строки 48–55

```
49 Ветка препроцессора — #ifdef __GNUC__
50   Вызывает RTC_COMPILE_ASSERT(sizeof(unsigned int) == sizeof(uint32_t))
51   Возвращает n == 0 ? 32 : __builtin_clz(n)
52   Ветка препроцессора — #else
53     Возвращает WebRtcSpl_CountLeadingZeros32_NotBuiltin(n)
```

<a id="sym-2003539"></a>

## WebRtcSpl_CountLeadingZeros64

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 58 · function

```
int WebRtcSpl_CountLeadingZeros64(uint64_t n)
```

AST · строки 58–65

```
59 Ветка препроцессора — #ifdef __GNUC__
60   Вызывает RTC_COMPILE_ASSERT(sizeof(unsigned long long) == sizeof(uint64_t))
61   Возвращает n == 0 ? 64 : __builtin_clzll(n)
62   Ветка препроцессора — #else
63     Возвращает WebRtcSpl_CountLeadingZeros64_NotBuiltin(n)
```

<a id="sym-2003540"></a>

## WebRtcSpl_SatW32ToW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 76 · function

```
int16_t WebRtcSpl_SatW32ToW16(int32_t value32)
```

AST · строки 76–85

```
77 Объявляет — int16_t out16 = (int16_t)value32;
79 Если (value32 > 32767)
80   Записывает в out16 значение 32767
81 Иначе
81   Если (value32 < -32768)
82     Записывает в out16 значение -32768
84 Возвращает out16
```

<a id="sym-2003541"></a>

## WebRtcSpl_AddSatW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 87 · function

```
int32_t WebRtcSpl_AddSatW32(int32_t a,int32_t b)
```

AST · строки 87–99

```
90 Объявляет — const int32_t sum = (int32_t)((uint32_t)a + (uint32_t)b);
94 Если ((a < 0) == (b < 0) && (a < 0) != (sum < 0))
96   Возвращает sum < 0 ? INT32_MAX : INT32_MIN
98 Возвращает sum
```

<a id="sym-2003542"></a>

## WebRtcSpl_SubSatW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 101 · function

```
int32_t WebRtcSpl_SubSatW32(int32_t a,int32_t b)
```

AST · строки 101–113

```
104 Объявляет — const int32_t diff = (int32_t)((uint32_t)a - (uint32_t)b);
108 Если ((a < 0) != (b < 0) && (a < 0) != (diff < 0))
110   Возвращает diff < 0 ? INT32_MAX : INT32_MIN
112 Возвращает diff
```

<a id="sym-2003543"></a>

## WebRtcSpl_AddSatW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 115 · function

```
int16_t WebRtcSpl_AddSatW16(int16_t a,int16_t b)
```

AST · строки 115–117

```
116 Возвращает WebRtcSpl_SatW32ToW16((int32_t)a + (int32_t)b)
```

<a id="sym-2003544"></a>

## WebRtcSpl_SubSatW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 119 · function

```
int16_t WebRtcSpl_SubSatW16(int16_t var1,int16_t var2)
```

AST · строки 119–121

```
120 Возвращает WebRtcSpl_SatW32ToW16((int32_t)var1 - (int32_t)var2)
```

<a id="sym-2003545"></a>

## WebRtcSpl_GetSizeInBits

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 125 · function

```
int16_t WebRtcSpl_GetSizeInBits(uint32_t n)
```

AST · строки 125–127

```
126 Возвращает 32 - WebRtcSpl_CountLeadingZeros32(n)
```

<a id="sym-2003546"></a>

## WebRtcSpl_NormW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 131 · function

```
int16_t WebRtcSpl_NormW32(int32_t a)
```

AST · строки 131–133

```
132 Возвращает a == 0 ? 0 : WebRtcSpl_CountLeadingZeros32(a < 0 ? ~a : a) - 1
```

<a id="sym-2003547"></a>

## WebRtcSpl_NormU32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 137 · function

```
int16_t WebRtcSpl_NormU32(uint32_t a)
```

AST · строки 137–139

```
138 Возвращает a == 0 ? 0 : WebRtcSpl_CountLeadingZeros32(a)
```

<a id="sym-2003548"></a>

## WebRtcSpl_NormW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 143 · function

```
int16_t WebRtcSpl_NormW16(int16_t a)
```

AST · строки 143–146

```
144 Объявляет — const int32_t a32 = a;
145 Возвращает a == 0 ? 0 : WebRtcSpl_CountLeadingZeros32(a < 0 ? ~a32 : a32) - 17
```

<a id="sym-2003549"></a>

## WebRtc_MulAccumW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl.h, строка 148 · function

```
int32_t WebRtc_MulAccumW16(int16_t a,int16_t b,int32_t c)
```

AST · строки 148–150

```
149 Возвращает (a * b + c)
```

<a id="sym-2003550"></a>

## WEBRTC_SPL_MUL_16_32_RSFT16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 28 · function

```
int32_t WEBRTC_SPL_MUL_16_32_RSFT16(int16_t a,int32_t b)
```

AST с фрагментами · строки 28–32

```
29 Объявляет — int32_t tmp = 0;
30 Фрагмент с неоднозначным синтаксисом — __asm __volatile("smulwb %0, %1, %2" : "=r"(tmp) : "r"(b), "r"(a)); return tmp
31 Операция — ;
```

<a id="sym-2003551"></a>

## WEBRTC_SPL_MUL_16_16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 34 · function

```
int32_t WEBRTC_SPL_MUL_16_16(int16_t a,int16_t b)
```

AST с фрагментами · строки 34–38

```
35 Объявляет — int32_t tmp = 0;
36 Фрагмент с неоднозначным синтаксисом — __asm __volatile("smulbb %0, %1, %2" : "=r"(tmp) : "r"(a), "r"(b)); return tmp
37 Операция — ;
```

<a id="sym-2003552"></a>

## WebRtc_MulAccumW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 41 · function

```
int32_t WebRtc_MulAccumW16(int16_t a,int16_t b,int32_t c)
```

AST с фрагментами · строки 41–47

```
42 Объявляет — int32_t tmp = 0;
43 Фрагмент с неоднозначным синтаксисом — __asm
43 Вызывает __volatile("smlabb %0, %1, %2, %3" : "=r"(tmp) : "r"(a), "r"(b), "r"(c))
46 Возвращает tmp
```

<a id="sym-2003553"></a>

## WebRtcSpl_AddSatW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 49 · function

```
int16_t WebRtcSpl_AddSatW16(int16_t a,int16_t b)
```

AST с фрагментами · строки 49–55

```
50 Объявляет — int32_t s_sum = 0;
52 Фрагмент с неоднозначным синтаксисом — __asm __volatile("qadd16 %0, %1, %2" : "=r"(s_sum) : "r"(a), "r"(b)); return (int16_t)s_sum
54 Операция — ;
```

<a id="sym-2003554"></a>

## WebRtcSpl_AddSatW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 57 · function

```
int32_t WebRtcSpl_AddSatW32(int32_t l_var1,int32_t l_var2)
```

AST с фрагментами · строки 57–63

```
58 Объявляет — int32_t l_sum = 0;
60 Фрагмент с неоднозначным синтаксисом — __asm __volatile("qadd %0, %1, %2" : "=r"(l_sum) : "r"(l_var1), "r"(l_var2)); return l_sum
62 Операция — ;
```

<a id="sym-2003555"></a>

## WebRtcSpl_SubSatW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 65 · function

```
int32_t WebRtcSpl_SubSatW32(int32_t l_var1,int32_t l_var2)
```

AST с фрагментами · строки 65–71

```
66 Объявляет — int32_t l_sub = 0;
68 Фрагмент с неоднозначным синтаксисом — __asm __volatile("qsub %0, %1, %2" : "=r"(l_sub) : "r"(l_var1), "r"(l_var2)); return l_sub
70 Операция — ;
```

<a id="sym-2003556"></a>

## WebRtcSpl_SubSatW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 73 · function

```
int16_t WebRtcSpl_SubSatW16(int16_t var1,int16_t var2)
```

AST с фрагментами · строки 73–79

```
74 Объявляет — int32_t s_sub = 0;
76 Фрагмент с неоднозначным синтаксисом — __asm __volatile("qsub16 %0, %1, %2" : "=r"(s_sub) : "r"(var1), "r"(var2)); return (int16_t)s_sub
78 Операция — ;
```

<a id="sym-2003557"></a>

## WebRtcSpl_GetSizeInBits

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 81 · function

```
int16_t WebRtcSpl_GetSizeInBits(uint32_t n)
```

AST с фрагментами · строки 81–87

```
82 Объявляет — int32_t tmp = 0;
84 Фрагмент с неоднозначным синтаксисом — __asm __volatile("clz %0, %1" : "=r"(tmp) : "r"(n)); return (int16_t)(32 - tmp)
86 Операция — ;
```

<a id="sym-2003558"></a>

## WebRtcSpl_NormW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 89 · function

```
int16_t WebRtcSpl_NormW32(int32_t a)
```

AST с фрагментами · строки 89–101

```
90 Объявляет — int32_t tmp = 0;
92 Если (a == 0)
93   Возвращает 0
94 Иначе
94   Если (a < 0)
95     Обновляет a операцией ^= с 0xFFFFFFFF
98 Фрагмент с неоднозначным синтаксисом — __asm __volatile("clz %0, %1" : "=r"(tmp) : "r"(a)); return (int16_t)(tmp - 1)
100 Операция — ;
```

<a id="sym-2003559"></a>

## WebRtcSpl_NormU32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 103 · function

```
int16_t WebRtcSpl_NormU32(uint32_t a)
```

AST с фрагментами · строки 103–112

```
104 Объявляет — int tmp = 0;
106 Если (a == 0)
107   Возвращает 0
109 Фрагмент с неоднозначным синтаксисом — __asm __volatile("clz %0, %1" : "=r"(tmp) : "r"(a)); return (int16_t)tmp
111 Операция — ;
```

<a id="sym-2003560"></a>

## WebRtcSpl_NormW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 114 · function

```
int16_t WebRtcSpl_NormW16(int16_t a)
```

AST с фрагментами · строки 114–127

```
115 Объявляет — int32_t tmp = 0;
116 Объявляет — int32_t a_32 = a;
118 Если (a_32 == 0)
119   Возвращает 0
120 Иначе
120   Если (a_32 < 0)
121     Обновляет a_32 операцией ^= с 0xFFFFFFFF
124 Фрагмент с неоднозначным синтаксисом — __asm __volatile("clz %0, %1" : "=r"(tmp) : "r"(a_32)); return (int16_t)(tmp - 17)
126 Операция — ;
```

<a id="sym-2003561"></a>

## WebRtcSpl_SatW32ToW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_armv7.h, строка 130 · function

```
int16_t WebRtcSpl_SatW32ToW16(int32_t value32)
```

AST с фрагментами · строки 130–136

```
131 Объявляет — int32_t out = 0;
133 Фрагмент с неоднозначным синтаксисом — __asm __volatile("ssat %0, #16, %1" : "=r"(out) : "r"(value32)); return (int16_t)out
135 Операция — ;
```

<a id="sym-2003562"></a>

## WEBRTC_SPL_MUL_16_16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 17 · function

```
int32_t WEBRTC_SPL_MUL_16_16(int32_t a,int32_t b)
```

AST с фрагментами · строки 17–36

```
18 Объявляет — int32_t value32 = 0;
19 Объявляет — int32_t a1 = 0, b1 = 0;
21 Фрагмент с неоднозначным синтаксисом — __asm __volatile(
22 Ветка препроцессора — #if defined(MIPS32_R2_LE)
23   Операция — "seh    %[a1],          %[a]                \n\t" "seh    %[b1],          %[b]                \n\t"
25   Ветка препроцессора — #else
26     Операция — "sll    %[a1],          %[a],         16    \n\t" "sll    %[b1],          %[b],         16    \n\t" "sra    %[a1],          %[a1],        16    \n\t" "sra    %[b1],          %[b1],        16    \n\t"
31 Операция — "mul    %[value32],     %[a1],  %[b1]       \n\t" : [value32] "=r"(value32), [a1] "=&r"(a1), [b1] "=&r"(b1) : [a] "r"(a), [b] "r"(b) : "hi", "lo"
35 Возвращает value32
```

<a id="sym-2003563"></a>

## WEBRTC_SPL_MUL_16_32_RSFT16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 38 · function

```
int32_t WEBRTC_SPL_MUL_16_32_RSFT16(int16_t a,int32_t b)
```

AST с фрагментами · строки 38–61

```
39 Объявляет — int32_t value32 = 0, b1 = 0, b2 = 0;
40 Объявляет — int32_t a1 = 0;
42 Фрагмент с неоднозначным синтаксисом — __asm __volatile(
43 Ветка препроцессора — #if defined(MIPS32_R2_LE)
44   Операция — "seh    %[a1],          %[a]                        \n\t" #else "sll    %[a1],          %[a],           16          \n\t" "sra    %[a1],          %[a1],          16          \n\t"
49 Операция — "andi   %[b2],          %[b],           0xFFFF      \n\t" "sra    %[b1],          %[b],           16          \n\t" "sra    %[b2],          %[b2],          1           \n\t" "mul    %[value32],     %[a1],          %[b1]       \n\t" "mul    %[b2],          %[a1],          %[b2]       \n\t" "addiu  %[b2],          %[b2],          0x4000      \n\t" "sra    %[b2],          %[b2],          15          \n\t" "addu   %[value32],     %[value32],     %[b2]       \n\t" : [value32] "=&r"(value32), [b1] "=&r"(b1), [b2] "=&r"(b2), [a1] "=&r"(a1) : [a] "r"(a), [b] "r"(b) : "hi", "lo"
60 Возвращает value32
```

<a id="sym-2003564"></a>

## WebRtcSpl_SatW32ToW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 64 · function

```
int16_t WebRtcSpl_SatW32ToW16(int32_t value32)
```

AST с фрагментами · строки 64–72

```
65 Фрагмент с неоднозначным синтаксисом — __asm
65 Вызывает __volatile( "shll_s.w   %[value32], %[value32], 16      \n\t" "sra        %[value32], %[value32], 16      \n\t" : [value32] "+r"(value32) :)
70 Объявляет — int16_t out16 = (int16_t)value32;
71 Возвращает out16
```

<a id="sym-2003565"></a>

## WebRtcSpl_AddSatW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 74 · function

```
int16_t WebRtcSpl_AddSatW16(int16_t a,int16_t b)
```

AST с фрагментами · строки 74–81

```
75 Объявляет — int32_t value32 = 0;
77 Фрагмент с неоднозначным синтаксисом — __asm
77 Вызывает __volatile("addq_s.ph      %[value32],     %[a],   %[b]    \n\t" : [value32] "=r"(value32) : [a] "r"(a), [b] "r"(b)); return (int16_t)value32
```

<a id="sym-2003566"></a>

## WebRtcSpl_AddSatW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 83 · function

```
int32_t WebRtcSpl_AddSatW32(int32_t l_var1,int32_t l_var2)
```

AST с фрагментами · строки 83–92

```
84 Объявляет — int32_t l_sum;
86 Фрагмент с неоднозначным синтаксисом — __asm
86 Вызывает __volatile( "addq_s.w   %[l_sum],       %[l_var1],      %[l_var2]    \n\t" : [l_sum] "=r"(l_sum) : [l_var1] "r"(l_var1), [l_var2] "r"(l_var2)); return l_sum
```

<a id="sym-2003567"></a>

## WebRtcSpl_SubSatW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 94 · function

```
int16_t WebRtcSpl_SubSatW16(int16_t var1,int16_t var2)
```

AST с фрагментами · строки 94–102

```
95 Объявляет — int32_t value32;
97 Фрагмент с неоднозначным синтаксисом — __asm
97 Вызывает __volatile("subq_s.ph  %[value32], %[var1],    %[var2]     \n\t" : [value32] "=r"(value32) : [var1] "r"(var1), [var2] "r"(var2)); return (int16_t)value32
```

<a id="sym-2003568"></a>

## WebRtcSpl_SubSatW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 104 · function

```
int32_t WebRtcSpl_SubSatW32(int32_t l_var1,int32_t l_var2)
```

AST с фрагментами · строки 104–113

```
105 Объявляет — int32_t l_diff;
107 Фрагмент с неоднозначным синтаксисом — __asm
107 Вызывает __volatile( "subq_s.w   %[l_diff],      %[l_var1],      %[l_var2]    \n\t" : [l_diff] "=r"(l_diff) : [l_var1] "r"(l_var1), [l_var2] "r"(l_var2)); return l_diff
```

<a id="sym-2003569"></a>

## WebRtcSpl_GetSizeInBits

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 116 · function

```
int16_t WebRtcSpl_GetSizeInBits(uint32_t n)
```

AST с фрагментами · строки 116–127

```
117 Объявляет — int bits = 0;
118 Объявляет — int i32 = 32;
120 Фрагмент с неоднозначным синтаксисом — __asm
120 Вызывает __volatile( "clz    %[bits],    %[n]                    \n\t" "subu   %[bits],    %[i32],     %[bits]     \n\t" : [bits] "=&r"(bits) : [n] "r"(n), [i32] "r"(i32))
126 Возвращает (int16_t)bits
```

<a id="sym-2003570"></a>

## WebRtcSpl_NormW32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 129 · function

```
int16_t WebRtcSpl_NormW32(int32_t a)
```

AST с фрагментами · строки 129–149

```
130 Объявляет — int zeros = 0;
132 Фрагмент с неоднозначным синтаксисом — __asm
132 Вызывает __volatile( ".set       push                                \n\t" ".set       noreorder                           \n\t" "bnez       %[a],       1f                      \n\t" " sra       %[zeros],   %[a],       31          \n\t" "b          2f                                  \n\t" " move      %[zeros],   $zero                   \n\t" "1:                                              \n\t" "xor        %[zeros],   %[a],       %[zeros]    \n\t" "clz        %[zeros],   %[zeros]                \n\t" "addiu      %[zeros],   %[zeros],   -1          \n\t" "2:                                              \n\t" ".set       pop                                 \n\t" : [zeros] "=&r"(zeros) : [a] "r"(a))
148 Возвращает (int16_t)zeros
```

<a id="sym-2003571"></a>

## WebRtcSpl_NormU32

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 151 · function

```
int16_t WebRtcSpl_NormU32(uint32_t a)
```

AST с фрагментами · строки 151–159

```
152 Объявляет — int zeros = 0;
154 Фрагмент с неоднозначным синтаксисом — __asm
154 Вызывает __volatile("clz    %[zeros],   %[a]    \n\t" : [zeros] "=r"(zeros) : [a] "r"(a))
158 Возвращает (int16_t)(zeros & 0x1f)
```

<a id="sym-2003572"></a>

## WebRtcSpl_NormW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 161 · function

```
int16_t WebRtcSpl_NormW16(int16_t a)
```

AST с фрагментами · строки 161–182

```
162 Объявляет — int zeros = 0;
163 Объявляет — int a0 = a << 16;
165 Фрагмент с неоднозначным синтаксисом — __asm
165 Вызывает __volatile( ".set       push                                \n\t" ".set       noreorder                           \n\t" "bnez       %[a0],      1f                      \n\t" " sra       %[zeros],   %[a0],      31          \n\t" "b          2f                                  \n\t" " move      %[zeros],   $zero                   \n\t" "1:                                              \n\t" "xor        %[zeros],   %[a0],      %[zeros]    \n\t" "clz        %[zeros],   %[zeros]                \n\t" "addiu      %[zeros],   %[zeros],   -1          \n\t" "2:                                              \n\t" ".set       pop                                 \n\t" : [zeros] "=&r"(zeros) : [a0] "r"(a0))
181 Возвращает (int16_t)zeros
```

<a id="sym-2003573"></a>

## WebRtc_MulAccumW16

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/include/spl_inl_mips.h, строка 184 · function

```
int32_t WebRtc_MulAccumW16(int16_t a,int16_t b,int32_t c)
```

AST с фрагментами · строки 184–202

```
185 Объявляет — int32_t res = 0, c1 = 0;
186 Фрагмент с неоднозначным синтаксисом — __asm __volatile(
187 Ветка препроцессора — #if defined(MIPS32_R2_LE)
188   Операция — "seh    %[a],       %[a]            \n\t" "seh    %[b],       %[b]            \n\t"
190   Ветка препроцессора — #else
191     Операция — "sll    %[a],       %[a],   16      \n\t" "sll    %[b],       %[b],   16      \n\t" "sra    %[a],       %[a],   16      \n\t" "sra    %[b],       %[b],   16      \n\t"
196 Обновляет "mul    %[res],     %[a],   %[b]    \n\t" "addu   %[c1],      %[c],   %[res]  \n\t" : [c1] операцией "= с r"(c1), [res] "=&r"(res) : [a]
199 Операция — "r"(a), [b] "r"(b), [c] "r"(c) : "hi", "lo"); return (c1)
```

<a id="sym-2003574"></a>

## WebRtcSpl_DownBy2IntToShort

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/resample_by_2_internal.h, строка 25 · prototype

```
void WebRtcSpl_DownBy2IntToShort(int32_t * in,int32_t len,int16_t * out,int32_t * state)
```

Комментарий исходника

```
*****************************************************************
resample_by_2_fast.c
Functions for internal use in the other resample functions
****************************************************************
```

<a id="sym-2003575"></a>

## WebRtcSpl_DownBy2ShortToInt

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/resample_by_2_internal.h, строка 30 · prototype

```
void WebRtcSpl_DownBy2ShortToInt(const int16_t * in,int32_t len,int32_t * out,int32_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003576"></a>

## WebRtcSpl_UpBy2ShortToInt

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/resample_by_2_internal.h, строка 35 · prototype

```
void WebRtcSpl_UpBy2ShortToInt(const int16_t * in,int32_t len,int32_t * out,int32_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003577"></a>

## WebRtcSpl_UpBy2IntToInt

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/resample_by_2_internal.h, строка 40 · prototype

```
void WebRtcSpl_UpBy2IntToInt(const int32_t * in,int32_t len,int32_t * out,int32_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003578"></a>

## WebRtcSpl_UpBy2IntToShort

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/resample_by_2_internal.h, строка 45 · prototype

```
void WebRtcSpl_UpBy2IntToShort(const int32_t * in,int32_t len,int16_t * out,int32_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003579"></a>

## WebRtcSpl_LPBy2ShortToInt

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/resample_by_2_internal.h, строка 50 · prototype

```
void WebRtcSpl_LPBy2ShortToInt(const int16_t * in,int32_t len,int32_t * out,int32_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003580"></a>

## WebRtcSpl_LPBy2IntToInt

Source/ThirdParty/WebRTC/5414/Include/common_audio/signal_processing/resample_by_2_internal.h, строка 55 · prototype

```
void WebRtcSpl_LPBy2IntToInt(const int32_t * in,int32_t len,int32_t * out,int32_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003581"></a>

## webrtc::SmoothingFilter::~SmoothingFilter

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 22 · prototype

```
webrtc::SmoothingFilter::~SmoothingFilter()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003582"></a>

## webrtc::SmoothingFilter::AddSample

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 23 · prototype

```
void webrtc::SmoothingFilter::AddSample(float sample)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003583"></a>

## webrtc::SmoothingFilter::GetAverage

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 24 · prototype

```
absl::optional<float> webrtc::SmoothingFilter::GetAverage()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003584"></a>

## webrtc::SmoothingFilter::SetTimeConstantMs

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 25 · prototype

```
bool webrtc::SmoothingFilter::SetTimeConstantMs(int time_constant_ms)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003585"></a>

## webrtc::SmoothingFilterImpl::SmoothingFilterImpl

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 43 · prototype

```
webrtc::SmoothingFilterImpl::SmoothingFilterImpl(int init_time_ms)
```

Комментарий исходника

```
`init_time_ms` is initialization time. It defines a period starting from
the arriving time of the first sample. During this period, the exponential
filter uses a varying time constant so that a smaller time constant will be
applied to the earlier samples. This is to allow the the filter to adapt to
earlier samples quickly. After the initialization period, the time constant
will be set to `init_time_ms` first and can be changed through
`SetTimeConstantMs`.
```

<a id="sym-2003586"></a>

## webrtc::SmoothingFilterImpl::SmoothingFilterImpl

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 45 · prototype

```
webrtc::SmoothingFilterImpl::SmoothingFilterImpl()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003587"></a>

## webrtc::SmoothingFilterImpl::SmoothingFilterImpl

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 46 · prototype

```
webrtc::SmoothingFilterImpl::SmoothingFilterImpl(const SmoothingFilterImpl &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003588"></a>

## webrtc::SmoothingFilterImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 47 · prototype

```
SmoothingFilterImpl & webrtc::SmoothingFilterImpl::operator =(const SmoothingFilterImpl &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003589"></a>

## webrtc::SmoothingFilterImpl::AddSample

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 51 · prototype

```
void webrtc::SmoothingFilterImpl::AddSample(float sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003590"></a>

## webrtc::SmoothingFilterImpl::GetAverage

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 52 · prototype

```
absl::optional<float> webrtc::SmoothingFilterImpl::GetAverage()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003591"></a>

## webrtc::SmoothingFilterImpl::SetTimeConstantMs

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 53 · prototype

```
bool webrtc::SmoothingFilterImpl::SetTimeConstantMs(int time_constant_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003592"></a>

## webrtc::SmoothingFilterImpl::alpha

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 56 · function

```
float webrtc::SmoothingFilterImpl::alpha() const
```

AST · строки 56–56

```
56 Возвращает alpha_
```

<a id="sym-2003593"></a>

## webrtc::SmoothingFilterImpl::UpdateAlpha

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 59 · prototype

```
void webrtc::SmoothingFilterImpl::UpdateAlpha(int time_constant_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003594"></a>

## webrtc::SmoothingFilterImpl::ExtrapolateLastSample

Source/ThirdParty/WebRTC/5414/Include/common_audio/smoothing_filter.h, строка 60 · prototype

```
void webrtc::SmoothingFilterImpl::ExtrapolateLastSample(int64_t time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003595"></a>

## webrtc::cft1st_128_SSE2

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 19 · prototype

```
void webrtc::cft1st_128_SSE2(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003596"></a>

## webrtc::cftmdl_128_SSE2

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 20 · prototype

```
void webrtc::cftmdl_128_SSE2(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003597"></a>

## webrtc::rftfsub_128_SSE2

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 21 · prototype

```
void webrtc::rftfsub_128_SSE2(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003598"></a>

## webrtc::rftbsub_128_SSE2

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 22 · prototype

```
void webrtc::rftbsub_128_SSE2(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003599"></a>

## webrtc::cft1st_128_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 26 · prototype

```
void webrtc::cft1st_128_mips(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003600"></a>

## webrtc::cftmdl_128_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 27 · prototype

```
void webrtc::cftmdl_128_mips(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003601"></a>

## webrtc::rftfsub_128_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 28 · prototype

```
void webrtc::rftfsub_128_mips(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003602"></a>

## webrtc::rftbsub_128_mips

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 29 · prototype

```
void webrtc::rftbsub_128_mips(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003603"></a>

## webrtc::cft1st_128_neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 33 · prototype

```
void webrtc::cft1st_128_neon(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003604"></a>

## webrtc::cftmdl_128_neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 34 · prototype

```
void webrtc::cftmdl_128_neon(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003605"></a>

## webrtc::rftfsub_128_neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 35 · prototype

```
void webrtc::rftfsub_128_neon(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003606"></a>

## webrtc::rftbsub_128_neon

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 36 · prototype

```
void webrtc::rftbsub_128_neon(float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003607"></a>

## webrtc::OouraFft::OouraFft

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 42 · prototype

```
webrtc::OouraFft::OouraFft(bool sse2_available)
```

Комментарий исходника

```
Ctor allowing the availability of SSE2 support to be specified.
```

<a id="sym-2003608"></a>

## webrtc::OouraFft::OouraFft

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 45 · prototype

```
webrtc::OouraFft::OouraFft()
```

Комментарий исходника

```
Deprecated: This Ctor will soon be removed.
```

<a id="sym-2003609"></a>

## webrtc::OouraFft::~OouraFft

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 46 · prototype

```
webrtc::OouraFft::~OouraFft()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003610"></a>

## webrtc::OouraFft::Fft

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 47 · prototype

```
void webrtc::OouraFft::Fft(float * a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003611"></a>

## webrtc::OouraFft::InverseFft

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 48 · prototype

```
void webrtc::OouraFft::InverseFft(float * a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003612"></a>

## webrtc::OouraFft::cft1st_128

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 51 · prototype

```
void webrtc::OouraFft::cft1st_128(float * a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003613"></a>

## webrtc::OouraFft::cftmdl_128

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 52 · prototype

```
void webrtc::OouraFft::cftmdl_128(float * a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003614"></a>

## webrtc::OouraFft::rftfsub_128

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 53 · prototype

```
void webrtc::OouraFft::rftfsub_128(float * a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003615"></a>

## webrtc::OouraFft::rftbsub_128

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 54 · prototype

```
void webrtc::OouraFft::rftbsub_128(float * a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003616"></a>

## webrtc::OouraFft::cftfsub_128

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 56 · prototype

```
void webrtc::OouraFft::cftfsub_128(float * a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003617"></a>

## webrtc::OouraFft::cftbsub_128

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 57 · prototype

```
void webrtc::OouraFft::cftbsub_128(float * a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003618"></a>

## webrtc::OouraFft::bitrv2_128

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_128/ooura_fft.h, строка 58 · prototype

```
void webrtc::OouraFft::bitrv2_128(float * a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003619"></a>

## webrtc::WebRtc_rdft

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/ooura/fft_size_256/fft4g.h, строка 17 · prototype

```
void webrtc::WebRtc_rdft(size_t n,int isgn,float * a,size_t * ip,float * w)
```

Комментарий исходника

```
Refer to fft4g.c for documentation.
```

<a id="sym-2003620"></a>

## WebRtcSpl_SqrtFloor

Source/ThirdParty/WebRTC/5414/Include/common_audio/third_party/spl_sqrt_floor/spl_sqrt_floor.h, строка 29 · prototype

```
int32_t WebRtcSpl_SqrtFloor(int32_t value)
```

Комментарий исходника

```

WebRtcSpl_SqrtFloor(...)

Returns the square root of the input value `value`. The precision of this
function is rounding down integer precision, i.e., sqrt(8) gives 2 as answer.
If `value` is a negative number then 0 is returned.

Algorithm:

An iterative 4 cylce/bit routine

Input:
- value     : Value to calculate sqrt of

Return value     : Result of the sqrt calculation
```

<a id="sym-2003621"></a>

## webrtc::Vad::~Vad

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/include/vad.h, строка 32 · prototype

```
webrtc::Vad::~Vad()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003622"></a>

## webrtc::Vad::VoiceActivity

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/include/vad.h, строка 37 · prototype

```
Activity webrtc::Vad::VoiceActivity(const int16_t * audio,size_t num_samples,int sample_rate_hz)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003623"></a>

## webrtc::Vad::Reset

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/include/vad.h, строка 42 · prototype

```
void webrtc::Vad::Reset()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003624"></a>

## webrtc::CreateVad

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/include/vad.h, строка 46 · prototype

```
std::unique_ptr<Vad> webrtc::CreateVad(Vad::Aggressiveness aggressiveness)
```

Комментарий исходника

```
Returns a Vad instance that's implemented on top of WebRtcVad.
```

<a id="sym-2003625"></a>

## WebRtcVad_Create

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/include/webrtc_vad.h, строка 29 · prototype

```
VadInst * WebRtcVad_Create(void)
```

Комментарий исходника

```
Creates an instance to the VAD structure.
```

<a id="sym-2003626"></a>

## WebRtcVad_Free

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/include/webrtc_vad.h, строка 34 · prototype

```
void WebRtcVad_Free(VadInst * handle)
```

Комментарий исходника

```
Frees the dynamic memory of a specified VAD instance.

- handle [i] : Pointer to VAD instance that should be freed.
```

<a id="sym-2003627"></a>

## WebRtcVad_Init

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/include/webrtc_vad.h, строка 42 · prototype

```
int WebRtcVad_Init(VadInst * handle)
```

Комментарий исходника

```
Initializes a VAD instance.

- handle [i/o] : Instance that should be initialized.

returns        : 0 - (OK),
-1 - (null pointer or Default mode could not be set).
```

<a id="sym-2003628"></a>

## WebRtcVad_set_mode

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/include/webrtc_vad.h, строка 55 · prototype

```
int WebRtcVad_set_mode(VadInst * handle,int mode)
```

Комментарий исходника

```
Sets the VAD operating mode. A more aggressive (higher mode) VAD is more
restrictive in reporting speech. Put in other words the probability of being
speech when the VAD returns 1 is increased with increasing mode. As a
consequence also the missed detection rate goes up.

- handle [i/o] : VAD instance.
- mode   [i]   : Aggressiveness mode (0, 1, 2, or 3).

returns        : 0 - (OK),
-1 - (null pointer, mode could not be set or the VAD instance
has not been initialized).
```

<a id="sym-2003629"></a>

## WebRtcVad_Process

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/include/webrtc_vad.h, строка 69 · prototype

```
int WebRtcVad_Process(VadInst * handle,int fs,const int16_t * audio_frame,size_t frame_length)
```

Комментарий исходника

```
Calculates a VAD decision for the `audio_frame`. For valid sampling rates
frame lengths, see the description of WebRtcVad_ValidRatesAndFrameLengths().

- handle       [i/o] : VAD Instance. Needs to be initialized by
WebRtcVad_Init() before call.
- fs           [i]   : Sampling frequency (Hz): 8000, 16000, or 32000
- audio_frame  [i]   : Audio frame buffer.
- frame_length [i]   : Length of audio frame buffer in number of samples.

returns              : 1 - (Active Voice),
0 - (Non-active Voice),
-1 - (Error)
```

<a id="sym-2003630"></a>

## WebRtcVad_ValidRateAndFrameLength

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/include/webrtc_vad.h, строка 81 · prototype

```
int WebRtcVad_ValidRateAndFrameLength(int rate,size_t frame_length)
```

Комментарий исходника

```
Checks for valid combinations of `rate` and `frame_length`. We support 10,
20 and 30 ms frames and the rates 8000, 16000 and 32000 Hz.

- rate         [i] : Sampling frequency (Hz).
- frame_length [i] : Speech frame buffer length in number of samples.

returns            : 0 - (valid combination), -1 - (invalid combination)
```

<a id="sym-2003631"></a>

## webrtc::MockVad::~MockVad

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/mock/mock_vad.h, строка 21 · function

```
webrtc::MockVad::~MockVad()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Die()
```

<a id="sym-2003632"></a>

## CONSTEXPR_INT

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_core.h, строка 27 · prototype

```
CONSTEXPR_INT(kNumChannels=6)
```

[Одноимённые определения макроса](macros.md#macro-189)

<a id="sym-2003633"></a>

## CONSTEXPR_INT

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_core.h, строка 28 · prototype

```
CONSTEXPR_INT(kNumGaussians=2)
```

[Одноимённые определения макроса](macros.md#macro-189)

<a id="sym-2003634"></a>

## CONSTEXPR_INT

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_core.h, строка 30 · prototype

```
CONSTEXPR_INT(kTableSize=kNumChannels * kNumGaussians)
```

[Одноимённые определения макроса](macros.md#macro-189)

<a id="sym-2003635"></a>

## CONSTEXPR_INT

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_core.h, строка 31 · prototype

```
CONSTEXPR_INT(kMinEnergy=10)
```

[Одноимённые определения макроса](macros.md#macro-189)

<a id="sym-2003636"></a>

## WebRtcVad_InitCore

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_core.h, строка 69 · prototype

```
int WebRtcVad_InitCore(VadInstT * self)
```

Комментарий исходника

```
Initializes the core VAD component. The default aggressiveness mode is
controlled by `kDefaultMode` in vad_core.c.

- self [i/o] : Instance that should be initialized

returns      : 0 (OK), -1 (null pointer in or if the default mode can't be
set)
```

<a id="sym-2003637"></a>

## WebRtcVad_set_mode_core

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_core.h, строка 88 · prototype

```
int WebRtcVad_set_mode_core(VadInstT * self,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003638"></a>

## WebRtcVad_CalcVad48khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_core.h, строка 110 · prototype

```
int WebRtcVad_CalcVad48khz(VadInstT * inst,const int16_t * speech_frame,size_t frame_length)
```

Комментарий исходника

```
**************************************************************************
WebRtcVad_CalcVad48khz(...)
WebRtcVad_CalcVad32khz(...)
WebRtcVad_CalcVad16khz(...)
WebRtcVad_CalcVad8khz(...)

Calculate probability for active speech and make VAD decision.

Input:
     - inst          : Instance that should be initialized
     - speech_frame  : Input speech frame
     - frame_length  : Number of input samples

Output:
     - inst          : Updated filter states etc.

Return value         : VAD decision
                       0 - No active speech
                       1-6 - Active speech
```

<a id="sym-2003639"></a>

## WebRtcVad_CalcVad32khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_core.h, строка 113 · prototype

```
int WebRtcVad_CalcVad32khz(VadInstT * inst,const int16_t * speech_frame,size_t frame_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003640"></a>

## WebRtcVad_CalcVad16khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_core.h, строка 116 · prototype

```
int WebRtcVad_CalcVad16khz(VadInstT * inst,const int16_t * speech_frame,size_t frame_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003641"></a>

## WebRtcVad_CalcVad8khz

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_core.h, строка 119 · prototype

```
int WebRtcVad_CalcVad8khz(VadInstT * inst,const int16_t * speech_frame,size_t frame_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003642"></a>

## WebRtcVad_CalculateFeatures

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_filterbank.h, строка 40 · prototype

```
int16_t WebRtcVad_CalculateFeatures(VadInstT * self,const int16_t * data_in,size_t data_length,int16_t * features)
```

Комментарий исходника

```
Takes `data_length` samples of `data_in` and calculates the logarithm of the
energy of each of the `kNumChannels` = 6 frequency bands used by the VAD:
80 Hz - 250 Hz
250 Hz - 500 Hz
500 Hz - 1000 Hz
1000 Hz - 2000 Hz
2000 Hz - 3000 Hz
3000 Hz - 4000 Hz

The values are given in Q4 and written to `features`. Further, an approximate
overall energy is returned. The return value is used in
WebRtcVad_GmmProbability() as a signal indicator, hence it is arbitrary above
the threshold `kMinEnergy`.

- self         [i/o] : State information of the VAD.
- data_in      [i]   : Input audio data, for feature extraction.
- data_length  [i]   : Audio data size, in number of samples.
- features     [o]   : 10 * log10(energy in each frequency band), Q4.
- returns            : Total energy of the signal (NOTE! This value is not
exact. It is only used in a comparison.)
```

<a id="sym-2003643"></a>

## WebRtcVad_GaussianProbability

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_gmm.h, строка 34 · prototype

```
int32_t WebRtcVad_GaussianProbability(int16_t input,int16_t mean,int16_t std,int16_t * delta)
```

Комментарий исходника

```
Calculates the probability for `input`, given that `input` comes from a
normal distribution with mean and standard deviation (`mean`, `std`).

Inputs:
- input         : input sample in Q4.
- mean          : mean input in the statistical model, Q7.
- std           : standard deviation, Q7.

Output:

- delta         : input used when updating the model, Q11.
`delta` = (`input` - `mean`) / `std`^2.

Return:
(probability for `input`) =
1 / `std` * exp(-(`input` - `mean`)^2 / (2 * `std`^2));
```

<a id="sym-2003644"></a>

## WebRtcVad_Downsampling

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_sp.h, строка 31 · prototype

```
void WebRtcVad_Downsampling(const int16_t * signal_in,int16_t * signal_out,int32_t * filter_state,size_t in_length)
```

Комментарий исходника

```
Downsamples the signal by a factor 2, eg. 32->16 or 16->8.

Inputs:
- signal_in     : Input signal.
- in_length     : Length of input signal in samples.

Input & Output:
- filter_state  : Current filter states of the two all-pass filters. The
`filter_state` is updated after all samples have been
processed.

Output:
- signal_out    : Downsampled signal (of length `in_length` / 2).
```

<a id="sym-2003645"></a>

## WebRtcVad_FindMinimum

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_sp.h, строка 50 · prototype

```
int16_t WebRtcVad_FindMinimum(VadInstT * handle,int16_t feature_value,int channel)
```

Комментарий исходника

```
Updates and returns the smoothed feature minimum. As minimum we use the
median of the five smallest feature values in a 100 frames long window.
As long as `handle->frame_counter` is zero, that is, we haven't received any
"valid" data, FindMinimum() outputs the default value of 1600.

Inputs:
- feature_value : New feature value to update with.
- channel       : Channel number.

Input & Output:
- handle        : State information of the VAD.

Returns:
: Smoothed minimum value for a moving window.
```

<a id="sym-2003646"></a>

## VadTest::VadTest

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_unittest.h, строка 40 · prototype

```
VadTest::VadTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003647"></a>

## VadTest::SetUp

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_unittest.h, строка 41 · prototype

```
void VadTest::SetUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003648"></a>

## VadTest::TearDown

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_unittest.h, строка 42 · prototype

```
void VadTest::TearDown()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003649"></a>

## VadTest::ValidRatesAndFrameLengths

Source/ThirdParty/WebRTC/5414/Include/common_audio/vad/vad_unittest.h, строка 45 · prototype

```
bool VadTest::ValidRatesAndFrameLengths(int rate,size_t frame_length)
```

Комментарий исходника

```
Returns true if the rate and frame length combination is valid.
```

<a id="sym-2003650"></a>

## webrtc::WavFile::~WavFile

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 29 · function

```
webrtc::WavFile::~WavFile()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-2003651"></a>

## webrtc::WavFile::sample_rate

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 31 · prototype

```
int webrtc::WavFile::sample_rate() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003652"></a>

## webrtc::WavFile::num_channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 32 · prototype

```
size_t webrtc::WavFile::num_channels() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003653"></a>

## webrtc::WavFile::num_samples

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 33 · prototype

```
size_t webrtc::WavFile::num_samples() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003654"></a>

## webrtc::WavWriter::WavWriter

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 42 · prototype

```
webrtc::WavWriter::WavWriter(absl::string_view filename,int sample_rate,size_t num_channels,SampleFormat sample_format=SampleFormat::kInt16)
```

Комментарий исходника

```
Opens a new WAV file for writing.
```

<a id="sym-2003655"></a>

## webrtc::WavWriter::WavWriter

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 46 · prototype

```
webrtc::WavWriter::WavWriter(FileWrapper file,int sample_rate,size_t num_channels,SampleFormat sample_format=SampleFormat::kInt16)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003656"></a>

## webrtc::WavWriter::~WavWriter

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 52 · function

```
webrtc::WavWriter::~WavWriter()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает Close()
```

<a id="sym-2003657"></a>

## webrtc::WavWriter::WavWriter

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 54 · prototype

```
webrtc::WavWriter::WavWriter(const WavWriter &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003658"></a>

## webrtc::WavWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 55 · prototype

```
WavWriter & webrtc::WavWriter::operator =(const WavWriter &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003659"></a>

## webrtc::WavWriter::WriteSamples

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 60 · prototype

```
void webrtc::WavWriter::WriteSamples(const float * samples,size_t num_samples)
```

Комментарий исходника

```
Write additional samples to the file. Each sample is in the range
[-32768.0,32767.0], and there must be the previously specified number of
interleaved channels.
```

<a id="sym-2003660"></a>

## webrtc::WavWriter::WriteSamples

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 61 · prototype

```
void webrtc::WavWriter::WriteSamples(const int16_t * samples,size_t num_samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003661"></a>

## webrtc::WavWriter::sample_rate

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 63 · function

```
int webrtc::WavWriter::sample_rate() const
```

AST · строки 63–63

```
63 Возвращает sample_rate_
```

<a id="sym-2003662"></a>

## webrtc::WavWriter::num_channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 64 · function

```
size_t webrtc::WavWriter::num_channels() const
```

AST · строки 64–64

```
64 Возвращает num_channels_
```

<a id="sym-2003663"></a>

## webrtc::WavWriter::num_samples

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 65 · function

```
size_t webrtc::WavWriter::num_samples() const
```

AST · строки 65–65

```
65 Возвращает num_samples_written_
```

<a id="sym-2003664"></a>

## webrtc::WavWriter::Close

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 68 · prototype

```
void webrtc::WavWriter::Close()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 52](symbols-2004.md#sym-2003656)

<a id="sym-2003665"></a>

## webrtc::WavReader::WavReader

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 80 · prototype

```
webrtc::WavReader::WavReader(absl::string_view filename)
```

Комментарий исходника

```
Opens an existing WAV file for reading.
```

<a id="sym-2003666"></a>

## webrtc::WavReader::WavReader

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 81 · prototype

```
webrtc::WavReader::WavReader(FileWrapper file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003667"></a>

## webrtc::WavReader::~WavReader

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 84 · function

```
webrtc::WavReader::~WavReader()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает Close()
```

<a id="sym-2003668"></a>

## webrtc::WavReader::WavReader

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 86 · prototype

```
webrtc::WavReader::WavReader(const WavReader &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003669"></a>

## webrtc::WavReader::operator =

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 87 · prototype

```
WavReader & webrtc::WavReader::operator =(const WavReader &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003670"></a>

## webrtc::WavReader::Reset

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 90 · prototype

```
void webrtc::WavReader::Reset()
```

Комментарий исходника

```
Resets position to the beginning of the file.
```

<a id="sym-2003671"></a>

## webrtc::WavReader::ReadSamples

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 94 · prototype

```
size_t webrtc::WavReader::ReadSamples(size_t num_samples,float * samples)
```

Комментарий исходника

```
Returns the number of samples read. If this is less than requested,
verifies that the end of the file was reached.
```

<a id="sym-2003672"></a>

## webrtc::WavReader::ReadSamples

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 95 · prototype

```
size_t webrtc::WavReader::ReadSamples(size_t num_samples,int16_t * samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003673"></a>

## webrtc::WavReader::sample_rate

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 97 · function

```
int webrtc::WavReader::sample_rate() const
```

AST · строки 97–97

```
97 Возвращает sample_rate_
```

<a id="sym-2003674"></a>

## webrtc::WavReader::num_channels

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 98 · function

```
size_t webrtc::WavReader::num_channels() const
```

AST · строки 98–98

```
98 Возвращает num_channels_
```

<a id="sym-2003675"></a>

## webrtc::WavReader::num_samples

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 99 · function

```
size_t webrtc::WavReader::num_samples() const
```

AST · строки 99–99

```
99 Возвращает num_samples_in_file_
```

<a id="sym-2003676"></a>

## webrtc::WavReader::Close

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_file.h, строка 102 · prototype

```
void webrtc::WavReader::Close()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-2004.md#sym-2003667)

<a id="sym-2003677"></a>

## webrtc::WavHeaderReader::Read

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_header.h, строка 26 · prototype

```
size_t webrtc::WavHeaderReader::Read(void * buf,size_t num_bytes)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003678"></a>

## webrtc::WavHeaderReader::SeekForward

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_header.h, строка 27 · prototype

```
bool webrtc::WavHeaderReader::SeekForward(uint32_t num_bytes)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003679"></a>

## webrtc::WavHeaderReader::~WavHeaderReader

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_header.h, строка 28 · prototype

```
webrtc::WavHeaderReader::~WavHeaderReader()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003680"></a>

## webrtc::WavHeaderReader::GetPosition

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_header.h, строка 29 · prototype

```
int64_t webrtc::WavHeaderReader::GetPosition()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003681"></a>

## webrtc::WavHeaderSize

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_header.h, строка 45 · function

```
size_t webrtc::WavHeaderSize(WavFormat format)
```

AST · строки 45–51

```
46 Если (format == WavFormat::kWavFormatPcm)
47   Возвращает kPcmWavHeaderSize
49 Вызывает RTC_CHECK_EQ(format, WavFormat::kWavFormatIeeeFloat)
50 Возвращает kIeeeFloatWavHeaderSize
```

<a id="sym-2003682"></a>

## webrtc::MaxWavHeaderSize

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_header.h, строка 54 · function

```
size_t webrtc::MaxWavHeaderSize()
```

AST · строки 54–57

```
55 Возвращает std::max(WavHeaderSize(WavFormat::kWavFormatPcm), WavHeaderSize(WavFormat::kWavFormatIeeeFloat))
```

<a id="sym-2003683"></a>

## webrtc::CheckWavParameters

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_header.h, строка 60 · prototype

```
bool webrtc::CheckWavParameters(size_t num_channels,int sample_rate,WavFormat format,size_t num_samples)
```

Комментарий исходника

```
Return true if the given parameters will make a well-formed WAV header.
```

<a id="sym-2003684"></a>

## webrtc::WriteWavHeader

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_header.h, строка 70 · prototype

```
void webrtc::WriteWavHeader(size_t num_channels,int sample_rate,WavFormat format,size_t num_samples,uint8_t * buf,size_t * header_size)
```

Комментарий исходника

```
Write a kWavHeaderSize bytes long WAV header to buf. The payload that
follows the header is supposed to have the specified number of interleaved
channels and contain the specified total number of samples of the specified
type. The size of the header is returned in header_size. CHECKs the input
parameters for validity.
```

<a id="sym-2003685"></a>

## webrtc::ReadWavHeader

Source/ThirdParty/WebRTC/5414/Include/common_audio/wav_header.h, строка 80 · prototype

```
bool webrtc::ReadWavHeader(WavHeaderReader * readable,size_t * num_channels,int * sample_rate,WavFormat * format,size_t * bytes_per_sample,size_t * num_samples,int64_t * data_start_pos)
```

Комментарий исходника

```
Read a WAV header from an implemented WavHeaderReader and parse the values
into the provided output parameters. WavHeaderReader is used because the
header can be variably sized. Returns false if the header is invalid.
```

<a id="sym-2003686"></a>

## webrtc::WindowGenerator::WindowGenerator

Source/ThirdParty/WebRTC/5414/Include/common_audio/window_generator.h, строка 21 · prototype

```
webrtc::WindowGenerator::WindowGenerator()
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003687"></a>

## webrtc::WindowGenerator::WindowGenerator

Source/ThirdParty/WebRTC/5414/Include/common_audio/window_generator.h, строка 22 · prototype

```
webrtc::WindowGenerator::WindowGenerator(const WindowGenerator &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003688"></a>

## webrtc::WindowGenerator::operator =

Source/ThirdParty/WebRTC/5414/Include/common_audio/window_generator.h, строка 23 · prototype

```
WindowGenerator & webrtc::WindowGenerator::operator =(const WindowGenerator &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003689"></a>

## webrtc::WindowGenerator::Hanning

Source/ThirdParty/WebRTC/5414/Include/common_audio/window_generator.h, строка 25 · prototype

```
void webrtc::WindowGenerator::Hanning(int length,float * window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003690"></a>

## webrtc::WindowGenerator::KaiserBesselDerived

Source/ThirdParty/WebRTC/5414/Include/common_audio/window_generator.h, строка 26 · prototype

```
void webrtc::WindowGenerator::KaiserBesselDerived(float alpha,size_t length,float * window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003691"></a>

## webrtc::FrameCounts::FrameCounts

Source/ThirdParty/WebRTC/5414/Include/common_video/frame_counts.h, строка 19 · function

```
webrtc::FrameCounts::FrameCounts()
```

AST · строки 19–19

```
19 Инициализирует — : key_frames(0), delta_frames(0)
19 Пустое тело функции.
```

<a id="sym-2003692"></a>

## webrtc::FrameCountObserver::~FrameCountObserver

Source/ThirdParty/WebRTC/5414/Include/common_video/frame_counts.h, строка 27 · function

```
webrtc::FrameCountObserver::~FrameCountObserver()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2003693"></a>

## webrtc::FrameCountObserver::FrameCountUpdated

Source/ThirdParty/WebRTC/5414/Include/common_video/frame_counts.h, строка 28 · prototype

```
void webrtc::FrameCountObserver::FrameCountUpdated(const FrameCounts & frame_counts,uint32_t ssrc)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003694"></a>

## webrtc::FrameRateEstimator::FrameRateEstimator

Source/ThirdParty/WebRTC/5414/Include/common_video/frame_rate_estimator.h, строка 37 · prototype

```
webrtc::FrameRateEstimator::FrameRateEstimator(TimeDelta averaging_window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003695"></a>

## webrtc::FrameRateEstimator::OnFrame

Source/ThirdParty/WebRTC/5414/Include/common_video/frame_rate_estimator.h, строка 41 · prototype

```
void webrtc::FrameRateEstimator::OnFrame(Timestamp time)
```

Комментарий исходника

```
Insert a frame, potentially culling old frames that falls outside the
averaging window.
```

<a id="sym-2003696"></a>

## webrtc::FrameRateEstimator::GetAverageFps

Source/ThirdParty/WebRTC/5414/Include/common_video/frame_rate_estimator.h, строка 44 · prototype

```
absl::optional<double> webrtc::FrameRateEstimator::GetAverageFps() const
```

Комментарий исходника

```
Get the current average FPS, based on the frames currently in the window.
```

<a id="sym-2003697"></a>

## webrtc::FrameRateEstimator::GetAverageFps

Source/ThirdParty/WebRTC/5414/Include/common_video/frame_rate_estimator.h, строка 47 · prototype

```
absl::optional<double> webrtc::FrameRateEstimator::GetAverageFps(Timestamp now)
```

Комментарий исходника

```
Move the window so it ends at `now`, and return the new fps estimate.
```

<a id="sym-2003698"></a>

## webrtc::FrameRateEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/common_video/frame_rate_estimator.h, строка 50 · prototype

```
void webrtc::FrameRateEstimator::Reset()
```

Комментарий исходника

```
Completely clear the averaging window.
```

<a id="sym-2003699"></a>

## webrtc::FrameRateEstimator::CullOld

Source/ThirdParty/WebRTC/5414/Include/common_video/frame_rate_estimator.h, строка 53 · prototype

```
void webrtc::FrameRateEstimator::CullOld(Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003700"></a>

## webrtc::FramerateController::FramerateController

Source/ThirdParty/WebRTC/5414/Include/common_video/framerate_controller.h, строка 24 · prototype

```
webrtc::FramerateController::FramerateController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003701"></a>

## webrtc::FramerateController::FramerateController

Source/ThirdParty/WebRTC/5414/Include/common_video/framerate_controller.h, строка 25 · prototype

```
webrtc::FramerateController::FramerateController(double max_framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003702"></a>

## webrtc::FramerateController::~FramerateController

Source/ThirdParty/WebRTC/5414/Include/common_video/framerate_controller.h, строка 26 · prototype

```
webrtc::FramerateController::~FramerateController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003703"></a>

## webrtc::FramerateController::SetMaxFramerate

Source/ThirdParty/WebRTC/5414/Include/common_video/framerate_controller.h, строка 29 · prototype

```
void webrtc::FramerateController::SetMaxFramerate(double max_framerate)
```

Комментарий исходника

```
Sets max framerate (default is maxdouble).
```

<a id="sym-2003704"></a>

## webrtc::FramerateController::GetMaxFramerate

Source/ThirdParty/WebRTC/5414/Include/common_video/framerate_controller.h, строка 30 · prototype

```
double webrtc::FramerateController::GetMaxFramerate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003705"></a>

## webrtc::FramerateController::ShouldDropFrame

Source/ThirdParty/WebRTC/5414/Include/common_video/framerate_controller.h, строка 33 · prototype

```
bool webrtc::FramerateController::ShouldDropFrame(int64_t in_timestamp_ns)
```

Комментарий исходника

```
Returns true if the frame should be dropped, false otherwise.
```

<a id="sym-2003706"></a>

## webrtc::FramerateController::Reset

Source/ThirdParty/WebRTC/5414/Include/common_video/framerate_controller.h, строка 35 · prototype

```
void webrtc::FramerateController::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003707"></a>

## webrtc::FramerateController::KeepFrame

Source/ThirdParty/WebRTC/5414/Include/common_video/framerate_controller.h, строка 37 · prototype

```
void webrtc::FramerateController::KeepFrame(int64_t in_timestamp_ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003708"></a>

## webrtc::CodecBufferUsage::CodecBufferUsage

Source/ThirdParty/WebRTC/5414/Include/common_video/generic_frame_descriptor/generic_frame_info.h, строка 27 · function

```
webrtc::CodecBufferUsage::CodecBufferUsage(int id,bool referenced,bool updated)
```

AST · строки 27–28

```
28 Инициализирует — : id(id), referenced(referenced), updated(updated)
28 Пустое тело функции.
```

<a id="sym-2003709"></a>

## webrtc::GenericFrameInfo::GenericFrameInfo

Source/ThirdParty/WebRTC/5414/Include/common_video/generic_frame_descriptor/generic_frame_info.h, строка 38 · prototype

```
webrtc::GenericFrameInfo::GenericFrameInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003710"></a>

## webrtc::GenericFrameInfo::GenericFrameInfo

Source/ThirdParty/WebRTC/5414/Include/common_video/generic_frame_descriptor/generic_frame_info.h, строка 39 · prototype

```
webrtc::GenericFrameInfo::GenericFrameInfo(const GenericFrameInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003711"></a>

## webrtc::GenericFrameInfo::~GenericFrameInfo

Source/ThirdParty/WebRTC/5414/Include/common_video/generic_frame_descriptor/generic_frame_info.h, строка 40 · prototype

```
webrtc::GenericFrameInfo::~GenericFrameInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003712"></a>

## webrtc::GenericFrameInfo::Builder::Builder

Source/ThirdParty/WebRTC/5414/Include/common_video/generic_frame_descriptor/generic_frame_info.h, строка 49 · prototype

```
webrtc::GenericFrameInfo::Builder::Builder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003713"></a>

## webrtc::GenericFrameInfo::Builder::~Builder

Source/ThirdParty/WebRTC/5414/Include/common_video/generic_frame_descriptor/generic_frame_info.h, строка 50 · prototype

```
webrtc::GenericFrameInfo::Builder::~Builder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003714"></a>

## webrtc::GenericFrameInfo::Builder::Build

Source/ThirdParty/WebRTC/5414/Include/common_video/generic_frame_descriptor/generic_frame_info.h, строка 52 · prototype

```
GenericFrameInfo webrtc::GenericFrameInfo::Builder::Build() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003715"></a>

## webrtc::GenericFrameInfo::Builder::T

Source/ThirdParty/WebRTC/5414/Include/common_video/generic_frame_descriptor/generic_frame_info.h, строка 53 · prototype

```
Builder & webrtc::GenericFrameInfo::Builder::T(int temporal_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003716"></a>

## webrtc::GenericFrameInfo::Builder::S

Source/ThirdParty/WebRTC/5414/Include/common_video/generic_frame_descriptor/generic_frame_info.h, строка 54 · prototype

```
Builder & webrtc::GenericFrameInfo::Builder::S(int spatial_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003717"></a>

## webrtc::GenericFrameInfo::Builder::Dtis

Source/ThirdParty/WebRTC/5414/Include/common_video/generic_frame_descriptor/generic_frame_info.h, строка 55 · prototype

```
Builder & webrtc::GenericFrameInfo::Builder::Dtis(absl::string_view indication_symbols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003718"></a>

## webrtc::H264BitstreamParser::H264BitstreamParser

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/h264_bitstream_parser.h, строка 31 · prototype

```
webrtc::H264BitstreamParser::H264BitstreamParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003719"></a>

## webrtc::H264BitstreamParser::ParseBitstream

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/h264_bitstream_parser.h, строка 34 · prototype

```
void webrtc::H264BitstreamParser::ParseBitstream(rtc::ArrayView<const uint8_t> bitstream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003720"></a>

## webrtc::H264BitstreamParser::GetLastSliceQp

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/h264_bitstream_parser.h, строка 35 · prototype

```
absl::optional<int> webrtc::H264BitstreamParser::GetLastSliceQp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003721"></a>

## webrtc::H264BitstreamParser::ParseSlice

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/h264_bitstream_parser.h, строка 43 · prototype

```
void webrtc::H264BitstreamParser::ParseSlice(const uint8_t * slice,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003722"></a>

## webrtc::H264BitstreamParser::ParseNonParameterSetNalu

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/h264_bitstream_parser.h, строка 44 · prototype

```
Result webrtc::H264BitstreamParser::ParseNonParameterSetNalu(const uint8_t * source,size_t source_length,uint8_t nalu_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003723"></a>

## webrtc::H264::FindNaluIndices

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/h264_common.h, строка 62 · prototype

```
std::vector<NaluIndex> webrtc::H264::FindNaluIndices(const uint8_t * buffer,size_t buffer_size)
```

Комментарий исходника

```
Returns a vector of the NALU indices in the given buffer.
```

<a id="sym-2003724"></a>

## webrtc::H264::ParseNaluType

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/h264_common.h, строка 66 · prototype

```
NaluType webrtc::H264::ParseNaluType(uint8_t data)
```

Комментарий исходника

```
Get the NAL type from the header byte immediately following start sequence.
```

<a id="sym-2003725"></a>

## webrtc::H264::ParseRbsp

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/h264_common.h, строка 82 · prototype

```
std::vector<uint8_t> webrtc::H264::ParseRbsp(const uint8_t * data,size_t length)
```

Комментарий исходника

```
Parse the given data and remove any emulation byte escaping.
```

<a id="sym-2003726"></a>

## webrtc::H264::WriteRbsp

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/h264_common.h, строка 87 · prototype

```
void webrtc::H264::WriteRbsp(const uint8_t * bytes,size_t length,rtc::Buffer * destination)
```

Комментарий исходника

```
Write the given data to the destination buffer, inserting and emulation
bytes in order to escape any data the could be interpreted as a start
sequence.
```

<a id="sym-2003727"></a>

## webrtc::PpsParser::PpsState::PpsState

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/pps_parser.h, строка 28 · prototype

```
webrtc::PpsParser::PpsState::PpsState()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003728"></a>

## webrtc::PpsParser::ParsePps

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/pps_parser.h, строка 41 · prototype

```
absl::optional<PpsState> webrtc::PpsParser::ParsePps(const uint8_t * data,size_t length)
```

Комментарий исходника

```
Unpack RBSP and parse PPS state from the supplied buffer.
```

<a id="sym-2003729"></a>

## webrtc::PpsParser::ParsePpsIds

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/pps_parser.h, строка 43 · prototype

```
bool webrtc::PpsParser::ParsePpsIds(const uint8_t * data,size_t length,uint32_t * pps_id,uint32_t * sps_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003730"></a>

## webrtc::PpsParser::ParsePpsIdFromSlice

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/pps_parser.h, строка 48 · prototype

```
absl::optional<uint32_t> webrtc::PpsParser::ParsePpsIdFromSlice(const uint8_t * data,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003731"></a>

## webrtc::PpsParser::ParseInternal

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/pps_parser.h, строка 54 · prototype

```
absl::optional<PpsState> webrtc::PpsParser::ParseInternal(rtc::ArrayView<const uint8_t> buffer)
```

Комментарий исходника

```
Parse the PPS state, for a buffer where RBSP decoding has already been
performed.
```

<a id="sym-2003732"></a>

## webrtc::SpsParser::SpsState::SpsState

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/sps_parser.h, строка 25 · prototype

```
webrtc::SpsParser::SpsState::SpsState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003733"></a>

## webrtc::SpsParser::SpsState::SpsState

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/sps_parser.h, строка 26 · prototype

```
webrtc::SpsParser::SpsState::SpsState(const SpsState &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003734"></a>

## webrtc::SpsParser::SpsState::~SpsState

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/sps_parser.h, строка 27 · prototype

```
webrtc::SpsParser::SpsState::~SpsState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003735"></a>

## webrtc::SpsParser::ParseSps

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/sps_parser.h, строка 43 · prototype

```
absl::optional<SpsState> webrtc::SpsParser::ParseSps(const uint8_t * data,size_t length)
```

Комментарий исходника

```
Unpack RBSP and parse SPS state from the supplied buffer.
```

<a id="sym-2003736"></a>

## webrtc::SpsParser::ParseSpsUpToVui

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/sps_parser.h, строка 48 · prototype

```
absl::optional<SpsState> webrtc::SpsParser::ParseSpsUpToVui(BitstreamReader & reader)
```

Комментарий исходника

```
Parse the SPS state, up till the VUI part, for a buffer where RBSP
decoding has already been performed.
```

<a id="sym-2003737"></a>

## webrtc::SpsVuiRewriter::ParseAndRewriteSps

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/sps_vui_rewriter.h, строка 45 · prototype

```
ParseResult webrtc::SpsVuiRewriter::ParseAndRewriteSps(const uint8_t * buffer,size_t length,absl::optional<SpsParser::SpsState> * sps,const ColorSpace * color_space,rtc::Buffer * destination,Direction Direction)
```

Комментарий исходника

```
Parses an SPS block and if necessary copies it and rewrites the VUI.
Returns kFailure on failure, kParseOk if parsing succeeded and no update
was necessary and kParsedAndModified if an updated copy of buffer was
written to destination. destination may be populated with some data even if
no rewrite was necessary, but the end offset should remain unchanged.
Unless parsing fails, the sps parameter will be populated with the parsed
SPS state. This function assumes that any previous headers
(NALU start, type, Stap-A, etc) have already been parsed and that RBSP
decoding has been performed.
```

<a id="sym-2003738"></a>

## webrtc::SpsVuiRewriter::ParseOutgoingBitstreamAndRewrite

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/sps_vui_rewriter.h, строка 55 · prototype

```
rtc::Buffer webrtc::SpsVuiRewriter::ParseOutgoingBitstreamAndRewrite(rtc::ArrayView<const uint8_t> buffer,const ColorSpace * color_space)
```

Комментарий исходника

```
Parses NAL units from `buffer`, strips AUD blocks and rewrites VUI in SPS
blocks if necessary.
```

<a id="sym-2003739"></a>

## webrtc::SpsVuiRewriter::ParseAndRewriteSps

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/sps_vui_rewriter.h, строка 60 · prototype

```
ParseResult webrtc::SpsVuiRewriter::ParseAndRewriteSps(const uint8_t * buffer,size_t length,absl::optional<SpsParser::SpsState> * sps,const ColorSpace * color_space,rtc::Buffer * destination)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003740"></a>

## webrtc::SpsVuiRewriter::UpdateStats

Source/ThirdParty/WebRTC/5414/Include/common_video/h264/sps_vui_rewriter.h, строка 67 · prototype

```
void webrtc::SpsVuiRewriter::UpdateStats(ParseResult result,Direction direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003741"></a>

## webrtc::BitrateAdjuster::BitrateAdjuster

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 33 · prototype

```
webrtc::BitrateAdjuster::BitrateAdjuster(float min_adjusted_bitrate_pct,float max_adjusted_bitrate_pct)
```

Комментарий исходника

```
min_adjusted_bitrate_pct and max_adjusted_bitrate_pct are the lower and
upper bound outputted adjusted bitrates as a percentage of the target
bitrate.
```

<a id="sym-2003742"></a>

## webrtc::BitrateAdjuster::~BitrateAdjuster

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 35 · function

```
webrtc::BitrateAdjuster::~BitrateAdjuster()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-2003743"></a>

## webrtc::BitrateAdjuster::SetTargetBitrateBps

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 44 · prototype

```
void webrtc::BitrateAdjuster::SetTargetBitrateBps(uint32_t bitrate_bps)
```

Комментарий исходника

```
Sets the desired bitrate in bps (bits per second).
Should be called at least once before Update.
```

<a id="sym-2003744"></a>

## webrtc::BitrateAdjuster::GetTargetBitrateBps

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 45 · prototype

```
uint32_t webrtc::BitrateAdjuster::GetTargetBitrateBps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003745"></a>

## webrtc::BitrateAdjuster::GetAdjustedBitrateBps

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 48 · prototype

```
uint32_t webrtc::BitrateAdjuster::GetAdjustedBitrateBps() const
```

Комментарий исходника

```
Returns the adjusted bitrate in bps.
```

<a id="sym-2003746"></a>

## webrtc::BitrateAdjuster::GetEstimatedBitrateBps

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 51 · prototype

```
absl::optional<uint32_t> webrtc::BitrateAdjuster::GetEstimatedBitrateBps()
```

Комментарий исходника

```
Returns what we think the current bitrate is.
```

<a id="sym-2003747"></a>

## webrtc::BitrateAdjuster::Update

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 56 · prototype

```
void webrtc::BitrateAdjuster::Update(size_t frame_size)
```

Комментарий исходника

```
This should be called after each frame is encoded. The timestamp at which
it is called is used to estimate the output bitrate of the encoder.
Should be called from only one thread.
```

<a id="sym-2003748"></a>

## webrtc::BitrateAdjuster::IsWithinTolerance

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 60 · prototype

```
bool webrtc::BitrateAdjuster::IsWithinTolerance(uint32_t bitrate_bps,uint32_t target_bitrate_bps)
```

Комментарий исходника

```
Returns true if the bitrate is within kBitrateTolerancePct of bitrate_bps.
```

<a id="sym-2003749"></a>

## webrtc::BitrateAdjuster::GetMinAdjustedBitrateBps

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 63 · prototype

```
uint32_t webrtc::BitrateAdjuster::GetMinAdjustedBitrateBps() const
```

Комментарий исходника

```
Returns smallest possible adjusted value.
```

<a id="sym-2003750"></a>

## webrtc::BitrateAdjuster::GetMaxAdjustedBitrateBps

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 66 · prototype

```
uint32_t webrtc::BitrateAdjuster::GetMaxAdjustedBitrateBps() const
```

Комментарий исходника

```
Returns largest possible adjusted value.
```

<a id="sym-2003751"></a>

## webrtc::BitrateAdjuster::Reset

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 69 · prototype

```
void webrtc::BitrateAdjuster::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003752"></a>

## webrtc::BitrateAdjuster::UpdateBitrate

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 70 · prototype

```
void webrtc::BitrateAdjuster::UpdateBitrate(uint32_t current_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003753"></a>

## webrtc::BitrateAdjuster::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 77 · prototype

```
volatile uint32_t target_bitrate_bps_ webrtc::BitrateAdjuster::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The bitrate we want.
```

<a id="sym-2003754"></a>

## webrtc::BitrateAdjuster::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 79 · prototype

```
volatile uint32_t adjusted_bitrate_bps_ webrtc::BitrateAdjuster::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The bitrate we use to get what we want.
```

<a id="sym-2003755"></a>

## webrtc::BitrateAdjuster::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 81 · prototype

```
volatile uint32_t last_adjusted_target_bitrate_bps_ webrtc::BitrateAdjuster::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The target bitrate that the adjusted bitrate was computed from.
```

<a id="sym-2003756"></a>

## webrtc::BitrateAdjuster::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 83 · prototype

```
RateStatistics bitrate_tracker_ webrtc::BitrateAdjuster::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Used to estimate bitrate.
```

<a id="sym-2003757"></a>

## webrtc::BitrateAdjuster::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 85 · prototype

```
uint32_t last_bitrate_update_time_ms_ webrtc::BitrateAdjuster::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The last time we tried to adjust the bitrate.
```

<a id="sym-2003758"></a>

## webrtc::BitrateAdjuster::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/common_video/include/bitrate_adjuster.h, строка 87 · prototype

```
uint32_t frames_since_last_update_ webrtc::BitrateAdjuster::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The number of frames since the last time we tried to adjust the bitrate.
```

<a id="sym-2003759"></a>

## webrtc::WrapI420Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer.h, строка 23 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::WrapI420Buffer(int width,int height,const uint8_t * y_plane,int y_stride,const uint8_t * u_plane,int u_stride,const uint8_t * v_plane,int v_stride,std::function<void ()> no_longer_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003760"></a>

## webrtc::WrapI422Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer.h, строка 34 · prototype

```
rtc::scoped_refptr<I422BufferInterface> webrtc::WrapI422Buffer(int width,int height,const uint8_t * y_plane,int y_stride,const uint8_t * u_plane,int u_stride,const uint8_t * v_plane,int v_stride,std::function<void ()> no_longer_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003761"></a>

## webrtc::WrapI444Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer.h, строка 45 · prototype

```
rtc::scoped_refptr<I444BufferInterface> webrtc::WrapI444Buffer(int width,int height,const uint8_t * y_plane,int y_stride,const uint8_t * u_plane,int u_stride,const uint8_t * v_plane,int v_stride,std::function<void ()> no_longer_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003762"></a>

## webrtc::WrapI420ABuffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer.h, строка 56 · prototype

```
rtc::scoped_refptr<I420ABufferInterface> webrtc::WrapI420ABuffer(int width,int height,const uint8_t * y_plane,int y_stride,const uint8_t * u_plane,int u_stride,const uint8_t * v_plane,int v_stride,const uint8_t * a_plane,int a_stride,std::function<void ()> no_longer_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003763"></a>

## webrtc::WrapYuvBuffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer.h, строка 69 · prototype

```
rtc::scoped_refptr<PlanarYuvBuffer> webrtc::WrapYuvBuffer(VideoFrameBuffer::Type type,int width,int height,const uint8_t * y_plane,int y_stride,const uint8_t * u_plane,int u_stride,const uint8_t * v_plane,int v_stride,std::function<void ()> no_longer_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003764"></a>

## webrtc::WrapI010Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer.h, строка 81 · prototype

```
rtc::scoped_refptr<I010BufferInterface> webrtc::WrapI010Buffer(int width,int height,const uint16_t * y_plane,int y_stride,const uint16_t * u_plane,int u_stride,const uint16_t * v_plane,int v_stride,std::function<void ()> no_longer_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003765"></a>

## webrtc::WrapI210Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer.h, строка 92 · prototype

```
rtc::scoped_refptr<I210BufferInterface> webrtc::WrapI210Buffer(int width,int height,const uint16_t * y_plane,int y_stride,const uint16_t * u_plane,int u_stride,const uint16_t * v_plane,int v_stride,std::function<void ()> no_longer_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003766"></a>

## webrtc::VideoFrameBufferPool::VideoFrameBufferPool

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 40 · prototype

```
webrtc::VideoFrameBufferPool::VideoFrameBufferPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003767"></a>

## webrtc::VideoFrameBufferPool::VideoFrameBufferPool

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 41 · prototype

```
webrtc::VideoFrameBufferPool::VideoFrameBufferPool(bool zero_initialize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003768"></a>

## webrtc::VideoFrameBufferPool::VideoFrameBufferPool

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 42 · prototype

```
webrtc::VideoFrameBufferPool::VideoFrameBufferPool(bool zero_initialize,size_t max_number_of_buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003769"></a>

## webrtc::VideoFrameBufferPool::~VideoFrameBufferPool

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 43 · prototype

```
webrtc::VideoFrameBufferPool::~VideoFrameBufferPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003770"></a>

## webrtc::VideoFrameBufferPool::CreateI420Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 48 · prototype

```
rtc::scoped_refptr<I420Buffer> webrtc::VideoFrameBufferPool::CreateI420Buffer(int width,int height)
```

Комментарий исходника

```
Returns a buffer from the pool. If no suitable buffer exist in the pool
and there are less than `max_number_of_buffers` pending, a buffer is
created. Returns null otherwise.
```

<a id="sym-2003771"></a>

## webrtc::VideoFrameBufferPool::CreateI422Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 49 · prototype

```
rtc::scoped_refptr<I422Buffer> webrtc::VideoFrameBufferPool::CreateI422Buffer(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003772"></a>

## webrtc::VideoFrameBufferPool::CreateI444Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 50 · prototype

```
rtc::scoped_refptr<I444Buffer> webrtc::VideoFrameBufferPool::CreateI444Buffer(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003773"></a>

## webrtc::VideoFrameBufferPool::CreateI010Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 51 · prototype

```
rtc::scoped_refptr<I010Buffer> webrtc::VideoFrameBufferPool::CreateI010Buffer(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003774"></a>

## webrtc::VideoFrameBufferPool::CreateI210Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 52 · prototype

```
rtc::scoped_refptr<I210Buffer> webrtc::VideoFrameBufferPool::CreateI210Buffer(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003775"></a>

## webrtc::VideoFrameBufferPool::CreateNV12Buffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 53 · prototype

```
rtc::scoped_refptr<NV12Buffer> webrtc::VideoFrameBufferPool::CreateNV12Buffer(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003776"></a>

## webrtc::VideoFrameBufferPool::Resize

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 58 · prototype

```
bool webrtc::VideoFrameBufferPool::Resize(size_t max_number_of_buffers)
```

Комментарий исходника

```
Changes the max amount of buffers in the pool to the new value.
Returns true if change was successful and false if the amount of already
allocated buffers is bigger than new value.
```

<a id="sym-2003777"></a>

## webrtc::VideoFrameBufferPool::Release

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 62 · prototype

```
void webrtc::VideoFrameBufferPool::Release()
```

Комментарий исходника

```
Clears buffers_ and detaches the thread checker so that it can be reused
later from another thread.
```

<a id="sym-2003778"></a>

## webrtc::VideoFrameBufferPool::GetExistingBuffer

Source/ThirdParty/WebRTC/5414/Include/common_video/include/video_frame_buffer_pool.h, строка 66 · prototype

```
rtc::scoped_refptr<VideoFrameBuffer> webrtc::VideoFrameBufferPool::GetExistingBuffer(int width,int height,VideoFrameBuffer::Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003779"></a>

## webrtc::CalcBufferSize

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 55 · prototype

```
size_t webrtc::CalcBufferSize(VideoType type,int width,int height)
```

Комментарий исходника

```
Calculate the required buffer size.
Input:
- type         :The type of the designated video frame.
- width        :frame width in pixels.
- height       :frame height in pixels.
Return value:    :The required size in bytes to accommodate the specified
video frame.
```

<a id="sym-2003780"></a>

## webrtc::ExtractBuffer

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 65 · prototype

```
int webrtc::ExtractBuffer(const rtc::scoped_refptr<I420BufferInterface> & input_frame,size_t size,uint8_t * buffer)
```

Комментарий исходника

```
Extract buffer from VideoFrame or I420BufferInterface (consecutive
planes, no stride)
Input:
- frame       : Reference to video frame.
- size        : pointer to the size of the allocated buffer. If size is
insufficient, an error will be returned.
- buffer      : Pointer to buffer
Return value: length of buffer if OK, < 0 otherwise.
```

<a id="sym-2003781"></a>

## webrtc::ExtractBuffer

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 68 · prototype

```
int webrtc::ExtractBuffer(const VideoFrame & input_frame,size_t size,uint8_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003782"></a>

## webrtc::ConvertFromI420

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 77 · prototype

```
int webrtc::ConvertFromI420(const VideoFrame & src_frame,VideoType dst_video_type,int dst_sample_size,uint8_t * dst_frame)
```

Комментарий исходника

```
Convert From I420
Input:
- src_frame        : Reference to a source frame.
- dst_video_type   : Type of output video.
- dst_sample_size  : Required only for the parsing of MJPG.
- dst_frame        : Pointer to a destination frame.
Return value: 0 if OK, < 0 otherwise.
It is assumed that source and destination have equal height.
```

<a id="sym-2003783"></a>

## webrtc::ScaleVideoFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 82 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::ScaleVideoFrameBuffer(const I420BufferInterface & source,int dst_width,int dst_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003784"></a>

## webrtc::I420SSE

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 87 · prototype

```
double webrtc::I420SSE(const I420BufferInterface & ref_buffer,const I420BufferInterface & test_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003785"></a>

## webrtc::I420PSNR

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 92 · prototype

```
double webrtc::I420PSNR(const VideoFrame * ref_frame,const VideoFrame * test_frame)
```

Комментарий исходника

```
Compute PSNR for an I420 frame (all planes).
Returns the PSNR in decibel, to a maximum of kPerfectPSNR.
```

<a id="sym-2003786"></a>

## webrtc::I420PSNR

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 93 · prototype

```
double webrtc::I420PSNR(const I420BufferInterface & ref_buffer,const I420BufferInterface & test_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003787"></a>

## webrtc::I420WeightedPSNR

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 106 · prototype

```
double webrtc::I420WeightedPSNR(const I420BufferInterface & ref_buffer,const I420BufferInterface & test_buffer)
```

Комментарий исходника

```
Computes the weighted PSNR-YUV for an I420 buffer.

For the definition and motivation, see
J. Ohm, G. J. Sullivan, H. Schwarz, T. K. Tan and T. Wiegand,
"Comparison of the Coding Efficiency of Video Coding Standards—Including
High Efficiency Video Coding (HEVC)," in IEEE Transactions on Circuits and
Systems for Video Technology, vol. 22, no. 12, pp. 1669-1684, Dec. 2012
doi: 10.1109/TCSVT.2012.2221192.

Returns the PSNR-YUV in decibel, to a maximum of kPerfectPSNR.
```

<a id="sym-2003788"></a>

## webrtc::I420SSIM

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 110 · prototype

```
double webrtc::I420SSIM(const VideoFrame * ref_frame,const VideoFrame * test_frame)
```

Комментарий исходника

```
Compute SSIM for an I420 frame (all planes).
```

<a id="sym-2003789"></a>

## webrtc::I420SSIM

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 111 · prototype

```
double webrtc::I420SSIM(const I420BufferInterface & ref_buffer,const I420BufferInterface & test_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003790"></a>

## webrtc::NV12Scale

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 119 · prototype

```
void webrtc::NV12Scale(uint8_t * tmp_buffer,const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,int src_width,int src_height,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int dst_width,int dst_height)
```

Комментарий исходника

```
Helper function for scaling NV12 to NV12.
If the `src_width` and `src_height` matches the `dst_width` and `dst_height`,
then `tmp_buffer` is not used. In other cases, the minimum size of
`tmp_buffer` should be:
(src_width/2) * (src_height/2) * 2 + (dst_width/2) * (dst_height/2) * 2
```

<a id="sym-2003791"></a>

## webrtc::NV12ToI420Scaler::NV12ToI420Scaler

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 138 · prototype

```
webrtc::NV12ToI420Scaler::NV12ToI420Scaler()
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается NV12ToI420Scaler(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2003792"></a>

## webrtc::NV12ToI420Scaler::~NV12ToI420Scaler

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 139 · prototype

```
webrtc::NV12ToI420Scaler::~NV12ToI420Scaler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003793"></a>

## webrtc::NV12ToI420Scaler::NV12ToI420Scale

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 140 · prototype

```
void webrtc::NV12ToI420Scaler::NV12ToI420Scale(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,int src_width,int src_height,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int dst_width,int dst_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003794"></a>

## webrtc::ConvertVideoType

Source/ThirdParty/WebRTC/5414/Include/common_video/libyuv/include/webrtc_libyuv.h, строка 160 · prototype

```
int webrtc::ConvertVideoType(VideoType video_type)
```

Комментарий исходника

```
Convert VideoType to libyuv FourCC type
```

<a id="sym-2003795"></a>

## webrtc::CreateTestHdrMetadata

Source/ThirdParty/WebRTC/5414/Include/common_video/test/utilities.h, строка 21 · prototype

```
HdrMetadata webrtc::CreateTestHdrMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003796"></a>

## webrtc::CreateTestColorSpace

Source/ThirdParty/WebRTC/5414/Include/common_video/test/utilities.h, строка 22 · prototype

```
ColorSpace webrtc::CreateTestColorSpace(bool with_hdr_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003797"></a>

## webrtc::CreatePacketInfos

Source/ThirdParty/WebRTC/5414/Include/common_video/test/utilities.h, строка 23 · prototype

```
RtpPacketInfos webrtc::CreatePacketInfos(size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003798"></a>

## webrtc::BitWriter::BitWriter

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/bit_writer.h, строка 30 · function

```
webrtc::BitWriter::BitWriter(size_t byte_count)
```

AST · строки 30–36

```
31 Инициализирует — : buffer_(byte_count, '\0'), bit_writer_(reinterpret_cast<uint8_t*>(&buffer_[0]), buffer_.size()), written_bits_(0), valid_(true)
35 Вызывает RTC_DCHECK_GT(byte_count, 0)
```

<a id="sym-2003799"></a>

## webrtc::BitWriter::BitWriter

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/bit_writer.h, строка 38 · prototype

```
webrtc::BitWriter::BitWriter(const BitWriter &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2003800"></a>

## webrtc::BitWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/bit_writer.h, строка 39 · prototype

```
BitWriter & webrtc::BitWriter::operator =(const BitWriter &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2003801"></a>

## webrtc::BitWriter::WriteBits

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/bit_writer.h, строка 41 · prototype

```
void webrtc::BitWriter::WriteBits(uint64_t val,size_t bit_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003802"></a>

## webrtc::BitWriter::WriteBits

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/bit_writer.h, строка 43 · prototype

```
void webrtc::BitWriter::WriteBits(absl::string_view input)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003803"></a>

## webrtc::BitWriter::GetString

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/bit_writer.h, строка 47 · prototype

```
std::string webrtc::BitWriter::GetString()
```

Комментарий исходника

```
Returns everything that was written so far.
Nothing more may be written after this is called.
```

<a id="sym-2003804"></a>

## webrtc::EncodeBlobs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/blob_encoding.h, строка 47 · prototype

```
std::string webrtc::EncodeBlobs(const std::vector<std::string> & blobs)
```

Комментарий исходника

```
Encode/decode a sequence of strings, whose length is not known to be
discernable from the blob itself (i.e. without being transmitted OOB),
in a way that would allow us to separate them again on the decoding side.
The number of blobs is assumed to be transmitted OOB. For example, if
multiple sequences of different blobs are sent, but all sequences contain
the same number of blobs, it is beneficial to not encode the number of blobs.

EncodeBlobs() must be given a non-empty vector. The blobs themselves may
be equal to "", though.
EncodeBlobs() may not fail.
EncodeBlobs() never returns the empty string.

Calling DecodeBlobs() on an empty string, or with `num_of_blobs` set to 0,
is an error.
DecodeBlobs() returns an empty vector if it fails, e.g. due to a mismatch
between `num_of_blobs` and `encoded_blobs`, which can happen if
`encoded_blobs` is corrupted.
When successful, DecodeBlobs() returns a vector of string_view objects,
which refer to the original input (`encoded_blobs`), and therefore may
not outlive it.

Note that the returned std::string might have been reserved for significantly
more memory than it ends up using. If the caller to EncodeBlobs() intends
to store the result long-term, they should consider shrink_to_fit()-ing it.
```

<a id="sym-2003805"></a>

## webrtc::DecodeBlobs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/blob_encoding.h, строка 48 · prototype

```
std::vector<absl::string_view> webrtc::DecodeBlobs(absl::string_view encoded_blobs,size_t num_of_blobs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003806"></a>

## webrtc::EncodeDeltas

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/delta_encoding.h, строка 32 · prototype

```
std::string webrtc::EncodeDeltas(absl::optional<uint64_t> base,const std::vector<absl::optional<uint64_t>> & values)
```

Комментарий исходника

```
Encode `values` as a sequence of deltas following on `base` and return it.
If all of the values were equal to the base, an empty string will be
returned; this is a valid encoding of that edge case.
`base` is not guaranteed to be written into `output`, and must therefore
be provided separately to the decoder.
This function never fails.
TODO(eladalon): Split into optional and non-optional variants (efficiency).
```

<a id="sym-2003807"></a>

## webrtc::DecodeDeltas

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/delta_encoding.h, строка 42 · prototype

```
std::vector<absl::optional<uint64_t>> webrtc::DecodeDeltas(absl::string_view input,absl::optional<uint64_t> base,size_t num_of_deltas)
```

Комментарий исходника

```
EncodeDeltas() and DecodeDeltas() are inverse operations;
invoking DecodeDeltas() over the output of EncodeDeltas(), will return
the input originally given to EncodeDeltas().
`num_of_deltas` must be greater than zero. If input is not a valid encoding
of `num_of_deltas` elements based on `base`, the function returns an empty
vector, which signals an error.
TODO(eladalon): Split into optional and non-optional variants (efficiency).
```

<a id="sym-2003808"></a>

## webrtc::RtcEventLogEncoder::~RtcEventLogEncoder

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder.h, строка 23 · prototype

```
webrtc::RtcEventLogEncoder::~RtcEventLogEncoder()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003809"></a>

## webrtc::RtcEventLogEncoder::EncodeLogStart

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder.h, строка 25 · prototype

```
std::string webrtc::RtcEventLogEncoder::EncodeLogStart(int64_t timestamp_us,int64_t utc_time_us)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003810"></a>

## webrtc::RtcEventLogEncoder::EncodeLogEnd

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder.h, строка 27 · prototype

```
std::string webrtc::RtcEventLogEncoder::EncodeLogEnd(int64_t timestamp_us)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003811"></a>

## webrtc::RtcEventLogEncoder::EncodeBatch

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder.h, строка 29 · prototype

```
std::string webrtc::RtcEventLogEncoder::EncodeBatch(std::deque<std::unique_ptr<RtcEvent>>::const_iterator begin,std::deque<std::unique_ptr<RtcEvent>>::const_iterator end)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2003812"></a>

## webrtc::ConvertPacketLossFractionToProtoFormat

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_common.h, строка 24 · prototype

```
uint32_t webrtc::ConvertPacketLossFractionToProtoFormat(float packet_loss_fraction)
```

Комментарий исходника

```
Convert between the packet fraction loss (a floating point number in
the range [0.0, 1.0]), and a uint32_t with up to a fixed number of bits.
The latter can be more efficiently stored in a protobuf and/or delta-encoded.
```

<a id="sym-2003813"></a>

## webrtc::ParsePacketLossFractionFromProtoFormat

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_common.h, строка 25 · prototype

```
bool webrtc::ParsePacketLossFractionFromProtoFormat(uint32_t proto_packet_loss_fraction,float * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003814"></a>

## webrtc_event_logging::ToUnsigned

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_common.h, строка 36 · function

```
uint64_t webrtc_event_logging::ToUnsigned(T y)
```

AST · строки 36–56

```
37 Операция — static_assert(std::is_integral<T>::value, "");
38 Операция — static_assert(std::is_signed<T>::value, "");
41 Операция — static_assert(std::numeric_limits<T>::digits < 64, "");
43 Объявляет — constexpr T MIN_T = std::numeric_limits<T>::min();
44 Объявляет — constexpr T MAX_T = std::numeric_limits<T>::max();
46 Операция — static_assert(MAX_T + MIN_T + 1 >= 0, "MAX_T >= abs(MIN_T) - 1");
48 Если (y >= 0)
49   Возвращает static_cast<uint64_t>(y)
50 Иначе
54   Возвращает static_cast<uint64_t>(MAX_T) + 1 + static_cast<uint64_t>(y - MIN_T)
```

<a id="sym-2003815"></a>

## webrtc_event_logging::ToSigned

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_common.h, строка 64 · function

```
bool webrtc_event_logging::ToSigned(uint64_t x,T * y)
```

AST · строки 64–89

```
65 Операция — static_assert(std::is_integral<T>::value, "");
66 Операция — static_assert(std::is_signed<T>::value, "");
69 Операция — static_assert(std::numeric_limits<T>::digits < 64, "");
71 Объявляет — constexpr T MIN_T = std::numeric_limits<T>::min();
72 Объявляет — constexpr T MAX_T = std::numeric_limits<T>::max();
74 Операция — using UNSIGNED_T = typename std::make_unsigned<T>::type;
75 Объявляет — constexpr auto MAX_UNSIGNED_T = std::numeric_limits<UNSIGNED_T>::max();
76 Если (x > static_cast<uint64_t>(MAX_UNSIGNED_T))
77   Возвращает false
80 Если (x <= static_cast<uint64_t>(MAX_T))
82   Записывает в *y значение static_cast<T>(x)
83 Иначе
84   Объявляет — const uint64_t neg_x = x - static_cast<uint64_t>(MAX_T) - 1;
85   Записывает в *y значение static_cast<T>(neg_x) + MIN_T
88 Возвращает true
```

<a id="sym-2003816"></a>

## webrtc::RtcEventLogEncoderLegacy::~RtcEventLogEncoderLegacy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 53 · prototype

```
webrtc::RtcEventLogEncoderLegacy::~RtcEventLogEncoderLegacy()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003817"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeLogStart

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 55 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeLogStart(int64_t timestamp_us,int64_t utc_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003818"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeLogEnd

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 57 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeLogEnd(int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003819"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeBatch

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 59 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeBatch(std::deque<std::unique_ptr<RtcEvent>>::const_iterator begin,std::deque<std::unique_ptr<RtcEvent>>::const_iterator end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003820"></a>

## webrtc::RtcEventLogEncoderLegacy::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 64 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::Encode(const RtcEvent & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003821"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeAlrState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 66 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeAlrState(const RtcEventAlrState & event)
```

Комментарий исходника

```
Encoding entry-point for the various RtcEvent subclasses.
```

<a id="sym-2003822"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeAudioNetworkAdaptation

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 67 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeAudioNetworkAdaptation(const RtcEventAudioNetworkAdaptation & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003823"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeAudioPlayout

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 69 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeAudioPlayout(const RtcEventAudioPlayout & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003824"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeAudioReceiveStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 70 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeAudioReceiveStreamConfig(const RtcEventAudioReceiveStreamConfig & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003825"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeAudioSendStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 72 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeAudioSendStreamConfig(const RtcEventAudioSendStreamConfig & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003826"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeBweUpdateDelayBased

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 74 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeBweUpdateDelayBased(const RtcEventBweUpdateDelayBased & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003827"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeBweUpdateLossBased

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 76 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeBweUpdateLossBased(const RtcEventBweUpdateLossBased & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003828"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeIceCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 77 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeIceCandidatePairConfig(const RtcEventIceCandidatePairConfig & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003829"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeIceCandidatePairEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 79 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeIceCandidatePairEvent(const RtcEventIceCandidatePair & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003830"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeProbeClusterCreated

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 81 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeProbeClusterCreated(const RtcEventProbeClusterCreated & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003831"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeProbeResultFailure

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 83 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeProbeResultFailure(const RtcEventProbeResultFailure & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003832"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeProbeResultSuccess

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 84 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeProbeResultSuccess(const RtcEventProbeResultSuccess &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003833"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeRemoteEstimate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 85 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeRemoteEstimate(const RtcEventRemoteEstimate & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003834"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeRtcpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 86 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeRtcpPacketIncoming(const RtcEventRtcpPacketIncoming & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003835"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeRtcpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 87 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeRtcpPacketOutgoing(const RtcEventRtcpPacketOutgoing & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003836"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeRtpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 88 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeRtpPacketIncoming(const RtcEventRtpPacketIncoming & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003837"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeRtpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 89 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeRtpPacketOutgoing(const RtcEventRtpPacketOutgoing & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003838"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeVideoReceiveStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 90 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeVideoReceiveStreamConfig(const RtcEventVideoReceiveStreamConfig & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003839"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeVideoSendStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 92 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeVideoSendStreamConfig(const RtcEventVideoSendStreamConfig & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003840"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 96 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeRtcpPacket(int64_t timestamp_us,const rtc::Buffer & packet,bool is_incoming)
```

Комментарий исходника

```
RTCP/RTP are handled similarly for incoming/outgoing.
```

<a id="sym-2003841"></a>

## webrtc::RtcEventLogEncoderLegacy::EncodeRtpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 99 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::EncodeRtpPacket(int64_t timestamp_us,rtc::ArrayView<const uint8_t> header,size_t packet_length,int probe_cluster_id,bool is_incoming)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003842"></a>

## webrtc::RtcEventLogEncoderLegacy::Serialize

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_legacy.h, строка 105 · prototype

```
std::string webrtc::RtcEventLogEncoderLegacy::Serialize(rtclog::Event * event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003843"></a>

## webrtc::RtcEventLogEncoderNewFormat::~RtcEventLogEncoderNewFormat

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 61 · prototype

```
webrtc::RtcEventLogEncoderNewFormat::~RtcEventLogEncoderNewFormat()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003844"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeBatch

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 63 · prototype

```
std::string webrtc::RtcEventLogEncoderNewFormat::EncodeBatch(std::deque<std::unique_ptr<RtcEvent>>::const_iterator begin,std::deque<std::unique_ptr<RtcEvent>>::const_iterator end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003845"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeLogStart

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 67 · prototype

```
std::string webrtc::RtcEventLogEncoderNewFormat::EncodeLogStart(int64_t timestamp_us,int64_t utc_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003846"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeLogEnd

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 69 · prototype

```
std::string webrtc::RtcEventLogEncoderNewFormat::EncodeLogEnd(int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003847"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeAlrState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 73 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeAlrState(rtc::ArrayView<const RtcEventAlrState * > batch,rtclog2::EventStream * event_stream)
```

Комментарий исходника

```
Encoding entry-point for the various RtcEvent subclasses.
```

<a id="sym-2003848"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeAudioNetworkAdaptation

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 75 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeAudioNetworkAdaptation(rtc::ArrayView<const RtcEventAudioNetworkAdaptation * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003849"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeAudioPlayout

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 78 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeAudioPlayout(rtc::ArrayView<const RtcEventAudioPlayout * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003850"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeAudioRecvStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 80 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeAudioRecvStreamConfig(rtc::ArrayView<const RtcEventAudioReceiveStreamConfig * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003851"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeAudioSendStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 83 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeAudioSendStreamConfig(rtc::ArrayView<const RtcEventAudioSendStreamConfig * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003852"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeBweUpdateDelayBased

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 86 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeBweUpdateDelayBased(rtc::ArrayView<const RtcEventBweUpdateDelayBased * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003853"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeBweUpdateLossBased

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 89 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeBweUpdateLossBased(rtc::ArrayView<const RtcEventBweUpdateLossBased * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003854"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeDtlsTransportState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 92 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeDtlsTransportState(rtc::ArrayView<const RtcEventDtlsTransportState * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003855"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeDtlsWritableState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 95 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeDtlsWritableState(rtc::ArrayView<const RtcEventDtlsWritableState * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003856"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeFramesDecoded

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 98 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeFramesDecoded(rtc::ArrayView<const RtcEventFrameDecoded * const> batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003857"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeGenericAcksReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 101 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeGenericAcksReceived(rtc::ArrayView<const RtcEventGenericAckReceived * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003858"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeGenericPacketsReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 104 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeGenericPacketsReceived(rtc::ArrayView<const RtcEventGenericPacketReceived * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003859"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeGenericPacketsSent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 107 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeGenericPacketsSent(rtc::ArrayView<const RtcEventGenericPacketSent * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003860"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeIceCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 110 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeIceCandidatePairConfig(rtc::ArrayView<const RtcEventIceCandidatePairConfig * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003861"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeIceCandidatePairEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 113 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeIceCandidatePairEvent(rtc::ArrayView<const RtcEventIceCandidatePair * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003862"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeLoggingStarted

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 116 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeLoggingStarted(rtc::ArrayView<const RtcEventLoggingStarted * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003863"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeLoggingStopped

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 118 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeLoggingStopped(rtc::ArrayView<const RtcEventLoggingStopped * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003864"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeProbeClusterCreated

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 120 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeProbeClusterCreated(rtc::ArrayView<const RtcEventProbeClusterCreated * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003865"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeProbeResultFailure

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 123 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeProbeResultFailure(rtc::ArrayView<const RtcEventProbeResultFailure * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003866"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeProbeResultSuccess

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 126 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeProbeResultSuccess(rtc::ArrayView<const RtcEventProbeResultSuccess * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003867"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeRouteChange

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 129 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeRouteChange(rtc::ArrayView<const RtcEventRouteChange * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003868"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeRemoteEstimate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 131 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeRemoteEstimate(rtc::ArrayView<const RtcEventRemoteEstimate * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003869"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeRtcpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 133 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeRtcpPacketIncoming(rtc::ArrayView<const RtcEventRtcpPacketIncoming * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003870"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeRtcpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 136 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeRtcpPacketOutgoing(rtc::ArrayView<const RtcEventRtcpPacketOutgoing * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003871"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeRtpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 139 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeRtpPacketIncoming(const std::map<uint32_t,std::vector<const RtcEventRtpPacketIncoming * >> & batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003872"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeRtpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 143 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeRtpPacketOutgoing(const std::map<uint32_t,std::vector<const RtcEventRtpPacketOutgoing * >> & batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003873"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeVideoRecvStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 147 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeVideoRecvStreamConfig(rtc::ArrayView<const RtcEventVideoReceiveStreamConfig * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003874"></a>

## webrtc::RtcEventLogEncoderNewFormat::EncodeVideoSendStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_new_format.h, строка 150 · prototype

```
void webrtc::RtcEventLogEncoderNewFormat::EncodeVideoSendStreamConfig(rtc::ArrayView<const RtcEventVideoSendStreamConfig * > batch,rtclog2::EventStream * event_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003875"></a>

## webrtc::RtcEventLogEncoderV3::RtcEventLogEncoderV3

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_v3.h, строка 27 · prototype

```
webrtc::RtcEventLogEncoderV3::RtcEventLogEncoderV3()
```

Реализация для этой записи пока не установлена.

<a id="sym-2003876"></a>

## webrtc::RtcEventLogEncoderV3::~RtcEventLogEncoderV3

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_v3.h, строка 28 · prototype

```
webrtc::RtcEventLogEncoderV3::~RtcEventLogEncoderV3()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003877"></a>

## webrtc::RtcEventLogEncoderV3::EncodeBatch

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_v3.h, строка 30 · prototype

```
std::string webrtc::RtcEventLogEncoderV3::EncodeBatch(std::deque<std::unique_ptr<RtcEvent>>::const_iterator begin,std::deque<std::unique_ptr<RtcEvent>>::const_iterator end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003878"></a>

## webrtc::RtcEventLogEncoderV3::EncodeLogStart

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_v3.h, строка 34 · prototype

```
std::string webrtc::RtcEventLogEncoderV3::EncodeLogStart(int64_t timestamp_us,int64_t utc_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003879"></a>

## webrtc::RtcEventLogEncoderV3::EncodeLogEnd

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/rtc_event_log_encoder_v3.h, строка 36 · prototype

```
std::string webrtc::RtcEventLogEncoderV3::EncodeLogEnd(int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003880"></a>

## webrtc::EncodeVarInt

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/var_int.h, строка 34 · prototype

```
std::string webrtc::EncodeVarInt(uint64_t input)
```

Комментарий исходника

```
Encode a given uint64_t as a varint. From least to most significant,
each batch of seven bits are put into the lower bits of a byte, and the last
remaining bit in that byte (the highest one) marks whether additional bytes
follow (which happens if and only if there are other bits in `input` which
are non-zero).
Notes: If input == 0, one byte is used. If input is uint64_t::max, exactly
kMaxVarIntLengthBytes are used.
```

<a id="sym-2003881"></a>

## webrtc::DecodeVarInt

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/var_int.h, строка 39 · prototype

```
std::pair<bool,absl::string_view> webrtc::DecodeVarInt(absl::string_view input,uint64_t * output)
```

Комментарий исходника

```
Inverse of EncodeVarInt().
Returns true and the remaining (unread) slice of the input if decoding
succeeds. Returns false otherwise and `output` is not modified.
```

<a id="sym-2003882"></a>

## webrtc::DecodeVarInt

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/encoder/var_int.h, строка 46 · prototype

```
uint64_t webrtc::DecodeVarInt(BitstreamReader & input)
```

Комментарий исходника

```
Same as other version, but uses a BitstreamReader for input.
If decoding is successful returns the decoded varint.
If not successful, `input` reader is set into the failure state, return value
is unspecified.
```

<a id="sym-2003883"></a>

## webrtc::FixedLengthEncodingParametersV3::ValidParameters

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 24 · function

```
bool webrtc::FixedLengthEncodingParametersV3::ValidParameters(uint64_t delta_bit_width,bool signed_deltas,bool values_optional,uint64_t value_bit_width)
```

AST · строки 24–32

```
28 Возвращает (1 <= delta_bit_width && delta_bit_width <= 64 && 1 <= value_bit_width && value_bit_width <= 64 && (delta_bit_width <= value_bit_width || (signed_deltas && delta_bit_width == 64)))
```

<a id="sym-2003884"></a>

## webrtc::FixedLengthEncodingParametersV3::CalculateParameters

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 34 · prototype

```
FixedLengthEncodingParametersV3 webrtc::FixedLengthEncodingParametersV3::CalculateParameters(uint64_t base,rtc::ArrayView<const uint64_t> values,uint64_t value_bit_width,bool values_optional)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003885"></a>

## webrtc::FixedLengthEncodingParametersV3::ParseDeltaHeader

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 39 · prototype

```
absl::optional<FixedLengthEncodingParametersV3> webrtc::FixedLengthEncodingParametersV3::ParseDeltaHeader(uint64_t header,uint64_t value_bit_width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003886"></a>

## webrtc::FixedLengthEncodingParametersV3::DeltaHeaderAsInt

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 43 · prototype

```
uint64_t webrtc::FixedLengthEncodingParametersV3::DeltaHeaderAsInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003887"></a>

## webrtc::FixedLengthEncodingParametersV3::delta_bit_width

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 48 · function

```
uint64_t webrtc::FixedLengthEncodingParametersV3::delta_bit_width() const
```

AST · строки 48–48

```
48 Возвращает delta_bit_width_
```

<a id="sym-2003888"></a>

## webrtc::FixedLengthEncodingParametersV3::signed_deltas

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 51 · function

```
bool webrtc::FixedLengthEncodingParametersV3::signed_deltas() const
```

AST · строки 51–51

```
51 Возвращает signed_deltas_
```

<a id="sym-2003889"></a>

## webrtc::FixedLengthEncodingParametersV3::values_optional

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 56 · function

```
bool webrtc::FixedLengthEncodingParametersV3::values_optional() const
```

AST · строки 56–56

```
56 Возвращает values_optional_
```

<a id="sym-2003890"></a>

## webrtc::FixedLengthEncodingParametersV3::values_equal

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 61 · function

```
bool webrtc::FixedLengthEncodingParametersV3::values_equal() const
```

AST · строки 61–63

```
62 Возвращает delta_bit_width() == 64 && signed_deltas()
```

<a id="sym-2003891"></a>

## webrtc::FixedLengthEncodingParametersV3::value_bit_width

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 66 · function

```
uint64_t webrtc::FixedLengthEncodingParametersV3::value_bit_width() const
```

AST · строки 66–66

```
66 Возвращает value_bit_width_
```

<a id="sym-2003892"></a>

## webrtc::FixedLengthEncodingParametersV3::delta_mask

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 69 · function

```
uint64_t webrtc::FixedLengthEncodingParametersV3::delta_mask() const
```

AST · строки 69–69

```
69 Возвращает delta_mask_
```

<a id="sym-2003893"></a>

## webrtc::FixedLengthEncodingParametersV3::value_mask

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 70 · function

```
uint64_t webrtc::FixedLengthEncodingParametersV3::value_mask() const
```

AST · строки 70–70

```
70 Возвращает value_mask_
```

<a id="sym-2003894"></a>

## webrtc::FixedLengthEncodingParametersV3::FixedLengthEncodingParametersV3

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/fixed_length_encoding_parameters_v3.h, строка 73 · function

```
webrtc::FixedLengthEncodingParametersV3::FixedLengthEncodingParametersV3(uint64_t delta_bit_width,bool signed_deltas,bool values_optional,uint64_t value_bit_width)
```

AST · строки 73–84

```
77 Инициализирует — : delta_bit_width_(delta_bit_width), signed_deltas_(signed_deltas), values_optional_(values_optional), value_bit_width_(value_bit_width), delta_mask_( webrtc_event_logging::MaxUnsignedValueOfBitWidth(delta_bit_width_)), value_mask_(webrtc_event_logging::MaxUnsignedValueOfBitWidth( value_bit_width_))
84 Пустое тело функции.
```

<a id="sym-2003895"></a>

## webrtc::LoggedRtpPacket::LoggedRtpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 34 · function

```
webrtc::LoggedRtpPacket::LoggedRtpPacket(Timestamp timestamp,RTPHeader header,size_t header_length,size_t total_length)
```

AST · строки 34–41

```
38 Инициализирует — : timestamp(timestamp), header(header), header_length(header_length), total_length(total_length)
41 Пустое тело функции.
```

<a id="sym-2003896"></a>

## webrtc::LoggedRtpPacket::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 43 · function

```
int64_t webrtc::LoggedRtpPacket::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает timestamp.us()
```

<a id="sym-2003897"></a>

## webrtc::LoggedRtpPacket::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 44 · function

```
int64_t webrtc::LoggedRtpPacket::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает timestamp.ms()
```

<a id="sym-2003898"></a>

## webrtc::LoggedRtpPacket::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 45 · function

```
Timestamp webrtc::LoggedRtpPacket::log_time() const
```

AST · строки 45–45

```
45 Возвращает timestamp
```

<a id="sym-2003899"></a>

## webrtc::LoggedRtpPacketIncoming::LoggedRtpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 55 · function

```
webrtc::LoggedRtpPacketIncoming::LoggedRtpPacketIncoming(Timestamp timestamp,RTPHeader header,size_t header_length,size_t total_length)
```

AST · строки 55–59

```
59 Инициализирует — : rtp(timestamp, header, header_length, total_length)
59 Пустое тело функции.
```

<a id="sym-2003900"></a>

## webrtc::LoggedRtpPacketIncoming::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 60 · function

```
int64_t webrtc::LoggedRtpPacketIncoming::log_time_us() const
```

Возвращает результат rtp.timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает rtp.timestamp.us()
```

<a id="sym-2003901"></a>

## webrtc::LoggedRtpPacketIncoming::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 61 · function

```
int64_t webrtc::LoggedRtpPacketIncoming::log_time_ms() const
```

Возвращает результат rtp.timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает rtp.timestamp.ms()
```

<a id="sym-2003902"></a>

## webrtc::LoggedRtpPacketIncoming::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 62 · function

```
Timestamp webrtc::LoggedRtpPacketIncoming::log_time() const
```

AST · строки 62–62

```
62 Возвращает rtp.timestamp
```

<a id="sym-2003903"></a>

## webrtc::LoggedRtpPacketOutgoing::LoggedRtpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 68 · function

```
webrtc::LoggedRtpPacketOutgoing::LoggedRtpPacketOutgoing(Timestamp timestamp,RTPHeader header,size_t header_length,size_t total_length)
```

AST · строки 68–72

```
72 Инициализирует — : rtp(timestamp, header, header_length, total_length)
72 Пустое тело функции.
```

<a id="sym-2003904"></a>

## webrtc::LoggedRtpPacketOutgoing::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 73 · function

```
int64_t webrtc::LoggedRtpPacketOutgoing::log_time_us() const
```

Возвращает результат rtp.timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает rtp.timestamp.us()
```

<a id="sym-2003905"></a>

## webrtc::LoggedRtpPacketOutgoing::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 74 · function

```
int64_t webrtc::LoggedRtpPacketOutgoing::log_time_ms() const
```

Возвращает результат rtp.timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает rtp.timestamp.ms()
```

<a id="sym-2003906"></a>

## webrtc::LoggedRtpPacketOutgoing::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 75 · function

```
Timestamp webrtc::LoggedRtpPacketOutgoing::log_time() const
```

AST · строки 75–75

```
75 Возвращает rtp.timestamp
```

<a id="sym-2003907"></a>

## webrtc::LoggedRtcpPacket::LoggedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 81 · function

```
webrtc::LoggedRtcpPacket::LoggedRtcpPacket(Timestamp timestamp,const std::vector<uint8_t> & packet)
```

AST · строки 81–82

```
82 Инициализирует — : timestamp(timestamp), raw_data(packet)
82 Пустое тело функции.
```

<a id="sym-2003908"></a>

## webrtc::LoggedRtcpPacket::LoggedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 83 · function

```
webrtc::LoggedRtcpPacket::LoggedRtcpPacket(Timestamp timestamp,absl::string_view packet)
```

AST · строки 83–86

```
84 Инициализирует — : timestamp(timestamp), raw_data(packet.size())
85 Вызывает memcpy(raw_data.data(), packet.data(), packet.size())
```

<a id="sym-2003909"></a>

## webrtc::LoggedRtcpPacket::LoggedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 88 · prototype

```
webrtc::LoggedRtcpPacket::LoggedRtcpPacket(const LoggedRtcpPacket & rhs)
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003910"></a>

## webrtc::LoggedRtcpPacket::~LoggedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 90 · prototype

```
webrtc::LoggedRtcpPacket::~LoggedRtcpPacket()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003911"></a>

## webrtc::LoggedRtcpPacket::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 92 · function

```
int64_t webrtc::LoggedRtcpPacket::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает timestamp.us()
```

<a id="sym-2003912"></a>

## webrtc::LoggedRtcpPacket::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 93 · function

```
int64_t webrtc::LoggedRtcpPacket::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает timestamp.ms()
```

<a id="sym-2003913"></a>

## webrtc::LoggedRtcpPacket::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 94 · function

```
Timestamp webrtc::LoggedRtcpPacket::log_time() const
```

AST · строки 94–94

```
94 Возвращает timestamp
```

<a id="sym-2003914"></a>

## webrtc::LoggedRtcpPacketIncoming::LoggedRtcpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 101 · function

```
webrtc::LoggedRtcpPacketIncoming::LoggedRtcpPacketIncoming(Timestamp timestamp,const std::vector<uint8_t> & packet)
```

AST · строки 101–103

```
103 Инициализирует — : rtcp(timestamp, packet)
103 Пустое тело функции.
```

<a id="sym-2003915"></a>

## webrtc::LoggedRtcpPacketIncoming::LoggedRtcpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 104 · function

```
webrtc::LoggedRtcpPacketIncoming::LoggedRtcpPacketIncoming(Timestamp timestamp,absl::string_view packet)
```

AST · строки 104–105

```
105 Инициализирует — : rtcp(timestamp, packet)
105 Пустое тело функции.
```

<a id="sym-2003916"></a>

## webrtc::LoggedRtcpPacketIncoming::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 107 · function

```
int64_t webrtc::LoggedRtcpPacketIncoming::log_time_us() const
```

Возвращает результат rtcp.timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает rtcp.timestamp.us()
```

<a id="sym-2003917"></a>

## webrtc::LoggedRtcpPacketIncoming::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 108 · function

```
int64_t webrtc::LoggedRtcpPacketIncoming::log_time_ms() const
```

Возвращает результат rtcp.timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает rtcp.timestamp.ms()
```

<a id="sym-2003918"></a>

## webrtc::LoggedRtcpPacketIncoming::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 109 · function

```
Timestamp webrtc::LoggedRtcpPacketIncoming::log_time() const
```

AST · строки 109–109

```
109 Возвращает rtcp.timestamp
```

<a id="sym-2003919"></a>

## webrtc::LoggedRtcpPacketOutgoing::LoggedRtcpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 115 · function

```
webrtc::LoggedRtcpPacketOutgoing::LoggedRtcpPacketOutgoing(Timestamp timestamp,const std::vector<uint8_t> & packet)
```

AST · строки 115–117

```
117 Инициализирует — : rtcp(timestamp, packet)
117 Пустое тело функции.
```

<a id="sym-2003920"></a>

## webrtc::LoggedRtcpPacketOutgoing::LoggedRtcpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 118 · function

```
webrtc::LoggedRtcpPacketOutgoing::LoggedRtcpPacketOutgoing(Timestamp timestamp,absl::string_view packet)
```

AST · строки 118–119

```
119 Инициализирует — : rtcp(timestamp, packet)
119 Пустое тело функции.
```

<a id="sym-2003921"></a>

## webrtc::LoggedRtcpPacketOutgoing::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 121 · function

```
int64_t webrtc::LoggedRtcpPacketOutgoing::log_time_us() const
```

Возвращает результат rtcp.timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает rtcp.timestamp.us()
```

<a id="sym-2003922"></a>

## webrtc::LoggedRtcpPacketOutgoing::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 122 · function

```
int64_t webrtc::LoggedRtcpPacketOutgoing::log_time_ms() const
```

Возвращает результат rtcp.timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает rtcp.timestamp.ms()
```

<a id="sym-2003923"></a>

## webrtc::LoggedRtcpPacketOutgoing::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 123 · function

```
Timestamp webrtc::LoggedRtcpPacketOutgoing::log_time() const
```

AST · строки 123–123

```
123 Возвращает rtcp.timestamp
```

<a id="sym-2003924"></a>

## webrtc::LoggedRtcpPacketReceiverReport::LoggedRtcpPacketReceiverReport

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 129 · prototype

```
webrtc::LoggedRtcpPacketReceiverReport::LoggedRtcpPacketReceiverReport()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003925"></a>

## webrtc::LoggedRtcpPacketReceiverReport::LoggedRtcpPacketReceiverReport

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 130 · function

```
webrtc::LoggedRtcpPacketReceiverReport::LoggedRtcpPacketReceiverReport(Timestamp timestamp,const rtcp::ReceiverReport & rr)
```

AST · строки 130–132

```
132 Инициализирует — : timestamp(timestamp), rr(rr)
132 Пустое тело функции.
```

<a id="sym-2003926"></a>

## webrtc::LoggedRtcpPacketReceiverReport::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 134 · function

```
int64_t webrtc::LoggedRtcpPacketReceiverReport::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает timestamp.us()
```

<a id="sym-2003927"></a>

## webrtc::LoggedRtcpPacketReceiverReport::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 135 · function

```
int64_t webrtc::LoggedRtcpPacketReceiverReport::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает timestamp.ms()
```

<a id="sym-2003928"></a>

## webrtc::LoggedRtcpPacketReceiverReport::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 136 · function

```
Timestamp webrtc::LoggedRtcpPacketReceiverReport::log_time() const
```

AST · строки 136–136

```
136 Возвращает timestamp
```

<a id="sym-2003929"></a>

## webrtc::LoggedRtcpPacketSenderReport::LoggedRtcpPacketSenderReport

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 143 · prototype

```
webrtc::LoggedRtcpPacketSenderReport::LoggedRtcpPacketSenderReport()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003930"></a>

## webrtc::LoggedRtcpPacketSenderReport::LoggedRtcpPacketSenderReport

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 144 · function

```
webrtc::LoggedRtcpPacketSenderReport::LoggedRtcpPacketSenderReport(Timestamp timestamp,const rtcp::SenderReport & sr)
```

AST · строки 144–146

```
146 Инициализирует — : timestamp(timestamp), sr(sr)
146 Пустое тело функции.
```

<a id="sym-2003931"></a>

## webrtc::LoggedRtcpPacketSenderReport::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 148 · function

```
int64_t webrtc::LoggedRtcpPacketSenderReport::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает timestamp.us()
```

<a id="sym-2003932"></a>

## webrtc::LoggedRtcpPacketSenderReport::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 149 · function

```
int64_t webrtc::LoggedRtcpPacketSenderReport::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает timestamp.ms()
```

<a id="sym-2003933"></a>

## webrtc::LoggedRtcpPacketSenderReport::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 150 · function

```
Timestamp webrtc::LoggedRtcpPacketSenderReport::log_time() const
```

AST · строки 150–150

```
150 Возвращает timestamp
```

<a id="sym-2003934"></a>

## webrtc::LoggedRtcpPacketExtendedReports::LoggedRtcpPacketExtendedReports

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 157 · prototype

```
webrtc::LoggedRtcpPacketExtendedReports::LoggedRtcpPacketExtendedReports()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003935"></a>

## webrtc::LoggedRtcpPacketExtendedReports::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 159 · function

```
int64_t webrtc::LoggedRtcpPacketExtendedReports::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает timestamp.us()
```

<a id="sym-2003936"></a>

## webrtc::LoggedRtcpPacketExtendedReports::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 160 · function

```
int64_t webrtc::LoggedRtcpPacketExtendedReports::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает timestamp.ms()
```

<a id="sym-2003937"></a>

## webrtc::LoggedRtcpPacketExtendedReports::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 161 · function

```
Timestamp webrtc::LoggedRtcpPacketExtendedReports::log_time() const
```

AST · строки 161–161

```
161 Возвращает timestamp
```

<a id="sym-2003938"></a>

## webrtc::LoggedRtcpPacketRemb::LoggedRtcpPacketRemb

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 168 · prototype

```
webrtc::LoggedRtcpPacketRemb::LoggedRtcpPacketRemb()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003939"></a>

## webrtc::LoggedRtcpPacketRemb::LoggedRtcpPacketRemb

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 169 · function

```
webrtc::LoggedRtcpPacketRemb::LoggedRtcpPacketRemb(Timestamp timestamp,const rtcp::Remb & remb)
```

AST · строки 169–170

```
170 Инициализирует — : timestamp(timestamp), remb(remb)
170 Пустое тело функции.
```

<a id="sym-2003940"></a>

## webrtc::LoggedRtcpPacketRemb::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 172 · function

```
int64_t webrtc::LoggedRtcpPacketRemb::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает timestamp.us()
```

<a id="sym-2003941"></a>

## webrtc::LoggedRtcpPacketRemb::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 173 · function

```
int64_t webrtc::LoggedRtcpPacketRemb::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает timestamp.ms()
```

<a id="sym-2003942"></a>

## webrtc::LoggedRtcpPacketRemb::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 174 · function

```
Timestamp webrtc::LoggedRtcpPacketRemb::log_time() const
```

AST · строки 174–174

```
174 Возвращает timestamp
```

<a id="sym-2003943"></a>

## webrtc::LoggedRtcpPacketNack::LoggedRtcpPacketNack

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 181 · prototype

```
webrtc::LoggedRtcpPacketNack::LoggedRtcpPacketNack()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003944"></a>

## webrtc::LoggedRtcpPacketNack::LoggedRtcpPacketNack

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 182 · function

```
webrtc::LoggedRtcpPacketNack::LoggedRtcpPacketNack(Timestamp timestamp,const rtcp::Nack & nack)
```

AST · строки 182–183

```
183 Инициализирует — : timestamp(timestamp), nack(nack)
183 Пустое тело функции.
```

<a id="sym-2003945"></a>

## webrtc::LoggedRtcpPacketNack::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 185 · function

```
int64_t webrtc::LoggedRtcpPacketNack::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает timestamp.us()
```

<a id="sym-2003946"></a>

## webrtc::LoggedRtcpPacketNack::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 186 · function

```
int64_t webrtc::LoggedRtcpPacketNack::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает timestamp.ms()
```

<a id="sym-2003947"></a>

## webrtc::LoggedRtcpPacketNack::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 187 · function

```
Timestamp webrtc::LoggedRtcpPacketNack::log_time() const
```

AST · строки 187–187

```
187 Возвращает timestamp
```

<a id="sym-2003948"></a>

## webrtc::LoggedRtcpPacketFir::LoggedRtcpPacketFir

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 194 · prototype

```
webrtc::LoggedRtcpPacketFir::LoggedRtcpPacketFir()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003949"></a>

## webrtc::LoggedRtcpPacketFir::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 196 · function

```
int64_t webrtc::LoggedRtcpPacketFir::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает timestamp.us()
```

<a id="sym-2003950"></a>

## webrtc::LoggedRtcpPacketFir::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 197 · function

```
int64_t webrtc::LoggedRtcpPacketFir::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает timestamp.ms()
```

<a id="sym-2003951"></a>

## webrtc::LoggedRtcpPacketFir::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 198 · function

```
Timestamp webrtc::LoggedRtcpPacketFir::log_time() const
```

AST · строки 198–198

```
198 Возвращает timestamp
```

<a id="sym-2003952"></a>

## webrtc::LoggedRtcpPacketPli::LoggedRtcpPacketPli

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 205 · prototype

```
webrtc::LoggedRtcpPacketPli::LoggedRtcpPacketPli()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003953"></a>

## webrtc::LoggedRtcpPacketPli::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 207 · function

```
int64_t webrtc::LoggedRtcpPacketPli::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает timestamp.us()
```

<a id="sym-2003954"></a>

## webrtc::LoggedRtcpPacketPli::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 208 · function

```
int64_t webrtc::LoggedRtcpPacketPli::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает timestamp.ms()
```

<a id="sym-2003955"></a>

## webrtc::LoggedRtcpPacketPli::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 209 · function

```
Timestamp webrtc::LoggedRtcpPacketPli::log_time() const
```

AST · строки 209–209

```
209 Возвращает timestamp
```

<a id="sym-2003956"></a>

## webrtc::LoggedRtcpPacketTransportFeedback::LoggedRtcpPacketTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 216 · function

```
webrtc::LoggedRtcpPacketTransportFeedback::LoggedRtcpPacketTransportFeedback()
```

AST · строки 216–218

```
217 Инициализирует — : transport_feedback(/*include_timestamps=*/true, /*include_lost*/ true)
217 Пустое тело функции.
```

<a id="sym-2003957"></a>

## webrtc::LoggedRtcpPacketTransportFeedback::LoggedRtcpPacketTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 219 · function

```
webrtc::LoggedRtcpPacketTransportFeedback::LoggedRtcpPacketTransportFeedback(Timestamp timestamp,const rtcp::TransportFeedback & transport_feedback)
```

AST · строки 219–222

```
222 Инициализирует — : timestamp(timestamp), transport_feedback(transport_feedback)
222 Пустое тело функции.
```

<a id="sym-2003958"></a>

## webrtc::LoggedRtcpPacketTransportFeedback::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 224 · function

```
int64_t webrtc::LoggedRtcpPacketTransportFeedback::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает timestamp.us()
```

<a id="sym-2003959"></a>

## webrtc::LoggedRtcpPacketTransportFeedback::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 225 · function

```
int64_t webrtc::LoggedRtcpPacketTransportFeedback::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает timestamp.ms()
```

<a id="sym-2003960"></a>

## webrtc::LoggedRtcpPacketTransportFeedback::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 226 · function

```
Timestamp webrtc::LoggedRtcpPacketTransportFeedback::log_time() const
```

AST · строки 226–226

```
226 Возвращает timestamp
```

<a id="sym-2003961"></a>

## webrtc::LoggedRtcpPacketLossNotification::LoggedRtcpPacketLossNotification

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 233 · prototype

```
webrtc::LoggedRtcpPacketLossNotification::LoggedRtcpPacketLossNotification()
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003962"></a>

## webrtc::LoggedRtcpPacketLossNotification::LoggedRtcpPacketLossNotification

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 234 · function

```
webrtc::LoggedRtcpPacketLossNotification::LoggedRtcpPacketLossNotification(Timestamp timestamp,const rtcp::LossNotification & loss_notification)
```

AST · строки 234–237

```
237 Инициализирует — : timestamp(timestamp), loss_notification(loss_notification)
237 Пустое тело функции.
```

<a id="sym-2003963"></a>

## webrtc::LoggedRtcpPacketLossNotification::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 239 · function

```
int64_t webrtc::LoggedRtcpPacketLossNotification::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает timestamp.us()
```

<a id="sym-2003964"></a>

## webrtc::LoggedRtcpPacketLossNotification::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 240 · function

```
int64_t webrtc::LoggedRtcpPacketLossNotification::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает timestamp.ms()
```

<a id="sym-2003965"></a>

## webrtc::LoggedRtcpPacketLossNotification::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 241 · function

```
Timestamp webrtc::LoggedRtcpPacketLossNotification::log_time() const
```

AST · строки 241–241

```
241 Возвращает timestamp
```

<a id="sym-2003966"></a>

## webrtc::LoggedRtcpPacketBye::LoggedRtcpPacketBye

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 248 · prototype

```
webrtc::LoggedRtcpPacketBye::LoggedRtcpPacketBye()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003967"></a>

## webrtc::LoggedRtcpPacketBye::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 250 · function

```
int64_t webrtc::LoggedRtcpPacketBye::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает timestamp.us()
```

<a id="sym-2003968"></a>

## webrtc::LoggedRtcpPacketBye::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 251 · function

```
int64_t webrtc::LoggedRtcpPacketBye::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает timestamp.ms()
```

<a id="sym-2003969"></a>

## webrtc::LoggedRtcpPacketBye::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/logged_rtp_rtcp.h, строка 252 · function

```
Timestamp webrtc::LoggedRtcpPacketBye::log_time() const
```

AST · строки 252–252

```
252 Возвращает timestamp
```

<a id="sym-2003970"></a>

## webrtc::LoggedAlrStateEvent::LoggedAlrStateEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 29 · prototype

```
webrtc::LoggedAlrStateEvent::LoggedAlrStateEvent()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003971"></a>

## webrtc::LoggedAlrStateEvent::LoggedAlrStateEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 30 · function

```
webrtc::LoggedAlrStateEvent::LoggedAlrStateEvent(Timestamp timestamp,bool in_alr)
```

AST · строки 30–31

```
31 Инициализирует — : timestamp(timestamp), in_alr(in_alr)
31 Пустое тело функции.
```

<a id="sym-2003972"></a>

## webrtc::LoggedAlrStateEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 33 · function

```
int64_t webrtc::LoggedAlrStateEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает timestamp.us()
```

<a id="sym-2003973"></a>

## webrtc::LoggedAlrStateEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 34 · function

```
int64_t webrtc::LoggedAlrStateEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает timestamp.ms()
```

<a id="sym-2003974"></a>

## webrtc::LoggedAlrStateEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 35 · function

```
Timestamp webrtc::LoggedAlrStateEvent::log_time() const
```

AST · строки 35–35

```
35 Возвращает timestamp
```

<a id="sym-2003975"></a>

## webrtc::RtcEventAlrState::RtcEventAlrState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 45 · prototype

```
webrtc::RtcEventAlrState::RtcEventAlrState(bool in_alr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003976"></a>

## webrtc::RtcEventAlrState::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 48 · function

```
Type webrtc::RtcEventAlrState::GetType() const
```

AST · строки 48–48

```
48 Возвращает kType
```

<a id="sym-2003977"></a>

## webrtc::RtcEventAlrState::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 49 · function

```
bool webrtc::RtcEventAlrState::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-2003978"></a>

## webrtc::RtcEventAlrState::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 51 · prototype

```
std::unique_ptr<RtcEventAlrState> webrtc::RtcEventAlrState::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003979"></a>

## webrtc::RtcEventAlrState::in_alr

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 53 · function

```
bool webrtc::RtcEventAlrState::in_alr() const
```

AST · строки 53–53

```
53 Возвращает in_alr_
```

<a id="sym-2003980"></a>

## webrtc::RtcEventAlrState::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 55 · function

```
std::string webrtc::RtcEventAlrState::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

Возвращает результат RtcEventAlrState::definition_.EncodeBatch с аргументами batch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает RtcEventAlrState::definition_.EncodeBatch(batch)
```

<a id="sym-2003981"></a>

## webrtc::RtcEventAlrState::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 59 · prototype

```
RtcEventLogParseStatus webrtc::RtcEventAlrState::Parse(absl::string_view s,bool batched,std::vector<LoggedAlrStateEvent> & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003982"></a>

## webrtc::RtcEventAlrState::RtcEventAlrState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_alr_state.h, строка 64 · prototype

```
webrtc::RtcEventAlrState::RtcEventAlrState(const RtcEventAlrState & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003983"></a>

## webrtc::LoggedAudioNetworkAdaptationEvent::LoggedAudioNetworkAdaptationEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 27 · prototype

```
webrtc::LoggedAudioNetworkAdaptationEvent::LoggedAudioNetworkAdaptationEvent()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003984"></a>

## webrtc::LoggedAudioNetworkAdaptationEvent::LoggedAudioNetworkAdaptationEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 28 · function

```
webrtc::LoggedAudioNetworkAdaptationEvent::LoggedAudioNetworkAdaptationEvent(Timestamp timestamp,const AudioEncoderRuntimeConfig & config)
```

AST · строки 28–30

```
30 Инициализирует — : timestamp(timestamp), config(config)
30 Пустое тело функции.
```

<a id="sym-2003985"></a>

## webrtc::LoggedAudioNetworkAdaptationEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 32 · function

```
int64_t webrtc::LoggedAudioNetworkAdaptationEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает timestamp.us()
```

<a id="sym-2003986"></a>

## webrtc::LoggedAudioNetworkAdaptationEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 33 · function

```
int64_t webrtc::LoggedAudioNetworkAdaptationEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает timestamp.ms()
```

<a id="sym-2003987"></a>

## webrtc::LoggedAudioNetworkAdaptationEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 34 · function

```
Timestamp webrtc::LoggedAudioNetworkAdaptationEvent::log_time() const
```

AST · строки 34–34

```
34 Возвращает timestamp
```

<a id="sym-2003988"></a>

## webrtc::RtcEventAudioNetworkAdaptation::RtcEventAudioNetworkAdaptation

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 46 · prototype

```
webrtc::RtcEventAudioNetworkAdaptation::RtcEventAudioNetworkAdaptation(std::unique_ptr<AudioEncoderRuntimeConfig> config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003989"></a>

## webrtc::RtcEventAudioNetworkAdaptation::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 50 · function

```
Type webrtc::RtcEventAudioNetworkAdaptation::GetType() const
```

AST · строки 50–50

```
50 Возвращает kType
```

<a id="sym-2003990"></a>

## webrtc::RtcEventAudioNetworkAdaptation::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 51 · function

```
bool webrtc::RtcEventAudioNetworkAdaptation::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-2003991"></a>

## webrtc::RtcEventAudioNetworkAdaptation::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 53 · prototype

```
std::unique_ptr<RtcEventAudioNetworkAdaptation> webrtc::RtcEventAudioNetworkAdaptation::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2003992"></a>

## webrtc::RtcEventAudioNetworkAdaptation::config

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 55 · function

```
const AudioEncoderRuntimeConfig & webrtc::RtcEventAudioNetworkAdaptation::config() const
```

Границы Ctags · строки 55–55

```
55 Возвращает *config_
```

<a id="sym-2003993"></a>

## webrtc::RtcEventAudioNetworkAdaptation::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 57 · function

```
std::string webrtc::RtcEventAudioNetworkAdaptation::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 57–60

```
59 Возвращает ""
```

<a id="sym-2003994"></a>

## webrtc::RtcEventAudioNetworkAdaptation::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 62 · function

```
RtcEventLogParseStatus webrtc::RtcEventAudioNetworkAdaptation::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedAudioNetworkAdaptationEvent> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–68

```
67 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2003995"></a>

## webrtc::RtcEventAudioNetworkAdaptation::RtcEventAudioNetworkAdaptation

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_network_adaptation.h, строка 71 · prototype

```
webrtc::RtcEventAudioNetworkAdaptation::RtcEventAudioNetworkAdaptation(const RtcEventAudioNetworkAdaptation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2003996"></a>

## webrtc::LoggedAudioPlayoutEvent::LoggedAudioPlayoutEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 29 · prototype

```
webrtc::LoggedAudioPlayoutEvent::LoggedAudioPlayoutEvent()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2003997"></a>

## webrtc::LoggedAudioPlayoutEvent::LoggedAudioPlayoutEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 30 · function

```
webrtc::LoggedAudioPlayoutEvent::LoggedAudioPlayoutEvent(Timestamp timestamp,uint32_t ssrc)
```

AST · строки 30–31

```
31 Инициализирует — : timestamp(timestamp), ssrc(ssrc)
31 Пустое тело функции.
```

<a id="sym-2003998"></a>

## webrtc::LoggedAudioPlayoutEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 33 · function

```
int64_t webrtc::LoggedAudioPlayoutEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает timestamp.us()
```

<a id="sym-2003999"></a>

## webrtc::LoggedAudioPlayoutEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 34 · function

```
int64_t webrtc::LoggedAudioPlayoutEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает timestamp.ms()
```

<a id="sym-2004000"></a>

## webrtc::LoggedAudioPlayoutEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 35 · function

```
Timestamp webrtc::LoggedAudioPlayoutEvent::log_time() const
```

AST · строки 35–35

```
35 Возвращает timestamp
```

