# Записи 2053001–2054000

[По модулям](README.md) · [Предыдущий том](symbols-2053.md) · [Следующий том](symbols-2055.md)

<a id="sym-2053001"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 280 · prototype

```
std::vector<uint16_t> nack_sequence_numbers_ webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053002"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 283 · prototype

```
absl::optional<LossNotificationState> lntf_state_ webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053003"></a>

## webrtc::RtpVideoStreamReceiver2::ReceivePacket

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 293 · prototype

```
void webrtc::RtpVideoStreamReceiver2::ReceivePacket(const RtpPacketReceived & packet)
```

Комментарий исходника

```
Entry point doing non-stats work for a received packet. Called
for the same packet both before and after RED decapsulation.
```

<a id="sym-2053004"></a>

## webrtc::RtpVideoStreamReceiver2::ParseAndHandleEncapsulatingHeader

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 298 · prototype

```
void webrtc::RtpVideoStreamReceiver2::ParseAndHandleEncapsulatingHeader(const RtpPacketReceived & packet)
```

Комментарий исходника

```
Parses and handles RED headers.
This function assumes that it's being called from only one thread.
```

<a id="sym-2053005"></a>

## webrtc::RtpVideoStreamReceiver2::NotifyReceiverOfEmptyPacket

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 300 · prototype

```
void webrtc::RtpVideoStreamReceiver2::NotifyReceiverOfEmptyPacket(uint16_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053006"></a>

## webrtc::RtpVideoStreamReceiver2::IsRedEnabled

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 302 · prototype

```
bool webrtc::RtpVideoStreamReceiver2::IsRedEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053007"></a>

## webrtc::RtpVideoStreamReceiver2::InsertSpsPpsIntoTracker

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 303 · prototype

