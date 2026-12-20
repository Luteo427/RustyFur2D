# Записи 2014001–2015000

[По модулям](README.md) · [Предыдущий том](symbols-2014.md) · [Следующий том](symbols-2016.md)

<a id="sym-2014001"></a>

## webrtc::RtpPacketizerAv1::AdditionalBytesForPreviousObuElement

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1.h, строка 59 · prototype

```
int webrtc::RtpPacketizerAv1::AdditionalBytesForPreviousObuElement(const Packet & packet)
```

Комментарий исходника

```
Returns the number of additional bytes needed to store the previous OBU
element if an additonal OBU element is added to the packet.
```

<a id="sym-2014002"></a>

## webrtc::RtpPacketizerAv1::Packetize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1.h, строка 60 · prototype

```
std::vector<Packet> webrtc::RtpPacketizerAv1::Packetize(rtc::ArrayView<const Obu> obus,PayloadSizeLimits limits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014003"></a>

## webrtc::RtpPacketizerAv1::AggregationHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1.h, строка 62 · prototype

```
uint8_t webrtc::RtpPacketizerAv1::AggregationHeader() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014004"></a>

## webrtc::Av1Obu::Av1Obu

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1_test_helper.h, строка 35 · prototype

```
webrtc::Av1Obu::Av1Obu(uint8_t obu_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014005"></a>

## webrtc::Av1Obu::WithExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1_test_helper.h, строка 37 · prototype

```
Av1Obu & webrtc::Av1Obu::WithExtension(uint8_t extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014006"></a>

## webrtc::Av1Obu::WithoutSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1_test_helper.h, строка 38 · prototype

```
Av1Obu & webrtc::Av1Obu::WithoutSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014007"></a>

## webrtc::Av1Obu::WithPayload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1_test_helper.h, строка 39 · prototype

```
Av1Obu & webrtc::Av1Obu::WithPayload(std::vector<uint8_t> payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014008"></a>

## webrtc::BuildAv1Frame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1_test_helper.h, строка 48 · prototype

```
std::vector<uint8_t> webrtc::BuildAv1Frame(std::initializer_list<Av1Obu> obus)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014009"></a>

## webrtc::ModuleRtpRtcpImpl::ModuleRtpRtcpImpl

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 53 · prototype

```
webrtc::ModuleRtpRtcpImpl::ModuleRtpRtcpImpl(const RtpRtcpInterface::Configuration & configuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014010"></a>

## webrtc::ModuleRtpRtcpImpl::Process

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 58 · prototype

```
void webrtc::ModuleRtpRtcpImpl::Process()
```

Комментарий исходника

```
Process any pending tasks such as timeouts.
```

<a id="sym-2014011"></a>

## webrtc::ModuleRtpRtcpImpl::IncomingRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 63 · prototype

```
void webrtc::ModuleRtpRtcpImpl::IncomingRtcpPacket(const uint8_t * incoming_packet,size_t incoming_packet_length)
```

Комментарий исходника

```
Called when we receive an RTCP packet.
```

<a id="sym-2014012"></a>

## webrtc::ModuleRtpRtcpImpl::SetRemoteSSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 66 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetRemoteSSRC(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014013"></a>

## webrtc::ModuleRtpRtcpImpl::SetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 67 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetLocalSsrc(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014014"></a>

## webrtc::ModuleRtpRtcpImpl::RegisterSendPayloadFrequency

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 70 · prototype

```
void webrtc::ModuleRtpRtcpImpl::RegisterSendPayloadFrequency(int payload_type,int payload_frequency)
```

Комментарий исходника

```
Sender part.
```

<a id="sym-2014015"></a>

## webrtc::ModuleRtpRtcpImpl::DeRegisterSendPayload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 73 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl::DeRegisterSendPayload(int8_t payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014016"></a>

## webrtc::ModuleRtpRtcpImpl::SetExtmapAllowMixed

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 75 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetExtmapAllowMixed(bool extmap_allow_mixed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014017"></a>

## webrtc::ModuleRtpRtcpImpl::RegisterRtpHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 78 · prototype

```
void webrtc::ModuleRtpRtcpImpl::RegisterRtpHeaderExtension(absl::string_view uri,int id)
```

Комментарий исходника

```
Register RTP header extension.
```

<a id="sym-2014018"></a>

## webrtc::ModuleRtpRtcpImpl::DeregisterSendRtpHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 79 · prototype

```
void webrtc::ModuleRtpRtcpImpl::DeregisterSendRtpHeaderExtension(absl::string_view uri)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014019"></a>

## webrtc::ModuleRtpRtcpImpl::SupportsPadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 81 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::SupportsPadding() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014020"></a>

## webrtc::ModuleRtpRtcpImpl::SupportsRtxPayloadPadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 82 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::SupportsRtxPayloadPadding() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014021"></a>

## webrtc::ModuleRtpRtcpImpl::StartTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 85 · prototype

```
uint32_t webrtc::ModuleRtpRtcpImpl::StartTimestamp() const
```

Комментарий исходника

```
Get start timestamp.
```

<a id="sym-2014022"></a>

## webrtc::ModuleRtpRtcpImpl::SetStartTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 88 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetStartTimestamp(uint32_t timestamp)
```

Комментарий исходника

```
Configure start timestamp, default is a random number.
```

<a id="sym-2014023"></a>

## webrtc::ModuleRtpRtcpImpl::SequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 90 · prototype

```
uint16_t webrtc::ModuleRtpRtcpImpl::SequenceNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014024"></a>

## webrtc::ModuleRtpRtcpImpl::SetSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 93 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetSequenceNumber(uint16_t seq)
```

Комментарий исходника

```
Set SequenceNumber, default is a random number.
```

<a id="sym-2014025"></a>

## webrtc::ModuleRtpRtcpImpl::SetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 95 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetRtpState(const RtpState & rtp_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014026"></a>

## webrtc::ModuleRtpRtcpImpl::SetRtxState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 96 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetRtxState(const RtpState & rtp_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014027"></a>

## webrtc::ModuleRtpRtcpImpl::GetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 97 · prototype

```
RtpState webrtc::ModuleRtpRtcpImpl::GetRtpState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014028"></a>

## webrtc::ModuleRtpRtcpImpl::GetRtxState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 98 · prototype

```
RtpState webrtc::ModuleRtpRtcpImpl::GetRtxState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014029"></a>

## webrtc::ModuleRtpRtcpImpl::SetNonSenderRttMeasurement

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 100 · function

```
void webrtc::ModuleRtpRtcpImpl::SetNonSenderRttMeasurement(bool enabled)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-2014030"></a>

## webrtc::ModuleRtpRtcpImpl::SSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 102 · function

```
uint32_t webrtc::ModuleRtpRtcpImpl::SSRC() const
```

Возвращает результат rtcp_sender_.SSRC без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает rtcp_sender_.SSRC()
```

<a id="sym-2014031"></a>

## webrtc::ModuleRtpRtcpImpl::SetMid

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 104 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetMid(absl::string_view mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014032"></a>

## webrtc::ModuleRtpRtcpImpl::SetCsrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 106 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetCsrcs(const std::vector<uint32_t> & csrcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014033"></a>

## webrtc::ModuleRtpRtcpImpl::GetFeedbackState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 108 · prototype

```
RTCPSender::FeedbackState webrtc::ModuleRtpRtcpImpl::GetFeedbackState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014034"></a>

## webrtc::ModuleRtpRtcpImpl::SetRtxSendStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 110 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetRtxSendStatus(int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014035"></a>

## webrtc::ModuleRtpRtcpImpl::RtxSendStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 111 · prototype

```
int webrtc::ModuleRtpRtcpImpl::RtxSendStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014036"></a>

## webrtc::ModuleRtpRtcpImpl::RtxSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 112 · prototype

```
absl::optional<uint32_t> webrtc::ModuleRtpRtcpImpl::RtxSsrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014037"></a>

## webrtc::ModuleRtpRtcpImpl::SetRtxSendPayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 114 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetRtxSendPayloadType(int payload_type,int associated_payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014038"></a>

## webrtc::ModuleRtpRtcpImpl::FlexfecSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 117 · prototype

```
absl::optional<uint32_t> webrtc::ModuleRtpRtcpImpl::FlexfecSsrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014039"></a>

## webrtc::ModuleRtpRtcpImpl::SetSendingStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 120 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl::SetSendingStatus(bool sending)
```

Комментарий исходника

```
Sends kRtcpByeCode when going from true to false.
```

<a id="sym-2014040"></a>

## webrtc::ModuleRtpRtcpImpl::Sending

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 122 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::Sending() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014041"></a>

## webrtc::ModuleRtpRtcpImpl::SetSendingMediaStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 125 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetSendingMediaStatus(bool sending)
```

Комментарий исходника

```
Drops or relays media packets.
```

<a id="sym-2014042"></a>

## webrtc::ModuleRtpRtcpImpl::SendingMedia

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 127 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::SendingMedia() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014043"></a>

## webrtc::ModuleRtpRtcpImpl::IsAudioConfigured

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 129 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::IsAudioConfigured() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014044"></a>

## webrtc::ModuleRtpRtcpImpl::SetAsPartOfAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 131 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetAsPartOfAllocation(bool part_of_allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014045"></a>

## webrtc::ModuleRtpRtcpImpl::OnSendingRtpFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 133 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::OnSendingRtpFrame(uint32_t timestamp,int64_t capture_time_ms,int payload_type,bool force_sender_report)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014046"></a>

## webrtc::ModuleRtpRtcpImpl::TrySendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 138 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::TrySendPacket(RtpPacketToSend * packet,const PacedPacketInfo & pacing_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014047"></a>

## webrtc::ModuleRtpRtcpImpl::SetFecProtectionParams

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 141 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetFecProtectionParams(const FecProtectionParams & delta_params,const FecProtectionParams & key_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014048"></a>

## webrtc::ModuleRtpRtcpImpl::FetchFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 144 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::ModuleRtpRtcpImpl::FetchFecPackets()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014049"></a>

## webrtc::ModuleRtpRtcpImpl::OnAbortedRetransmissions

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 146 · prototype

```
void webrtc::ModuleRtpRtcpImpl::OnAbortedRetransmissions(rtc::ArrayView<const uint16_t> sequence_numbers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014050"></a>

## webrtc::ModuleRtpRtcpImpl::OnPacketsAcknowledged

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 149 · prototype

```
void webrtc::ModuleRtpRtcpImpl::OnPacketsAcknowledged(rtc::ArrayView<const uint16_t> sequence_numbers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014051"></a>

## webrtc::ModuleRtpRtcpImpl::GeneratePadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 152 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::ModuleRtpRtcpImpl::GeneratePadding(size_t target_size_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014052"></a>

## webrtc::ModuleRtpRtcpImpl::GetSentRtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 155 · prototype

```
std::vector<RtpSequenceNumberMap::Info> webrtc::ModuleRtpRtcpImpl::GetSentRtpPacketInfos(rtc::ArrayView<const uint16_t> sequence_numbers) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014053"></a>

## webrtc::ModuleRtpRtcpImpl::ExpectedPerPacketOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 158 · prototype

```
size_t webrtc::ModuleRtpRtcpImpl::ExpectedPerPacketOverhead() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014054"></a>

## webrtc::ModuleRtpRtcpImpl::OnPacketSendingThreadSwitched

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 160 · prototype

```
void webrtc::ModuleRtpRtcpImpl::OnPacketSendingThreadSwitched()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014055"></a>

## webrtc::ModuleRtpRtcpImpl::RTCP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 165 · prototype

```
RtcpMode webrtc::ModuleRtpRtcpImpl::RTCP() const
```

Комментарий исходника

```
Get RTCP status.
```

<a id="sym-2014056"></a>

## webrtc::ModuleRtpRtcpImpl::SetRTCPStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 168 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetRTCPStatus(RtcpMode method)
```

Комментарий исходника

```
Configure RTCP status i.e on/off.
```

<a id="sym-2014057"></a>

## webrtc::ModuleRtpRtcpImpl::SetCNAME

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 171 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl::SetCNAME(absl::string_view c_name)
```

Комментарий исходника

```
Set RTCP CName.
```

<a id="sym-2014058"></a>

## webrtc::ModuleRtpRtcpImpl::RemoteNTP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 174 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl::RemoteNTP(uint32_t * received_ntp_secs,uint32_t * received_ntp_frac,uint32_t * rtcp_arrival_time_secs,uint32_t * rtcp_arrival_time_frac,uint32_t * rtcp_timestamp) const
```

Комментарий исходника

```
Get remote NTP.
```

<a id="sym-2014059"></a>

## webrtc::ModuleRtpRtcpImpl::RTT

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 181 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl::RTT(uint32_t remote_ssrc,int64_t * rtt,int64_t * avg_rtt,int64_t * min_rtt,int64_t * max_rtt) const
```

Комментарий исходника

```
Get RoundTripTime.
```

<a id="sym-2014060"></a>

## webrtc::ModuleRtpRtcpImpl::ExpectedRetransmissionTimeMs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 187 · prototype

```
int64_t webrtc::ModuleRtpRtcpImpl::ExpectedRetransmissionTimeMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014061"></a>

## webrtc::ModuleRtpRtcpImpl::SendRTCP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 191 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl::SendRTCP(RTCPPacketType rtcpPacketType)
```

Комментарий исходника

```
Force a send of an RTCP packet.
Normal SR and RR are triggered via the process function.
```

<a id="sym-2014062"></a>

## webrtc::ModuleRtpRtcpImpl::GetSendStreamDataCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 193 · prototype

```
void webrtc::ModuleRtpRtcpImpl::GetSendStreamDataCounters(StreamDataCounters * rtp_counters,StreamDataCounters * rtx_counters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014063"></a>

## webrtc::ModuleRtpRtcpImpl::GetLatestReportBlockData

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 201 · prototype

```
std::vector<ReportBlockData> webrtc::ModuleRtpRtcpImpl::GetLatestReportBlockData() const
```

Комментарий исходника

```
A snapshot of the most recent Report Block with additional data of
interest to statistics. Used to implement RTCRemoteInboundRtpStreamStats.
Within this list, the ReportBlockData::RTCPReportBlock::source_ssrc(),
which is the SSRC of the corresponding outbound RTP stream, is unique.
```

<a id="sym-2014064"></a>

## webrtc::ModuleRtpRtcpImpl::GetSenderReportStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 202 · prototype

```
absl::optional<SenderReportStats> webrtc::ModuleRtpRtcpImpl::GetSenderReportStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014065"></a>

## webrtc::ModuleRtpRtcpImpl::GetNonSenderRttStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 205 · prototype

```
absl::optional<NonSenderRttStats> webrtc::ModuleRtpRtcpImpl::GetNonSenderRttStats() const
```

Комментарий исходника

```
Round trip time statistics computed from the XR block contained in the last
report.
```

<a id="sym-2014066"></a>

## webrtc::ModuleRtpRtcpImpl::SetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 208 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetRemb(int64_t bitrate_bps,std::vector<uint32_t> ssrcs)
```

Комментарий исходника

```
(REMB) Receiver Estimated Max Bitrate.
```

<a id="sym-2014067"></a>

## webrtc::ModuleRtpRtcpImpl::UnsetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 209 · prototype

```
void webrtc::ModuleRtpRtcpImpl::UnsetRemb()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014068"></a>

## webrtc::ModuleRtpRtcpImpl::SetTmmbn

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 211 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetTmmbn(std::vector<rtcp::TmmbItem> bounding_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014069"></a>

## webrtc::ModuleRtpRtcpImpl::MaxRtpPacketSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 213 · prototype

```
size_t webrtc::ModuleRtpRtcpImpl::MaxRtpPacketSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014070"></a>

## webrtc::ModuleRtpRtcpImpl::SetMaxRtpPacketSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 215 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetMaxRtpPacketSize(size_t max_packet_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014071"></a>

## webrtc::ModuleRtpRtcpImpl::SendNACK

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 221 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl::SendNACK(const uint16_t * nack_list,uint16_t size)
```

Комментарий исходника

```
Send a Negative acknowledgment packet.
TODO(philipel): Deprecate SendNACK and use SendNack instead.
```

<a id="sym-2014072"></a>

## webrtc::ModuleRtpRtcpImpl::SendNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 223 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SendNack(const std::vector<uint16_t> & sequence_numbers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014073"></a>

## webrtc::ModuleRtpRtcpImpl::SetStorePacketsStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 227 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetStorePacketsStatus(bool enable,uint16_t number_to_store)
```

Комментарий исходника

```
Store the sent packets, needed to answer to a negative acknowledgment
requests.
```

<a id="sym-2014074"></a>

## webrtc::ModuleRtpRtcpImpl::SendCombinedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 229 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SendCombinedRtcpPacket(std::vector<std::unique_ptr<rtcp::RtcpPacket>> rtcp_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014075"></a>

## webrtc::ModuleRtpRtcpImpl::SendLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 233 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl::SendLossNotification(uint16_t last_decoded_seq_num,uint16_t last_received_seq_num,bool decodability_flag,bool buffering_allowed)
```

Комментарий исходника

```
Video part.
```

<a id="sym-2014076"></a>

## webrtc::ModuleRtpRtcpImpl::GetSendRates

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 238 · prototype

```
RtpSendRates webrtc::ModuleRtpRtcpImpl::GetSendRates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014077"></a>

## webrtc::ModuleRtpRtcpImpl::OnReceivedNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 240 · prototype

```
void webrtc::ModuleRtpRtcpImpl::OnReceivedNack(const std::vector<uint16_t> & nack_sequence_numbers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014078"></a>

## webrtc::ModuleRtpRtcpImpl::OnReceivedRtcpReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 242 · prototype

```
void webrtc::ModuleRtpRtcpImpl::OnReceivedRtcpReportBlocks(const ReportBlockList & report_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014079"></a>

## webrtc::ModuleRtpRtcpImpl::OnRequestSendReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 244 · prototype

```
void webrtc::ModuleRtpRtcpImpl::OnRequestSendReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014080"></a>

## webrtc::ModuleRtpRtcpImpl::SetVideoBitrateAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 246 · prototype

```
void webrtc::ModuleRtpRtcpImpl::SetVideoBitrateAllocation(const VideoBitrateAllocation & bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014081"></a>

## webrtc::ModuleRtpRtcpImpl::RtpSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 249 · prototype

```
RTPSender * webrtc::ModuleRtpRtcpImpl::RtpSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014082"></a>

## webrtc::ModuleRtpRtcpImpl::RtpSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 250 · prototype

```
const RTPSender * webrtc::ModuleRtpRtcpImpl::RtpSender() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014083"></a>

## webrtc::ModuleRtpRtcpImpl::UpdateRTCPReceiveInformationTimers

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 253 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::UpdateRTCPReceiveInformationTimers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014084"></a>

## webrtc::ModuleRtpRtcpImpl::rtp_sender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 255 · function

```
RTPSender * webrtc::ModuleRtpRtcpImpl::rtp_sender()
```

AST · строки 255–257

```
256 Возвращает rtp_sender_ ? &rtp_sender_->packet_generator : nullptr
```

<a id="sym-2014085"></a>

## webrtc::ModuleRtpRtcpImpl::rtp_sender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 258 · function

```
const RTPSender * webrtc::ModuleRtpRtcpImpl::rtp_sender() const
```

AST · строки 258–260

```
259 Возвращает rtp_sender_ ? &rtp_sender_->packet_generator : nullptr
```

<a id="sym-2014086"></a>

## webrtc::ModuleRtpRtcpImpl::rtcp_sender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 262 · function

```
RTCPSender * webrtc::ModuleRtpRtcpImpl::rtcp_sender()
```

Применяет унарный оператор & к rtcp_sender_ и возвращает результат.

AST · строки 262–262

```
262 Возвращает &rtcp_sender_
```

<a id="sym-2014087"></a>

## webrtc::ModuleRtpRtcpImpl::rtcp_sender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 263 · function

```
const RTCPSender * webrtc::ModuleRtpRtcpImpl::rtcp_sender() const
```

Применяет унарный оператор & к rtcp_sender_ и возвращает результат.

AST · строки 263–263

```
263 Возвращает &rtcp_sender_
```

<a id="sym-2014088"></a>

## webrtc::ModuleRtpRtcpImpl::rtcp_receiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 265 · function

```
RTCPReceiver * webrtc::ModuleRtpRtcpImpl::rtcp_receiver()
```

Применяет унарный оператор & к rtcp_receiver_ и возвращает результат.

AST · строки 265–265

```
265 Возвращает &rtcp_receiver_
```

<a id="sym-2014089"></a>

## webrtc::ModuleRtpRtcpImpl::rtcp_receiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 266 · function

```
const RTCPReceiver * webrtc::ModuleRtpRtcpImpl::rtcp_receiver() const
```

Применяет унарный оператор & к rtcp_receiver_ и возвращает результат.

AST · строки 266–266

```
266 Возвращает &rtcp_receiver_
```

<a id="sym-2014090"></a>

## webrtc::ModuleRtpRtcpImpl::SetMediaHasBeenSent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 268 · function

```
void webrtc::ModuleRtpRtcpImpl::SetMediaHasBeenSent(bool media_has_been_sent)
```

Передаёт управление rtp_sender_->packet_sender.SetMediaHasBeenSent с аргументами media_has_been_sent. Сам вызов записан как отдельная инструкция.

AST · строки 268–270

```
269 Вызывает rtp_sender_->packet_sender.SetMediaHasBeenSent(media_has_been_sent)
```

<a id="sym-2014091"></a>

## webrtc::ModuleRtpRtcpImpl::clock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 272 · function

```
Clock * webrtc::ModuleRtpRtcpImpl::clock() const
```

AST · строки 272–272

```
272 Возвращает clock_
```

<a id="sym-2014092"></a>

## webrtc::ModuleRtpRtcpImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 275 · prototype

```
webrtc::ModuleRtpRtcpImpl::FRIEND_TEST_ALL_PREFIXES(RtpRtcpImplTest,Rtt)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2014093"></a>

## webrtc::ModuleRtpRtcpImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 276 · prototype

```
webrtc::ModuleRtpRtcpImpl::FRIEND_TEST_ALL_PREFIXES(RtpRtcpImplTest,RttForReceiverOnly)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2014094"></a>

## webrtc::ModuleRtpRtcpImpl::RtpSenderContext::RtpSenderContext

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 279 · prototype

```
webrtc::ModuleRtpRtcpImpl::RtpSenderContext::RtpSenderContext(const RtpRtcpInterface::Configuration & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014095"></a>

## webrtc::ModuleRtpRtcpImpl::RtpSenderContext::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 284 · prototype

```
PacketSequencer sequencer_ webrtc::ModuleRtpRtcpImpl::RtpSenderContext::RTC_GUARDED_BY(sequencer_mutex)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014096"></a>

## webrtc::ModuleRtpRtcpImpl::set_rtt_ms

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 294 · prototype

```
void webrtc::ModuleRtpRtcpImpl::set_rtt_ms(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014097"></a>

## webrtc::ModuleRtpRtcpImpl::rtt_ms

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 295 · prototype

```
int64_t webrtc::ModuleRtpRtcpImpl::rtt_ms() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014098"></a>

## webrtc::ModuleRtpRtcpImpl::TimeToSendFullNackList

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 297 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::TimeToSendFullNackList(int64_t now) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014099"></a>

## webrtc::ModuleRtpRtcpImpl::StorePackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 300 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::StorePackets() const
```

Комментарий исходника

```
Returns true if the module is configured to store packets.
```

<a id="sym-2014100"></a>

## webrtc::ModuleRtpRtcpImpl::RtcpXrRrtrStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 303 · prototype

```
bool webrtc::ModuleRtpRtcpImpl::RtcpXrRrtrStatus() const
```

Комментарий исходника

```
Returns current Receiver Reference Time Report (RTTR) status.
```

<a id="sym-2014101"></a>

## webrtc::ModuleRtpRtcpImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl.h, строка 324 · prototype

```
int64_t rtt_ms_ webrtc::ModuleRtpRtcpImpl::RTC_GUARDED_BY(mutex_rtt_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014102"></a>

## webrtc::ModuleRtpRtcpImpl2::ModuleRtpRtcpImpl2

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 55 · prototype

```
webrtc::ModuleRtpRtcpImpl2::ModuleRtpRtcpImpl2(const RtpRtcpInterface::Configuration & configuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014103"></a>

## webrtc::ModuleRtpRtcpImpl2::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 63 · prototype

```
std::unique_ptr<ModuleRtpRtcpImpl2> webrtc::ModuleRtpRtcpImpl2::Create(const Configuration & configuration)
```

Комментарий исходника

```
This method is provided to easy with migrating away from the
RtpRtcp::Create factory method. Since this is an internal implementation
detail though, creating an instance of ModuleRtpRtcpImpl2 directly should
be fine.
```

<a id="sym-2014104"></a>

## webrtc::ModuleRtpRtcpImpl2::IncomingRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 69 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::IncomingRtcpPacket(const uint8_t * incoming_packet,size_t incoming_packet_length)
```

Комментарий исходника

```
Called when we receive an RTCP packet.
```

<a id="sym-2014105"></a>

## webrtc::ModuleRtpRtcpImpl2::SetRemoteSSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 72 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetRemoteSSRC(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014106"></a>

## webrtc::ModuleRtpRtcpImpl2::SetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 74 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetLocalSsrc(uint32_t local_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014107"></a>

## webrtc::ModuleRtpRtcpImpl2::RegisterSendPayloadFrequency

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 77 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::RegisterSendPayloadFrequency(int payload_type,int payload_frequency)
```

Комментарий исходника

```
Sender part.
```

<a id="sym-2014108"></a>

## webrtc::ModuleRtpRtcpImpl2::DeRegisterSendPayload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 80 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl2::DeRegisterSendPayload(int8_t payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014109"></a>

## webrtc::ModuleRtpRtcpImpl2::SetExtmapAllowMixed

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 82 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetExtmapAllowMixed(bool extmap_allow_mixed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014110"></a>

## webrtc::ModuleRtpRtcpImpl2::RegisterRtpHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 84 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::RegisterRtpHeaderExtension(absl::string_view uri,int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014111"></a>

## webrtc::ModuleRtpRtcpImpl2::DeregisterSendRtpHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 85 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::DeregisterSendRtpHeaderExtension(absl::string_view uri)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014112"></a>

## webrtc::ModuleRtpRtcpImpl2::SupportsPadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 87 · prototype

```
bool webrtc::ModuleRtpRtcpImpl2::SupportsPadding() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014113"></a>

## webrtc::ModuleRtpRtcpImpl2::SupportsRtxPayloadPadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 88 · prototype

```
bool webrtc::ModuleRtpRtcpImpl2::SupportsRtxPayloadPadding() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014114"></a>

## webrtc::ModuleRtpRtcpImpl2::StartTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 91 · prototype

```
uint32_t webrtc::ModuleRtpRtcpImpl2::StartTimestamp() const
```

Комментарий исходника

```
Get start timestamp.
```

<a id="sym-2014115"></a>

## webrtc::ModuleRtpRtcpImpl2::SetStartTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 94 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetStartTimestamp(uint32_t timestamp)
```

Комментарий исходника

```
Configure start timestamp, default is a random number.
```

<a id="sym-2014116"></a>

## webrtc::ModuleRtpRtcpImpl2::SequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 96 · prototype

```
uint16_t webrtc::ModuleRtpRtcpImpl2::SequenceNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014117"></a>

## webrtc::ModuleRtpRtcpImpl2::SetSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 99 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetSequenceNumber(uint16_t seq)
```

Комментарий исходника

```
Set SequenceNumber, default is a random number.
```

<a id="sym-2014118"></a>

## webrtc::ModuleRtpRtcpImpl2::SetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 101 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetRtpState(const RtpState & rtp_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014119"></a>

## webrtc::ModuleRtpRtcpImpl2::SetRtxState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 102 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetRtxState(const RtpState & rtp_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014120"></a>

## webrtc::ModuleRtpRtcpImpl2::GetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 103 · prototype

```
RtpState webrtc::ModuleRtpRtcpImpl2::GetRtpState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014121"></a>

## webrtc::ModuleRtpRtcpImpl2::GetRtxState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 104 · prototype

```
RtpState webrtc::ModuleRtpRtcpImpl2::GetRtxState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014122"></a>

## webrtc::ModuleRtpRtcpImpl2::SetNonSenderRttMeasurement

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 106 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetNonSenderRttMeasurement(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014123"></a>

## webrtc::ModuleRtpRtcpImpl2::SSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 108 · function

```
uint32_t webrtc::ModuleRtpRtcpImpl2::SSRC() const
```

Возвращает результат rtcp_sender_.SSRC без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает rtcp_sender_.SSRC()
```

<a id="sym-2014124"></a>

## webrtc::ModuleRtpRtcpImpl2::local_media_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 113 · prototype

```
uint32_t webrtc::ModuleRtpRtcpImpl2::local_media_ssrc() const
```

Комментарий исходника

```
Semantically identical to `SSRC()` but must be called on the packet
delivery thread/tq and returns the ssrc that maps to
RtpRtcpInterface::Configuration::local_media_ssrc.
```

<a id="sym-2014125"></a>

## webrtc::ModuleRtpRtcpImpl2::SetMid

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 115 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetMid(absl::string_view mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014126"></a>

## webrtc::ModuleRtpRtcpImpl2::SetCsrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 117 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetCsrcs(const std::vector<uint32_t> & csrcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014127"></a>

## webrtc::ModuleRtpRtcpImpl2::GetFeedbackState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 119 · prototype

```
RTCPSender::FeedbackState webrtc::ModuleRtpRtcpImpl2::GetFeedbackState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014128"></a>

## webrtc::ModuleRtpRtcpImpl2::SetRtxSendStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 121 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetRtxSendStatus(int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014129"></a>

## webrtc::ModuleRtpRtcpImpl2::RtxSendStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 122 · prototype

```
int webrtc::ModuleRtpRtcpImpl2::RtxSendStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014130"></a>

## webrtc::ModuleRtpRtcpImpl2::RtxSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 123 · prototype

```
absl::optional<uint32_t> webrtc::ModuleRtpRtcpImpl2::RtxSsrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014131"></a>

## webrtc::ModuleRtpRtcpImpl2::SetRtxSendPayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 125 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetRtxSendPayloadType(int payload_type,int associated_payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014132"></a>

## webrtc::ModuleRtpRtcpImpl2::FlexfecSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 128 · prototype

```
absl::optional<uint32_t> webrtc::ModuleRtpRtcpImpl2::FlexfecSsrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014133"></a>

## webrtc::ModuleRtpRtcpImpl2::SetSendingStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 131 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl2::SetSendingStatus(bool sending)
```

Комментарий исходника

```
Sends kRtcpByeCode when going from true to false.
```

<a id="sym-2014134"></a>

## webrtc::ModuleRtpRtcpImpl2::Sending

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 133 · prototype

```
bool webrtc::ModuleRtpRtcpImpl2::Sending() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014135"></a>

## webrtc::ModuleRtpRtcpImpl2::SetSendingMediaStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 136 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetSendingMediaStatus(bool sending)
```

Комментарий исходника

```
Drops or relays media packets.
```

<a id="sym-2014136"></a>

## webrtc::ModuleRtpRtcpImpl2::SendingMedia

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 138 · prototype

```
bool webrtc::ModuleRtpRtcpImpl2::SendingMedia() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014137"></a>

## webrtc::ModuleRtpRtcpImpl2::IsAudioConfigured

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 140 · prototype

```
bool webrtc::ModuleRtpRtcpImpl2::IsAudioConfigured() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014138"></a>

## webrtc::ModuleRtpRtcpImpl2::SetAsPartOfAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 142 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetAsPartOfAllocation(bool part_of_allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014139"></a>

## webrtc::ModuleRtpRtcpImpl2::OnSendingRtpFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 144 · prototype

```
bool webrtc::ModuleRtpRtcpImpl2::OnSendingRtpFrame(uint32_t timestamp,int64_t capture_time_ms,int payload_type,bool force_sender_report)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014140"></a>

## webrtc::ModuleRtpRtcpImpl2::TrySendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 149 · prototype

```
bool webrtc::ModuleRtpRtcpImpl2::TrySendPacket(RtpPacketToSend * packet,const PacedPacketInfo & pacing_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014141"></a>

## webrtc::ModuleRtpRtcpImpl2::SetFecProtectionParams

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 152 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetFecProtectionParams(const FecProtectionParams & delta_params,const FecProtectionParams & key_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014142"></a>

## webrtc::ModuleRtpRtcpImpl2::FetchFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 155 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::ModuleRtpRtcpImpl2::FetchFecPackets()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014143"></a>

## webrtc::ModuleRtpRtcpImpl2::OnAbortedRetransmissions

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 157 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::OnAbortedRetransmissions(rtc::ArrayView<const uint16_t> sequence_numbers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014144"></a>

## webrtc::ModuleRtpRtcpImpl2::OnPacketsAcknowledged

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 160 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::OnPacketsAcknowledged(rtc::ArrayView<const uint16_t> sequence_numbers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014145"></a>

## webrtc::ModuleRtpRtcpImpl2::GeneratePadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 163 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::ModuleRtpRtcpImpl2::GeneratePadding(size_t target_size_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014146"></a>

## webrtc::ModuleRtpRtcpImpl2::GetSentRtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 166 · prototype

```
std::vector<RtpSequenceNumberMap::Info> webrtc::ModuleRtpRtcpImpl2::GetSentRtpPacketInfos(rtc::ArrayView<const uint16_t> sequence_numbers) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014147"></a>

## webrtc::ModuleRtpRtcpImpl2::ExpectedPerPacketOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 169 · prototype

```
size_t webrtc::ModuleRtpRtcpImpl2::ExpectedPerPacketOverhead() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014148"></a>

## webrtc::ModuleRtpRtcpImpl2::OnPacketSendingThreadSwitched

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 171 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::OnPacketSendingThreadSwitched()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014149"></a>

## webrtc::ModuleRtpRtcpImpl2::RTCP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 176 · prototype

```
RtcpMode webrtc::ModuleRtpRtcpImpl2::RTCP() const
```

Комментарий исходника

```
Get RTCP status.
```

<a id="sym-2014150"></a>

## webrtc::ModuleRtpRtcpImpl2::SetRTCPStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 179 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetRTCPStatus(RtcpMode method)
```

Комментарий исходника

```
Configure RTCP status i.e on/off.
```

<a id="sym-2014151"></a>

## webrtc::ModuleRtpRtcpImpl2::SetCNAME

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 182 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl2::SetCNAME(absl::string_view c_name)
```

Комментарий исходника

```
Set RTCP CName.
```

<a id="sym-2014152"></a>

## webrtc::ModuleRtpRtcpImpl2::RemoteNTP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 185 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl2::RemoteNTP(uint32_t * received_ntp_secs,uint32_t * received_ntp_frac,uint32_t * rtcp_arrival_time_secs,uint32_t * rtcp_arrival_time_frac,uint32_t * rtcp_timestamp) const
```

Комментарий исходника

```
Get remote NTP.
```

<a id="sym-2014153"></a>

## webrtc::ModuleRtpRtcpImpl2::RTT

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 192 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl2::RTT(uint32_t remote_ssrc,int64_t * rtt,int64_t * avg_rtt,int64_t * min_rtt,int64_t * max_rtt) const
```

Комментарий исходника

```
Get RoundTripTime.
```

<a id="sym-2014154"></a>

## webrtc::ModuleRtpRtcpImpl2::ExpectedRetransmissionTimeMs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 198 · prototype

```
int64_t webrtc::ModuleRtpRtcpImpl2::ExpectedRetransmissionTimeMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014155"></a>

## webrtc::ModuleRtpRtcpImpl2::SendRTCP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 203 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl2::SendRTCP(RTCPPacketType rtcpPacketType)
```

Комментарий исходника

```
Force a send of an RTCP packet.
Normal SR and RR are triggered via the task queue that's current when this
object is created.
```

<a id="sym-2014156"></a>

## webrtc::ModuleRtpRtcpImpl2::GetSendStreamDataCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 205 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::GetSendStreamDataCounters(StreamDataCounters * rtp_counters,StreamDataCounters * rtx_counters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014157"></a>

## webrtc::ModuleRtpRtcpImpl2::GetLatestReportBlockData

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 213 · prototype

```
std::vector<ReportBlockData> webrtc::ModuleRtpRtcpImpl2::GetLatestReportBlockData() const
```

Комментарий исходника

```
A snapshot of the most recent Report Block with additional data of
interest to statistics. Used to implement RTCRemoteInboundRtpStreamStats.
Within this list, the ReportBlockData::RTCPReportBlock::source_ssrc(),
which is the SSRC of the corresponding outbound RTP stream, is unique.
```

<a id="sym-2014158"></a>

## webrtc::ModuleRtpRtcpImpl2::GetSenderReportStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 214 · prototype

```
absl::optional<SenderReportStats> webrtc::ModuleRtpRtcpImpl2::GetSenderReportStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014159"></a>

## webrtc::ModuleRtpRtcpImpl2::GetNonSenderRttStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 215 · prototype

```
absl::optional<NonSenderRttStats> webrtc::ModuleRtpRtcpImpl2::GetNonSenderRttStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014160"></a>

## webrtc::ModuleRtpRtcpImpl2::SetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 218 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetRemb(int64_t bitrate_bps,std::vector<uint32_t> ssrcs)
```

Комментарий исходника

```
(REMB) Receiver Estimated Max Bitrate.
```

<a id="sym-2014161"></a>

## webrtc::ModuleRtpRtcpImpl2::UnsetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 219 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::UnsetRemb()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014162"></a>

## webrtc::ModuleRtpRtcpImpl2::SetTmmbn

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 221 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetTmmbn(std::vector<rtcp::TmmbItem> bounding_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014163"></a>

## webrtc::ModuleRtpRtcpImpl2::MaxRtpPacketSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 223 · prototype

```
size_t webrtc::ModuleRtpRtcpImpl2::MaxRtpPacketSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014164"></a>

## webrtc::ModuleRtpRtcpImpl2::SetMaxRtpPacketSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 225 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetMaxRtpPacketSize(size_t max_packet_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014165"></a>

## webrtc::ModuleRtpRtcpImpl2::SendNACK

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 231 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl2::SendNACK(const uint16_t * nack_list,uint16_t size)
```

Комментарий исходника

```
Send a Negative acknowledgment packet.
TODO(philipel): Deprecate SendNACK and use SendNack instead.
```

<a id="sym-2014166"></a>

## webrtc::ModuleRtpRtcpImpl2::SendNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 233 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SendNack(const std::vector<uint16_t> & sequence_numbers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014167"></a>

## webrtc::ModuleRtpRtcpImpl2::SetStorePacketsStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 237 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetStorePacketsStatus(bool enable,uint16_t number_to_store)
```

Комментарий исходника

```
Store the sent packets, needed to answer to a negative acknowledgment
requests.
```

<a id="sym-2014168"></a>

## webrtc::ModuleRtpRtcpImpl2::SendCombinedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 239 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SendCombinedRtcpPacket(std::vector<std::unique_ptr<rtcp::RtcpPacket>> rtcp_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014169"></a>

## webrtc::ModuleRtpRtcpImpl2::SendLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 243 · prototype

```
int32_t webrtc::ModuleRtpRtcpImpl2::SendLossNotification(uint16_t last_decoded_seq_num,uint16_t last_received_seq_num,bool decodability_flag,bool buffering_allowed)
```

Комментарий исходника

```
Video part.
```

<a id="sym-2014170"></a>

## webrtc::ModuleRtpRtcpImpl2::GetSendRates

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 248 · prototype

```
RtpSendRates webrtc::ModuleRtpRtcpImpl2::GetSendRates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014171"></a>

## webrtc::ModuleRtpRtcpImpl2::OnReceivedNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 250 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::OnReceivedNack(const std::vector<uint16_t> & nack_sequence_numbers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014172"></a>

## webrtc::ModuleRtpRtcpImpl2::OnReceivedRtcpReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 252 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::OnReceivedRtcpReportBlocks(const ReportBlockList & report_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014173"></a>

## webrtc::ModuleRtpRtcpImpl2::OnRequestSendReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 254 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::OnRequestSendReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014174"></a>

## webrtc::ModuleRtpRtcpImpl2::SetVideoBitrateAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 256 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::SetVideoBitrateAllocation(const VideoBitrateAllocation & bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014175"></a>

## webrtc::ModuleRtpRtcpImpl2::RtpSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 259 · prototype

```
RTPSender * webrtc::ModuleRtpRtcpImpl2::RtpSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014176"></a>

## webrtc::ModuleRtpRtcpImpl2::RtpSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 260 · prototype

```
const RTPSender * webrtc::ModuleRtpRtcpImpl2::RtpSender() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014177"></a>

## webrtc::ModuleRtpRtcpImpl2::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 263 · prototype

```
webrtc::ModuleRtpRtcpImpl2::FRIEND_TEST_ALL_PREFIXES(RtpRtcpImpl2Test,Rtt)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2014178"></a>

## webrtc::ModuleRtpRtcpImpl2::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 264 · prototype

```
webrtc::ModuleRtpRtcpImpl2::FRIEND_TEST_ALL_PREFIXES(RtpRtcpImpl2Test,RttForReceiverOnly)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2014179"></a>

## webrtc::ModuleRtpRtcpImpl2::RtpSenderContext::RtpSenderContext

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 267 · prototype

```
webrtc::ModuleRtpRtcpImpl2::RtpSenderContext::RtpSenderContext(const RtpRtcpInterface::Configuration & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014180"></a>

## webrtc::ModuleRtpRtcpImpl2::RtpSenderContext::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 272 · prototype

```
PacketSequencer sequencer webrtc::ModuleRtpRtcpImpl2::RtpSenderContext::RTC_GUARDED_BY(sequencing_checker)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Handles sequence number assignment and padding timestamp generation.
```

<a id="sym-2014181"></a>

## webrtc::ModuleRtpRtcpImpl2::set_rtt_ms

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 282 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::set_rtt_ms(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014182"></a>

## webrtc::ModuleRtpRtcpImpl2::rtt_ms

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 283 · prototype

```
int64_t webrtc::ModuleRtpRtcpImpl2::rtt_ms() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014183"></a>

## webrtc::ModuleRtpRtcpImpl2::TimeToSendFullNackList

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 285 · prototype

```
bool webrtc::ModuleRtpRtcpImpl2::TimeToSendFullNackList(int64_t now) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014184"></a>

## webrtc::ModuleRtpRtcpImpl2::PeriodicUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 289 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::PeriodicUpdate()
```

Комментарий исходника

```
Called on a timer, once a second, on the worker_queue_, to update the RTT,
check if we need to send RTCP report, send TMMBR updates and fire events.
```

<a id="sym-2014185"></a>

## webrtc::ModuleRtpRtcpImpl2::StorePackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 292 · prototype

```
bool webrtc::ModuleRtpRtcpImpl2::StorePackets() const
```

Комментарий исходника

```
Returns true if the module is configured to store packets.
```

<a id="sym-2014186"></a>

## webrtc::ModuleRtpRtcpImpl2::MaybeSendRtcp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 295 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::MaybeSendRtcp()
```

Комментарий исходника

```
Used from RtcpSenderMediator to maybe send rtcp.
```

<a id="sym-2014187"></a>

## webrtc::ModuleRtpRtcpImpl2::ScheduleRtcpSendEvaluation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 299 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::ScheduleRtcpSendEvaluation(TimeDelta duration)
```

Комментарий исходника

```
Called when `rtcp_sender_` informs of the next RTCP instant. The method may
be called on various sequences, and is called under a RTCPSenderLock.
```

<a id="sym-2014188"></a>

## webrtc::ModuleRtpRtcpImpl2::MaybeSendRtcpAtOrAfterTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 304 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::MaybeSendRtcpAtOrAfterTimestamp(Timestamp execution_time)
```

Комментарий исходника

```
Helper method combating too early delayed calls from task queues.
TODO(bugs.webrtc.org/12889): Consider removing this function when the issue
is resolved.
```

<a id="sym-2014189"></a>

## webrtc::ModuleRtpRtcpImpl2::ScheduleMaybeSendRtcpAtOrAfterTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 308 · prototype

```
void webrtc::ModuleRtpRtcpImpl2::ScheduleMaybeSendRtcpAtOrAfterTimestamp(Timestamp execution_time,TimeDelta duration)
```

Комментарий исходника

```
Schedules a call to MaybeSendRtcpAtOrAfterTimestamp delayed by `duration`.
```

<a id="sym-2014190"></a>

## webrtc::ModuleRtpRtcpImpl2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 327 · prototype

```
RepeatingTaskHandle rtt_update_task_ webrtc::ModuleRtpRtcpImpl2::RTC_GUARDED_BY(worker_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014191"></a>

## webrtc::ModuleRtpRtcpImpl2::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_impl2.h, строка 331 · prototype

```
int64_t rtt_ms_ webrtc::ModuleRtpRtcpImpl2::RTC_GUARDED_BY(mutex_rtt_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014192"></a>

## webrtc::RtpRtcpInterface::Configuration::Configuration

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 46 · prototype

```
webrtc::RtpRtcpInterface::Configuration::Configuration()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014193"></a>

## webrtc::RtpRtcpInterface::Configuration::Configuration

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 47 · prototype

```
webrtc::RtpRtcpInterface::Configuration::Configuration(Configuration && rhs)
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014194"></a>

## webrtc::RtpRtcpInterface::Configuration::Configuration

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 49 · prototype

```
webrtc::RtpRtcpInterface::Configuration::Configuration(const Configuration &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014195"></a>

## webrtc::RtpRtcpInterface::Configuration::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 50 · prototype

```
Configuration & webrtc::RtpRtcpInterface::Configuration::operator =(const Configuration &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014196"></a>

## webrtc::RtpRtcpInterface::IncomingRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 189 · prototype

```
void webrtc::RtpRtcpInterface::IncomingRtcpPacket(const uint8_t * incoming_packet,size_t incoming_packet_length)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014197"></a>

## webrtc::RtpRtcpInterface::SetRemoteSSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 192 · prototype

```
void webrtc::RtpRtcpInterface::SetRemoteSSRC(uint32_t ssrc)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014198"></a>

## webrtc::RtpRtcpInterface::SetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 196 · prototype

```
void webrtc::RtpRtcpInterface::SetLocalSsrc(uint32_t ssrc)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014199"></a>

## webrtc::RtpRtcpInterface::SetMaxRtpPacketSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 203 · prototype

```
void webrtc::RtpRtcpInterface::SetMaxRtpPacketSize(size_t size)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014200"></a>

## webrtc::RtpRtcpInterface::MaxRtpPacketSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 207 · prototype

```
size_t webrtc::RtpRtcpInterface::MaxRtpPacketSize() const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014201"></a>

## webrtc::RtpRtcpInterface::RegisterSendPayloadFrequency

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 209 · prototype

```
void webrtc::RtpRtcpInterface::RegisterSendPayloadFrequency(int payload_type,int payload_frequency)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014202"></a>

## webrtc::RtpRtcpInterface::DeRegisterSendPayload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 215 · prototype

```
int32_t webrtc::RtpRtcpInterface::DeRegisterSendPayload(int8_t payload_type)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014203"></a>

## webrtc::RtpRtcpInterface::SetExtmapAllowMixed

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 217 · prototype

```
void webrtc::RtpRtcpInterface::SetExtmapAllowMixed(bool extmap_allow_mixed)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014204"></a>

## webrtc::RtpRtcpInterface::RegisterRtpHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 220 · prototype

```
void webrtc::RtpRtcpInterface::RegisterRtpHeaderExtension(absl::string_view uri,int id)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014205"></a>

## webrtc::RtpRtcpInterface::DeregisterSendRtpHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 222 · prototype

```
void webrtc::RtpRtcpInterface::DeregisterSendRtpHeaderExtension(absl::string_view uri)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014206"></a>

## webrtc::RtpRtcpInterface::SupportsPadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 226 · prototype

```
bool webrtc::RtpRtcpInterface::SupportsPadding() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014207"></a>

## webrtc::RtpRtcpInterface::SupportsRtxPayloadPadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 230 · prototype

```
bool webrtc::RtpRtcpInterface::SupportsRtxPayloadPadding() const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014208"></a>

## webrtc::RtpRtcpInterface::StartTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 233 · prototype

```
uint32_t webrtc::RtpRtcpInterface::StartTimestamp() const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014209"></a>

## webrtc::RtpRtcpInterface::SetStartTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 237 · prototype

```
void webrtc::RtpRtcpInterface::SetStartTimestamp(uint32_t timestamp)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014210"></a>

## webrtc::RtpRtcpInterface::SequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 240 · prototype

```
uint16_t webrtc::RtpRtcpInterface::SequenceNumber() const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014211"></a>

## webrtc::RtpRtcpInterface::SetSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 243 · prototype

```
void webrtc::RtpRtcpInterface::SetSequenceNumber(uint16_t seq)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014212"></a>

## webrtc::RtpRtcpInterface::SetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 245 · prototype

```
void webrtc::RtpRtcpInterface::SetRtpState(const RtpState & rtp_state)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014213"></a>

## webrtc::RtpRtcpInterface::SetRtxState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 246 · prototype

```
void webrtc::RtpRtcpInterface::SetRtxState(const RtpState & rtp_state)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014214"></a>

## webrtc::RtpRtcpInterface::GetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 247 · prototype

```
RtpState webrtc::RtpRtcpInterface::GetRtpState() const
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014215"></a>

## webrtc::RtpRtcpInterface::GetRtxState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 248 · prototype

```
RtpState webrtc::RtpRtcpInterface::GetRtxState() const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014216"></a>

## webrtc::RtpRtcpInterface::SetNonSenderRttMeasurement

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 251 · prototype

```
void webrtc::RtpRtcpInterface::SetNonSenderRttMeasurement(bool enabled)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014217"></a>

## webrtc::RtpRtcpInterface::SSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 254 · prototype

```
uint32_t webrtc::RtpRtcpInterface::SSRC() const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014218"></a>

## webrtc::RtpRtcpInterface::SetMid

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 259 · prototype

```
void webrtc::RtpRtcpInterface::SetMid(absl::string_view mid)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014219"></a>

## webrtc::RtpRtcpInterface::SetCsrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 263 · prototype

```
void webrtc::RtpRtcpInterface::SetCsrcs(const std::vector<uint32_t> & csrcs)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014220"></a>

## webrtc::RtpRtcpInterface::SetRtxSendStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 267 · prototype

```
void webrtc::RtpRtcpInterface::SetRtxSendStatus(int modes)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014221"></a>

## webrtc::RtpRtcpInterface::RtxSendStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 271 · prototype

```
int webrtc::RtpRtcpInterface::RtxSendStatus() const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014222"></a>

## webrtc::RtpRtcpInterface::RtxSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 274 · prototype

```
absl::optional<uint32_t> webrtc::RtpRtcpInterface::RtxSsrc() const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014223"></a>

## webrtc::RtpRtcpInterface::SetRtxSendPayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 278 · prototype

```
void webrtc::RtpRtcpInterface::SetRtxSendPayloadType(int payload_type,int associated_payload_type)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014224"></a>

## webrtc::RtpRtcpInterface::FlexfecSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 282 · prototype

```
absl::optional<uint32_t> webrtc::RtpRtcpInterface::FlexfecSsrc() const
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014225"></a>

## webrtc::RtpRtcpInterface::SetSendingStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 286 · prototype

```
int32_t webrtc::RtpRtcpInterface::SetSendingStatus(bool sending)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014226"></a>

## webrtc::RtpRtcpInterface::Sending

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 289 · prototype

```
bool webrtc::RtpRtcpInterface::Sending() const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014227"></a>

## webrtc::RtpRtcpInterface::SetSendingMediaStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 292 · prototype

```
void webrtc::RtpRtcpInterface::SetSendingMediaStatus(bool sending)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014228"></a>

## webrtc::RtpRtcpInterface::SendingMedia

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 295 · prototype

```
bool webrtc::RtpRtcpInterface::SendingMedia() const
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014229"></a>

## webrtc::RtpRtcpInterface::IsAudioConfigured

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 298 · prototype

```
bool webrtc::RtpRtcpInterface::IsAudioConfigured() const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014230"></a>

## webrtc::RtpRtcpInterface::SetAsPartOfAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 302 · prototype

```
void webrtc::RtpRtcpInterface::SetAsPartOfAllocation(bool part_of_allocation)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014231"></a>

## webrtc::RtpRtcpInterface::GetSendRates

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 305 · prototype

```
RtpSendRates webrtc::RtpRtcpInterface::GetSendRates() const
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014232"></a>

## webrtc::RtpRtcpInterface::RtpSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 307 · prototype

```
RTPSender * webrtc::RtpRtcpInterface::RtpSender()
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014233"></a>

## webrtc::RtpRtcpInterface::RtpSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 308 · prototype

```
const RTPSender * webrtc::RtpRtcpInterface::RtpSender() const
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014234"></a>

## webrtc::RtpRtcpInterface::OnSendingRtpFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 312 · prototype

```
bool webrtc::RtpRtcpInterface::OnSendingRtpFrame(uint32_t timestamp,int64_t capture_time_ms,int payload_type,bool force_sender_report)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014235"></a>

## webrtc::RtpRtcpInterface::TrySendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 320 · prototype

```
bool webrtc::RtpRtcpInterface::TrySendPacket(RtpPacketToSend * packet,const PacedPacketInfo & pacing_info)
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014236"></a>

## webrtc::RtpRtcpInterface::SetFecProtectionParams

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 325 · prototype

```
void webrtc::RtpRtcpInterface::SetFecProtectionParams(const FecProtectionParams & delta_params,const FecProtectionParams & key_params)
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014237"></a>

## webrtc::RtpRtcpInterface::FetchFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 332 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::RtpRtcpInterface::FetchFecPackets()
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014238"></a>

## webrtc::RtpRtcpInterface::OnAbortedRetransmissions

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 334 · prototype

```
void webrtc::RtpRtcpInterface::OnAbortedRetransmissions(rtc::ArrayView<const uint16_t> sequence_numbers)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014239"></a>

## webrtc::RtpRtcpInterface::OnPacketsAcknowledged

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 337 · prototype

```
void webrtc::RtpRtcpInterface::OnPacketsAcknowledged(rtc::ArrayView<const uint16_t> sequence_numbers)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014240"></a>

## webrtc::RtpRtcpInterface::GeneratePadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 340 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::RtpRtcpInterface::GeneratePadding(size_t target_size_bytes)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014241"></a>

## webrtc::RtpRtcpInterface::GetSentRtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 343 · prototype

```
std::vector<RtpSequenceNumberMap::Info> webrtc::RtpRtcpInterface::GetSentRtpPacketInfos(rtc::ArrayView<const uint16_t> sequence_numbers) const
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014242"></a>

## webrtc::RtpRtcpInterface::ExpectedPerPacketOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 351 · prototype

```
size_t webrtc::RtpRtcpInterface::ExpectedPerPacketOverhead() const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014243"></a>

## webrtc::RtpRtcpInterface::OnPacketSendingThreadSwitched

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 360 · prototype

```
void webrtc::RtpRtcpInterface::OnPacketSendingThreadSwitched()
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014244"></a>

## webrtc::RtpRtcpInterface::RTCP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 367 · prototype

```
RtcpMode webrtc::RtpRtcpInterface::RTCP() const
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014245"></a>

## webrtc::RtpRtcpInterface::SetRTCPStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 371 · prototype

```
void webrtc::RtpRtcpInterface::SetRTCPStatus(RtcpMode method)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014246"></a>

## webrtc::RtpRtcpInterface::SetCNAME

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 375 · prototype

```
int32_t webrtc::RtpRtcpInterface::SetCNAME(absl::string_view cname)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014247"></a>

## webrtc::RtpRtcpInterface::RemoteNTP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 379 · prototype

```
int32_t webrtc::RtpRtcpInterface::RemoteNTP(uint32_t * received_ntp_secs,uint32_t * received_ntp_frac,uint32_t * rtcp_arrival_time_secs,uint32_t * rtcp_arrival_time_frac,uint32_t * rtcp_timestamp) const
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014248"></a>

## webrtc::RtpRtcpInterface::RTT

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 387 · prototype

```
int32_t webrtc::RtpRtcpInterface::RTT(uint32_t remote_ssrc,int64_t * rtt,int64_t * avg_rtt,int64_t * min_rtt,int64_t * max_rtt) const
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014249"></a>

## webrtc::RtpRtcpInterface::ExpectedRetransmissionTimeMs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 394 · prototype

```
int64_t webrtc::RtpRtcpInterface::ExpectedRetransmissionTimeMs() const
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014250"></a>

## webrtc::RtpRtcpInterface::SendRTCP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 399 · prototype

```
int32_t webrtc::RtpRtcpInterface::SendRTCP(RTCPPacketType rtcp_packet_type)
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014251"></a>

## webrtc::RtpRtcpInterface::GetSendStreamDataCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 402 · prototype

```
void webrtc::RtpRtcpInterface::GetSendStreamDataCounters(StreamDataCounters * rtp_counters,StreamDataCounters * rtx_counters) const
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014252"></a>

## webrtc::RtpRtcpInterface::GetLatestReportBlockData

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 410 · prototype

```
std::vector<ReportBlockData> webrtc::RtpRtcpInterface::GetLatestReportBlockData() const
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014253"></a>

## webrtc::RtpRtcpInterface::GetSenderReportStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 412 · prototype

```
absl::optional<SenderReportStats> webrtc::RtpRtcpInterface::GetSenderReportStats() const
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014254"></a>

## webrtc::RtpRtcpInterface::GetNonSenderRttStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 414 · prototype

```
absl::optional<NonSenderRttStats> webrtc::RtpRtcpInterface::GetNonSenderRttStats() const
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014255"></a>

## webrtc::RtpRtcpInterface::SetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 418 · prototype

```
void webrtc::RtpRtcpInterface::SetRemb(int64_t bitrate_bps,std::vector<uint32_t> ssrcs)
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014256"></a>

## webrtc::RtpRtcpInterface::UnsetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 420 · prototype

```
void webrtc::RtpRtcpInterface::UnsetRemb()
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014257"></a>

## webrtc::RtpRtcpInterface::SendNACK

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 429 · prototype

```
int32_t webrtc::RtpRtcpInterface::SendNACK(const uint16_t * nack_list,uint16_t size)
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014258"></a>

## webrtc::RtpRtcpInterface::SendNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 434 · prototype

```
void webrtc::RtpRtcpInterface::SendNack(const std::vector<uint16_t> & sequence_numbers)
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014259"></a>

## webrtc::RtpRtcpInterface::SetStorePacketsStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 438 · prototype

```
void webrtc::RtpRtcpInterface::SetStorePacketsStatus(bool enable,uint16_t numberToStore)
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014260"></a>

## webrtc::RtpRtcpInterface::SetVideoBitrateAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 440 · prototype

```
void webrtc::RtpRtcpInterface::SetVideoBitrateAllocation(const VideoBitrateAllocation & bitrate)
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014261"></a>

## webrtc::RtpRtcpInterface::SendPictureLossIndication

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 449 · function

```
void webrtc::RtpRtcpInterface::SendPictureLossIndication()
```

Передаёт управление SendRTCP с аргументами kRtcpPli. Сам вызов записан как отдельная инструкция.

AST · строки 449–449

```
449 Вызывает SendRTCP(kRtcpPli)
```

<a id="sym-2014262"></a>

## webrtc::RtpRtcpInterface::SendFullIntraRequest

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 451 · function

```
void webrtc::RtpRtcpInterface::SendFullIntraRequest()
```

Передаёт управление SendRTCP с аргументами kRtcpFir. Сам вызов записан как отдельная инструкция.

AST · строки 451–451

```
451 Вызывает SendRTCP(kRtcpFir)
```

<a id="sym-2014263"></a>

## webrtc::RtpRtcpInterface::SendLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_rtcp_interface.h, строка 455 · prototype

```
int32_t webrtc::RtpRtcpInterface::SendLossNotification(uint16_t last_decoded_seq_num,uint16_t last_received_seq_num,bool decodability_flag,bool buffering_allowed)
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014264"></a>

## webrtc::RTPSender::RTPSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 46 · prototype

```
webrtc::RTPSender::RTPSender(const RtpRtcpInterface::Configuration & config,RtpPacketHistory * packet_history,RtpPacketSender * packet_sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014265"></a>

## webrtc::RTPSender::RTPSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 49 · prototype

```
webrtc::RTPSender::RTPSender(const RTPSender &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014266"></a>

## webrtc::RTPSender::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 50 · prototype

```
RTPSender & webrtc::RTPSender::operator =(const RTPSender &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014267"></a>

## webrtc::RTPSender::~RTPSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 52 · prototype

```
webrtc::RTPSender::~RTPSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014268"></a>

## webrtc::RTPSender::SetSendingMediaStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 54 · prototype

```
void webrtc::RTPSender::SetSendingMediaStatus(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014269"></a>

## webrtc::RTPSender::SendingMedia

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 55 · prototype

```
bool webrtc::RTPSender::SendingMedia() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014270"></a>

## webrtc::RTPSender::IsAudioConfigured

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 56 · prototype

```
bool webrtc::RTPSender::IsAudioConfigured() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014271"></a>

## webrtc::RTPSender::TimestampOffset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 58 · prototype

```
uint32_t webrtc::RTPSender::TimestampOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014272"></a>

## webrtc::RTPSender::SetTimestampOffset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 59 · prototype

```
void webrtc::RTPSender::SetTimestampOffset(uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014273"></a>

## webrtc::RTPSender::SetMid

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 61 · prototype

```
void webrtc::RTPSender::SetMid(absl::string_view mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014274"></a>

## webrtc::RTPSender::SequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 63 · prototype

```
uint16_t webrtc::RTPSender::SequenceNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014275"></a>

## webrtc::RTPSender::SetSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 64 · prototype

```
void webrtc::RTPSender::SetSequenceNumber(uint16_t seq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014276"></a>

## webrtc::RTPSender::SetCsrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 66 · prototype

```
void webrtc::RTPSender::SetCsrcs(const std::vector<uint32_t> & csrcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014277"></a>

## webrtc::RTPSender::SetMaxRtpPacketSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 69 · prototype

```
void webrtc::RTPSender::SetMaxRtpPacketSize(size_t max_packet_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014278"></a>

## webrtc::RTPSender::SetExtmapAllowMixed

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 72 · prototype

```
void webrtc::RTPSender::SetExtmapAllowMixed(bool extmap_allow_mixed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014279"></a>

## webrtc::RTPSender::RegisterRtpHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 76 · prototype

```
bool webrtc::RTPSender::RegisterRtpHeaderExtension(absl::string_view uri,int id)
```

Комментарий исходника

```
RTP header extension
```

<a id="sym-2014280"></a>

## webrtc::RTPSender::IsRtpHeaderExtensionRegistered

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 78 · prototype

```
bool webrtc::RTPSender::IsRtpHeaderExtensionRegistered(RTPExtensionType type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014281"></a>

## webrtc::RTPSender::DeregisterRtpHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 80 · prototype

```
void webrtc::RTPSender::DeregisterRtpHeaderExtension(absl::string_view uri)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014282"></a>

## webrtc::RTPSender::SupportsPadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 83 · prototype

```
bool webrtc::RTPSender::SupportsPadding() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014283"></a>

## webrtc::RTPSender::SupportsRtxPayloadPadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 84 · prototype

```
bool webrtc::RTPSender::SupportsRtxPayloadPadding() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014284"></a>

## webrtc::RTPSender::GeneratePadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 86 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::RTPSender::GeneratePadding(size_t target_size_bytes,bool media_has_been_sent,bool can_send_padding_on_media_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014285"></a>

## webrtc::RTPSender::OnReceivedNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 92 · prototype

```
void webrtc::RTPSender::OnReceivedNack(const std::vector<uint16_t> & nack_sequence_numbers,int64_t avg_rtt)
```

Комментарий исходника

```
NACK.
```

<a id="sym-2014286"></a>

## webrtc::RTPSender::ReSendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 95 · prototype

```
int32_t webrtc::RTPSender::ReSendPacket(uint16_t packet_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014287"></a>

## webrtc::RTPSender::OnReceivedAckOnSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 98 · prototype

```
void webrtc::RTPSender::OnReceivedAckOnSsrc(int64_t extended_highest_sequence_number)
```

Комментарий исходника

```
ACK.
```

<a id="sym-2014288"></a>

## webrtc::RTPSender::OnReceivedAckOnRtxSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 100 · prototype

```
void webrtc::RTPSender::OnReceivedAckOnRtxSsrc(int64_t extended_highest_sequence_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014289"></a>

## webrtc::RTPSender::SetRtxStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 104 · prototype

```
void webrtc::RTPSender::SetRtxStatus(int mode)
```

Комментарий исходника

```
RTX.
```

<a id="sym-2014290"></a>

## webrtc::RTPSender::RtxStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 105 · prototype

```
int webrtc::RTPSender::RtxStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014291"></a>

## webrtc::RTPSender::RtxSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 106 · function

```
absl::optional<uint32_t> webrtc::RTPSender::RtxSsrc() const
```

Границы Ctags · строки 106–108

```
107 Возвращает rtx_ssrc_
```

<a id="sym-2014292"></a>

## webrtc::RTPSender::SetRtxPayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 110 · prototype

```
void webrtc::RTPSender::SetRtxPayloadType(int payload_type,int associated_payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014293"></a>

## webrtc::RTPSender::FecExtensionSizes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 114 · prototype

```
rtc::ArrayView<const RtpExtensionSize> webrtc::RTPSender::FecExtensionSizes()
```

Комментарий исходника

```
Size info for header extensions used by FEC packets.
```

<a id="sym-2014294"></a>

## webrtc::RTPSender::VideoExtensionSizes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 118 · prototype

```
rtc::ArrayView<const RtpExtensionSize> webrtc::RTPSender::VideoExtensionSizes()
```

Комментарий исходника

```
Size info for header extensions used by video packets.
```

<a id="sym-2014295"></a>

## webrtc::RTPSender::AudioExtensionSizes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 122 · prototype

```
rtc::ArrayView<const RtpExtensionSize> webrtc::RTPSender::AudioExtensionSizes()
```

Комментарий исходника

```
Size info for header extensions used by audio packets.
```

<a id="sym-2014296"></a>

## webrtc::RTPSender::AllocatePacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 127 · prototype

```
std::unique_ptr<RtpPacketToSend> webrtc::RTPSender::AllocatePacket() const
```

Комментарий исходника

```
Create empty packet, fills ssrc, csrcs and reserve place for header
extensions RtpSender updates before sending.
```

<a id="sym-2014297"></a>

## webrtc::RTPSender::FecOrPaddingPacketMaxRtpHeaderLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 130 · prototype

```
size_t webrtc::RTPSender::FecOrPaddingPacketMaxRtpHeaderLength() const
```

Комментарий исходника

```
Maximum header overhead per fec/padding packet.
```

<a id="sym-2014298"></a>

## webrtc::RTPSender::ExpectedPerPacketOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 133 · prototype

```
size_t webrtc::RTPSender::ExpectedPerPacketOverhead() const
```

Комментарий исходника

```
Expected header overhead per media packet.
```

<a id="sym-2014299"></a>

## webrtc::RTPSender::MaxRtpPacketSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 135 · prototype

```
size_t webrtc::RTPSender::MaxRtpPacketSize() const
```

Комментарий исходника

```
Including RTP headers.
```

<a id="sym-2014300"></a>

## webrtc::RTPSender::SSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 137 · function

```
uint32_t webrtc::RTPSender::SSRC() const
```

Границы Ctags · строки 137–137

```
137 Возвращает ssrc_
```

<a id="sym-2014301"></a>

## webrtc::RTPSender::FlexfecSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 139 · function

```
absl::optional<uint32_t> webrtc::RTPSender::FlexfecSsrc() const
```

Границы Ctags · строки 139–141

```
140 Возвращает flexfec_ssrc_
```

<a id="sym-2014302"></a>

## webrtc::RTPSender::SendToNetwork

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 145 · prototype

```
bool webrtc::RTPSender::SendToNetwork(std::unique_ptr<RtpPacketToSend> packet)
```

Комментарий исходника

```
Sends packet to `transport_` or to the pacer, depending on configuration.
TODO(bugs.webrtc.org/XXX): Remove in favor of EnqueuePackets().
```

<a id="sym-2014303"></a>

## webrtc::RTPSender::EnqueuePackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 150 · prototype

```
void webrtc::RTPSender::EnqueuePackets(std::vector<std::unique_ptr<RtpPacketToSend>> packets)
```

Комментарий исходника

```
Pass a set of packets to RtpPacketSender instance, for paced or immediate
sending to the network.
```

<a id="sym-2014304"></a>

## webrtc::RTPSender::SetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 153 · prototype

```
void webrtc::RTPSender::SetRtpState(const RtpState & rtp_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014305"></a>

## webrtc::RTPSender::GetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 154 · prototype

```
RtpState webrtc::RTPSender::GetRtpState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014306"></a>

## webrtc::RTPSender::SetRtxRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 155 · prototype

```
void webrtc::RTPSender::SetRtxRtpState(const RtpState & rtp_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014307"></a>

## webrtc::RTPSender::GetRtxRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 157 · prototype

```
RtpState webrtc::RTPSender::GetRtxRtpState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014308"></a>

## webrtc::RTPSender::BuildRtxPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 160 · prototype

```
std::unique_ptr<RtpPacketToSend> webrtc::RTPSender::BuildRtxPacket(const RtpPacketToSend & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014309"></a>

## webrtc::RTPSender::IsFecPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 163 · prototype

```
bool webrtc::RTPSender::IsFecPacket(const RtpPacketToSend & packet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014310"></a>

## webrtc::RTPSender::UpdateHeaderSizes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 165 · prototype

```
void webrtc::RTPSender::UpdateHeaderSizes()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014311"></a>

## webrtc::RTPSender::UpdateLastPacketState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 167 · prototype

```
void webrtc::RTPSender::UpdateLastPacketState(const RtpPacketToSend & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014312"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 171 · prototype

```
Random random_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014313"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 184 · prototype

```
bool sending_media_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014314"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 187 · prototype

```
RtpHeaderExtensionMap rtp_header_extension_map_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014315"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 188 · prototype

```
size_t max_media_packet_header_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014316"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 189 · prototype

```
size_t max_padding_fec_packet_header_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014317"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 192 · prototype

```
uint32_t timestamp_offset_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
RTP variables
```

<a id="sym-2014318"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 196 · prototype

```
std::string mid_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
MID value to send in the MID header extension.
```

<a id="sym-2014319"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 201 · prototype

```
bool ssrc_has_acked_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Track if any ACK has been received on the SSRC and RTX SSRC to indicate
when to stop sending the MID and RID header extensions.
```

<a id="sym-2014320"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 202 · prototype

```
bool rtx_ssrc_has_acked_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014321"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 203 · prototype

```
std::vector<uint32_t> csrcs_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014322"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 204 · prototype

```
int rtx_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014323"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 206 · prototype

```
std::map<int8_t,int8_t> rtx_payload_type_map_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Mapping rtx_payload_type_map_[associated] = rtx.
```

<a id="sym-2014324"></a>

## webrtc::RTPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender.h, строка 207 · prototype

```
bool supports_bwe_extension_ webrtc::RTPSender::RTC_GUARDED_BY(send_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014325"></a>

## webrtc::RTPSenderAudio::RTPSenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 34 · prototype

```
webrtc::RTPSenderAudio::RTPSenderAudio(Clock * clock,RTPSender * rtp_sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014326"></a>

## webrtc::RTPSenderAudio::RTPSenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 36 · prototype

```
webrtc::RTPSenderAudio::RTPSenderAudio()
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014327"></a>

## webrtc::RTPSenderAudio::RTPSenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 37 · prototype

```
webrtc::RTPSenderAudio::RTPSenderAudio(const RTPSenderAudio &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014328"></a>

## webrtc::RTPSenderAudio::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 38 · prototype

```
RTPSenderAudio & webrtc::RTPSenderAudio::operator =(const RTPSenderAudio &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014329"></a>

## webrtc::RTPSenderAudio::~RTPSenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 40 · prototype

```
webrtc::RTPSenderAudio::~RTPSenderAudio()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014330"></a>

## webrtc::RTPSenderAudio::RegisterAudioPayload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 42 · prototype

```
int32_t webrtc::RTPSenderAudio::RegisterAudioPayload(absl::string_view payload_name,int8_t payload_type,uint32_t frequency,size_t channels,uint32_t rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014331"></a>

## webrtc::RTPSenderAudio::SendAudio

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 48 · prototype

```
bool webrtc::RTPSenderAudio::SendAudio(AudioFrameType frame_type,int8_t payload_type,uint32_t rtp_timestamp,const uint8_t * payload_data,size_t payload_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014332"></a>

## webrtc::RTPSenderAudio::SendAudio

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 56 · prototype

```
bool webrtc::RTPSenderAudio::SendAudio(AudioFrameType frame_type,int8_t payload_type,uint32_t rtp_timestamp,const uint8_t * payload_data,size_t payload_size,int64_t absolute_capture_timestamp_ms)
```

Комментарий исходника

```
`absolute_capture_timestamp_ms` and `Clock::CurrentTime`
should be using the same epoch.
```

<a id="sym-2014333"></a>

## webrtc::RTPSenderAudio::SetAudioLevel

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 66 · prototype

```
int32_t webrtc::RTPSenderAudio::SetAudioLevel(uint8_t level_dbov)
```

Комментарий исходника

```
Store the audio level in dBov for
header-extension-for-audio-level-indication.
Valid range is [0,127]. Actual value is negative.
```

<a id="sym-2014334"></a>

## webrtc::RTPSenderAudio::SendTelephoneEvent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 69 · prototype

```
int32_t webrtc::RTPSenderAudio::SendTelephoneEvent(uint8_t key,uint16_t time_ms,uint8_t level)
```

Комментарий исходника

```
Send a DTMF tone using RFC 2833 (4733)
```

<a id="sym-2014335"></a>

## webrtc::RTPSenderAudio::SendTelephoneEventPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 72 · prototype

```
bool webrtc::RTPSenderAudio::SendTelephoneEventPacket(bool ended,uint32_t dtmf_timestamp,uint16_t duration,bool marker_bit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014336"></a>

## webrtc::RTPSenderAudio::MarkerBit

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 78 · prototype

```
bool webrtc::RTPSenderAudio::MarkerBit(AudioFrameType frame_type,int8_t payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014337"></a>

## webrtc::RTPSenderAudio::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 89 · prototype

```
int8_t dtmf_payload_type_ webrtc::RTPSenderAudio::RTC_GUARDED_BY(send_audio_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014338"></a>

## webrtc::RTPSenderAudio::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 90 · prototype

```
uint32_t dtmf_payload_freq_ webrtc::RTPSenderAudio::RTC_GUARDED_BY(send_audio_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014339"></a>

## webrtc::RTPSenderAudio::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 99 · prototype

```
bool inband_vad_active_ webrtc::RTPSenderAudio::RTC_GUARDED_BY(send_audio_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
VAD detection, used for marker bit.
```

<a id="sym-2014340"></a>

## webrtc::RTPSenderAudio::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 100 · prototype

```
int8_t cngnb_payload_type_ webrtc::RTPSenderAudio::RTC_GUARDED_BY(send_audio_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014341"></a>

## webrtc::RTPSenderAudio::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 101 · prototype

```
int8_t cngwb_payload_type_ webrtc::RTPSenderAudio::RTC_GUARDED_BY(send_audio_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014342"></a>

## webrtc::RTPSenderAudio::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 102 · prototype

```
int8_t cngswb_payload_type_ webrtc::RTPSenderAudio::RTC_GUARDED_BY(send_audio_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014343"></a>

## webrtc::RTPSenderAudio::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 103 · prototype

```
int8_t cngfb_payload_type_ webrtc::RTPSenderAudio::RTC_GUARDED_BY(send_audio_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014344"></a>

## webrtc::RTPSenderAudio::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 104 · prototype

```
int8_t last_payload_type_ webrtc::RTPSenderAudio::RTC_GUARDED_BY(send_audio_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014345"></a>

## webrtc::RTPSenderAudio::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 108 · prototype

```
uint8_t audio_level_dbov_ webrtc::RTPSenderAudio::RTC_GUARDED_BY(send_audio_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Audio level indication.
(https://datatracker.ietf.org/doc/draft-lennox-avt-rtp-audio-level-exthdr/)
```

<a id="sym-2014346"></a>

## webrtc::RTPSenderAudio::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_audio.h, строка 112 · prototype

```
absl::optional<uint32_t> encoder_rtp_timestamp_frequency_ webrtc::RTPSenderAudio::RTC_GUARDED_BY(send_audio_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014347"></a>

## webrtc::RtpSenderEgress::NonPacedPacketSender::NonPacedPacketSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 47 · prototype

```
webrtc::RtpSenderEgress::NonPacedPacketSender::NonPacedPacketSender(RtpSenderEgress * sender,PacketSequencer * sequencer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014348"></a>

## webrtc::RtpSenderEgress::NonPacedPacketSender::~NonPacedPacketSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 48 · prototype

```
webrtc::RtpSenderEgress::NonPacedPacketSender::~NonPacedPacketSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014349"></a>

## webrtc::RtpSenderEgress::NonPacedPacketSender::EnqueuePackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 50 · prototype

```
void webrtc::RtpSenderEgress::NonPacedPacketSender::EnqueuePackets(std::vector<std::unique_ptr<RtpPacketToSend>> packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014350"></a>

## webrtc::RtpSenderEgress::NonPacedPacketSender::PrepareForSend

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 54 · prototype

```
void webrtc::RtpSenderEgress::NonPacedPacketSender::PrepareForSend(RtpPacketToSend * packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014351"></a>

## webrtc::RtpSenderEgress::RtpSenderEgress

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 60 · prototype

```
webrtc::RtpSenderEgress::RtpSenderEgress(const RtpRtcpInterface::Configuration & config,RtpPacketHistory * packet_history)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014352"></a>

## webrtc::RtpSenderEgress::~RtpSenderEgress

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 62 · prototype

```
webrtc::RtpSenderEgress::~RtpSenderEgress()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014353"></a>

## webrtc::RtpSenderEgress::SendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 64 · prototype

```
void webrtc::RtpSenderEgress::SendPacket(RtpPacketToSend * packet,const PacedPacketInfo & pacing_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014354"></a>

## webrtc::RtpSenderEgress::Ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 66 · function

```
uint32_t webrtc::RtpSenderEgress::Ssrc() const
```

AST · строки 66–66

```
66 Возвращает ssrc_
```

<a id="sym-2014355"></a>

## webrtc::RtpSenderEgress::RtxSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 67 · function

```
absl::optional<uint32_t> webrtc::RtpSenderEgress::RtxSsrc() const
```

AST · строки 67–67

```
67 Возвращает rtx_ssrc_
```

<a id="sym-2014356"></a>

## webrtc::RtpSenderEgress::FlexFecSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 68 · function

```
absl::optional<uint32_t> webrtc::RtpSenderEgress::FlexFecSsrc() const
```

AST · строки 68–68

```
68 Возвращает flexfec_ssrc_
```

<a id="sym-2014357"></a>

## webrtc::RtpSenderEgress::GetSendRates

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 70 · prototype

```
RtpSendRates webrtc::RtpSenderEgress::GetSendRates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014358"></a>

## webrtc::RtpSenderEgress::GetDataCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 71 · prototype

```
void webrtc::RtpSenderEgress::GetDataCounters(StreamDataCounters * rtp_stats,StreamDataCounters * rtx_stats) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014359"></a>

## webrtc::RtpSenderEgress::ForceIncludeSendPacketsInAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 75 · prototype

```
void webrtc::RtpSenderEgress::ForceIncludeSendPacketsInAllocation(bool part_of_allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014360"></a>

## webrtc::RtpSenderEgress::MediaHasBeenSent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 77 · prototype

```
bool webrtc::RtpSenderEgress::MediaHasBeenSent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014361"></a>

## webrtc::RtpSenderEgress::SetMediaHasBeenSent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 78 · prototype

```
void webrtc::RtpSenderEgress::SetMediaHasBeenSent(bool media_sent)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014362"></a>

## webrtc::RtpSenderEgress::SetTimestampOffset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 79 · prototype

```
void webrtc::RtpSenderEgress::SetTimestampOffset(uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014363"></a>

## webrtc::RtpSenderEgress::GetSentRtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 86 · prototype

```
std::vector<RtpSequenceNumberMap::Info> webrtc::RtpSenderEgress::GetSentRtpPacketInfos(rtc::ArrayView<const uint16_t> sequence_numbers) const
```

Комментарий исходника

```
For each sequence number in `sequence_number`, recall the last RTP packet
which bore it - its timestamp and whether it was the first and/or last
packet in that frame. If all of the given sequence numbers could be
recalled, return a vector with all of them (in corresponding order).
If any could not be recalled, return an empty vector.
```

<a id="sym-2014364"></a>

## webrtc::RtpSenderEgress::SetFecProtectionParameters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 90 · prototype

```
void webrtc::RtpSenderEgress::SetFecProtectionParameters(const FecProtectionParams & delta_params,const FecProtectionParams & key_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014365"></a>

## webrtc::RtpSenderEgress::FetchFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 92 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::RtpSenderEgress::FetchFecPackets()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014366"></a>

## webrtc::RtpSenderEgress::OnAbortedRetransmissions

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 95 · prototype

```
void webrtc::RtpSenderEgress::OnAbortedRetransmissions(rtc::ArrayView<const uint16_t> sequence_numbers)
```

Комментарий исходника

```
Clears pending status for these sequence numbers in the packet history.
```

<a id="sym-2014367"></a>

## webrtc::RtpSenderEgress::GetSendRatesLocked

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 104 · prototype

```
RtpSendRates webrtc::RtpSenderEgress::GetSendRatesLocked(int64_t now_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014368"></a>

## webrtc::RtpSenderEgress::HasCorrectSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 106 · prototype

```
bool webrtc::RtpSenderEgress::HasCorrectSsrc(const RtpPacketToSend & packet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014369"></a>

## webrtc::RtpSenderEgress::AddPacketToTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 107 · prototype

```
void webrtc::RtpSenderEgress::AddPacketToTransportFeedback(uint16_t packet_id,const RtpPacketToSend & packet,const PacedPacketInfo & pacing_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014370"></a>

## webrtc::RtpSenderEgress::UpdateDelayStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 110 · prototype

```
void webrtc::RtpSenderEgress::UpdateDelayStatistics(int64_t capture_time_ms,int64_t now_ms,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014371"></a>

## webrtc::RtpSenderEgress::RecomputeMaxSendDelay

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 113 · prototype

```
void webrtc::RtpSenderEgress::RecomputeMaxSendDelay()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014372"></a>

## webrtc::RtpSenderEgress::UpdateOnSendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 114 · prototype

```
void webrtc::RtpSenderEgress::UpdateOnSendPacket(int packet_id,int64_t capture_time_ms,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014373"></a>

## webrtc::RtpSenderEgress::SendPacketToNetwork

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 118 · prototype

```
bool webrtc::RtpSenderEgress::SendPacketToNetwork(const RtpPacketToSend & packet,const PacketOptions & options,const PacedPacketInfo & pacing_info)
```

Комментарий исходника

```
Sends packet on to `transport_`, leaving the RTP module.
```

<a id="sym-2014374"></a>

## webrtc::RtpSenderEgress::UpdateRtpStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 122 · prototype

```
void webrtc::RtpSenderEgress::UpdateRtpStats(int64_t now_ms,uint32_t packet_ssrc,RtpPacketMediaType packet_type,RtpPacketCounter counter,size_t packet_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014375"></a>

## webrtc::RtpSenderEgress::BweTestLoggingPlot

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 128 · prototype

```
void webrtc::RtpSenderEgress::BweTestLoggingPlot(int64_t now_ms,uint32_t packet_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014376"></a>

## webrtc::RtpSenderEgress::PeriodicUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 132 · prototype

```
void webrtc::RtpSenderEgress::PeriodicUpdate()
```

Комментарий исходника

```
Called on a timer, once a second, on the worker_queue_.
```

<a id="sym-2014377"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 149 · prototype

```
VideoFecGenerator * const fec_generator_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(pacer_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014378"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 150 · prototype

```
absl::optional<uint16_t> last_sent_seq_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(pacer_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014379"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 151 · prototype

```
absl::optional<uint16_t> last_sent_rtx_seq_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(pacer_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014380"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 160 · prototype

```
bool media_has_been_sent_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(pacer_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014381"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 161 · prototype

```
bool force_part_of_allocation_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014382"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 162 · prototype

```
uint32_t timestamp_offset_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(worker_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014383"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 164 · prototype

```
SendDelayMap send_delays_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014384"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 165 · prototype

```
SendDelayMap::const_iterator max_delay_it_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014385"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 167 · prototype

```
int64_t sum_delays_ms_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The sum of delays over a kSendSideDelayWindowMs sliding window.
```

<a id="sym-2014386"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 168 · prototype

```
StreamDataCounters rtp_stats_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014387"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 169 · prototype

```
StreamDataCounters rtx_rtp_stats_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014388"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 171 · prototype

```
std::vector<RateStatistics> send_rates_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
One element per value in RtpPacketMediaType, with index matching value.
```

<a id="sym-2014389"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 173 · prototype

```
absl::optional<std::pair<FecProtectionParams,FecProtectionParams>> pending_fec_params_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014390"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 180 · prototype

```
const std::unique_ptr<RtpSequenceNumberMap> rtp_sequence_number_map_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(worker_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014391"></a>

## webrtc::RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_egress.h, строка 181 · prototype

```
RepeatingTaskHandle update_task_ webrtc::RtpSenderEgress::RTC_GUARDED_BY(worker_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014392"></a>

## webrtc::RTPSenderVideo::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 67 · prototype

```
webrtc::RTPSenderVideo::Config::Config()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014393"></a>

## webrtc::RTPSenderVideo::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 68 · prototype

```
webrtc::RTPSenderVideo::Config::Config(const Config &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014394"></a>

## webrtc::RTPSenderVideo::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 69 · prototype

```
webrtc::RTPSenderVideo::Config::Config(Config &&)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014395"></a>

## webrtc::RTPSenderVideo::RTPSenderVideo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 88 · prototype

```
webrtc::RTPSenderVideo::RTPSenderVideo(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014396"></a>

## webrtc::RTPSenderVideo::~RTPSenderVideo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 90 · prototype

```
webrtc::RTPSenderVideo::~RTPSenderVideo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014397"></a>

## webrtc::RTPSenderVideo::SendVideo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 95 · prototype

```
bool webrtc::RTPSenderVideo::SendVideo(int payload_type,absl::optional<VideoCodecType> codec_type,uint32_t rtp_timestamp,int64_t capture_time_ms,rtc::ArrayView<const uint8_t> payload,RTPVideoHeader video_header,absl::optional<int64_t> expected_retransmission_time_ms)
```

Комментарий исходника

```
expected_retransmission_time_ms.has_value() -> retransmission allowed.
`capture_time_ms` and `clock::CurrentTime` should be using the same epoch.
Calls to this method are assumed to be externally serialized.
```

<a id="sym-2014398"></a>

## webrtc::RTPSenderVideo::SendEncodedImage

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 103 · prototype

```
bool webrtc::RTPSenderVideo::SendEncodedImage(int payload_type,absl::optional<VideoCodecType> codec_type,uint32_t rtp_timestamp,const EncodedImage & encoded_image,RTPVideoHeader video_header,absl::optional<int64_t> expected_retransmission_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014399"></a>

## webrtc::RTPSenderVideo::SetVideoStructure

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 116 · prototype

```
void webrtc::RTPSenderVideo::SetVideoStructure(const FrameDependencyStructure * video_structure)
```

Комментарий исходника

```
Configures video structures produced by encoder to send using the
dependency descriptor rtp header extension. Next call to SendVideo should
have video_header.frame_type == kVideoFrameKey.
All calls to SendVideo after this call must use video_header compatible
with the video_structure.
```

<a id="sym-2014400"></a>

## webrtc::RTPSenderVideo::SetVideoStructureAfterTransformation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 119 · prototype

```
void webrtc::RTPSenderVideo::SetVideoStructureAfterTransformation(const FrameDependencyStructure * video_structure)
```

Комментарий исходника

```
Should only be used by a RTPSenderVideoFrameTransformerDelegate and exists
to ensure correct syncronization.
```

<a id="sym-2014401"></a>

## webrtc::RTPSenderVideo::SetVideoLayersAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 127 · prototype

```
void webrtc::RTPSenderVideo::SetVideoLayersAllocation(VideoLayersAllocation allocation)
```

Комментарий исходника

```
Sets current active VideoLayersAllocation. The allocation will be sent
using the rtp video layers allocation extension. The allocation will be
sent in full on every key frame. The allocation will be sent once on a
none discardable delta frame per call to this method and will not contain
resolution and frame rate.
```

<a id="sym-2014402"></a>

## webrtc::RTPSenderVideo::SetVideoLayersAllocationAfterTransformation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 130 · prototype

```
void webrtc::RTPSenderVideo::SetVideoLayersAllocationAfterTransformation(VideoLayersAllocation allocation)
```

Комментарий исходника

```
Should only be used by a RTPSenderVideoFrameTransformerDelegate and exists
to ensure correct syncronization.
```

<a id="sym-2014403"></a>

## webrtc::RTPSenderVideo::PacketizationOverheadBps

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 138 · prototype

```
uint32_t webrtc::RTPSenderVideo::PacketizationOverheadBps() const
```

Комментарий исходника

```
Returns the current packetization overhead rate, in bps. Note that this is
the payload overhead, eg the VP8 payload headers, not the RTP headers
or extension/
TODO(sprang): Consider moving this to RtpSenderEgress so it's in the same
place as the other rate stats.
```

<a id="sym-2014404"></a>

## webrtc::RTPSenderVideo::GetTemporalId

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 141 · prototype

```
uint8_t webrtc::RTPSenderVideo::GetTemporalId(const RTPVideoHeader & header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014405"></a>

## webrtc::RTPSenderVideo::AllowRetransmission

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 142 · prototype

```
bool webrtc::RTPSenderVideo::AllowRetransmission(uint8_t temporal_id,int32_t retransmission_settings,int64_t expected_retransmission_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014406"></a>

## webrtc::RTPSenderVideo::TemporalLayerStats::TemporalLayerStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 148 · function

```
webrtc::RTPSenderVideo::TemporalLayerStats::TemporalLayerStats()
```

AST · строки 148–150

```
149 Инициализирует — : frame_rate_fp1000s(kTLRateWindowSizeMs, 1000 * 1000), last_frame_time_ms(0)
150 Пустое тело функции.
```

<a id="sym-2014407"></a>

## webrtc::RTPSenderVideo::SetVideoStructureInternal

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 164 · prototype

```
void webrtc::RTPSenderVideo::SetVideoStructureInternal(const FrameDependencyStructure * video_structure)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014408"></a>

## webrtc::RTPSenderVideo::SetVideoLayersAllocationInternal

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 166 · prototype

```
void webrtc::RTPSenderVideo::SetVideoLayersAllocationInternal(VideoLayersAllocation allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014409"></a>

## webrtc::RTPSenderVideo::AddRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 168 · prototype

```
void webrtc::RTPSenderVideo::AddRtpHeaderExtensions(const RTPVideoHeader & video_header,bool first_packet,bool last_packet,RtpPacketToSend * packet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014410"></a>

## webrtc::RTPSenderVideo::FecPacketOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 174 · prototype

```
size_t webrtc::RTPSenderVideo::FecPacketOverhead() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014411"></a>

## webrtc::RTPSenderVideo::LogAndSendToNetwork

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 176 · prototype

```
void webrtc::RTPSenderVideo::LogAndSendToNetwork(std::vector<std::unique_ptr<RtpPacketToSend>> packets,size_t unpacketized_payload_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014412"></a>

## webrtc::RTPSenderVideo::red_enabled

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 180 · function

```
bool webrtc::RTPSenderVideo::red_enabled() const
```

Возвращает результат red_payload_type_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает red_payload_type_.has_value()
```

<a id="sym-2014413"></a>

## webrtc::RTPSenderVideo::UpdateConditionalRetransmit

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 182 · prototype

```
bool webrtc::RTPSenderVideo::UpdateConditionalRetransmit(uint8_t temporal_id,int64_t expected_retransmission_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014414"></a>

## webrtc::RTPSenderVideo::MaybeUpdateCurrentPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 186 · prototype

```
void webrtc::RTPSenderVideo::MaybeUpdateCurrentPlayoutDelay(const RTPVideoHeader & header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014415"></a>

## webrtc::RTPSenderVideo::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 197 · prototype

```
VideoRotation last_rotation_ webrtc::RTPSenderVideo::RTC_GUARDED_BY(send_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014416"></a>

## webrtc::RTPSenderVideo::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 198 · prototype

```
absl::optional<ColorSpace> last_color_space_ webrtc::RTPSenderVideo::RTC_GUARDED_BY(send_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014417"></a>

## webrtc::RTPSenderVideo::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 199 · prototype

```
bool transmit_color_space_next_frame_ webrtc::RTPSenderVideo::RTC_GUARDED_BY(send_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014418"></a>

## webrtc::RTPSenderVideo::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 201 · prototype

```
std::unique_ptr<FrameDependencyStructure> video_structure_ webrtc::RTPSenderVideo::RTC_GUARDED_BY(send_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014419"></a>

## webrtc::RTPSenderVideo::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 203 · prototype

```
absl::optional<VideoLayersAllocation> allocation_ webrtc::RTPSenderVideo::RTC_GUARDED_BY(send_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014420"></a>

## webrtc::RTPSenderVideo::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 205 · prototype

```
SendVideoLayersAllocation send_allocation_ webrtc::RTPSenderVideo::RTC_GUARDED_BY(send_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Flag indicating if we should send `allocation_`.
```

<a id="sym-2014421"></a>

## webrtc::RTPSenderVideo::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 207 · prototype

```
absl::optional<VideoLayersAllocation> last_full_sent_allocation_ webrtc::RTPSenderVideo::RTC_GUARDED_BY(send_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014422"></a>

## webrtc::RTPSenderVideo::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 210 · prototype

```
VideoPlayoutDelay current_playout_delay_ webrtc::RTPSenderVideo::RTC_GUARDED_BY(send_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Current target playout delay.
```

<a id="sym-2014423"></a>

## webrtc::RTPSenderVideo::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 226 · prototype

```
RateStatistics packetization_overhead_bitrate_ webrtc::RTPSenderVideo::RTC_GUARDED_BY(stats_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014424"></a>

## webrtc::RTPSenderVideo::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video.h, строка 229 · prototype

```
std::map<int,TemporalLayerStats> frame_stats_by_temporal_layer_ webrtc::RTPSenderVideo::RTC_GUARDED_BY(stats_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014425"></a>

## webrtc::RTPSenderVideoFrameTransformerDelegate::RTPSenderVideoFrameTransformerDelegate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.h, строка 33 · prototype

```
webrtc::RTPSenderVideoFrameTransformerDelegate::RTPSenderVideoFrameTransformerDelegate(RTPSenderVideo * sender,rtc::scoped_refptr<FrameTransformerInterface> frame_transformer,uint32_t ssrc,TaskQueueFactory * send_transport_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014426"></a>

## webrtc::RTPSenderVideoFrameTransformerDelegate::Init

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.h, строка 39 · prototype

```
void webrtc::RTPSenderVideoFrameTransformerDelegate::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014427"></a>

## webrtc::RTPSenderVideoFrameTransformerDelegate::TransformFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.h, строка 42 · prototype

```
bool webrtc::RTPSenderVideoFrameTransformerDelegate::TransformFrame(int payload_type,absl::optional<VideoCodecType> codec_type,uint32_t rtp_timestamp,const EncodedImage & encoded_image,RTPVideoHeader video_header,absl::optional<int64_t> expected_retransmission_time_ms)
```

Комментарий исходника

```
Delegates the call to FrameTransformerInterface::TransformFrame.
```

<a id="sym-2014428"></a>

## webrtc::RTPSenderVideoFrameTransformerDelegate::OnTransformedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.h, строка 51 · prototype

```
void webrtc::RTPSenderVideoFrameTransformerDelegate::OnTransformedFrame(std::unique_ptr<TransformableFrameInterface> frame)
```

Комментарий исходника

```
Implements TransformedFrameCallback. Can be called on any thread. Posts
the transformed frame to be sent on the `encoder_queue_`.
```

<a id="sym-2014429"></a>

## webrtc::RTPSenderVideoFrameTransformerDelegate::SendVideo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.h, строка 55 · prototype

```
void webrtc::RTPSenderVideoFrameTransformerDelegate::SendVideo(std::unique_ptr<TransformableFrameInterface> frame) const
```

Комментарий исходника

```
Delegates the call to RTPSendVideo::SendVideo on the `encoder_queue_`.
```

<a id="sym-2014430"></a>

## webrtc::RTPSenderVideoFrameTransformerDelegate::SetVideoStructureUnderLock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.h, строка 60 · prototype

```
void webrtc::RTPSenderVideoFrameTransformerDelegate::SetVideoStructureUnderLock(const FrameDependencyStructure * video_structure)
```

Комментарий исходника

```
Delegates the call to RTPSendVideo::SetVideoStructureAfterTransformation
under `sender_lock_`.
```

<a id="sym-2014431"></a>

## webrtc::RTPSenderVideoFrameTransformerDelegate::SetVideoLayersAllocationUnderLock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.h, строка 66 · prototype

```
void webrtc::RTPSenderVideoFrameTransformerDelegate::SetVideoLayersAllocationUnderLock(VideoLayersAllocation allocation)
```

Комментарий исходника

```
Delegates the call to
RTPSendVideo::SetVideoLayersAllocationAfterTransformation under
`sender_lock_`.
```

<a id="sym-2014432"></a>

## webrtc::RTPSenderVideoFrameTransformerDelegate::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.h, строка 71 · prototype

```
void webrtc::RTPSenderVideoFrameTransformerDelegate::Reset()
```

Комментарий исходника

```
Unregisters and releases the `frame_transformer_` reference, and resets
`sender_` under lock. Called from RTPSenderVideo destructor to prevent the
`sender_` to dangle.
```

<a id="sym-2014433"></a>

## webrtc::RTPSenderVideoFrameTransformerDelegate::~RTPSenderVideoFrameTransformerDelegate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.h, строка 74 · prototype

```
webrtc::RTPSenderVideoFrameTransformerDelegate::~RTPSenderVideoFrameTransformerDelegate()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014434"></a>

## webrtc::RTPSenderVideoFrameTransformerDelegate::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.h, строка 78 · prototype

```
RTPSenderVideo * sender_ webrtc::RTPSenderVideoFrameTransformerDelegate::RTC_GUARDED_BY(sender_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014435"></a>

## webrtc::RtpSequenceNumberMap::Info::Info

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 37 · function

```
webrtc::RtpSequenceNumberMap::Info::Info(uint32_t timestamp,bool is_first,bool is_last)
```

AST · строки 37–38

```
38 Инициализирует — : timestamp(timestamp), is_first(is_first), is_last(is_last)
38 Пустое тело функции.
```

<a id="sym-2014436"></a>

## webrtc::RtpSequenceNumberMap::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 40 · function

```
bool webrtc::RtpSequenceNumberMap::operator ==(const Info & lhs,const Info & rhs)
```

AST · строки 40–43

```
41 Возвращает lhs.timestamp == rhs.timestamp && lhs.is_first == rhs.is_first && lhs.is_last == rhs.is_last
```

<a id="sym-2014437"></a>

## webrtc::RtpSequenceNumberMap::RtpSequenceNumberMap

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 50 · prototype

```
webrtc::RtpSequenceNumberMap::RtpSequenceNumberMap(size_t max_entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014438"></a>

## webrtc::RtpSequenceNumberMap::RtpSequenceNumberMap

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 51 · prototype

```
webrtc::RtpSequenceNumberMap::RtpSequenceNumberMap(const RtpSequenceNumberMap & other)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014439"></a>

## webrtc::RtpSequenceNumberMap::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 52 · prototype

```
RtpSequenceNumberMap & webrtc::RtpSequenceNumberMap::operator =(const RtpSequenceNumberMap & other)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014440"></a>

## webrtc::RtpSequenceNumberMap::~RtpSequenceNumberMap

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 53 · prototype

```
webrtc::RtpSequenceNumberMap::~RtpSequenceNumberMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014441"></a>

## webrtc::RtpSequenceNumberMap::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 55 · prototype

```
void webrtc::RtpSequenceNumberMap::InsertPacket(uint16_t sequence_number,Info info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014442"></a>

## webrtc::RtpSequenceNumberMap::InsertFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 56 · prototype

```
void webrtc::RtpSequenceNumberMap::InsertFrame(uint16_t first_sequence_number,size_t packet_count,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014443"></a>

## webrtc::RtpSequenceNumberMap::Get

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 60 · prototype

```
absl::optional<Info> webrtc::RtpSequenceNumberMap::Get(uint16_t sequence_number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014444"></a>

## webrtc::RtpSequenceNumberMap::AssociationCountForTesting

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 62 · prototype

```
size_t webrtc::RtpSequenceNumberMap::AssociationCountForTesting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014445"></a>

## webrtc::RtpSequenceNumberMap::Association::Association

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 66 · function

```
webrtc::RtpSequenceNumberMap::Association::Association(uint16_t sequence_number)
```

AST · строки 66–67

```
67 Инициализирует — : Association(sequence_number, Info(0, false, false))
67 Пустое тело функции.
```

<a id="sym-2014446"></a>

## webrtc::RtpSequenceNumberMap::Association::Association

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_sequence_number_map.h, строка 69 · function

```
webrtc::RtpSequenceNumberMap::Association::Association(uint16_t sequence_number,Info info)
```

AST · строки 69–70

```
70 Инициализирует — : sequence_number(sequence_number), info(info)
70 Пустое тело функции.
```

<a id="sym-2014447"></a>

## webrtc::IsRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_util.h, строка 20 · prototype

```
bool webrtc::IsRtcpPacket(rtc::ArrayView<const uint8_t> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014448"></a>

## webrtc::IsRtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_util.h, строка 21 · prototype

```
bool webrtc::IsRtpPacket(rtc::ArrayView<const uint8_t> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014449"></a>

## webrtc::ParseRtpPayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_util.h, строка 25 · prototype

```
int webrtc::ParseRtpPayloadType(rtc::ArrayView<const uint8_t> rtp_packet)
```

Комментарий исходника

```
Returns base rtp header fields of the rtp packet.
Behaviour is undefined when `!IsRtpPacket(rtp_packet)`.
```

<a id="sym-2014450"></a>

## webrtc::ParseRtpSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_util.h, строка 26 · prototype

```
uint16_t webrtc::ParseRtpSequenceNumber(rtc::ArrayView<const uint8_t> rtp_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014451"></a>

## webrtc::ParseRtpSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_util.h, строка 27 · prototype

```
uint32_t webrtc::ParseRtpSsrc(rtc::ArrayView<const uint8_t> rtp_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014452"></a>

## webrtc::RTPVideoHeader::GenericDescriptorInfo::GenericDescriptorInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_video_header.h, строка 47 · prototype

```
webrtc::RTPVideoHeader::GenericDescriptorInfo::GenericDescriptorInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014453"></a>

## webrtc::RTPVideoHeader::GenericDescriptorInfo::GenericDescriptorInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_video_header.h, строка 48 · prototype

```
webrtc::RTPVideoHeader::GenericDescriptorInfo::GenericDescriptorInfo(const GenericDescriptorInfo & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014454"></a>

## webrtc::RTPVideoHeader::GenericDescriptorInfo::~GenericDescriptorInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_video_header.h, строка 49 · prototype

```
webrtc::RTPVideoHeader::GenericDescriptorInfo::~GenericDescriptorInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014455"></a>

## webrtc::RTPVideoHeader::RTPVideoHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_video_header.h, строка 60 · prototype

```
webrtc::RTPVideoHeader::RTPVideoHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014456"></a>

## webrtc::RTPVideoHeader::RTPVideoHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_video_header.h, строка 61 · prototype

```
webrtc::RTPVideoHeader::RTPVideoHeader(const RTPVideoHeader & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014457"></a>

## webrtc::RTPVideoHeader::~RTPVideoHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_video_header.h, строка 63 · prototype

```
webrtc::RTPVideoHeader::~RTPVideoHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014458"></a>

## webrtc::RtpVideoLayersAllocationExtension::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_video_layers_allocation_extension.h, строка 27 · function

```
absl::string_view webrtc::RtpVideoLayersAllocationExtension::Uri()
```

AST · строки 27–29

```
28 Возвращает RtpExtension::kVideoLayersAllocationUri
```

<a id="sym-2014459"></a>

## webrtc::RtpVideoLayersAllocationExtension::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_video_layers_allocation_extension.h, строка 31 · prototype

```
bool webrtc::RtpVideoLayersAllocationExtension::Parse(rtc::ArrayView<const uint8_t> data,VideoLayersAllocation * allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014460"></a>

## webrtc::RtpVideoLayersAllocationExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_video_layers_allocation_extension.h, строка 33 · prototype

```
size_t webrtc::RtpVideoLayersAllocationExtension::ValueSize(const VideoLayersAllocation & allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014461"></a>

## webrtc::RtpVideoLayersAllocationExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_video_layers_allocation_extension.h, строка 34 · prototype

```
bool webrtc::RtpVideoLayersAllocationExtension::Write(rtc::ArrayView<uint8_t> data,const VideoLayersAllocation & allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014462"></a>

## webrtc::SourceTracker::SourceTracker

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 41 · prototype

```
webrtc::SourceTracker::SourceTracker(Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014463"></a>

## webrtc::SourceTracker::SourceTracker

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 43 · prototype

```
webrtc::SourceTracker::SourceTracker(const SourceTracker & other)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014464"></a>

## webrtc::SourceTracker::SourceTracker

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 44 · prototype

```
webrtc::SourceTracker::SourceTracker(SourceTracker && other)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014465"></a>

## webrtc::SourceTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 45 · prototype

```
SourceTracker & webrtc::SourceTracker::operator =(const SourceTracker & other)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014466"></a>

## webrtc::SourceTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 46 · prototype

```
SourceTracker & webrtc::SourceTracker::operator =(SourceTracker && other)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014467"></a>

## webrtc::SourceTracker::OnFrameDelivered

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 50 · prototype

```
void webrtc::SourceTracker::OnFrameDelivered(const RtpPacketInfos & packet_infos)
```

Комментарий исходника

```
Updates the source entries when a frame is delivered to the
RTCRtpReceiver's MediaStreamTrack.
```

<a id="sym-2014468"></a>

## webrtc::SourceTracker::GetSources

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 55 · prototype

```
std::vector<RtpSource> webrtc::SourceTracker::GetSources() const
```

Комментарий исходника

```
Returns an `RtpSource` for each unique SSRC and CSRC identifier updated in
the last `kTimeoutMs` milliseconds. Entries appear in reverse chronological
order (i.e. with the most recently updated entries appearing first).
```

<a id="sym-2014469"></a>

## webrtc::SourceTracker::SourceKey::SourceKey

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 59 · function

```
webrtc::SourceTracker::SourceKey::SourceKey(RtpSourceType source_type,uint32_t source)
```

AST · строки 59–60

```
60 Инициализирует — : source_type(source_type), source(source)
60 Пустое тело функции.
```

<a id="sym-2014470"></a>

## webrtc::SourceTracker::SourceKeyComparator::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 70 · function

```
bool webrtc::SourceTracker::SourceKeyComparator::operator ()(const SourceKey & lhs,const SourceKey & rhs) const
```

AST · строки 70–72

```
71 Возвращает (lhs.source_type == rhs.source_type) && (lhs.source == rhs.source)
```

<a id="sym-2014471"></a>

## webrtc::SourceTracker::SourceKeyHasher::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 76 · function

```
size_t webrtc::SourceTracker::SourceKeyHasher::operator ()(const SourceKey & value) const
```

AST · строки 76–79

```
77 Возвращает static_cast<size_t>(value.source_type) + static_cast<size_t>(value.source) * 11076425802534262905ULL
```

<a id="sym-2014472"></a>

## webrtc::SourceTracker::UpdateEntry

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 119 · prototype

```
SourceEntry & webrtc::SourceTracker::UpdateEntry(const SourceKey & key)
```

Комментарий исходника

```
Updates an entry by creating it (if it didn't previously exist) and moving
it to the front of the list. Returns a reference to the entry.
```

<a id="sym-2014473"></a>

## webrtc::SourceTracker::PruneEntries

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 124 · prototype

```
void webrtc::SourceTracker::PruneEntries(int64_t now_ms) const
```

Комментарий исходника

```
Removes entries that have timed out. Marked as "const" so that we can do
pruning in getters.
```

<a id="sym-2014474"></a>

## webrtc::SourceTracker::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 132 · prototype

```
SourceList list_ webrtc::SourceTracker::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Entries are stored in reverse chronological order (i.e. with the most
recently updated entries appearing first). Mutability is needed for timeout
pruning in const functions.
```

<a id="sym-2014475"></a>

## webrtc::SourceTracker::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/source_tracker.h, строка 133 · prototype

```
SourceMap map_ webrtc::SourceTracker::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014476"></a>

## webrtc::CompactNtp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/time_util.h, строка 30 · function

```
uint32_t webrtc::CompactNtp(NtpTime ntp)
```

AST · строки 30–32

```
31 Возвращает (ntp.seconds() << 16) | (ntp.fractions() >> 16)
```

<a id="sym-2014477"></a>

## webrtc::SaturatedToCompactNtp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/time_util.h, строка 36 · prototype

```
uint32_t webrtc::SaturatedToCompactNtp(TimeDelta delta)
```

Комментарий исходника

```
Converts interval to compact ntp (1/2^16 seconds) resolution.
Negative values converted to 0, Overlarge values converted to max uint32_t.
```

<a id="sym-2014478"></a>

## webrtc::ToNtpUnits

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/time_util.h, строка 40 · function

```
int64_t webrtc::ToNtpUnits(TimeDelta delta)
```

AST · строки 40–47

```
45 Возвращает (rtc::saturated_cast<int32_t>(delta.us()) * (int64_t{1} << 32)) / 1'000'000
```

<a id="sym-2014479"></a>

## webrtc::CompactNtpRttToTimeDelta

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/time_util.h, строка 53 · prototype

```
TimeDelta webrtc::CompactNtpRttToTimeDelta(uint32_t compact_ntp_interval)
```

Комментарий исходника

```
Converts interval from compact ntp (1/2^16 seconds) resolution to TimeDelta.
This interval can be up to ~9.1 hours (2^15 seconds).
Values close to 2^16 seconds are considered negative and are converted to
minimum value of 1ms.
```

<a id="sym-2014480"></a>

## webrtc::TMMBRHelp::FindBoundingSet

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/tmmbr_help.h, строка 24 · prototype

```
std::vector<rtcp::TmmbItem> webrtc::TMMBRHelp::FindBoundingSet(std::vector<rtcp::TmmbItem> candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014481"></a>

## webrtc::TMMBRHelp::IsOwner

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/tmmbr_help.h, строка 27 · prototype

```
bool webrtc::TMMBRHelp::IsOwner(const std::vector<rtcp::TmmbItem> & bounding,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014482"></a>

## webrtc::TMMBRHelp::CalcMinBitrateBps

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/tmmbr_help.h, строка 30 · prototype

```
uint64_t webrtc::TMMBRHelp::CalcMinBitrateBps(const std::vector<rtcp::TmmbItem> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014483"></a>

## webrtc::UlpfecGenerator::UlpfecGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 36 · prototype

```
webrtc::UlpfecGenerator::UlpfecGenerator(int red_payload_type,int ulpfec_payload_type,Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014484"></a>

## webrtc::UlpfecGenerator::~UlpfecGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 37 · prototype

```
webrtc::UlpfecGenerator::~UlpfecGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014485"></a>

## webrtc::UlpfecGenerator::GetFecType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 39 · function

```
FecType webrtc::UlpfecGenerator::GetFecType() const
```

AST · строки 39–41

```
40 Возвращает VideoFecGenerator::FecType::kUlpFec
```

<a id="sym-2014486"></a>

## webrtc::UlpfecGenerator::FecSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 42 · function

```
absl::optional<uint32_t> webrtc::UlpfecGenerator::FecSsrc()
```

AST · строки 42–42

```
42 Возвращает absl::nullopt
```

<a id="sym-2014487"></a>

## webrtc::UlpfecGenerator::SetProtectionParameters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 44 · prototype

```
void webrtc::UlpfecGenerator::SetProtectionParameters(const FecProtectionParams & delta_params,const FecProtectionParams & key_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014488"></a>

## webrtc::UlpfecGenerator::AddPacketAndGenerateFec

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 50 · prototype

```
void webrtc::UlpfecGenerator::AddPacketAndGenerateFec(const RtpPacketToSend & packet)
```

Комментарий исходника

```
Adds a media packet to the internal buffer. When enough media packets
have been added, the FEC packets are generated and stored internally.
These FEC packets are then obtained by calling GetFecPacketsAsRed().
```

<a id="sym-2014489"></a>

## webrtc::UlpfecGenerator::MaxPacketOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 53 · prototype

```
size_t webrtc::UlpfecGenerator::MaxPacketOverhead() const
```

Комментарий исходника

```
Returns the overhead, per packet, for FEC (and possibly RED).
```

<a id="sym-2014490"></a>

## webrtc::UlpfecGenerator::GetFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 55 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::UlpfecGenerator::GetFecPackets()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014491"></a>

## webrtc::UlpfecGenerator::CurrentFecRate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 58 · prototype

```
DataRate webrtc::UlpfecGenerator::CurrentFecRate() const
```

Комментарий исходника

```
Current rate of FEC packets generated, including all RTP-level headers.
```

<a id="sym-2014492"></a>

## webrtc::UlpfecGenerator::GetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 60 · function

```
absl::optional<RtpState> webrtc::UlpfecGenerator::GetRtpState()
```

AST · строки 60–60

```
60 Возвращает absl::nullopt
```

<a id="sym-2014493"></a>

## webrtc::UlpfecGenerator::CurrentParams

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 63 · prototype

```
const FecProtectionParams & webrtc::UlpfecGenerator::CurrentParams() const
```

Комментарий исходника

```
Currently used protection params.
```

<a id="sym-2014494"></a>

## webrtc::UlpfecGenerator::Params::Params

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 67 · prototype

```
webrtc::UlpfecGenerator::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014495"></a>

## webrtc::UlpfecGenerator::Params::Params

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 68 · prototype

```
webrtc::UlpfecGenerator::Params::Params(FecProtectionParams delta_params,FecProtectionParams keyframe_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014496"></a>

## webrtc::UlpfecGenerator::UlpfecGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 75 · prototype

```
webrtc::UlpfecGenerator::UlpfecGenerator(std::unique_ptr<ForwardErrorCorrection> fec,Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014497"></a>

## webrtc::UlpfecGenerator::Overhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 81 · prototype

```
int webrtc::UlpfecGenerator::Overhead() const
```

Комментарий исходника

```
Overhead is defined as relative to the number of media packets, and not
relative to total number of packets. This definition is inherited from the
protection factor produced by video_coding module and how the FEC
generation is implemented.
```

<a id="sym-2014498"></a>

## webrtc::UlpfecGenerator::ExcessOverheadBelowMax

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 88 · prototype

```
bool webrtc::UlpfecGenerator::ExcessOverheadBelowMax() const
```

Комментарий исходника

```
Returns true if the excess overhead (actual - target) for the FEC is below
the amount `kMaxExcessOverhead`. This effects the lower protection level
cases and low number of media packets/frame. The target overhead is given
by `params_.fec_rate`, and is only achievable in the limit of large number
of media packets.
```

<a id="sym-2014499"></a>

## webrtc::UlpfecGenerator::MinimumMediaPacketsReached

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 94 · prototype

```
bool webrtc::UlpfecGenerator::MinimumMediaPacketsReached() const
```

Комментарий исходника

```
Returns true if the number of added media packets is at least
`min_num_media_packets_`. This condition tries to capture the effect
that, for the same amount of protection/overhead, longer codes
(e.g. (2k,2m) vs (k,m)) are generally more effective at recovering losses.
```

<a id="sym-2014500"></a>

## webrtc::UlpfecGenerator::ResetState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 96 · prototype

```
void webrtc::UlpfecGenerator::ResetState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014501"></a>

## webrtc::UlpfecGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 104 · prototype

```
const std::unique_ptr<ForwardErrorCorrection> fec_ webrtc::UlpfecGenerator::RTC_GUARDED_BY(race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014502"></a>

## webrtc::UlpfecGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 106 · prototype

```
ForwardErrorCorrection::PacketList media_packets_ webrtc::UlpfecGenerator::RTC_GUARDED_BY(race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014503"></a>

## webrtc::UlpfecGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 108 · prototype

```
absl::optional<RtpPacketToSend> last_media_packet_ webrtc::UlpfecGenerator::RTC_GUARDED_BY(race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014504"></a>

## webrtc::UlpfecGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 110 · prototype

```
std::list<ForwardErrorCorrection::Packet * > generated_fec_packets_ webrtc::UlpfecGenerator::RTC_GUARDED_BY(race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014505"></a>

## webrtc::UlpfecGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 111 · prototype

```
int num_protected_frames_ webrtc::UlpfecGenerator::RTC_GUARDED_BY(race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014506"></a>

## webrtc::UlpfecGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 112 · prototype

```
int min_num_media_packets_ webrtc::UlpfecGenerator::RTC_GUARDED_BY(race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014507"></a>

## webrtc::UlpfecGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 113 · prototype

```
Params current_params_ webrtc::UlpfecGenerator::RTC_GUARDED_BY(race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014508"></a>

## webrtc::UlpfecGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 114 · prototype

```
bool media_contains_keyframe_ webrtc::UlpfecGenerator::RTC_GUARDED_BY(race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014509"></a>

## webrtc::UlpfecGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 117 · prototype

```
absl::optional<Params> pending_params_ webrtc::UlpfecGenerator::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014510"></a>

## webrtc::UlpfecGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_generator.h, строка 118 · prototype

```
RateStatistics fec_bitrate_ webrtc::UlpfecGenerator::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014511"></a>

## webrtc::UlpfecHeaderReader::UlpfecHeaderReader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_header_reader_writer.h, строка 42 · prototype

```
webrtc::UlpfecHeaderReader::UlpfecHeaderReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014512"></a>

## webrtc::UlpfecHeaderReader::ReadFecHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_header_reader_writer.h, строка 45 · prototype

```
bool webrtc::UlpfecHeaderReader::ReadFecHeader(ForwardErrorCorrection::ReceivedFecPacket * fec_packet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014513"></a>

## webrtc::UlpfecHeaderWriter::UlpfecHeaderWriter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_header_reader_writer.h, строка 51 · prototype

```
webrtc::UlpfecHeaderWriter::UlpfecHeaderWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014514"></a>

## webrtc::UlpfecHeaderWriter::MinPacketMaskSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_header_reader_writer.h, строка 54 · prototype

```
size_t webrtc::UlpfecHeaderWriter::MinPacketMaskSize(const uint8_t * packet_mask,size_t packet_mask_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014515"></a>

## webrtc::UlpfecHeaderWriter::FecHeaderSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_header_reader_writer.h, строка 57 · prototype

```
size_t webrtc::UlpfecHeaderWriter::FecHeaderSize(size_t packet_mask_row_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014516"></a>

## webrtc::UlpfecHeaderWriter::FinalizeFecHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_header_reader_writer.h, строка 59 · prototype

```
void webrtc::UlpfecHeaderWriter::FinalizeFecHeader(uint32_t media_ssrc,uint16_t seq_num_base,const uint8_t * packet_mask,size_t packet_mask_size,ForwardErrorCorrection::Packet * fec_packet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014517"></a>

## webrtc::FecPacketCounter::FecPacketCounter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_receiver.h, строка 31 · prototype

```
webrtc::FecPacketCounter::FecPacketCounter()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014518"></a>

## webrtc::UlpfecReceiver::UlpfecReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_receiver.h, строка 43 · prototype

```
webrtc::UlpfecReceiver::UlpfecReceiver(uint32_t ssrc,int ulpfec_payload_type,RecoveredPacketReceiver * callback,rtc::ArrayView<const RtpExtension> extensions,Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014519"></a>

## webrtc::UlpfecReceiver::~UlpfecReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_receiver.h, строка 48 · prototype

```
webrtc::UlpfecReceiver::~UlpfecReceiver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014520"></a>

## webrtc::UlpfecReceiver::ulpfec_payload_type

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_receiver.h, строка 50 · function

```
int webrtc::UlpfecReceiver::ulpfec_payload_type() const
```

AST · строки 50–50

```
50 Возвращает ulpfec_payload_type_
```

<a id="sym-2014521"></a>

## webrtc::UlpfecReceiver::AddReceivedRedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_receiver.h, строка 52 · prototype

```
bool webrtc::UlpfecReceiver::AddReceivedRedPacket(const RtpPacketReceived & rtp_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014522"></a>

## webrtc::UlpfecReceiver::ProcessReceivedFec

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_receiver.h, строка 54 · prototype

```
void webrtc::UlpfecReceiver::ProcessReceivedFec()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014523"></a>

## webrtc::UlpfecReceiver::GetPacketCounter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_receiver.h, строка 56 · prototype

```
FecPacketCounter webrtc::UlpfecReceiver::GetPacketCounter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014524"></a>

## webrtc::UlpfecReceiver::SetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/ulpfec_receiver.h, строка 58 · prototype

```
void webrtc::UlpfecReceiver::SetRtpExtensions(rtc::ArrayView<const RtpExtension> extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014525"></a>

## webrtc::VideoFecGenerator::VideoFecGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_fec_generator.h, строка 25 · prototype

```
webrtc::VideoFecGenerator::VideoFecGenerator()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014526"></a>

## webrtc::VideoFecGenerator::~VideoFecGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_fec_generator.h, строка 26 · prototype

```
webrtc::VideoFecGenerator::~VideoFecGenerator()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014527"></a>

## webrtc::VideoFecGenerator::GetFecType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_fec_generator.h, строка 29 · prototype

```
FecType webrtc::VideoFecGenerator::GetFecType() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014528"></a>

## webrtc::VideoFecGenerator::FecSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_fec_generator.h, строка 31 · prototype

```
absl::optional<uint32_t> webrtc::VideoFecGenerator::FecSsrc()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014529"></a>

## webrtc::VideoFecGenerator::MaxPacketOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_fec_generator.h, строка 33 · prototype

```
size_t webrtc::VideoFecGenerator::MaxPacketOverhead() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014530"></a>

## webrtc::VideoFecGenerator::CurrentFecRate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_fec_generator.h, строка 35 · prototype

```
DataRate webrtc::VideoFecGenerator::CurrentFecRate() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014531"></a>

## webrtc::VideoFecGenerator::SetProtectionParameters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_fec_generator.h, строка 37 · prototype

```
void webrtc::VideoFecGenerator::SetProtectionParameters(const FecProtectionParams & delta_params,const FecProtectionParams & key_params)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014532"></a>

## webrtc::VideoFecGenerator::AddPacketAndGenerateFec

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_fec_generator.h, строка 43 · prototype

```
void webrtc::VideoFecGenerator::AddPacketAndGenerateFec(const RtpPacketToSend & packet)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014533"></a>

## webrtc::VideoFecGenerator::GetFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_fec_generator.h, строка 47 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::VideoFecGenerator::GetFecPackets()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014534"></a>

## webrtc::VideoFecGenerator::GetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_fec_generator.h, строка 50 · prototype

```
absl::optional<RtpState> webrtc::VideoFecGenerator::GetRtpState()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014535"></a>

## webrtc::VideoRtpDepacketizer::~VideoRtpDepacketizer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer.h, строка 32 · prototype

```
webrtc::VideoRtpDepacketizer::~VideoRtpDepacketizer()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014536"></a>

## webrtc::VideoRtpDepacketizer::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer.h, строка 33 · prototype

```
absl::optional<ParsedRtpPayload> webrtc::VideoRtpDepacketizer::Parse(rtc::CopyOnWriteBuffer rtp_payload)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014537"></a>

## webrtc::VideoRtpDepacketizer::AssembleFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer.h, строка 35 · prototype

```
rtc::scoped_refptr<EncodedImageBuffer> webrtc::VideoRtpDepacketizer::AssembleFrame(rtc::ArrayView<const rtc::ArrayView<const uint8_t>> rtp_payloads)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014538"></a>

## webrtc::VideoRtpDepacketizerAv1::VideoRtpDepacketizerAv1

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_av1.h, строка 28 · prototype

```
webrtc::VideoRtpDepacketizerAv1::VideoRtpDepacketizerAv1()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014539"></a>

## webrtc::VideoRtpDepacketizerAv1::VideoRtpDepacketizerAv1

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_av1.h, строка 29 · prototype

```
webrtc::VideoRtpDepacketizerAv1::VideoRtpDepacketizerAv1(const VideoRtpDepacketizerAv1 &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014540"></a>

## webrtc::VideoRtpDepacketizerAv1::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_av1.h, строка 30 · prototype

```
VideoRtpDepacketizerAv1 & webrtc::VideoRtpDepacketizerAv1::operator =(const VideoRtpDepacketizerAv1 &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014541"></a>

## webrtc::VideoRtpDepacketizerAv1::~VideoRtpDepacketizerAv1

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_av1.h, строка 31 · prototype

```
webrtc::VideoRtpDepacketizerAv1::~VideoRtpDepacketizerAv1()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014542"></a>

## webrtc::VideoRtpDepacketizerAv1::AssembleFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_av1.h, строка 33 · prototype

```
rtc::scoped_refptr<EncodedImageBuffer> webrtc::VideoRtpDepacketizerAv1::AssembleFrame(rtc::ArrayView<const rtc::ArrayView<const uint8_t>> rtp_payloads)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014543"></a>

## webrtc::VideoRtpDepacketizerAv1::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_av1.h, строка 37 · prototype

```
absl::optional<ParsedRtpPayload> webrtc::VideoRtpDepacketizerAv1::Parse(rtc::CopyOnWriteBuffer rtp_payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014544"></a>

## webrtc::VideoRtpDepacketizerGeneric::~VideoRtpDepacketizerGeneric

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_generic.h, строка 22 · prototype

```
webrtc::VideoRtpDepacketizerGeneric::~VideoRtpDepacketizerGeneric()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014545"></a>

## webrtc::VideoRtpDepacketizerGeneric::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_generic.h, строка 24 · prototype

```
absl::optional<ParsedRtpPayload> webrtc::VideoRtpDepacketizerGeneric::Parse(rtc::CopyOnWriteBuffer rtp_payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014546"></a>

## webrtc::VideoRtpDepacketizerH264::~VideoRtpDepacketizerH264

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_h264.h, строка 21 · prototype

```
webrtc::VideoRtpDepacketizerH264::~VideoRtpDepacketizerH264()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014547"></a>

## webrtc::VideoRtpDepacketizerH264::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_h264.h, строка 23 · prototype

```
absl::optional<ParsedRtpPayload> webrtc::VideoRtpDepacketizerH264::Parse(rtc::CopyOnWriteBuffer rtp_payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014548"></a>

## webrtc::VideoRtpDepacketizerRaw::~VideoRtpDepacketizerRaw

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_raw.h, строка 22 · prototype

```
webrtc::VideoRtpDepacketizerRaw::~VideoRtpDepacketizerRaw()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014549"></a>

## webrtc::VideoRtpDepacketizerRaw::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_raw.h, строка 24 · prototype

```
absl::optional<ParsedRtpPayload> webrtc::VideoRtpDepacketizerRaw::Parse(rtc::CopyOnWriteBuffer rtp_payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014550"></a>

## webrtc::VideoRtpDepacketizerVp8::VideoRtpDepacketizerVp8

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp8.h, строка 26 · prototype

```
webrtc::VideoRtpDepacketizerVp8::VideoRtpDepacketizerVp8()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014551"></a>

## webrtc::VideoRtpDepacketizerVp8::VideoRtpDepacketizerVp8

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp8.h, строка 27 · prototype

```
webrtc::VideoRtpDepacketizerVp8::VideoRtpDepacketizerVp8(const VideoRtpDepacketizerVp8 &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014552"></a>

## webrtc::VideoRtpDepacketizerVp8::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp8.h, строка 28 · prototype

```
VideoRtpDepacketizerVp8 & webrtc::VideoRtpDepacketizerVp8::operator =(const VideoRtpDepacketizerVp8 &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014553"></a>

## webrtc::VideoRtpDepacketizerVp8::~VideoRtpDepacketizerVp8

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp8.h, строка 29 · prototype

```
webrtc::VideoRtpDepacketizerVp8::~VideoRtpDepacketizerVp8()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014554"></a>

## webrtc::VideoRtpDepacketizerVp8::ParseRtpPayload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp8.h, строка 33 · prototype

```
int webrtc::VideoRtpDepacketizerVp8::ParseRtpPayload(rtc::ArrayView<const uint8_t> rtp_payload,RTPVideoHeader * video_header)
```

Комментарий исходника

```
Parses vp8 rtp payload descriptor.
Returns zero on error or vp8 payload header offset on success.
```

<a id="sym-2014555"></a>

## webrtc::VideoRtpDepacketizerVp8::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp8.h, строка 36 · prototype

```
absl::optional<ParsedRtpPayload> webrtc::VideoRtpDepacketizerVp8::Parse(rtc::CopyOnWriteBuffer rtp_payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014556"></a>

## webrtc::VideoRtpDepacketizerVp9::VideoRtpDepacketizerVp9

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp9.h, строка 26 · prototype

```
webrtc::VideoRtpDepacketizerVp9::VideoRtpDepacketizerVp9()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014557"></a>

## webrtc::VideoRtpDepacketizerVp9::VideoRtpDepacketizerVp9

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp9.h, строка 27 · prototype

```
webrtc::VideoRtpDepacketizerVp9::VideoRtpDepacketizerVp9(const VideoRtpDepacketizerVp9 &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014558"></a>

## webrtc::VideoRtpDepacketizerVp9::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp9.h, строка 28 · prototype

```
VideoRtpDepacketizerVp9 & webrtc::VideoRtpDepacketizerVp9::operator =(const VideoRtpDepacketizerVp9 &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014559"></a>

## webrtc::VideoRtpDepacketizerVp9::~VideoRtpDepacketizerVp9

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp9.h, строка 29 · prototype

```
webrtc::VideoRtpDepacketizerVp9::~VideoRtpDepacketizerVp9()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014560"></a>

## webrtc::VideoRtpDepacketizerVp9::ParseRtpPayload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp9.h, строка 33 · prototype

```
int webrtc::VideoRtpDepacketizerVp9::ParseRtpPayload(rtc::ArrayView<const uint8_t> rtp_payload,RTPVideoHeader * video_header)
```

Комментарий исходника

```
Parses vp9 rtp payload descriptor.
Returns zero on error or vp9 payload header offset on success.
```

<a id="sym-2014561"></a>

## webrtc::VideoRtpDepacketizerVp9::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/video_rtp_depacketizer_vp9.h, строка 36 · prototype

```
absl::optional<ParsedRtpPayload> webrtc::VideoRtpDepacketizerVp9::Parse(rtc::CopyOnWriteBuffer rtp_payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014562"></a>

## WebRtcIsac_Fftns

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/fft/fft.h, строка 50 · prototype

```
int WebRtcIsac_Fftns(unsigned int ndim,const int dims[],double Re[],double Im[],int isign,double scaling,FFTstr * fftstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014563"></a>

## top_bit

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g711/g711.h, строка 59 · function

```
int top_bit(unsigned int bits)
```

AST · строки 59–68

```
60 Объявляет — int res;
62 Операция — __asm__ __volatile__( " movl $-1,%%edx;\n" " bsrl %%eax,%%edx;\n" : "=d"(res) : "a"(bits))
67 Возвращает res
```

<a id="sym-2014564"></a>

## bottom_bit

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g711/g711.h, строка 73 · function

```
int bottom_bit(unsigned int bits)
```

AST · строки 73–82

```
74 Объявляет — int res;
76 Операция — __asm__ __volatile__( " movl $-1,%%edx;\n" " bsfl %%eax,%%edx;\n" : "=d"(res) : "a"(bits))
81 Возвращает res
```

<a id="sym-2014565"></a>

## linear_to_ulaw

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g711/g711.h, строка 212 · function

```
uint8_t linear_to_ulaw(int linear)
```

AST · строки 212–243

```
213 Объявляет — uint8_t u_val;
214 Объявляет — int mask;
215 Объявляет — int seg;
218 Если (linear < 0)
220   Записывает в linear значение ULAW_BIAS - linear - 1
221   Записывает в mask значение 0x7F
222 Иначе
223   Записывает в linear значение ULAW_BIAS + linear
224   Записывает в mask значение 0xFF
227 Записывает в seg значение top_bit(linear | 0xFF) - 7
233 Если (seg >= 8)
234   Записывает в u_val значение (uint8_t)(0x7F ^ mask)
235 Иначе
236   Записывает в u_val значение (uint8_t)(((seg << 4) | ((linear >> (seg + 3)) & 0xF)) ^ mask)
237 Ветка препроцессора — #ifdef ULAW_ZEROTRAP
239   Если (u_val == 0)
240     Записывает в u_val значение 0x02
242 Возвращает u_val
```

<a id="sym-2014566"></a>

## ulaw_to_linear

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g711/g711.h, строка 249 · function

```
int16_t ulaw_to_linear(uint8_t ulaw)
```

AST · строки 249–260

```
250 Объявляет — int t;
253 Записывает в ulaw значение ~ulaw
258 Записывает в t значение (((ulaw & 0x0F) << 3) + ULAW_BIAS) << (((int)ulaw & 0x70) >> 4)
259 Возвращает (int16_t)((ulaw & 0x80) ? (ULAW_BIAS - t) : (t - ULAW_BIAS))
```

<a id="sym-2014567"></a>

## linear_to_alaw

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g711/g711.h, строка 286 · function

```
uint8_t linear_to_alaw(int linear)
```

AST · строки 286–314

```
287 Объявляет — int mask;
288 Объявляет — int seg;
290 Если (linear >= 0)
292   Записывает в mask значение ALAW_AMI_MASK | 0x80
293 Иначе
295   Записывает в mask значение ALAW_AMI_MASK
298   Записывает в linear значение -linear - 1
302 Записывает в seg значение top_bit(linear | 0xFF) - 7
303 Если (seg >= 8)
304   Если (linear >= 0)
306     Возвращает (uint8_t)(0x7F ^ mask)
309   Возвращает (uint8_t)(0x00 ^ mask)
312 Возвращает (uint8_t)(((seg << 4) | ((linear >> ((seg) ? (seg + 3) : 4)) & 0x0F)) ^ mask)
```

<a id="sym-2014568"></a>

## alaw_to_linear

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g711/g711.h, строка 320 · function

```
int16_t alaw_to_linear(uint8_t alaw)
```

AST · строки 320–332

```
321 Объявляет — int i;
322 Объявляет — int seg;
324 Обновляет alaw операцией ^= с ALAW_AMI_MASK
325 Записывает в i значение ((alaw & 0x0F) << 4)
326 Записывает в seg значение (((int)alaw & 0x70) >> 4)
327 Если (seg)
328   Записывает в i значение (i + 0x108) << (seg - 1)
329 Иначе
330   Обновляет i операцией += с 8
331 Возвращает (int16_t)((alaw & 0x80) ? i : -i)
```

<a id="sym-2014569"></a>

## alaw_to_ulaw

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g711/g711.h, строка 338 · prototype

```
uint8_t alaw_to_ulaw(uint8_t alaw)
```

Комментарий исходника

```
! \brief Transcode from A-law to u-law, using the procedure defined in G.711.
\param alaw The A-law sample to transcode.
\return The best matching u-law value.
```

<a id="sym-2014570"></a>

## ulaw_to_alaw

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g711/g711.h, строка 344 · prototype

```
uint8_t ulaw_to_alaw(uint8_t ulaw)
```

Комментарий исходника

```
! \brief Transcode from u-law to A-law, using the procedure defined in G.711.
\param alaw The u-law sample to transcode.
\return The best matching A-law value.
```

<a id="sym-2014571"></a>

## WebRtc_g722_encode_init

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g722/g722_enc_dec.h, строка 132 · prototype

```
G722EncoderState * WebRtc_g722_encode_init(G722EncoderState * s,int rate,int options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014572"></a>

## WebRtc_g722_encode_release

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g722/g722_enc_dec.h, строка 135 · prototype

```
int WebRtc_g722_encode_release(G722EncoderState * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014573"></a>

## WebRtc_g722_encode

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g722/g722_enc_dec.h, строка 136 · prototype

```
size_t WebRtc_g722_encode(G722EncoderState * s,uint8_t g722_data[],const int16_t amp[],size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014574"></a>

## WebRtc_g722_decode_init

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g722/g722_enc_dec.h, строка 141 · prototype

```
G722DecoderState * WebRtc_g722_decode_init(G722DecoderState * s,int rate,int options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014575"></a>

## WebRtc_g722_decode_release

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g722/g722_enc_dec.h, строка 144 · prototype

```
int WebRtc_g722_decode_release(G722DecoderState * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014576"></a>

## WebRtc_g722_decode

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/g722/g722_enc_dec.h, строка 145 · prototype

```
size_t WebRtc_g722_decode(G722DecoderState * s,int16_t amp[],const uint8_t g722_data[],size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014577"></a>

## PaUtil_InitializeRingBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/portaudio/pa_ringbuffer.h, строка 121 · prototype

```
ring_buffer_size_t PaUtil_InitializeRingBuffer(PaUtilRingBuffer * rbuf,ring_buffer_size_t elementSizeBytes,ring_buffer_size_t elementCount,void * dataPtr)
```

Комментарий исходника

```
Initialize Ring Buffer to empty state ready to have elements written to it.

@param rbuf The ring buffer.

@param elementSizeBytes The size of a single data element in bytes.

@param elementCount The number of elements in the buffer (must be a power of
2).

@param dataPtr A pointer to a previously allocated area where the data
will be maintained.  It must be elementCount*elementSizeBytes long.

@return -1 if elementCount is not a power of 2, otherwise 0.
```

<a id="sym-2014578"></a>

## PaUtil_FlushRingBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/portaudio/pa_ringbuffer.h, строка 132 · prototype

```
void PaUtil_FlushRingBuffer(PaUtilRingBuffer * rbuf)
```

Комментарий исходника

```
Reset buffer to empty. Should only be called when buffer is NOT being read
or written.

@param rbuf The ring buffer.
```

<a id="sym-2014579"></a>

## PaUtil_GetRingBufferWriteAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/portaudio/pa_ringbuffer.h, строка 140 · prototype

```
ring_buffer_size_t PaUtil_GetRingBufferWriteAvailable(const PaUtilRingBuffer * rbuf)
```

Комментарий исходника

```
Retrieve the number of elements available in the ring buffer for writing.

@param rbuf The ring buffer.

@return The number of elements available for writing.
```

<a id="sym-2014580"></a>

## PaUtil_GetRingBufferReadAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/portaudio/pa_ringbuffer.h, строка 149 · prototype

```
ring_buffer_size_t PaUtil_GetRingBufferReadAvailable(const PaUtilRingBuffer * rbuf)
```

Комментарий исходника

```
Retrieve the number of elements available in the ring buffer for reading.

@param rbuf The ring buffer.

@return The number of elements available for reading.
```

<a id="sym-2014581"></a>

## PaUtil_WriteRingBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/portaudio/pa_ringbuffer.h, строка 162 · prototype

```
ring_buffer_size_t PaUtil_WriteRingBuffer(PaUtilRingBuffer * rbuf,const void * data,ring_buffer_size_t elementCount)
```

Комментарий исходника

```
Write data to the ring buffer.

@param rbuf The ring buffer.

@param data The address of new data to write to the buffer.

@param elementCount The number of elements to be written.

@return The number of elements written.
```

<a id="sym-2014582"></a>

## PaUtil_ReadRingBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/portaudio/pa_ringbuffer.h, строка 176 · prototype

```
ring_buffer_size_t PaUtil_ReadRingBuffer(PaUtilRingBuffer * rbuf,void * data,ring_buffer_size_t elementCount)
```

Комментарий исходника

```
Read data from the ring buffer.

@param rbuf The ring buffer.

@param data The address where the data should be stored.

@param elementCount The number of elements to be read.

@return The number of elements read.
```

<a id="sym-2014583"></a>

## PaUtil_GetRingBufferWriteRegions

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/portaudio/pa_ringbuffer.h, строка 200 · prototype

```
ring_buffer_size_t PaUtil_GetRingBufferWriteRegions(PaUtilRingBuffer * rbuf,ring_buffer_size_t elementCount,void ** dataPtr1,ring_buffer_size_t * sizePtr1,void ** dataPtr2,ring_buffer_size_t * sizePtr2)
```

Комментарий исходника

```
Get address of region(s) to which we can write data.

@param rbuf The ring buffer.

@param elementCount The number of elements desired.

@param dataPtr1 The address where the first (or only) region pointer will be
stored.

@param sizePtr1 The address where the first (or only) region length will be
stored.

@param dataPtr2 The address where the second region pointer will be stored if
the first region is too small to satisfy elementCount.

@param sizePtr2 The address where the second region length will be stored if
the first region is too small to satisfy elementCount.

@return The room available to be written or elementCount, whichever is smaller.
```

<a id="sym-2014584"></a>

## PaUtil_AdvanceRingBufferWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/portaudio/pa_ringbuffer.h, строка 216 · prototype

```
ring_buffer_size_t PaUtil_AdvanceRingBufferWriteIndex(PaUtilRingBuffer * rbuf,ring_buffer_size_t elementCount)
```

Комментарий исходника

```
Advance the write index to the next location to be written.

@param rbuf The ring buffer.

@param elementCount The number of elements to advance.

@return The new position.
```

<a id="sym-2014585"></a>

## PaUtil_GetRingBufferReadRegions

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/portaudio/pa_ringbuffer.h, строка 240 · prototype

```
ring_buffer_size_t PaUtil_GetRingBufferReadRegions(PaUtilRingBuffer * rbuf,ring_buffer_size_t elementCount,void ** dataPtr1,ring_buffer_size_t * sizePtr1,void ** dataPtr2,ring_buffer_size_t * sizePtr2)
```

Комментарий исходника

```
Get address of region(s) from which we can read data.

@param rbuf The ring buffer.

@param elementCount The number of elements desired.

@param dataPtr1 The address where the first (or only) region pointer will be
stored.

@param sizePtr1 The address where the first (or only) region length will be
stored.

@param dataPtr2 The address where the second region pointer will be stored if
the first region is too small to satisfy elementCount.

@param sizePtr2 The address where the second region length will be stored if
the first region is too small to satisfy elementCount.

@return The number of elements available for reading.
```

<a id="sym-2014586"></a>

## PaUtil_AdvanceRingBufferReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/third_party/portaudio/pa_ringbuffer.h, строка 256 · prototype

```
ring_buffer_size_t PaUtil_AdvanceRingBufferReadIndex(PaUtilRingBuffer * rbuf,ring_buffer_size_t elementCount)
```

Комментарий исходника

```
Advance the read index to the next location to be read.

@param rbuf The ring buffer.

@param elementCount The number of elements to advance.

@return The new position.
```

<a id="sym-2014587"></a>

## webrtc::GetEnv

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/helpers_android.h, строка 38 · prototype

```
JNIEnv * webrtc::GetEnv(JavaVM * jvm)
```

Комментарий исходника

```
Return a |JNIEnv*| usable on this thread or NULL if this thread is detached.
```

<a id="sym-2014588"></a>

## webrtc::PointerTojlong

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/helpers_android.h, строка 43 · prototype

```
jlong webrtc::PointerTojlong(void * ptr)
```

Комментарий исходника

```
Return a `jlong` that will correctly convert back to `ptr`.  This is needed
because the alternative (of silently passing a 32-bit pointer to a vararg
function expecting a 64-bit param) picks up garbage in the high 32 bits.
```

<a id="sym-2014589"></a>

## webrtc::GetMethodID

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/helpers_android.h, строка 48 · prototype

```
jmethodID webrtc::GetMethodID(JNIEnv * jni,jclass c,const char * name,const char * signature)
```

Комментарий исходника

```
JNIEnv-helper methods that wraps the API which uses the JNI interface
pointer (JNIEnv*). It allows us to RTC_CHECK success and that no Java
exception is thrown while calling the method.
```

<a id="sym-2014590"></a>

## webrtc::GetStaticMethodID

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/helpers_android.h, строка 53 · prototype

```
jmethodID webrtc::GetStaticMethodID(JNIEnv * jni,jclass c,const char * name,const char * signature)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014591"></a>

## webrtc::FindClass

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/helpers_android.h, строка 58 · prototype

```
jclass webrtc::FindClass(JNIEnv * jni,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014592"></a>

## webrtc::NewGlobalRef

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/helpers_android.h, строка 60 · prototype

```
jobject webrtc::NewGlobalRef(JNIEnv * jni,jobject o)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014593"></a>

## webrtc::DeleteGlobalRef

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/helpers_android.h, строка 62 · prototype

```
void webrtc::DeleteGlobalRef(JNIEnv * jni,jobject o)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014594"></a>

## webrtc::AttachThreadScoped::AttachThreadScoped

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/helpers_android.h, строка 68 · prototype

```
webrtc::AttachThreadScoped::AttachThreadScoped(JavaVM * jvm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014595"></a>

## webrtc::AttachThreadScoped::~AttachThreadScoped

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/helpers_android.h, строка 69 · prototype

```
webrtc::AttachThreadScoped::~AttachThreadScoped()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014596"></a>

## webrtc::AttachThreadScoped::env

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/helpers_android.h, строка 70 · prototype

```
JNIEnv * webrtc::AttachThreadScoped::env()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014597"></a>

## webrtc::JvmThreadConnector::JvmThreadConnector

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 33 · prototype

```
webrtc::JvmThreadConnector::JvmThreadConnector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014598"></a>

## webrtc::JvmThreadConnector::~JvmThreadConnector

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 34 · prototype

```
webrtc::JvmThreadConnector::~JvmThreadConnector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014599"></a>

## webrtc::GlobalRef::GlobalRef

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 47 · prototype

```
webrtc::GlobalRef::GlobalRef(JNIEnv * jni,jobject object)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014600"></a>

## webrtc::GlobalRef::~GlobalRef

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 48 · prototype

```
webrtc::GlobalRef::~GlobalRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014601"></a>

## webrtc::GlobalRef::CallBooleanMethod

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 50 · prototype

```
jboolean webrtc::GlobalRef::CallBooleanMethod(jmethodID methodID,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014602"></a>

## webrtc::GlobalRef::CallIntMethod

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 51 · prototype

```
jint webrtc::GlobalRef::CallIntMethod(jmethodID methodID,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014603"></a>

## webrtc::GlobalRef::CallVoidMethod

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 52 · prototype

```
void webrtc::GlobalRef::CallVoidMethod(jmethodID methodID,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014604"></a>

## webrtc::JavaClass::JavaClass

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 63 · function

```
webrtc::JavaClass::JavaClass(JNIEnv * jni,jclass clazz)
```

AST · строки 63–63

```
63 Инициализирует — : jni_(jni), j_class_(clazz)
63 Пустое тело функции.
```

<a id="sym-2014605"></a>

## webrtc::JavaClass::~JavaClass

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 64 · function

```
webrtc::JavaClass::~JavaClass()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-2014606"></a>

## webrtc::JavaClass::GetMethodId

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 66 · prototype

```
jmethodID webrtc::JavaClass::GetMethodId(const char * name,const char * signature)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014607"></a>

## webrtc::JavaClass::GetStaticMethodId

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 67 · prototype

```
jmethodID webrtc::JavaClass::GetStaticMethodId(const char * name,const char * signature)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014608"></a>

## webrtc::JavaClass::CallStaticObjectMethod

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 68 · prototype

```
jobject webrtc::JavaClass::CallStaticObjectMethod(jmethodID methodID,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014609"></a>

## webrtc::JavaClass::CallStaticIntMethod

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 69 · prototype

```
jint webrtc::JavaClass::CallStaticIntMethod(jmethodID methodID,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014610"></a>

## webrtc::NativeRegistration::NativeRegistration

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 80 · prototype

```
webrtc::NativeRegistration::NativeRegistration(JNIEnv * jni,jclass clazz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014611"></a>

## webrtc::NativeRegistration::~NativeRegistration

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 81 · prototype

```
webrtc::NativeRegistration::~NativeRegistration()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014612"></a>

## webrtc::NativeRegistration::NewObject

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 83 · prototype

```
std::unique_ptr<GlobalRef> webrtc::NativeRegistration::NewObject(const char * name,const char * signature,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014613"></a>

## webrtc::JNIEnvironment::JNIEnvironment

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 97 · prototype

```
webrtc::JNIEnvironment::JNIEnvironment(JNIEnv * jni)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014614"></a>

## webrtc::JNIEnvironment::~JNIEnvironment

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 98 · prototype

```
webrtc::JNIEnvironment::~JNIEnvironment()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014615"></a>

## webrtc::JNIEnvironment::RegisterNatives

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 104 · prototype

```
std::unique_ptr<NativeRegistration> webrtc::JNIEnvironment::RegisterNatives(const char * name,const JNINativeMethod * methods,int num_methods)
```

Комментарий исходника

```
Registers native methods with the Java class specified by `name`.
Note that the class name must be one of the names in the static
`loaded_classes` array defined in jvm_android.cc.
This method must be called on the construction thread.
```

<a id="sym-2014616"></a>

## webrtc::JNIEnvironment::JavaToStdString

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 111 · prototype

```
std::string webrtc::JNIEnvironment::JavaToStdString(const jstring & j_string)
```

Комментарий исходника

```
Converts from Java string to std::string.
This method must be called on the construction thread.
```

<a id="sym-2014617"></a>

## webrtc::JVM::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 154 · prototype

```
void webrtc::JVM::Initialize(JavaVM * jvm)
```

Комментарий исходника

```
Stores global handles to the Java VM interface.
Should be called once on a thread that is attached to the JVM.
```

<a id="sym-2014618"></a>

## webrtc::JVM::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 158 · prototype

```
void webrtc::JVM::Initialize(JavaVM * jvm,jobject context)
```

Комментарий исходника

```
Like the method above but also passes the context to the ContextUtils
class. This method should be used by pure-C++ Android users that can't call
ContextUtils.initialize directly.
```

<a id="sym-2014619"></a>

## webrtc::JVM::Uninitialize

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 161 · prototype

```
void webrtc::JVM::Uninitialize()
```

Комментарий исходника

```
Clears handles stored in Initialize(). Must be called on same thread as
Initialize().
```

<a id="sym-2014620"></a>

## webrtc::JVM::GetInstance

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 164 · prototype

```
JVM * webrtc::JVM::GetInstance()
```

Комментарий исходника

```
Gives access to the global Java VM interface pointer, which then can be
used to create a valid JNIEnvironment object or to get a JavaClass object.
```

<a id="sym-2014621"></a>

## webrtc::JVM::environment

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 169 · prototype

```
std::unique_ptr<JNIEnvironment> webrtc::JVM::environment()
```

Комментарий исходника

```
Creates a JNIEnvironment object.
This method returns a NULL pointer if AttachCurrentThread() has not been
called successfully. Use the AttachCurrentThreadIfNeeded class if needed.
```

<a id="sym-2014622"></a>

## webrtc::JVM::GetClass

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 175 · prototype

```
JavaClass webrtc::JVM::GetClass(const char * name)
```

Комментарий исходника

```
Returns a JavaClass object given class `name`.
Note that the class name must be one of the names in the static
`loaded_classes` array defined in jvm_android.cc.
This method must be called on the construction thread.
```

<a id="sym-2014623"></a>

## webrtc::JVM::jvm

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 178 · function

```
JavaVM * webrtc::JVM::jvm() const
```

AST · строки 178–178

```
178 Возвращает jvm_
```

<a id="sym-2014624"></a>

## webrtc::JVM::JVM

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 181 · prototype

```
webrtc::JVM::JVM(JavaVM * jvm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014625"></a>

## webrtc::JVM::~JVM

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 182 · prototype

```
webrtc::JVM::~JVM()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014626"></a>

## webrtc::JVM::jni

Source/ThirdParty/WebRTC/5414/Include/modules/utility/include/jvm_android.h, строка 185 · function

```
JNIEnv * webrtc::JVM::jni() const
```

Возвращает результат GetEnv с аргументами jvm_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает GetEnv(jvm_)
```

<a id="sym-2014627"></a>

## webrtc::MaybeWorkerThread::MaybeWorkerThread

Source/ThirdParty/WebRTC/5414/Include/modules/utility/maybe_worker_thread.h, строка 43 · prototype

```
webrtc::MaybeWorkerThread::MaybeWorkerThread(const FieldTrialsView & field_trials,absl::string_view task_queue_name,TaskQueueFactory * factory)
```

Вхождение вызова · строки 43–45

```
43 В теле другой функции вызывается MaybeWorkerThread(const FieldTrialsView& field_trials, absl::string_view task_queue_name, TaskQueueFactory* factory). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2014628"></a>

## webrtc::MaybeWorkerThread::~MaybeWorkerThread

Source/ThirdParty/WebRTC/5414/Include/modules/utility/maybe_worker_thread.h, строка 46 · prototype

```
webrtc::MaybeWorkerThread::~MaybeWorkerThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014629"></a>

## webrtc::MaybeWorkerThread::RunOrPost

Source/ThirdParty/WebRTC/5414/Include/modules/utility/maybe_worker_thread.h, строка 50 · prototype

```
void webrtc::MaybeWorkerThread::RunOrPost(absl::AnyInvocable<void ()&&> task)
```

Комментарий исходника

```
Runs `task` immediately on the worker thread if in experiment, otherwise
post the task on the task queue.
```

<a id="sym-2014630"></a>

## webrtc::MaybeWorkerThread::RunSynchronous

Source/ThirdParty/WebRTC/5414/Include/modules/utility/maybe_worker_thread.h, строка 53 · prototype

```
void webrtc::MaybeWorkerThread::RunSynchronous(absl::AnyInvocable<void ()&&> task)
```

Комментарий исходника

```
Runs `task` immediately on the worker thread if in experiment, otherwise
post the task on the task queue and use an even to wait for completion.
```

<a id="sym-2014631"></a>

## webrtc::MaybeWorkerThread::TaskQueueForDelayedTasks

Source/ThirdParty/WebRTC/5414/Include/modules/utility/maybe_worker_thread.h, строка 58 · prototype

```
TaskQueueBase * webrtc::MaybeWorkerThread::TaskQueueForDelayedTasks() const
```

Комментарий исходника

```
Used for posting delayed or repeated tasks on the worker thread or task
queue depending on the field trial. DCHECKs that this method is called on
the target sequence.
```

<a id="sym-2014632"></a>

## webrtc::MaybeWorkerThread::TaskQueueForPost

Source/ThirdParty/WebRTC/5414/Include/modules/utility/maybe_worker_thread.h, строка 62 · prototype

```
TaskQueueBase * webrtc::MaybeWorkerThread::TaskQueueForPost() const
```

Комментарий исходника

```
Used when a task has to be posted from one sequence to the target
sequence. A task should only be posted if a sequence hop is needed.
```

<a id="sym-2014633"></a>

## webrtc::MaybeWorkerThread::MaybeSafeTask

Source/ThirdParty/WebRTC/5414/Include/modules/utility/maybe_worker_thread.h, строка 70 · prototype

```
absl::AnyInvocable<void ()&&> webrtc::MaybeWorkerThread::MaybeSafeTask(rtc::scoped_refptr<PendingTaskSafetyFlag> flag,absl::AnyInvocable<void ()&&> task)
```

Комментарий исходника

```
Workaround to use a SafeTask only if the target sequence is the worker
thread. This is used when a SafeTask can not be used because the object
that posted the task is not destroyed on the target sequence. Instead, the
caller has to guarantee that this MaybeWorkerThread is destroyed first
since that guarantee that the posted task is deleted or run before the
owning class.
```

<a id="sym-2014634"></a>

## webrtc::MaybeWorkerThread::IsCurrent

Source/ThirdParty/WebRTC/5414/Include/modules/utility/maybe_worker_thread.h, строка 76 · prototype

```
bool webrtc::MaybeWorkerThread::IsCurrent() const
```

Комментарий исходника

```
To implement macro RTC_DCHECK_RUN_ON.
Implementation delegate to the actual used sequence.
```

<a id="sym-2014635"></a>

## webrtc::videocapturemodule::DeviceInfoImpl::DeviceInfoImpl

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/device_info_impl.h, строка 28 · prototype

```
webrtc::videocapturemodule::DeviceInfoImpl::DeviceInfoImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014636"></a>

## webrtc::videocapturemodule::DeviceInfoImpl::NumberOfCapabilities

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/device_info_impl.h, строка 30 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoImpl::NumberOfCapabilities(const char * deviceUniqueIdUTF8)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014637"></a>

## webrtc::videocapturemodule::DeviceInfoImpl::GetCapability

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/device_info_impl.h, строка 31 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoImpl::GetCapability(const char * deviceUniqueIdUTF8,uint32_t deviceCapabilityNumber,VideoCaptureCapability & capability)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014638"></a>

## webrtc::videocapturemodule::DeviceInfoImpl::GetBestMatchedCapability

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/device_info_impl.h, строка 35 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoImpl::GetBestMatchedCapability(const char * deviceUniqueIdUTF8,const VideoCaptureCapability & requested,VideoCaptureCapability & resulting)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014639"></a>

## webrtc::videocapturemodule::DeviceInfoImpl::GetOrientation

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/device_info_impl.h, строка 38 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoImpl::GetOrientation(const char * deviceUniqueIdUTF8,VideoRotation & orientation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014640"></a>

## webrtc::videocapturemodule::DeviceInfoImpl::Init

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/device_info_impl.h, строка 44 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoImpl::Init()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014641"></a>

## webrtc::videocapturemodule::DeviceInfoImpl::CreateCapabilityMap

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/device_info_impl.h, строка 49 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoImpl::CreateCapabilityMap(const char * deviceUniqueIdUTF8)
```

Комментарий исходника

```
Fills the member variable _captureCapabilities with capabilities for the
given device name.
```

<a id="sym-2014642"></a>

## webrtc::videocapturemodule::DeviceInfoImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/device_info_impl.h, строка 55 · prototype

```
VideoCaptureCapabilities _captureCapabilities webrtc::videocapturemodule::DeviceInfoImpl::RTC_GUARDED_BY(_apiLock)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014643"></a>

## webrtc::videocapturemodule::DeviceInfoImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/device_info_impl.h, строка 57 · prototype

```
char * _lastUsedDeviceName webrtc::videocapturemodule::DeviceInfoImpl::RTC_GUARDED_BY(_apiLock)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014644"></a>

## webrtc::videocapturemodule::DeviceInfoImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/device_info_impl.h, строка 58 · prototype

```
uint32_t _lastUsedDeviceNameLength webrtc::videocapturemodule::DeviceInfoImpl::RTC_GUARDED_BY(_apiLock)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014645"></a>

## webrtc::VideoCaptureModule::DeviceInfo::NumberOfDevices

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 25 · prototype

```
uint32_t webrtc::VideoCaptureModule::DeviceInfo::NumberOfDevices()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014646"></a>

## webrtc::VideoCaptureModule::DeviceInfo::GetDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 34 · prototype

```
int32_t webrtc::VideoCaptureModule::DeviceInfo::GetDeviceName(uint32_t deviceNumber,char * deviceNameUTF8,uint32_t deviceNameLength,char * deviceUniqueIdUTF8,uint32_t deviceUniqueIdUTF8Length,char * productUniqueIdUTF8=0,uint32_t productUniqueIdUTF8Length=0)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014647"></a>

## webrtc::VideoCaptureModule::DeviceInfo::NumberOfCapabilities

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 43 · prototype

```
int32_t webrtc::VideoCaptureModule::DeviceInfo::NumberOfCapabilities(const char * deviceUniqueIdUTF8)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014648"></a>

## webrtc::VideoCaptureModule::DeviceInfo::GetCapability

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 46 · prototype

```
int32_t webrtc::VideoCaptureModule::DeviceInfo::GetCapability(const char * deviceUniqueIdUTF8,uint32_t deviceCapabilityNumber,VideoCaptureCapability & capability)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014649"></a>

## webrtc::VideoCaptureModule::DeviceInfo::GetOrientation

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 52 · prototype

```
int32_t webrtc::VideoCaptureModule::DeviceInfo::GetOrientation(const char * deviceUniqueIdUTF8,VideoRotation & orientation)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014650"></a>

## webrtc::VideoCaptureModule::DeviceInfo::GetBestMatchedCapability

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 58 · prototype

```
int32_t webrtc::VideoCaptureModule::DeviceInfo::GetBestMatchedCapability(const char * deviceUniqueIdUTF8,const VideoCaptureCapability & requested,VideoCaptureCapability & resulting)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014651"></a>

## webrtc::VideoCaptureModule::DeviceInfo::DisplayCaptureSettingsDialogBox

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 64 · prototype

```
int32_t webrtc::VideoCaptureModule::DeviceInfo::DisplayCaptureSettingsDialogBox(const char * deviceUniqueIdUTF8,const char * dialogTitleUTF8,void * parentWindow,uint32_t positionX,uint32_t positionY)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014652"></a>

## webrtc::VideoCaptureModule::DeviceInfo::~DeviceInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 71 · function

```
webrtc::VideoCaptureModule::DeviceInfo::~DeviceInfo()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-2014653"></a>

## webrtc::VideoCaptureModule::RegisterCaptureDataCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 75 · prototype

```
void webrtc::VideoCaptureModule::RegisterCaptureDataCallback(rtc::VideoSinkInterface<VideoFrame> * dataCallback)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014654"></a>

## webrtc::VideoCaptureModule::DeRegisterCaptureDataCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 79 · prototype

```
void webrtc::VideoCaptureModule::DeRegisterCaptureDataCallback()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014655"></a>

## webrtc::VideoCaptureModule::StartCapture

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 82 · prototype

```
int32_t webrtc::VideoCaptureModule::StartCapture(const VideoCaptureCapability & capability)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014656"></a>

## webrtc::VideoCaptureModule::StopCapture

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 84 · prototype

```
int32_t webrtc::VideoCaptureModule::StopCapture()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014657"></a>

## webrtc::VideoCaptureModule::CurrentDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 87 · prototype

```
const char * webrtc::VideoCaptureModule::CurrentDeviceName() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014658"></a>

## webrtc::VideoCaptureModule::CaptureStarted

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 90 · prototype

```
bool webrtc::VideoCaptureModule::CaptureStarted()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014659"></a>

## webrtc::VideoCaptureModule::CaptureSettings

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 93 · prototype

```
int32_t webrtc::VideoCaptureModule::CaptureSettings(VideoCaptureCapability & settings)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014660"></a>

## webrtc::VideoCaptureModule::SetCaptureRotation

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 99 · prototype

```
int32_t webrtc::VideoCaptureModule::SetCaptureRotation(VideoRotation rotation)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014661"></a>

## webrtc::VideoCaptureModule::SetApplyRotation

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 105 · prototype

```
bool webrtc::VideoCaptureModule::SetApplyRotation(bool enable)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014662"></a>

## webrtc::VideoCaptureModule::GetApplyRotation

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 108 · prototype

```
bool webrtc::VideoCaptureModule::GetApplyRotation()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014663"></a>

## webrtc::VideoCaptureModule::~VideoCaptureModule

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture.h, строка 111 · function

```
webrtc::VideoCaptureModule::~VideoCaptureModule()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-2014664"></a>

## webrtc::VideoCaptureCapability::VideoCaptureCapability

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_defines.h, строка 32 · function

```
webrtc::VideoCaptureCapability::VideoCaptureCapability()
```

AST · строки 32–38

```
33 Записывает в width значение 0
34 Записывает в height значение 0
35 Записывает в maxFPS значение 0
36 Записывает в videoType значение VideoType::kUnknown
37 Записывает в interlaced значение false
```

<a id="sym-2014665"></a>

## webrtc::VideoCaptureCapability::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_defines.h, строка 39 · function

```
bool webrtc::VideoCaptureCapability::operator !=(const VideoCaptureCapability & other) const
```

AST · строки 39–51

```
40 Если (width != other.width)
41   Возвращает true
42 Если (height != other.height)
43   Возвращает true
44 Если (maxFPS != other.maxFPS)
45   Возвращает true
46 Если (videoType != other.videoType)
47   Возвращает true
48 Если (interlaced != other.interlaced)
49   Возвращает true
50 Возвращает false
```

<a id="sym-2014666"></a>

## webrtc::VideoCaptureCapability::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_defines.h, строка 52 · function

```
bool webrtc::VideoCaptureCapability::operator ==(const VideoCaptureCapability & other) const
```

AST · строки 52–54

```
53 Возвращает !operator!=(other)
```

<a id="sym-2014667"></a>

## webrtc::VideoCaptureFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_factory.h, строка 29 · prototype

```
rtc::scoped_refptr<VideoCaptureModule> webrtc::VideoCaptureFactory::Create(const char * deviceUniqueIdUTF8)
```

Комментарий исходника

```
Create a video capture module object
id - unique identifier of this video capture module object.
deviceUniqueIdUTF8 - name of the device.
Available names can be found by using GetDeviceName
```

<a id="sym-2014668"></a>

## webrtc::VideoCaptureFactory::CreateDeviceInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_factory.h, строка 32 · prototype

```
VideoCaptureModule::DeviceInfo * webrtc::VideoCaptureFactory::CreateDeviceInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014669"></a>

## webrtc::VideoCaptureFactory::~VideoCaptureFactory

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_factory.h, строка 35 · prototype

```
webrtc::VideoCaptureFactory::~VideoCaptureFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014670"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 43 · prototype

```
rtc::scoped_refptr<VideoCaptureModule> webrtc::videocapturemodule::VideoCaptureImpl::Create(const char * deviceUniqueIdUTF8)
```

Комментарий исходника

```
Create a video capture module object

  id              - unique identifier of this video capture module object
  deviceUniqueIdUTF8 -  name of the device. Available names can be found by
using GetDeviceName
```

<a id="sym-2014671"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::CreateDeviceInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 46 · prototype

```
DeviceInfo * webrtc::videocapturemodule::VideoCaptureImpl::CreateDeviceInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014672"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::RotationFromDegrees

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 50 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureImpl::RotationFromDegrees(int degrees,VideoRotation * rotation)
```

Комментарий исходника

```
Helpers for converting between (integral) degrees and
VideoRotation values.  Return 0 on success.
```

<a id="sym-2014673"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::RotationInDegrees

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 51 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureImpl::RotationInDegrees(VideoRotation rotation,int * degrees)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014674"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::RegisterCaptureDataCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 54 · prototype

```
void webrtc::videocapturemodule::VideoCaptureImpl::RegisterCaptureDataCallback(rtc::VideoSinkInterface<VideoFrame> * dataCallback)
```

Комментарий исходника

```
Call backs
```

<a id="sym-2014675"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::DeRegisterCaptureDataCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 56 · prototype

```
void webrtc::videocapturemodule::VideoCaptureImpl::DeRegisterCaptureDataCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014676"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::SetCaptureRotation

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 58 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureImpl::SetCaptureRotation(VideoRotation rotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014677"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::SetApplyRotation

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 59 · prototype

```
bool webrtc::videocapturemodule::VideoCaptureImpl::SetApplyRotation(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014678"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::GetApplyRotation

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 60 · prototype

```
bool webrtc::videocapturemodule::VideoCaptureImpl::GetApplyRotation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014679"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::CurrentDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 62 · prototype

```
const char * webrtc::videocapturemodule::VideoCaptureImpl::CurrentDeviceName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014680"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::IncomingFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 65 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureImpl::IncomingFrame(uint8_t * videoFrame,size_t videoFrameLength,const VideoCaptureCapability & frameInfo,int64_t captureTime=0)
```

Комментарий исходника

```
`capture_time` must be specified in NTP time format in milliseconds.
```

<a id="sym-2014681"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::StartCapture

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 71 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureImpl::StartCapture(const VideoCaptureCapability & capability)
```

Комментарий исходника

```
Platform dependent
```

<a id="sym-2014682"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::StopCapture

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 72 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureImpl::StopCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014683"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::CaptureStarted

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 73 · prototype

```
bool webrtc::videocapturemodule::VideoCaptureImpl::CaptureStarted()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014684"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::CaptureSettings

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 74 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureImpl::CaptureSettings(VideoCaptureCapability &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014685"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::VideoCaptureImpl

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 77 · prototype

```
webrtc::videocapturemodule::VideoCaptureImpl::VideoCaptureImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014686"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::UpdateFrameCount

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 86 · prototype

```
void webrtc::videocapturemodule::VideoCaptureImpl::UpdateFrameCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014687"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::CalculateFrameRate

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 87 · prototype

```
uint32_t webrtc::videocapturemodule::VideoCaptureImpl::CalculateFrameRate(int64_t now_ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014688"></a>

## webrtc::videocapturemodule::VideoCaptureImpl::DeliverCapturedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/video_capture_impl.h, строка 88 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureImpl::DeliverCapturedFrame(VideoFrame & captureFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014689"></a>

## webrtc::videocapturemodule::VideoCaptureCapabilityWindows::VideoCaptureCapabilityWindows

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 24 · function

```
webrtc::videocapturemodule::VideoCaptureCapabilityWindows::VideoCaptureCapabilityWindows()
```

AST · строки 24–27

```
25 Записывает в directShowCapabilityIndex значение 0
26 Записывает в supportFrameRateControl значение false
```

<a id="sym-2014690"></a>

## webrtc::videocapturemodule::DeviceInfoDS::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 33 · prototype

```
DeviceInfoDS * webrtc::videocapturemodule::DeviceInfoDS::Create()
```

Комментарий исходника

```
Factory function.
```

<a id="sym-2014691"></a>

## webrtc::videocapturemodule::DeviceInfoDS::DeviceInfoDS

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 35 · prototype

```
webrtc::videocapturemodule::DeviceInfoDS::DeviceInfoDS()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014692"></a>

## webrtc::videocapturemodule::DeviceInfoDS::Init

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 38 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoDS::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014693"></a>

## webrtc::videocapturemodule::DeviceInfoDS::NumberOfDevices

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 39 · prototype

```
uint32_t webrtc::videocapturemodule::DeviceInfoDS::NumberOfDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014694"></a>

## webrtc::videocapturemodule::DeviceInfoDS::GetDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 44 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoDS::GetDeviceName(uint32_t deviceNumber,char * deviceNameUTF8,uint32_t deviceNameLength,char * deviceUniqueIdUTF8,uint32_t deviceUniqueIdUTF8Length,char * productUniqueIdUTF8,uint32_t productUniqueIdUTF8Length)
```

Комментарий исходника

```
Returns the available capture devices.
```

<a id="sym-2014695"></a>

## webrtc::videocapturemodule::DeviceInfoDS::DisplayCaptureSettingsDialogBox

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 55 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoDS::DisplayCaptureSettingsDialogBox(const char * deviceUniqueIdUTF8,const char * dialogTitleUTF8,void * parentWindow,uint32_t positionX,uint32_t positionY)
```

Комментарий исходника

```
Display OS /capture device specific settings dialog
```

<a id="sym-2014696"></a>

## webrtc::videocapturemodule::DeviceInfoDS::GetDeviceFilter

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 67 · prototype

```
IBaseFilter * webrtc::videocapturemodule::DeviceInfoDS::GetDeviceFilter(const char * deviceUniqueIdUTF8,char * productUniqueIdUTF8=NULL,uint32_t productUniqueIdUTF8Length=0)
```

Комментарий исходника

```
Gets a capture device filter
The user of this API is responsible for releasing the filter when it not
needed.
```

<a id="sym-2014697"></a>

## webrtc::videocapturemodule::DeviceInfoDS::GetWindowsCapability

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 71 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoDS::GetWindowsCapability(int32_t capabilityIndex,VideoCaptureCapabilityWindows & windowsCapability)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014698"></a>

## webrtc::videocapturemodule::DeviceInfoDS::GetProductId

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 75 · prototype

```
void webrtc::videocapturemodule::DeviceInfoDS::GetProductId(const char * devicePath,char * productUniqueIdUTF8,uint32_t productUniqueIdUTF8Length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014699"></a>

## webrtc::videocapturemodule::DeviceInfoDS::GetDeviceInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 80 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoDS::GetDeviceInfo(uint32_t deviceNumber,char * deviceNameUTF8,uint32_t deviceNameLength,char * deviceUniqueIdUTF8,uint32_t deviceUniqueIdUTF8Length,char * productUniqueIdUTF8,uint32_t productUniqueIdUTF8Length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014700"></a>

## webrtc::videocapturemodule::DeviceInfoDS::CreateCapabilityMap

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/device_info_ds.h, строка 88 · prototype

```
int32_t webrtc::videocapturemodule::DeviceInfoDS::CreateCapabilityMap(const char * deviceUniqueIdUTF8)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014701"></a>

## webrtc::videocapturemodule::GetMaxOfFrameArray

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 55 · prototype

```
LONGLONG webrtc::videocapturemodule::GetMaxOfFrameArray(LONGLONG * maxFps,long size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014702"></a>

## webrtc::videocapturemodule::GetInputPin

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 57 · prototype

```
IPin * webrtc::videocapturemodule::GetInputPin(IBaseFilter * filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014703"></a>

## webrtc::videocapturemodule::GetOutputPin

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 58 · prototype

```
IPin * webrtc::videocapturemodule::GetOutputPin(IBaseFilter * filter,REFGUID Category)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014704"></a>

## webrtc::videocapturemodule::PinMatchesCategory

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 59 · prototype

```
BOOL webrtc::videocapturemodule::PinMatchesCategory(IPin * pPin,REFGUID Category)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014705"></a>

## webrtc::videocapturemodule::ResetMediaType

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 60 · prototype

```
void webrtc::videocapturemodule::ResetMediaType(AM_MEDIA_TYPE * media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014706"></a>

## webrtc::videocapturemodule::FreeMediaType

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 61 · prototype

```
void webrtc::videocapturemodule::FreeMediaType(AM_MEDIA_TYPE * media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014707"></a>

## webrtc::videocapturemodule::CopyMediaType

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 62 · prototype

```
HRESULT webrtc::videocapturemodule::CopyMediaType(AM_MEDIA_TYPE * target,const AM_MEDIA_TYPE * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014708"></a>

## webrtc::videocapturemodule::GetComInterface

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 72 · function

```
HRESULT webrtc::videocapturemodule::GetComInterface(IUnknown * object,rtc::scoped_refptr<T> * ptr)
```

AST · строки 72–83

```
77 Вызывает RTC_DCHECK(!ptr->get())
78 Объявляет — void* new_ptr = nullptr;
79 Объявляет — HRESULT hr = object->QueryInterface(__uuidof(T), &new_ptr);
80 Если (SUCCEEDED(hr))
81   Вызывает ptr->swap(reinterpret_cast<T**>(&new_ptr))
82 Возвращает hr
```

<a id="sym-2014709"></a>

## webrtc::videocapturemodule::ComRefCount::ComRefCount

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 90 · function

```
webrtc::videocapturemodule::ComRefCount::ComRefCount()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-2014710"></a>

## webrtc::videocapturemodule::ComRefCount::ComRefCount

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 93 · function

```
webrtc::videocapturemodule::ComRefCount::ComRefCount(P0 && p0)
```

AST · строки 93–93

```
93 Инициализирует — : T(std::forward<P0>(p0))
93 Пустое тело функции.
```

<a id="sym-2014711"></a>

## webrtc::videocapturemodule::ComRefCount::STDMETHOD_

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 95 · function

```
webrtc::videocapturemodule::ComRefCount::STDMETHOD_(ULONG,AddRef)
```

AST · строки 95–98

```
96 Вызывает ref_count_.IncRef()
97 Возвращает 1
```

<a id="sym-2014712"></a>

## webrtc::videocapturemodule::ComRefCount::STDMETHOD_

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 100 · function

```
webrtc::videocapturemodule::ComRefCount::STDMETHOD_(ULONG,Release)
```

AST · строки 100–107

```
101 Объявляет — const auto status = ref_count_.DecRef();
102 Если (status == rtc::RefCountReleaseStatus::kDroppedLastRef)
103   Операция — delete this
104   Возвращает 0
106 Возвращает 1
```

<a id="sym-2014713"></a>

## webrtc::videocapturemodule::ComRefCount::~ComRefCount

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/help_functions_ds.h, строка 110 · function

```
webrtc::videocapturemodule::ComRefCount::~ComRefCount()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-2014714"></a>

## webrtc::videocapturemodule::CaptureInputPin::CaptureInputPin

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 34 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::CaptureInputPin(CaptureSinkFilter * filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014715"></a>

## webrtc::videocapturemodule::CaptureInputPin::SetRequestedCapability

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 36 · prototype

```
HRESULT webrtc::videocapturemodule::CaptureInputPin::SetRequestedCapability(const VideoCaptureCapability & capability)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014716"></a>

## webrtc::videocapturemodule::CaptureInputPin::OnFilterActivated

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 39 · prototype

```
void webrtc::videocapturemodule::CaptureInputPin::OnFilterActivated()
```

Комментарий исходника

```
Notifications from the filter.
```

<a id="sym-2014717"></a>

## webrtc::videocapturemodule::CaptureInputPin::OnFilterDeactivated

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 40 · prototype

```
void webrtc::videocapturemodule::CaptureInputPin::OnFilterDeactivated()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014718"></a>

## webrtc::videocapturemodule::CaptureInputPin::~CaptureInputPin

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 43 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::~CaptureInputPin()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014719"></a>

## webrtc::videocapturemodule::CaptureInputPin::Filter

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 46 · prototype

```
CaptureSinkFilter * webrtc::videocapturemodule::CaptureInputPin::Filter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014720"></a>

## webrtc::videocapturemodule::CaptureInputPin::AttemptConnection

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 48 · prototype

```
HRESULT webrtc::videocapturemodule::CaptureInputPin::AttemptConnection(IPin * receive_pin,const AM_MEDIA_TYPE * media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014721"></a>

## webrtc::videocapturemodule::CaptureInputPin::DetermineCandidateFormats

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 49 · prototype

```
std::vector<AM_MEDIA_TYPE * > webrtc::videocapturemodule::CaptureInputPin::DetermineCandidateFormats(IPin * receive_pin,const AM_MEDIA_TYPE * media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014722"></a>

## webrtc::videocapturemodule::CaptureInputPin::ClearAllocator

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 52 · prototype

```
void webrtc::videocapturemodule::CaptureInputPin::ClearAllocator(bool decommit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014723"></a>

## webrtc::videocapturemodule::CaptureInputPin::CheckDirection

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 53 · prototype

```
HRESULT webrtc::videocapturemodule::CaptureInputPin::CheckDirection(IPin * pin) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014724"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 56 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
IUnknown
```

<a id="sym-2014725"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 63 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(Connect)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
IPin
```

<a id="sym-2014726"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 65 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(ReceiveConnection)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014727"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 67 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(Disconnect)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014728"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 68 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(ConnectedTo)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014729"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 69 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(ConnectionMediaType)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014730"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 70 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(QueryPinInfo)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014731"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 71 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(QueryDirection)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014732"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 72 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(QueryId)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014733"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 73 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(QueryAccept)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014734"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 74 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(EnumMediaTypes)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014735"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 75 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(QueryInternalConnections)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014736"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 76 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(EndOfStream)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014737"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 77 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(BeginFlush)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014738"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 78 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(EndFlush)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014739"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 79 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(NewSegment)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014740"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 83 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(GetAllocator)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
IMemInputPin
```

<a id="sym-2014741"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 84 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(NotifyAllocator)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014742"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 85 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(GetAllocatorRequirements)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014743"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 86 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(Receive)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014744"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 87 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(ReceiveMultiple)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014745"></a>

## webrtc::videocapturemodule::CaptureInputPin::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 89 · prototype

```
webrtc::videocapturemodule::CaptureInputPin::STDMETHOD(ReceiveCanBlock)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014746"></a>

## webrtc::videocapturemodule::CaptureInputPin::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 95 · prototype

```
VideoCaptureCapability requested_capability_ webrtc::videocapturemodule::CaptureInputPin::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014747"></a>

## webrtc::videocapturemodule::CaptureInputPin::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 100 · prototype

```
rtc::scoped_refptr<IMemAllocator> allocator_ webrtc::videocapturemodule::CaptureInputPin::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014748"></a>

## webrtc::videocapturemodule::CaptureInputPin::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 101 · prototype

```
rtc::scoped_refptr<IPin> receive_pin_ webrtc::videocapturemodule::CaptureInputPin::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014749"></a>

## webrtc::videocapturemodule::CaptureInputPin::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 107 · prototype

```
AM_MEDIA_TYPE media_type_ webrtc::videocapturemodule::CaptureInputPin::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014750"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::CaptureSinkFilter

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 113 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::CaptureSinkFilter(VideoCaptureImpl * capture_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014751"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::SetRequestedCapability

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 115 · prototype

```
HRESULT webrtc::videocapturemodule::CaptureSinkFilter::SetRequestedCapability(const VideoCaptureCapability & capability)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014752"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::ProcessCapturedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 118 · prototype

```
void webrtc::videocapturemodule::CaptureSinkFilter::ProcessCapturedFrame(unsigned char * buffer,size_t length,const VideoCaptureCapability & frame_info)
```

Комментарий исходника

```
Called on the capture thread.
```

<a id="sym-2014753"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::NotifyEvent

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 122 · prototype

```
void webrtc::videocapturemodule::CaptureSinkFilter::NotifyEvent(long code,LONG_PTR param1,LONG_PTR param2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014754"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::IsStopped

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 123 · prototype

```
bool webrtc::videocapturemodule::CaptureSinkFilter::IsStopped() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014755"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 126 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(QueryInterface)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
IUnknown
```

<a id="sym-2014756"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 129 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(GetClassID)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
IPersist
```

<a id="sym-2014757"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 132 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(GetState)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
IMediaFilter.
```

<a id="sym-2014758"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 133 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(SetSyncSource)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014759"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 134 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(GetSyncSource)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014760"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 135 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(Pause)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014761"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 136 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(Run)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014762"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 137 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(Stop)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014763"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 140 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(EnumPins)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
IBaseFilter
```

<a id="sym-2014764"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 141 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(FindPin)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014765"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 142 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(QueryFilterInfo)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014766"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 143 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(JoinFilterGraph)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014767"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 144 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::STDMETHOD(QueryVendorInfo)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-2014768"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::~CaptureSinkFilter

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 147 · prototype

```
webrtc::videocapturemodule::CaptureSinkFilter::~CaptureSinkFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014769"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 153 · prototype

```
FILTER_INFO info_ webrtc::videocapturemodule::CaptureSinkFilter::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014770"></a>

## webrtc::videocapturemodule::CaptureSinkFilter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/sink_filter_ds.h, строка 158 · prototype

```
FILTER_STATE state_ webrtc::videocapturemodule::CaptureSinkFilter::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014771"></a>

## webrtc::videocapturemodule::VideoCaptureDS::VideoCaptureDS

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/video_capture_ds.h, строка 28 · prototype

```
webrtc::videocapturemodule::VideoCaptureDS::VideoCaptureDS()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014772"></a>

## webrtc::videocapturemodule::VideoCaptureDS::Init

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/video_capture_ds.h, строка 30 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureDS::Init(const char * deviceUniqueIdUTF8)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014773"></a>

## webrtc::videocapturemodule::VideoCaptureDS::StartCapture

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/video_capture_ds.h, строка 37 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureDS::StartCapture(const VideoCaptureCapability & capability)
```

Комментарий исходника

```
***********************************************************************

  Start/Stop

***********************************************************************
```

<a id="sym-2014774"></a>

## webrtc::videocapturemodule::VideoCaptureDS::StopCapture

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/video_capture_ds.h, строка 38 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureDS::StopCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014775"></a>

## webrtc::videocapturemodule::VideoCaptureDS::CaptureStarted

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/video_capture_ds.h, строка 46 · prototype

```
bool webrtc::videocapturemodule::VideoCaptureDS::CaptureStarted()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014776"></a>

## webrtc::videocapturemodule::VideoCaptureDS::CaptureSettings

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/video_capture_ds.h, строка 47 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureDS::CaptureSettings(VideoCaptureCapability & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014777"></a>

## webrtc::videocapturemodule::VideoCaptureDS::SetCameraOutput

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/video_capture_ds.h, строка 54 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureDS::SetCameraOutput(const VideoCaptureCapability & requestedCapability)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014778"></a>

## webrtc::videocapturemodule::VideoCaptureDS::DisconnectGraph

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/video_capture_ds.h, строка 55 · prototype

```
int32_t webrtc::videocapturemodule::VideoCaptureDS::DisconnectGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014779"></a>

## webrtc::videocapturemodule::VideoCaptureDS::ConnectDVCamera

Source/ThirdParty/WebRTC/5414/Include/modules/video_capture/windows/video_capture_ds.h, строка 56 · prototype

```
HRESULT webrtc::videocapturemodule::VideoCaptureDS::ConnectDVCamera()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014780"></a>

## webrtc::ChainDiffCalculator::ChainDiffCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/chain_diff_calculator.h, строка 26 · prototype

```
webrtc::ChainDiffCalculator::ChainDiffCalculator()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014781"></a>

## webrtc::ChainDiffCalculator::ChainDiffCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/chain_diff_calculator.h, строка 27 · prototype

```
webrtc::ChainDiffCalculator::ChainDiffCalculator(const ChainDiffCalculator &)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014782"></a>

## webrtc::ChainDiffCalculator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/chain_diff_calculator.h, строка 28 · prototype

```
ChainDiffCalculator & webrtc::ChainDiffCalculator::operator =(const ChainDiffCalculator &)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2014783"></a>

## webrtc::ChainDiffCalculator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/chain_diff_calculator.h, строка 32 · prototype

```
void webrtc::ChainDiffCalculator::Reset(const std::vector<bool> & chains)
```

Комментарий исходника

```
Restarts chains, i.e. for position where chains[i] == true next chain_diff
will be 0. Saves chains.size() as number of chains in the stream.
```

<a id="sym-2014784"></a>

## webrtc::ChainDiffCalculator::From

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/chain_diff_calculator.h, строка 35 · prototype

```
absl::InlinedVector<int,4> webrtc::ChainDiffCalculator::From(int64_t frame_id,const std::vector<bool> & chains)
```

Комментарий исходника

```
Returns chain diffs based on flags if frame is part of the chain.
```

<a id="sym-2014785"></a>

## webrtc::ChainDiffCalculator::ChainDiffs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/chain_diff_calculator.h, строка 39 · prototype

```
absl::InlinedVector<int,4> webrtc::ChainDiffCalculator::ChainDiffs(int64_t frame_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014786"></a>

## webrtc::LibaomAv1EncoderSupportedScalabilityModes

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/av1/av1_svc_config.h, строка 21 · prototype

```
absl::InlinedVector<ScalabilityMode,kScalabilityModeCount> webrtc::LibaomAv1EncoderSupportedScalabilityModes()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014787"></a>

## webrtc::LibaomAv1EncoderSupportsScalabilityMode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/av1/av1_svc_config.h, строка 23 · prototype

```
bool webrtc::LibaomAv1EncoderSupportsScalabilityMode(ScalabilityMode scalability_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014788"></a>

## webrtc::SetAv1SvcConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/av1/av1_svc_config.h, строка 26 · prototype

```
bool webrtc::SetAv1SvcConfig(VideoCodec & video_codec,int num_temporal_layers,int num_spatial_layers)
```

Комментарий исходника

```
Fills `video_codec.spatialLayers` using other members.
```

<a id="sym-2014789"></a>

## webrtc::CreateDav1dDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/av1/dav1d_decoder.h, строка 19 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::CreateDav1dDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014790"></a>

## webrtc::CreateLibaomAv1Encoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/av1/libaom_av1_encoder.h, строка 25 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::CreateLibaomAv1Encoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014791"></a>

## webrtc::CreateLibaomAv1Encoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/av1/libaom_av1_encoder.h, строка 26 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::CreateLibaomAv1Encoder(const LibaomAv1EncoderAuxConfig & aux_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014792"></a>

## webrtc::ExtractH264ColorSpace

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_color_space.h, строка 32 · prototype

```
ColorSpace webrtc::ExtractH264ColorSpace(AVCodecContext * codec)
```

Комментарий исходника

```
Helper class for extracting color space information from H264 stream.
```

<a id="sym-2014793"></a>

## webrtc::AVCodecContextDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 52 · function

```
void webrtc::AVCodecContextDeleter::operator ()(AVCodecContext * ptr) const
```

Передаёт управление avcodec_free_context с аргументами &ptr. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает avcodec_free_context(&ptr)
```

<a id="sym-2014794"></a>

## webrtc::AVFrameDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 55 · function

```
void webrtc::AVFrameDeleter::operator ()(AVFrame * ptr) const
```

Передаёт управление av_frame_free с аргументами &ptr. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает av_frame_free(&ptr)
```

<a id="sym-2014795"></a>

## webrtc::H264DecoderImpl::H264DecoderImpl

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 60 · prototype

```
webrtc::H264DecoderImpl::H264DecoderImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014796"></a>

## webrtc::H264DecoderImpl::Configure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 63 · prototype

```
bool webrtc::H264DecoderImpl::Configure(const Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014797"></a>

## webrtc::H264DecoderImpl::Release

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 64 · prototype

```
int32_t webrtc::H264DecoderImpl::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014798"></a>

## webrtc::H264DecoderImpl::RegisterDecodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 66 · prototype

```
int32_t webrtc::H264DecoderImpl::RegisterDecodeCompleteCallback(DecodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014799"></a>

## webrtc::H264DecoderImpl::Decode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 70 · prototype

```
int32_t webrtc::H264DecoderImpl::Decode(const EncodedImage & input_image,bool,int64_t render_time_ms=-1)
```

Комментарий исходника

```
`missing_frames`, `fragmentation` and `render_time_ms` are ignored.
```

<a id="sym-2014800"></a>

## webrtc::H264DecoderImpl::ImplementationName

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 74 · prototype

```
const char * webrtc::H264DecoderImpl::ImplementationName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014801"></a>

## webrtc::H264DecoderImpl::AVGetBuffer2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 80 · prototype

```
int webrtc::H264DecoderImpl::AVGetBuffer2(AVCodecContext * context,AVFrame * av_frame,int flags)
```

Комментарий исходника

```
Called by FFmpeg when it needs a frame buffer to store decoded frames in.
The `VideoFrame` returned by FFmpeg at `Decode` originate from here. Their
buffers are reference counted and freed by FFmpeg using `AVFreeBuffer2`.
```

<a id="sym-2014802"></a>

## webrtc::H264DecoderImpl::AVFreeBuffer2

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 84 · prototype

```
void webrtc::H264DecoderImpl::AVFreeBuffer2(void * opaque,uint8_t * data)
```

Комментарий исходника

```
Called by FFmpeg when it is done with a video frame, see `AVGetBuffer2`.
```

<a id="sym-2014803"></a>

## webrtc::H264DecoderImpl::IsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 86 · prototype

```
bool webrtc::H264DecoderImpl::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014804"></a>

## webrtc::H264DecoderImpl::ReportInit

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 89 · prototype

```
void webrtc::H264DecoderImpl::ReportInit()
```

Комментарий исходника

```
Reports statistics with histograms.
```

<a id="sym-2014805"></a>

## webrtc::H264DecoderImpl::ReportError

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_decoder_impl.h, строка 90 · prototype

```
void webrtc::H264DecoderImpl::ReportError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014806"></a>

## webrtc::H264EncoderImpl::LayerConfig::SetStreamState

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 60 · prototype

```
void webrtc::H264EncoderImpl::LayerConfig::SetStreamState(bool send_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014807"></a>

## webrtc::H264EncoderImpl::H264EncoderImpl

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 64 · prototype

```
webrtc::H264EncoderImpl::H264EncoderImpl(const cricket::VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014808"></a>

## webrtc::H264EncoderImpl::InitEncode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 74 · prototype

```
int32_t webrtc::H264EncoderImpl::InitEncode(const VideoCodec * codec_settings,const VideoEncoder::Settings & settings)
```

Комментарий исходника

```
`settings.max_payload_size` is ignored.
The following members of `codec_settings` are used. The rest are ignored.
- codecType (must be kVideoCodecH264)
- targetBitrate
- maxFramerate
- width
- height
```

<a id="sym-2014809"></a>

## webrtc::H264EncoderImpl::Release

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 76 · prototype

```
int32_t webrtc::H264EncoderImpl::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014810"></a>

## webrtc::H264EncoderImpl::RegisterEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 78 · prototype

```
int32_t webrtc::H264EncoderImpl::RegisterEncodeCompleteCallback(EncodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014811"></a>

## webrtc::H264EncoderImpl::SetRates

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 80 · prototype

```
void webrtc::H264EncoderImpl::SetRates(const RateControlParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014812"></a>

## webrtc::H264EncoderImpl::Encode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 84 · prototype

```
int32_t webrtc::H264EncoderImpl::Encode(const VideoFrame & frame,const std::vector<VideoFrameType> * frame_types)
```

Комментарий исходника

```
The result of encoding - an EncodedImage and CodecSpecificInfo - are
passed to the encode complete callback.
```

<a id="sym-2014813"></a>

## webrtc::H264EncoderImpl::GetEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 87 · prototype

```
EncoderInfo webrtc::H264EncoderImpl::GetEncoderInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014814"></a>

## webrtc::H264EncoderImpl::PacketizationModeForTesting

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 90 · function

```
H264PacketizationMode webrtc::H264EncoderImpl::PacketizationModeForTesting() const
```

AST · строки 90–92

```
91 Возвращает packetization_mode_
```

<a id="sym-2014815"></a>

## webrtc::H264EncoderImpl::CreateEncoderParams

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 95 · prototype

```
SEncParamExt webrtc::H264EncoderImpl::CreateEncoderParams(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014816"></a>

## webrtc::H264EncoderImpl::ReportInit

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 99 · prototype

```
void webrtc::H264EncoderImpl::ReportInit()
```

Комментарий исходника

```
Reports statistics with histograms.
```

<a id="sym-2014817"></a>

## webrtc::H264EncoderImpl::ReportError

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/h264_encoder_impl.h, строка 100 · prototype

```
void webrtc::H264EncoderImpl::ReportError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014818"></a>

## webrtc::CreateH264Format

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 31 · prototype

```
RTC_EXPORT SdpVideoFormat webrtc::CreateH264Format(H264Profile profile,H264Level level,const std::string & packetization_mode,bool add_scalability_modes=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014819"></a>

## webrtc::DisableRtcUseH264

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 40 · prototype

```
RTC_EXPORT void webrtc::DisableRtcUseH264()
```

Комментарий исходника

```
Set to disable the H.264 encoder/decoder implementations that are provided if
`rtc_use_h264` build flag is true (if false, this function does nothing).
This function should only be called before or during WebRTC initialization
and is not thread-safe.
```

<a id="sym-2014820"></a>

## webrtc::SupportedH264Codecs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 44 · prototype

```
std::vector<SdpVideoFormat> webrtc::SupportedH264Codecs(bool add_scalability_modes=false)
```

Комментарий исходника

```
Returns a vector with all supported internal H264 encode profiles that we can
negotiate in SDP, in order of preference.
```

<a id="sym-2014821"></a>

## webrtc::SupportedH264DecoderCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 50 · prototype

```
std::vector<SdpVideoFormat> webrtc::SupportedH264DecoderCodecs()
```

Комментарий исходника

```
Returns a vector with all supported internal H264 decode profiles that we can
negotiate in SDP, in order of preference. This will be available for receive
only connections.
```

<a id="sym-2014822"></a>

## webrtc::H264Encoder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 54 · prototype

```
std::unique_ptr<H264Encoder> webrtc::H264Encoder::Create(const cricket::VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014823"></a>

## webrtc::H264Encoder::IsSupported

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 56 · prototype

```
bool webrtc::H264Encoder::IsSupported()
```

Комментарий исходника

```
If H.264 is supported (any implementation).
```

<a id="sym-2014824"></a>

## webrtc::H264Encoder::SupportsScalabilityMode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 57 · prototype

```
bool webrtc::H264Encoder::SupportsScalabilityMode(ScalabilityMode scalability_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014825"></a>

## webrtc::H264Encoder::~H264Encoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 59 · function

```
webrtc::H264Encoder::~H264Encoder()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-2014826"></a>

## webrtc::H264Decoder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 64 · prototype

```
std::unique_ptr<H264Decoder> webrtc::H264Decoder::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014827"></a>

## webrtc::H264Decoder::IsSupported

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 65 · prototype

```
bool webrtc::H264Decoder::IsSupported()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014828"></a>

## webrtc::H264Decoder::~H264Decoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264.h, строка 67 · function

```
webrtc::H264Decoder::~H264Decoder()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-2014829"></a>

## webrtc::ToString

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/h264/include/h264_globals.h, строка 49 · function

```
std::string webrtc::ToString(H264PacketizationMode mode)
```

AST · строки 49–57

```
50 Если (mode == H264PacketizationMode::NonInterleaved)
51   Возвращает "NonInterleaved"
52 Иначе
52   Если (mode == H264PacketizationMode::SingleNalUnit)
53     Возвращает "SingleNalUnit"
55 Вызывает RTC_DCHECK_NOTREACHED()
56 Возвращает ""
```

<a id="sym-2014830"></a>

## webrtc::LibvpxInterface::LibvpxInterface

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 30 · prototype

```
webrtc::LibvpxInterface::LibvpxInterface()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014831"></a>

## webrtc::LibvpxInterface::~LibvpxInterface

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 31 · prototype

```
webrtc::LibvpxInterface::~LibvpxInterface()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2014832"></a>

## webrtc::LibvpxInterface::img_alloc

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 33 · prototype

```
vpx_image_t * webrtc::LibvpxInterface::img_alloc(vpx_image_t * img,vpx_img_fmt_t fmt,unsigned int d_w,unsigned int d_h,unsigned int align) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014833"></a>

## webrtc::LibvpxInterface::img_wrap

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 38 · prototype

```
vpx_image_t * webrtc::LibvpxInterface::img_wrap(vpx_image_t * img,vpx_img_fmt_t fmt,unsigned int d_w,unsigned int d_h,unsigned int stride_align,unsigned char * img_data) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014834"></a>

## webrtc::LibvpxInterface::img_free

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 44 · prototype

```
void webrtc::LibvpxInterface::img_free(vpx_image_t * img) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014835"></a>

## webrtc::LibvpxInterface::codec_enc_config_set

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 46 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_enc_config_set(vpx_codec_ctx_t * ctx,const vpx_codec_enc_cfg_t * cfg) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014836"></a>

## webrtc::LibvpxInterface::codec_enc_config_default

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 49 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_enc_config_default(vpx_codec_iface_t * iface,vpx_codec_enc_cfg_t * cfg,unsigned int usage) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014837"></a>

## webrtc::LibvpxInterface::codec_enc_init

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 54 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_enc_init(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,const vpx_codec_enc_cfg_t * cfg,vpx_codec_flags_t flags) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014838"></a>

## webrtc::LibvpxInterface::codec_enc_init_multi

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 58 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_enc_init_multi(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,vpx_codec_enc_cfg_t * cfg,int num_enc,vpx_codec_flags_t flags,vpx_rational_t * dsf) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014839"></a>

## webrtc::LibvpxInterface::codec_destroy

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 64 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_destroy(vpx_codec_ctx_t * ctx) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014840"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 66 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,uint32_t param) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014841"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 69 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,int param) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014842"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 72 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,int * param) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014843"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 75 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,vpx_roi_map * param) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014844"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 78 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,vpx_active_map * param) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014845"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 81 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,vpx_scaling_mode * param) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014846"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 84 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,vpx_svc_extra_cfg_t * param) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014847"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 87 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,vpx_svc_frame_drop_t * param) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014848"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 90 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,void * param) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014849"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 93 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,vpx_svc_layer_id_t * param) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014850"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 96 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,vpx_svc_ref_frame_config_t * param) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014851"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 100 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,vpx_svc_spatial_layer_sync_t * param) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014852"></a>

## webrtc::LibvpxInterface::codec_control

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 104 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_control(vpx_codec_ctx_t * ctx,vp8e_enc_control_id ctrl_id,vpx_rc_funcs_t * param) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014853"></a>

## webrtc::LibvpxInterface::codec_encode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 107 · prototype

```
vpx_codec_err_t webrtc::LibvpxInterface::codec_encode(vpx_codec_ctx_t * ctx,const vpx_image_t * img,vpx_codec_pts_t pts,uint64_t duration,vpx_enc_frame_flags_t flags,uint64_t deadline) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014854"></a>

## webrtc::LibvpxInterface::codec_get_cx_data

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 114 · prototype

```
const vpx_codec_cx_pkt_t * webrtc::LibvpxInterface::codec_get_cx_data(vpx_codec_ctx_t * ctx,vpx_codec_iter_t * iter) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014855"></a>

## webrtc::LibvpxInterface::codec_error_detail

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 118 · prototype

```
const char * webrtc::LibvpxInterface::codec_error_detail(vpx_codec_ctx_t * ctx) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014856"></a>

## webrtc::LibvpxInterface::codec_error

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 119 · prototype

```
const char * webrtc::LibvpxInterface::codec_error(vpx_codec_ctx_t * ctx) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014857"></a>

## webrtc::LibvpxInterface::codec_err_to_string

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 120 · prototype

```
const char * webrtc::LibvpxInterface::codec_err_to_string(vpx_codec_err_t err) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014858"></a>

## webrtc::LibvpxInterface::Create

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/interface/libvpx_interface.h, строка 123 · prototype

```
std::unique_ptr<LibvpxInterface> webrtc::LibvpxInterface::Create()
```

Комментарий исходника

```
Returns interface wrapping the actual libvpx functions.
```

<a id="sym-2014859"></a>

## webrtc::AugmentedVideoFrameBuffer::AugmentedVideoFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/augmented_video_frame_buffer.h, строка 23 · prototype

```
webrtc::AugmentedVideoFrameBuffer::AugmentedVideoFrameBuffer(const rtc::scoped_refptr<VideoFrameBuffer> & video_frame_buffer,std::unique_ptr<uint8_t[]> augmenting_data,uint16_t augmenting_data_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014860"></a>

## webrtc::AugmentedVideoFrameBuffer::GetVideoFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/augmented_video_frame_buffer.h, строка 29 · prototype

```
rtc::scoped_refptr<VideoFrameBuffer> webrtc::AugmentedVideoFrameBuffer::GetVideoFrameBuffer() const
```

Комментарий исходника

```
Retrieves the underlying VideoFrameBuffer without the augmented data
```

<a id="sym-2014861"></a>

## webrtc::AugmentedVideoFrameBuffer::GetAugmentingData

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/augmented_video_frame_buffer.h, строка 32 · prototype

```
uint8_t * webrtc::AugmentedVideoFrameBuffer::GetAugmentingData() const
```

Комментарий исходника

```
Gets a pointer to the augmenting data and moves ownership to the caller
```

<a id="sym-2014862"></a>

## webrtc::AugmentedVideoFrameBuffer::GetAugmentingDataSize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/augmented_video_frame_buffer.h, строка 35 · prototype

```
uint16_t webrtc::AugmentedVideoFrameBuffer::GetAugmentingDataSize() const
```

Комментарий исходника

```
Get the size of the augmenting data
```

<a id="sym-2014863"></a>

## webrtc::AugmentedVideoFrameBuffer::type

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/augmented_video_frame_buffer.h, строка 38 · prototype

```
Type webrtc::AugmentedVideoFrameBuffer::type() const
```

Комментарий исходника

```
Returns the type of the underlying VideoFrameBuffer
```

<a id="sym-2014864"></a>

## webrtc::AugmentedVideoFrameBuffer::width

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/augmented_video_frame_buffer.h, строка 41 · prototype

```
int webrtc::AugmentedVideoFrameBuffer::width() const
```

Комментарий исходника

```
Returns the width of the underlying VideoFrameBuffer
```

<a id="sym-2014865"></a>

## webrtc::AugmentedVideoFrameBuffer::height

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/augmented_video_frame_buffer.h, строка 44 · prototype

```
int webrtc::AugmentedVideoFrameBuffer::height() const
```

Комментарий исходника

```
Returns the height of the underlying VideoFrameBuffer
```

<a id="sym-2014866"></a>

## webrtc::AugmentedVideoFrameBuffer::ToI420

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/augmented_video_frame_buffer.h, строка 47 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::AugmentedVideoFrameBuffer::ToI420()
```

Комментарий исходника

```
Get the I140 Buffer from the underlying frame buffer
```

<a id="sym-2014867"></a>

## webrtc::AugmentedVideoFrameBuffer::GetI420

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/augmented_video_frame_buffer.h, строка 53 · prototype

```
const I420BufferInterface * webrtc::AugmentedVideoFrameBuffer::GetI420() const
```

Комментарий исходника

```
Returns GetI420() of the underlying VideoFrameBuffer.
TODO(hbos): AugmentedVideoFrameBuffer should not return a type (such as
kI420) without also implementing that type's interface (i.e.
I420BufferInterface). Either implement all possible Type's interfaces or
return kNative.
```

<a id="sym-2014868"></a>

## webrtc::MultiplexDecoderAdapter::MultiplexDecoderAdapter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_decoder_adapter.h, строка 28 · prototype

```
webrtc::MultiplexDecoderAdapter::MultiplexDecoderAdapter(VideoDecoderFactory * factory,const SdpVideoFormat & associated_format,bool supports_augmenting_data=false)
```

Комментарий исходника

```
`factory` is not owned and expected to outlive this class.
```

<a id="sym-2014869"></a>

## webrtc::MultiplexDecoderAdapter::~MultiplexDecoderAdapter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_decoder_adapter.h, строка 31 · prototype

```
webrtc::MultiplexDecoderAdapter::~MultiplexDecoderAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014870"></a>

## webrtc::MultiplexDecoderAdapter::Configure

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_decoder_adapter.h, строка 34 · prototype

```
bool webrtc::MultiplexDecoderAdapter::Configure(const Settings & settings)
```

Комментарий исходника

```
Implements VideoDecoder
```

<a id="sym-2014871"></a>

## webrtc::MultiplexDecoderAdapter::Decode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_decoder_adapter.h, строка 35 · prototype

```
int32_t webrtc::MultiplexDecoderAdapter::Decode(const EncodedImage & input_image,bool missing_frames,int64_t render_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014872"></a>

## webrtc::MultiplexDecoderAdapter::RegisterDecodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_decoder_adapter.h, строка 38 · prototype

```
int32_t webrtc::MultiplexDecoderAdapter::RegisterDecodeCompleteCallback(DecodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014873"></a>

## webrtc::MultiplexDecoderAdapter::Release

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_decoder_adapter.h, строка 40 · prototype

```
int32_t webrtc::MultiplexDecoderAdapter::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014874"></a>

## webrtc::MultiplexDecoderAdapter::Decoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_decoder_adapter.h, строка 42 · prototype

```
void webrtc::MultiplexDecoderAdapter::Decoded(AlphaCodecStream stream_idx,VideoFrame * decoded_image,absl::optional<int32_t> decode_time_ms,absl::optional<uint8_t> qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014875"></a>

## webrtc::MultiplexDecoderAdapter::MergeAlphaImages

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_decoder_adapter.h, строка 57 · prototype

```
void webrtc::MultiplexDecoderAdapter::MergeAlphaImages(VideoFrame * decoded_image,const absl::optional<int32_t> & decode_time_ms,const absl::optional<uint8_t> & qp,VideoFrame * multiplex_decoded_image,const absl::optional<int32_t> & multiplex_decode_time_ms,const absl::optional<uint8_t> & multiplex_qp,std::unique_ptr<uint8_t[]> augmenting_data,uint16_t augmenting_data_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014876"></a>

## webrtc::MultiplexEncoderAdapter::MultiplexEncoderAdapter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 37 · prototype

```
webrtc::MultiplexEncoderAdapter::MultiplexEncoderAdapter(VideoEncoderFactory * factory,const SdpVideoFormat & associated_format,bool supports_augmenting_data=false)
```

Комментарий исходника

```
`factory` is not owned and expected to outlive this class.
```

<a id="sym-2014877"></a>

## webrtc::MultiplexEncoderAdapter::~MultiplexEncoderAdapter

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 40 · prototype

```
webrtc::MultiplexEncoderAdapter::~MultiplexEncoderAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014878"></a>

## webrtc::MultiplexEncoderAdapter::SetFecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 43 · prototype

```
void webrtc::MultiplexEncoderAdapter::SetFecControllerOverride(FecControllerOverride * fec_controller_override)
```

Комментарий исходника

```
Implements VideoEncoder
```

<a id="sym-2014879"></a>

## webrtc::MultiplexEncoderAdapter::InitEncode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 45 · prototype

```
int webrtc::MultiplexEncoderAdapter::InitEncode(const VideoCodec * inst,const VideoEncoder::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014880"></a>

## webrtc::MultiplexEncoderAdapter::Encode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 47 · prototype

```
int webrtc::MultiplexEncoderAdapter::Encode(const VideoFrame & input_image,const std::vector<VideoFrameType> * frame_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014881"></a>

## webrtc::MultiplexEncoderAdapter::RegisterEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 49 · prototype

```
int webrtc::MultiplexEncoderAdapter::RegisterEncodeCompleteCallback(EncodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014882"></a>

## webrtc::MultiplexEncoderAdapter::SetRates

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 50 · prototype

```
void webrtc::MultiplexEncoderAdapter::SetRates(const RateControlParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014883"></a>

## webrtc::MultiplexEncoderAdapter::OnPacketLossRateUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 51 · prototype

```
void webrtc::MultiplexEncoderAdapter::OnPacketLossRateUpdate(float packet_loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014884"></a>

## webrtc::MultiplexEncoderAdapter::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 52 · prototype

```
void webrtc::MultiplexEncoderAdapter::OnRttUpdate(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014885"></a>

## webrtc::MultiplexEncoderAdapter::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 53 · prototype

```
void webrtc::MultiplexEncoderAdapter::OnLossNotification(const LossNotification & loss_notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014886"></a>

## webrtc::MultiplexEncoderAdapter::Release

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 54 · prototype

```
int webrtc::MultiplexEncoderAdapter::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014887"></a>

## webrtc::MultiplexEncoderAdapter::GetEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 55 · prototype

```
EncoderInfo webrtc::MultiplexEncoderAdapter::GetEncoderInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014888"></a>

## webrtc::MultiplexEncoderAdapter::OnEncodedImage

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 57 · prototype

```
EncodedImageCallback::Result webrtc::MultiplexEncoderAdapter::OnEncodedImage(AlphaCodecStream stream_idx,const EncodedImage & encodedImage,const CodecSpecificInfo * codecSpecificInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014889"></a>

## webrtc::MultiplexEncoderAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/include/multiplex_encoder_adapter.h, строка 73 · prototype

```
std::map<uint32_t,MultiplexImage> stashed_images_ webrtc::MultiplexEncoderAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014890"></a>

## webrtc::MultiplexImage::MultiplexImage

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/multiplex_encoded_image_packer.h, строка 97 · prototype

```
webrtc::MultiplexImage::MultiplexImage(uint16_t picture_index,uint8_t component_count,std::unique_ptr<uint8_t[]> augmenting_data,uint16_t augmenting_data_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014891"></a>

## webrtc::MultiplexEncodedImagePacker::PackAndRelease

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/multiplex_encoded_image_packer.h, строка 112 · prototype

```
EncodedImage webrtc::MultiplexEncodedImagePacker::PackAndRelease(const MultiplexImage & image)
```

Комментарий исходника

```
Note: It is caller responsibility to release the buffer of the result.
```

<a id="sym-2014892"></a>

## webrtc::MultiplexEncodedImagePacker::Unpack

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/multiplex/multiplex_encoded_image_packer.h, строка 115 · prototype

```
MultiplexImage webrtc::MultiplexEncodedImagePacker::Unpack(const EncodedImage & combined_image)
```

Комментарий исходника

```
Note: The image components just share the memory with `combined_image`.
```

<a id="sym-2014893"></a>

## webrtc::test::InitializeAndroidObjects

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/android_codec_factory_helper.h, строка 22 · prototype

```
void webrtc::test::InitializeAndroidObjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014894"></a>

## webrtc::test::CreateAndroidEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/android_codec_factory_helper.h, строка 24 · prototype

```
std::unique_ptr<VideoEncoderFactory> webrtc::test::CreateAndroidEncoderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014895"></a>

## webrtc::test::CreateAndroidDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/android_codec_factory_helper.h, строка 25 · prototype

```
std::unique_ptr<VideoDecoderFactory> webrtc::test::CreateAndroidDecoderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014896"></a>

## webrtc::EncodedVideoFrameProducer::EncodedVideoFrameProducer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 35 · function

```
webrtc::EncodedVideoFrameProducer::EncodedVideoFrameProducer(VideoEncoder & encoder)
```

AST · строки 35–36

```
36 Инициализирует — : encoder_(encoder)
36 Пустое тело функции.
```

<a id="sym-2014897"></a>

## webrtc::EncodedVideoFrameProducer::EncodedVideoFrameProducer

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 37 · prototype

```
webrtc::EncodedVideoFrameProducer::EncodedVideoFrameProducer(const EncodedVideoFrameProducer &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014898"></a>

## webrtc::EncodedVideoFrameProducer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 38 · prototype

```
EncodedVideoFrameProducer & webrtc::EncodedVideoFrameProducer::operator =(const EncodedVideoFrameProducer &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014899"></a>

## webrtc::EncodedVideoFrameProducer::SetNumInputFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 42 · prototype

```
EncodedVideoFrameProducer & webrtc::EncodedVideoFrameProducer::SetNumInputFrames(int value)
```

[Разбор связанной реализации](symbols-2015.md#sym-2014904)

Комментарий исходника

```
Number of the input frames to pass to the encoder.
```

<a id="sym-2014900"></a>

## webrtc::EncodedVideoFrameProducer::ForceKeyFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 44 · prototype

```
EncodedVideoFrameProducer & webrtc::EncodedVideoFrameProducer::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-2015.md#sym-2014905)

Комментарий исходника

```
Encode next frame as key frame.
```

<a id="sym-2014901"></a>

## webrtc::EncodedVideoFrameProducer::SetResolution

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 46 · prototype

```
EncodedVideoFrameProducer & webrtc::EncodedVideoFrameProducer::SetResolution(RenderResolution value)
```

[Разбор связанной реализации](symbols-2015.md#sym-2014906)

Комментарий исходника

```
Resolution of the input frames.
```

<a id="sym-2014902"></a>

## webrtc::EncodedVideoFrameProducer::SetFramerateFps

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 48 · prototype

```
EncodedVideoFrameProducer & webrtc::EncodedVideoFrameProducer::SetFramerateFps(int value)
```

[Разбор связанной реализации](symbols-2015.md#sym-2014907)

<a id="sym-2014903"></a>

## webrtc::EncodedVideoFrameProducer::Encode

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 53 · prototype

```
std::vector<EncodedFrame> webrtc::EncodedVideoFrameProducer::Encode()
```

Комментарий исходника

```
Generates input video frames and encodes them with `encoder` provided in
the constructor. Returns frame passed to the `OnEncodedImage` by wraping
`EncodedImageCallback` underneath.
```

<a id="sym-2014904"></a>

## webrtc::EncodedVideoFrameProducer::SetNumInputFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 66 · function

```
EncodedVideoFrameProducer & webrtc::EncodedVideoFrameProducer::SetNumInputFrames(int value)
```

Границы Ctags · строки 66–71

```
68 Вызывает RTC_DCHECK_GT(value, 0)
69 Записывает в num_input_frames_ значение value
70 Возвращает *this
```

<a id="sym-2014905"></a>

## webrtc::EncodedVideoFrameProducer::ForceKeyFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 73 · function

```
EncodedVideoFrameProducer & webrtc::EncodedVideoFrameProducer::ForceKeyFrame()
```

Границы Ctags · строки 73–76

```
74 Записывает в next_frame_type_ значение {VideoFrameType::kVideoFrameKey}
75 Возвращает *this
```

<a id="sym-2014906"></a>

## webrtc::EncodedVideoFrameProducer::SetResolution

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 78 · function

```
EncodedVideoFrameProducer & webrtc::EncodedVideoFrameProducer::SetResolution(RenderResolution value)
```

Границы Ctags · строки 78–82

```
80 Записывает в resolution_ значение value
81 Возвращает *this
```

<a id="sym-2014907"></a>

## webrtc::EncodedVideoFrameProducer::SetFramerateFps

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/encoded_video_frame_producer.h, строка 84 · function

```
EncodedVideoFrameProducer & webrtc::EncodedVideoFrameProducer::SetFramerateFps(int value)
```

Границы Ctags · строки 84–89

```
86 Вызывает RTC_DCHECK_GT(value, 0)
87 Записывает в framerate_fps_ значение value
88 Возвращает *this
```

<a id="sym-2014908"></a>

## webrtc::test::CreateObjCEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/objc_codec_factory_helper.h, строка 22 · prototype

```
std::unique_ptr<VideoEncoderFactory> webrtc::test::CreateObjCEncoderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014909"></a>

## webrtc::test::CreateObjCDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/objc_codec_factory_helper.h, строка 23 · prototype

```
std::unique_ptr<VideoDecoderFactory> webrtc::test::CreateObjCDecoderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014910"></a>

## webrtc::VideoCodecUnitTest::VideoCodecUnitTest

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 32 · function

```
webrtc::VideoCodecUnitTest::VideoCodecUnitTest()
```

AST · строки 32–36

```
33 Инициализирует — : encode_complete_callback_(this), decode_complete_callback_(this), wait_for_encoded_frames_threshold_(1), last_input_frame_timestamp_(0)
36 Пустое тело функции.
```

<a id="sym-2014911"></a>

## webrtc::VideoCodecUnitTest::FakeEncodeCompleteCallback::FakeEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 41 · function

```
webrtc::VideoCodecUnitTest::FakeEncodeCompleteCallback::FakeEncodeCompleteCallback(VideoCodecUnitTest * test)
```

AST · строки 41–42

```
42 Инициализирует — : test_(test)
42 Пустое тело функции.
```

<a id="sym-2014912"></a>

## webrtc::VideoCodecUnitTest::FakeEncodeCompleteCallback::OnEncodedImage

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 44 · prototype

```
Result webrtc::VideoCodecUnitTest::FakeEncodeCompleteCallback::OnEncodedImage(const EncodedImage & frame,const CodecSpecificInfo * codec_specific_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014913"></a>

## webrtc::VideoCodecUnitTest::FakeDecodeCompleteCallback::FakeDecodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 53 · function

```
webrtc::VideoCodecUnitTest::FakeDecodeCompleteCallback::FakeDecodeCompleteCallback(VideoCodecUnitTest * test)
```

AST · строки 53–54

```
54 Инициализирует — : test_(test)
54 Пустое тело функции.
```

<a id="sym-2014914"></a>

## webrtc::VideoCodecUnitTest::FakeDecodeCompleteCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 56 · function

```
int32_t webrtc::VideoCodecUnitTest::FakeDecodeCompleteCallback::Decoded(VideoFrame & frame)
```

AST · строки 56–59

```
57 Вызывает RTC_DCHECK_NOTREACHED()
58 Возвращает -1
```

<a id="sym-2014915"></a>

## webrtc::VideoCodecUnitTest::FakeDecodeCompleteCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 60 · function

```
int32_t webrtc::VideoCodecUnitTest::FakeDecodeCompleteCallback::Decoded(VideoFrame & frame,int64_t decode_time_ms)
```

AST · строки 60–63

```
61 Вызывает RTC_DCHECK_NOTREACHED()
62 Возвращает -1
```

<a id="sym-2014916"></a>

## webrtc::VideoCodecUnitTest::FakeDecodeCompleteCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 64 · prototype

```
void webrtc::VideoCodecUnitTest::FakeDecodeCompleteCallback::Decoded(VideoFrame & frame,absl::optional<int32_t> decode_time_ms,absl::optional<uint8_t> qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014917"></a>

## webrtc::VideoCodecUnitTest::CreateEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 72 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::VideoCodecUnitTest::CreateEncoder()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014918"></a>

## webrtc::VideoCodecUnitTest::CreateDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 73 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::VideoCodecUnitTest::CreateDecoder()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2014919"></a>

## webrtc::VideoCodecUnitTest::SetUp

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 75 · prototype

```
void webrtc::VideoCodecUnitTest::SetUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014920"></a>

## webrtc::VideoCodecUnitTest::ModifyCodecSettings

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 77 · prototype

```
void webrtc::VideoCodecUnitTest::ModifyCodecSettings(VideoCodec * codec_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014921"></a>

## webrtc::VideoCodecUnitTest::NextInputFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 79 · prototype

```
VideoFrame webrtc::VideoCodecUnitTest::NextInputFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014922"></a>

## webrtc::VideoCodecUnitTest::WaitForEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 82 · prototype

```
bool webrtc::VideoCodecUnitTest::WaitForEncodedFrame(EncodedImage * frame,CodecSpecificInfo * codec_specific_info)
```

Комментарий исходника

```
Helper method for waiting a single encoded frame.
```

<a id="sym-2014923"></a>

## webrtc::VideoCodecUnitTest::SetWaitForEncodedFramesThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 88 · prototype

```
void webrtc::VideoCodecUnitTest::SetWaitForEncodedFramesThreshold(size_t num_frames)
```

Комментарий исходника

```
Helper methods for waiting for multiple encoded frames. Caller must
define how many frames are to be waited for via `num_frames` before calling
Encode(). Then, they can expect to retrive them via WaitForEncodedFrames().
```

<a id="sym-2014924"></a>

## webrtc::VideoCodecUnitTest::WaitForEncodedFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 89 · prototype

```
bool webrtc::VideoCodecUnitTest::WaitForEncodedFrames(std::vector<EncodedImage> * frames,std::vector<CodecSpecificInfo> * codec_specific_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014925"></a>

## webrtc::VideoCodecUnitTest::WaitForDecodedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 94 · prototype

```
bool webrtc::VideoCodecUnitTest::WaitForDecodedFrame(std::unique_ptr<VideoFrame> * frame,absl::optional<uint8_t> * qp)
```

Комментарий исходника

```
Helper method for waiting a single decoded frame.
```

<a id="sym-2014926"></a>

## webrtc::VideoCodecUnitTest::GetNumEncodedFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 97 · prototype

```
size_t webrtc::VideoCodecUnitTest::GetNumEncodedFrames()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014927"></a>

## webrtc::VideoCodecUnitTest::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 113 · prototype

```
std::vector<EncodedImage> encoded_frames_ webrtc::VideoCodecUnitTest::RTC_GUARDED_BY(encoded_frame_section_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014928"></a>

## webrtc::VideoCodecUnitTest::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 115 · prototype

```
std::vector<CodecSpecificInfo> codec_specific_infos_ webrtc::VideoCodecUnitTest::RTC_GUARDED_BY(encoded_frame_section_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014929"></a>

## webrtc::VideoCodecUnitTest::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 120 · prototype

```
absl::optional<VideoFrame> decoded_frame_ webrtc::VideoCodecUnitTest::RTC_GUARDED_BY(decoded_frame_section_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014930"></a>

## webrtc::VideoCodecUnitTest::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/video_codec_unittest.h, строка 121 · prototype

```
absl::optional<uint8_t> decoded_qp_ webrtc::VideoCodecUnitTest::RTC_GUARDED_BY(decoded_frame_section_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014931"></a>

## webrtc::test::VideoCodecTestFixtureImpl::H264KeyframeChecker::CheckEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 41 · prototype

```
void webrtc::test::VideoCodecTestFixtureImpl::H264KeyframeChecker::CheckEncodedFrame(webrtc::VideoCodecType codec,const EncodedImage & encoded_frame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014932"></a>

## webrtc::test::VideoCodecTestFixtureImpl::VideoCodecTestFixtureImpl

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 45 · prototype

```
webrtc::test::VideoCodecTestFixtureImpl::VideoCodecTestFixtureImpl(Config config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014933"></a>

## webrtc::test::VideoCodecTestFixtureImpl::VideoCodecTestFixtureImpl

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 46 · prototype

```
webrtc::test::VideoCodecTestFixtureImpl::VideoCodecTestFixtureImpl(Config config,std::unique_ptr<VideoDecoderFactory> decoder_factory,std::unique_ptr<VideoEncoderFactory> encoder_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014934"></a>

## webrtc::test::VideoCodecTestFixtureImpl::RunTest

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 52 · prototype

```
void webrtc::test::VideoCodecTestFixtureImpl::RunTest(const std::vector<RateProfile> & rate_profiles,const std::vector<RateControlThresholds> * rc_thresholds,const std::vector<QualityThresholds> * quality_thresholds,const BitstreamThresholds * bs_thresholds)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014935"></a>

## webrtc::test::VideoCodecTestFixtureImpl::GetStats

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 57 · prototype

```
VideoCodecTestStats & webrtc::test::VideoCodecTestFixtureImpl::GetStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014936"></a>

## webrtc::test::VideoCodecTestFixtureImpl::CreateEncoderAndDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 62 · prototype

```
bool webrtc::test::VideoCodecTestFixtureImpl::CreateEncoderAndDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014937"></a>

## webrtc::test::VideoCodecTestFixtureImpl::DestroyEncoderAndDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 63 · prototype

```
void webrtc::test::VideoCodecTestFixtureImpl::DestroyEncoderAndDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014938"></a>

## webrtc::test::VideoCodecTestFixtureImpl::SetUpAndInitObjects

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 64 · prototype

```
bool webrtc::test::VideoCodecTestFixtureImpl::SetUpAndInitObjects(TaskQueueForTest * task_queue,size_t initial_bitrate_kbps,double initial_framerate_fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014939"></a>

## webrtc::test::VideoCodecTestFixtureImpl::ReleaseAndCloseObjects

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 67 · prototype

```
void webrtc::test::VideoCodecTestFixtureImpl::ReleaseAndCloseObjects(TaskQueueForTest * task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014940"></a>

## webrtc::test::VideoCodecTestFixtureImpl::ProcessAllFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 69 · prototype

```
void webrtc::test::VideoCodecTestFixtureImpl::ProcessAllFrames(TaskQueueForTest * task_queue,const std::vector<RateProfile> & rate_profiles)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014941"></a>

## webrtc::test::VideoCodecTestFixtureImpl::AnalyzeAllFrames

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 71 · prototype

```
void webrtc::test::VideoCodecTestFixtureImpl::AnalyzeAllFrames(const std::vector<RateProfile> & rate_profiles,const std::vector<RateControlThresholds> * rc_thresholds,const std::vector<QualityThresholds> * quality_thresholds,const BitstreamThresholds * bs_thresholds)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014942"></a>

## webrtc::test::VideoCodecTestFixtureImpl::VerifyVideoStatistic

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 77 · prototype

```
void webrtc::test::VideoCodecTestFixtureImpl::VerifyVideoStatistic(const VideoCodecTestStats::VideoStatistics & video_stat,const RateControlThresholds * rc_thresholds,const QualityThresholds * quality_thresholds,const BitstreamThresholds * bs_thresholds,size_t target_bitrate_kbps,double input_framerate_fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014943"></a>

## webrtc::test::VideoCodecTestFixtureImpl::GetCodecName

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 85 · prototype

```
std::string webrtc::test::VideoCodecTestFixtureImpl::GetCodecName(TaskQueueForTest * task_queue,bool is_encoder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014944"></a>

## webrtc::test::VideoCodecTestFixtureImpl::PrintSettings

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_fixture_impl.h, строка 86 · prototype

```
void webrtc::test::VideoCodecTestFixtureImpl::PrintSettings(TaskQueueForTest * task_queue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014945"></a>

## webrtc::test::VideoCodecTestStatsImpl::VideoCodecTestStatsImpl

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 28 · prototype

```
webrtc::test::VideoCodecTestStatsImpl::VideoCodecTestStatsImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014946"></a>

## webrtc::test::VideoCodecTestStatsImpl::AddFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 32 · prototype

```
void webrtc::test::VideoCodecTestStatsImpl::AddFrame(const FrameStatistics & frame_stat)
```

Комментарий исходника

```
Creates a FrameStatistics for the next frame to be processed.
```

<a id="sym-2014947"></a>

## webrtc::test::VideoCodecTestStatsImpl::GetFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 35 · prototype

```
FrameStatistics * webrtc::test::VideoCodecTestStatsImpl::GetFrame(size_t frame_number,size_t spatial_idx)
```

Комментарий исходника

```
Returns the FrameStatistics corresponding to `frame_number` or `timestamp`.
```

<a id="sym-2014948"></a>

## webrtc::test::VideoCodecTestStatsImpl::GetFrameWithTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 36 · prototype

```
FrameStatistics * webrtc::test::VideoCodecTestStatsImpl::GetFrameWithTimestamp(size_t timestamp,size_t spatial_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014949"></a>

## webrtc::test::VideoCodecTestStatsImpl::GetFrameStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 39 · prototype

```
std::vector<FrameStatistics> webrtc::test::VideoCodecTestStatsImpl::GetFrameStatistics()
```

Комментарий исходника

```
Implements VideoCodecTestStats.
```

<a id="sym-2014950"></a>

## webrtc::test::VideoCodecTestStatsImpl::SliceAndCalcLayerVideoStatistic

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 40 · prototype

```
std::vector<VideoStatistics> webrtc::test::VideoCodecTestStatsImpl::SliceAndCalcLayerVideoStatistic(size_t first_frame_num,size_t last_frame_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014951"></a>

## webrtc::test::VideoCodecTestStatsImpl::SliceAndCalcAggregatedVideoStatistic

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 44 · prototype

```
VideoStatistics webrtc::test::VideoCodecTestStatsImpl::SliceAndCalcAggregatedVideoStatistic(size_t first_frame_num,size_t last_frame_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014952"></a>

## webrtc::test::VideoCodecTestStatsImpl::Size

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 47 · prototype

```
size_t webrtc::test::VideoCodecTestStatsImpl::Size(size_t spatial_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014953"></a>

## webrtc::test::VideoCodecTestStatsImpl::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 49 · prototype

```
void webrtc::test::VideoCodecTestStatsImpl::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014954"></a>

## webrtc::test::VideoCodecTestStatsImpl::AggregateFrameStatistic

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 52 · prototype

```
VideoCodecTestStats::FrameStatistics webrtc::test::VideoCodecTestStatsImpl::AggregateFrameStatistic(size_t frame_num,size_t spatial_idx,bool aggregate_independent_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014955"></a>

## webrtc::test::VideoCodecTestStatsImpl::CalcLayerTargetBitrateKbps

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 57 · prototype

```
size_t webrtc::test::VideoCodecTestStatsImpl::CalcLayerTargetBitrateKbps(size_t first_frame_num,size_t last_frame_num,size_t spatial_idx,size_t temporal_idx,bool aggregate_independent_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014956"></a>

## webrtc::test::VideoCodecTestStatsImpl::SliceAndCalcVideoStatistic

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 63 · prototype

```
VideoCodecTestStats::VideoStatistics webrtc::test::VideoCodecTestStatsImpl::SliceAndCalcVideoStatistic(size_t first_frame_num,size_t last_frame_num,size_t spatial_idx,size_t temporal_idx,bool aggregate_independent_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014957"></a>

## webrtc::test::VideoCodecTestStatsImpl::GetNumberOfEncodedLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videocodec_test_stats_impl.h, строка 70 · prototype

```
void webrtc::test::VideoCodecTestStatsImpl::GetNumberOfEncodedLayers(size_t first_frame_num,size_t last_frame_num,size_t * num_encoded_spatial_layers,size_t * num_encoded_temporal_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014958"></a>

## webrtc::test::VideoProcessor::VideoProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 62 · prototype

```
webrtc::test::VideoProcessor::VideoProcessor(webrtc::VideoEncoder * encoder,VideoDecoderList * decoders,FrameReader * input_frame_reader,const VideoCodecTestFixture::Config & config,VideoCodecTestStatsImpl * stats,IvfFileWriterMap * encoded_frame_writers,FrameWriterList * decoded_frame_writers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014959"></a>

## webrtc::test::VideoProcessor::~VideoProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 69 · prototype

```
webrtc::test::VideoProcessor::~VideoProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014960"></a>

## webrtc::test::VideoProcessor::VideoProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 71 · prototype

```
webrtc::test::VideoProcessor::VideoProcessor(const VideoProcessor &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2014961"></a>

## webrtc::test::VideoProcessor::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 72 · prototype

```
VideoProcessor & webrtc::test::VideoProcessor::operator =(const VideoProcessor &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2014962"></a>

## webrtc::test::VideoProcessor::ProcessFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 78 · prototype

```
void webrtc::test::VideoProcessor::ProcessFrame()
```

Комментарий исходника

```
Reads a frame and sends it to the encoder. When the encode callback
is received, the encoded frame is buffered. After encoding is finished
buffered frame is sent to decoder. Quality evaluation is done in
the decode callback.
```

<a id="sym-2014963"></a>

## webrtc::test::VideoProcessor::SetRates

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 81 · prototype

```
void webrtc::test::VideoProcessor::SetRates(size_t bitrate_kbps,double framerate_fps)
```

Комментарий исходника

```
Updates the encoder with target rates. Must be called at least once.
```

<a id="sym-2014964"></a>

## webrtc::test::VideoProcessor::Finalize

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 86 · prototype

```
void webrtc::test::VideoProcessor::Finalize()
```

Комментарий исходника

```
Signals processor to finalize frame processing and handle possible tail
drops. If not called expelicitly, this will be called in dtor. It is
unexpected to get ProcessFrame() or SetRates() calls after Finalize().
```

<a id="sym-2014965"></a>

## webrtc::test::VideoProcessor::VideoProcessorEncodeCompleteCallback::VideoProcessorEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 92 · function

```
webrtc::test::VideoProcessor::VideoProcessorEncodeCompleteCallback::VideoProcessorEncodeCompleteCallback(VideoProcessor * video_processor)
```

AST · строки 92–98

```
94 Инициализирует — : video_processor_(video_processor), task_queue_(TaskQueueBase::Current())
96 Вызывает RTC_DCHECK(video_processor_)
97 Вызывает RTC_DCHECK(task_queue_)
```

<a id="sym-2014966"></a>

## webrtc::test::VideoProcessor::VideoProcessorEncodeCompleteCallback::OnEncodedImage

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 100 · function

```
Result webrtc::test::VideoProcessor::VideoProcessorEncodeCompleteCallback::OnEncodedImage(const webrtc::EncodedImage & encoded_image,const webrtc::CodecSpecificInfo * codec_specific_info)
```

AST · строки 100–117

```
103 Вызывает RTC_CHECK(codec_specific_info)
106 Если (!task_queue_->IsCurrent())
107   Объявляет — VideoProcessor* video_processor = video_processor_;
108   Вызывает task_queue_->PostTask([video_processor, encoded_image, codec_specific_info = *codec_specific_info] { video_processor->FrameEncoded(encoded_image, codec_specific_info); })
112   Возвращает Result(Result::OK, 0)
115 Вызывает video_processor_->FrameEncoded(encoded_image, *codec_specific_info)
116 Возвращает Result(Result::OK, 0)
```

<a id="sym-2014967"></a>

## webrtc::test::VideoProcessor::VideoProcessorEncodeCompleteCallback::OnEncodedImage::__anon2ddc12e20102

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 109 · function

```
webrtc::test::VideoProcessor::VideoProcessorEncodeCompleteCallback::OnEncodedImage::__anon2ddc12e20102
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [video_processor, encoded_image, codec_specific_info = *codec_specific_info]
110 Вызывает video_processor->FrameEncoded(encoded_image, codec_specific_info)
```

<a id="sym-2014968"></a>

## webrtc::test::VideoProcessor::VideoProcessorDecodeCompleteCallback::VideoProcessorDecodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 127 · function

```
webrtc::test::VideoProcessor::VideoProcessorDecodeCompleteCallback::VideoProcessorDecodeCompleteCallback(VideoProcessor * video_processor,size_t simulcast_svc_idx)
```

AST · строки 127–135

```
130 Инициализирует — : video_processor_(video_processor), simulcast_svc_idx_(simulcast_svc_idx), task_queue_(TaskQueueBase::Current())
133 Вызывает RTC_DCHECK(video_processor_)
134 Вызывает RTC_DCHECK(task_queue_)
```

<a id="sym-2014969"></a>

## webrtc::test::VideoProcessor::VideoProcessorDecodeCompleteCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 137 · prototype

```
int32_t webrtc::test::VideoProcessor::VideoProcessorDecodeCompleteCallback::Decoded(webrtc::VideoFrame & image)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014970"></a>

## webrtc::test::VideoProcessor::VideoProcessorDecodeCompleteCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 139 · function

```
int32_t webrtc::test::VideoProcessor::VideoProcessorDecodeCompleteCallback::Decoded(webrtc::VideoFrame & image,int64_t decode_time_ms)
```

Возвращает результат Decoded с аргументами image. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Decoded(image)
```

<a id="sym-2014971"></a>

## webrtc::test::VideoProcessor::VideoProcessorDecodeCompleteCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 144 · function

```
void webrtc::test::VideoProcessor::VideoProcessorDecodeCompleteCallback::Decoded(webrtc::VideoFrame & image,absl::optional<int32_t> decode_time_ms,absl::optional<uint8_t> qp)
```

Передаёт управление Decoded с аргументами image. Сам вызов записан как отдельная инструкция.

AST · строки 144–148

```
147 Вызывает Decoded(image)
```

<a id="sym-2014972"></a>

## webrtc::test::VideoProcessor::FrameEncoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 157 · prototype

```
void webrtc::test::VideoProcessor::FrameEncoded(const webrtc::EncodedImage & encoded_image,const webrtc::CodecSpecificInfo & codec_specific)
```

Комментарий исходника

```
Invoked by the callback adapter when a frame has completed encoding.
```

<a id="sym-2014973"></a>

## webrtc::test::VideoProcessor::FrameDecoded

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 161 · prototype

```
void webrtc::test::VideoProcessor::FrameDecoded(const webrtc::VideoFrame & image,size_t simulcast_svc_idx)
```

Комментарий исходника

```
Invoked by the callback adapter when a frame has completed decoding.
```

<a id="sym-2014974"></a>

## webrtc::test::VideoProcessor::DecodeFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 163 · prototype

```
void webrtc::test::VideoProcessor::DecodeFrame(const EncodedImage & encoded_image,size_t simulcast_svc_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014975"></a>

## webrtc::test::VideoProcessor::BuildAndStoreSuperframe

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 167 · prototype

```
const webrtc::EncodedImage * webrtc::test::VideoProcessor::BuildAndStoreSuperframe(const EncodedImage & encoded_image,VideoCodecType codec,size_t frame_number,size_t simulcast_svc_idx,bool inter_layer_predicted)
```

Комментарий исходника

```
In order to supply the SVC decoders with super frames containing all
lower layer frames, we merge and store the layer frames in this method.
```

<a id="sym-2014976"></a>

## webrtc::test::VideoProcessor::CalcFrameQuality

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 174 · prototype

```
void webrtc::test::VideoProcessor::CalcFrameQuality(const I420BufferInterface & decoded_frame,FrameStatistics * frame_stat)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014977"></a>

## webrtc::test::VideoProcessor::WriteDecodedFrame

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 177 · prototype

```
void webrtc::test::VideoProcessor::WriteDecodedFrame(const I420BufferInterface & decoded_frame,FrameWriter & frame_writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014978"></a>

## webrtc::test::VideoProcessor::HandleTailDrops

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 180 · prototype

```
void webrtc::test::VideoProcessor::HandleTailDrops()
```

Реализация для этой записи пока не установлена.

<a id="sym-2014979"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 194 · prototype

```
VideoBitrateAllocation bitrate_allocation_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014980"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 195 · prototype

```
double framerate_fps_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014981"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 213 · prototype

```
std::map<size_t,VideoFrame> input_frames_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Input frames are used as reference for frame quality evaluations.
Async codecs might queue frames. To handle that we keep input frame
and release it after corresponding coded frame is decoded and quality
measurement is done.
frame_number -> frame.
```

<a id="sym-2014982"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 221 · prototype

```
std::vector<EncodedImage> merged_encoded_frames_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014983"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 232 · prototype

```
size_t last_inputed_frame_num_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Metadata for inputed/encoded/decoded frames. Used for frame identification,
frame drop detection, etc. We assume that encoded/decoded frames are
ordered within each simulcast/spatial layer, but we do not make any
assumptions of frame ordering between layers.
```

<a id="sym-2014984"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 233 · prototype

```
size_t last_inputed_timestamp_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014985"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 235 · prototype

```
std::vector<bool> first_encoded_frame_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
simulcast_svc_idx -> encode status.
```

<a id="sym-2014986"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 237 · prototype

```
std::vector<size_t> last_encoded_frame_num_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
simulcast_svc_idx -> frame_number.
```

<a id="sym-2014987"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 239 · prototype

```
std::vector<bool> first_decoded_frame_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
simulcast_svc_idx -> decode status.
```

<a id="sym-2014988"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 241 · prototype

```
std::vector<size_t> last_decoded_frame_num_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
simulcast_svc_idx -> frame_number.
```

<a id="sym-2014989"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 244 · prototype

```
std::vector<rtc::scoped_refptr<I420Buffer>> last_decoded_frame_buffer_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2014990"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 249 · prototype

```
int64_t post_encode_time_ns_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Time spent in frame encode callback. It is accumulated for layers and
reset when frame encode starts. When next layer is encoded post-encode time
is substracted from measured encode time. Thus we get pure encode time.
```

<a id="sym-2014991"></a>

## webrtc::test::VideoProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/test/videoprocessor.h, строка 252 · prototype

```
bool is_finalized_ webrtc::test::VideoProcessor::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Indicates whether Finalize() was called or not.
```

<a id="sym-2014992"></a>

## webrtc::DefaultTemporalLayers::DefaultTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 36 · prototype

```
webrtc::DefaultTemporalLayers::DefaultTemporalLayers(int number_of_temporal_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014993"></a>

## webrtc::DefaultTemporalLayers::SetQpLimits

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 39 · prototype

```
void webrtc::DefaultTemporalLayers::SetQpLimits(size_t stream_index,int min_qp,int max_qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014994"></a>

## webrtc::DefaultTemporalLayers::StreamCount

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 41 · prototype

```
size_t webrtc::DefaultTemporalLayers::StreamCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014995"></a>

## webrtc::DefaultTemporalLayers::SupportsEncoderFrameDropping

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 43 · prototype

```
bool webrtc::DefaultTemporalLayers::SupportsEncoderFrameDropping(size_t stream_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2014996"></a>

## webrtc::DefaultTemporalLayers::NextFrameConfig

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 47 · prototype

```
Vp8FrameConfig webrtc::DefaultTemporalLayers::NextFrameConfig(size_t stream_index,uint32_t timestamp)
```

Комментарий исходника

```
Returns the recommended VP8 encode flags needed. May refresh the decoder
and/or update the reference buffers.
```

<a id="sym-2014997"></a>

## webrtc::DefaultTemporalLayers::OnRatesUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 51 · prototype

```
void webrtc::DefaultTemporalLayers::OnRatesUpdated(size_t stream_index,const std::vector<uint32_t> & bitrates_bps,int framerate_fps)
```

Комментарий исходника

```
New target bitrate, per temporal layer.
```

<a id="sym-2014998"></a>

## webrtc::DefaultTemporalLayers::UpdateConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 55 · prototype

```
Vp8EncoderConfig webrtc::DefaultTemporalLayers::UpdateConfiguration(size_t stream_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2014999"></a>

## webrtc::DefaultTemporalLayers::OnEncodeDone

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 60 · prototype

```
void webrtc::DefaultTemporalLayers::OnEncodeDone(size_t stream_index,uint32_t rtp_timestamp,size_t size_bytes,bool is_keyframe,int qp,CodecSpecificInfo * info)
```

Комментарий исходника

```
Callbacks methods on frame completion. OnEncodeDone() or OnFrameDropped()
should be called once for each NextFrameConfig() call (using the RTP
timestamp as ID), and the calls MUST be in the same order.
```

<a id="sym-2015000"></a>

## webrtc::DefaultTemporalLayers::OnFrameDropped

Source/ThirdParty/WebRTC/5414/Include/modules/video_coding/codecs/vp8/default_temporal_layers.h, строка 66 · prototype

```
void webrtc::DefaultTemporalLayers::OnFrameDropped(size_t stream_index,uint32_t rtp_timestamp)
```

Реализация для этой записи пока не установлена.