```
void webrtc::RtpVideoStreamReceiver2::InsertSpsPpsIntoTracker(uint8_t payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053008"></a>

## webrtc::RtpVideoStreamReceiver2::OnInsertedPacket

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 305 · prototype

```
void webrtc::RtpVideoStreamReceiver2::OnInsertedPacket(video_coding::PacketBuffer::InsertResult result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053009"></a>

## webrtc::RtpVideoStreamReceiver2::ParseGenericDependenciesExtension

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 307 · prototype

```
ParseGenericDependenciesResult webrtc::RtpVideoStreamReceiver2::ParseGenericDependenciesExtension(const RtpPacketReceived & rtp_packet,RTPVideoHeader * video_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053010"></a>

## webrtc::RtpVideoStreamReceiver2::OnAssembledFrame

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 310 · prototype

```
void webrtc::RtpVideoStreamReceiver2::OnAssembledFrame(std::unique_ptr<RtpFrameObject> frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053011"></a>

## webrtc::RtpVideoStreamReceiver2::UpdatePacketReceiveTimestamps

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 312 · prototype

```
void webrtc::RtpVideoStreamReceiver2::UpdatePacketReceiveTimestamps(const RtpPacketReceived & packet,bool is_keyframe)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053012"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 327 · prototype

```
RtpHeaderExtensionMap rtp_header_extensions_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053013"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 334 · prototype

```
std::unique_ptr<UlpfecReceiver> ulpfec_receiver_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053014"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 335 · prototype

```
int red_payload_type_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053015"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 346 · prototype

```
RtpPacketSinkInterface * packet_sink_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053016"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 347 · prototype

```
bool receiving_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053017"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 348 · prototype

```
int64_t last_packet_log_ms_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053018"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 360 · prototype

```
std::unique_ptr<NackRequester> nack_module_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053019"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 362 · prototype

```
std::unique_ptr<LossNotificationController> loss_notification_controller_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053020"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 365 · prototype

```
video_coding::PacketBuffer packet_buffer_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053021"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 367 · prototype

```
UniqueTimestampCounter frame_counter_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053022"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 369 · prototype

```
SeqNumUnwrapper<uint16_t> frame_id_unwrapper_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053023"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 375 · prototype

```
std::unique_ptr<FrameDependencyStructure> video_structure_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053024"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 379 · prototype

```
absl::optional<int64_t> video_structure_frame_id_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053025"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 382 · prototype

```
std::unique_ptr<RtpFrameReferenceFinder> reference_finder_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053026"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 384 · prototype

```
absl::optional<VideoCodecType> current_codec_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053027"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 386 · prototype

```
uint32_t last_assembled_frame_rtp_timestamp_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053028"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 389 · prototype

```
std::map<int64_t,uint16_t> last_seq_num_for_pic_id_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053029"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 391 · prototype

```
video_coding::H264SpsPpsTracker tracker_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053030"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 395 · prototype

```
std::map<uint8_t,std::unique_ptr<VideoRtpDepacketizer>> payload_type_map_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053031"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 401 · prototype

```
std::map<uint8_t,std::map<std::string,std::string>> pt_codec_params_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053032"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 402 · prototype

```
int16_t last_payload_type_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053033"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 404 · prototype

```
bool has_received_frame_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053034"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 407 · prototype

```
absl::optional<uint32_t> last_received_rtp_timestamp_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053035"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 409 · prototype

```
absl::optional<uint32_t> last_received_keyframe_rtp_timestamp_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053036"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 411 · prototype

```
absl::optional<Timestamp> last_received_rtp_system_time_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053037"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 413 · prototype

```
absl::optional<Timestamp> last_received_keyframe_rtp_system_time_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053038"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_PT_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 418 · prototype

```
std::unique_ptr<BufferedFrameDecryptor> buffered_frame_decryptor_ webrtc::RtpVideoStreamReceiver2::RTC_PT_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1754)

<a id="sym-2053039"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 419 · prototype

```
bool frames_decryptable_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(worker_task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053040"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 423 · prototype

```
AbsoluteCaptureTimeInterpolator absolute_capture_time_interpolator_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053041"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 426 · prototype

```
CaptureClockOffsetUpdater capture_clock_offset_updater_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053042"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 434 · prototype

```
SeqNumUnwrapper<uint16_t> rtp_seq_num_unwrapper_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053043"></a>

## webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 436 · prototype

```
std::map<int64_t,RtpPacketInfo> packet_infos_ webrtc::RtpVideoStreamReceiver2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053044"></a>

## webrtc::RtpVideoFrameReceiver::ManageFrame

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 28 · prototype

```
void webrtc::RtpVideoFrameReceiver::ManageFrame(std::unique_ptr<RtpFrameObject> frame)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053045"></a>

## webrtc::RtpVideoFrameReceiver::~RtpVideoFrameReceiver

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 31 · prototype

```
webrtc::RtpVideoFrameReceiver::~RtpVideoFrameReceiver()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2053046"></a>

## webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::RtpVideoStreamReceiverFrameTransformerDelegate

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 39 · prototype

```
webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::RtpVideoStreamReceiverFrameTransformerDelegate(RtpVideoFrameReceiver * receiver,rtc::scoped_refptr<FrameTransformerInterface> frame_transformer,rtc::Thread * network_thread,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053047"></a>

## webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::Init

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 45 · prototype

```
void webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053048"></a>

## webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::Reset

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 46 · prototype

```
void webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053049"></a>

## webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::TransformFrame

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 49 · prototype

```
void webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::TransformFrame(std::unique_ptr<RtpFrameObject> frame)
```

Комментарий исходника

```
Delegates the call to FrameTransformerInterface::TransformFrame.
```

<a id="sym-2053050"></a>

## webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::OnTransformedFrame

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 53 · prototype

```
void webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::OnTransformedFrame(std::unique_ptr<TransformableFrameInterface> frame)
```

Комментарий исходника

```
Implements TransformedFrameCallback. Can be called on any thread. Posts
the transformed frame to be managed on the `network_thread_`.
```

<a id="sym-2053051"></a>

## webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::ManageFrame

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 58 · prototype

```
void webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::ManageFrame(std::unique_ptr<TransformableFrameInterface> frame)
```

Комментарий исходника

```
Delegates the call to RtpVideoFrameReceiver::ManageFrame on the
`network_thread_`.
```

<a id="sym-2053052"></a>

## webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::~RtpVideoStreamReceiverFrameTransformerDelegate

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 61 · prototype

```
webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::~RtpVideoStreamReceiverFrameTransformerDelegate()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2053053"></a>

## webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 65 · prototype

```
RtpVideoFrameReceiver * receiver_ webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::RTC_GUARDED_BY(network_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053054"></a>

## webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver_frame_transformer_delegate.h, строка 67 · prototype

```
rtc::scoped_refptr<FrameTransformerInterface> frame_transformer_ webrtc::RtpVideoStreamReceiverFrameTransformerDelegate::RTC_GUARDED_BY(network_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053055"></a>

## webrtc::SendDelayStats::SendDelayStats

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 38 · prototype

```
webrtc::SendDelayStats::SendDelayStats(Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053056"></a>

## webrtc::SendDelayStats::AddSsrcs

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 43 · prototype

```
void webrtc::SendDelayStats::AddSsrcs(const VideoSendStream::Config & config)
```

Комментарий исходника

```
Adds the configured ssrcs for the rtp streams.
Stats will be calculated for these streams.
```

<a id="sym-2053057"></a>

## webrtc::SendDelayStats::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 46 · prototype

```
bool webrtc::SendDelayStats::OnSentPacket(int packet_id,int64_t time_ms)
```

Комментарий исходника

```
Called when a packet is sent (leaving socket).
```

<a id="sym-2053058"></a>

## webrtc::SendDelayStats::OnSendPacket

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 51 · prototype

```
void webrtc::SendDelayStats::OnSendPacket(uint16_t packet_id,int64_t capture_time_ms,uint32_t ssrc)
```

Комментарий исходника

```
From SendPacketObserver.
Called when a packet is sent to the transport.
```

<a id="sym-2053059"></a>

## webrtc::SendDelayStats::SequenceNumberOlderThan::operator ()

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 58 · function

```
bool webrtc::SendDelayStats::SequenceNumberOlderThan::operator ()(uint16_t seq1,uint16_t seq2) const
```

Возвращает результат IsNewerSequenceNumber с аргументами seq2, seq1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает IsNewerSequenceNumber(seq2, seq1)
```

<a id="sym-2053060"></a>

## webrtc::SendDelayStats::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 63 · function

```
webrtc::SendDelayStats::Packet::Packet(uint32_t ssrc,int64_t capture_time_ms,int64_t send_time_ms)
```

AST · строки 63–66

```
64 Инициализирует — : ssrc(ssrc), capture_time_ms(capture_time_ms), send_time_ms(send_time_ms)
66 Пустое тело функции.
```

<a id="sym-2053061"></a>

## webrtc::SendDelayStats::UpdateHistograms

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 73 · prototype

```
void webrtc::SendDelayStats::UpdateHistograms()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053062"></a>

## webrtc::SendDelayStats::RemoveOld

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 74 · prototype

```
void webrtc::SendDelayStats::RemoveOld(int64_t now,PacketMap * packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053063"></a>

## webrtc::SendDelayStats::GetSendDelayCounter

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 76 · prototype

```
AvgCounter * webrtc::SendDelayStats::GetSendDelayCounter(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053064"></a>

## webrtc::SendDelayStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 82 · prototype

```
PacketMap packets_ webrtc::SendDelayStats::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053065"></a>

## webrtc::SendDelayStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 83 · prototype

```
size_t num_old_packets_ webrtc::SendDelayStats::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053066"></a>

## webrtc::SendDelayStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 84 · prototype

```
size_t num_skipped_packets_ webrtc::SendDelayStats::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053067"></a>

## webrtc::SendDelayStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 86 · prototype

```
std::set<uint32_t> ssrcs_ webrtc::SendDelayStats::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053068"></a>

## webrtc::SendDelayStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_delay_stats.h, строка 90 · prototype

```
std::map<uint32_t,std::unique_ptr<AvgCounter>> send_delay_counters_ webrtc::SendDelayStats::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053069"></a>

## webrtc::SendStatisticsProxy::SendStatisticsProxy

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 53 · prototype

```
webrtc::SendStatisticsProxy::SendStatisticsProxy(Clock * clock,const VideoSendStream::Config & config,VideoEncoderConfig::ContentType content_type,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053070"></a>

## webrtc::SendStatisticsProxy::GetStats

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 59 · prototype

```
VideoSendStream::Stats webrtc::SendStatisticsProxy::GetStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053071"></a>

## webrtc::SendStatisticsProxy::OnSendEncodedImage

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 61 · prototype

```
void webrtc::SendStatisticsProxy::OnSendEncodedImage(const EncodedImage & encoded_image,const CodecSpecificInfo * codec_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053072"></a>

## webrtc::SendStatisticsProxy::OnEncoderImplementationChanged

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 64 · prototype

```
void webrtc::SendStatisticsProxy::OnEncoderImplementationChanged(EncoderImplementation implementation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053073"></a>

## webrtc::SendStatisticsProxy::OnIncomingFrame

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 68 · prototype

```
void webrtc::SendStatisticsProxy::OnIncomingFrame(int width,int height)
```

Комментарий исходника

```
Used to update incoming frame rate.
```

<a id="sym-2053074"></a>

## webrtc::SendStatisticsProxy::OnFrameDropped

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 71 · prototype

```
void webrtc::SendStatisticsProxy::OnFrameDropped(DropReason)
```

Комментарий исходника

```
Dropped frame stats.
```

<a id="sym-2053075"></a>

## webrtc::SendStatisticsProxy::OnAdaptationChanged

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 74 · prototype

```
void webrtc::SendStatisticsProxy::OnAdaptationChanged(VideoAdaptationReason reason,const VideoAdaptationCounters & cpu_counters,const VideoAdaptationCounters & quality_counters)
```

Комментарий исходника

```
Adaptation stats.
```

<a id="sym-2053076"></a>

## webrtc::SendStatisticsProxy::ClearAdaptationStats

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 78 · prototype

```
void webrtc::SendStatisticsProxy::ClearAdaptationStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053077"></a>

## webrtc::SendStatisticsProxy::UpdateAdaptationSettings

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 79 · prototype

```
void webrtc::SendStatisticsProxy::UpdateAdaptationSettings(AdaptationSettings cpu_settings,AdaptationSettings quality_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053078"></a>

## webrtc::SendStatisticsProxy::OnBitrateAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 82 · prototype

```
void webrtc::SendStatisticsProxy::OnBitrateAllocationUpdated(const VideoCodec & codec,const VideoBitrateAllocation & allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053079"></a>

## webrtc::SendStatisticsProxy::OnEncoderInternalScalerUpdate

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 86 · prototype

```
void webrtc::SendStatisticsProxy::OnEncoderInternalScalerUpdate(bool is_scaled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053080"></a>

## webrtc::SendStatisticsProxy::OnMinPixelLimitReached

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 88 · prototype

```
void webrtc::SendStatisticsProxy::OnMinPixelLimitReached()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053081"></a>

## webrtc::SendStatisticsProxy::OnInitialQualityResolutionAdaptDown

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 89 · prototype

```
void webrtc::SendStatisticsProxy::OnInitialQualityResolutionAdaptDown()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053082"></a>

## webrtc::SendStatisticsProxy::OnSuspendChange

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 91 · prototype

```
void webrtc::SendStatisticsProxy::OnSuspendChange(bool is_suspended)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053083"></a>

## webrtc::SendStatisticsProxy::OnInactiveSsrc

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 92 · prototype

```
void webrtc::SendStatisticsProxy::OnInactiveSsrc(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053084"></a>

## webrtc::SendStatisticsProxy::OnEncoderReconfigured

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 96 · prototype

```
void webrtc::SendStatisticsProxy::OnEncoderReconfigured(const VideoEncoderConfig & encoder_config,const std::vector<VideoStream> & streams)
```

Комментарий исходника

```
Used to indicate change in content type, which may require a change in
how stats are collected.
```

<a id="sym-2053085"></a>

## webrtc::SendStatisticsProxy::OnSetEncoderTargetRate

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 100 · prototype

```
void webrtc::SendStatisticsProxy::OnSetEncoderTargetRate(uint32_t bitrate_bps)
```

Комментарий исходника

```
Used to update the encoder target rate.
```

<a id="sym-2053086"></a>

## webrtc::SendStatisticsProxy::OnEncodedFrameTimeMeasured

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 103 · prototype

```
void webrtc::SendStatisticsProxy::OnEncodedFrameTimeMeasured(int encode_time_ms,int encode_usage_percent)
```

Комментарий исходника

```
Implements CpuOveruseMetricsObserver.
```

<a id="sym-2053087"></a>

## webrtc::SendStatisticsProxy::GetInputFrameRate

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 106 · prototype

```
int webrtc::SendStatisticsProxy::GetInputFrameRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053088"></a>

## webrtc::SendStatisticsProxy::GetSendFrameRate

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 107 · prototype

```
int webrtc::SendStatisticsProxy::GetSendFrameRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053089"></a>

## webrtc::SendStatisticsProxy::OnReportBlockDataUpdated

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 111 · prototype

```
void webrtc::SendStatisticsProxy::OnReportBlockDataUpdated(ReportBlockData report_block_data)
```

Комментарий исходника

```
From ReportBlockDataObserver.
```

<a id="sym-2053090"></a>

## webrtc::SendStatisticsProxy::RtcpPacketTypesCounterUpdated

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 113 · prototype

```
void webrtc::SendStatisticsProxy::RtcpPacketTypesCounterUpdated(uint32_t ssrc,const RtcpPacketTypeCounter & packet_counter)
```

Комментарий исходника

```
From RtcpPacketTypeCounterObserver.
```

<a id="sym-2053091"></a>

## webrtc::SendStatisticsProxy::DataCountersUpdated

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 117 · prototype

```
void webrtc::SendStatisticsProxy::DataCountersUpdated(const StreamDataCounters & counters,uint32_t ssrc)
```

Комментарий исходника

```
From StreamDataCountersCallback.
```

<a id="sym-2053092"></a>

## webrtc::SendStatisticsProxy::Notify

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 121 · prototype

```
void webrtc::SendStatisticsProxy::Notify(uint32_t total_bitrate_bps,uint32_t retransmit_bitrate_bps,uint32_t ssrc)
```

Комментарий исходника

```
From BitrateStatisticsObserver.
```

<a id="sym-2053093"></a>

## webrtc::SendStatisticsProxy::FrameCountUpdated

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 126 · prototype

```
void webrtc::SendStatisticsProxy::FrameCountUpdated(const FrameCounts & frame_counts,uint32_t ssrc)
```

Комментарий исходника

```
From FrameCountObserver.
```

<a id="sym-2053094"></a>

## webrtc::SendStatisticsProxy::SendSideDelayUpdated

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 130 · prototype

```
void webrtc::SendStatisticsProxy::SendSideDelayUpdated(int avg_delay_ms,int max_delay_ms,uint32_t ssrc)
```

Комментарий исходника

```
From SendSideDelayObserver.
```

<a id="sym-2053095"></a>

## webrtc::SendStatisticsProxy::SampleCounter::SampleCounter

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 137 · function

```
webrtc::SendStatisticsProxy::SampleCounter::SampleCounter()
```

AST · строки 137–137

```
137 Инициализирует — : sum(0), num_samples(0)
137 Пустое тело функции.
```

<a id="sym-2053096"></a>

## webrtc::SendStatisticsProxy::SampleCounter::~SampleCounter

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 138 · function

```
webrtc::SendStatisticsProxy::SampleCounter::~SampleCounter()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-2053097"></a>

## webrtc::SendStatisticsProxy::SampleCounter::Add

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 139 · prototype

```
void webrtc::SendStatisticsProxy::SampleCounter::Add(int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053098"></a>

## webrtc::SendStatisticsProxy::SampleCounter::Avg

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 140 · prototype

```
int webrtc::SendStatisticsProxy::SampleCounter::Avg(int64_t min_required_samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053099"></a>

## webrtc::SendStatisticsProxy::BoolSampleCounter::BoolSampleCounter

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 148 · function

```
webrtc::SendStatisticsProxy::BoolSampleCounter::BoolSampleCounter()
```

AST · строки 148–148

```
148 Инициализирует — : sum(0), num_samples(0)
148 Пустое тело функции.
```

<a id="sym-2053100"></a>

## webrtc::SendStatisticsProxy::BoolSampleCounter::~BoolSampleCounter

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 149 · function

```
webrtc::SendStatisticsProxy::BoolSampleCounter::~BoolSampleCounter()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-2053101"></a>

## webrtc::SendStatisticsProxy::BoolSampleCounter::Add

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 150 · prototype

```
void webrtc::SendStatisticsProxy::BoolSampleCounter::Add(bool sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053102"></a>

## webrtc::SendStatisticsProxy::BoolSampleCounter::Add

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 151 · prototype

```
void webrtc::SendStatisticsProxy::BoolSampleCounter::Add(bool sample,int64_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053103"></a>

## webrtc::SendStatisticsProxy::BoolSampleCounter::Percent

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 152 · prototype

```
int webrtc::SendStatisticsProxy::BoolSampleCounter::Percent(int64_t min_required_samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053104"></a>

## webrtc::SendStatisticsProxy::BoolSampleCounter::Permille

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 153 · prototype

```
int webrtc::SendStatisticsProxy::BoolSampleCounter::Permille(int64_t min_required_samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053105"></a>

## webrtc::SendStatisticsProxy::BoolSampleCounter::Fraction

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 156 · prototype

```
int webrtc::SendStatisticsProxy::BoolSampleCounter::Fraction(int64_t min_required_samples,float multiplier) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053106"></a>

## webrtc::SendStatisticsProxy::StatsUpdateTimes::StatsUpdateTimes

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 161 · function

```
webrtc::SendStatisticsProxy::StatsUpdateTimes::StatsUpdateTimes()
```

AST · строки 161–161

```
161 Инициализирует — : resolution_update_ms(0), bitrate_update_ms(0)
161 Пустое тело функции.
```

<a id="sym-2053107"></a>

## webrtc::SendStatisticsProxy::TargetRateUpdates::TargetRateUpdates

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 166 · function

```
webrtc::SendStatisticsProxy::TargetRateUpdates::TargetRateUpdates()
```

AST · строки 166–167

```
167 Инициализирует — : pause_resume_events(0), last_paused_or_resumed(false), last_ms(-1)
167 Пустое тело функции.
```

<a id="sym-2053108"></a>

## webrtc::SendStatisticsProxy::FallbackEncoderInfo::FallbackEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 173 · prototype

```
webrtc::SendStatisticsProxy::FallbackEncoderInfo::FallbackEncoderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053109"></a>

## webrtc::SendStatisticsProxy::StatsTimer::Start

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 186 · prototype

```
void webrtc::SendStatisticsProxy::StatsTimer::Start(int64_t now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053110"></a>

## webrtc::SendStatisticsProxy::StatsTimer::Stop

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 187 · prototype

```
void webrtc::SendStatisticsProxy::StatsTimer::Stop(int64_t now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053111"></a>

## webrtc::SendStatisticsProxy::StatsTimer::Restart

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 188 · prototype

```
void webrtc::SendStatisticsProxy::StatsTimer::Restart(int64_t now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053112"></a>

## webrtc::SendStatisticsProxy::TimestampOlderThan::operator ()

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 206 · function

```
bool webrtc::SendStatisticsProxy::TimestampOlderThan::operator ()(uint32_t ts1,uint32_t ts2) const
```

Возвращает результат IsNewerTimestamp с аргументами ts2, ts1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает IsNewerTimestamp(ts2, ts1)
```

<a id="sym-2053113"></a>

## webrtc::SendStatisticsProxy::Frame::Frame

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 211 · function

```
webrtc::SendStatisticsProxy::Frame::Frame(int64_t send_ms,uint32_t width,uint32_t height,int simulcast_idx)
```

AST · строки 211–215

```
212 Инициализирует — : send_ms(send_ms), max_width(width), max_height(height), max_simulcast_idx(simulcast_idx)
215 Пустое тело функции.
```

<a id="sym-2053114"></a>

## webrtc::SendStatisticsProxy::PurgeOldStats

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 224 · prototype

```
void webrtc::SendStatisticsProxy::PurgeOldStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053115"></a>

## webrtc::SendStatisticsProxy::GetStatsEntry

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 225 · prototype

```
VideoSendStream::StreamStats * webrtc::SendStatisticsProxy::GetStatsEntry(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053116"></a>

## webrtc::SendStatisticsProxy::Adaptations::MaskedCpuCounts

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 235 · prototype

```
MaskedAdaptationCounts webrtc::SendStatisticsProxy::Adaptations::MaskedCpuCounts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053117"></a>

## webrtc::SendStatisticsProxy::Adaptations::MaskedQualityCounts

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 236 · prototype

```
MaskedAdaptationCounts webrtc::SendStatisticsProxy::Adaptations::MaskedQualityCounts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053118"></a>

## webrtc::SendStatisticsProxy::Adaptations::set_cpu_counts

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 238 · prototype

```
void webrtc::SendStatisticsProxy::Adaptations::set_cpu_counts(const VideoAdaptationCounters & cpu_counts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053119"></a>

## webrtc::SendStatisticsProxy::Adaptations::set_quality_counts

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 239 · prototype

```
void webrtc::SendStatisticsProxy::Adaptations::set_quality_counts(const VideoAdaptationCounters & quality_counts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053120"></a>

## webrtc::SendStatisticsProxy::Adaptations::cpu_counts

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 241 · prototype

```
VideoAdaptationCounters webrtc::SendStatisticsProxy::Adaptations::cpu_counts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053121"></a>

## webrtc::SendStatisticsProxy::Adaptations::quality_counts

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 242 · prototype

```
VideoAdaptationCounters webrtc::SendStatisticsProxy::Adaptations::quality_counts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053122"></a>

## webrtc::SendStatisticsProxy::Adaptations::UpdateMaskingSettings

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 244 · prototype

```
void webrtc::SendStatisticsProxy::Adaptations::UpdateMaskingSettings(AdaptationSettings cpu_settings,AdaptationSettings quality_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053123"></a>

## webrtc::SendStatisticsProxy::Adaptations::Mask

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 253 · prototype

```
MaskedAdaptationCounts webrtc::SendStatisticsProxy::Adaptations::Mask(const VideoAdaptationCounters & counters,const AdaptationSettings & settings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053124"></a>

## webrtc::SendStatisticsProxy::SetAdaptTimer

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 257 · prototype

```
void webrtc::SendStatisticsProxy::SetAdaptTimer(const MaskedAdaptationCounts & counts,StatsTimer * timer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053125"></a>

## webrtc::SendStatisticsProxy::UpdateAdaptationStats

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 259 · prototype

```
void webrtc::SendStatisticsProxy::UpdateAdaptationStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053126"></a>

## webrtc::SendStatisticsProxy::TryUpdateInitialQualityResolutionAdaptUp

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 260 · prototype

```
void webrtc::SendStatisticsProxy::TryUpdateInitialQualityResolutionAdaptUp(absl::optional<int> old_quality_downscales,absl::optional<int> updated_quality_downscales)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053127"></a>

## webrtc::SendStatisticsProxy::UpdateEncoderFallbackStats

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 265 · prototype

```
void webrtc::SendStatisticsProxy::UpdateEncoderFallbackStats(const CodecSpecificInfo * codec_info,int pixels,int simulcast_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053128"></a>

## webrtc::SendStatisticsProxy::UpdateFallbackDisabledStats

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 269 · prototype

```
void webrtc::SendStatisticsProxy::UpdateFallbackDisabledStats(const CodecSpecificInfo * codec_info,int pixels,int simulcast_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053129"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 280 · prototype

```
VideoEncoderConfig::ContentType content_type_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053130"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 282 · prototype

```
VideoSendStream::Stats stats_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053131"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 283 · prototype

```
std::map<uint32_t,StatsUpdateTimes> update_times_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053132"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 284 · prototype

```
rtc::ExpFilter encode_time_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053133"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 286 · prototype

```
QualityLimitationReasonTracker quality_limitation_reason_tracker_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053134"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 287 · prototype

```
rtc::RateTracker media_byte_rate_tracker_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053135"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 288 · prototype

```
rtc::RateTracker encoded_frame_rate_tracker_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053136"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 291 · prototype

```
std::map<uint32_t,std::unique_ptr<rtc::RateTracker>> encoded_frame_rate_trackers_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053137"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 293 · prototype

```
absl::optional<int64_t> last_outlier_timestamp_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053138"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 295 · prototype

```
int last_num_spatial_layers_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053139"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 296 · prototype

```
int last_num_simulcast_streams_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053140"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 298 · prototype

```
std::array<bool,kMaxSpatialLayers> last_spatial_layer_use_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053141"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 301 · prototype

```
bool bw_limited_layers_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Indicates if the latest bitrate allocation had layers disabled by low
available bandwidth.
```

<a id="sym-2053142"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 303 · prototype

```
bool internal_encoder_scaler_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Indicastes if the encoder internally downscales input image.
```

<a id="sym-2053143"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 304 · prototype

```
Adaptations adaptation_limitations_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053144"></a>

## webrtc::SendStatisticsProxy::UmaSamplesContainer::UmaSamplesContainer

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 318 · prototype

```
webrtc::SendStatisticsProxy::UmaSamplesContainer::UmaSamplesContainer(const char * prefix,const VideoSendStream::Stats & start_stats,Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053145"></a>

## webrtc::SendStatisticsProxy::UmaSamplesContainer::~UmaSamplesContainer

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 321 · prototype

```
webrtc::SendStatisticsProxy::UmaSamplesContainer::~UmaSamplesContainer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053146"></a>

## webrtc::SendStatisticsProxy::UmaSamplesContainer::UpdateHistograms

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 323 · prototype

```
void webrtc::SendStatisticsProxy::UmaSamplesContainer::UpdateHistograms(const RtpConfig & rtp_config,const VideoSendStream::Stats & current_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053147"></a>

## webrtc::SendStatisticsProxy::UmaSamplesContainer::InitializeBitrateCounters

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 326 · prototype

```
void webrtc::SendStatisticsProxy::UmaSamplesContainer::InitializeBitrateCounters(const VideoSendStream::Stats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053148"></a>

## webrtc::SendStatisticsProxy::UmaSamplesContainer::InsertEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 328 · prototype

```
bool webrtc::SendStatisticsProxy::UmaSamplesContainer::InsertEncodedFrame(const EncodedImage & encoded_frame,int simulcast_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053149"></a>

## webrtc::SendStatisticsProxy::UmaSamplesContainer::RemoveOld

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 330 · prototype

```
void webrtc::SendStatisticsProxy::UmaSamplesContainer::RemoveOld(int64_t now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053150"></a>

## webrtc::SendStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/send_statistics_proxy.h, строка 376 · prototype

```
std::unique_ptr<UmaSamplesContainer> uma_container_ webrtc::SendStatisticsProxy::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053151"></a>

## webrtc::StatsCounterObserver::OnMetricUpdated

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 26 · prototype

```
void webrtc::StatsCounterObserver::OnMetricUpdated(int sample)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053152"></a>

## webrtc::StatsCounterObserver::~StatsCounterObserver

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 28 · function

```
webrtc::StatsCounterObserver::~StatsCounterObserver()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-2053153"></a>

## webrtc::AggregatedStats::ToString

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 32 · prototype

```
std::string webrtc::AggregatedStats::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053154"></a>

## webrtc::AggregatedStats::ToStringWithMultiplier

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 33 · prototype

```
std::string webrtc::AggregatedStats::ToStringWithMultiplier(int multiplier) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053155"></a>

## webrtc::StatsCounter::~StatsCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 81 · prototype

```
webrtc::StatsCounter::~StatsCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053156"></a>

## webrtc::StatsCounter::GetMetric

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 84 · prototype

```
bool webrtc::StatsCounter::GetMetric(int * metric) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053157"></a>

## webrtc::StatsCounter::GetValueForEmptyInterval

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 87 · prototype

```
int webrtc::StatsCounter::GetValueForEmptyInterval() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053158"></a>

## webrtc::StatsCounter::GetStats

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 90 · prototype

```
AggregatedStats webrtc::StatsCounter::GetStats()
```

Комментарий исходника

```
Gets aggregated stats (i.e. aggregate of periodically computed metrics).
```

<a id="sym-2053159"></a>

## webrtc::StatsCounter::ProcessAndGetStats

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 93 · prototype

```
AggregatedStats webrtc::StatsCounter::ProcessAndGetStats()
```

Комментарий исходника

```
Reports metrics for elapsed intervals to AggregatedCounter and GetStats.
```

<a id="sym-2053160"></a>

## webrtc::StatsCounter::ProcessAndPause

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 97 · prototype

```
void webrtc::StatsCounter::ProcessAndPause()
```

Комментарий исходника

```
Reports metrics for elapsed intervals to AggregatedCounter and pauses stats
(i.e. empty intervals will be discarded until next sample is added).
```

<a id="sym-2053161"></a>

## webrtc::StatsCounter::ProcessAndPauseForDuration

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 101 · prototype

```
void webrtc::StatsCounter::ProcessAndPauseForDuration(int64_t min_pause_time_ms)
```

Комментарий исходника

```
As above with a minimum pause time. Added samples within this interval will
not resume the stats (i.e. stop the pause).
```

<a id="sym-2053162"></a>

## webrtc::StatsCounter::ProcessAndStopPause

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 104 · prototype

```
void webrtc::StatsCounter::ProcessAndStopPause()
```

Комментарий исходника

```
Reports metrics for elapsed intervals to AggregatedCounter and stops pause.
```

<a id="sym-2053163"></a>

## webrtc::StatsCounter::HasSample

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 107 · prototype

```
bool webrtc::StatsCounter::HasSample() const
```

Комментарий исходника

```
Checks if a sample has been added (i.e. Add or Set called).
```

<a id="sym-2053164"></a>

## webrtc::StatsCounter::StatsCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 110 · prototype

```
webrtc::StatsCounter::StatsCounter(Clock * clock,int64_t process_intervals_ms,bool include_empty_intervals,StatsCounterObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053165"></a>

## webrtc::StatsCounter::Add

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 115 · prototype

```
void webrtc::StatsCounter::Add(int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053166"></a>

## webrtc::StatsCounter::Set

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 116 · prototype

```
void webrtc::StatsCounter::Set(int64_t sample,uint32_t stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053167"></a>

## webrtc::StatsCounter::SetLast

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 117 · prototype

```
void webrtc::StatsCounter::SetLast(int64_t sample,uint32_t stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053168"></a>

## webrtc::StatsCounter::TimeToProcess

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 125 · prototype

```
bool webrtc::StatsCounter::TimeToProcess(int * num_elapsed_intervals)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053169"></a>

## webrtc::StatsCounter::TryProcess

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 126 · prototype

```
void webrtc::StatsCounter::TryProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053170"></a>

## webrtc::StatsCounter::ReportMetricToAggregatedCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 127 · prototype

```
void webrtc::StatsCounter::ReportMetricToAggregatedCounter(int value,int num_values_to_add) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053171"></a>

## webrtc::StatsCounter::IncludeEmptyIntervals

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 128 · prototype

```
bool webrtc::StatsCounter::IncludeEmptyIntervals() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053172"></a>

## webrtc::StatsCounter::Resume

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 129 · prototype

```
void webrtc::StatsCounter::Resume()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053173"></a>

## webrtc::StatsCounter::ResumeIfMinTimePassed

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 130 · prototype

```
void webrtc::StatsCounter::ResumeIfMinTimePassed()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053174"></a>

## webrtc::AvgCounter::AvgCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 152 · prototype

```
webrtc::AvgCounter::AvgCounter(Clock * clock,StatsCounterObserver * observer,bool include_empty_intervals)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053175"></a>

## webrtc::AvgCounter::~AvgCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 155 · function

```
webrtc::AvgCounter::~AvgCounter()
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-2053176"></a>

## webrtc::AvgCounter::AvgCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 157 · prototype

```
webrtc::AvgCounter::AvgCounter(const AvgCounter &)
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2053177"></a>

## webrtc::AvgCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 158 · prototype

```
AvgCounter & webrtc::AvgCounter::operator =(const AvgCounter &)
```

Явное объявление · строки 158–158

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2053178"></a>

## webrtc::AvgCounter::Add

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 160 · prototype

```
void webrtc::AvgCounter::Add(int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053179"></a>

## webrtc::AvgCounter::GetMetric

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 163 · prototype

```
bool webrtc::AvgCounter::GetMetric(int * metric) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053180"></a>

## webrtc::AvgCounter::GetValueForEmptyInterval

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 166 · prototype

```
int webrtc::AvgCounter::GetValueForEmptyInterval() const
```

Комментарий исходника

```
Returns the last computed metric (i.e. from GetMetric).
```

<a id="sym-2053181"></a>

## webrtc::MaxCounter::MaxCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 177 · prototype

```
webrtc::MaxCounter::MaxCounter(Clock * clock,StatsCounterObserver * observer,int64_t process_intervals_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053182"></a>

## webrtc::MaxCounter::~MaxCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 180 · function

```
webrtc::MaxCounter::~MaxCounter()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-2053183"></a>

## webrtc::MaxCounter::MaxCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 182 · prototype

```
webrtc::MaxCounter::MaxCounter(const MaxCounter &)
```

Явное объявление · строки 182–182

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2053184"></a>

## webrtc::MaxCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 183 · prototype

```
MaxCounter & webrtc::MaxCounter::operator =(const MaxCounter &)
```

Явное объявление · строки 183–183

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2053185"></a>

## webrtc::MaxCounter::Add

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 185 · prototype

```
void webrtc::MaxCounter::Add(int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053186"></a>

## webrtc::MaxCounter::GetMetric

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 188 · prototype

```
bool webrtc::MaxCounter::GetMetric(int * metric) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053187"></a>

## webrtc::MaxCounter::GetValueForEmptyInterval

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 189 · prototype

```
int webrtc::MaxCounter::GetValueForEmptyInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053188"></a>

## webrtc::PercentCounter::PercentCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 200 · prototype

```
webrtc::PercentCounter::PercentCounter(Clock * clock,StatsCounterObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053189"></a>

## webrtc::PercentCounter::~PercentCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 201 · function

```
webrtc::PercentCounter::~PercentCounter()
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-2053190"></a>

## webrtc::PercentCounter::PercentCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 203 · prototype

```
webrtc::PercentCounter::PercentCounter(const PercentCounter &)
```

Явное объявление · строки 203–203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2053191"></a>

## webrtc::PercentCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 204 · prototype

```
PercentCounter & webrtc::PercentCounter::operator =(const PercentCounter &)
```

Явное объявление · строки 204–204

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2053192"></a>

## webrtc::PercentCounter::Add

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 206 · prototype

```
void webrtc::PercentCounter::Add(bool sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053193"></a>

## webrtc::PercentCounter::GetMetric

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 209 · prototype

```
bool webrtc::PercentCounter::GetMetric(int * metric) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053194"></a>

## webrtc::PercentCounter::GetValueForEmptyInterval

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 210 · prototype

```
int webrtc::PercentCounter::GetValueForEmptyInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053195"></a>

## webrtc::PermilleCounter::PermilleCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 221 · prototype

```
webrtc::PermilleCounter::PermilleCounter(Clock * clock,StatsCounterObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053196"></a>

## webrtc::PermilleCounter::~PermilleCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 222 · function

```
webrtc::PermilleCounter::~PermilleCounter()
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-2053197"></a>

## webrtc::PermilleCounter::PermilleCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 224 · prototype

```
webrtc::PermilleCounter::PermilleCounter(const PermilleCounter &)
```

Явное объявление · строки 224–224

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2053198"></a>

## webrtc::PermilleCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 225 · prototype

```
PermilleCounter & webrtc::PermilleCounter::operator =(const PermilleCounter &)
```

Явное объявление · строки 225–225

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2053199"></a>

## webrtc::PermilleCounter::Add

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 227 · prototype

```
void webrtc::PermilleCounter::Add(bool sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053200"></a>

## webrtc::PermilleCounter::GetMetric

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 230 · prototype

```
bool webrtc::PermilleCounter::GetMetric(int * metric) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053201"></a>

## webrtc::PermilleCounter::GetValueForEmptyInterval

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 231 · prototype

```
int webrtc::PermilleCounter::GetValueForEmptyInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053202"></a>

## webrtc::RateCounter::RateCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 247 · prototype

```
webrtc::RateCounter::RateCounter(Clock * clock,StatsCounterObserver * observer,bool include_empty_intervals)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053203"></a>

## webrtc::RateCounter::~RateCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 250 · function

```
webrtc::RateCounter::~RateCounter()
```

AST · строки 250–250

```
250 Пустое тело функции.
```

<a id="sym-2053204"></a>

## webrtc::RateCounter::RateCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 252 · prototype

```
webrtc::RateCounter::RateCounter(const RateCounter &)
```

Явное объявление · строки 252–252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2053205"></a>

## webrtc::RateCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 253 · prototype

```
RateCounter & webrtc::RateCounter::operator =(const RateCounter &)
```

Явное объявление · строки 253–253

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2053206"></a>

## webrtc::RateCounter::Add

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 255 · prototype

```
void webrtc::RateCounter::Add(int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053207"></a>

## webrtc::RateCounter::GetMetric

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 258 · prototype

```
bool webrtc::RateCounter::GetMetric(int * metric) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053208"></a>

## webrtc::RateCounter::GetValueForEmptyInterval

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 259 · prototype

```
int webrtc::RateCounter::GetValueForEmptyInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053209"></a>

## webrtc::RateAccCounter::RateAccCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 275 · prototype

```
webrtc::RateAccCounter::RateAccCounter(Clock * clock,StatsCounterObserver * observer,bool include_empty_intervals)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053210"></a>

## webrtc::RateAccCounter::~RateAccCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 278 · function

```
webrtc::RateAccCounter::~RateAccCounter()
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-2053211"></a>

## webrtc::RateAccCounter::RateAccCounter

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 280 · prototype

```
webrtc::RateAccCounter::RateAccCounter(const RateAccCounter &)
```

Явное объявление · строки 280–280

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2053212"></a>

## webrtc::RateAccCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 281 · prototype

```
RateAccCounter & webrtc::RateAccCounter::operator =(const RateAccCounter &)
```

Явное объявление · строки 281–281

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2053213"></a>

## webrtc::RateAccCounter::Set

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 283 · prototype

```
void webrtc::RateAccCounter::Set(int64_t sample,uint32_t stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053214"></a>

## webrtc::RateAccCounter::SetLast

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 287 · prototype

```
void webrtc::RateAccCounter::SetLast(int64_t sample,uint32_t stream_id)
```

Комментарий исходника

```
Sets the value for previous interval.
To be used if a value other than zero is initially required.
```

<a id="sym-2053215"></a>

## webrtc::RateAccCounter::GetMetric

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 290 · prototype

```
bool webrtc::RateAccCounter::GetMetric(int * metric) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053216"></a>

## webrtc::RateAccCounter::GetValueForEmptyInterval

Source/ThirdParty/WebRTC/5414/Include/video/stats_counter.h, строка 291 · prototype

```
int webrtc::RateAccCounter::GetValueForEmptyInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053217"></a>

## webrtc::StreamSynchronization::Measurements::Measurements

Source/ThirdParty/WebRTC/5414/Include/video/stream_synchronization.h, строка 23 · function

```
webrtc::StreamSynchronization::Measurements::Measurements()
```

AST · строки 23–23

```
23 Инициализирует — : latest_receive_time_ms(0), latest_timestamp(0)
23 Пустое тело функции.
```

<a id="sym-2053218"></a>

## webrtc::StreamSynchronization::StreamSynchronization

Source/ThirdParty/WebRTC/5414/Include/video/stream_synchronization.h, строка 29 · prototype

```
webrtc::StreamSynchronization::StreamSynchronization(uint32_t video_stream_id,uint32_t audio_stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053219"></a>

## webrtc::StreamSynchronization::ComputeDelays

Source/ThirdParty/WebRTC/5414/Include/video/stream_synchronization.h, строка 31 · prototype

```
bool webrtc::StreamSynchronization::ComputeDelays(int relative_delay_ms,int current_audio_delay_ms,int * total_audio_delay_target_ms,int * total_video_delay_target_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053220"></a>

## webrtc::StreamSynchronization::ComputeRelativeDelay

Source/ThirdParty/WebRTC/5414/Include/video/stream_synchronization.h, строка 39 · prototype

```
bool webrtc::StreamSynchronization::ComputeRelativeDelay(const Measurements & audio_measurement,const Measurements & video_measurement,int * relative_delay_ms)
```

Комментарий исходника

```
On success `relative_delay_ms` contains the number of milliseconds later
video is rendered relative audio. If audio is played back later than video
`relative_delay_ms` will be negative.
```

<a id="sym-2053221"></a>

## webrtc::StreamSynchronization::SetTargetBufferingDelay

Source/ThirdParty/WebRTC/5414/Include/video/stream_synchronization.h, строка 45 · prototype

```
void webrtc::StreamSynchronization::SetTargetBufferingDelay(int target_delay_ms)
```

Комментарий исходника

```
Set target buffering delay. Audio and video will be delayed by at least
`target_delay_ms`.
```

<a id="sym-2053222"></a>

## webrtc::StreamSynchronization::ReduceAudioDelay

Source/ThirdParty/WebRTC/5414/Include/video/stream_synchronization.h, строка 48 · prototype

```
void webrtc::StreamSynchronization::ReduceAudioDelay()
```

Комментарий исходника

```
Lowers the audio delay by 10%. Can be used to recover from errors.
```

<a id="sym-2053223"></a>

## webrtc::StreamSynchronization::ReduceVideoDelay

Source/ThirdParty/WebRTC/5414/Include/video/stream_synchronization.h, строка 51 · prototype

```
void webrtc::StreamSynchronization::ReduceVideoDelay()
```

Комментарий исходника

```
Lowers the video delay by 10%. Can be used to recover from errors.
```

<a id="sym-2053224"></a>

## webrtc::StreamSynchronization::audio_stream_id

Source/ThirdParty/WebRTC/5414/Include/video/stream_synchronization.h, строка 53 · function

```
uint32_t webrtc::StreamSynchronization::audio_stream_id() const
```

AST · строки 53–53

```
53 Возвращает audio_stream_id_
```

<a id="sym-2053225"></a>

## webrtc::StreamSynchronization::video_stream_id

Source/ThirdParty/WebRTC/5414/Include/video/stream_synchronization.h, строка 54 · function

```
uint32_t webrtc::StreamSynchronization::video_stream_id() const
```

AST · строки 54–54

```
54 Возвращает video_stream_id_
```

<a id="sym-2053226"></a>

## webrtc::TaskQueueFrameDecodeScheduler::TaskQueueFrameDecodeScheduler

Source/ThirdParty/WebRTC/5414/Include/video/task_queue_frame_decode_scheduler.h, строка 22 · prototype

```
webrtc::TaskQueueFrameDecodeScheduler::TaskQueueFrameDecodeScheduler(Clock * clock,TaskQueueBase * const bookkeeping_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053227"></a>

## webrtc::TaskQueueFrameDecodeScheduler::TaskQueueFrameDecodeScheduler

Source/ThirdParty/WebRTC/5414/Include/video/task_queue_frame_decode_scheduler.h, строка 25 · prototype

```
webrtc::TaskQueueFrameDecodeScheduler::TaskQueueFrameDecodeScheduler(const TaskQueueFrameDecodeScheduler &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2053228"></a>

## webrtc::TaskQueueFrameDecodeScheduler::operator =

Source/ThirdParty/WebRTC/5414/Include/video/task_queue_frame_decode_scheduler.h, строка 26 · prototype

```
TaskQueueFrameDecodeScheduler & webrtc::TaskQueueFrameDecodeScheduler::operator =(const TaskQueueFrameDecodeScheduler &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2053229"></a>

## webrtc::TaskQueueFrameDecodeScheduler::ScheduledRtpTimestamp

Source/ThirdParty/WebRTC/5414/Include/video/task_queue_frame_decode_scheduler.h, строка 30 · prototype

```
absl::optional<uint32_t> webrtc::TaskQueueFrameDecodeScheduler::ScheduledRtpTimestamp()
```

Комментарий исходника

```
FrameDecodeScheduler implementation.
```

<a id="sym-2053230"></a>

## webrtc::TaskQueueFrameDecodeScheduler::ScheduleFrame

Source/ThirdParty/WebRTC/5414/Include/video/task_queue_frame_decode_scheduler.h, строка 31 · prototype

```
void webrtc::TaskQueueFrameDecodeScheduler::ScheduleFrame(uint32_t rtp,FrameDecodeTiming::FrameSchedule schedule,FrameReleaseCallback cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053231"></a>

## webrtc::TaskQueueFrameDecodeScheduler::CancelOutstanding

Source/ThirdParty/WebRTC/5414/Include/video/task_queue_frame_decode_scheduler.h, строка 34 · prototype

```
void webrtc::TaskQueueFrameDecodeScheduler::CancelOutstanding()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053232"></a>

## webrtc::TaskQueueFrameDecodeScheduler::Stop

Source/ThirdParty/WebRTC/5414/Include/video/task_queue_frame_decode_scheduler.h, строка 35 · prototype

```
void webrtc::TaskQueueFrameDecodeScheduler::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053233"></a>

## webrtc::MockVideoStreamEncoder::ConfigureEncoder

Source/ThirdParty/WebRTC/5414/Include/video/test/mock_video_stream_encoder.h, строка 60 · function

```
void webrtc::MockVideoStreamEncoder::ConfigureEncoder(VideoEncoderConfig config,size_t max_data_payload_length)
```

Передаёт управление MockedConfigureEncoder с аргументами config, max_data_payload_length. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает MockedConfigureEncoder(config, max_data_payload_length)
```

<a id="sym-2053234"></a>

## webrtc::internal::TransportAdapter::TransportAdapter

Source/ThirdParty/WebRTC/5414/Include/video/transport_adapter.h, строка 25 · prototype

```
webrtc::internal::TransportAdapter::TransportAdapter(Transport * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053235"></a>

## webrtc::internal::TransportAdapter::SendRtp

Source/ThirdParty/WebRTC/5414/Include/video/transport_adapter.h, строка 28 · prototype

```
bool webrtc::internal::TransportAdapter::SendRtp(const uint8_t * packet,size_t length,const PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053236"></a>

## webrtc::internal::TransportAdapter::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/video/transport_adapter.h, строка 31 · prototype

```
bool webrtc::internal::TransportAdapter::SendRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053237"></a>

## webrtc::internal::TransportAdapter::Enable

Source/ThirdParty/WebRTC/5414/Include/video/transport_adapter.h, строка 33 · prototype

```
void webrtc::internal::TransportAdapter::Enable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053238"></a>

## webrtc::internal::TransportAdapter::Disable

Source/ThirdParty/WebRTC/5414/Include/video/transport_adapter.h, строка 34 · prototype

```
void webrtc::internal::TransportAdapter::Disable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053239"></a>

## webrtc::UniqueTimestampCounter::UniqueTimestampCounter

Source/ThirdParty/WebRTC/5414/Include/video/unique_timestamp_counter.h, строка 23 · prototype

```
webrtc::UniqueTimestampCounter::UniqueTimestampCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053240"></a>

## webrtc::UniqueTimestampCounter::UniqueTimestampCounter

Source/ThirdParty/WebRTC/5414/Include/video/unique_timestamp_counter.h, строка 24 · prototype

```
webrtc::UniqueTimestampCounter::UniqueTimestampCounter(const UniqueTimestampCounter &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2053241"></a>

## webrtc::UniqueTimestampCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/video/unique_timestamp_counter.h, строка 25 · prototype

```
UniqueTimestampCounter & webrtc::UniqueTimestampCounter::operator =(const UniqueTimestampCounter &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2053242"></a>

## webrtc::UniqueTimestampCounter::~UniqueTimestampCounter

Source/ThirdParty/WebRTC/5414/Include/video/unique_timestamp_counter.h, строка 26 · prototype

```
webrtc::UniqueTimestampCounter::~UniqueTimestampCounter()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2053243"></a>

## webrtc::UniqueTimestampCounter::Add

Source/ThirdParty/WebRTC/5414/Include/video/unique_timestamp_counter.h, строка 28 · prototype

```
void webrtc::UniqueTimestampCounter::Add(uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053244"></a>

## webrtc::UniqueTimestampCounter::GetUniqueSeen

Source/ThirdParty/WebRTC/5414/Include/video/unique_timestamp_counter.h, строка 30 · function

```
int webrtc::UniqueTimestampCounter::GetUniqueSeen() const
```

AST · строки 30–30

```
30 Возвращает unique_seen_
```

<a id="sym-2053245"></a>

## webrtc::VideoAnalyzer::VideoAnalyzer

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 40 · prototype

```
webrtc::VideoAnalyzer::VideoAnalyzer(test::LayerFilteringTransport * transport,const std::string & test_label,double avg_psnr_threshold,double avg_ssim_threshold,int duration_frames,TimeDelta test_duration,FILE * graph_data_output_file,const std::string & graph_title,uint32_t ssrc_to_analyze,uint32_t rtx_ssrc_to_analyze,size_t selected_stream,int selected_sl,int selected_tl,bool is_quick_test_enabled,Clock * clock,std::string rtp_dump_name,TaskQueueBase * task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053246"></a>

## webrtc::VideoAnalyzer::~VideoAnalyzer

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 57 · prototype

```
webrtc::VideoAnalyzer::~VideoAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053247"></a>

## webrtc::VideoAnalyzer::SetReceiver

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 59 · prototype

```
void webrtc::VideoAnalyzer::SetReceiver(PacketReceiver * receiver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053248"></a>

## webrtc::VideoAnalyzer::SetSource

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 60 · prototype

```
void webrtc::VideoAnalyzer::SetSource(rtc::VideoSourceInterface<VideoFrame> * video_source,bool respect_sink_wants)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053249"></a>

## webrtc::VideoAnalyzer::SetCall

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 62 · prototype

```
void webrtc::VideoAnalyzer::SetCall(Call * call)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053250"></a>

## webrtc::VideoAnalyzer::SetSendStream

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 63 · prototype

```
void webrtc::VideoAnalyzer::SetSendStream(VideoSendStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053251"></a>

## webrtc::VideoAnalyzer::SetReceiveStream

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 64 · prototype

```
void webrtc::VideoAnalyzer::SetReceiveStream(VideoReceiveStreamInterface * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053252"></a>

## webrtc::VideoAnalyzer::SetAudioReceiveStream

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 65 · prototype

```
void webrtc::VideoAnalyzer::SetAudioReceiveStream(AudioReceiveStreamInterface * recv_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053253"></a>

## webrtc::VideoAnalyzer::InputInterface

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 67 · prototype

```
rtc::VideoSinkInterface<VideoFrame> * webrtc::VideoAnalyzer::InputInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053254"></a>

## webrtc::VideoAnalyzer::OutputInterface

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 68 · prototype

```
rtc::VideoSourceInterface<VideoFrame> * webrtc::VideoAnalyzer::OutputInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053255"></a>

## webrtc::VideoAnalyzer::DeliverPacket

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 70 · prototype

```
DeliveryStatus webrtc::VideoAnalyzer::DeliverPacket(MediaType media_type,rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053256"></a>

## webrtc::VideoAnalyzer::PreEncodeOnFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 74 · prototype

```
void webrtc::VideoAnalyzer::PreEncodeOnFrame(const VideoFrame & video_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053257"></a>

## webrtc::VideoAnalyzer::PostEncodeOnFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 75 · prototype

```
void webrtc::VideoAnalyzer::PostEncodeOnFrame(size_t stream_id,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053258"></a>

## webrtc::VideoAnalyzer::SendRtp

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 77 · prototype

```
bool webrtc::VideoAnalyzer::SendRtp(const uint8_t * packet,size_t length,const PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053259"></a>

## webrtc::VideoAnalyzer::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 81 · prototype

```
bool webrtc::VideoAnalyzer::SendRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053260"></a>

## webrtc::VideoAnalyzer::OnFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 82 · prototype

```
void webrtc::VideoAnalyzer::OnFrame(const VideoFrame & video_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053261"></a>

## webrtc::VideoAnalyzer::Wait

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 83 · prototype

```
void webrtc::VideoAnalyzer::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053262"></a>

## webrtc::VideoAnalyzer::StartMeasuringCpuProcessTime

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 85 · prototype

```
void webrtc::VideoAnalyzer::StartMeasuringCpuProcessTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053263"></a>

## webrtc::VideoAnalyzer::StopMeasuringCpuProcessTime

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 86 · prototype

```
void webrtc::VideoAnalyzer::StopMeasuringCpuProcessTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053264"></a>

## webrtc::VideoAnalyzer::StartExcludingCpuThreadTime

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 87 · prototype

```
void webrtc::VideoAnalyzer::StartExcludingCpuThreadTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053265"></a>

## webrtc::VideoAnalyzer::StopExcludingCpuThreadTime

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 88 · prototype

```
void webrtc::VideoAnalyzer::StopExcludingCpuThreadTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053266"></a>

## webrtc::VideoAnalyzer::GetCpuUsagePercent

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 89 · prototype

```
double webrtc::VideoAnalyzer::GetCpuUsagePercent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053267"></a>

## webrtc::VideoAnalyzer::FrameComparison::FrameComparison

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 96 · prototype

```
webrtc::VideoAnalyzer::FrameComparison::FrameComparison()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053268"></a>

## webrtc::VideoAnalyzer::FrameComparison::FrameComparison

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 97 · prototype

```
webrtc::VideoAnalyzer::FrameComparison::FrameComparison(const VideoFrame & reference,const VideoFrame & render,bool dropped,int64_t input_time_ms,int64_t send_time_ms,int64_t recv_time_ms,int64_t render_time_ms,size_t encoded_frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053269"></a>

## webrtc::VideoAnalyzer::FrameComparison::FrameComparison

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 105 · prototype

```
webrtc::VideoAnalyzer::FrameComparison::FrameComparison(bool dropped,int64_t input_time_ms,int64_t send_time_ms,int64_t recv_time_ms,int64_t render_time_ms,size_t encoded_frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053270"></a>

## webrtc::VideoAnalyzer::Sample::Sample

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 123 · prototype

```
webrtc::VideoAnalyzer::Sample::Sample(int dropped,int64_t input_time_ms,int64_t send_time_ms,int64_t recv_time_ms,int64_t render_time_ms,size_t encoded_frame_size,double psnr,double ssim)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053271"></a>

## webrtc::VideoAnalyzer::CapturedFrameForwarder::CapturedFrameForwarder

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 150 · prototype

```
webrtc::VideoAnalyzer::CapturedFrameForwarder::CapturedFrameForwarder(VideoAnalyzer * analyzer,Clock * clock,int frames_to_capture,TimeDelta test_duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053272"></a>

## webrtc::VideoAnalyzer::CapturedFrameForwarder::SetSource

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 154 · prototype

```
void webrtc::VideoAnalyzer::CapturedFrameForwarder::SetSource(rtc::VideoSourceInterface<VideoFrame> * video_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053273"></a>

## webrtc::VideoAnalyzer::CapturedFrameForwarder::OnFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 157 · prototype

```
void webrtc::VideoAnalyzer::CapturedFrameForwarder::OnFrame(const VideoFrame & video_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053274"></a>

## webrtc::VideoAnalyzer::CapturedFrameForwarder::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 161 · prototype

```
void webrtc::VideoAnalyzer::CapturedFrameForwarder::AddOrUpdateSink(rtc::VideoSinkInterface<VideoFrame> * sink,const rtc::VideoSinkWants & wants)
```

Комментарий исходника

```
Called when `send_stream_.SetSource()` is called.
```

<a id="sym-2053275"></a>

## webrtc::VideoAnalyzer::CapturedFrameForwarder::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 166 · prototype

```
void webrtc::VideoAnalyzer::CapturedFrameForwarder::RemoveSink(rtc::VideoSinkInterface<VideoFrame> * sink)
```

Комментарий исходника

```
Called by `send_stream_` when `send_stream_.SetSource()` is called.
```

<a id="sym-2053276"></a>

## webrtc::VideoAnalyzer::CapturedFrameForwarder::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 172 · prototype

```
rtc::VideoSinkInterface<VideoFrame> * send_stream_input_ webrtc::VideoAnalyzer::CapturedFrameForwarder::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053277"></a>

## webrtc::VideoAnalyzer::CapturedFrameForwarder::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 175 · prototype

```
int captured_frames_ webrtc::VideoAnalyzer::CapturedFrameForwarder::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053278"></a>

## webrtc::VideoAnalyzer::IsInSelectedSpatialAndTemporalLayer

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 185 · prototype

```
bool webrtc::VideoAnalyzer::IsInSelectedSpatialAndTemporalLayer(const RtpPacket & rtp_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053279"></a>

## webrtc::VideoAnalyzer::AddFrameComparison

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 187 · prototype

```
void webrtc::VideoAnalyzer::AddFrameComparison(const VideoFrame & reference,const VideoFrame & render,bool dropped,int64_t render_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053280"></a>

## webrtc::VideoAnalyzer::PollStats

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 193 · prototype

```
void webrtc::VideoAnalyzer::PollStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053281"></a>

## webrtc::VideoAnalyzer::FrameComparisonThread

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 194 · prototype

```
void webrtc::VideoAnalyzer::FrameComparisonThread(void * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053282"></a>

## webrtc::VideoAnalyzer::CompareFrames

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 195 · prototype

```
bool webrtc::VideoAnalyzer::CompareFrames()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053283"></a>

## webrtc::VideoAnalyzer::PopComparison

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 196 · prototype

```
bool webrtc::VideoAnalyzer::PopComparison(FrameComparison * comparison)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053284"></a>

## webrtc::VideoAnalyzer::FrameRecorded

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 198 · prototype

```
void webrtc::VideoAnalyzer::FrameRecorded()
```

Комментарий исходника

```
Increment counter for number of frames received for comparison.
```

<a id="sym-2053285"></a>

## webrtc::VideoAnalyzer::AllFramesRecorded

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 200 · prototype

```
bool webrtc::VideoAnalyzer::AllFramesRecorded()
```

Комментарий исходника

```
Returns true if all frames to be compared have been taken from the queue.
```

<a id="sym-2053286"></a>

## webrtc::VideoAnalyzer::AllFramesRecordedLocked

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 201 · prototype

```
bool webrtc::VideoAnalyzer::AllFramesRecordedLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053287"></a>

## webrtc::VideoAnalyzer::FrameProcessed

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 204 · prototype

```
bool webrtc::VideoAnalyzer::FrameProcessed()
```

Комментарий исходника

```
Increase count of number of frames processed. Returns true if this was the
last frame to be processed.
```

<a id="sym-2053288"></a>

## webrtc::VideoAnalyzer::PrintResults

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 205 · prototype

```
void webrtc::VideoAnalyzer::PrintResults()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053289"></a>

## webrtc::VideoAnalyzer::PerformFrameComparison

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 206 · prototype

```
void webrtc::VideoAnalyzer::PerformFrameComparison(const FrameComparison & comparison)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053290"></a>

## webrtc::VideoAnalyzer::PrintResult

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 208 · prototype

```
void webrtc::VideoAnalyzer::PrintResult(absl::string_view result_type,const SamplesStatsCounter & stats,webrtc::test::Unit unit,webrtc::test::ImprovementDirection improvement_direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053291"></a>

## webrtc::VideoAnalyzer::PrintResultWithExternalMean

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 212 · prototype

```
void webrtc::VideoAnalyzer::PrintResultWithExternalMean(absl::string_view result_type,double mean,const SamplesStatsCounter & stats,webrtc::test::Unit unit,webrtc::test::ImprovementDirection improvement_direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053292"></a>

## webrtc::VideoAnalyzer::PrintSamplesToFile

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 218 · prototype

```
void webrtc::VideoAnalyzer::PrintSamplesToFile(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053293"></a>

## webrtc::VideoAnalyzer::AddCapturedFrameForComparison

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 219 · prototype

```
void webrtc::VideoAnalyzer::AddCapturedFrameForComparison(const VideoFrame & video_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053294"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 237 · prototype

```
std::vector<Sample> samples_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053295"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 238 · prototype

```
SamplesStatsCounter sender_time_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053296"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 239 · prototype

```
SamplesStatsCounter receiver_time_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053297"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 240 · prototype

```
SamplesStatsCounter network_time_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053298"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 241 · prototype

```
SamplesStatsCounter psnr_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053299"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 242 · prototype

```
SamplesStatsCounter ssim_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053300"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 243 · prototype

```
SamplesStatsCounter end_to_end_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053301"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 244 · prototype

```
SamplesStatsCounter rendered_delta_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053302"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 245 · prototype

```
SamplesStatsCounter encoded_frame_size_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053303"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 246 · prototype

```
SamplesStatsCounter encode_frame_rate_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053304"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 247 · prototype

```
SamplesStatsCounter encode_time_ms_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053305"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 248 · prototype

```
SamplesStatsCounter encode_usage_percent_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053306"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 249 · prototype

```
double mean_decode_time_ms_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053307"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 250 · prototype

```
SamplesStatsCounter decode_time_ms_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053308"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 251 · prototype

```
SamplesStatsCounter decode_time_max_ms_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053309"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 252 · prototype

```
SamplesStatsCounter media_bitrate_bps_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053310"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 253 · prototype

```
SamplesStatsCounter fec_bitrate_bps_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053311"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 254 · prototype

```
SamplesStatsCounter send_bandwidth_bps_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053312"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 255 · prototype

```
SamplesStatsCounter memory_usage_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053313"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 256 · prototype

```
SamplesStatsCounter audio_expand_rate_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053314"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 257 · prototype

```
SamplesStatsCounter audio_accelerate_rate_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053315"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 258 · prototype

```
SamplesStatsCounter audio_jitter_buffer_ms_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053316"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 259 · prototype

```
SamplesStatsCounter pixels_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053317"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 261 · prototype

```
absl::optional<FrameWithPsnr> worst_frame_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Rendered frame with worst PSNR is saved for further analysis.
```

<a id="sym-2053318"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 263 · prototype

```
SamplesStatsCounter time_between_freezes_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Freeze metrics.
```

<a id="sym-2053319"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 264 · prototype

```
uint32_t freeze_count_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053320"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 265 · prototype

```
uint32_t total_freezes_duration_ms_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053321"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 266 · prototype

```
uint32_t total_frames_duration_ms_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053322"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 267 · prototype

```
double sum_squared_frame_durations_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053323"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 269 · prototype

```
double decode_frame_rate_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053324"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 270 · prototype

```
double render_frame_rate_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053325"></a>

## webrtc::VideoAnalyzer::RTC_ACQUIRED_BEFORE

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 274 · prototype

```
Mutex lock_ webrtc::VideoAnalyzer::RTC_ACQUIRED_BEFORE(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1748)

<a id="sym-2053326"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 278 · prototype

```
int frames_recorded_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053327"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 279 · prototype

```
int frames_processed_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053328"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 280 · prototype

```
int captured_frames_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053329"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 281 · prototype

```
int dropped_frames_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053330"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 282 · prototype

```
int dropped_frames_before_first_encode_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053331"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 283 · prototype

```
int dropped_frames_before_rendering_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053332"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 284 · prototype

```
int64_t last_render_time_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053333"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 285 · prototype

```
int64_t last_render_delta_ms_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053334"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 286 · prototype

```
int64_t last_unfreeze_time_ms_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053335"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 287 · prototype

```
uint32_t rtp_timestamp_delta_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053336"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 290 · prototype

```
int64_t cpu_time_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(cpu_measurement_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053337"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 291 · prototype

```
int64_t wallclock_time_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(cpu_measurement_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053338"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 293 · prototype

```
std::deque<VideoFrame> frames_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053339"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 294 · prototype

```
absl::optional<VideoFrame> last_rendered_frame_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053340"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 295 · prototype

```
rtc::TimestampWrapAroundHandler wrap_handler_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053341"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 296 · prototype

```
std::map<int64_t,int64_t> send_times_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053342"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 297 · prototype

```
std::map<int64_t,int64_t> recv_times_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053343"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 298 · prototype

```
std::map<int64_t,size_t> encoded_frame_sizes_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053344"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 299 · prototype

```
absl::optional<uint32_t> first_encoded_timestamp_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053345"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 300 · prototype

```
absl::optional<uint32_t> first_sent_timestamp_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053346"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 307 · prototype

```
std::deque<FrameComparison> comparisons_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053347"></a>

## webrtc::VideoAnalyzer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_analyzer.h, строка 308 · prototype

```
bool quit_ webrtc::VideoAnalyzer::RTC_GUARDED_BY(comparison_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053348"></a>

## webrtc::RunLoopbackTest

Source/ThirdParty/WebRTC/5414/Include/video/video_loopback.h, строка 16 · prototype

```
int webrtc::RunLoopbackTest(int argc,char * argv[])
```

Комментарий исходника

```
Expose the main test method.
```

<a id="sym-2053349"></a>

## webrtc::internal::VideoQualityObserver::VideoQualityObserver

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 36 · prototype

```
webrtc::internal::VideoQualityObserver::VideoQualityObserver()
```

Комментарий исходника

```
Use either VideoQualityObserver::kBlockyQpThresholdVp8 or
VideoQualityObserver::kBlockyQpThresholdVp9.
```

<a id="sym-2053350"></a>

## webrtc::internal::VideoQualityObserver::~VideoQualityObserver

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 37 · prototype

```
webrtc::internal::VideoQualityObserver::~VideoQualityObserver()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2053351"></a>

## webrtc::internal::VideoQualityObserver::OnDecodedFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 39 · prototype

```
void webrtc::internal::VideoQualityObserver::OnDecodedFrame(uint32_t rtp_frame_timestamp,absl::optional<uint8_t> qp,VideoCodecType codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053352"></a>

## webrtc::internal::VideoQualityObserver::OnRenderedFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 43 · prototype

```
void webrtc::internal::VideoQualityObserver::OnRenderedFrame(const VideoFrameMetaData & frame_meta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053353"></a>

## webrtc::internal::VideoQualityObserver::OnStreamInactive

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 45 · prototype

```
void webrtc::internal::VideoQualityObserver::OnStreamInactive()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053354"></a>

## webrtc::internal::VideoQualityObserver::NumFreezes

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 47 · prototype

```
uint32_t webrtc::internal::VideoQualityObserver::NumFreezes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053355"></a>

## webrtc::internal::VideoQualityObserver::NumPauses

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 48 · prototype

```
uint32_t webrtc::internal::VideoQualityObserver::NumPauses() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053356"></a>

## webrtc::internal::VideoQualityObserver::TotalFreezesDurationMs

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 49 · prototype

```
uint32_t webrtc::internal::VideoQualityObserver::TotalFreezesDurationMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053357"></a>

## webrtc::internal::VideoQualityObserver::TotalPausesDurationMs

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 50 · prototype

```
uint32_t webrtc::internal::VideoQualityObserver::TotalPausesDurationMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053358"></a>

## webrtc::internal::VideoQualityObserver::TotalFramesDurationMs

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 51 · prototype

```
uint32_t webrtc::internal::VideoQualityObserver::TotalFramesDurationMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053359"></a>

## webrtc::internal::VideoQualityObserver::SumSquaredFrameDurationsSec

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 52 · prototype

```
double webrtc::internal::VideoQualityObserver::SumSquaredFrameDurationsSec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053360"></a>

## webrtc::internal::VideoQualityObserver::UpdateHistograms

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_observer2.h, строка 55 · prototype

```
void webrtc::internal::VideoQualityObserver::UpdateHistograms(bool screenshare)
```

Комментарий исходника

```
Set `screenshare` to true if the last decoded frame was for screenshare.
```

<a id="sym-2053361"></a>

## webrtc::VideoQualityTest::VideoQualityTest

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 41 · prototype

```
webrtc::VideoQualityTest::VideoQualityTest(std::unique_ptr<InjectionComponents> injection_components)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053362"></a>

## webrtc::VideoQualityTest::RunWithAnalyzer

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 44 · prototype

```
void webrtc::VideoQualityTest::RunWithAnalyzer(const Params & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053363"></a>

## webrtc::VideoQualityTest::RunWithRenderers

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 45 · prototype

```
void webrtc::VideoQualityTest::RunWithRenderers(const Params & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053364"></a>

## webrtc::VideoQualityTest::payload_type_map

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 47 · function

```
const std::map<uint8_t,webrtc::MediaType> & webrtc::VideoQualityTest::payload_type_map()
```

Границы Ctags · строки 47–49

```
48 Возвращает payload_type_map_
```

<a id="sym-2053365"></a>

## webrtc::VideoQualityTest::FillScalabilitySettings

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 51 · prototype

```
void webrtc::VideoQualityTest::FillScalabilitySettings(Params * params,size_t video_idx,const std::vector<std::string> & stream_descriptors,int num_streams,size_t selected_stream,int num_spatial_layers,int selected_sl,InterLayerPredMode inter_layer_pred,const std::vector<std::string> & sl_descriptors)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053366"></a>

## webrtc::VideoQualityTest::DefaultVideoStream

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 63 · prototype

```
VideoStream webrtc::VideoQualityTest::DefaultVideoStream(const Params & params,size_t video_idx)
```

Комментарий исходника

```
Helper static methods.
```

<a id="sym-2053367"></a>

## webrtc::VideoQualityTest::DefaultThumbnailStream

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 64 · prototype

```
VideoStream webrtc::VideoQualityTest::DefaultThumbnailStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053368"></a>

## webrtc::VideoQualityTest::ParseCSV

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 65 · prototype

```
std::vector<int> webrtc::VideoQualityTest::ParseCSV(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053369"></a>

## webrtc::VideoQualityTest::TestBody

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 72 · prototype

```
void webrtc::VideoQualityTest::TestBody()
```

Комментарий исходника

```
No-op implementation to be able to instantiate this class from non-TEST_F
locations.
```

<a id="sym-2053370"></a>

## webrtc::VideoQualityTest::GenerateGraphTitle

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 75 · prototype

```
std::string webrtc::VideoQualityTest::GenerateGraphTitle() const
```

Комментарий исходника

```
Helper methods accessing only params_.
```

<a id="sym-2053371"></a>

## webrtc::VideoQualityTest::CheckParamsAndInjectionComponents

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 76 · prototype

```
void webrtc::VideoQualityTest::CheckParamsAndInjectionComponents()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053372"></a>

## webrtc::VideoQualityTest::CreateCapturers

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 79 · prototype

```
void webrtc::VideoQualityTest::CreateCapturers()
```

Комментарий исходника

```
Helper methods for setting up the call.
```

<a id="sym-2053373"></a>

## webrtc::VideoQualityTest::CreateFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 80 · prototype

```
std::unique_ptr<test::FrameGeneratorInterface> webrtc::VideoQualityTest::CreateFrameGenerator(size_t video_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053374"></a>

## webrtc::VideoQualityTest::SetupThumbnailCapturers

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 82 · prototype

```
void webrtc::VideoQualityTest::SetupThumbnailCapturers(size_t num_thumbnail_streams)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053375"></a>

## webrtc::VideoQualityTest::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 83 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::VideoQualityTest::CreateVideoDecoder(const SdpVideoFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053376"></a>

## webrtc::VideoQualityTest::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 85 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::VideoQualityTest::CreateVideoEncoder(const SdpVideoFormat & format,VideoAnalyzer * analyzer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053377"></a>

## webrtc::VideoQualityTest::SetupVideo

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 87 · prototype

```
void webrtc::VideoQualityTest::SetupVideo(Transport * send_transport,Transport * recv_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053378"></a>

## webrtc::VideoQualityTest::SetupThumbnails

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 88 · prototype

```
void webrtc::VideoQualityTest::SetupThumbnails(Transport * send_transport,Transport * recv_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053379"></a>

## webrtc::VideoQualityTest::StartAudioStreams

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 89 · prototype

```
void webrtc::VideoQualityTest::StartAudioStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053380"></a>

## webrtc::VideoQualityTest::StartThumbnails

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 90 · prototype

```
void webrtc::VideoQualityTest::StartThumbnails()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053381"></a>

## webrtc::VideoQualityTest::StopThumbnails

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 91 · prototype

```
void webrtc::VideoQualityTest::StopThumbnails()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053382"></a>

## webrtc::VideoQualityTest::DestroyThumbnailStreams

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 92 · prototype

```
void webrtc::VideoQualityTest::DestroyThumbnailStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053383"></a>

## webrtc::VideoQualityTest::CreateAudioDevice

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 94 · prototype

```
rtc::scoped_refptr<AudioDeviceModule> webrtc::VideoQualityTest::CreateAudioDevice()
```

Комментарий исходника

```
Helper method for creating a real ADM (using hardware) for all platforms.
```

<a id="sym-2053384"></a>

## webrtc::VideoQualityTest::InitializeAudioDevice

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 95 · prototype

```
void webrtc::VideoQualityTest::InitializeAudioDevice(Call::Config * send_call_config,Call::Config * recv_call_config,bool use_real_adm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053385"></a>

## webrtc::VideoQualityTest::SetupAudio

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 98 · prototype

```
void webrtc::VideoQualityTest::SetupAudio(Transport * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053386"></a>

## webrtc::VideoQualityTest::StartEncodedFrameLogs

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 100 · prototype

```
void webrtc::VideoQualityTest::StartEncodedFrameLogs(VideoReceiveStreamInterface * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053387"></a>

## webrtc::VideoQualityTest::CreateSendTransport

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 102 · prototype

```
std::unique_ptr<test::LayerFilteringTransport> webrtc::VideoQualityTest::CreateSendTransport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053388"></a>

## webrtc::VideoQualityTest::CreateReceiveTransport

Source/ThirdParty/WebRTC/5414/Include/video/video_quality_test.h, строка 103 · prototype

```
std::unique_ptr<test::DirectTransport> webrtc::VideoQualityTest::CreateReceiveTransport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053389"></a>

## webrtc::internal::VideoFrameMetaData::VideoFrameMetaData

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 63 · function

```
webrtc::internal::VideoFrameMetaData::VideoFrameMetaData(const webrtc::VideoFrame & frame,Timestamp now)
```

AST · строки 63–69

```
64 Инициализирует — : rtp_timestamp(frame.timestamp()), timestamp_us(frame.timestamp_us()), ntp_time_ms(frame.ntp_time_ms()), width(frame.width()), height(frame.height()), decode_timestamp(now)
69 Пустое тело функции.
```

<a id="sym-2053390"></a>

## webrtc::internal::VideoFrameMetaData::render_time_ms

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 71 · function

```
int64_t webrtc::internal::VideoFrameMetaData::render_time_ms() const
```

AST · строки 71–73

```
72 Возвращает timestamp_us / rtc::kNumMicrosecsPerMillisec
```

<a id="sym-2053391"></a>

## webrtc::internal::VideoReceiveStream2::VideoReceiveStream2

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 96 · prototype

```
webrtc::internal::VideoReceiveStream2::VideoReceiveStream2(TaskQueueFactory * task_queue_factory,Call * call,int num_cpu_cores,PacketRouter * packet_router,VideoReceiveStreamInterface::Config config,CallStats * call_stats,Clock * clock,std::unique_ptr<VCMTiming> timing,NackPeriodicProcessor * nack_periodic_processor,DecodeSynchronizer * decode_sync,RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053392"></a>

## webrtc::internal::VideoReceiveStream2::RegisterWithTransport

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 116 · prototype

```
void webrtc::internal::VideoReceiveStream2::RegisterWithTransport(RtpStreamReceiverControllerInterface * receiver_controller)
```

Комментарий исходника

```
Called on `packet_sequence_checker_` to register/unregister with the
network transport.
```

<a id="sym-2053393"></a>

## webrtc::internal::VideoReceiveStream2::UnregisterFromTransport

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 121 · prototype

```
void webrtc::internal::VideoReceiveStream2::UnregisterFromTransport()
```

Комментарий исходника

```
If registration has previously been done (via `RegisterWithTransport`) then
`UnregisterFromTransport` must be called prior to destruction, on the
network thread.
```

<a id="sym-2053394"></a>

## webrtc::internal::VideoReceiveStream2::sync_group

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 125 · prototype

```
const std::string & webrtc::internal::VideoReceiveStream2::sync_group() const
```

Комментарий исходника

```
Accessor for the a/v sync group. This value may change and the caller
must be on the packet delivery thread.
```

<a id="sym-2053395"></a>

## webrtc::internal::VideoReceiveStream2::remote_ssrc

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 129 · function

```
uint32_t webrtc::internal::VideoReceiveStream2::remote_ssrc() const
```

AST · строки 129–129

```
129 Возвращает config_.rtp.remote_ssrc
```

<a id="sym-2053396"></a>

## webrtc::internal::VideoReceiveStream2::rtx_ssrc

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 130 · function

```
uint32_t webrtc::internal::VideoReceiveStream2::rtx_ssrc() const
```

AST · строки 130–130

```
130 Возвращает config_.rtp.rtx_ssrc
```

<a id="sym-2053397"></a>

## webrtc::internal::VideoReceiveStream2::SignalNetworkState

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 132 · prototype

```
void webrtc::internal::VideoReceiveStream2::SignalNetworkState(NetworkState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053398"></a>

## webrtc::internal::VideoReceiveStream2::DeliverRtcp

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 133 · prototype

```
bool webrtc::internal::VideoReceiveStream2::DeliverRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053399"></a>

## webrtc::internal::VideoReceiveStream2::SetSync

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 135 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetSync(Syncable * audio_syncable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053400"></a>

## webrtc::internal::VideoReceiveStream2::SetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 139 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetLocalSsrc(uint32_t local_ssrc)
```

Комментарий исходника

```
Updates the `rtp_video_stream_receiver_`'s `local_ssrc` when the default
sender has been created, changed or removed.
```

<a id="sym-2053401"></a>

## webrtc::internal::VideoReceiveStream2::Start

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 142 · prototype

```
void webrtc::internal::VideoReceiveStream2::Start()
```

Комментарий исходника

```
Implements webrtc::VideoReceiveStreamInterface.
```

<a id="sym-2053402"></a>

## webrtc::internal::VideoReceiveStream2::Stop

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 143 · prototype

```
void webrtc::internal::VideoReceiveStream2::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053403"></a>

## webrtc::internal::VideoReceiveStream2::SetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 145 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetRtpExtensions(std::vector<RtpExtension> extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053404"></a>

## webrtc::internal::VideoReceiveStream2::GetRtpExtensionMap

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 146 · prototype

```
RtpHeaderExtensionMap webrtc::internal::VideoReceiveStream2::GetRtpExtensionMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053405"></a>

## webrtc::internal::VideoReceiveStream2::transport_cc

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 147 · prototype

```
bool webrtc::internal::VideoReceiveStream2::transport_cc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053406"></a>

## webrtc::internal::VideoReceiveStream2::SetTransportCc

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 148 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetTransportCc(bool transport_cc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053407"></a>

## webrtc::internal::VideoReceiveStream2::SetRtcpMode

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 149 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetRtcpMode(RtcpMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053408"></a>

## webrtc::internal::VideoReceiveStream2::SetFlexFecProtection

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 150 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetFlexFecProtection(RtpPacketSinkInterface * flexfec_sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053409"></a>

## webrtc::internal::VideoReceiveStream2::SetLossNotificationEnabled

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 151 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetLossNotificationEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053410"></a>

## webrtc::internal::VideoReceiveStream2::SetNackHistory

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 152 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetNackHistory(TimeDelta history)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053411"></a>

## webrtc::internal::VideoReceiveStream2::SetProtectionPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 153 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetProtectionPayloadTypes(int red_payload_type,int ulpfec_payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053412"></a>

## webrtc::internal::VideoReceiveStream2::SetRtcpXr

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 155 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetRtcpXr(Config::Rtp::RtcpXr rtcp_xr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053413"></a>

## webrtc::internal::VideoReceiveStream2::SetAssociatedPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 156 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetAssociatedPayloadTypes(std::map<int,int> associated_payload_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053414"></a>

## webrtc::internal::VideoReceiveStream2::GetStats

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 159 · prototype

```
webrtc::VideoReceiveStreamInterface::Stats webrtc::internal::VideoReceiveStream2::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053415"></a>

## webrtc::internal::VideoReceiveStream2::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 164 · prototype

```
bool webrtc::internal::VideoReceiveStream2::SetBaseMinimumPlayoutDelayMs(int delay_ms)
```

Комментарий исходника

```
SetBaseMinimumPlayoutDelayMs and GetBaseMinimumPlayoutDelayMs are called
from webrtc/api level and requested by user code. For e.g. blink/js layer
in Chromium.
```

<a id="sym-2053416"></a>

## webrtc::internal::VideoReceiveStream2::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 165 · prototype

```
int webrtc::internal::VideoReceiveStream2::GetBaseMinimumPlayoutDelayMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053417"></a>

## webrtc::internal::VideoReceiveStream2::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 167 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetFrameDecryptor(rtc::scoped_refptr<FrameDecryptorInterface> frame_decryptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053418"></a>

## webrtc::internal::VideoReceiveStream2::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 169 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053419"></a>

## webrtc::internal::VideoReceiveStream2::OnFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 173 · prototype

```
void webrtc::internal::VideoReceiveStream2::OnFrame(const VideoFrame & video_frame)
```

Комментарий исходника

```
Implements rtc::VideoSinkInterface<VideoFrame>.
```

<a id="sym-2053420"></a>

## webrtc::internal::VideoReceiveStream2::OnCompleteFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 176 · prototype

```
void webrtc::internal::VideoReceiveStream2::OnCompleteFrame(std::unique_ptr<EncodedFrame> frame)
```

Комментарий исходника

```
Implements RtpVideoStreamReceiver2::OnCompleteFrameCallback.
```

<a id="sym-2053421"></a>

## webrtc::internal::VideoReceiveStream2::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 179 · prototype

```
void webrtc::internal::VideoReceiveStream2::OnRttUpdate(int64_t avg_rtt_ms,int64_t max_rtt_ms)
```

Комментарий исходника

```
Implements CallStatsObserver::OnRttUpdate
```

<a id="sym-2053422"></a>

## webrtc::internal::VideoReceiveStream2::id

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 182 · prototype

```
uint32_t webrtc::internal::VideoReceiveStream2::id() const
```

Комментарий исходника

```
Implements Syncable.
```

<a id="sym-2053423"></a>

## webrtc::internal::VideoReceiveStream2::GetInfo

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 183 · prototype

```
absl::optional<Syncable::Info> webrtc::internal::VideoReceiveStream2::GetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053424"></a>

## webrtc::internal::VideoReceiveStream2::GetPlayoutRtpTimestamp

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 184 · prototype

```
bool webrtc::internal::VideoReceiveStream2::GetPlayoutRtpTimestamp(uint32_t * rtp_timestamp,int64_t * time_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053425"></a>

## webrtc::internal::VideoReceiveStream2::SetEstimatedPlayoutNtpTimestampMs

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 186 · prototype

```
void webrtc::internal::VideoReceiveStream2::SetEstimatedPlayoutNtpTimestampMs(int64_t ntp_timestamp_ms,int64_t time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053426"></a>

## webrtc::internal::VideoReceiveStream2::SetMinimumPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 190 · prototype

```
bool webrtc::internal::VideoReceiveStream2::SetMinimumPlayoutDelay(int delay_ms)
```

Комментарий исходника

```
SetMinimumPlayoutDelay is only called by A/V sync.
```

<a id="sym-2053427"></a>

## webrtc::internal::VideoReceiveStream2::GetSources

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 192 · prototype

```
std::vector<webrtc::RtpSource> webrtc::internal::VideoReceiveStream2::GetSources() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053428"></a>

## webrtc::internal::VideoReceiveStream2::SetAndGetRecordingState

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 194 · prototype

```
RecordingState webrtc::internal::VideoReceiveStream2::SetAndGetRecordingState(RecordingState state,bool generate_key_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053429"></a>

## webrtc::internal::VideoReceiveStream2::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 196 · prototype

```
void webrtc::internal::VideoReceiveStream2::GenerateKeyFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053430"></a>

## webrtc::internal::VideoReceiveStream2::OnEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 201 · prototype

```
void webrtc::internal::VideoReceiveStream2::OnEncodedFrame(std::unique_ptr<EncodedFrame> frame)
```

Комментарий исходника

```
FrameSchedulingReceiver implementation.
Called on packet sequence.
```

<a id="sym-2053431"></a>

## webrtc::internal::VideoReceiveStream2::OnDecodableFrameTimeout

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 203 · prototype

```
void webrtc::internal::VideoReceiveStream2::OnDecodableFrameTimeout(TimeDelta wait)
```

Комментарий исходника

```
Called on packet sequence.
```

<a id="sym-2053432"></a>

## webrtc::internal::VideoReceiveStream2::CreateAndRegisterExternalDecoder

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 205 · prototype

```
void webrtc::internal::VideoReceiveStream2::CreateAndRegisterExternalDecoder(const Decoder & decoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053433"></a>

## webrtc::internal::VideoReceiveStream2::HandleEncodedFrameOnDecodeQueue

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 224 · prototype

```
DecodeFrameResult webrtc::internal::VideoReceiveStream2::HandleEncodedFrameOnDecodeQueue(std::unique_ptr<EncodedFrame> frame,bool keyframe_request_is_due,bool keyframe_required)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053434"></a>

## webrtc::internal::VideoReceiveStream2::UpdatePlayoutDelays

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 228 · prototype

```
void webrtc::internal::VideoReceiveStream2::UpdatePlayoutDelays() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053435"></a>

## webrtc::internal::VideoReceiveStream2::RequestKeyFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 230 · prototype

```
void webrtc::internal::VideoReceiveStream2::RequestKeyFrame(Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053436"></a>

## webrtc::internal::VideoReceiveStream2::HandleKeyFrameGeneration

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 231 · prototype

```
void webrtc::internal::VideoReceiveStream2::HandleKeyFrameGeneration(bool received_frame_is_keyframe,Timestamp now,bool always_request_key_frame,bool keyframe_request_is_due)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053437"></a>

## webrtc::internal::VideoReceiveStream2::IsReceivingKeyFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 236 · prototype

```
bool webrtc::internal::VideoReceiveStream2::IsReceivingKeyFrame(Timestamp timestamp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053438"></a>

## webrtc::internal::VideoReceiveStream2::DecodeAndMaybeDispatchEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 238 · prototype

```
int webrtc::internal::VideoReceiveStream2::DecodeAndMaybeDispatchEncodedFrame(std::unique_ptr<EncodedFrame> frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053439"></a>

## webrtc::internal::VideoReceiveStream2::UpdateHistograms

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 241 · prototype

```
void webrtc::internal::VideoReceiveStream2::UpdateHistograms()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053440"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 263 · prototype

```
bool decoder_running_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(worker_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053441"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 264 · prototype

```
bool decoder_stopped_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(decode_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053442"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 282 · prototype

```
std::unique_ptr<RtpStreamReceiverInterface> media_receiver_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053443"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 284 · prototype

```
std::unique_ptr<RtxReceiveStream> rtx_receive_stream_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053444"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 286 · prototype

```
std::unique_ptr<RtpStreamReceiverInterface> rtx_receiver_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053445"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 290 · prototype

```
bool keyframe_required_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Whenever we are in an undecodable state (stream has just started or due to
a decoding error) we require a keyframe to restart the stream.
```

<a id="sym-2053446"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 293 · prototype

```
bool frame_decoded_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(decode_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
If we have successfully decoded any frame.
```

<a id="sym-2053447"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 296 · prototype

```
absl::optional<Timestamp> last_keyframe_request_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053448"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 299 · prototype

```
TimeDelta max_wait_for_keyframe_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Keyframe request intervals are configurable through field trials.
```

<a id="sym-2053449"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 300 · prototype

```
TimeDelta max_wait_for_frame_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053450"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 308 · prototype

```
absl::optional<TimeDelta> frame_minimum_playout_delay_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(worker_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053451"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 311 · prototype

```
absl::optional<TimeDelta> base_minimum_playout_delay_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(worker_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053452"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 314 · prototype

```
absl::optional<TimeDelta> syncable_minimum_playout_delay_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(worker_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053453"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 318 · prototype

```
absl::optional<TimeDelta> frame_maximum_playout_delay_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(worker_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053454"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 322 · prototype

```
std::function<void (const RecordableEncodedFrame &)> encoded_frame_buffer_function_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(decode_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053455"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 324 · prototype

```
bool keyframe_generation_requested_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Set to true while we're requesting keyframes but not yet received one.
```

<a id="sym-2053456"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 332 · prototype

```
absl::optional<RecordableEncodedFrame::EncodedResolution> pending_resolution_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(pending_resolution_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053457"></a>

## webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream2.h, строка 335 · prototype

```
std::vector<std::unique_ptr<EncodedFrame>> buffered_encoded_frames_ webrtc::internal::VideoReceiveStream2::RTC_GUARDED_BY(decode_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053458"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::VideoReceiveStreamTimeoutTracker

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 32 · prototype

```
webrtc::VideoReceiveStreamTimeoutTracker::VideoReceiveStreamTimeoutTracker(Clock * clock,TaskQueueBase * const bookkeeping_queue,const Timeouts & timeouts,TimeoutCallback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053459"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::~VideoReceiveStreamTimeoutTracker

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 36 · prototype

```
webrtc::VideoReceiveStreamTimeoutTracker::~VideoReceiveStreamTimeoutTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053460"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::VideoReceiveStreamTimeoutTracker

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 37 · prototype

```
webrtc::VideoReceiveStreamTimeoutTracker::VideoReceiveStreamTimeoutTracker(const VideoReceiveStreamTimeoutTracker &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2053461"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 39 · prototype

```
VideoReceiveStreamTimeoutTracker & webrtc::VideoReceiveStreamTimeoutTracker::operator =(const VideoReceiveStreamTimeoutTracker &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2053462"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::Running

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 42 · prototype

```
bool webrtc::VideoReceiveStreamTimeoutTracker::Running() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053463"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::Start

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 43 · prototype

```
void webrtc::VideoReceiveStreamTimeoutTracker::Start(bool waiting_for_keyframe)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053464"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::Stop

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 44 · prototype

```
void webrtc::VideoReceiveStreamTimeoutTracker::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053465"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::SetWaitingForKeyframe

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 45 · prototype

```
void webrtc::VideoReceiveStreamTimeoutTracker::SetWaitingForKeyframe()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053466"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::OnEncodedFrameReleased

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 46 · prototype

```
void webrtc::VideoReceiveStreamTimeoutTracker::OnEncodedFrameReleased()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053467"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::TimeUntilTimeout

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 47 · prototype

```
TimeDelta webrtc::VideoReceiveStreamTimeoutTracker::TimeUntilTimeout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053468"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::SetTimeouts

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 49 · prototype

```
void webrtc::VideoReceiveStreamTimeoutTracker::SetTimeouts(Timeouts timeouts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053469"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::TimeoutForNextFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 52 · function

```
TimeDelta webrtc::VideoReceiveStreamTimeoutTracker::TimeoutForNextFrame() const
```

Выбирает возвращаемое выражение по условию waiting_for_keyframe_. При истинном условии вычисляется timeouts_.max_wait_for_keyframe, при ложном — timeouts_.max_wait_for_frame.

Границы Ctags · строки 52–55

```
53 Возвращает waiting_for_keyframe_ ? timeouts_.max_wait_for_keyframe : timeouts_.max_wait_for_frame
```

<a id="sym-2053470"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::HandleTimeoutTask

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 56 · prototype

```
TimeDelta webrtc::VideoReceiveStreamTimeoutTracker::HandleTimeoutTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053471"></a>

## webrtc::VideoReceiveStreamTimeoutTracker::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_receive_stream_timeout_tracker.h, строка 60 · prototype

```
Timeouts timeouts_ webrtc::VideoReceiveStreamTimeoutTracker::RTC_GUARDED_BY(bookkeeping_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053472"></a>

## webrtc::internal::VideoSendStream::VideoSendStream

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 59 · prototype

```
webrtc::internal::VideoSendStream::VideoSendStream(Clock * clock,int num_cpu_cores,TaskQueueFactory * task_queue_factory,TaskQueueBase * network_queue,RtcpRttStats * call_stats,RtpTransportControllerSendInterface * transport,BitrateAllocatorInterface * bitrate_allocator,SendDelayStats * send_delay_stats,RtcEventLog * event_log,VideoSendStream::Config config,VideoEncoderConfig encoder_config,const std::map<uint32_t,RtpState> & suspended_ssrcs,const std::map<uint32_t,RtpPayloadState> & suspended_payload_states,std::unique_ptr<FecController> fec_controller,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053473"></a>

## webrtc::internal::VideoSendStream::DeliverRtcp

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 78 · prototype

```
void webrtc::internal::VideoSendStream::DeliverRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053474"></a>

## webrtc::internal::VideoSendStream::UpdateActiveSimulcastLayers

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 81 · prototype

```
void webrtc::internal::VideoSendStream::UpdateActiveSimulcastLayers(std::vector<bool> active_layers)
```

Комментарий исходника

```
webrtc::VideoSendStream implementation.
```

<a id="sym-2053475"></a>

## webrtc::internal::VideoSendStream::Start

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 82 · prototype

```
void webrtc::internal::VideoSendStream::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053476"></a>

## webrtc::internal::VideoSendStream::Stop

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 83 · prototype

```
void webrtc::internal::VideoSendStream::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053477"></a>

## webrtc::internal::VideoSendStream::started

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 84 · prototype

```
bool webrtc::internal::VideoSendStream::started()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053478"></a>

## webrtc::internal::VideoSendStream::AddAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 86 · prototype

```
void webrtc::internal::VideoSendStream::AddAdaptationResource(rtc::scoped_refptr<Resource> resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053479"></a>

## webrtc::internal::VideoSendStream::GetAdaptationResources

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 87 · prototype

```
std::vector<rtc::scoped_refptr<Resource>> webrtc::internal::VideoSendStream::GetAdaptationResources()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053480"></a>

## webrtc::internal::VideoSendStream::SetSource

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 89 · prototype

```
void webrtc::internal::VideoSendStream::SetSource(rtc::VideoSourceInterface<webrtc::VideoFrame> * source,const DegradationPreference & degradation_preference)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053481"></a>

## webrtc::internal::VideoSendStream::ReconfigureVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 92 · prototype

```
void webrtc::internal::VideoSendStream::ReconfigureVideoEncoder(VideoEncoderConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053482"></a>

## webrtc::internal::VideoSendStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 93 · prototype

```
Stats webrtc::internal::VideoSendStream::GetStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053483"></a>

## webrtc::internal::VideoSendStream::StopPermanentlyAndGetRtpStates

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 95 · prototype

```
void webrtc::internal::VideoSendStream::StopPermanentlyAndGetRtpStates(RtpStateMap * rtp_state_map,RtpPayloadStateMap * payload_state_map)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053484"></a>

## webrtc::internal::VideoSendStream::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 97 · prototype

```
void webrtc::internal::VideoSendStream::GenerateKeyFrame(const std::vector<std::string> & rids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053485"></a>

## webrtc::internal::VideoSendStream::GetPacingFactorOverride

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 102 · prototype

```
absl::optional<float> webrtc::internal::VideoSendStream::GetPacingFactorOverride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053486"></a>

## webrtc::internal::VideoSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream.h, строка 118 · prototype

```
bool running_ webrtc::internal::VideoSendStream::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053487"></a>

## webrtc::internal::PacingConfig::PacingConfig

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 50 · prototype

```
webrtc::internal::PacingConfig::PacingConfig(const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053488"></a>

## webrtc::internal::PacingConfig::PacingConfig

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 51 · prototype

```
webrtc::internal::PacingConfig::PacingConfig(const PacingConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053489"></a>

## webrtc::internal::PacingConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 52 · prototype

```
PacingConfig & webrtc::internal::PacingConfig::operator =(const PacingConfig &)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2053490"></a>

## webrtc::internal::PacingConfig::~PacingConfig

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 53 · prototype

```
webrtc::internal::PacingConfig::~PacingConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053491"></a>

## webrtc::internal::VideoSendStreamImpl::VideoSendStreamImpl

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 68 · prototype

```
webrtc::internal::VideoSendStreamImpl::VideoSendStreamImpl(Clock * clock,SendStatisticsProxy * stats_proxy,RtpTransportControllerSendInterface * transport,BitrateAllocatorInterface * bitrate_allocator,VideoStreamEncoderInterface * video_stream_encoder,const VideoSendStream::Config * config,int initial_encoder_max_bitrate,double initial_encoder_bitrate_priority,VideoEncoderConfig::ContentType content_type,RtpVideoSenderInterface * rtp_video_sender,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053492"></a>

## webrtc::internal::VideoSendStreamImpl::DeliverRtcp

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 81 · prototype

```
void webrtc::internal::VideoSendStreamImpl::DeliverRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053493"></a>

## webrtc::internal::VideoSendStreamImpl::UpdateActiveSimulcastLayers

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 82 · prototype

```
void webrtc::internal::VideoSendStreamImpl::UpdateActiveSimulcastLayers(std::vector<bool> active_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053494"></a>

## webrtc::internal::VideoSendStreamImpl::Start

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 83 · prototype

```
void webrtc::internal::VideoSendStreamImpl::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053495"></a>

## webrtc::internal::VideoSendStreamImpl::Stop

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 84 · prototype

```
void webrtc::internal::VideoSendStreamImpl::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053496"></a>

## webrtc::internal::VideoSendStreamImpl::GetRtpStates

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 87 · prototype

```
std::map<uint32_t,RtpState> webrtc::internal::VideoSendStreamImpl::GetRtpStates() const
```

Комментарий исходника

```
TODO(holmer): Move these to RtpTransportControllerSend.
```

<a id="sym-2053497"></a>

## webrtc::internal::VideoSendStreamImpl::GetRtpPayloadStates

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 89 · prototype

```
std::map<uint32_t,RtpPayloadState> webrtc::internal::VideoSendStreamImpl::GetRtpPayloadStates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053498"></a>

## webrtc::internal::VideoSendStreamImpl::configured_pacing_factor

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 91 · function

```
const absl::optional<float> & webrtc::internal::VideoSendStreamImpl::configured_pacing_factor() const
```

Границы Ctags · строки 91–93

```
92 Возвращает configured_pacing_factor_
```

<a id="sym-2053499"></a>

## webrtc::internal::VideoSendStreamImpl::OnBitrateUpdated

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 97 · prototype

```
uint32_t webrtc::internal::VideoSendStreamImpl::OnBitrateUpdated(BitrateAllocationUpdate update)
```

Комментарий исходника

```
Implements BitrateAllocatorObserver.
```

<a id="sym-2053500"></a>

## webrtc::internal::VideoSendStreamImpl::OnEncoderConfigurationChanged

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 100 · prototype

```
void webrtc::internal::VideoSendStreamImpl::OnEncoderConfigurationChanged(std::vector<VideoStream> streams,bool is_svc,VideoEncoderConfig::ContentType content_type,int min_transmit_bitrate_bps)
```

Комментарий исходника

```
Implements VideoStreamEncoderInterface::EncoderSink
```

<a id="sym-2053501"></a>

## webrtc::internal::VideoSendStreamImpl::OnBitrateAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 106 · prototype

```
void webrtc::internal::VideoSendStreamImpl::OnBitrateAllocationUpdated(const VideoBitrateAllocation & allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053502"></a>

## webrtc::internal::VideoSendStreamImpl::OnVideoLayersAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 108 · prototype

```
void webrtc::internal::VideoSendStreamImpl::OnVideoLayersAllocationUpdated(VideoLayersAllocation allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053503"></a>

## webrtc::internal::VideoSendStreamImpl::OnEncodedImage

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 114 · prototype

```
EncodedImageCallback::Result webrtc::internal::VideoSendStreamImpl::OnEncodedImage(const EncodedImage & encoded_image,const CodecSpecificInfo * codec_specific_info)
```

Комментарий исходника

```
Implements EncodedImageCallback. The implementation routes encoded frames
to the `payload_router_` and `config.pre_encode_callback` if set.
Called on an arbitrary encoder callback thread.
```

<a id="sym-2053504"></a>

## webrtc::internal::VideoSendStreamImpl::OnDroppedFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 119 · prototype

```
void webrtc::internal::VideoSendStreamImpl::OnDroppedFrame(EncodedImageCallback::DropReason reason)
```

Комментарий исходника

```
Implements EncodedImageCallback.
```

<a id="sym-2053505"></a>

## webrtc::internal::VideoSendStreamImpl::StartupVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 122 · prototype

```
void webrtc::internal::VideoSendStreamImpl::StartupVideoSendStream()
```

Комментарий исходника

```
Starts monitoring and sends a keyframe.
```

<a id="sym-2053506"></a>

## webrtc::internal::VideoSendStreamImpl::StopVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 125 · prototype

```
void webrtc::internal::VideoSendStreamImpl::StopVideoSendStream()
```

Комментарий исходника

```
Removes the bitrate observer, stops monitoring and notifies the video
encoder of the bitrate update.
```

<a id="sym-2053507"></a>

## webrtc::internal::VideoSendStreamImpl::ConfigureProtection

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 127 · prototype

```
void webrtc::internal::VideoSendStreamImpl::ConfigureProtection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053508"></a>

## webrtc::internal::VideoSendStreamImpl::ConfigureSsrcs

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 128 · prototype

```
void webrtc::internal::VideoSendStreamImpl::ConfigureSsrcs()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053509"></a>

## webrtc::internal::VideoSendStreamImpl::SignalEncoderTimedOut

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 129 · prototype

```
void webrtc::internal::VideoSendStreamImpl::SignalEncoderTimedOut()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053510"></a>

## webrtc::internal::VideoSendStreamImpl::SignalEncoderActive

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 130 · prototype

```
void webrtc::internal::VideoSendStreamImpl::SignalEncoderActive()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053511"></a>

## webrtc::internal::VideoSendStreamImpl::GetAllocationConfig

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 131 · prototype

```
MediaStreamAllocationConfig webrtc::internal::VideoSendStreamImpl::GetAllocationConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053512"></a>

## webrtc::internal::VideoSendStreamImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 145 · prototype

```
RepeatingTaskHandle check_encoder_activity_task_ webrtc::internal::VideoSendStreamImpl::RTC_GUARDED_BY(rtp_transport_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053513"></a>

## webrtc::internal::VideoSendStreamImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 148 · prototype

```
bool timed_out_ webrtc::internal::VideoSendStreamImpl::RTC_GUARDED_BY(rtp_transport_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053514"></a>

## webrtc::internal::VideoSendStreamImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_send_stream_impl.h, строка 176 · prototype

```
absl::optional<VbaSendContext> video_bitrate_allocation_context_ webrtc::internal::VideoSendStreamImpl::RTC_GUARDED_BY(rtp_transport_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053515"></a>

## webrtc::VideoSourceSinkController::VideoSourceSinkController

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 33 · prototype

```
webrtc::VideoSourceSinkController::VideoSourceSinkController(rtc::VideoSinkInterface<VideoFrame> * sink,rtc::VideoSourceInterface<VideoFrame> * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053516"></a>

## webrtc::VideoSourceSinkController::~VideoSourceSinkController

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 36 · prototype

```
webrtc::VideoSourceSinkController::~VideoSourceSinkController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053517"></a>

## webrtc::VideoSourceSinkController::SetSource

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 38 · prototype

```
void webrtc::VideoSourceSinkController::SetSource(rtc::VideoSourceInterface<VideoFrame> * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053518"></a>

## webrtc::VideoSourceSinkController::HasSource

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 39 · prototype

```
bool webrtc::VideoSourceSinkController::HasSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053519"></a>

## webrtc::VideoSourceSinkController::RequestRefreshFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 42 · prototype

```
void webrtc::VideoSourceSinkController::RequestRefreshFrame()
```

Комментарий исходника

```
Requests a refresh frame from the current source, if set.
```

<a id="sym-2053520"></a>

## webrtc::VideoSourceSinkController::PushSourceSinkSettings

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 46 · prototype

```
void webrtc::VideoSourceSinkController::PushSourceSinkSettings()
```

Комментарий исходника

```
Must be called in order for changes to settings to have an effect. This
allows you to modify multiple properties in a single push to the sink.
```

<a id="sym-2053521"></a>

## webrtc::VideoSourceSinkController::restrictions

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 48 · prototype

```
VideoSourceRestrictions webrtc::VideoSourceSinkController::restrictions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053522"></a>

## webrtc::VideoSourceSinkController::pixels_per_frame_upper_limit

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 49 · prototype

```
absl::optional<size_t> webrtc::VideoSourceSinkController::pixels_per_frame_upper_limit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053523"></a>

## webrtc::VideoSourceSinkController::frame_rate_upper_limit

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 50 · prototype

```
absl::optional<double> webrtc::VideoSourceSinkController::frame_rate_upper_limit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053524"></a>

## webrtc::VideoSourceSinkController::rotation_applied

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 51 · prototype

```
bool webrtc::VideoSourceSinkController::rotation_applied() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053525"></a>

## webrtc::VideoSourceSinkController::resolution_alignment

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 52 · prototype

```
int webrtc::VideoSourceSinkController::resolution_alignment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053526"></a>

## webrtc::VideoSourceSinkController::resolutions

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 53 · prototype

```
const std::vector<rtc::VideoSinkWants::FrameSize> & webrtc::VideoSourceSinkController::resolutions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053527"></a>

## webrtc::VideoSourceSinkController::active

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 54 · prototype

```
bool webrtc::VideoSourceSinkController::active() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053528"></a>

## webrtc::VideoSourceSinkController::requested_resolution

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 55 · prototype

```
absl::optional<rtc::VideoSinkWants::FrameSize> webrtc::VideoSourceSinkController::requested_resolution() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053529"></a>

## webrtc::VideoSourceSinkController::SetRestrictions

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 59 · prototype

```
void webrtc::VideoSourceSinkController::SetRestrictions(VideoSourceRestrictions restrictions)
```

Комментарий исходника

```
Updates the settings stored internally. In order for these settings to be
applied to the sink, PushSourceSinkSettings() must subsequently be called.
```

<a id="sym-2053530"></a>

## webrtc::VideoSourceSinkController::SetPixelsPerFrameUpperLimit

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 60 · prototype

```
void webrtc::VideoSourceSinkController::SetPixelsPerFrameUpperLimit(absl::optional<size_t> pixels_per_frame_upper_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053531"></a>

## webrtc::VideoSourceSinkController::SetFrameRateUpperLimit

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 62 · prototype

```
void webrtc::VideoSourceSinkController::SetFrameRateUpperLimit(absl::optional<double> frame_rate_upper_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053532"></a>

## webrtc::VideoSourceSinkController::SetRotationApplied

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 63 · prototype

```
void webrtc::VideoSourceSinkController::SetRotationApplied(bool rotation_applied)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053533"></a>

## webrtc::VideoSourceSinkController::SetResolutionAlignment

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 64 · prototype

```
void webrtc::VideoSourceSinkController::SetResolutionAlignment(int resolution_alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053534"></a>

## webrtc::VideoSourceSinkController::SetResolutions

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 65 · prototype

```
void webrtc::VideoSourceSinkController::SetResolutions(std::vector<rtc::VideoSinkWants::FrameSize> resolutions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053535"></a>

## webrtc::VideoSourceSinkController::SetActive

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 66 · prototype

```
void webrtc::VideoSourceSinkController::SetActive(bool active)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053536"></a>

## webrtc::VideoSourceSinkController::SetRequestedResolution

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 67 · prototype

```
void webrtc::VideoSourceSinkController::SetRequestedResolution(absl::optional<rtc::VideoSinkWants::FrameSize> requested_resolution)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053537"></a>

## webrtc::VideoSourceSinkController::CurrentSettingsToSinkWants

Source/ThirdParty/WebRTC/5414/Include/video/video_source_sink_controller.h, строка 71 · prototype

```
rtc::VideoSinkWants webrtc::VideoSourceSinkController::CurrentSettingsToSinkWants() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053538"></a>

## webrtc::FrameSchedulingReceiver::~FrameSchedulingReceiver

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 33 · prototype

```
webrtc::FrameSchedulingReceiver::~FrameSchedulingReceiver()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2053539"></a>

## webrtc::FrameSchedulingReceiver::OnEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 35 · prototype

```
void webrtc::FrameSchedulingReceiver::OnEncodedFrame(std::unique_ptr<EncodedFrame> frame)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053540"></a>

## webrtc::FrameSchedulingReceiver::OnDecodableFrameTimeout

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 36 · prototype

```
void webrtc::FrameSchedulingReceiver::OnDecodableFrameTimeout(TimeDelta wait_time)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053541"></a>

## webrtc::VideoStreamBufferController::VideoStreamBufferController

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 41 · prototype

```
webrtc::VideoStreamBufferController::VideoStreamBufferController(Clock * clock,TaskQueueBase * worker_queue,VCMTiming * timing,VCMReceiveStatisticsCallback * stats_proxy,FrameSchedulingReceiver * receiver,TimeDelta max_wait_for_keyframe,TimeDelta max_wait_for_frame,std::unique_ptr<FrameDecodeScheduler> frame_decode_scheduler,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053542"></a>

## webrtc::VideoStreamBufferController::~VideoStreamBufferController

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 51 · prototype

```
webrtc::VideoStreamBufferController::~VideoStreamBufferController()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2053543"></a>

## webrtc::VideoStreamBufferController::Stop

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 53 · prototype

```
void webrtc::VideoStreamBufferController::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053544"></a>

## webrtc::VideoStreamBufferController::SetProtectionMode

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 54 · prototype

```
void webrtc::VideoStreamBufferController::SetProtectionMode(VCMVideoProtection protection_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053545"></a>

## webrtc::VideoStreamBufferController::Clear

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 55 · prototype

```
void webrtc::VideoStreamBufferController::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053546"></a>

## webrtc::VideoStreamBufferController::InsertFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 56 · prototype

```
absl::optional<int64_t> webrtc::VideoStreamBufferController::InsertFrame(std::unique_ptr<EncodedFrame> frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053547"></a>

## webrtc::VideoStreamBufferController::UpdateRtt

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 57 · prototype

```
void webrtc::VideoStreamBufferController::UpdateRtt(int64_t max_rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053548"></a>

## webrtc::VideoStreamBufferController::SetMaxWaits

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 58 · prototype

```
void webrtc::VideoStreamBufferController::SetMaxWaits(TimeDelta max_wait_for_keyframe,TimeDelta max_wait_for_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053549"></a>

## webrtc::VideoStreamBufferController::StartNextDecode

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 60 · prototype

```
void webrtc::VideoStreamBufferController::StartNextDecode(bool keyframe_required)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053550"></a>

## webrtc::VideoStreamBufferController::Size

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 61 · prototype

```
int webrtc::VideoStreamBufferController::Size()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053551"></a>

## webrtc::VideoStreamBufferController::OnFrameReady

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 64 · prototype

```
void webrtc::VideoStreamBufferController::OnFrameReady(absl::InlinedVector<std::unique_ptr<EncodedFrame>,4> frames,Timestamp render_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053552"></a>

## webrtc::VideoStreamBufferController::OnTimeout

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 67 · prototype

```
void webrtc::VideoStreamBufferController::OnTimeout(TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053553"></a>

## webrtc::VideoStreamBufferController::FrameReadyForDecode

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 68 · prototype

```
void webrtc::VideoStreamBufferController::FrameReadyForDecode(uint32_t rtp_timestamp,Timestamp render_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053554"></a>

## webrtc::VideoStreamBufferController::UpdateDroppedFrames

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 69 · prototype

```
void webrtc::VideoStreamBufferController::UpdateDroppedFrames()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053555"></a>

## webrtc::VideoStreamBufferController::UpdateJitterDelay

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 70 · prototype

```
void webrtc::VideoStreamBufferController::UpdateJitterDelay()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053556"></a>

## webrtc::VideoStreamBufferController::UpdateTimingFrameInfo

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 71 · prototype

```
void webrtc::VideoStreamBufferController::UpdateTimingFrameInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053557"></a>

## webrtc::VideoStreamBufferController::IsTooManyFramesQueued

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 72 · prototype

```
bool webrtc::VideoStreamBufferController::IsTooManyFramesQueued() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053558"></a>

## webrtc::VideoStreamBufferController::ForceKeyFrameReleaseImmediately

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 73 · prototype

```
void webrtc::VideoStreamBufferController::ForceKeyFrameReleaseImmediately()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053559"></a>

## webrtc::VideoStreamBufferController::MaybeScheduleFrameForRelease

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_buffer_controller.h, строка 74 · prototype

```
void webrtc::VideoStreamBufferController::MaybeScheduleFrameForRelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053560"></a>

## webrtc::internal::VideoStreamDecoder::VideoStreamDecoder

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder2.h, строка 36 · prototype

```
webrtc::internal::VideoStreamDecoder::VideoStreamDecoder(VideoReceiver2 * video_receiver,ReceiveStatisticsProxy * receive_statistics_proxy,rtc::VideoSinkInterface<VideoFrame> * incoming_video_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053561"></a>

## webrtc::internal::VideoStreamDecoder::FrameToRender

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder2.h, строка 43 · prototype

```
int32_t webrtc::internal::VideoStreamDecoder::FrameToRender(VideoFrame & video_frame,absl::optional<uint8_t> qp,TimeDelta decode_time,VideoContentType content_type)
```

Комментарий исходника

```
Implements VCMReceiveCallback.
```

<a id="sym-2053562"></a>

## webrtc::internal::VideoStreamDecoder::OnDroppedFrames

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder2.h, строка 47 · prototype

```
void webrtc::internal::VideoStreamDecoder::OnDroppedFrames(uint32_t frames_dropped)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053563"></a>

## webrtc::internal::VideoStreamDecoder::OnIncomingPayloadType

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder2.h, строка 48 · prototype

```
void webrtc::internal::VideoStreamDecoder::OnIncomingPayloadType(int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053564"></a>

## webrtc::internal::VideoStreamDecoder::OnDecoderInfoChanged

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder2.h, строка 49 · prototype

```
void webrtc::internal::VideoStreamDecoder::OnDecoderInfoChanged(const VideoDecoder::DecoderInfo & decoder_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053565"></a>

## webrtc::VideoStreamDecoderImpl::VideoStreamDecoderImpl

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 35 · prototype

```
webrtc::VideoStreamDecoderImpl::VideoStreamDecoderImpl(VideoStreamDecoderInterface::Callbacks * callbacks,VideoDecoderFactory * decoder_factory,TaskQueueFactory * task_queue_factory,std::map<int,std::pair<SdpVideoFormat,int>> decoder_settings,const FieldTrialsView * field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053566"></a>

## webrtc::VideoStreamDecoderImpl::OnFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 44 · prototype

```
void webrtc::VideoStreamDecoderImpl::OnFrame(std::unique_ptr<EncodedFrame> frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053567"></a>

## webrtc::VideoStreamDecoderImpl::SetMinPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 46 · prototype

```
void webrtc::VideoStreamDecoderImpl::SetMinPlayoutDelay(TimeDelta min_delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053568"></a>

## webrtc::VideoStreamDecoderImpl::SetMaxPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 47 · prototype

```
void webrtc::VideoStreamDecoderImpl::SetMaxPlayoutDelay(TimeDelta max_delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053569"></a>

## webrtc::VideoStreamDecoderImpl::DecodeCallbacks::DecodeCallbacks

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 52 · prototype

```
webrtc::VideoStreamDecoderImpl::DecodeCallbacks::DecodeCallbacks(VideoStreamDecoderImpl * video_stream_decoder_impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053570"></a>

## webrtc::VideoStreamDecoderImpl::DecodeCallbacks::Decoded

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 53 · prototype

```
int32_t webrtc::VideoStreamDecoderImpl::DecodeCallbacks::Decoded(VideoFrame & decodedImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053571"></a>

## webrtc::VideoStreamDecoderImpl::DecodeCallbacks::Decoded

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 54 · prototype

```
int32_t webrtc::VideoStreamDecoderImpl::DecodeCallbacks::Decoded(VideoFrame & decodedImage,int64_t decode_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053572"></a>

## webrtc::VideoStreamDecoderImpl::DecodeCallbacks::Decoded

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 55 · prototype

```
void webrtc::VideoStreamDecoderImpl::DecodeCallbacks::Decoded(VideoFrame & decodedImage,absl::optional<int32_t> decode_time_ms,absl::optional<uint8_t> qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053573"></a>

## webrtc::VideoStreamDecoderImpl::SaveFrameInfo

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 76 · prototype

```
void webrtc::VideoStreamDecoderImpl::SaveFrameInfo(const EncodedFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053574"></a>

## webrtc::VideoStreamDecoderImpl::GetFrameInfo

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 77 · prototype

```
FrameInfo * webrtc::VideoStreamDecoderImpl::GetFrameInfo(int64_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053575"></a>

## webrtc::VideoStreamDecoderImpl::StartNextDecode

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 78 · prototype

```
void webrtc::VideoStreamDecoderImpl::StartNextDecode()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053576"></a>

## webrtc::VideoStreamDecoderImpl::OnNextFrameCallback

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 79 · prototype

```
void webrtc::VideoStreamDecoderImpl::OnNextFrameCallback(std::unique_ptr<EncodedFrame> frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053577"></a>

## webrtc::VideoStreamDecoderImpl::OnDecodedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 81 · prototype

```
void webrtc::VideoStreamDecoderImpl::OnDecodedFrameCallback(VideoFrame & decodedImage,absl::optional<int32_t> decode_time_ms,absl::optional<uint8_t> qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053578"></a>

## webrtc::VideoStreamDecoderImpl::GetDecoder

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 85 · prototype

```
VideoDecoder * webrtc::VideoStreamDecoderImpl::GetDecoder(int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053579"></a>

## webrtc::VideoStreamDecoderImpl::DecodeFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 86 · prototype

```
VideoStreamDecoderImpl::DecodeResult webrtc::VideoStreamDecoderImpl::DecodeFrame(std::unique_ptr<EncodedFrame> frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053580"></a>

## webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 98 · prototype

```
std::array<FrameInfo,kFrameInfoMemory> frame_info_ webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY(bookkeeping_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053581"></a>

## webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 99 · prototype

```
int next_frame_info_index_ webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY(bookkeeping_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053582"></a>

## webrtc::VideoStreamDecoderImpl::RTC_PT_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 101 · prototype

```
VideoStreamDecoderInterface::Callbacks * const callbacks_ webrtc::VideoStreamDecoderImpl::RTC_PT_GUARDED_BY(bookkeeping_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1754)

<a id="sym-2053583"></a>

## webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 102 · prototype

```
int64_t last_continuous_frame_id_ webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY(bookkeeping_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053584"></a>

## webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 103 · prototype

```
bool keyframe_required_ webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY(bookkeeping_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053585"></a>

## webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 105 · prototype

```
absl::optional<int> current_payload_type_ webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY(decode_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053586"></a>

## webrtc::VideoStreamDecoderImpl::RTC_PT_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 106 · prototype

```
VideoDecoderFactory * const decoder_factory_ webrtc::VideoStreamDecoderImpl::RTC_PT_GUARDED_BY(decode_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1754)

<a id="sym-2053587"></a>

## webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 108 · prototype

```
std::map<int,std::pair<SdpVideoFormat,int>> decoder_settings_ webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY(decode_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053588"></a>

## webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 119 · prototype

```
bool shut_down_ webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY(shut_down_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053589"></a>

## webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 120 · prototype

```
video_coding::FrameBuffer frame_buffer_ webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY(bookkeeping_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053590"></a>

## webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_decoder_impl.h, строка 122 · prototype

```
std::unique_ptr<VideoDecoder> decoder_ webrtc::VideoStreamDecoderImpl::RTC_GUARDED_BY(decode_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053591"></a>

## webrtc::VideoStreamEncoder::VideoStreamEncoder

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 75 · prototype

```
webrtc::VideoStreamEncoder::VideoStreamEncoder(Clock * clock,uint32_t number_of_cores,VideoStreamEncoderObserver * encoder_stats_observer,const VideoStreamEncoderSettings & settings,std::unique_ptr<OveruseFrameDetector> overuse_detector,std::unique_ptr<FrameCadenceAdapterInterface> frame_cadence_adapter,std::unique_ptr<webrtc::TaskQueueBase,webrtc::TaskQueueDeleter> encoder_queue,BitrateAllocationCallbackType allocation_cb_type,const FieldTrialsView & field_trials,webrtc::VideoEncoderFactory::EncoderSelectorInterface * encoder_selector=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053592"></a>

## webrtc::VideoStreamEncoder::VideoStreamEncoder

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 90 · prototype

```
webrtc::VideoStreamEncoder::VideoStreamEncoder(const VideoStreamEncoder &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2053593"></a>

## webrtc::VideoStreamEncoder::operator =

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 91 · prototype

```
VideoStreamEncoder & webrtc::VideoStreamEncoder::operator =(const VideoStreamEncoder &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2053594"></a>

## webrtc::VideoStreamEncoder::AddAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 93 · prototype

```
void webrtc::VideoStreamEncoder::AddAdaptationResource(rtc::scoped_refptr<Resource> resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053595"></a>

## webrtc::VideoStreamEncoder::GetAdaptationResources

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 94 · prototype

```
std::vector<rtc::scoped_refptr<Resource>> webrtc::VideoStreamEncoder::GetAdaptationResources()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053596"></a>

## webrtc::VideoStreamEncoder::SetSource

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 96 · prototype

```
void webrtc::VideoStreamEncoder::SetSource(rtc::VideoSourceInterface<VideoFrame> * source,const DegradationPreference & degradation_preference)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053597"></a>

## webrtc::VideoStreamEncoder::SetSink

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 99 · prototype

```
void webrtc::VideoStreamEncoder::SetSink(EncoderSink * sink,bool rotation_applied)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053598"></a>

## webrtc::VideoStreamEncoder::SetStartBitrate

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 102 · prototype

```
void webrtc::VideoStreamEncoder::SetStartBitrate(int start_bitrate_bps)
```

Комментарий исходника

```
TODO(perkj): Can we remove VideoCodec.startBitrate ?
```

<a id="sym-2053599"></a>

## webrtc::VideoStreamEncoder::SetFecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 104 · prototype

```
void webrtc::VideoStreamEncoder::SetFecControllerOverride(FecControllerOverride * fec_controller_override)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053600"></a>

## webrtc::VideoStreamEncoder::ConfigureEncoder

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 107 · prototype

```
void webrtc::VideoStreamEncoder::ConfigureEncoder(VideoEncoderConfig config,size_t max_data_payload_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053601"></a>

## webrtc::VideoStreamEncoder::Stop

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 112 · prototype

```
void webrtc::VideoStreamEncoder::Stop()
```

Комментарий исходника

```
Permanently stop encoding. After this method has returned, it is
guaranteed that no encoded frames will be delivered to the sink.
```

<a id="sym-2053602"></a>

## webrtc::VideoStreamEncoder::SendKeyFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 114 · prototype

```
void webrtc::VideoStreamEncoder::SendKeyFrame(const std::vector<VideoFrameType> & layers={})
```

Реализация для этой записи пока не установлена.

<a id="sym-2053603"></a>

## webrtc::VideoStreamEncoder::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 116 · prototype

```
void webrtc::VideoStreamEncoder::OnLossNotification(const VideoEncoder::LossNotification & loss_notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053604"></a>

## webrtc::VideoStreamEncoder::OnBitrateUpdated

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 119 · prototype

```
void webrtc::VideoStreamEncoder::OnBitrateUpdated(DataRate target_bitrate,DataRate stable_target_bitrate,DataRate target_headroom,uint8_t fraction_lost,int64_t round_trip_time_ms,double cwnd_reduce_ratio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053605"></a>

## webrtc::VideoStreamEncoder::UpdateTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 126 · prototype

```
DataRate webrtc::VideoStreamEncoder::UpdateTargetBitrate(DataRate target_bitrate,double cwnd_reduce_ratio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053606"></a>

## webrtc::VideoStreamEncoder::encoder_queue

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 132 · function

```
TaskQueueBase * webrtc::VideoStreamEncoder::encoder_queue()
```

Возвращает результат encoder_queue_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает encoder_queue_.Get()
```

<a id="sym-2053607"></a>

## webrtc::VideoStreamEncoder::OnVideoSourceRestrictionsUpdated

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 134 · prototype

```
void webrtc::VideoStreamEncoder::OnVideoSourceRestrictionsUpdated(VideoSourceRestrictions restrictions,const VideoAdaptationCounters & adaptation_counters,rtc::scoped_refptr<Resource> reason,const VideoSourceRestrictions & unfiltered_restrictions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053608"></a>

## webrtc::VideoStreamEncoder::InjectAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 142 · prototype

```
void webrtc::VideoStreamEncoder::InjectAdaptationResource(rtc::scoped_refptr<Resource> resource,VideoAdaptationReason reason)
```

Комментарий исходника

```
Used for injected test resources.
TODO(eshr): Move all adaptation tests out of VideoStreamEncoder tests.
```

<a id="sym-2053609"></a>

## webrtc::VideoStreamEncoder::InjectAdaptationConstraint

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 144 · prototype

```
void webrtc::VideoStreamEncoder::InjectAdaptationConstraint(AdaptationConstraint * adaptation_constraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053610"></a>

## webrtc::VideoStreamEncoder::AddRestrictionsListenerForTesting

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 146 · prototype

```
void webrtc::VideoStreamEncoder::AddRestrictionsListenerForTesting(VideoSourceRestrictionsListener * restrictions_listener)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053611"></a>

## webrtc::VideoStreamEncoder::RemoveRestrictionsListenerForTesting

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 148 · prototype

```
void webrtc::VideoStreamEncoder::RemoveRestrictionsListenerForTesting(VideoSourceRestrictionsListener * restrictions_listener)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053612"></a>

## webrtc::VideoStreamEncoder::CadenceCallback::CadenceCallback

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 154 · function

```
webrtc::VideoStreamEncoder::CadenceCallback::CadenceCallback(VideoStreamEncoder & video_stream_encoder)
```

AST · строки 154–155

```
155 Инициализирует — : video_stream_encoder_(video_stream_encoder)
155 Пустое тело функции.
```

<a id="sym-2053613"></a>

## webrtc::VideoStreamEncoder::CadenceCallback::OnFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 157 · function

```
void webrtc::VideoStreamEncoder::CadenceCallback::OnFrame(Timestamp post_time,int frames_scheduled_for_processing,const VideoFrame & frame)
```

Передаёт управление video_stream_encoder_.OnFrame с аргументами post_time, frames_scheduled_for_processing, frame. Сам вызов записан как отдельная инструкция.

AST · строки 157–162

```
160 Вызывает video_stream_encoder_.OnFrame(post_time, frames_scheduled_for_processing, frame)
```

<a id="sym-2053614"></a>

## webrtc::VideoStreamEncoder::CadenceCallback::OnDiscardedFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 163 · function

```
void webrtc::VideoStreamEncoder::CadenceCallback::OnDiscardedFrame()
```

Передаёт управление video_stream_encoder_.OnDiscardedFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–165

```
164 Вызывает video_stream_encoder_.OnDiscardedFrame()
```

<a id="sym-2053615"></a>

## webrtc::VideoStreamEncoder::CadenceCallback::RequestRefreshFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 166 · function

```
void webrtc::VideoStreamEncoder::CadenceCallback::RequestRefreshFrame()
```

Передаёт управление video_stream_encoder_.RequestRefreshFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–168

```
167 Вызывает video_stream_encoder_.RequestRefreshFrame()
```

<a id="sym-2053616"></a>

## webrtc::VideoStreamEncoder::VideoFrameInfo::VideoFrameInfo

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 176 · function

```
webrtc::VideoStreamEncoder::VideoFrameInfo::VideoFrameInfo(int width,int height,bool is_texture)
```

AST · строки 176–177

```
177 Инициализирует — : width(width), height(height), is_texture(is_texture)
177 Пустое тело функции.
```

<a id="sym-2053617"></a>

## webrtc::VideoStreamEncoder::VideoFrameInfo::pixel_count

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 181 · function

```
int webrtc::VideoStreamEncoder::VideoFrameInfo::pixel_count() const
```

AST · строки 181–181

```
181 Возвращает width * height
```

<a id="sym-2053618"></a>

## webrtc::VideoStreamEncoder::EncoderRateSettings::EncoderRateSettings

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 185 · prototype

```
webrtc::VideoStreamEncoder::EncoderRateSettings::EncoderRateSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053619"></a>

## webrtc::VideoStreamEncoder::EncoderRateSettings::EncoderRateSettings

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 186 · prototype

```
webrtc::VideoStreamEncoder::EncoderRateSettings::EncoderRateSettings(const VideoBitrateAllocation & bitrate,double framerate_fps,DataRate bandwidth_allocation,DataRate encoder_target,DataRate stable_encoder_target)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053620"></a>

## webrtc::VideoStreamEncoder::EncoderRateSettings::operator ==

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 191 · prototype

```
bool webrtc::VideoStreamEncoder::EncoderRateSettings::operator ==(const EncoderRateSettings & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053621"></a>

## webrtc::VideoStreamEncoder::EncoderRateSettings::operator !=

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 192 · prototype

```
bool webrtc::VideoStreamEncoder::EncoderRateSettings::operator !=(const EncoderRateSettings & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053622"></a>

## webrtc::VideoStreamEncoder::ReconfigureEncoder

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 207 · prototype

```
void webrtc::VideoStreamEncoder::ReconfigureEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053623"></a>

## webrtc::VideoStreamEncoder::OnEncoderSettingsChanged

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 208 · prototype

```
void webrtc::VideoStreamEncoder::OnEncoderSettingsChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053624"></a>

## webrtc::VideoStreamEncoder::OnFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 209 · prototype

```
void webrtc::VideoStreamEncoder::OnFrame(Timestamp post_time,int frames_scheduled_for_processing,const VideoFrame & video_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053625"></a>

## webrtc::VideoStreamEncoder::OnDiscardedFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 212 · prototype

```
void webrtc::VideoStreamEncoder::OnDiscardedFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053626"></a>

## webrtc::VideoStreamEncoder::RequestRefreshFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 213 · prototype

```
void webrtc::VideoStreamEncoder::RequestRefreshFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053627"></a>

## webrtc::VideoStreamEncoder::MaybeEncodeVideoFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 215 · prototype

```
void webrtc::VideoStreamEncoder::MaybeEncodeVideoFrame(const VideoFrame & frame,int64_t time_when_posted_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053628"></a>

## webrtc::VideoStreamEncoder::EncodeVideoFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 218 · prototype

```
void webrtc::VideoStreamEncoder::EncodeVideoFrame(const VideoFrame & frame,int64_t time_when_posted_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053629"></a>

## webrtc::VideoStreamEncoder::DropDueToSize

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 222 · prototype

```
bool webrtc::VideoStreamEncoder::DropDueToSize(uint32_t pixel_count) const
```

Комментарий исходника

```
Indicates whether frame should be dropped because the pixel count is too
large for the current bitrate configuration.
```

<a id="sym-2053630"></a>

## webrtc::VideoStreamEncoder::OnEncodedImage

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 225 · prototype

```
EncodedImageCallback::Result webrtc::VideoStreamEncoder::OnEncodedImage(const EncodedImage & encoded_image,const CodecSpecificInfo * codec_specific_info)
```

Комментарий исходника

```
Implements EncodedImageCallback.
```

<a id="sym-2053631"></a>

## webrtc::VideoStreamEncoder::OnDroppedFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 229 · prototype

```
void webrtc::VideoStreamEncoder::OnDroppedFrame(EncodedImageCallback::DropReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053632"></a>

## webrtc::VideoStreamEncoder::EncoderPaused

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 231 · prototype

```
bool webrtc::VideoStreamEncoder::EncoderPaused() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053633"></a>

## webrtc::VideoStreamEncoder::TraceFrameDropStart

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 232 · prototype

```
void webrtc::VideoStreamEncoder::TraceFrameDropStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053634"></a>

## webrtc::VideoStreamEncoder::TraceFrameDropEnd

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 233 · prototype

```
void webrtc::VideoStreamEncoder::TraceFrameDropEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053635"></a>

## webrtc::VideoStreamEncoder::UpdateBitrateAllocation

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 237 · prototype

```
EncoderRateSettings webrtc::VideoStreamEncoder::UpdateBitrateAllocation(const EncoderRateSettings & rate_settings)
```

Комментарий исходника

```
Returns a copy of `rate_settings` with the `bitrate` field updated using
the current VideoBitrateAllocator.
```

<a id="sym-2053636"></a>

## webrtc::VideoStreamEncoder::GetInputFramerateFps

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 240 · prototype

```
uint32_t webrtc::VideoStreamEncoder::GetInputFramerateFps()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053637"></a>

## webrtc::VideoStreamEncoder::SetEncoderRates

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 241 · prototype

```
void webrtc::VideoStreamEncoder::SetEncoderRates(const EncoderRateSettings & rate_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053638"></a>

## webrtc::VideoStreamEncoder::RunPostEncode

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 244 · prototype

```
void webrtc::VideoStreamEncoder::RunPostEncode(const EncodedImage & encoded_image,int64_t time_sent_us,int temporal_index,DataSize frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053639"></a>

## webrtc::VideoStreamEncoder::ReleaseEncoder

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 248 · prototype

```
void webrtc::VideoStreamEncoder::ReleaseEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053640"></a>

## webrtc::VideoStreamEncoder::ShutdownResourceAdaptationQueue

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 250 · prototype

```
void webrtc::VideoStreamEncoder::ShutdownResourceAdaptationQueue()
```

Комментарий исходника

```
After calling this function `resource_adaptation_processor_` will be null.
```

<a id="sym-2053641"></a>

## webrtc::VideoStreamEncoder::CheckForAnimatedContent

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 252 · prototype

```
void webrtc::VideoStreamEncoder::CheckForAnimatedContent(const VideoFrame & frame,int64_t time_when_posted_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053642"></a>

## webrtc::VideoStreamEncoder::RequestEncoderSwitch

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 256 · prototype

```
void webrtc::VideoStreamEncoder::RequestEncoderSwitch()
```

Реализация для этой записи пока не установлена.

<a id="sym-2053643"></a>

## webrtc::VideoStreamEncoder::AugmentEncodedImage

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 260 · prototype

```
EncodedImage webrtc::VideoStreamEncoder::AugmentEncodedImage(const EncodedImage & encoded_image,const CodecSpecificInfo * codec_specific_info)
```

Комментарий исходника

```
Augments an EncodedImage received from an encoder with parsable
information.
```

<a id="sym-2053644"></a>

## webrtc::VideoStreamEncoder::AutomaticAnimationDetectionExperiment::Parser

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 400 · function

```
std::unique_ptr<StructParametersParser> webrtc::VideoStreamEncoder::AutomaticAnimationDetectionExperiment::Parser()
```

Возвращает результат StructParametersParser::Create с аргументами  "enabled", &enabled, // "min_duration_ms", &min_duration_ms, // "min_area_ratio", &min_area_ratio, // "min_fps", &min_fps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–406

```
401 Возвращает StructParametersParser::Create( "enabled", &enabled, // "min_duration_ms", &min_duration_ms, // "min_area_ratio", &min_area_ratio, // "min_fps", &min_fps)
```

<a id="sym-2053645"></a>

## webrtc::VideoStreamEncoder::ParseAutomatincAnimationDetectionFieldTrial

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 410 · prototype

```
AutomaticAnimationDetectionExperiment webrtc::VideoStreamEncoder::ParseAutomatincAnimationDetectionFieldTrial() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053646"></a>

## webrtc::VideoStreamEncoder::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder.h, строка 445 · prototype

```
VideoSourceSinkController video_source_sink_controller_ webrtc::VideoStreamEncoder::RTC_GUARDED_BY(worker_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2053647"></a>

## webrtc::VideoStreamEncoderInterface::EncoderSink::OnEncoderConfigurationChanged

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 48 · prototype

```
void webrtc::VideoStreamEncoderInterface::EncoderSink::OnEncoderConfigurationChanged(std::vector<VideoStream> streams,bool is_svc,VideoEncoderConfig::ContentType content_type,int min_transmit_bitrate_bps)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053648"></a>

## webrtc::VideoStreamEncoderInterface::EncoderSink::OnBitrateAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 54 · prototype

```
void webrtc::VideoStreamEncoderInterface::EncoderSink::OnBitrateAllocationUpdated(const VideoBitrateAllocation & allocation)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053649"></a>

## webrtc::VideoStreamEncoderInterface::EncoderSink::OnVideoLayersAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 57 · prototype

```
void webrtc::VideoStreamEncoderInterface::EncoderSink::OnVideoLayersAllocationUpdated(VideoLayersAllocation allocation)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053650"></a>

## webrtc::VideoStreamEncoderInterface::~VideoStreamEncoderInterface

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 61 · prototype

```
webrtc::VideoStreamEncoderInterface::~VideoStreamEncoderInterface()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2053651"></a>

## webrtc::VideoStreamEncoderInterface::AddAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 68 · prototype

```
void webrtc::VideoStreamEncoderInterface::AddAdaptationResource(rtc::scoped_refptr<Resource> resource)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053652"></a>

## webrtc::VideoStreamEncoderInterface::GetAdaptationResources

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 70 · prototype

```
std::vector<rtc::scoped_refptr<Resource>> webrtc::VideoStreamEncoderInterface::GetAdaptationResources()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053653"></a>

## webrtc::VideoStreamEncoderInterface::SetSource

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 79 · prototype

```
void webrtc::VideoStreamEncoderInterface::SetSource(rtc::VideoSourceInterface<VideoFrame> * source,const DegradationPreference & degradation_preference)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053654"></a>

## webrtc::VideoStreamEncoderInterface::SetSink

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 86 · prototype

```
void webrtc::VideoStreamEncoderInterface::SetSink(EncoderSink * sink,bool rotation_applied)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053655"></a>

## webrtc::VideoStreamEncoderInterface::SetStartBitrate

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 98 · prototype

```
void webrtc::VideoStreamEncoderInterface::SetStartBitrate(int start_bitrate_bps)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053656"></a>

## webrtc::VideoStreamEncoderInterface::SendKeyFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 103 · prototype

```
void webrtc::VideoStreamEncoderInterface::SendKeyFrame(const std::vector<VideoFrameType> & layers={})
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053657"></a>

## webrtc::VideoStreamEncoderInterface::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 106 · prototype

```
void webrtc::VideoStreamEncoderInterface::OnLossNotification(const VideoEncoder::LossNotification & loss_notification)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053658"></a>

## webrtc::VideoStreamEncoderInterface::OnBitrateUpdated

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 117 · prototype

```
void webrtc::VideoStreamEncoderInterface::OnBitrateUpdated(DataRate target_bitrate,DataRate stable_target_bitrate,DataRate link_allocation,uint8_t fraction_lost,int64_t round_trip_time_ms,double cwnd_reduce_ratio)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053659"></a>

## webrtc::VideoStreamEncoderInterface::SetFecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 126 · prototype

```
void webrtc::VideoStreamEncoderInterface::SetFecControllerOverride(FecControllerOverride * fec_controller_override)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053660"></a>

## webrtc::VideoStreamEncoderInterface::ConfigureEncoder

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 132 · prototype

```
void webrtc::VideoStreamEncoderInterface::ConfigureEncoder(VideoEncoderConfig config,size_t max_data_payload_length)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053661"></a>

## webrtc::VideoStreamEncoderInterface::Stop

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_interface.h, строка 137 · prototype

```
void webrtc::VideoStreamEncoderInterface::Stop()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053662"></a>

## webrtc::CpuOveruseMetricsObserver::~CpuOveruseMetricsObserver

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 39 · prototype

```
webrtc::CpuOveruseMetricsObserver::~CpuOveruseMetricsObserver()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2053663"></a>

## webrtc::CpuOveruseMetricsObserver::OnEncodedFrameTimeMeasured

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 40 · prototype

```
void webrtc::CpuOveruseMetricsObserver::OnEncodedFrameTimeMeasured(int encode_duration_ms,int encode_usage_percent)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053664"></a>

## webrtc::VideoStreamEncoderObserver::AdaptationSettings::AdaptationSettings

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 47 · function

```
webrtc::VideoStreamEncoderObserver::AdaptationSettings::AdaptationSettings()
```

AST · строки 47–48

```
48 Инициализирует — : resolution_scaling_enabled(false), framerate_scaling_enabled(false)
48 Пустое тело функции.
```

<a id="sym-2053665"></a>

## webrtc::VideoStreamEncoderObserver::AdaptationSettings::AdaptationSettings

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 50 · function

```
webrtc::VideoStreamEncoderObserver::AdaptationSettings::AdaptationSettings(bool resolution_scaling_enabled,bool framerate_scaling_enabled)
```

AST · строки 50–53

```
52 Инициализирует — : resolution_scaling_enabled(resolution_scaling_enabled), framerate_scaling_enabled(framerate_scaling_enabled)
53 Пустое тело функции.
```

<a id="sym-2053666"></a>

## webrtc::VideoStreamEncoderObserver::~VideoStreamEncoderObserver

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 67 · prototype

```
webrtc::VideoStreamEncoderObserver::~VideoStreamEncoderObserver()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2053667"></a>

## webrtc::VideoStreamEncoderObserver::OnIncomingFrame

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 69 · prototype

```
void webrtc::VideoStreamEncoderObserver::OnIncomingFrame(int width,int height)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053668"></a>

## webrtc::VideoStreamEncoderObserver::OnSendEncodedImage

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 73 · prototype

```
void webrtc::VideoStreamEncoderObserver::OnSendEncodedImage(const EncodedImage & encoded_image,const CodecSpecificInfo * codec_info)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053669"></a>

## webrtc::VideoStreamEncoderObserver::OnEncoderImplementationChanged

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 76 · prototype

```
void webrtc::VideoStreamEncoderObserver::OnEncoderImplementationChanged(EncoderImplementation implementation)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053670"></a>

## webrtc::VideoStreamEncoderObserver::OnFrameDropped

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 79 · prototype

```
void webrtc::VideoStreamEncoderObserver::OnFrameDropped(DropReason reason)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053671"></a>

## webrtc::VideoStreamEncoderObserver::OnEncoderReconfigured

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 83 · prototype

```
void webrtc::VideoStreamEncoderObserver::OnEncoderReconfigured(const VideoEncoderConfig & encoder_config,const std::vector<VideoStream> & streams)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053672"></a>

## webrtc::VideoStreamEncoderObserver::OnAdaptationChanged

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 87 · prototype

```
void webrtc::VideoStreamEncoderObserver::OnAdaptationChanged(VideoAdaptationReason reason,const VideoAdaptationCounters & cpu_steps,const VideoAdaptationCounters & quality_steps)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053673"></a>

## webrtc::VideoStreamEncoderObserver::ClearAdaptationStats

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 91 · prototype

```
void webrtc::VideoStreamEncoderObserver::ClearAdaptationStats()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053674"></a>

## webrtc::VideoStreamEncoderObserver::UpdateAdaptationSettings

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 93 · prototype

```
void webrtc::VideoStreamEncoderObserver::UpdateAdaptationSettings(AdaptationSettings cpu_settings,AdaptationSettings quality_settings)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053675"></a>

## webrtc::VideoStreamEncoderObserver::OnMinPixelLimitReached

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 96 · prototype

```
void webrtc::VideoStreamEncoderObserver::OnMinPixelLimitReached()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053676"></a>

## webrtc::VideoStreamEncoderObserver::OnInitialQualityResolutionAdaptDown

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 97 · prototype

```
void webrtc::VideoStreamEncoderObserver::OnInitialQualityResolutionAdaptDown()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053677"></a>

## webrtc::VideoStreamEncoderObserver::OnSuspendChange

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 99 · prototype

```
void webrtc::VideoStreamEncoderObserver::OnSuspendChange(bool is_suspended)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053678"></a>

## webrtc::VideoStreamEncoderObserver::OnBitrateAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 101 · function

```
void webrtc::VideoStreamEncoderObserver::OnBitrateAllocationUpdated(const VideoCodec & codec,const VideoBitrateAllocation & allocation)
```

AST · строки 101–103

```
103 Пустое тело функции.
```

<a id="sym-2053679"></a>

## webrtc::VideoStreamEncoderObserver::OnEncoderInternalScalerUpdate

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 108 · function

```
void webrtc::VideoStreamEncoderObserver::OnEncoderInternalScalerUpdate(bool is_scaled)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-2053680"></a>

## webrtc::VideoStreamEncoderObserver::GetInputFrameRate

Source/ThirdParty/WebRTC/5414/Include/video/video_stream_encoder_observer.h, строка 114 · prototype

```
int webrtc::VideoStreamEncoderObserver::GetInputFrameRate() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053681"></a>

## SetPrivateData

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 1888 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateData(_In_ REFGUID guid,_In_ UINT DataSize,_In_reads_bytes_opt_ (DataSize)const void * pData)
```

Явное объявление · строки 1888–1888

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053682"></a>

## SetPrivateDataInterface

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 1893 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateDataInterface(_In_ REFGUID guid,_In_opt_ const IUnknown * pData)
```

Явное объявление · строки 1893–1893

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053683"></a>

## SetName

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 1897 · prototype

```
HRESULT STDMETHODCALLTYPE SetName(_In_z_ LPCWSTR Name)
```

Явное объявление · строки 1897–1897

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053684"></a>

## ID3D12ObjectVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 1909 · prototype

```
BEGIN_INTERFACE ID3D12ObjectVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053685"></a>

## ID3D12ObjectVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 1915 · prototype

```
ID3D12ObjectVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053686"></a>

## ID3D12ObjectVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 1919 · prototype

```
ID3D12ObjectVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053687"></a>

## ID3D12ObjectVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 1923 · prototype

```
ID3D12ObjectVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053688"></a>

## ID3D12ObjectVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 1930 · prototype

```
ID3D12ObjectVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053689"></a>

## ID3D12ObjectVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 1937 · prototype

```
ID3D12ObjectVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053690"></a>

## ID3D12ObjectVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 1943 · prototype

```
ID3D12ObjectVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053691"></a>

## ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2022 · prototype

```
BEGIN_INTERFACE ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053692"></a>

## ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2028 · prototype

```
ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053693"></a>

## ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2032 · prototype

```
ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053694"></a>

## ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2036 · prototype

```
ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053695"></a>

## ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2043 · prototype

```
ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053696"></a>

## ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2050 · prototype

```
ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053697"></a>

## ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2056 · prototype

```
ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053698"></a>

## ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2061 · prototype

```
ID3D12DeviceChildVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053699"></a>

## ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2141 · prototype

```
BEGIN_INTERFACE ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053700"></a>

## ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2147 · prototype

```
ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053701"></a>

## ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2151 · prototype

```
ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053702"></a>

## ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2155 · prototype

```
ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053703"></a>

## ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2162 · prototype

```
ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053704"></a>

## ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2169 · prototype

```
ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053705"></a>

## ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2175 · prototype

```
ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053706"></a>

## ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2180 · prototype

```
ID3D12RootSignatureVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053707"></a>

## D3D12_SHADER_BYTECODE::_Field_size_bytes_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2242 · prototype

```
D3D12_SHADER_BYTECODE::_Field_size_bytes_full_(BytecodeLength) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053708"></a>

## D3D12_STREAM_OUTPUT_DESC::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2248 · prototype

```
D3D12_STREAM_OUTPUT_DESC::_Field_size_full_(NumEntries) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053709"></a>

## D3D12_STREAM_OUTPUT_DESC::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2250 · prototype

```
D3D12_STREAM_OUTPUT_DESC::_Field_size_full_(NumStrides) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053710"></a>

## D3D12_INPUT_LAYOUT_DESC::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2257 · prototype

```
D3D12_INPUT_LAYOUT_DESC::_Field_size_full_(NumElements) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053711"></a>

## D3D12_CACHED_PIPELINE_STATE::_Field_size_bytes_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2278 · prototype

```
D3D12_CACHED_PIPELINE_STATE::_Field_size_bytes_full_(CachedBlobSizeInBytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053712"></a>

## D3D12_SERIALIZED_ROOT_SIGNATURE_DESC::_Field_size_bytes_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2337 · prototype

```
D3D12_SERIALIZED_ROOT_SIGNATURE_DESC::_Field_size_bytes_full_(SerializedBlobSizeInBytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053713"></a>

## D3D12_FEATURE_DATA_FEATURE_LEVELS::_In_reads_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2651 · prototype

```
D3D12_FEATURE_DATA_FEATURE_LEVELS::_In_reads_(NumFeatureLevels) const
```

[Одноимённые определения макроса](macros.md#macro-2065)

<a id="sym-2053714"></a>

## D3D12_FEATURE_DATA_QUERY_META_COMMAND::_Field_size_bytes_full_opt_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2865 · prototype

```
D3D12_FEATURE_DATA_QUERY_META_COMMAND::_Field_size_bytes_full_opt_(QueryInputDataSizeInBytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2053715"></a>

## D3D12_FEATURE_DATA_QUERY_META_COMMAND::_Field_size_bytes_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 2867 · prototype

```
D3D12_FEATURE_DATA_QUERY_META_COMMAND::_Field_size_bytes_full_(QueryOutputDataSizeInBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053716"></a>

## D3D12_VIEW_INSTANCING_DESC::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 3455 · prototype

```
D3D12_VIEW_INSTANCING_DESC::_Field_size_full_(ViewInstanceCount) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053717"></a>

## D3D12_ROOT_DESCRIPTOR_TABLE::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4088 · prototype

```
D3D12_ROOT_DESCRIPTOR_TABLE::_Field_size_full_(NumDescriptorRanges) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053718"></a>

## D3D12_ROOT_SIGNATURE_DESC::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4206 · prototype

```
D3D12_ROOT_SIGNATURE_DESC::_Field_size_full_(NumParameters) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053719"></a>

## D3D12_ROOT_SIGNATURE_DESC::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4208 · prototype

```
D3D12_ROOT_SIGNATURE_DESC::_Field_size_full_(NumStaticSamplers) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053720"></a>

## D3D12_ROOT_DESCRIPTOR_TABLE1::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4237 · prototype

```
D3D12_ROOT_DESCRIPTOR_TABLE1::_Field_size_full_(NumDescriptorRanges) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053721"></a>

## D3D12_ROOT_SIGNATURE_DESC1::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4272 · prototype

```
D3D12_ROOT_SIGNATURE_DESC1::_Field_size_full_(NumParameters) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053722"></a>

## D3D12_ROOT_SIGNATURE_DESC1::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4274 · prototype

```
D3D12_ROOT_SIGNATURE_DESC1::_Field_size_full_(NumStaticSamplers) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053723"></a>

## D3D12_ROOT_SIGNATURE_DESC2::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4281 · prototype

```
D3D12_ROOT_SIGNATURE_DESC2::_Field_size_full_(NumParameters) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053724"></a>

## D3D12_ROOT_SIGNATURE_DESC2::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4283 · prototype

```
D3D12_ROOT_SIGNATURE_DESC2::_Field_size_full_(NumStaticSamplers) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053725"></a>

## ID3D12RootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4329 · prototype

```
BEGIN_INTERFACE ID3D12RootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053726"></a>

## ID3D12RootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4335 · prototype

```
ID3D12RootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053727"></a>

## ID3D12RootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4339 · prototype

```
ID3D12RootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053728"></a>

## ID3D12RootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4343 · prototype

```
ID3D12RootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT(ID3D12RootSignatureDeserializer,GetRootSignatureDesc) const
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053729"></a>

## GetUnconvertedRootSignatureDesc

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4403 · prototype

```
const D3D12_VERSIONED_ROOT_SIGNATURE_DESC * STDMETHODCALLTYPE GetUnconvertedRootSignatureDesc(void)
```

Явное объявление · строки 4403–4403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053730"></a>

## ID3D12VersionedRootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4414 · prototype

```
BEGIN_INTERFACE ID3D12VersionedRootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053731"></a>

## ID3D12VersionedRootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4420 · prototype

```
ID3D12VersionedRootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053732"></a>

## ID3D12VersionedRootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4424 · prototype

```
ID3D12VersionedRootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053733"></a>

## ID3D12VersionedRootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4428 · prototype

```
ID3D12VersionedRootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT(ID3D12VersionedRootSignatureDeserializer,GetRootSignatureDescAtVersion)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053734"></a>

## ID3D12VersionedRootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4434 · prototype

```
ID3D12VersionedRootSignatureDeserializerVtbl::DECLSPEC_XFGVIRT(ID3D12VersionedRootSignatureDeserializer,GetUnconvertedRootSignatureDesc) const
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053735"></a>

## D3D12SerializeRootSignature

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4487 · prototype

```
HRESULT WINAPI D3D12SerializeRootSignature(_In_ const D3D12_ROOT_SIGNATURE_DESC * pRootSignature,_In_ D3D_ROOT_SIGNATURE_VERSION Version,_Out_ ID3DBlob ** ppBlob,_Always_ (_Outptr_opt_result_maybenull_)ID3DBlob ** ppErrorBlob)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1020](symbols-2059.md#sym-2058370)

<a id="sym-2053736"></a>

## D3D12CreateRootSignatureDeserializer

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4499 · prototype

```
HRESULT WINAPI D3D12CreateRootSignatureDeserializer(_In_reads_bytes_ (SrcDataSizeInBytes)LPCVOID pSrcData,_In_ SIZE_T SrcDataSizeInBytes,_In_ REFIID pRootSignatureDeserializerInterface,_Out_ void ** ppRootSignatureDeserializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053737"></a>

## D3D12SerializeVersionedRootSignature

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4510 · prototype

```
HRESULT WINAPI D3D12SerializeVersionedRootSignature(_In_ const D3D12_VERSIONED_ROOT_SIGNATURE_DESC * pRootSignature,_Out_ ID3DBlob ** ppBlob,_Always_ (_Outptr_opt_result_maybenull_)ID3DBlob ** ppErrorBlob)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1162](symbols-2059.md#sym-2058370)

<a id="sym-2053738"></a>

## D3D12CreateVersionedRootSignatureDeserializer

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4521 · prototype

```
HRESULT WINAPI D3D12CreateVersionedRootSignatureDeserializer(_In_reads_bytes_ (SrcDataSizeInBytes)LPCVOID pSrcData,_In_ SIZE_T SrcDataSizeInBytes,_In_ REFIID pRootSignatureDeserializerInterface,_Out_ void ** ppRootSignatureDeserializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053739"></a>

## D3D12CreateVersionedRootSignatureDeserializerFromSubobjectInLibrary

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4534 · prototype

```
HRESULT WINAPI D3D12CreateVersionedRootSignatureDeserializerFromSubobjectInLibrary(_In_reads_bytes_ (SrcDataSizeInBytes)LPCVOID pSrcData,_In_ SIZE_T SrcDataSizeInBytes,_In_opt_ LPCWSTR RootSignatureSubobjectName,_In_ REFIID pRootSignatureDeserializerInterface,_Out_ void ** ppRootSignatureDeserializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2053740"></a>

## D3D12_DISCARD_REGION::_In_reads_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4556 · prototype

```
D3D12_DISCARD_REGION::_In_reads_(NumRects) const
```

[Одноимённые определения макроса](macros.md#macro-2065)

<a id="sym-2053741"></a>

## D3D12_COMMAND_SIGNATURE_DESC::_Field_size_full_

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4742 · prototype

```
D3D12_COMMAND_SIGNATURE_DESC::_Field_size_full_(NumArgumentDescs) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-2053742"></a>

## ID3D12PageableVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4776 · prototype

```
BEGIN_INTERFACE ID3D12PageableVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053743"></a>

## ID3D12PageableVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4782 · prototype

```
ID3D12PageableVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053744"></a>

## ID3D12PageableVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4786 · prototype

```
ID3D12PageableVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053745"></a>

## ID3D12PageableVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4790 · prototype

```
ID3D12PageableVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053746"></a>

## ID3D12PageableVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4797 · prototype

```
ID3D12PageableVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053747"></a>

## ID3D12PageableVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4804 · prototype

```
ID3D12PageableVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053748"></a>

## ID3D12PageableVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4810 · prototype

```
ID3D12PageableVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053749"></a>

## ID3D12PageableVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4815 · prototype

```
ID3D12PageableVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053750"></a>

## ID3D12HeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4903 · prototype

```
BEGIN_INTERFACE ID3D12HeapVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053751"></a>

## ID3D12HeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4909 · prototype

```
ID3D12HeapVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053752"></a>

## ID3D12HeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4913 · prototype

```
ID3D12HeapVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053753"></a>

## ID3D12HeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4917 · prototype

```
ID3D12HeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053754"></a>

## ID3D12HeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4924 · prototype

```
ID3D12HeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053755"></a>

## ID3D12HeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4931 · prototype

```
ID3D12HeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053756"></a>

## ID3D12HeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4937 · prototype

```
ID3D12HeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053757"></a>

## ID3D12HeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4942 · prototype

```
ID3D12HeapVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053758"></a>

## ID3D12HeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 4948 · prototype

```
ID3D12HeapVtbl::DECLSPEC_XFGVIRT(ID3D12Heap,GetDesc)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053759"></a>

## Unmap

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5040 · prototype

```
void STDMETHODCALLTYPE Unmap(UINT Subresource,_In_opt_ const D3D12_RANGE * pWrittenRange)
```

Явное объявление · строки 5040–5040

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053760"></a>

## GetDesc

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5045 · prototype

```
D3D12_RESOURCE_DESC STDMETHODCALLTYPE GetDesc(void)
```

Явное объявление · строки 5045–5045

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053761"></a>

## GetDesc

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5047 · prototype

```
D3D12_RESOURCE_DESC * STDMETHODCALLTYPE GetDesc(D3D12_RESOURCE_DESC * RetVal)
```

Явное объявление · строки 5047–5047

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053762"></a>

## GetGPUVirtualAddress

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5051 · prototype

```
D3D12_GPU_VIRTUAL_ADDRESS STDMETHODCALLTYPE GetGPUVirtualAddress(void)
```

Явное объявление · строки 5051–5051

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053763"></a>

## WriteToSubresource

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5053 · prototype

```
HRESULT STDMETHODCALLTYPE WriteToSubresource(UINT DstSubresource,_In_opt_ const D3D12_BOX * pDstBox,_In_ const void * pSrcData,UINT SrcRowPitch,UINT SrcDepthPitch)
```

Явное объявление · строки 5053–5053

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053764"></a>

## ReadFromSubresource

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5060 · prototype

```
HRESULT STDMETHODCALLTYPE ReadFromSubresource(_Out_ void * pDstData,UINT DstRowPitch,UINT DstDepthPitch,UINT SrcSubresource,_In_opt_ const D3D12_BOX * pSrcBox)
```

Явное объявление · строки 5060–5060

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053765"></a>

## GetHeapProperties

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5067 · prototype

```
HRESULT STDMETHODCALLTYPE GetHeapProperties(_Out_opt_ D3D12_HEAP_PROPERTIES * pHeapProperties,_Out_opt_ D3D12_HEAP_FLAGS * pHeapFlags)
```

Явное объявление · строки 5067–5067

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053766"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5080 · prototype

```
BEGIN_INTERFACE ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053767"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5086 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053768"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5090 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053769"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5094 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053770"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5101 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053771"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5108 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053772"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5114 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053773"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5119 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053774"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5125 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Resource,Map)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053775"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5132 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Resource,Unmap)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053776"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5138 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Resource,GetDesc)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053777"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5150 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Resource,GetGPUVirtualAddress)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053778"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5154 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Resource,WriteToSubresource)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053779"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5163 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Resource,ReadFromSubresource)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053780"></a>

## ID3D12ResourceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5172 · prototype

```
ID3D12ResourceVtbl::DECLSPEC_XFGVIRT(ID3D12Resource,GetHeapProperties)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053781"></a>

## ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5282 · prototype

```
BEGIN_INTERFACE ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053782"></a>

## ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5288 · prototype

```
ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053783"></a>

## ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5292 · prototype

```
ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053784"></a>

## ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5296 · prototype

```
ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053785"></a>

## ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5303 · prototype

```
ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053786"></a>

## ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5310 · prototype

```
ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053787"></a>

## ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5316 · prototype

```
ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053788"></a>

## ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5321 · prototype

```
ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053789"></a>

## ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5327 · prototype

```
ID3D12CommandAllocatorVtbl::DECLSPEC_XFGVIRT(ID3D12CommandAllocator,Reset)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053790"></a>

## SetEventOnCompletion

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5403 · prototype

```
HRESULT STDMETHODCALLTYPE SetEventOnCompletion(UINT64 Value,HANDLE hEvent)
```

Явное объявление · строки 5403–5403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053791"></a>

## Signal

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5407 · prototype

```
HRESULT STDMETHODCALLTYPE Signal(UINT64 Value)
```

Явное объявление · строки 5407–5407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053792"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5419 · prototype

```
BEGIN_INTERFACE ID3D12FenceVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053793"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5425 · prototype

```
ID3D12FenceVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053794"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5429 · prototype

```
ID3D12FenceVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053795"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5433 · prototype

```
ID3D12FenceVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053796"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5440 · prototype

```
ID3D12FenceVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053797"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5447 · prototype

```
ID3D12FenceVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053798"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5453 · prototype

```
ID3D12FenceVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053799"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5458 · prototype

```
ID3D12FenceVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053800"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5464 · prototype

```
ID3D12FenceVtbl::DECLSPEC_XFGVIRT(ID3D12Fence,GetCompletedValue)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053801"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5468 · prototype

```
ID3D12FenceVtbl::DECLSPEC_XFGVIRT(ID3D12Fence,SetEventOnCompletion)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053802"></a>

## ID3D12FenceVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5474 · prototype

```
ID3D12FenceVtbl::DECLSPEC_XFGVIRT(ID3D12Fence,Signal)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053803"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5566 · prototype

```
BEGIN_INTERFACE ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053804"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5572 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053805"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5576 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053806"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5580 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053807"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5587 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053808"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5594 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053809"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5600 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053810"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5605 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053811"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5611 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(ID3D12Fence,GetCompletedValue)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053812"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5615 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(ID3D12Fence,SetEventOnCompletion)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053813"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5621 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(ID3D12Fence,Signal)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053814"></a>

## ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5626 · prototype

```
ID3D12Fence1Vtbl::DECLSPEC_XFGVIRT(ID3D12Fence1,GetCreationFlags)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053815"></a>

## ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5722 · prototype

```
BEGIN_INTERFACE ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053816"></a>

## ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5728 · prototype

```
ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053817"></a>

## ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5732 · prototype

```
ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053818"></a>

## ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5736 · prototype

```
ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053819"></a>

## ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5743 · prototype

```
ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053820"></a>

## ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5750 · prototype

```
ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053821"></a>

## ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5756 · prototype

```
ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053822"></a>

## ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5761 · prototype

```
ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053823"></a>

## ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5767 · prototype

```
ID3D12PipelineStateVtbl::DECLSPEC_XFGVIRT(ID3D12PipelineState,GetCachedBlob)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053824"></a>

## ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5855 · prototype

```
BEGIN_INTERFACE ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053825"></a>

## ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5861 · prototype

```
ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053826"></a>

## ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5865 · prototype

```
ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053827"></a>

## ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5869 · prototype

```
ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053828"></a>

## ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5876 · prototype

```
ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053829"></a>

## ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5883 · prototype

```
ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053830"></a>

## ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5889 · prototype

```
ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053831"></a>

## ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5894 · prototype

```
ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053832"></a>

## ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5900 · prototype

```
ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT(ID3D12PipelineState,GetCachedBlob)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053833"></a>

## ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5905 · prototype

```
ID3D12PipelineState1Vtbl::DECLSPEC_XFGVIRT(ID3D12PipelineState1,GetRootSignature)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053834"></a>

## GetCPUDescriptorHandleForHeapStart

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5993 · prototype

```
D3D12_CPU_DESCRIPTOR_HANDLE STDMETHODCALLTYPE GetCPUDescriptorHandleForHeapStart(void)
```

Явное объявление · строки 5993–5993

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053835"></a>

## GetCPUDescriptorHandleForHeapStart

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 5995 · prototype

```
D3D12_CPU_DESCRIPTOR_HANDLE * STDMETHODCALLTYPE GetCPUDescriptorHandleForHeapStart(D3D12_CPU_DESCRIPTOR_HANDLE * RetVal)
```

Явное объявление · строки 5995–5995

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053836"></a>

## GetGPUDescriptorHandleForHeapStart

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6000 · prototype

```
D3D12_GPU_DESCRIPTOR_HANDLE STDMETHODCALLTYPE GetGPUDescriptorHandleForHeapStart(void)
```

Явное объявление · строки 6000–6000

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053837"></a>

## GetGPUDescriptorHandleForHeapStart

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6002 · prototype

```
D3D12_GPU_DESCRIPTOR_HANDLE * STDMETHODCALLTYPE GetGPUDescriptorHandleForHeapStart(D3D12_GPU_DESCRIPTOR_HANDLE * RetVal)
```

Явное объявление · строки 6002–6002

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053838"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6015 · prototype

```
BEGIN_INTERFACE ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053839"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6021 · prototype

```
ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053840"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6025 · prototype

```
ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053841"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6029 · prototype

```
ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053842"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6036 · prototype

```
ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053843"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6043 · prototype

```
ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053844"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6049 · prototype

```
ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053845"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6054 · prototype

```
ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053846"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6060 · prototype

```
ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(ID3D12DescriptorHeap,GetDesc)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053847"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6072 · prototype

```
ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(ID3D12DescriptorHeap,GetCPUDescriptorHandleForHeapStart)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053848"></a>

## ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6084 · prototype

```
ID3D12DescriptorHeapVtbl::DECLSPEC_XFGVIRT(ID3D12DescriptorHeap,GetGPUDescriptorHandleForHeapStart)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053849"></a>

## ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6196 · prototype

```
BEGIN_INTERFACE ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053850"></a>

## ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6202 · prototype

```
ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053851"></a>

## ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6206 · prototype

```
ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053852"></a>

## ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6210 · prototype

```
ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053853"></a>

## ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6217 · prototype

```
ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053854"></a>

## ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6224 · prototype

```
ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053855"></a>

## ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6230 · prototype

```
ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053856"></a>

## ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6235 · prototype

```
ID3D12QueryHeapVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053857"></a>

## ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6317 · prototype

```
BEGIN_INTERFACE ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053858"></a>

## ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6323 · prototype

```
ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053859"></a>

## ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6327 · prototype

```
ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053860"></a>

## ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6331 · prototype

```
ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053861"></a>

## ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6338 · prototype

```
ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053862"></a>

## ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6345 · prototype

```
ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053863"></a>

## ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6351 · prototype

```
ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053864"></a>

## ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6356 · prototype

```
ID3D12CommandSignatureVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053865"></a>

## ID3D12CommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6440 · prototype

```
BEGIN_INTERFACE ID3D12CommandListVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053866"></a>

## ID3D12CommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6446 · prototype

```
ID3D12CommandListVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053867"></a>

## ID3D12CommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6450 · prototype

```
ID3D12CommandListVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053868"></a>

## ID3D12CommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6454 · prototype

```
ID3D12CommandListVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053869"></a>

## ID3D12CommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6461 · prototype

```
ID3D12CommandListVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053870"></a>

## ID3D12CommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6468 · prototype

```
ID3D12CommandListVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053871"></a>

## ID3D12CommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6474 · prototype

```
ID3D12CommandListVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053872"></a>

## ID3D12CommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6479 · prototype

```
ID3D12CommandListVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053873"></a>

## ID3D12CommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6485 · prototype

```
ID3D12CommandListVtbl::DECLSPEC_XFGVIRT(ID3D12CommandList,GetType)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053874"></a>

## Reset

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6560 · prototype

```
HRESULT STDMETHODCALLTYPE Reset(_In_ ID3D12CommandAllocator * pAllocator,_In_opt_ ID3D12PipelineState * pInitialState)
```

Явное объявление · строки 6560–6560

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053875"></a>

## ClearState

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6564 · prototype

```
void STDMETHODCALLTYPE ClearState(_In_opt_ ID3D12PipelineState * pPipelineState)
```

Явное объявление · строки 6564–6564

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053876"></a>

## DrawInstanced

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6567 · prototype

```
void STDMETHODCALLTYPE DrawInstanced(_In_ UINT VertexCountPerInstance,_In_ UINT InstanceCount,_In_ UINT StartVertexLocation,_In_ UINT StartInstanceLocation)
```

Явное объявление · строки 6567–6567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053877"></a>

## DrawIndexedInstanced

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6573 · prototype

```
void STDMETHODCALLTYPE DrawIndexedInstanced(_In_ UINT IndexCountPerInstance,_In_ UINT InstanceCount,_In_ UINT StartIndexLocation,_In_ INT BaseVertexLocation,_In_ UINT StartInstanceLocation)
```

Явное объявление · строки 6573–6573

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053878"></a>

## Dispatch

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6580 · prototype

```
void STDMETHODCALLTYPE Dispatch(_In_ UINT ThreadGroupCountX,_In_ UINT ThreadGroupCountY,_In_ UINT ThreadGroupCountZ)
```

Явное объявление · строки 6580–6580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053879"></a>

## CopyBufferRegion

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6585 · prototype

```
void STDMETHODCALLTYPE CopyBufferRegion(_In_ ID3D12Resource * pDstBuffer,UINT64 DstOffset,_In_ ID3D12Resource * pSrcBuffer,UINT64 SrcOffset,UINT64 NumBytes)
```

Явное объявление · строки 6585–6585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053880"></a>

## CopyTextureRegion

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6592 · prototype

```
void STDMETHODCALLTYPE CopyTextureRegion(_In_ const D3D12_TEXTURE_COPY_LOCATION * pDst,UINT DstX,UINT DstY,UINT DstZ,_In_ const D3D12_TEXTURE_COPY_LOCATION * pSrc,_In_opt_ const D3D12_BOX * pSrcBox)
```

Явное объявление · строки 6592–6592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053881"></a>

## CopyResource

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6600 · prototype

```
void STDMETHODCALLTYPE CopyResource(_In_ ID3D12Resource * pDstResource,_In_ ID3D12Resource * pSrcResource)
```

Явное объявление · строки 6600–6600

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053882"></a>

## CopyTiles

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6604 · prototype

```
void STDMETHODCALLTYPE CopyTiles(_In_ ID3D12Resource * pTiledResource,_In_ const D3D12_TILED_RESOURCE_COORDINATE * pTileRegionStartCoordinate,_In_ const D3D12_TILE_REGION_SIZE * pTileRegionSize,_In_ ID3D12Resource * pBuffer,UINT64 BufferStartOffsetInBytes,D3D12_TILE_COPY_FLAGS Flags)
```

Явное объявление · строки 6604–6604

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053883"></a>

## ResolveSubresource

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6612 · prototype

```
void STDMETHODCALLTYPE ResolveSubresource(_In_ ID3D12Resource * pDstResource,_In_ UINT DstSubresource,_In_ ID3D12Resource * pSrcResource,_In_ UINT SrcSubresource,_In_ DXGI_FORMAT Format)
```

Явное объявление · строки 6612–6612

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053884"></a>

## IASetPrimitiveTopology

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6619 · prototype

```
void STDMETHODCALLTYPE IASetPrimitiveTopology(_In_ D3D12_PRIMITIVE_TOPOLOGY PrimitiveTopology)
```

Явное объявление · строки 6619–6619

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053885"></a>

## OMSetStencilRef

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6633 · prototype

```
void STDMETHODCALLTYPE OMSetStencilRef(_In_ UINT StencilRef)
```

Явное объявление · строки 6633–6633

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053886"></a>

## SetPipelineState

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6636 · prototype

```
void STDMETHODCALLTYPE SetPipelineState(_In_ ID3D12PipelineState * pPipelineState)
```

Явное объявление · строки 6636–6636

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053887"></a>

## ResourceBarrier

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6639 · prototype

```
void STDMETHODCALLTYPE ResourceBarrier(_In_ UINT NumBarriers,_In_reads_ (NumBarriers)const D3D12_RESOURCE_BARRIER * pBarriers)
```

Явное объявление · строки 6639–6639

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053888"></a>

## ExecuteBundle

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6643 · prototype

```
void STDMETHODCALLTYPE ExecuteBundle(_In_ ID3D12GraphicsCommandList * pCommandList)
```

Явное объявление · строки 6643–6643

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053889"></a>

## SetDescriptorHeaps

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6646 · prototype

```
void STDMETHODCALLTYPE SetDescriptorHeaps(_In_ UINT NumDescriptorHeaps,_In_reads_ (NumDescriptorHeaps)ID3D12DescriptorHeap * const * ppDescriptorHeaps)
```

Явное объявление · строки 6646–6646

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053890"></a>

## SetComputeRootSignature

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6650 · prototype

```
void STDMETHODCALLTYPE SetComputeRootSignature(_In_opt_ ID3D12RootSignature * pRootSignature)
```

Явное объявление · строки 6650–6650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053891"></a>

## SetGraphicsRootSignature

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6653 · prototype

```
void STDMETHODCALLTYPE SetGraphicsRootSignature(_In_opt_ ID3D12RootSignature * pRootSignature)
```

Явное объявление · строки 6653–6653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053892"></a>

## SetComputeRootDescriptorTable

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6656 · prototype

```
void STDMETHODCALLTYPE SetComputeRootDescriptorTable(_In_ UINT RootParameterIndex,_In_ D3D12_GPU_DESCRIPTOR_HANDLE BaseDescriptor)
```

Явное объявление · строки 6656–6656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053893"></a>

## SetGraphicsRootDescriptorTable

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6660 · prototype

```
void STDMETHODCALLTYPE SetGraphicsRootDescriptorTable(_In_ UINT RootParameterIndex,_In_ D3D12_GPU_DESCRIPTOR_HANDLE BaseDescriptor)
```

Явное объявление · строки 6660–6660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053894"></a>

## SetComputeRoot32BitConstant

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6664 · prototype

```
void STDMETHODCALLTYPE SetComputeRoot32BitConstant(_In_ UINT RootParameterIndex,_In_ UINT SrcData,_In_ UINT DestOffsetIn32BitValues)
```

Явное объявление · строки 6664–6664

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053895"></a>

## SetGraphicsRoot32BitConstant

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6669 · prototype

```
void STDMETHODCALLTYPE SetGraphicsRoot32BitConstant(_In_ UINT RootParameterIndex,_In_ UINT SrcData,_In_ UINT DestOffsetIn32BitValues)
```

Явное объявление · строки 6669–6669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053896"></a>

## SetComputeRoot32BitConstants

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6674 · prototype

```
void STDMETHODCALLTYPE SetComputeRoot32BitConstants(_In_ UINT RootParameterIndex,_In_ UINT Num32BitValuesToSet,_In_reads_ (Num32BitValuesToSet * sizeof (UINT))const void * pSrcData,_In_ UINT DestOffsetIn32BitValues)
```

Явное объявление · строки 6674–6674

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053897"></a>

## SetGraphicsRoot32BitConstants

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6680 · prototype

```
void STDMETHODCALLTYPE SetGraphicsRoot32BitConstants(_In_ UINT RootParameterIndex,_In_ UINT Num32BitValuesToSet,_In_reads_ (Num32BitValuesToSet * sizeof (UINT))const void * pSrcData,_In_ UINT DestOffsetIn32BitValues)
```

Явное объявление · строки 6680–6680

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053898"></a>

## SetComputeRootConstantBufferView

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6686 · prototype

```
void STDMETHODCALLTYPE SetComputeRootConstantBufferView(_In_ UINT RootParameterIndex,_In_ D3D12_GPU_VIRTUAL_ADDRESS BufferLocation)
```

Явное объявление · строки 6686–6686

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053899"></a>

## SetGraphicsRootConstantBufferView

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6690 · prototype

```
void STDMETHODCALLTYPE SetGraphicsRootConstantBufferView(_In_ UINT RootParameterIndex,_In_ D3D12_GPU_VIRTUAL_ADDRESS BufferLocation)
```

Явное объявление · строки 6690–6690

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053900"></a>

## SetComputeRootShaderResourceView

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6694 · prototype

```
void STDMETHODCALLTYPE SetComputeRootShaderResourceView(_In_ UINT RootParameterIndex,_In_ D3D12_GPU_VIRTUAL_ADDRESS BufferLocation)
```

Явное объявление · строки 6694–6694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053901"></a>

## SetGraphicsRootShaderResourceView

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6698 · prototype

```
void STDMETHODCALLTYPE SetGraphicsRootShaderResourceView(_In_ UINT RootParameterIndex,_In_ D3D12_GPU_VIRTUAL_ADDRESS BufferLocation)
```

Явное объявление · строки 6698–6698

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053902"></a>

## SetComputeRootUnorderedAccessView

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6702 · prototype

```
void STDMETHODCALLTYPE SetComputeRootUnorderedAccessView(_In_ UINT RootParameterIndex,_In_ D3D12_GPU_VIRTUAL_ADDRESS BufferLocation)
```

Явное объявление · строки 6702–6702

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053903"></a>

## SetGraphicsRootUnorderedAccessView

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6706 · prototype

```
void STDMETHODCALLTYPE SetGraphicsRootUnorderedAccessView(_In_ UINT RootParameterIndex,_In_ D3D12_GPU_VIRTUAL_ADDRESS BufferLocation)
```

Явное объявление · строки 6706–6706

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053904"></a>

## IASetIndexBuffer

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6710 · prototype

```
void STDMETHODCALLTYPE IASetIndexBuffer(_In_opt_ const D3D12_INDEX_BUFFER_VIEW * pView)
```

Явное объявление · строки 6710–6710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053905"></a>

## IASetVertexBuffers

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6713 · prototype

```
void STDMETHODCALLTYPE IASetVertexBuffers(_In_ UINT StartSlot,_In_ UINT NumViews,_In_reads_opt_ (NumViews)const D3D12_VERTEX_BUFFER_VIEW * pViews)
```

Явное объявление · строки 6713–6713

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053906"></a>

## SOSetTargets

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6718 · prototype

```
void STDMETHODCALLTYPE SOSetTargets(_In_ UINT StartSlot,_In_ UINT NumViews,_In_reads_opt_ (NumViews)const D3D12_STREAM_OUTPUT_BUFFER_VIEW * pViews)
```

Явное объявление · строки 6718–6718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053907"></a>

## OMSetRenderTargets

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6723 · prototype

```
void STDMETHODCALLTYPE OMSetRenderTargets(_In_ UINT NumRenderTargetDescriptors,_In_opt_ const D3D12_CPU_DESCRIPTOR_HANDLE * pRenderTargetDescriptors,_In_ BOOL RTsSingleHandleToDescriptorRange,_In_opt_ const D3D12_CPU_DESCRIPTOR_HANDLE * pDepthStencilDescriptor)
```

Явное объявление · строки 6723–6723

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053908"></a>

## ClearDepthStencilView

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6729 · prototype

```
void STDMETHODCALLTYPE ClearDepthStencilView(_In_ D3D12_CPU_DESCRIPTOR_HANDLE DepthStencilView,_In_ D3D12_CLEAR_FLAGS ClearFlags,_In_ FLOAT Depth,_In_ UINT8 Stencil,_In_ UINT NumRects,_In_reads_ (NumRects)const D3D12_RECT * pRects)
```

Явное объявление · строки 6729–6729

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053909"></a>

## ClearRenderTargetView

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6737 · prototype

```
void STDMETHODCALLTYPE ClearRenderTargetView(_In_ D3D12_CPU_DESCRIPTOR_HANDLE RenderTargetView,_In_ const FLOAT ColorRGBA[4],_In_ UINT NumRects,_In_reads_ (NumRects)const D3D12_RECT * pRects)
```

Явное объявление · строки 6737–6737

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053910"></a>

## ClearUnorderedAccessViewUint

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6743 · prototype

```
void STDMETHODCALLTYPE ClearUnorderedAccessViewUint(_In_ D3D12_GPU_DESCRIPTOR_HANDLE ViewGPUHandleInCurrentHeap,_In_ D3D12_CPU_DESCRIPTOR_HANDLE ViewCPUHandle,_In_ ID3D12Resource * pResource,_In_ const UINT Values[4],_In_ UINT NumRects,_In_reads_ (NumRects)const D3D12_RECT * pRects)
```

Явное объявление · строки 6743–6743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053911"></a>

## ClearUnorderedAccessViewFloat

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6751 · prototype

```
void STDMETHODCALLTYPE ClearUnorderedAccessViewFloat(_In_ D3D12_GPU_DESCRIPTOR_HANDLE ViewGPUHandleInCurrentHeap,_In_ D3D12_CPU_DESCRIPTOR_HANDLE ViewCPUHandle,_In_ ID3D12Resource * pResource,_In_ const FLOAT Values[4],_In_ UINT NumRects,_In_reads_ (NumRects)const D3D12_RECT * pRects)
```

Явное объявление · строки 6751–6751

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053912"></a>

## DiscardResource

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6759 · prototype

```
void STDMETHODCALLTYPE DiscardResource(_In_ ID3D12Resource * pResource,_In_opt_ const D3D12_DISCARD_REGION * pRegion)
```

Явное объявление · строки 6759–6759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053913"></a>

## BeginQuery

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6763 · prototype

```
void STDMETHODCALLTYPE BeginQuery(_In_ ID3D12QueryHeap * pQueryHeap,_In_ D3D12_QUERY_TYPE Type,_In_ UINT Index)
```

Явное объявление · строки 6763–6763

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053914"></a>

## EndQuery

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6768 · prototype

```
void STDMETHODCALLTYPE EndQuery(_In_ ID3D12QueryHeap * pQueryHeap,_In_ D3D12_QUERY_TYPE Type,_In_ UINT Index)
```

Явное объявление · строки 6768–6768

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053915"></a>

## ResolveQueryData

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6773 · prototype

```
void STDMETHODCALLTYPE ResolveQueryData(_In_ ID3D12QueryHeap * pQueryHeap,_In_ D3D12_QUERY_TYPE Type,_In_ UINT StartIndex,_In_ UINT NumQueries,_In_ ID3D12Resource * pDestinationBuffer,_In_ UINT64 AlignedDestinationBufferOffset)
```

Явное объявление · строки 6773–6773

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053916"></a>

## SetPredication

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6781 · prototype

```
void STDMETHODCALLTYPE SetPredication(_In_opt_ ID3D12Resource * pBuffer,_In_ UINT64 AlignedBufferOffset,_In_ D3D12_PREDICATION_OP Operation)
```

Явное объявление · строки 6781–6781

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053917"></a>

## SetMarker

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6786 · prototype

```
void STDMETHODCALLTYPE SetMarker(UINT Metadata,_In_reads_bytes_opt_ (Size)const void * pData,UINT Size)
```

Явное объявление · строки 6786–6786

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053918"></a>

## BeginEvent

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6791 · prototype

```
void STDMETHODCALLTYPE BeginEvent(UINT Metadata,_In_reads_bytes_opt_ (Size)const void * pData,UINT Size)
```

Явное объявление · строки 6791–6791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053919"></a>

## EndEvent

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6796 · prototype

```
void STDMETHODCALLTYPE EndEvent(void)
```

Явное объявление · строки 6796–6796

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053920"></a>

## ExecuteIndirect

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6798 · prototype

```
void STDMETHODCALLTYPE ExecuteIndirect(_In_ ID3D12CommandSignature * pCommandSignature,_In_ UINT MaxCommandCount,_In_ ID3D12Resource * pArgumentBuffer,_In_ UINT64 ArgumentBufferOffset,_In_opt_ ID3D12Resource * pCountBuffer,_In_ UINT64 CountBufferOffset)
```

Явное объявление · строки 6798–6798

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053921"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6815 · prototype

```
BEGIN_INTERFACE ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053922"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6821 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053923"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6825 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053924"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6829 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053925"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6836 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053926"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6843 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053927"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6849 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053928"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6854 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053929"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6860 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12CommandList,GetType)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053930"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6864 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,Close)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053931"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6868 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,Reset)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053932"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6874 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ClearState)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053933"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6879 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,DrawInstanced)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053934"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6887 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,DrawIndexedInstanced)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053935"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6896 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,Dispatch)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053936"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6903 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,CopyBufferRegion)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053937"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6912 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,CopyTextureRegion)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053938"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6922 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,CopyResource)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053939"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6928 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,CopyTiles)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053940"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6938 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ResolveSubresource)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053941"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6947 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,IASetPrimitiveTopology)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053942"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6952 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,RSSetViewports)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053943"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6958 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,RSSetScissorRects)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053944"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6964 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,OMSetBlendFactor)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053945"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6969 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,OMSetStencilRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053946"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6974 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetPipelineState)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053947"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6979 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ResourceBarrier)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053948"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6985 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ExecuteBundle)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053949"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6990 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetDescriptorHeaps)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053950"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 6996 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetComputeRootSignature)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053951"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7001 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetGraphicsRootSignature)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053952"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7006 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetComputeRootDescriptorTable)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053953"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7012 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetGraphicsRootDescriptorTable)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053954"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7018 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetComputeRoot32BitConstant)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053955"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7025 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetGraphicsRoot32BitConstant)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053956"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7032 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetComputeRoot32BitConstants)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053957"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7040 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetGraphicsRoot32BitConstants)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053958"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7048 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetComputeRootConstantBufferView)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053959"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7054 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetGraphicsRootConstantBufferView)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053960"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7060 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetComputeRootShaderResourceView)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053961"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7066 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetGraphicsRootShaderResourceView)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053962"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7072 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetComputeRootUnorderedAccessView)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053963"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7078 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetGraphicsRootUnorderedAccessView)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053964"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7084 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,IASetIndexBuffer)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053965"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7089 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,IASetVertexBuffers)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053966"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7096 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SOSetTargets)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053967"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7103 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,OMSetRenderTargets)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053968"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7111 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ClearDepthStencilView)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053969"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7121 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ClearRenderTargetView)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053970"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7129 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ClearUnorderedAccessViewUint)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053971"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7139 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ClearUnorderedAccessViewFloat)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053972"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7149 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,DiscardResource)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053973"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7155 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,BeginQuery)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053974"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7162 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,EndQuery)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053975"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7169 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ResolveQueryData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053976"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7179 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetPredication)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053977"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7186 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,SetMarker)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053978"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7193 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,BeginEvent)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053979"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7200 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,EndEvent)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053980"></a>

## ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7204 · prototype

```
ID3D12GraphicsCommandListVtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ExecuteIndirect)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053981"></a>

## AtomicCopyBufferUINT64

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7446 · prototype

```
void STDMETHODCALLTYPE AtomicCopyBufferUINT64(_In_ ID3D12Resource * pDstBuffer,UINT64 DstOffset,_In_ ID3D12Resource * pSrcBuffer,UINT64 SrcOffset,UINT Dependencies,_In_reads_ (Dependencies)ID3D12Resource * const * ppDependentResources,_In_reads_ (Dependencies)const D3D12_SUBRESOURCE_RANGE_UINT64 * pDependentSubresourceRanges)
```

Явное объявление · строки 7446–7446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053982"></a>

## OMSetDepthBounds

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7455 · prototype

```
void STDMETHODCALLTYPE OMSetDepthBounds(_In_ FLOAT Min,_In_ FLOAT Max)
```

Явное объявление · строки 7455–7455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053983"></a>

## SetSamplePositions

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7459 · prototype

```
void STDMETHODCALLTYPE SetSamplePositions(_In_ UINT NumSamplesPerPixel,_In_ UINT NumPixels,_In_reads_ (NumSamplesPerPixel * NumPixels)D3D12_SAMPLE_POSITION * pSamplePositions)
```

Явное объявление · строки 7459–7459

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053984"></a>

## ResolveSubresourceRegion

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7464 · prototype

```
void STDMETHODCALLTYPE ResolveSubresourceRegion(_In_ ID3D12Resource * pDstResource,_In_ UINT DstSubresource,_In_ UINT DstX,_In_ UINT DstY,_In_ ID3D12Resource * pSrcResource,_In_ UINT SrcSubresource,_In_opt_ D3D12_RECT * pSrcRect,_In_ DXGI_FORMAT Format,_In_ D3D12_RESOLVE_MODE ResolveMode)
```

Явное объявление · строки 7464–7464

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053985"></a>

## SetViewInstanceMask

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7475 · prototype

```
void STDMETHODCALLTYPE SetViewInstanceMask(_In_ UINT Mask)
```

Явное объявление · строки 7475–7475

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2053986"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7487 · prototype

```
BEGIN_INTERFACE ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(IUnknown,QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053987"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7493 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(IUnknown,AddRef)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053988"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7497 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(IUnknown,Release)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053989"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7501 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,GetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053990"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7508 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateData)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053991"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7515 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetPrivateDataInterface)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053992"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7521 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12Object,SetName)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053993"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7526 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12DeviceChild,GetDevice)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053994"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7532 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12CommandList,GetType)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053995"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7536 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,Close)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053996"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7540 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,Reset)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053997"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7546 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,ClearState)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053998"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7551 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,DrawInstanced)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2053999"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7559 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,DrawIndexedInstanced)
```

[Одноимённые определения макроса](macros.md#macro-387)

<a id="sym-2054000"></a>

## ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT

Source/ThirdParty/Windows/AgilitySDK/1.618.5/Include/d3d12.h, строка 7568 · prototype

```
ID3D12GraphicsCommandList1Vtbl::DECLSPEC_XFGVIRT(ID3D12GraphicsCommandList,Dispatch)
```

[Одноимённые определения макроса](macros.md#macro-387)

