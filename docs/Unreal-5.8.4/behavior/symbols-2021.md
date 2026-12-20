# Записи 2020001–2021000

[По модулям](README.md) · [Предыдущий том](symbols-2020.md) · [Следующий том](symbols-2022.md)

<a id="sym-2020001"></a>

## webrtc::RtpTransportInternal::SendRtpPacket

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 74 · prototype

```
bool webrtc::RtpTransportInternal::SendRtpPacket(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options,int flags)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020002"></a>

## webrtc::RtpTransportInternal::SendRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 78 · prototype

```
bool webrtc::RtpTransportInternal::SendRtcpPacket(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options,int flags)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020003"></a>

## webrtc::RtpTransportInternal::UpdateRtpHeaderExtensionMap

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 92 · prototype

```
void webrtc::RtpTransportInternal::UpdateRtpHeaderExtensionMap(const cricket::RtpHeaderExtensions & header_extensions)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020004"></a>

## webrtc::RtpTransportInternal::IsSrtpActive

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 95 · prototype

```
bool webrtc::RtpTransportInternal::IsSrtpActive() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020005"></a>

## webrtc::RtpTransportInternal::RegisterRtpDemuxerSink

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 97 · prototype

```
bool webrtc::RtpTransportInternal::RegisterRtpDemuxerSink(const RtpDemuxerCriteria & criteria,RtpPacketSinkInterface * sink)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020006"></a>

## webrtc::RtpTransportInternal::UnregisterRtpDemuxerSink

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 100 · prototype

```
bool webrtc::RtpTransportInternal::UnregisterRtpDemuxerSink(RtpPacketSinkInterface * sink)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020007"></a>

## webrtc::SctpDataChannelControllerInterface::SendData

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 43 · prototype

```
bool webrtc::SctpDataChannelControllerInterface::SendData(int sid,const SendDataParams & params,const rtc::CopyOnWriteBuffer & payload,cricket::SendDataResult * result)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020008"></a>

## webrtc::SctpDataChannelControllerInterface::ConnectDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 48 · prototype

```
bool webrtc::SctpDataChannelControllerInterface::ConnectDataChannel(SctpDataChannel * data_channel)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020009"></a>

## webrtc::SctpDataChannelControllerInterface::DisconnectDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 50 · prototype

```
void webrtc::SctpDataChannelControllerInterface::DisconnectDataChannel(SctpDataChannel * data_channel)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020010"></a>

## webrtc::SctpDataChannelControllerInterface::AddSctpDataStream

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 52 · prototype

```
void webrtc::SctpDataChannelControllerInterface::AddSctpDataStream(int sid)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020011"></a>

## webrtc::SctpDataChannelControllerInterface::RemoveSctpDataStream

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 55 · prototype

```
void webrtc::SctpDataChannelControllerInterface::RemoveSctpDataStream(int sid)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020012"></a>

## webrtc::SctpDataChannelControllerInterface::ReadyToSendData

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 57 · prototype

```
bool webrtc::SctpDataChannelControllerInterface::ReadyToSendData() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020013"></a>

## webrtc::SctpDataChannelControllerInterface::~SctpDataChannelControllerInterface

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 60 · function

```
webrtc::SctpDataChannelControllerInterface::~SctpDataChannelControllerInterface()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-2020014"></a>

## webrtc::InternalDataChannelInit::InternalDataChannelInit

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 68 · function

```
webrtc::InternalDataChannelInit::InternalDataChannelInit()
```

AST · строки 68–68

```
68 Инициализирует — : open_handshake_role(kOpener)
68 Пустое тело функции.
```

<a id="sym-2020015"></a>

## webrtc::InternalDataChannelInit::InternalDataChannelInit

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 69 · prototype

```
webrtc::InternalDataChannelInit::InternalDataChannelInit(const DataChannelInit & base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020016"></a>

## webrtc::SctpSidAllocator::AllocateSid

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 80 · prototype

```
bool webrtc::SctpSidAllocator::AllocateSid(rtc::SSLRole role,int * sid)
```

Комментарий исходника

```
Gets the first unused odd/even id based on the DTLS role. If `role` is
SSL_CLIENT, the allocated id starts from 0 and takes even numbers;
otherwise, the id starts from 1 and takes odd numbers.
Returns false if no ID can be allocated.
```

<a id="sym-2020017"></a>

## webrtc::SctpSidAllocator::ReserveSid

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 83 · prototype

```
bool webrtc::SctpSidAllocator::ReserveSid(int sid)
```

Комментарий исходника

```
Attempts to reserve a specific sid. Returns false if it's unavailable.
```

<a id="sym-2020018"></a>

## webrtc::SctpSidAllocator::ReleaseSid

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 86 · prototype

```
void webrtc::SctpSidAllocator::ReleaseSid(int sid)
```

Комментарий исходника

```
Indicates that `sid` isn't in use any more, and is thus available again.
```

<a id="sym-2020019"></a>

## webrtc::SctpSidAllocator::IsSidAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 90 · prototype

```
bool webrtc::SctpSidAllocator::IsSidAvailable(int sid) const
```

Комментарий исходника

```
Checks if `sid` is available to be assigned to a new SCTP data channel.
```

<a id="sym-2020020"></a>

## webrtc::SctpDataChannel::Create

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 122 · prototype

```
rtc::scoped_refptr<SctpDataChannel> webrtc::SctpDataChannel::Create(SctpDataChannelControllerInterface * controller,const std::string & label,const InternalDataChannelInit & config,rtc::Thread * signaling_thread,rtc::Thread * network_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020021"></a>

## webrtc::SctpDataChannel::CreateProxy

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 131 · prototype

```
rtc::scoped_refptr<DataChannelInterface> webrtc::SctpDataChannel::CreateProxy(rtc::scoped_refptr<SctpDataChannel> channel)
```

Комментарий исходника

```
Instantiates an API proxy for a SctpDataChannel instance that will be
handed out to external callers.
```

<a id="sym-2020022"></a>

## webrtc::SctpDataChannel::DetachFromController

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 135 · prototype

```
void webrtc::SctpDataChannel::DetachFromController()
```

Комментарий исходника

```
Invalidate the link to the controller (DataChannelController);
```

<a id="sym-2020023"></a>

## webrtc::SctpDataChannel::RegisterObserver

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 137 · prototype

```
void webrtc::SctpDataChannel::RegisterObserver(DataChannelObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020024"></a>

## webrtc::SctpDataChannel::UnregisterObserver

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 138 · prototype

```
void webrtc::SctpDataChannel::UnregisterObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020025"></a>

## webrtc::SctpDataChannel::label

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 140 · function

```
std::string webrtc::SctpDataChannel::label() const
```

AST · строки 140–140

```
140 Возвращает label_
```

<a id="sym-2020026"></a>

## webrtc::SctpDataChannel::reliable

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 141 · prototype

```
bool webrtc::SctpDataChannel::reliable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020027"></a>

## webrtc::SctpDataChannel::ordered

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 142 · function

```
bool webrtc::SctpDataChannel::ordered() const
```

AST · строки 142–142

```
142 Возвращает config_.ordered
```

<a id="sym-2020028"></a>

## webrtc::SctpDataChannel::maxRetransmitTime

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 144 · function

```
uint16_t webrtc::SctpDataChannel::maxRetransmitTime() const
```

AST · строки 144–147

```
145 Возвращает config_.maxRetransmitTime ? *config_.maxRetransmitTime : static_cast<uint16_t>(-1)
```

<a id="sym-2020029"></a>

## webrtc::SctpDataChannel::maxRetransmits

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 148 · function

```
uint16_t webrtc::SctpDataChannel::maxRetransmits() const
```

AST · строки 148–151

```
149 Возвращает config_.maxRetransmits ? *config_.maxRetransmits : static_cast<uint16_t>(-1)
```

<a id="sym-2020030"></a>

## webrtc::SctpDataChannel::maxPacketLifeTime

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 152 · function

```
absl::optional<int> webrtc::SctpDataChannel::maxPacketLifeTime() const
```

AST · строки 152–154

```
153 Возвращает config_.maxRetransmitTime
```

<a id="sym-2020031"></a>

## webrtc::SctpDataChannel::maxRetransmitsOpt

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 155 · function

```
absl::optional<int> webrtc::SctpDataChannel::maxRetransmitsOpt() const
```

AST · строки 155–157

```
156 Возвращает config_.maxRetransmits
```

<a id="sym-2020032"></a>

## webrtc::SctpDataChannel::protocol

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 158 · function

```
std::string webrtc::SctpDataChannel::protocol() const
```

AST · строки 158–158

```
158 Возвращает config_.protocol
```

<a id="sym-2020033"></a>

## webrtc::SctpDataChannel::negotiated

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 159 · function

```
bool webrtc::SctpDataChannel::negotiated() const
```

AST · строки 159–159

```
159 Возвращает config_.negotiated
```

<a id="sym-2020034"></a>

## webrtc::SctpDataChannel::id

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 160 · function

```
int webrtc::SctpDataChannel::id() const
```

AST · строки 160–160

```
160 Возвращает config_.id
```

<a id="sym-2020035"></a>

## webrtc::SctpDataChannel::priority

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 161 · function

```
Priority webrtc::SctpDataChannel::priority() const
```

AST · строки 161–163

```
162 Возвращает config_.priority ? *config_.priority : Priority::kLow
```

<a id="sym-2020036"></a>

## webrtc::SctpDataChannel::internal_id

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 165 · function

```
int webrtc::SctpDataChannel::internal_id() const
```

AST · строки 165–165

```
165 Возвращает internal_id_
```

<a id="sym-2020037"></a>

## webrtc::SctpDataChannel::buffered_amount

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 167 · prototype

```
uint64_t webrtc::SctpDataChannel::buffered_amount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020038"></a>

## webrtc::SctpDataChannel::Close

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 168 · prototype

```
void webrtc::SctpDataChannel::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020039"></a>

## webrtc::SctpDataChannel::state

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 169 · prototype

```
DataState webrtc::SctpDataChannel::state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020040"></a>

## webrtc::SctpDataChannel::error

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 170 · prototype

```
RTCError webrtc::SctpDataChannel::error() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020041"></a>

## webrtc::SctpDataChannel::messages_sent

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 171 · prototype

```
uint32_t webrtc::SctpDataChannel::messages_sent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020042"></a>

## webrtc::SctpDataChannel::bytes_sent

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 172 · prototype

```
uint64_t webrtc::SctpDataChannel::bytes_sent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020043"></a>

## webrtc::SctpDataChannel::messages_received

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 173 · prototype

```
uint32_t webrtc::SctpDataChannel::messages_received() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020044"></a>

## webrtc::SctpDataChannel::bytes_received

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 174 · prototype

```
uint64_t webrtc::SctpDataChannel::bytes_received() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020045"></a>

## webrtc::SctpDataChannel::Send

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 175 · prototype

```
bool webrtc::SctpDataChannel::Send(const DataBuffer & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020046"></a>

## webrtc::SctpDataChannel::CloseAbruptlyWithError

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 180 · prototype

```
void webrtc::SctpDataChannel::CloseAbruptlyWithError(RTCError error)
```

Комментарий исходника

```
Close immediately, ignoring any queued data or closing procedure.
This is called when the underlying SctpTransport is being destroyed.
It is also called by the PeerConnection if SCTP ID assignment fails.
```

<a id="sym-2020047"></a>

## webrtc::SctpDataChannel::CloseAbruptlyWithDataChannelFailure

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 182 · prototype

```
void webrtc::SctpDataChannel::CloseAbruptlyWithDataChannelFailure(const std::string & message)
```

Комментарий исходника

```
Specializations of CloseAbruptlyWithError
```

<a id="sym-2020048"></a>

## webrtc::SctpDataChannel::OnTransportReady

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 192 · prototype

```
void webrtc::SctpDataChannel::OnTransportReady(bool writable)
```

Комментарий исходника

```
Called when the SctpTransport's ready to use. That can happen when we've
finished negotiation, or if the channel was created after negotiation has
already finished.
```

<a id="sym-2020049"></a>

## webrtc::SctpDataChannel::OnDataReceived

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 194 · prototype

```
void webrtc::SctpDataChannel::OnDataReceived(const cricket::ReceiveDataParams & params,const rtc::CopyOnWriteBuffer & payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020050"></a>

## webrtc::SctpDataChannel::SetSctpSid

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 199 · prototype

```
void webrtc::SctpDataChannel::SetSctpSid(int sid)
```

Комментарий исходника

```
Sets the SCTP sid and adds to transport layer if not set yet. Should only
be called once.
```

<a id="sym-2020051"></a>

## webrtc::SctpDataChannel::OnClosingProcedureStartedRemotely

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 202 · prototype

```
void webrtc::SctpDataChannel::OnClosingProcedureStartedRemotely(int sid)
```

Комментарий исходника

```
The remote side started the closing procedure by resetting its outgoing
stream (our incoming stream). Sets state to kClosing.
```

<a id="sym-2020052"></a>

## webrtc::SctpDataChannel::OnClosingProcedureComplete

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 206 · prototype

```
void webrtc::SctpDataChannel::OnClosingProcedureComplete(int sid)
```

Комментарий исходника

```
The closing procedure is complete; both incoming and outgoing stream
resets are done and the channel can transition to kClosed. Called
asynchronously after RemoveSctpDataStream.
```

<a id="sym-2020053"></a>

## webrtc::SctpDataChannel::OnTransportChannelCreated

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 209 · prototype

```
void webrtc::SctpDataChannel::OnTransportChannelCreated()
```

Комментарий исходника

```
Called when the transport channel is created.
Only needs to be called for SCTP data channels.
```

<a id="sym-2020054"></a>

## webrtc::SctpDataChannel::OnTransportChannelClosed

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 213 · prototype

```
void webrtc::SctpDataChannel::OnTransportChannelClosed(RTCError error)
```

Комментарий исходника

```
Called when the transport channel is unusable.
This method makes sure the DataChannel is disconnected and changes state
to kClosed.
```

<a id="sym-2020055"></a>

## webrtc::SctpDataChannel::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 215 · prototype

```
DataChannelStats webrtc::SctpDataChannel::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020056"></a>

## webrtc::SctpDataChannel::ResetInternalIdAllocatorForTesting

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 225 · prototype

```
void webrtc::SctpDataChannel::ResetInternalIdAllocatorForTesting(int new_value)
```

Комментарий исходника

```
Reset the allocator for internal ID values for testing, so that
the internal IDs generated are predictable. Test only.
```

<a id="sym-2020057"></a>

## webrtc::SctpDataChannel::SctpDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 228 · prototype

```
webrtc::SctpDataChannel::SctpDataChannel(const InternalDataChannelInit & config,SctpDataChannelControllerInterface * client,const std::string & label,rtc::Thread * signaling_thread,rtc::Thread * network_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020058"></a>

## webrtc::SctpDataChannel::Init

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 245 · prototype

```
bool webrtc::SctpDataChannel::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020059"></a>

## webrtc::SctpDataChannel::UpdateState

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 246 · prototype

```
void webrtc::SctpDataChannel::UpdateState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020060"></a>

## webrtc::SctpDataChannel::SetState

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 247 · prototype

```
void webrtc::SctpDataChannel::SetState(DataState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020061"></a>

## webrtc::SctpDataChannel::DisconnectFromTransport

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 248 · prototype

```
void webrtc::SctpDataChannel::DisconnectFromTransport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020062"></a>

## webrtc::SctpDataChannel::DeliverQueuedReceivedData

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 250 · prototype

```
void webrtc::SctpDataChannel::DeliverQueuedReceivedData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020063"></a>

## webrtc::SctpDataChannel::SendQueuedDataMessages

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 252 · prototype

```
void webrtc::SctpDataChannel::SendQueuedDataMessages()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020064"></a>

## webrtc::SctpDataChannel::SendDataMessage

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 253 · prototype

```
bool webrtc::SctpDataChannel::SendDataMessage(const DataBuffer & buffer,bool queue_if_blocked)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020065"></a>

## webrtc::SctpDataChannel::QueueSendDataMessage

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 254 · prototype

```
bool webrtc::SctpDataChannel::QueueSendDataMessage(const DataBuffer & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020066"></a>

## webrtc::SctpDataChannel::SendQueuedControlMessages

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 256 · prototype

```
void webrtc::SctpDataChannel::SendQueuedControlMessages()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020067"></a>

## webrtc::SctpDataChannel::QueueControlMessage

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 257 · prototype

```
void webrtc::SctpDataChannel::QueueControlMessage(const rtc::CopyOnWriteBuffer & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020068"></a>

## webrtc::SctpDataChannel::SendControlMessage

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 258 · prototype

```
bool webrtc::SctpDataChannel::SendControlMessage(const rtc::CopyOnWriteBuffer & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020069"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 265 · prototype

```
DataChannelObserver * observer_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020070"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 266 · prototype

```
DataState state_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020071"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 267 · prototype

```
RTCError error_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020072"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 268 · prototype

```
uint32_t messages_sent_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020073"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 269 · prototype

```
uint64_t bytes_sent_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020074"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 270 · prototype

```
uint32_t messages_received_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020075"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 271 · prototype

```
uint64_t bytes_received_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020076"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 273 · prototype

```
SctpDataChannelControllerInterface * const controller_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020077"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 274 · prototype

```
bool controller_detached_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020078"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 275 · prototype

```
HandshakeState handshake_state_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020079"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 277 · prototype

```
bool connected_to_transport_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020080"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 278 · prototype

```
bool writable_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020081"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 280 · prototype

```
bool started_closing_procedure_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Did we already start the graceful SCTP closing procedure?
```

<a id="sym-2020082"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 283 · prototype

```
PacketQueue queued_control_data_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Control messages that always have to get sent out before any queued
data.
```

<a id="sym-2020083"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 284 · prototype

```
PacketQueue queued_received_data_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020084"></a>

## webrtc::SctpDataChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 285 · prototype

```
PacketQueue queued_send_data_ webrtc::SctpDataChannel::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020085"></a>

## webrtc::DowncastProxiedDataChannelInterfaceToSctpDataChannelForTesting

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_data_channel.h, строка 290 · prototype

```
SctpDataChannel * webrtc::DowncastProxiedDataChannelInterfaceToSctpDataChannelForTesting(DataChannelInterface * channel)
```

Комментарий исходника

```
Downcast a PeerConnectionInterface that points to a proxy object
to its underlying SctpDataChannel object. For testing only.
```

<a id="sym-2020086"></a>

## webrtc::SctpTransport::SctpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 38 · prototype

```
webrtc::SctpTransport::SctpTransport(std::unique_ptr<cricket::SctpTransportInternal> internal)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020087"></a>

## webrtc::SctpTransport::dtls_transport

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 42 · prototype

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::SctpTransport::dtls_transport() const
```

Комментарий исходника

```
SctpTransportInterface
```

<a id="sym-2020088"></a>

## webrtc::SctpTransport::Information

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 43 · prototype

```
SctpTransportInformation webrtc::SctpTransport::Information() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020089"></a>

## webrtc::SctpTransport::RegisterObserver

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 44 · prototype

```
void webrtc::SctpTransport::RegisterObserver(SctpTransportObserverInterface * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020090"></a>

## webrtc::SctpTransport::UnregisterObserver

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 45 · prototype

```
void webrtc::SctpTransport::UnregisterObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020091"></a>

## webrtc::SctpTransport::OpenChannel

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 48 · prototype

```
RTCError webrtc::SctpTransport::OpenChannel(int channel_id)
```

Комментарий исходника

```
DataChannelTransportInterface
```

<a id="sym-2020092"></a>

## webrtc::SctpTransport::SendData

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 49 · prototype

```
RTCError webrtc::SctpTransport::SendData(int channel_id,const SendDataParams & params,const rtc::CopyOnWriteBuffer & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020093"></a>

## webrtc::SctpTransport::CloseChannel

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 52 · prototype

```
RTCError webrtc::SctpTransport::CloseChannel(int channel_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020094"></a>

## webrtc::SctpTransport::SetDataSink

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 53 · prototype

```
void webrtc::SctpTransport::SetDataSink(DataChannelSink * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020095"></a>

## webrtc::SctpTransport::IsReadyToSend

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 54 · prototype

```
bool webrtc::SctpTransport::IsReadyToSend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020096"></a>

## webrtc::SctpTransport::Clear

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 57 · prototype

```
void webrtc::SctpTransport::Clear()
```

Комментарий исходника

```
Internal functions
```

<a id="sym-2020097"></a>

## webrtc::SctpTransport::SetDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 58 · prototype

```
void webrtc::SctpTransport::SetDtlsTransport(rtc::scoped_refptr<DtlsTransport>)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020098"></a>

## webrtc::SctpTransport::Start

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 61 · prototype

```
void webrtc::SctpTransport::Start(int local_port,int remote_port,int max_message_size)
```

Комментарий исходника

```
Initialize the cricket::SctpTransport. This can be called from
the signaling thread.
```

<a id="sym-2020099"></a>

## webrtc::SctpTransport::internal

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 66 · function

```
cricket::SctpTransportInternal * webrtc::SctpTransport::internal()
```

AST · строки 66–69

```
67 Вызывает RTC_DCHECK_RUN_ON(owner_thread_)
68 Возвращает internal_sctp_transport_.get()
```

<a id="sym-2020100"></a>

## webrtc::SctpTransport::internal

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 71 · function

```
const cricket::SctpTransportInternal * webrtc::SctpTransport::internal() const
```

AST · строки 71–74

```
72 Вызывает RTC_DCHECK_RUN_ON(owner_thread_)
73 Возвращает internal_sctp_transport_.get()
```

<a id="sym-2020101"></a>

## webrtc::SctpTransport::UpdateInformation

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 80 · prototype

```
void webrtc::SctpTransport::UpdateInformation(SctpTransportState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020102"></a>

## webrtc::SctpTransport::OnInternalReadyToSendData

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 81 · prototype

```
void webrtc::SctpTransport::OnInternalReadyToSendData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020103"></a>

## webrtc::SctpTransport::OnAssociationChangeCommunicationUp

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 82 · prototype

```
void webrtc::SctpTransport::OnAssociationChangeCommunicationUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020104"></a>

## webrtc::SctpTransport::OnInternalClosingProcedureStartedRemotely

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 83 · prototype

```
void webrtc::SctpTransport::OnInternalClosingProcedureStartedRemotely(int sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020105"></a>

## webrtc::SctpTransport::OnInternalClosingProcedureComplete

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 84 · prototype

```
void webrtc::SctpTransport::OnInternalClosingProcedureComplete(int sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020106"></a>

## webrtc::SctpTransport::OnDtlsStateChange

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 85 · prototype

```
void webrtc::SctpTransport::OnDtlsStateChange(cricket::DtlsTransportInternal * transport,DtlsTransportState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020107"></a>

## webrtc::SctpTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 91 · prototype

```
SctpTransportInformation info_ webrtc::SctpTransport::RTC_GUARDED_BY(owner_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020108"></a>

## webrtc::SctpTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 93 · prototype

```
std::unique_ptr<cricket::SctpTransportInternal> internal_sctp_transport_ webrtc::SctpTransport::RTC_GUARDED_BY(owner_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020109"></a>

## webrtc::SctpTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 94 · prototype

```
SctpTransportObserverInterface * observer_ webrtc::SctpTransport::RTC_GUARDED_BY(owner_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020110"></a>

## webrtc::SctpTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_transport.h, строка 97 · prototype

```
rtc::scoped_refptr<DtlsTransport> dtls_transport_ webrtc::SctpTransport::RTC_GUARDED_BY(owner_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020111"></a>

## webrtc::IsOpenMessage

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_utils.h, строка 29 · prototype

```
bool webrtc::IsOpenMessage(const rtc::CopyOnWriteBuffer & payload)
```

Комментарий исходника

```
Read the message type and return true if it's an OPEN message.
```

<a id="sym-2020112"></a>

## webrtc::ParseDataChannelOpenMessage

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_utils.h, строка 31 · prototype

```
bool webrtc::ParseDataChannelOpenMessage(const rtc::CopyOnWriteBuffer & payload,std::string * label,DataChannelInit * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020113"></a>

## webrtc::ParseDataChannelOpenAckMessage

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_utils.h, строка 35 · prototype

```
bool webrtc::ParseDataChannelOpenAckMessage(const rtc::CopyOnWriteBuffer & payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020114"></a>

## webrtc::WriteDataChannelOpenMessage

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_utils.h, строка 37 · prototype

```
bool webrtc::WriteDataChannelOpenMessage(const std::string & label,const DataChannelInit & config,rtc::CopyOnWriteBuffer * payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020115"></a>

## webrtc::WriteDataChannelOpenAckMessage

Source/ThirdParty/WebRTC/5414/Include/pc/sctp_utils.h, строка 41 · prototype

```
void webrtc::WriteDataChannelOpenAckMessage(rtc::CopyOnWriteBuffer * payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020116"></a>

## webrtc::SdpOfferAnswerHandler::~SdpOfferAnswerHandler

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 77 · prototype

```
webrtc::SdpOfferAnswerHandler::~SdpOfferAnswerHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020117"></a>

## webrtc::SdpOfferAnswerHandler::Create

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 80 · prototype

```
std::unique_ptr<SdpOfferAnswerHandler> webrtc::SdpOfferAnswerHandler::Create(PeerConnectionSdpMethods * pc,const PeerConnectionInterface::RTCConfiguration & configuration,PeerConnectionDependencies & dependencies,ConnectionContext * context)
```

Комментарий исходника

```
Creates an SdpOfferAnswerHandler. Modifies dependencies.
```

<a id="sym-2020118"></a>

## webrtc::SdpOfferAnswerHandler::ResetSessionDescFactory

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 86 · function

```
void webrtc::SdpOfferAnswerHandler::ResetSessionDescFactory()
```

AST · строки 86–89

```
87 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
88 Вызывает webrtc_session_desc_factory_.reset()
```

<a id="sym-2020119"></a>

## webrtc::SdpOfferAnswerHandler::webrtc_session_desc_factory

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 90 · function

```
const WebRtcSessionDescriptionFactory * webrtc::SdpOfferAnswerHandler::webrtc_session_desc_factory() const
```

AST · строки 90–93

```
91 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
92 Возвращает webrtc_session_desc_factory_.get()
```

<a id="sym-2020120"></a>

## webrtc::SdpOfferAnswerHandler::Close

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 96 · prototype

```
void webrtc::SdpOfferAnswerHandler::Close()
```

Комментарий исходника

```
Change signaling state to Closed, and perform appropriate actions.
```

<a id="sym-2020121"></a>

## webrtc::SdpOfferAnswerHandler::PrepareForShutdown

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 99 · prototype

```
void webrtc::SdpOfferAnswerHandler::PrepareForShutdown()
```

Комментарий исходника

```
Called as part of destroying the owning PeerConnection.
```

<a id="sym-2020122"></a>

## webrtc::SdpOfferAnswerHandler::signaling_state

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 102 · prototype

```
PeerConnectionInterface::SignalingState webrtc::SdpOfferAnswerHandler::signaling_state() const
```

Комментарий исходника

```
Implementation of SdpStateProvider
```

<a id="sym-2020123"></a>

## webrtc::SdpOfferAnswerHandler::local_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 104 · prototype

```
const SessionDescriptionInterface * webrtc::SdpOfferAnswerHandler::local_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020124"></a>

## webrtc::SdpOfferAnswerHandler::remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 105 · prototype

```
const SessionDescriptionInterface * webrtc::SdpOfferAnswerHandler::remote_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020125"></a>

## webrtc::SdpOfferAnswerHandler::current_local_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 106 · prototype

```
const SessionDescriptionInterface * webrtc::SdpOfferAnswerHandler::current_local_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020126"></a>

## webrtc::SdpOfferAnswerHandler::current_remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 107 · prototype

```
const SessionDescriptionInterface * webrtc::SdpOfferAnswerHandler::current_remote_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020127"></a>

## webrtc::SdpOfferAnswerHandler::pending_local_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 109 · prototype

```
const SessionDescriptionInterface * webrtc::SdpOfferAnswerHandler::pending_local_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020128"></a>

## webrtc::SdpOfferAnswerHandler::pending_remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 110 · prototype

```
const SessionDescriptionInterface * webrtc::SdpOfferAnswerHandler::pending_remote_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020129"></a>

## webrtc::SdpOfferAnswerHandler::NeedsIceRestart

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 113 · prototype

```
bool webrtc::SdpOfferAnswerHandler::NeedsIceRestart(const std::string & content_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020130"></a>

## webrtc::SdpOfferAnswerHandler::IceRestartPending

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 114 · prototype

```
bool webrtc::SdpOfferAnswerHandler::IceRestartPending(const std::string & content_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020131"></a>

## webrtc::SdpOfferAnswerHandler::GetDtlsRole

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 115 · prototype

```
absl::optional<rtc::SSLRole> webrtc::SdpOfferAnswerHandler::GetDtlsRole(const std::string & mid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020132"></a>

## webrtc::SdpOfferAnswerHandler::RestartIce

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 118 · prototype

```
void webrtc::SdpOfferAnswerHandler::RestartIce()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020133"></a>

## webrtc::SdpOfferAnswerHandler::CreateOffer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 121 · prototype

```
void webrtc::SdpOfferAnswerHandler::CreateOffer(CreateSessionDescriptionObserver * observer,const PeerConnectionInterface::RTCOfferAnswerOptions & options)
```

Комментарий исходника

```
JSEP01
```

<a id="sym-2020134"></a>

## webrtc::SdpOfferAnswerHandler::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 124 · prototype

```
void webrtc::SdpOfferAnswerHandler::CreateAnswer(CreateSessionDescriptionObserver * observer,const PeerConnectionInterface::RTCOfferAnswerOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020135"></a>

## webrtc::SdpOfferAnswerHandler::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 128 · prototype

```
void webrtc::SdpOfferAnswerHandler::SetLocalDescription(std::unique_ptr<SessionDescriptionInterface> desc,rtc::scoped_refptr<SetLocalDescriptionObserverInterface> observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020136"></a>

## webrtc::SdpOfferAnswerHandler::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 131 · prototype

```
void webrtc::SdpOfferAnswerHandler::SetLocalDescription(rtc::scoped_refptr<SetLocalDescriptionObserverInterface> observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020137"></a>

## webrtc::SdpOfferAnswerHandler::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 133 · prototype

```
void webrtc::SdpOfferAnswerHandler::SetLocalDescription(SetSessionDescriptionObserver * observer,SessionDescriptionInterface * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020138"></a>

## webrtc::SdpOfferAnswerHandler::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 135 · prototype

```
void webrtc::SdpOfferAnswerHandler::SetLocalDescription(SetSessionDescriptionObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020139"></a>

## webrtc::SdpOfferAnswerHandler::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 137 · prototype

```
void webrtc::SdpOfferAnswerHandler::SetRemoteDescription(std::unique_ptr<SessionDescriptionInterface> desc,rtc::scoped_refptr<SetRemoteDescriptionObserverInterface> observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020140"></a>

## webrtc::SdpOfferAnswerHandler::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 140 · prototype

```
void webrtc::SdpOfferAnswerHandler::SetRemoteDescription(SetSessionDescriptionObserver * observer,SessionDescriptionInterface * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020141"></a>

## webrtc::SdpOfferAnswerHandler::GetConfiguration

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 143 · prototype

```
PeerConnectionInterface::RTCConfiguration webrtc::SdpOfferAnswerHandler::GetConfiguration()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020142"></a>

## webrtc::SdpOfferAnswerHandler::SetConfiguration

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 144 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::SetConfiguration(const PeerConnectionInterface::RTCConfiguration & configuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020143"></a>

## webrtc::SdpOfferAnswerHandler::AddIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 146 · prototype

```
bool webrtc::SdpOfferAnswerHandler::AddIceCandidate(const IceCandidateInterface * candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020144"></a>

## webrtc::SdpOfferAnswerHandler::AddIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 147 · prototype

```
void webrtc::SdpOfferAnswerHandler::AddIceCandidate(std::unique_ptr<IceCandidateInterface> candidate,std::function<void (RTCError)> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020145"></a>

## webrtc::SdpOfferAnswerHandler::RemoveIceCandidates

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 149 · prototype

```
bool webrtc::SdpOfferAnswerHandler::RemoveIceCandidates(const std::vector<cricket::Candidate> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020146"></a>

## webrtc::SdpOfferAnswerHandler::AddLocalIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 151 · prototype

```
void webrtc::SdpOfferAnswerHandler::AddLocalIceCandidate(const JsepIceCandidate * candidate)
```

Комментарий исходника

```
Adds a locally generated candidate to the local description.
```

<a id="sym-2020147"></a>

## webrtc::SdpOfferAnswerHandler::RemoveLocalIceCandidates

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 152 · prototype

```
void webrtc::SdpOfferAnswerHandler::RemoveLocalIceCandidates(const std::vector<cricket::Candidate> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020148"></a>

## webrtc::SdpOfferAnswerHandler::ShouldFireNegotiationNeededEvent

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 154 · prototype

```
bool webrtc::SdpOfferAnswerHandler::ShouldFireNegotiationNeededEvent(uint32_t event_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020149"></a>

## webrtc::SdpOfferAnswerHandler::AddStream

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 156 · prototype

```
bool webrtc::SdpOfferAnswerHandler::AddStream(MediaStreamInterface * local_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020150"></a>

## webrtc::SdpOfferAnswerHandler::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 157 · prototype

```
void webrtc::SdpOfferAnswerHandler::RemoveStream(MediaStreamInterface * local_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020151"></a>

## webrtc::SdpOfferAnswerHandler::is_caller

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 159 · prototype

```
absl::optional<bool> webrtc::SdpOfferAnswerHandler::is_caller()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020152"></a>

## webrtc::SdpOfferAnswerHandler::HasNewIceCredentials

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 160 · prototype

```
bool webrtc::SdpOfferAnswerHandler::HasNewIceCredentials()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020153"></a>

## webrtc::SdpOfferAnswerHandler::UpdateNegotiationNeeded

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 161 · prototype

```
void webrtc::SdpOfferAnswerHandler::UpdateNegotiationNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020154"></a>

## webrtc::SdpOfferAnswerHandler::DestroyAllChannels

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 164 · prototype

```
void webrtc::SdpOfferAnswerHandler::DestroyAllChannels()
```

Комментарий исходника

```
Destroys all BaseChannels and destroys the SCTP data channel, if present.
```

<a id="sym-2020155"></a>

## webrtc::SdpOfferAnswerHandler::local_streams

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 166 · prototype

```
rtc::scoped_refptr<StreamCollectionInterface> webrtc::SdpOfferAnswerHandler::local_streams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020156"></a>

## webrtc::SdpOfferAnswerHandler::remote_streams

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 167 · prototype

```
rtc::scoped_refptr<StreamCollectionInterface> webrtc::SdpOfferAnswerHandler::remote_streams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020157"></a>

## webrtc::SdpOfferAnswerHandler::initial_offerer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 169 · function

```
bool webrtc::SdpOfferAnswerHandler::initial_offerer()
```

AST · строки 169–175

```
170 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
171 Если (initial_offerer_)
172   Возвращает *initial_offerer_
174 Возвращает false
```

<a id="sym-2020158"></a>

## webrtc::SdpOfferAnswerHandler::SdpOfferAnswerHandler

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 201 · prototype

```
webrtc::SdpOfferAnswerHandler::SdpOfferAnswerHandler(PeerConnectionSdpMethods * pc,ConnectionContext * context)
```

Комментарий исходника

```
Only called by the Create() function.
```

<a id="sym-2020159"></a>

## webrtc::SdpOfferAnswerHandler::Initialize

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 205 · prototype

```
void webrtc::SdpOfferAnswerHandler::Initialize(const PeerConnectionInterface::RTCConfiguration & configuration,PeerConnectionDependencies & dependencies,ConnectionContext * context)
```

Комментарий исходника

```
Called from the `Create()` function. Can only be called
once. Modifies dependencies.
```

<a id="sym-2020160"></a>

## webrtc::SdpOfferAnswerHandler::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 210 · prototype

```
rtc::Thread * webrtc::SdpOfferAnswerHandler::signaling_thread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020161"></a>

## webrtc::SdpOfferAnswerHandler::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 211 · prototype

```
rtc::Thread * webrtc::SdpOfferAnswerHandler::network_thread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020162"></a>

## webrtc::SdpOfferAnswerHandler::mutable_local_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 214 · function

```
SessionDescriptionInterface * webrtc::SdpOfferAnswerHandler::mutable_local_description()
```

Границы Ctags · строки 214–218

```
216 Возвращает pending_local_description_ ? pending_local_description_.get() : current_local_description_.get()
```

<a id="sym-2020163"></a>

## webrtc::SdpOfferAnswerHandler::mutable_remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 219 · function

```
SessionDescriptionInterface * webrtc::SdpOfferAnswerHandler::mutable_remote_description()
```

Границы Ctags · строки 219–223

```
221 Возвращает pending_remote_description_ ? pending_remote_description_.get() : current_remote_description_.get()
```

<a id="sym-2020164"></a>

## webrtc::SdpOfferAnswerHandler::ApplyLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 227 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::ApplyLocalDescription(std::unique_ptr<SessionDescriptionInterface> desc,const std::map<std::string,const cricket::ContentGroup * > & bundle_groups_by_mid)
```

Комментарий исходника

```
Synchronous implementations of SetLocalDescription/SetRemoteDescription
that return an RTCError instead of invoking a callback.
```

<a id="sym-2020165"></a>

## webrtc::SdpOfferAnswerHandler::ApplyRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 231 · prototype

```
void webrtc::SdpOfferAnswerHandler::ApplyRemoteDescription(std::unique_ptr<RemoteDescriptionOperation> operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020166"></a>

## webrtc::SdpOfferAnswerHandler::ReplaceRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 234 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::ReplaceRemoteDescription(std::unique_ptr<SessionDescriptionInterface> desc,SdpType sdp_type,std::unique_ptr<SessionDescriptionInterface> * replaced_description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020167"></a>

## webrtc::SdpOfferAnswerHandler::ApplyRemoteDescriptionUpdateTransceiverState

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 241 · prototype

```
void webrtc::SdpOfferAnswerHandler::ApplyRemoteDescriptionUpdateTransceiverState(SdpType sdp_type)
```

Комментарий исходника

```
Part of ApplyRemoteDescription steps specific to Unified Plan.
```

<a id="sym-2020168"></a>

## webrtc::SdpOfferAnswerHandler::PlanBUpdateSendersAndReceivers

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 244 · prototype

```
void webrtc::SdpOfferAnswerHandler::PlanBUpdateSendersAndReceivers(const cricket::ContentInfo * audio_content,const cricket::AudioContentDescription * audio_desc,const cricket::ContentInfo * video_content,const cricket::VideoContentDescription * video_desc)
```

Комментарий исходника

```
Part of ApplyRemoteDescription steps specific to plan b.
```

<a id="sym-2020169"></a>

## webrtc::SdpOfferAnswerHandler::DoCreateOffer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 253 · prototype

```
void webrtc::SdpOfferAnswerHandler::DoCreateOffer(const PeerConnectionInterface::RTCOfferAnswerOptions & options,rtc::scoped_refptr<CreateSessionDescriptionObserver> observer)
```

Комментарий исходника

```
Implementation of the offer/answer exchange operations. These are chained
onto the `operations_chain_` when the public CreateOffer(), CreateAnswer(),
SetLocalDescription() and SetRemoteDescription() methods are invoked.
```

<a id="sym-2020170"></a>

## webrtc::SdpOfferAnswerHandler::DoCreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 256 · prototype

```
void webrtc::SdpOfferAnswerHandler::DoCreateAnswer(const PeerConnectionInterface::RTCOfferAnswerOptions & options,rtc::scoped_refptr<CreateSessionDescriptionObserver> observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020171"></a>

## webrtc::SdpOfferAnswerHandler::DoSetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 259 · prototype

```
void webrtc::SdpOfferAnswerHandler::DoSetLocalDescription(std::unique_ptr<SessionDescriptionInterface> desc,rtc::scoped_refptr<SetLocalDescriptionObserverInterface> observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020172"></a>

## webrtc::SdpOfferAnswerHandler::DoSetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 262 · prototype

```
void webrtc::SdpOfferAnswerHandler::DoSetRemoteDescription(std::unique_ptr<RemoteDescriptionOperation> operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020173"></a>

## webrtc::SdpOfferAnswerHandler::SetRemoteDescriptionPostProcess

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 266 · prototype

```
void webrtc::SdpOfferAnswerHandler::SetRemoteDescriptionPostProcess(bool was_answer)
```

Комментарий исходника

```
Called after a DoSetRemoteDescription operation completes.
```

<a id="sym-2020174"></a>

## webrtc::SdpOfferAnswerHandler::ChangeSignalingState

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 270 · prototype

```
void webrtc::SdpOfferAnswerHandler::ChangeSignalingState(PeerConnectionInterface::SignalingState signaling_state)
```

Комментарий исходника

```
Update the state, signaling if necessary.
```

<a id="sym-2020175"></a>

## webrtc::SdpOfferAnswerHandler::UpdateSessionState

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 273 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::UpdateSessionState(SdpType type,cricket::ContentSource source,const cricket::SessionDescription * description,const std::map<std::string,const cricket::ContentGroup * > & bundle_groups_by_mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020176"></a>

## webrtc::SdpOfferAnswerHandler::IsUnifiedPlan

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 280 · prototype

```
bool webrtc::SdpOfferAnswerHandler::IsUnifiedPlan() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020177"></a>

## webrtc::SdpOfferAnswerHandler::OnAudioTrackAdded

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 283 · prototype

```
void webrtc::SdpOfferAnswerHandler::OnAudioTrackAdded(AudioTrackInterface * track,MediaStreamInterface * stream)
```

Комментарий исходника

```
Signals from MediaStreamObserver.
```

<a id="sym-2020178"></a>

## webrtc::SdpOfferAnswerHandler::OnAudioTrackRemoved

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 286 · prototype

```
void webrtc::SdpOfferAnswerHandler::OnAudioTrackRemoved(AudioTrackInterface * track,MediaStreamInterface * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020179"></a>

## webrtc::SdpOfferAnswerHandler::OnVideoTrackAdded

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 289 · prototype

```
void webrtc::SdpOfferAnswerHandler::OnVideoTrackAdded(VideoTrackInterface * track,MediaStreamInterface * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020180"></a>

## webrtc::SdpOfferAnswerHandler::OnVideoTrackRemoved

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 292 · prototype

```
void webrtc::SdpOfferAnswerHandler::OnVideoTrackRemoved(VideoTrackInterface * track,MediaStreamInterface * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020181"></a>

## webrtc::SdpOfferAnswerHandler::Rollback

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 297 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::Rollback(SdpType desc_type)
```

Комментарий исходника

```
| desc_type | is the type of the description that caused the rollback.
```

<a id="sym-2020182"></a>

## webrtc::SdpOfferAnswerHandler::OnOperationsChainEmpty

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 298 · prototype

```
void webrtc::SdpOfferAnswerHandler::OnOperationsChainEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020183"></a>

## webrtc::SdpOfferAnswerHandler::SetAssociatedRemoteStreams

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 302 · prototype

```
void webrtc::SdpOfferAnswerHandler::SetAssociatedRemoteStreams(rtc::scoped_refptr<RtpReceiverInternal> receiver,const std::vector<std::string> & stream_ids,std::vector<rtc::scoped_refptr<MediaStreamInterface>> * added_streams,std::vector<rtc::scoped_refptr<MediaStreamInterface>> * removed_streams)
```

Комментарий исходника

```
Runs the algorithm **set the associated remote streams** specified in
https://w3c.github.io/webrtc-pc/#set-associated-remote-streams.
```

<a id="sym-2020184"></a>

## webrtc::SdpOfferAnswerHandler::CheckIfNegotiationIsNeeded

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 308 · prototype

```
bool webrtc::SdpOfferAnswerHandler::CheckIfNegotiationIsNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020185"></a>

## webrtc::SdpOfferAnswerHandler::GenerateNegotiationNeededEvent

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 309 · prototype

```
void webrtc::SdpOfferAnswerHandler::GenerateNegotiationNeededEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020186"></a>

## webrtc::SdpOfferAnswerHandler::ValidateSessionDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 311 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::ValidateSessionDescription(const SessionDescriptionInterface * sdesc,cricket::ContentSource source,const std::map<std::string,const cricket::ContentGroup * > & bundle_groups_by_mid)
```

Комментарий исходника

```
Helper method which verifies SDP.
```

<a id="sym-2020187"></a>

## webrtc::SdpOfferAnswerHandler::UpdateTransceiversAndDataChannels

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 319 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::UpdateTransceiversAndDataChannels(cricket::ContentSource source,const SessionDescriptionInterface & new_session,const SessionDescriptionInterface * old_local_description,const SessionDescriptionInterface * old_remote_description,const std::map<std::string,const cricket::ContentGroup * > & bundle_groups_by_mid)
```

Комментарий исходника

```
Updates the local RtpTransceivers according to the JSEP rules. Called as
part of setting the local/remote description.
```

<a id="sym-2020188"></a>

## webrtc::SdpOfferAnswerHandler::AssociateTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 330 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>>> webrtc::SdpOfferAnswerHandler::AssociateTransceiver(cricket::ContentSource source,SdpType type,size_t mline_index,const cricket::ContentInfo & content,const cricket::ContentInfo * old_local_content,const cricket::ContentInfo * old_remote_content)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020189"></a>

## webrtc::SdpOfferAnswerHandler::FindMediaSectionForTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 342 · prototype

```
const cricket::ContentInfo * webrtc::SdpOfferAnswerHandler::FindMediaSectionForTransceiver(const RtpTransceiver * transceiver,const SessionDescriptionInterface * sdesc) const
```

Комментарий исходника

```
Returns the media section in the given session description that is
associated with the RtpTransceiver. Returns null if none found or this
RtpTransceiver is not associated. Logic varies depending on the
SdpSemantics specified in the configuration.
```

<a id="sym-2020190"></a>

## webrtc::SdpOfferAnswerHandler::UpdateTransceiverChannel

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 348 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::UpdateTransceiverChannel(rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>> transceiver,const cricket::ContentInfo & content,const cricket::ContentGroup * bundle_group)
```

Комментарий исходника

```
Either creates or destroys the transceiver's BaseChannel according to the
given media section.
```

<a id="sym-2020191"></a>

## webrtc::SdpOfferAnswerHandler::UpdateDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 356 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::UpdateDataChannel(cricket::ContentSource source,const cricket::ContentInfo & content,const cricket::ContentGroup * bundle_group)
```

Комментарий исходника

```
Either creates or destroys the local data channel according to the given
media section.
```

<a id="sym-2020192"></a>

## webrtc::SdpOfferAnswerHandler::ExpectSetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 362 · prototype

```
bool webrtc::SdpOfferAnswerHandler::ExpectSetLocalDescription(SdpType type)
```

Комментарий исходника

```
Check if a call to SetLocalDescription is acceptable with a session
description of the given type.
```

<a id="sym-2020193"></a>

## webrtc::SdpOfferAnswerHandler::ExpectSetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 365 · prototype

```
bool webrtc::SdpOfferAnswerHandler::ExpectSetRemoteDescription(SdpType type)
```

Комментарий исходника

```
Check if a call to SetRemoteDescription is acceptable with a session
description of the given type.
```

<a id="sym-2020194"></a>

## webrtc::SdpOfferAnswerHandler::FillInMissingRemoteMids

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 371 · prototype

```
void webrtc::SdpOfferAnswerHandler::FillInMissingRemoteMids(cricket::SessionDescription * remote_description)
```

Комментарий исходника

```
The offer/answer machinery assumes the media section MID is present and
unique. To support legacy end points that do not supply a=mid lines, this
method will modify the session description to add MIDs generated according
to the SDP semantics.
```

<a id="sym-2020195"></a>

## webrtc::SdpOfferAnswerHandler::FindAvailableTransceiverToReceive

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 376 · prototype

```
rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>> webrtc::SdpOfferAnswerHandler::FindAvailableTransceiverToReceive(cricket::MediaType media_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020196"></a>

## webrtc::SdpOfferAnswerHandler::GetOptionsForOffer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 380 · prototype

```
void webrtc::SdpOfferAnswerHandler::GetOptionsForOffer(const PeerConnectionInterface::RTCOfferAnswerOptions & offer_answer_options,cricket::MediaSessionOptions * session_options)
```

Комментарий исходника

```
Returns a MediaSessionOptions struct with options decided by `options`,
the local MediaStreams and DataChannels.
```

<a id="sym-2020197"></a>

## webrtc::SdpOfferAnswerHandler::GetOptionsForPlanBOffer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 383 · prototype

```
void webrtc::SdpOfferAnswerHandler::GetOptionsForPlanBOffer(const PeerConnectionInterface::RTCOfferAnswerOptions & offer_answer_options,cricket::MediaSessionOptions * session_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020198"></a>

## webrtc::SdpOfferAnswerHandler::GetOptionsForUnifiedPlanOffer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 388 · prototype

```
void webrtc::SdpOfferAnswerHandler::GetOptionsForUnifiedPlanOffer(const PeerConnectionInterface::RTCOfferAnswerOptions & offer_answer_options,cricket::MediaSessionOptions * session_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020199"></a>

## webrtc::SdpOfferAnswerHandler::GetOptionsForAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 396 · prototype

```
void webrtc::SdpOfferAnswerHandler::GetOptionsForAnswer(const PeerConnectionInterface::RTCOfferAnswerOptions & offer_answer_options,cricket::MediaSessionOptions * session_options)
```

Комментарий исходника

```
Returns a MediaSessionOptions struct with options decided by
`constraints`, the local MediaStreams and DataChannels.
```

<a id="sym-2020200"></a>

## webrtc::SdpOfferAnswerHandler::GetOptionsForPlanBAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 399 · prototype

```
void webrtc::SdpOfferAnswerHandler::GetOptionsForPlanBAnswer(const PeerConnectionInterface::RTCOfferAnswerOptions & offer_answer_options,cricket::MediaSessionOptions * session_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020201"></a>

## webrtc::SdpOfferAnswerHandler::GetOptionsForUnifiedPlanAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 404 · prototype

```
void webrtc::SdpOfferAnswerHandler::GetOptionsForUnifiedPlanAnswer(const PeerConnectionInterface::RTCOfferAnswerOptions & offer_answer_options,cricket::MediaSessionOptions * session_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020202"></a>

## webrtc::SdpOfferAnswerHandler::SessionErrorToString

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 410 · prototype

```
const char * webrtc::SdpOfferAnswerHandler::SessionErrorToString(SessionError error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020203"></a>

## webrtc::SdpOfferAnswerHandler::GetSessionErrorMsg

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 411 · prototype

```
std::string webrtc::SdpOfferAnswerHandler::GetSessionErrorMsg()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020204"></a>

## webrtc::SdpOfferAnswerHandler::session_error

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 413 · function

```
SessionError webrtc::SdpOfferAnswerHandler::session_error() const
```

AST · строки 413–416

```
414 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
415 Возвращает session_error_
```

<a id="sym-2020205"></a>

## webrtc::SdpOfferAnswerHandler::session_error_desc

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 417 · function

```
const std::string & webrtc::SdpOfferAnswerHandler::session_error_desc() const
```

Границы Ctags · строки 417–417

```
417 Возвращает session_error_desc_
```

<a id="sym-2020206"></a>

## webrtc::SdpOfferAnswerHandler::HandleLegacyOfferOptions

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 419 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::HandleLegacyOfferOptions(const PeerConnectionInterface::RTCOfferAnswerOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020207"></a>

## webrtc::SdpOfferAnswerHandler::RemoveRecvDirectionFromReceivingTransceiversOfType

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 421 · prototype

```
void webrtc::SdpOfferAnswerHandler::RemoveRecvDirectionFromReceivingTransceiversOfType(cricket::MediaType media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020208"></a>

## webrtc::SdpOfferAnswerHandler::AddUpToOneReceivingTransceiverOfType

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 423 · prototype

```
void webrtc::SdpOfferAnswerHandler::AddUpToOneReceivingTransceiverOfType(cricket::MediaType media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020209"></a>

## webrtc::SdpOfferAnswerHandler::GetReceivingTransceiversOfType

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 427 · prototype

```
std::vector<rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>>> webrtc::SdpOfferAnswerHandler::GetReceivingTransceiversOfType(cricket::MediaType media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020210"></a>

## webrtc::SdpOfferAnswerHandler::ProcessRemovalOfRemoteTrack

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 437 · prototype

```
void webrtc::SdpOfferAnswerHandler::ProcessRemovalOfRemoteTrack(const rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>> transceiver,std::vector<rtc::scoped_refptr<RtpTransceiverInterface>> * remove_list,std::vector<rtc::scoped_refptr<MediaStreamInterface>> * removed_streams)
```

Комментарий исходника

```
Runs the algorithm specified in
https://w3c.github.io/webrtc-pc/#process-remote-track-removal
This method will update the following lists:
`remove_list` is the list of transceivers for which the receiving track is
being removed.
`removed_streams` is the list of streams which no longer have a receiving
track so should be removed.
```

<a id="sym-2020211"></a>

## webrtc::SdpOfferAnswerHandler::RemoveRemoteStreamsIfEmpty

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 443 · prototype

```
void webrtc::SdpOfferAnswerHandler::RemoveRemoteStreamsIfEmpty(const std::vector<rtc::scoped_refptr<MediaStreamInterface>> & remote_streams,std::vector<rtc::scoped_refptr<MediaStreamInterface>> * removed_streams)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020212"></a>

## webrtc::SdpOfferAnswerHandler::RemoveSenders

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 450 · prototype

```
void webrtc::SdpOfferAnswerHandler::RemoveSenders(cricket::MediaType media_type)
```

Комментарий исходника

```
Remove all local and remote senders of type `media_type`.
Called when a media type is rejected (m-line set to port 0).
```

<a id="sym-2020213"></a>

## webrtc::SdpOfferAnswerHandler::UpdateLocalSenders

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 456 · prototype

```
void webrtc::SdpOfferAnswerHandler::UpdateLocalSenders(const std::vector<cricket::StreamParams> & streams,cricket::MediaType media_type)
```

Комментарий исходника

```
Loops through the vector of `streams` and finds added and removed
StreamParams since last time this method was called.
For each new or removed StreamParam, OnLocalSenderSeen or
OnLocalSenderRemoved is invoked.
```

<a id="sym-2020214"></a>

## webrtc::SdpOfferAnswerHandler::UpdateRemoteSendersList

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 465 · prototype

```
void webrtc::SdpOfferAnswerHandler::UpdateRemoteSendersList(const std::vector<cricket::StreamParams> & streams,bool default_track_needed,cricket::MediaType media_type,StreamCollection * new_streams)
```

Комментарий исходника

```
Makes sure a MediaStreamTrack is created for each StreamParam in `streams`,
and existing MediaStreamTracks are removed if there is no corresponding
StreamParam. If `default_track_needed` is true, a default MediaStreamTrack
is created if it doesn't exist; if false, it's removed if it exists.
`media_type` is the type of the `streams` and can be either audio or video.
If a new MediaStream is created it is added to `new_streams`.
```

<a id="sym-2020215"></a>

## webrtc::SdpOfferAnswerHandler::EnableSending

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 473 · prototype

```
void webrtc::SdpOfferAnswerHandler::EnableSending()
```

Комментарий исходника

```
Enables media channels to allow sending of media.
This enables media to flow on all configured audio/video channels.
```

<a id="sym-2020216"></a>

## webrtc::SdpOfferAnswerHandler::PushdownMediaDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 476 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::PushdownMediaDescription(SdpType type,cricket::ContentSource source,const std::map<std::string,const cricket::ContentGroup * > & bundle_groups_by_mid)
```

Комментарий исходника

```
Push the media parts of the local or remote session description
down to all of the channels, and start SCTP if needed.
```

<a id="sym-2020217"></a>

## webrtc::SdpOfferAnswerHandler::PushdownTransportDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 482 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::PushdownTransportDescription(cricket::ContentSource source,SdpType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020218"></a>

## webrtc::SdpOfferAnswerHandler::RemoveStoppedTransceivers

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 485 · prototype

```
void webrtc::SdpOfferAnswerHandler::RemoveStoppedTransceivers()
```

Комментарий исходника

```
Helper function to remove stopped transceivers.
```

<a id="sym-2020219"></a>

## webrtc::SdpOfferAnswerHandler::RemoveUnusedChannels

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 488 · prototype

```
void webrtc::SdpOfferAnswerHandler::RemoveUnusedChannels(const cricket::SessionDescription * desc)
```

Комментарий исходника

```
Deletes the corresponding channel of contents that don't exist in `desc`.
`desc` can be null. This means that all channels are deleted.
```

<a id="sym-2020220"></a>

## webrtc::SdpOfferAnswerHandler::UpdateEndedRemoteMediaStreams

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 493 · prototype

```
void webrtc::SdpOfferAnswerHandler::UpdateEndedRemoteMediaStreams()
```

Комментарий исходника

```
Finds remote MediaStreams without any tracks and removes them from
`remote_streams_` and notifies the observer that the MediaStreams no longer
exist.
```

<a id="sym-2020221"></a>

## webrtc::SdpOfferAnswerHandler::UseCandidatesInRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 499 · prototype

```
bool webrtc::SdpOfferAnswerHandler::UseCandidatesInRemoteDescription()
```

Комментарий исходника

```
Uses all remote candidates in the currently set remote_description().
If no remote description is currently set (nullptr), the return value will
be true. If `UseCandidate()` fails for any candidate in the remote
description, the return value will be false.
```

<a id="sym-2020222"></a>

## webrtc::SdpOfferAnswerHandler::UseCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 501 · prototype

```
bool webrtc::SdpOfferAnswerHandler::UseCandidate(const IceCandidateInterface * candidate)
```

Комментарий исходника

```
Uses `candidate` in this session.
```

<a id="sym-2020223"></a>

## webrtc::SdpOfferAnswerHandler::ReadyToUseRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 506 · prototype

```
bool webrtc::SdpOfferAnswerHandler::ReadyToUseRemoteCandidate(const IceCandidateInterface * candidate,const SessionDescriptionInterface * remote_desc,bool * valid)
```

Комментарий исходника

```
Returns true if we are ready to push down the remote candidate.
`remote_desc` is the new remote description, or NULL if the current remote
description should be used. Output `valid` is true if the candidate media
index is valid.
```

<a id="sym-2020224"></a>

## webrtc::SdpOfferAnswerHandler::FindContentInfo

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 510 · prototype

```
RTCErrorOr<const cricket::ContentInfo * > webrtc::SdpOfferAnswerHandler::FindContentInfo(const SessionDescriptionInterface * description,const IceCandidateInterface * candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020225"></a>

## webrtc::SdpOfferAnswerHandler::CreateChannels

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 521 · prototype

```
RTCError webrtc::SdpOfferAnswerHandler::CreateChannels(const cricket::SessionDescription & desc)
```

Комментарий исходника

```
Allocates media channels based on the `desc`. If `desc` doesn't have
the BUNDLE option, this method will disable BUNDLE in PortAllocator.
This method will also delete any existing media channels before creating.
```

<a id="sym-2020226"></a>

## webrtc::SdpOfferAnswerHandler::CreateDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 523 · prototype

```
bool webrtc::SdpOfferAnswerHandler::CreateDataChannel(const std::string & mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020227"></a>

## webrtc::SdpOfferAnswerHandler::DestroyDataChannelTransport

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 527 · prototype

```
void webrtc::SdpOfferAnswerHandler::DestroyDataChannelTransport(RTCError error)
```

Комментарий исходника

```
Destroys the RTP data channel transport and/or the SCTP data channel
transport and clears it.
```

<a id="sym-2020228"></a>

## webrtc::SdpOfferAnswerHandler::GenerateMediaDescriptionOptions

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 531 · prototype

```
void webrtc::SdpOfferAnswerHandler::GenerateMediaDescriptionOptions(const SessionDescriptionInterface * session_desc,RtpTransceiverDirection audio_direction,RtpTransceiverDirection video_direction,absl::optional<size_t> * audio_index,absl::optional<size_t> * video_index,absl::optional<size_t> * data_index,cricket::MediaSessionOptions * session_options)
```

Комментарий исходника

```
Generates MediaDescriptionOptions for the `session_opts` based on existing
local description or remote description.
```

<a id="sym-2020229"></a>

## webrtc::SdpOfferAnswerHandler::GetMediaDescriptionOptionsForActiveData

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 542 · prototype

```
cricket::MediaDescriptionOptions webrtc::SdpOfferAnswerHandler::GetMediaDescriptionOptionsForActiveData(const std::string & mid) const
```

Комментарий исходника

```
Generates the active MediaDescriptionOptions for the local data channel
given the specified MID.
```

<a id="sym-2020230"></a>

## webrtc::SdpOfferAnswerHandler::GetMediaDescriptionOptionsForRejectedData

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 547 · prototype

```
cricket::MediaDescriptionOptions webrtc::SdpOfferAnswerHandler::GetMediaDescriptionOptionsForRejectedData(const std::string & mid) const
```

Комментарий исходника

```
Generates the rejected MediaDescriptionOptions for the local data channel
given the specified MID.
```

<a id="sym-2020231"></a>

## webrtc::SdpOfferAnswerHandler::UpdatePayloadTypeDemuxingState

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 552 · prototype

```
bool webrtc::SdpOfferAnswerHandler::UpdatePayloadTypeDemuxingState(cricket::ContentSource source,const std::map<std::string,const cricket::ContentGroup * > & bundle_groups_by_mid)
```

Комментарий исходника

```
Based on number of transceivers per media type, enabled or disable
payload type based demuxing in the affected channels.
```

<a id="sym-2020232"></a>

## webrtc::SdpOfferAnswerHandler::SetSessionError

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 558 · prototype

```
void webrtc::SdpOfferAnswerHandler::SetSessionError(SessionError error,const std::string & error_desc)
```

Комментарий исходника

```
Updates the error state, signaling if necessary.
```

<a id="sym-2020233"></a>

## webrtc::SdpOfferAnswerHandler::AddIceCandidateInternal

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 563 · prototype

```
AddIceCandidateResult webrtc::SdpOfferAnswerHandler::AddIceCandidateInternal(const IceCandidateInterface * candidate)
```

Комментарий исходника

```
Implements AddIceCandidate without reporting usage, but returns the
particular success/error value that should be reported (and can be utilized
for other purposes).
```

<a id="sym-2020234"></a>

## webrtc::SdpOfferAnswerHandler::media_engine

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 568 · prototype

```
cricket::MediaEngineInterface * webrtc::SdpOfferAnswerHandler::media_engine() const
```

Комментарий исходника

```
==================================================================
Access to pc_ variables
```

<a id="sym-2020235"></a>

## webrtc::SdpOfferAnswerHandler::transceivers

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 569 · prototype

```
TransceiverList * webrtc::SdpOfferAnswerHandler::transceivers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020236"></a>

## webrtc::SdpOfferAnswerHandler::transceivers

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 570 · prototype

```
const TransceiverList * webrtc::SdpOfferAnswerHandler::transceivers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020237"></a>

## webrtc::SdpOfferAnswerHandler::data_channel_controller

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 571 · prototype

```
DataChannelController * webrtc::SdpOfferAnswerHandler::data_channel_controller()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020238"></a>

## webrtc::SdpOfferAnswerHandler::data_channel_controller

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 572 · prototype

```
const DataChannelController * webrtc::SdpOfferAnswerHandler::data_channel_controller() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020239"></a>

## webrtc::SdpOfferAnswerHandler::port_allocator

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 573 · prototype

```
cricket::PortAllocator * webrtc::SdpOfferAnswerHandler::port_allocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020240"></a>

## webrtc::SdpOfferAnswerHandler::port_allocator

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 574 · prototype

```
const cricket::PortAllocator * webrtc::SdpOfferAnswerHandler::port_allocator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020241"></a>

## webrtc::SdpOfferAnswerHandler::rtp_manager

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 575 · prototype

```
RtpTransmissionManager * webrtc::SdpOfferAnswerHandler::rtp_manager()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020242"></a>

## webrtc::SdpOfferAnswerHandler::rtp_manager

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 576 · prototype

```
const RtpTransmissionManager * webrtc::SdpOfferAnswerHandler::rtp_manager() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020243"></a>

## webrtc::SdpOfferAnswerHandler::transport_controller_s

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 577 · prototype

```
JsepTransportController * webrtc::SdpOfferAnswerHandler::transport_controller_s()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020244"></a>

## webrtc::SdpOfferAnswerHandler::transport_controller_s

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 579 · prototype

```
const JsepTransportController * webrtc::SdpOfferAnswerHandler::transport_controller_s() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020245"></a>

## webrtc::SdpOfferAnswerHandler::transport_controller_n

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 581 · prototype

```
JsepTransportController * webrtc::SdpOfferAnswerHandler::transport_controller_n()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020246"></a>

## webrtc::SdpOfferAnswerHandler::transport_controller_n

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 583 · prototype

```
const JsepTransportController * webrtc::SdpOfferAnswerHandler::transport_controller_n() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020247"></a>

## webrtc::SdpOfferAnswerHandler::audio_options

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 586 · function

```
const cricket::AudioOptions & webrtc::SdpOfferAnswerHandler::audio_options()
```

Границы Ctags · строки 586–586

```
586 Возвращает audio_options_
```

<a id="sym-2020248"></a>

## webrtc::SdpOfferAnswerHandler::video_options

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 587 · function

```
const cricket::VideoOptions & webrtc::SdpOfferAnswerHandler::video_options()
```

Границы Ctags · строки 587–587

```
587 Возвращает video_options_
```

<a id="sym-2020249"></a>

## webrtc::SdpOfferAnswerHandler::ConfiguredForMedia

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 588 · prototype

```
bool webrtc::SdpOfferAnswerHandler::ConfiguredForMedia() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020250"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 594 · prototype

```
std::unique_ptr<WebRtcSessionDescriptionFactory> webrtc_session_desc_factory_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020251"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 597 · prototype

```
std::unique_ptr<SessionDescriptionInterface> current_local_description_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020252"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 599 · prototype

```
std::unique_ptr<SessionDescriptionInterface> pending_local_description_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020253"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 601 · prototype

```
std::unique_ptr<SessionDescriptionInterface> current_remote_description_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020254"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 603 · prototype

```
std::unique_ptr<SessionDescriptionInterface> pending_remote_description_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020255"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 606 · prototype

```
PeerConnectionInterface::SignalingState signaling_state_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020256"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 609 · prototype

```
absl::optional<bool> is_caller_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Whether this peer is the caller. Set when the local description is applied.
```

<a id="sym-2020257"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 613 · prototype

```
const rtc::scoped_refptr<StreamCollection> local_streams_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020258"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 616 · prototype

```
const rtc::scoped_refptr<StreamCollection> remote_streams_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020259"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 619 · prototype

```
std::vector<std::unique_ptr<MediaStreamObserver>> stream_observers_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020260"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 627 · prototype

```
rtc::scoped_refptr<rtc::OperationsChain> operations_chain_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020261"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 635 · prototype

```
rtc::UniqueStringGenerator mid_generator_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
MIDs will be generated using this generator which will keep track of
all the MIDs that have been seen over the life of the PeerConnection.
```

<a id="sym-2020262"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 639 · prototype

```
std::set<std::string> pending_ice_restarts_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020263"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 642 · prototype

```
std::unique_ptr<LocalIceCredentialsToReplace> local_ice_credentials_to_replace_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020264"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 644 · prototype

```
bool remote_peer_supports_msid_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020265"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 645 · prototype

```
bool is_negotiation_needed_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020266"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 646 · prototype

```
uint32_t negotiation_needed_event_id_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

Явное объявление · строки 646–646

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020267"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 648 · prototype

```
bool update_negotiation_needed_on_empty_chain_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020268"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 652 · prototype

```
bool pt_demuxing_has_been_used_audio_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
If PT demuxing is successfully negotiated one time we will allow PT
demuxing for the rest of the session so that PT-based apps default to PT
demuxing in follow-up O/A exchanges.
```

<a id="sym-2020269"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 654 · prototype

```
bool pt_demuxing_has_been_used_video_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020270"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 662 · prototype

```
rtc::scoped_refptr<MediaStreamInterface> missing_msid_default_stream_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020271"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 664 · prototype

```
SessionError session_error_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020272"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 666 · prototype

```
std::string session_error_desc_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020273"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 669 · prototype

```
cricket::AudioOptions audio_options_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Member variables for caching global options.
```

<a id="sym-2020274"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 670 · prototype

```
cricket::VideoOptions video_options_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020275"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 678 · prototype

```
std::unique_ptr<webrtc::VideoBitrateAllocatorFactory> video_bitrate_allocator_factory_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020276"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 682 · prototype

```
absl::optional<bool> initial_offerer_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Whether we are the initial offerer on the association. This
determines the SSL role.
```

<a id="sym-2020277"></a>

## webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_offer_answer.h, строка 685 · prototype

```
rtc::WeakPtrFactory<SdpOfferAnswerHandler> weak_ptr_factory_ webrtc::SdpOfferAnswerHandler::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020278"></a>

## webrtc::SdpSerializer::SerializeSimulcastDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_serializer.h, строка 40 · prototype

```
std::string webrtc::SdpSerializer::SerializeSimulcastDescription(const cricket::SimulcastDescription & simulcast) const
```

Комментарий исходника

```
Serialization for the Simulcast description according to
https://tools.ietf.org/html/draft-ietf-mmusic-sdp-simulcast-13#section-5.1
```

<a id="sym-2020279"></a>

## webrtc::SdpSerializer::DeserializeSimulcastDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_serializer.h, строка 45 · prototype

```
RTCErrorOr<cricket::SimulcastDescription> webrtc::SdpSerializer::DeserializeSimulcastDescription(absl::string_view string) const
```

Комментарий исходника

```
Deserialization for the SimulcastDescription according to
https://tools.ietf.org/html/draft-ietf-mmusic-sdp-simulcast-13#section-5.1
```

<a id="sym-2020280"></a>

## webrtc::SdpSerializer::SerializeRidDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_serializer.h, строка 50 · prototype

```
std::string webrtc::SdpSerializer::SerializeRidDescription(const cricket::RidDescription & rid_description) const
```

Комментарий исходника

```
Serialization for the RID description according to
https://tools.ietf.org/html/draft-ietf-mmusic-rid-15#section-10
```

<a id="sym-2020281"></a>

## webrtc::SdpSerializer::DeserializeRidDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_serializer.h, строка 55 · prototype

```
RTCErrorOr<cricket::RidDescription> webrtc::SdpSerializer::DeserializeRidDescription(absl::string_view string) const
```

Комментарий исходника

```
Deserialization for the RidDescription according to
https://tools.ietf.org/html/draft-ietf-mmusic-rid-15#section-10
```

<a id="sym-2020282"></a>

## webrtc::SdpStateProvider::~SdpStateProvider

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 28 · function

```
webrtc::SdpStateProvider::~SdpStateProvider()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-2020283"></a>

## webrtc::SdpStateProvider::signaling_state

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 30 · prototype

```
PeerConnectionInterface::SignalingState webrtc::SdpStateProvider::signaling_state() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020284"></a>

## webrtc::SdpStateProvider::local_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 32 · prototype

```
const SessionDescriptionInterface * webrtc::SdpStateProvider::local_description() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020285"></a>

## webrtc::SdpStateProvider::remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 33 · prototype

```
const SessionDescriptionInterface * webrtc::SdpStateProvider::remote_description() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020286"></a>

## webrtc::SdpStateProvider::current_local_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 34 · prototype

```
const SessionDescriptionInterface * webrtc::SdpStateProvider::current_local_description() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020287"></a>

## webrtc::SdpStateProvider::current_remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 36 · prototype

```
const SessionDescriptionInterface * webrtc::SdpStateProvider::current_remote_description() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020288"></a>

## webrtc::SdpStateProvider::pending_local_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 38 · prototype

```
const SessionDescriptionInterface * webrtc::SdpStateProvider::pending_local_description() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020289"></a>

## webrtc::SdpStateProvider::pending_remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 40 · prototype

```
const SessionDescriptionInterface * webrtc::SdpStateProvider::pending_remote_description() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020290"></a>

## webrtc::SdpStateProvider::NeedsIceRestart

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 44 · prototype

```
bool webrtc::SdpStateProvider::NeedsIceRestart(const std::string & content_name) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020291"></a>

## webrtc::SdpStateProvider::IceRestartPending

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 47 · prototype

```
bool webrtc::SdpStateProvider::IceRestartPending(const std::string & content_name) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020292"></a>

## webrtc::SdpStateProvider::GetDtlsRole

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_state_provider.h, строка 48 · prototype

```
absl::optional<rtc::SSLRole> webrtc::SdpStateProvider::GetDtlsRole(const std::string & mid) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020293"></a>

## webrtc::CloneSessionDescription

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_utils.h, строка 26 · prototype

```
RTC_EXPORT std::unique_ptr<SessionDescriptionInterface> webrtc::CloneSessionDescription(const SessionDescriptionInterface * sdesc)
```

Комментарий исходника

```
Returns a copy of the given session description.
```

<a id="sym-2020294"></a>

## webrtc::CloneSessionDescriptionAsType

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_utils.h, строка 31 · prototype

```
RTC_EXPORT std::unique_ptr<SessionDescriptionInterface> webrtc::CloneSessionDescriptionAsType(const SessionDescriptionInterface * sdesc,SdpType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020295"></a>

## webrtc::SdpContentsAll

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_utils.h, строка 42 · prototype

```
bool webrtc::SdpContentsAll(SdpContentPredicate pred,const cricket::SessionDescription * desc)
```

Комментарий исходника

```
Returns true if the predicate returns true for all contents in the given
session description.
```

<a id="sym-2020296"></a>

## webrtc::SdpContentsNone

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_utils.h, строка 47 · prototype

```
bool webrtc::SdpContentsNone(SdpContentPredicate pred,const cricket::SessionDescription * desc)
```

Комментарий исходника

```
Returns true if the predicate returns true for none of the contents in the
given session description.
```

<a id="sym-2020297"></a>

## webrtc::SdpContentsForEach

Source/ThirdParty/WebRTC/5414/Include/pc/sdp_utils.h, строка 57 · prototype

```
void webrtc::SdpContentsForEach(SdpContentMutator fn,cricket::SessionDescription * desc)
```

Комментарий исходника

```
Applies the mutator function over all contents in the given session
description.
```

<a id="sym-2020298"></a>

## cricket::MediaContentDescription::MediaContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 63 · prototype

```
cricket::MediaContentDescription::MediaContentDescription()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020299"></a>

## cricket::MediaContentDescription::~MediaContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 64 · prototype

```
cricket::MediaContentDescription::~MediaContentDescription()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020300"></a>

## cricket::MediaContentDescription::type

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 66 · prototype

```
MediaType cricket::MediaContentDescription::type() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020301"></a>

## cricket::MediaContentDescription::as_audio

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 70 · function

```
AudioContentDescription * cricket::MediaContentDescription::as_audio()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 70–70

```
70 Возвращает nullptr
```

<a id="sym-2020302"></a>

## cricket::MediaContentDescription::as_audio

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 71 · function

```
const AudioContentDescription * cricket::MediaContentDescription::as_audio() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 71–71

```
71 Возвращает nullptr
```

<a id="sym-2020303"></a>

## cricket::MediaContentDescription::as_video

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 75 · function

```
VideoContentDescription * cricket::MediaContentDescription::as_video()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 75–75

```
75 Возвращает nullptr
```

<a id="sym-2020304"></a>

## cricket::MediaContentDescription::as_video

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 76 · function

```
const VideoContentDescription * cricket::MediaContentDescription::as_video() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 76–76

```
76 Возвращает nullptr
```

<a id="sym-2020305"></a>

## cricket::MediaContentDescription::as_sctp

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 78 · function

```
SctpDataContentDescription * cricket::MediaContentDescription::as_sctp()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 78–78

```
78 Возвращает nullptr
```

<a id="sym-2020306"></a>

## cricket::MediaContentDescription::as_sctp

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 79 · function

```
const SctpDataContentDescription * cricket::MediaContentDescription::as_sctp() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–79

```
79 Возвращает nullptr
```

<a id="sym-2020307"></a>

## cricket::MediaContentDescription::as_unsupported

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 81 · function

```
UnsupportedContentDescription * cricket::MediaContentDescription::as_unsupported()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 81–81

```
81 Возвращает nullptr
```

<a id="sym-2020308"></a>

## cricket::MediaContentDescription::as_unsupported

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 82 · function

```
const UnsupportedContentDescription * cricket::MediaContentDescription::as_unsupported() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 82–84

```
83 Возвращает nullptr
```

<a id="sym-2020309"></a>

## cricket::MediaContentDescription::has_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 86 · prototype

```
bool cricket::MediaContentDescription::has_codecs() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020310"></a>

## cricket::MediaContentDescription::Clone

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 92 · function

```
std::unique_ptr<MediaContentDescription> cricket::MediaContentDescription::Clone() const
```

AST · строки 92–94

```
93 Возвращает absl::WrapUnique(CloneInternal())
```

<a id="sym-2020311"></a>

## cricket::MediaContentDescription::protocol

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 98 · function

```
std::string cricket::MediaContentDescription::protocol() const
```

AST · строки 98–98

```
98 Возвращает protocol_
```

<a id="sym-2020312"></a>

## cricket::MediaContentDescription::set_protocol

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 99 · function

```
void cricket::MediaContentDescription::set_protocol(absl::string_view protocol)
```

AST · строки 99–101

```
100 Записывает в protocol_ значение std::string(protocol)
```

<a id="sym-2020313"></a>

## cricket::MediaContentDescription::direction

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 103 · function

```
webrtc::RtpTransceiverDirection cricket::MediaContentDescription::direction() const
```

AST · строки 103–105

```
104 Возвращает direction_
```

<a id="sym-2020314"></a>

## cricket::MediaContentDescription::set_direction

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 106 · function

```
void cricket::MediaContentDescription::set_direction(webrtc::RtpTransceiverDirection direction)
```

Выполняет присваивание direction_ из direction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–108

```
107 Записывает в direction_ значение direction
```

<a id="sym-2020315"></a>

## cricket::MediaContentDescription::rtcp_mux

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 110 · function

```
bool cricket::MediaContentDescription::rtcp_mux() const
```

AST · строки 110–110

```
110 Возвращает rtcp_mux_
```

<a id="sym-2020316"></a>

## cricket::MediaContentDescription::set_rtcp_mux

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 111 · function

```
void cricket::MediaContentDescription::set_rtcp_mux(bool mux)
```

Выполняет присваивание rtcp_mux_ из mux. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в rtcp_mux_ значение mux
```

<a id="sym-2020317"></a>

## cricket::MediaContentDescription::rtcp_reduced_size

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 113 · function

```
bool cricket::MediaContentDescription::rtcp_reduced_size() const
```

AST · строки 113–113

```
113 Возвращает rtcp_reduced_size_
```

<a id="sym-2020318"></a>

## cricket::MediaContentDescription::set_rtcp_reduced_size

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 114 · function

```
void cricket::MediaContentDescription::set_rtcp_reduced_size(bool reduced_size)
```

Выполняет присваивание rtcp_reduced_size_ из reduced_size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–116

```
115 Записывает в rtcp_reduced_size_ значение reduced_size
```

<a id="sym-2020319"></a>

## cricket::MediaContentDescription::remote_estimate

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 120 · function

```
bool cricket::MediaContentDescription::remote_estimate() const
```

AST · строки 120–120

```
120 Возвращает remote_estimate_
```

<a id="sym-2020320"></a>

## cricket::MediaContentDescription::set_remote_estimate

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 121 · function

```
void cricket::MediaContentDescription::set_remote_estimate(bool remote_estimate)
```

Выполняет присваивание remote_estimate_ из remote_estimate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–123

```
122 Записывает в remote_estimate_ значение remote_estimate
```

<a id="sym-2020321"></a>

## cricket::MediaContentDescription::bandwidth

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 125 · function

```
int cricket::MediaContentDescription::bandwidth() const
```

AST · строки 125–125

```
125 Возвращает bandwidth_
```

<a id="sym-2020322"></a>

## cricket::MediaContentDescription::set_bandwidth

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 126 · function

```
void cricket::MediaContentDescription::set_bandwidth(int bandwidth)
```

Выполняет присваивание bandwidth_ из bandwidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в bandwidth_ значение bandwidth
```

<a id="sym-2020323"></a>

## cricket::MediaContentDescription::bandwidth_type

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 127 · function

```
std::string cricket::MediaContentDescription::bandwidth_type() const
```

AST · строки 127–127

```
127 Возвращает bandwidth_type_
```

<a id="sym-2020324"></a>

## cricket::MediaContentDescription::set_bandwidth_type

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 128 · function

```
void cricket::MediaContentDescription::set_bandwidth_type(std::string bandwidth_type)
```

Выполняет присваивание bandwidth_type_ из bandwidth_type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–130

```
129 Записывает в bandwidth_type_ значение bandwidth_type
```

<a id="sym-2020325"></a>

## cricket::MediaContentDescription::cryptos

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 132 · function

```
const std::vector<CryptoParams> & cricket::MediaContentDescription::cryptos() const
```

Границы Ctags · строки 132–132

```
132 Возвращает cryptos_
```

<a id="sym-2020326"></a>

## cricket::MediaContentDescription::AddCrypto

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 133 · function

```
void cricket::MediaContentDescription::AddCrypto(const CryptoParams & params)
```

Передаёт управление cryptos_.push_back с аргументами params. Сам вызов записан как отдельная инструкция.

AST · строки 133–135

```
134 Вызывает cryptos_.push_back(params)
```

<a id="sym-2020327"></a>

## cricket::MediaContentDescription::set_cryptos

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 136 · function

```
void cricket::MediaContentDescription::set_cryptos(const std::vector<CryptoParams> & cryptos)
```

Выполняет присваивание cryptos_ из cryptos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–138

```
137 Записывает в cryptos_ значение cryptos
```

<a id="sym-2020328"></a>

## cricket::MediaContentDescription::rtp_header_extensions

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 145 · function

```
const RtpHeaderExtensions & cricket::MediaContentDescription::rtp_header_extensions() const
```

Границы Ctags · строки 145–147

```
146 Возвращает rtp_header_extensions_
```

<a id="sym-2020329"></a>

## cricket::MediaContentDescription::set_rtp_header_extensions

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 148 · function

```
void cricket::MediaContentDescription::set_rtp_header_extensions(const RtpHeaderExtensions & extensions)
```

AST · строки 148–152

```
150 Записывает в rtp_header_extensions_ значение extensions
151 Записывает в rtp_header_extensions_set_ значение true
```

<a id="sym-2020330"></a>

## cricket::MediaContentDescription::AddRtpHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 153 · function

```
void cricket::MediaContentDescription::AddRtpHeaderExtension(const webrtc::RtpExtension & ext)
```

AST · строки 153–156

```
154 Вызывает rtp_header_extensions_.push_back(ext)
155 Записывает в rtp_header_extensions_set_ значение true
```

<a id="sym-2020331"></a>

## cricket::MediaContentDescription::ClearRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 157 · function

```
void cricket::MediaContentDescription::ClearRtpHeaderExtensions()
```

AST · строки 157–160

```
158 Вызывает rtp_header_extensions_.clear()
159 Записывает в rtp_header_extensions_set_ значение true
```

<a id="sym-2020332"></a>

## cricket::MediaContentDescription::rtp_header_extensions_set

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 166 · function

```
bool cricket::MediaContentDescription::rtp_header_extensions_set() const
```

AST · строки 166–168

```
167 Возвращает rtp_header_extensions_set_
```

<a id="sym-2020333"></a>

## cricket::MediaContentDescription::streams

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 169 · function

```
const StreamParamsVec & cricket::MediaContentDescription::streams() const
```

Границы Ctags · строки 169–169

```
169 Возвращает send_streams_
```

<a id="sym-2020334"></a>

## cricket::MediaContentDescription::mutable_streams

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 172 · function

```
StreamParamsVec & cricket::MediaContentDescription::mutable_streams()
```

Границы Ctags · строки 172–172

```
172 Возвращает send_streams_
```

<a id="sym-2020335"></a>

## cricket::MediaContentDescription::AddStream

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 173 · function

```
void cricket::MediaContentDescription::AddStream(const StreamParams & stream)
```

Передаёт управление send_streams_.push_back с аргументами stream. Сам вызов записан как отдельная инструкция.

AST · строки 173–175

```
174 Вызывает send_streams_.push_back(stream)
```

<a id="sym-2020336"></a>

## cricket::MediaContentDescription::AddLegacyStream

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 177 · function

```
void cricket::MediaContentDescription::AddLegacyStream(uint32_t ssrc)
```

AST · строки 177–179

```
178 Вызывает AddStream(StreamParams::CreateLegacy(ssrc))
```

<a id="sym-2020337"></a>

## cricket::MediaContentDescription::AddLegacyStream

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 180 · function

```
void cricket::MediaContentDescription::AddLegacyStream(uint32_t ssrc,uint32_t fid_ssrc)
```

AST · строки 180–184

```
181 Объявляет — StreamParams sp = StreamParams::CreateLegacy(ssrc);
182 Вызывает sp.AddFidSsrc(ssrc, fid_ssrc)
183 Вызывает AddStream(sp)
```

<a id="sym-2020338"></a>

## cricket::MediaContentDescription::first_ssrc

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 186 · function

```
uint32_t cricket::MediaContentDescription::first_ssrc() const
```

AST · строки 186–191

```
187 Если (send_streams_.empty())
188   Возвращает 0
190 Возвращает send_streams_[0].first_ssrc()
```

<a id="sym-2020339"></a>

## cricket::MediaContentDescription::has_ssrcs

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 192 · function

```
bool cricket::MediaContentDescription::has_ssrcs() const
```

AST · строки 192–197

```
193 Если (send_streams_.empty())
194   Возвращает false
196 Возвращает send_streams_[0].has_ssrcs()
```

<a id="sym-2020340"></a>

## cricket::MediaContentDescription::set_conference_mode

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 199 · function

```
void cricket::MediaContentDescription::set_conference_mode(bool enable)
```

Выполняет присваивание conference_mode_ из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–199

```
199 Записывает в conference_mode_ значение enable
```

<a id="sym-2020341"></a>

## cricket::MediaContentDescription::conference_mode

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 200 · function

```
bool cricket::MediaContentDescription::conference_mode() const
```

AST · строки 200–200

```
200 Возвращает conference_mode_
```

<a id="sym-2020342"></a>

## cricket::MediaContentDescription::set_connection_address

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 205 · function

```
void cricket::MediaContentDescription::set_connection_address(const rtc::SocketAddress & address)
```

Выполняет присваивание connection_address_ из address. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–207

```
206 Записывает в connection_address_ значение address
```

<a id="sym-2020343"></a>

## cricket::MediaContentDescription::connection_address

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 208 · function

```
const rtc::SocketAddress & cricket::MediaContentDescription::connection_address() const
```

Границы Ctags · строки 208–210

```
209 Возвращает connection_address_
```

<a id="sym-2020344"></a>

## cricket::MediaContentDescription::set_extmap_allow_mixed_enum

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 215 · function

```
void cricket::MediaContentDescription::set_extmap_allow_mixed_enum(ExtmapAllowMixed new_extmap_allow_mixed)
```

AST · строки 215–223

```
217 Если (new_extmap_allow_mixed == kMedia && extmap_allow_mixed_enum_ == kSession)
220   Завершает вызов без значения
222 Записывает в extmap_allow_mixed_enum_ значение new_extmap_allow_mixed
```

<a id="sym-2020345"></a>

## cricket::MediaContentDescription::extmap_allow_mixed_enum

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 224 · function

```
ExtmapAllowMixed cricket::MediaContentDescription::extmap_allow_mixed_enum() const
```

AST · строки 224–226

```
225 Возвращает extmap_allow_mixed_enum_
```

<a id="sym-2020346"></a>

## cricket::MediaContentDescription::extmap_allow_mixed

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 227 · function

```
bool cricket::MediaContentDescription::extmap_allow_mixed() const
```

Результат определяет оператор != для левого операнда extmap_allow_mixed_enum_ и правого операнда kNo.

AST · строки 227–229

```
228 Возвращает extmap_allow_mixed_enum_ != kNo
```

<a id="sym-2020347"></a>

## cricket::MediaContentDescription::HasSimulcast

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 232 · function

```
bool cricket::MediaContentDescription::HasSimulcast() const
```

AST · строки 232–232

```
232 Возвращает !simulcast_.empty()
```

<a id="sym-2020348"></a>

## cricket::MediaContentDescription::simulcast_description

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 233 · function

```
SimulcastDescription & cricket::MediaContentDescription::simulcast_description()
```

Границы Ctags · строки 233–233

```
233 Возвращает simulcast_
```

<a id="sym-2020349"></a>

## cricket::MediaContentDescription::simulcast_description

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 234 · function

```
const SimulcastDescription & cricket::MediaContentDescription::simulcast_description() const
```

Границы Ctags · строки 234–236

```
235 Возвращает simulcast_
```

<a id="sym-2020350"></a>

## cricket::MediaContentDescription::set_simulcast_description

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 237 · function

```
void cricket::MediaContentDescription::set_simulcast_description(const SimulcastDescription & simulcast)
```

Выполняет присваивание simulcast_ из simulcast. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–240

```
239 Записывает в simulcast_ значение simulcast
```

<a id="sym-2020351"></a>

## cricket::MediaContentDescription::receive_rids

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 241 · function

```
const std::vector<RidDescription> & cricket::MediaContentDescription::receive_rids() const
```

Границы Ctags · строки 241–243

```
242 Возвращает receive_rids_
```

<a id="sym-2020352"></a>

## cricket::MediaContentDescription::set_receive_rids

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 244 · function

```
void cricket::MediaContentDescription::set_receive_rids(const std::vector<RidDescription> & rids)
```

Выполняет присваивание receive_rids_ из rids. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–246

```
245 Записывает в receive_rids_ значение rids
```

<a id="sym-2020353"></a>

## cricket::MediaContentDescription::CloneInternal

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 272 · prototype

```
MediaContentDescription * cricket::MediaContentDescription::CloneInternal() const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020354"></a>

## cricket::MediaContentDescriptionImpl::set_protocol

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 278 · function

```
void cricket::MediaContentDescriptionImpl::set_protocol(absl::string_view protocol)
```

AST · строки 278–281

```
279 Вызывает RTC_DCHECK(IsRtpProtocol(protocol))
280 Записывает в protocol_ значение std::string(protocol)
```

<a id="sym-2020355"></a>

## cricket::MediaContentDescriptionImpl::codecs

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 286 · function

```
const std::vector<C> & cricket::MediaContentDescriptionImpl::codecs() const
```

Границы Ctags · строки 286–286

```
286 Возвращает codecs_
```

<a id="sym-2020356"></a>

## cricket::MediaContentDescriptionImpl::set_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 287 · function

```
void cricket::MediaContentDescriptionImpl::set_codecs(const std::vector<C> & codecs)
```

Выполняет присваивание codecs_ из codecs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–287

```
287 Записывает в codecs_ значение codecs
```

<a id="sym-2020357"></a>

## cricket::MediaContentDescriptionImpl::has_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 288 · function

```
bool cricket::MediaContentDescriptionImpl::has_codecs() const
```

AST · строки 288–288

```
288 Возвращает !codecs_.empty()
```

<a id="sym-2020358"></a>

## cricket::MediaContentDescriptionImpl::HasCodec

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 289 · function

```
bool cricket::MediaContentDescriptionImpl::HasCodec(int id)
```

AST · строки 289–299

```
290 Объявляет — bool found = false;
291 Цикл — for (typename std::vector<C>::iterator iter = codecs_.begin(); iter != codecs_.end(); ++iter)
293   Если (iter->id == id)
294     Записывает в found значение true
295     Выходит из ближайшего цикла или switch — break;
298 Возвращает found
```

<a id="sym-2020359"></a>

## cricket::MediaContentDescriptionImpl::AddCodec

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 300 · function

```
void cricket::MediaContentDescriptionImpl::AddCodec(const C & codec)
```

Передаёт управление codecs_.push_back с аргументами codec. Сам вызов записан как отдельная инструкция.

AST · строки 300–300

```
300 Вызывает codecs_.push_back(codec)
```

<a id="sym-2020360"></a>

## cricket::MediaContentDescriptionImpl::AddOrReplaceCodec

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 301 · function

```
void cricket::MediaContentDescriptionImpl::AddOrReplaceCodec(const C & codec)
```

AST · строки 301–310

```
302 Цикл — for (typename std::vector<C>::iterator iter = codecs_.begin(); iter != codecs_.end(); ++iter)
304   Если (iter->id == codec.id)
305     Записывает в *iter значение codec
306     Завершает вызов без значения
309 Вызывает AddCodec(codec)
```

<a id="sym-2020361"></a>

## cricket::MediaContentDescriptionImpl::AddCodecs

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 311 · function

```
void cricket::MediaContentDescriptionImpl::AddCodecs(const std::vector<C> & codecs)
```

AST · строки 311–316

```
312 Объявляет — typename std::vector<C>::const_iterator codec;
313 Цикл — for (codec = codecs.begin(); codec != codecs.end(); ++codec)
314   Вызывает AddCodec(*codec)
```

<a id="sym-2020362"></a>

## cricket::AudioContentDescription::AudioContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 324 · function

```
cricket::AudioContentDescription::AudioContentDescription()
```

AST · строки 324–324

```
324 Пустое тело функции.
```

<a id="sym-2020363"></a>

## cricket::AudioContentDescription::type

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 326 · function

```
MediaType cricket::AudioContentDescription::type() const
```

AST · строки 326–326

```
326 Возвращает MEDIA_TYPE_AUDIO
```

<a id="sym-2020364"></a>

## cricket::AudioContentDescription::as_audio

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 327 · function

```
AudioContentDescription * cricket::AudioContentDescription::as_audio()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 327–327

```
327 Возвращает this
```

<a id="sym-2020365"></a>

## cricket::AudioContentDescription::as_audio

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 328 · function

```
const AudioContentDescription * cricket::AudioContentDescription::as_audio() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 328–328

```
328 Возвращает this
```

<a id="sym-2020366"></a>

## cricket::AudioContentDescription::CloneInternal

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 331 · function

```
AudioContentDescription * cricket::AudioContentDescription::CloneInternal() const
```

AST · строки 331–333

```
332 Возвращает new AudioContentDescription(*this)
```

<a id="sym-2020367"></a>

## cricket::VideoContentDescription::type

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 338 · function

```
MediaType cricket::VideoContentDescription::type() const
```

AST · строки 338–338

```
338 Возвращает MEDIA_TYPE_VIDEO
```

<a id="sym-2020368"></a>

## cricket::VideoContentDescription::as_video

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 339 · function

```
VideoContentDescription * cricket::VideoContentDescription::as_video()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 339–339

```
339 Возвращает this
```

<a id="sym-2020369"></a>

## cricket::VideoContentDescription::as_video

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 340 · function

```
const VideoContentDescription * cricket::VideoContentDescription::as_video() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 340–340

```
340 Возвращает this
```

<a id="sym-2020370"></a>

## cricket::VideoContentDescription::CloneInternal

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 343 · function

```
VideoContentDescription * cricket::VideoContentDescription::CloneInternal() const
```

AST · строки 343–345

```
344 Возвращает new VideoContentDescription(*this)
```

<a id="sym-2020371"></a>

## cricket::SctpDataContentDescription::SctpDataContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 350 · function

```
cricket::SctpDataContentDescription::SctpDataContentDescription()
```

AST · строки 350–350

```
350 Пустое тело функции.
```

<a id="sym-2020372"></a>

## cricket::SctpDataContentDescription::SctpDataContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 351 · function

```
cricket::SctpDataContentDescription::SctpDataContentDescription(const SctpDataContentDescription & o)
```

AST · строки 351–355

```
352 Инициализирует — : MediaContentDescription(o), use_sctpmap_(o.use_sctpmap_), port_(o.port_), max_message_size_(o.max_message_size_)
355 Пустое тело функции.
```

<a id="sym-2020373"></a>

## cricket::SctpDataContentDescription::type

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 356 · function

```
MediaType cricket::SctpDataContentDescription::type() const
```

AST · строки 356–356

```
356 Возвращает MEDIA_TYPE_DATA
```

<a id="sym-2020374"></a>

## cricket::SctpDataContentDescription::as_sctp

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 357 · function

```
SctpDataContentDescription * cricket::SctpDataContentDescription::as_sctp()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 357–357

```
357 Возвращает this
```

<a id="sym-2020375"></a>

## cricket::SctpDataContentDescription::as_sctp

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 358 · function

```
const SctpDataContentDescription * cricket::SctpDataContentDescription::as_sctp() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 358–358

```
358 Возвращает this
```

<a id="sym-2020376"></a>

## cricket::SctpDataContentDescription::has_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 360 · function

```
bool cricket::SctpDataContentDescription::has_codecs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 360–360

```
360 Возвращает false
```

<a id="sym-2020377"></a>

## cricket::SctpDataContentDescription::set_protocol

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 361 · function

```
void cricket::SctpDataContentDescription::set_protocol(absl::string_view protocol)
```

AST · строки 361–364

```
362 Вызывает RTC_DCHECK(IsSctpProtocol(protocol))
363 Записывает в protocol_ значение std::string(protocol)
```

<a id="sym-2020378"></a>

## cricket::SctpDataContentDescription::use_sctpmap

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 366 · function

```
bool cricket::SctpDataContentDescription::use_sctpmap() const
```

AST · строки 366–366

```
366 Возвращает use_sctpmap_
```

<a id="sym-2020379"></a>

## cricket::SctpDataContentDescription::set_use_sctpmap

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 367 · function

```
void cricket::SctpDataContentDescription::set_use_sctpmap(bool enable)
```

Выполняет присваивание use_sctpmap_ из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 367–367

```
367 Записывает в use_sctpmap_ значение enable
```

<a id="sym-2020380"></a>

## cricket::SctpDataContentDescription::port

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 368 · function

```
int cricket::SctpDataContentDescription::port() const
```

AST · строки 368–368

```
368 Возвращает port_
```

<a id="sym-2020381"></a>

## cricket::SctpDataContentDescription::set_port

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 369 · function

```
void cricket::SctpDataContentDescription::set_port(int port)
```

Выполняет присваивание port_ из port. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 369–369

```
369 Записывает в port_ значение port
```

<a id="sym-2020382"></a>

## cricket::SctpDataContentDescription::max_message_size

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 370 · function

```
int cricket::SctpDataContentDescription::max_message_size() const
```

AST · строки 370–370

```
370 Возвращает max_message_size_
```

<a id="sym-2020383"></a>

## cricket::SctpDataContentDescription::set_max_message_size

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 371 · function

```
void cricket::SctpDataContentDescription::set_max_message_size(int max_message_size)
```

Выполняет присваивание max_message_size_ из max_message_size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 371–373

```
372 Записывает в max_message_size_ значение max_message_size
```

<a id="sym-2020384"></a>

## cricket::SctpDataContentDescription::CloneInternal

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 376 · function

```
SctpDataContentDescription * cricket::SctpDataContentDescription::CloneInternal() const
```

AST · строки 376–378

```
377 Возвращает new SctpDataContentDescription(*this)
```

<a id="sym-2020385"></a>

## cricket::UnsupportedContentDescription::UnsupportedContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 388 · function

```
cricket::UnsupportedContentDescription::UnsupportedContentDescription(absl::string_view media_type)
```

AST · строки 388–389

```
389 Инициализирует — : media_type_(media_type)
389 Пустое тело функции.
```

<a id="sym-2020386"></a>

## cricket::UnsupportedContentDescription::type

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 390 · function

```
MediaType cricket::UnsupportedContentDescription::type() const
```

AST · строки 390–390

```
390 Возвращает MEDIA_TYPE_UNSUPPORTED
```

<a id="sym-2020387"></a>

## cricket::UnsupportedContentDescription::as_unsupported

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 392 · function

```
UnsupportedContentDescription * cricket::UnsupportedContentDescription::as_unsupported()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 392–392

```
392 Возвращает this
```

<a id="sym-2020388"></a>

## cricket::UnsupportedContentDescription::as_unsupported

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 393 · function

```
const UnsupportedContentDescription * cricket::UnsupportedContentDescription::as_unsupported() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 393–395

```
394 Возвращает this
```

<a id="sym-2020389"></a>

## cricket::UnsupportedContentDescription::has_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 397 · function

```
bool cricket::UnsupportedContentDescription::has_codecs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 397–397

```
397 Возвращает false
```

<a id="sym-2020390"></a>

## cricket::UnsupportedContentDescription::media_type

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 398 · function

```
const std::string & cricket::UnsupportedContentDescription::media_type() const
```

Границы Ctags · строки 398–398

```
398 Возвращает media_type_
```

<a id="sym-2020391"></a>

## cricket::UnsupportedContentDescription::CloneInternal

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 401 · function

```
UnsupportedContentDescription * cricket::UnsupportedContentDescription::CloneInternal() const
```

AST · строки 401–403

```
402 Возвращает new UnsupportedContentDescription(*this)
```

<a id="sym-2020392"></a>

## cricket::ContentInfo::ContentInfo

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 424 · function

```
cricket::ContentInfo::ContentInfo(MediaProtocolType type)
```

AST · строки 424–424

```
424 Инициализирует — : type(type)
424 Пустое тело функции.
```

<a id="sym-2020393"></a>

## cricket::ContentInfo::~ContentInfo

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 425 · prototype

```
cricket::ContentInfo::~ContentInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020394"></a>

## cricket::ContentInfo::ContentInfo

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 427 · prototype

```
cricket::ContentInfo::ContentInfo(const ContentInfo & o)
```

Комментарий исходника

```
Copy
```

<a id="sym-2020395"></a>

## cricket::ContentInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 428 · prototype

```
ContentInfo & cricket::ContentInfo::operator =(const ContentInfo & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020396"></a>

## cricket::ContentInfo::ContentInfo

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 429 · prototype

```
cricket::ContentInfo::ContentInfo(ContentInfo && o)
```

Явное объявление · строки 429–429

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020397"></a>

## cricket::ContentInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 430 · prototype

```
ContentInfo & cricket::ContentInfo::operator =(ContentInfo && o)
```

Явное объявление · строки 430–430

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2020398"></a>

## cricket::ContentInfo::mid

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 433 · function

```
std::string cricket::ContentInfo::mid() const
```

AST · строки 433–433

```
433 Возвращает name
```

<a id="sym-2020399"></a>

## cricket::ContentInfo::set_mid

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 434 · function

```
void cricket::ContentInfo::set_mid(const std::string & mid)
```

Выполняет присваивание this->name из mid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 434–434

```
434 Записывает в this->name значение mid
```

<a id="sym-2020400"></a>

## cricket::ContentInfo::media_description

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 437 · prototype

```
MediaContentDescription * cricket::ContentInfo::media_description()
```

Комментарий исходника

```
Alias for `description`.
```

<a id="sym-2020401"></a>

## cricket::ContentInfo::media_description

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 438 · prototype

```
const MediaContentDescription * cricket::ContentInfo::media_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020402"></a>

## cricket::ContentInfo::set_media_description

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 440 · function

```
void cricket::ContentInfo::set_media_description(std::unique_ptr<MediaContentDescription> desc)
```

AST · строки 440–442

```
441 Записывает в description_ значение std::move(desc)
```

<a id="sym-2020403"></a>

## cricket::ContentGroup::ContentGroup

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 463 · prototype

```
cricket::ContentGroup::ContentGroup(const std::string & semantics)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020404"></a>

## cricket::ContentGroup::ContentGroup

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 464 · prototype

```
cricket::ContentGroup::ContentGroup(const ContentGroup &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020405"></a>

## cricket::ContentGroup::ContentGroup

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 465 · prototype

```
cricket::ContentGroup::ContentGroup(ContentGroup &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020406"></a>

## cricket::ContentGroup::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 466 · prototype

```
ContentGroup & cricket::ContentGroup::operator =(const ContentGroup &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020407"></a>

## cricket::ContentGroup::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 467 · prototype

```
ContentGroup & cricket::ContentGroup::operator =(ContentGroup &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020408"></a>

## cricket::ContentGroup::~ContentGroup

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 468 · prototype

```
cricket::ContentGroup::~ContentGroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020409"></a>

## cricket::ContentGroup::semantics

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 470 · function

```
const std::string & cricket::ContentGroup::semantics() const
```

Границы Ctags · строки 470–470

```
470 Возвращает semantics_
```

<a id="sym-2020410"></a>

## cricket::ContentGroup::content_names

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 471 · function

```
const ContentNames & cricket::ContentGroup::content_names() const
```

Границы Ctags · строки 471–471

```
471 Возвращает content_names_
```

<a id="sym-2020411"></a>

## cricket::ContentGroup::FirstContentName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 473 · prototype

```
const std::string * cricket::ContentGroup::FirstContentName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020412"></a>

## cricket::ContentGroup::HasContentName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 474 · prototype

```
bool cricket::ContentGroup::HasContentName(absl::string_view content_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020413"></a>

## cricket::ContentGroup::AddContentName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 475 · prototype

```
void cricket::ContentGroup::AddContentName(absl::string_view content_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020414"></a>

## cricket::ContentGroup::RemoveContentName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 476 · prototype

```
bool cricket::ContentGroup::RemoveContentName(absl::string_view content_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020415"></a>

## cricket::ContentGroup::ToString

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 478 · prototype

```
std::string cricket::ContentGroup::ToString() const
```

Комментарий исходника

```
for debugging
```

<a id="sym-2020416"></a>

## cricket::FindContentInfoByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 488 · prototype

```
const ContentInfo * cricket::FindContentInfoByName(const ContentInfos & contents,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020417"></a>

## cricket::FindContentInfoByType

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 490 · prototype

```
const ContentInfo * cricket::FindContentInfoByType(const ContentInfos & contents,const std::string & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020418"></a>

## cricket::SessionDescription::SessionDescription

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 507 · prototype

```
cricket::SessionDescription::SessionDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020419"></a>

## cricket::SessionDescription::~SessionDescription

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 508 · prototype

```
cricket::SessionDescription::~SessionDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020420"></a>

## cricket::SessionDescription::Clone

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 510 · prototype

```
std::unique_ptr<SessionDescription> cricket::SessionDescription::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020421"></a>

## cricket::SessionDescription::contents

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 513 · function

```
const ContentInfos & cricket::SessionDescription::contents() const
```

Границы Ctags · строки 513–513

```
513 Возвращает contents_
```

<a id="sym-2020422"></a>

## cricket::SessionDescription::contents

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 514 · function

```
ContentInfos & cricket::SessionDescription::contents()
```

Границы Ctags · строки 514–514

```
514 Возвращает contents_
```

<a id="sym-2020423"></a>

## cricket::SessionDescription::GetContentByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 515 · prototype

```
const ContentInfo * cricket::SessionDescription::GetContentByName(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020424"></a>

## cricket::SessionDescription::GetContentByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 516 · prototype

```
ContentInfo * cricket::SessionDescription::GetContentByName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020425"></a>

## cricket::SessionDescription::GetContentDescriptionByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 517 · prototype

```
const MediaContentDescription * cricket::SessionDescription::GetContentDescriptionByName(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020426"></a>

## cricket::SessionDescription::GetContentDescriptionByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 519 · prototype

```
MediaContentDescription * cricket::SessionDescription::GetContentDescriptionByName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020427"></a>

## cricket::SessionDescription::FirstContentByType

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 520 · prototype

```
const ContentInfo * cricket::SessionDescription::FirstContentByType(MediaProtocolType type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020428"></a>

## cricket::SessionDescription::FirstContent

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 521 · prototype

```
const ContentInfo * cricket::SessionDescription::FirstContent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020429"></a>

## cricket::SessionDescription::AddContent

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 525 · prototype

```
void cricket::SessionDescription::AddContent(const std::string & name,MediaProtocolType type,std::unique_ptr<MediaContentDescription> description)
```

Комментарий исходника

```
Content mutators.
Adds a content to this description. Takes ownership of ContentDescription*.
```

<a id="sym-2020430"></a>

## cricket::SessionDescription::AddContent

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 528 · prototype

```
void cricket::SessionDescription::AddContent(const std::string & name,MediaProtocolType type,bool rejected,std::unique_ptr<MediaContentDescription> description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020431"></a>

## cricket::SessionDescription::AddContent

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 532 · prototype

```
void cricket::SessionDescription::AddContent(const std::string & name,MediaProtocolType type,bool rejected,bool bundle_only,std::unique_ptr<MediaContentDescription> description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020432"></a>

## cricket::SessionDescription::AddContent

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 537 · prototype

```
void cricket::SessionDescription::AddContent(ContentInfo && content)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020433"></a>

## cricket::SessionDescription::RemoveContentByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 539 · prototype

```
bool cricket::SessionDescription::RemoveContentByName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020434"></a>

## cricket::SessionDescription::transport_infos

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 542 · function

```
const TransportInfos & cricket::SessionDescription::transport_infos() const
```

Границы Ctags · строки 542–542

```
542 Возвращает transport_infos_
```

<a id="sym-2020435"></a>

## cricket::SessionDescription::transport_infos

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 543 · function

```
TransportInfos & cricket::SessionDescription::transport_infos()
```

Границы Ctags · строки 543–543

```
543 Возвращает transport_infos_
```

<a id="sym-2020436"></a>

## cricket::SessionDescription::GetTransportInfoByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 544 · prototype

```
const TransportInfo * cricket::SessionDescription::GetTransportInfoByName(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020437"></a>

## cricket::SessionDescription::GetTransportInfoByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 545 · prototype

```
TransportInfo * cricket::SessionDescription::GetTransportInfoByName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020438"></a>

## cricket::SessionDescription::GetTransportDescriptionByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 546 · function

```
const TransportDescription * cricket::SessionDescription::GetTransportDescriptionByName(const std::string & name) const
```

AST · строки 546–550

```
548 Объявляет — const TransportInfo* tinfo = GetTransportInfoByName(name);
549 Возвращает tinfo ? &tinfo->description : NULL
```

<a id="sym-2020439"></a>

## cricket::SessionDescription::set_transport_infos

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 553 · function

```
void cricket::SessionDescription::set_transport_infos(const TransportInfos & transport_infos)
```

Выполняет присваивание transport_infos_ из transport_infos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 553–555

```
554 Записывает в transport_infos_ значение transport_infos
```

<a id="sym-2020440"></a>

## cricket::SessionDescription::AddTransportInfo

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 557 · prototype

```
void cricket::SessionDescription::AddTransportInfo(const TransportInfo & transport_info)
```

Комментарий исходника

```
Adds a TransportInfo to this description.
```

<a id="sym-2020441"></a>

## cricket::SessionDescription::RemoveTransportInfoByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 558 · prototype

```
bool cricket::SessionDescription::RemoveTransportInfoByName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020442"></a>

## cricket::SessionDescription::groups

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 561 · function

```
const ContentGroups & cricket::SessionDescription::groups() const
```

Границы Ctags · строки 561–561

```
561 Возвращает content_groups_
```

<a id="sym-2020443"></a>

## cricket::SessionDescription::GetGroupByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 562 · prototype

```
const ContentGroup * cricket::SessionDescription::GetGroupByName(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020444"></a>

## cricket::SessionDescription::GetGroupsByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 563 · prototype

```
std::vector<const ContentGroup * > cricket::SessionDescription::GetGroupsByName(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020445"></a>

## cricket::SessionDescription::HasGroup

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 565 · prototype

```
bool cricket::SessionDescription::HasGroup(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020446"></a>

## cricket::SessionDescription::AddGroup

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 568 · function

```
void cricket::SessionDescription::AddGroup(const ContentGroup & group)
```

Передаёт управление content_groups_.push_back с аргументами group. Сам вызов записан как отдельная инструкция.

AST · строки 568–568

```
568 Вызывает content_groups_.push_back(group)
```

<a id="sym-2020447"></a>

## cricket::SessionDescription::RemoveGroupByName

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 570 · prototype

```
void cricket::SessionDescription::RemoveGroupByName(const std::string & name)
```

Комментарий исходника

```
Remove the first group with the same semantics specified by `name`.
```

<a id="sym-2020448"></a>

## cricket::SessionDescription::set_msid_supported

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 573 · function

```
void cricket::SessionDescription::set_msid_supported(bool supported)
```

Выполняет присваивание msid_supported_ из supported. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 573–573

```
573 Записывает в msid_supported_ значение supported
```

<a id="sym-2020449"></a>

## cricket::SessionDescription::msid_supported

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 574 · function

```
bool cricket::SessionDescription::msid_supported() const
```

AST · строки 574–574

```
574 Возвращает msid_supported_
```

<a id="sym-2020450"></a>

## cricket::SessionDescription::set_msid_signaling

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 578 · function

```
void cricket::SessionDescription::set_msid_signaling(int msid_signaling)
```

Выполняет присваивание msid_signaling_ из msid_signaling. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–580

```
579 Записывает в msid_signaling_ значение msid_signaling
```

<a id="sym-2020451"></a>

## cricket::SessionDescription::msid_signaling

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 581 · function

```
int cricket::SessionDescription::msid_signaling() const
```

AST · строки 581–581

```
581 Возвращает msid_signaling_
```

<a id="sym-2020452"></a>

## cricket::SessionDescription::set_extmap_allow_mixed

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 585 · function

```
void cricket::SessionDescription::set_extmap_allow_mixed(bool supported)
```

AST · строки 585–598

```
586 Записывает в extmap_allow_mixed_ значение supported
587 Объявляет — MediaContentDescription::ExtmapAllowMixed media_level_setting = supported ? MediaContentDescription::kSession : MediaContentDescription::kNo;
590 Перебор — for (auto& content : contents_)
592   Если (supported || content.media_description()->extmap_allow_mixed_enum() != MediaContentDescription::kMedia)
594     Вызывает content.media_description()->set_extmap_allow_mixed_enum( media_level_setting)
```

<a id="sym-2020453"></a>

## cricket::SessionDescription::extmap_allow_mixed

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 599 · function

```
bool cricket::SessionDescription::extmap_allow_mixed() const
```

AST · строки 599–599

```
599 Возвращает extmap_allow_mixed_
```

<a id="sym-2020454"></a>

## cricket::SessionDescription::SessionDescription

Source/ThirdParty/WebRTC/5414/Include/pc/session_description.h, строка 602 · prototype

```
cricket::SessionDescription::SessionDescription(const SessionDescription &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020455"></a>

## cricket::SimulcastLayer::SimulcastLayer

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 28 · prototype

```
cricket::SimulcastLayer::SimulcastLayer(absl::string_view rid,bool is_paused)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020456"></a>

## cricket::SimulcastLayer::SimulcastLayer

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 30 · prototype

```
cricket::SimulcastLayer::SimulcastLayer(const SimulcastLayer & other)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020457"></a>

## cricket::SimulcastLayer::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 31 · prototype

```
SimulcastLayer & cricket::SimulcastLayer::operator =(const SimulcastLayer & other)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2020458"></a>

## cricket::SimulcastLayer::operator ==

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 32 · prototype

```
bool cricket::SimulcastLayer::operator ==(const SimulcastLayer & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020459"></a>

## cricket::SimulcastLayerList::AddLayer

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 63 · prototype

```
void cricket::SimulcastLayerList::AddLayer(const SimulcastLayer & layer)
```

Комментарий исходника

```
Use to add a layer when there will be no alternatives.
```

<a id="sym-2020460"></a>

## cricket::SimulcastLayerList::AddLayerWithAlternatives

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 67 · prototype

```
void cricket::SimulcastLayerList::AddLayerWithAlternatives(const std::vector<SimulcastLayer> & layers)
```

Комментарий исходника

```
Use to add a list of alternatives.
The alternatives should be specified in order of preference.
```

<a id="sym-2020461"></a>

## cricket::SimulcastLayerList::begin

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 71 · function

```
const_iterator cricket::SimulcastLayerList::begin() const
```

Возвращает результат list_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает list_.begin()
```

<a id="sym-2020462"></a>

## cricket::SimulcastLayerList::end

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 73 · function

```
const_iterator cricket::SimulcastLayerList::end() const
```

Возвращает результат list_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает list_.end()
```

<a id="sym-2020463"></a>

## cricket::SimulcastLayerList::operator []

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 75 · prototype

```
const std::vector<SimulcastLayer> & cricket::SimulcastLayerList::operator [](size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020464"></a>

## cricket::SimulcastLayerList::size

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 77 · function

```
size_t cricket::SimulcastLayerList::size() const
```

Возвращает результат list_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает list_.size()
```

<a id="sym-2020465"></a>

## cricket::SimulcastLayerList::empty

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 78 · function

```
bool cricket::SimulcastLayerList::empty() const
```

Возвращает результат list_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает list_.empty()
```

<a id="sym-2020466"></a>

## cricket::SimulcastLayerList::GetAllLayers

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 82 · prototype

```
std::vector<SimulcastLayer> cricket::SimulcastLayerList::GetAllLayers() const
```

Комментарий исходника

```
Provides access to all the layers in the simulcast without their
association into groups of alternatives.
```

<a id="sym-2020467"></a>

## cricket::SimulcastDescription::send_layers

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 98 · function

```
const SimulcastLayerList & cricket::SimulcastDescription::send_layers() const
```

Границы Ctags · строки 98–98

```
98 Возвращает send_layers_
```

<a id="sym-2020468"></a>

## cricket::SimulcastDescription::send_layers

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 99 · function

```
SimulcastLayerList & cricket::SimulcastDescription::send_layers()
```

Границы Ctags · строки 99–99

```
99 Возвращает send_layers_
```

<a id="sym-2020469"></a>

## cricket::SimulcastDescription::receive_layers

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 101 · function

```
const SimulcastLayerList & cricket::SimulcastDescription::receive_layers() const
```

Границы Ctags · строки 101–101

```
101 Возвращает receive_layers_
```

<a id="sym-2020470"></a>

## cricket::SimulcastDescription::receive_layers

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 102 · function

```
SimulcastLayerList & cricket::SimulcastDescription::receive_layers()
```

Границы Ctags · строки 102–102

```
102 Возвращает receive_layers_
```

<a id="sym-2020471"></a>

## cricket::SimulcastDescription::empty

Source/ThirdParty/WebRTC/5414/Include/pc/simulcast_description.h, строка 104 · prototype

```
bool cricket::SimulcastDescription::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020472"></a>

## cricket::SrtpFilter::SrtpFilter

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 50 · prototype

```
cricket::SrtpFilter::SrtpFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020473"></a>

## cricket::SrtpFilter::~SrtpFilter

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 51 · prototype

```
cricket::SrtpFilter::~SrtpFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020474"></a>

## cricket::SrtpFilter::IsActive

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 54 · prototype

```
bool cricket::SrtpFilter::IsActive() const
```

Комментарий исходника

```
Whether the filter is active (i.e. crypto has been properly negotiated).
```

<a id="sym-2020475"></a>

## cricket::SrtpFilter::Process

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 59 · prototype

```
bool cricket::SrtpFilter::Process(const std::vector<CryptoParams> & cryptos,webrtc::SdpType type,ContentSource source)
```

Комментарий исходника

```
Handle the offer/answer negotiation of the crypto parameters internally.
TODO(zhihuang): Make SetOffer/ProvisionalAnswer/Answer private as helper
methods once start using Process.
```

<a id="sym-2020476"></a>

## cricket::SrtpFilter::SetOffer

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 66 · prototype

```
bool cricket::SrtpFilter::SetOffer(const std::vector<CryptoParams> & offer_params,ContentSource source)
```

Комментарий исходника

```
Indicates which crypto algorithms and keys were contained in the offer.
offer_params should contain a list of available parameters to use, or none,
if crypto is not desired. This must be called before SetAnswer.
```

<a id="sym-2020477"></a>

## cricket::SrtpFilter::SetProvisionalAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 70 · prototype

```
bool cricket::SrtpFilter::SetProvisionalAnswer(const std::vector<CryptoParams> & answer_params,ContentSource source)
```

Комментарий исходника

```
Same as SetAnwer. But multiple calls are allowed to SetProvisionalAnswer
after a call to SetOffer.
```

<a id="sym-2020478"></a>

## cricket::SrtpFilter::SetAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 77 · prototype

```
bool cricket::SrtpFilter::SetAnswer(const std::vector<CryptoParams> & answer_params,ContentSource source)
```

Комментарий исходника

```
Indicates which crypto algorithms and keys were contained in the answer.
answer_params should contain the negotiated parameters, which may be none,
if crypto was not desired or could not be negotiated (and not required).
This must be called after SetOffer. If crypto negotiation completes
successfully, this will advance the filter to the active state.
```

<a id="sym-2020479"></a>

## cricket::SrtpFilter::ResetParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 80 · prototype

```
bool cricket::SrtpFilter::ResetParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020480"></a>

## cricket::SrtpFilter::ParseKeyParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 82 · prototype

```
bool cricket::SrtpFilter::ParseKeyParams(const std::string & params,uint8_t * key,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020481"></a>

## cricket::SrtpFilter::send_cipher_suite

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 86 · function

```
absl::optional<int> cricket::SrtpFilter::send_cipher_suite()
```

AST · строки 86–86

```
86 Возвращает send_cipher_suite_
```

<a id="sym-2020482"></a>

## cricket::SrtpFilter::recv_cipher_suite

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 87 · function

```
absl::optional<int> cricket::SrtpFilter::recv_cipher_suite()
```

AST · строки 87–87

```
87 Возвращает recv_cipher_suite_
```

<a id="sym-2020483"></a>

## cricket::SrtpFilter::send_key

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 89 · function

```
rtc::ArrayView<const uint8_t> cricket::SrtpFilter::send_key()
```

AST · строки 89–89

```
89 Возвращает send_key_
```

<a id="sym-2020484"></a>

## cricket::SrtpFilter::recv_key

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 90 · function

```
rtc::ArrayView<const uint8_t> cricket::SrtpFilter::recv_key()
```

AST · строки 90–90

```
90 Возвращает recv_key_
```

<a id="sym-2020485"></a>

## cricket::SrtpFilter::ExpectOffer

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 93 · prototype

```
bool cricket::SrtpFilter::ExpectOffer(ContentSource source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020486"></a>

## cricket::SrtpFilter::StoreParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 95 · prototype

```
bool cricket::SrtpFilter::StoreParams(const std::vector<CryptoParams> & params,ContentSource source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020487"></a>

## cricket::SrtpFilter::ExpectAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 98 · prototype

```
bool cricket::SrtpFilter::ExpectAnswer(ContentSource source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020488"></a>

## cricket::SrtpFilter::DoSetAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 100 · prototype

```
bool cricket::SrtpFilter::DoSetAnswer(const std::vector<CryptoParams> & answer_params,ContentSource source,bool final)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020489"></a>

## cricket::SrtpFilter::NegotiateParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 104 · prototype

```
bool cricket::SrtpFilter::NegotiateParams(const std::vector<CryptoParams> & answer_params,CryptoParams * selected_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020490"></a>

## cricket::SrtpFilter::ApplySendParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 108 · prototype

```
bool cricket::SrtpFilter::ApplySendParams(const CryptoParams & send_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020491"></a>

## cricket::SrtpFilter::ApplyRecvParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_filter.h, строка 110 · prototype

```
bool cricket::SrtpFilter::ApplyRecvParams(const CryptoParams & recv_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020492"></a>

## cricket::ProhibitLibsrtpInitialization

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 33 · prototype

```
void cricket::ProhibitLibsrtpInitialization()
```

Комментарий исходника

```
Prohibits webrtc from initializing libsrtp. This can be used if libsrtp is
initialized by another library or explicitly. Note that this must be called
before creating an SRTP session with WebRTC.
```

<a id="sym-2020493"></a>

## cricket::SrtpSession::SrtpSession

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 38 · prototype

```
cricket::SrtpSession::SrtpSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020494"></a>

## cricket::SrtpSession::SrtpSession

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 39 · prototype

```
cricket::SrtpSession::SrtpSession(const webrtc::FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020495"></a>

## cricket::SrtpSession::~SrtpSession

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 40 · prototype

```
cricket::SrtpSession::~SrtpSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020496"></a>

## cricket::SrtpSession::SrtpSession

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 42 · prototype

```
cricket::SrtpSession::SrtpSession(const SrtpSession &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2020497"></a>

## cricket::SrtpSession::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 43 · prototype

```
SrtpSession & cricket::SrtpSession::operator =(const SrtpSession &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2020498"></a>

## cricket::SrtpSession::SetSend

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 47 · prototype

```
bool cricket::SrtpSession::SetSend(int cs,const uint8_t * key,size_t len,const std::vector<int> & extension_ids)
```

Комментарий исходника

```
Configures the session for sending data using the specified
cipher-suite and key. Receiving must be done by a separate session.
```

<a id="sym-2020499"></a>

## cricket::SrtpSession::UpdateSend

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 51 · prototype

```
bool cricket::SrtpSession::UpdateSend(int cs,const uint8_t * key,size_t len,const std::vector<int> & extension_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020500"></a>

## cricket::SrtpSession::SetRecv

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 58 · prototype

```
bool cricket::SrtpSession::SetRecv(int cs,const uint8_t * key,size_t len,const std::vector<int> & extension_ids)
```

Комментарий исходника

```
Configures the session for receiving data using the specified
cipher-suite and key. Sending must be done by a separate session.
```

<a id="sym-2020501"></a>

## cricket::SrtpSession::UpdateRecv

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 62 · prototype

```
bool cricket::SrtpSession::UpdateRecv(int cs,const uint8_t * key,size_t len,const std::vector<int> & extension_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020502"></a>

## cricket::SrtpSession::ProtectRtp

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 69 · prototype

```
bool cricket::SrtpSession::ProtectRtp(void * data,int in_len,int max_len,int * out_len)
```

Комментарий исходника

```
Encrypts/signs an individual RTP/RTCP packet, in-place.
If an HMAC is used, this will increase the packet size.
```

<a id="sym-2020503"></a>

## cricket::SrtpSession::ProtectRtp

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 71 · prototype

```
bool cricket::SrtpSession::ProtectRtp(void * data,int in_len,int max_len,int * out_len,int64_t * index)
```

Комментарий исходника

```
Overloaded version, outputs packet index.
```

<a id="sym-2020504"></a>

## cricket::SrtpSession::ProtectRtcp

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 76 · prototype

```
bool cricket::SrtpSession::ProtectRtcp(void * data,int in_len,int max_len,int * out_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020505"></a>

## cricket::SrtpSession::UnprotectRtp

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 79 · prototype

```
bool cricket::SrtpSession::UnprotectRtp(void * data,int in_len,int * out_len)
```

Комментарий исходника

```
Decrypts/verifies an invidiual RTP/RTCP packet.
If an HMAC is used, this will decrease the packet size.
```

<a id="sym-2020506"></a>

## cricket::SrtpSession::UnprotectRtcp

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 80 · prototype

```
bool cricket::SrtpSession::UnprotectRtcp(void * data,int in_len,int * out_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020507"></a>

## cricket::SrtpSession::GetRtpAuthParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 83 · prototype

```
bool cricket::SrtpSession::GetRtpAuthParams(uint8_t ** key,int * key_len,int * tag_len)
```

Комментарий исходника

```
Helper method to get authentication params.
```

<a id="sym-2020508"></a>

## cricket::SrtpSession::GetSrtpOverhead

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 85 · prototype

```
int cricket::SrtpSession::GetSrtpOverhead() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020509"></a>

## cricket::SrtpSession::EnableExternalAuth

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 92 · prototype

```
void cricket::SrtpSession::EnableExternalAuth()
```

Комментарий исходника

```
If external auth is enabled, SRTP will write a dummy auth tag that then
later must get replaced before the packet is sent out. Only supported for
non-GCM cipher suites and can be checked through "IsExternalAuthActive"
if it is actually used. This method is only valid before the RTP params
have been set.
```

<a id="sym-2020510"></a>

## cricket::SrtpSession::IsExternalAuthEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 93 · prototype

```
bool cricket::SrtpSession::IsExternalAuthEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020511"></a>

## cricket::SrtpSession::IsExternalAuthActive

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 98 · prototype

```
bool cricket::SrtpSession::IsExternalAuthActive() const
```

Комментарий исходника

```
A SRTP session supports external creation of the auth tag if a non-GCM
cipher is used. This method is only valid after the RTP params have
been set.
```

<a id="sym-2020512"></a>

## cricket::SrtpSession::DoSetKey

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 101 · prototype

```
bool cricket::SrtpSession::DoSetKey(int type,int cs,const uint8_t * key,size_t len,const std::vector<int> & extension_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020513"></a>

## cricket::SrtpSession::SetKey

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 106 · prototype

```
bool cricket::SrtpSession::SetKey(int type,int cs,const uint8_t * key,size_t len,const std::vector<int> & extension_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020514"></a>

## cricket::SrtpSession::UpdateKey

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 111 · prototype

```
bool cricket::SrtpSession::UpdateKey(int type,int cs,const uint8_t * key,size_t len,const std::vector<int> & extension_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020515"></a>

## cricket::SrtpSession::GetSendStreamPacketIndex

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 117 · prototype

```
bool cricket::SrtpSession::GetSendStreamPacketIndex(void * data,int in_len,int64_t * index)
```

Комментарий исходника

```
Returns send stream current packet index from srtp db.
```

<a id="sym-2020516"></a>

## cricket::SrtpSession::DumpPacket

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 121 · prototype

```
void cricket::SrtpSession::DumpPacket(const void * buf,int len,bool outbound)
```

Комментарий исходника

```
Writes unencrypted packets in text2pcap format to the log file
for debugging.
```

<a id="sym-2020517"></a>

## cricket::SrtpSession::HandleEvent

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 123 · prototype

```
void cricket::SrtpSession::HandleEvent(const srtp_event_data_t * ev)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020518"></a>

## cricket::SrtpSession::HandleEventThunk

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_session.h, строка 124 · prototype

```
void cricket::SrtpSession::HandleEventThunk(srtp_event_data_t * ev)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020519"></a>

## webrtc::SrtpTransport::SrtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 40 · prototype

```
webrtc::SrtpTransport::SrtpTransport(bool rtcp_mux_enabled,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020520"></a>

## webrtc::SrtpTransport::~SrtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 42 · prototype

```
webrtc::SrtpTransport::~SrtpTransport()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020521"></a>

## webrtc::SrtpTransport::SetSrtpSendKey

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 44 · prototype

```
RTCError webrtc::SrtpTransport::SetSrtpSendKey(const cricket::CryptoParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020522"></a>

## webrtc::SrtpTransport::SetSrtpReceiveKey

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 45 · prototype

```
RTCError webrtc::SrtpTransport::SetSrtpReceiveKey(const cricket::CryptoParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020523"></a>

## webrtc::SrtpTransport::SendRtpPacket

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 47 · prototype

```
bool webrtc::SrtpTransport::SendRtpPacket(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020524"></a>

## webrtc::SrtpTransport::SendRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 51 · prototype

```
bool webrtc::SrtpTransport::SendRtcpPacket(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020525"></a>

## webrtc::SrtpTransport::IsSrtpActive

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 57 · prototype

```
bool webrtc::SrtpTransport::IsSrtpActive() const
```

Комментарий исходника

```
The transport becomes active if the send_session_ and recv_session_ are
created.
```

<a id="sym-2020526"></a>

## webrtc::SrtpTransport::IsWritable

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 59 · prototype

```
bool webrtc::SrtpTransport::IsWritable(bool rtcp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020527"></a>

## webrtc::SrtpTransport::SetRtpParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 64 · prototype

```
bool webrtc::SrtpTransport::SetRtpParams(int send_cs,const uint8_t * send_key,int send_key_len,const std::vector<int> & send_extension_ids,int recv_cs,const uint8_t * recv_key,int recv_key_len,const std::vector<int> & recv_extension_ids)
```

Комментарий исходника

```
Create new send/recv sessions and set the negotiated crypto keys for RTP
packet encryption. The keys can either come from SDES negotiation or DTLS
handshake.
```

<a id="sym-2020528"></a>

## webrtc::SrtpTransport::SetRtcpParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 76 · prototype

```
bool webrtc::SrtpTransport::SetRtcpParams(int send_cs,const uint8_t * send_key,int send_key_len,const std::vector<int> & send_extension_ids,int recv_cs,const uint8_t * recv_key,int recv_key_len,const std::vector<int> & recv_extension_ids)
```

Комментарий исходника

```
Create new send/recv sessions and set the negotiated crypto keys for RTCP
packet encryption. The keys can either come from SDES negotiation or DTLS
handshake.
```

<a id="sym-2020529"></a>

## webrtc::SrtpTransport::ResetParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 85 · prototype

```
void webrtc::SrtpTransport::ResetParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020530"></a>

## webrtc::SrtpTransport::EnableExternalAuth

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 92 · prototype

```
void webrtc::SrtpTransport::EnableExternalAuth()
```

Комментарий исходника

```
If external auth is enabled, SRTP will write a dummy auth tag that then
later must get replaced before the packet is sent out. Only supported for
non-GCM cipher suites and can be checked through "IsExternalAuthActive"
if it is actually used. This method is only valid before the RTP params
have been set.
```

<a id="sym-2020531"></a>

## webrtc::SrtpTransport::IsExternalAuthEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 93 · prototype

```
bool webrtc::SrtpTransport::IsExternalAuthEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020532"></a>

## webrtc::SrtpTransport::IsExternalAuthActive

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 98 · prototype

```
bool webrtc::SrtpTransport::IsExternalAuthActive() const
```

Комментарий исходника

```
A SrtpTransport supports external creation of the auth tag if a non-GCM
cipher is used. This method is only valid after the RTP params have
been set.
```

<a id="sym-2020533"></a>

## webrtc::SrtpTransport::GetSrtpOverhead

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 101 · prototype

```
bool webrtc::SrtpTransport::GetSrtpOverhead(int * srtp_overhead) const
```

Комментарий исходника

```
Returns srtp overhead for rtp packets.
```

<a id="sym-2020534"></a>

## webrtc::SrtpTransport::GetRtpAuthParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 104 · prototype

```
bool webrtc::SrtpTransport::GetRtpAuthParams(uint8_t ** key,int * key_len,int * tag_len)
```

Комментарий исходника

```
Returns rtp auth params from srtp context.
```

<a id="sym-2020535"></a>

## webrtc::SrtpTransport::CacheRtpAbsSendTimeHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 108 · function

```
void webrtc::SrtpTransport::CacheRtpAbsSendTimeHeaderExtension(int rtp_abs_sendtime_extn_id)
```

Выполняет присваивание rtp_abs_sendtime_extn_id_ из rtp_abs_sendtime_extn_id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–110

```
109 Записывает в rtp_abs_sendtime_extn_id_ значение rtp_abs_sendtime_extn_id
```

<a id="sym-2020536"></a>

## webrtc::SrtpTransport::MaybeUpdateWritableState

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 114 · prototype

```
void webrtc::SrtpTransport::MaybeUpdateWritableState()
```

Комментарий исходника

```
If the writable state changed, fire the SignalWritableState.
```

<a id="sym-2020537"></a>

## webrtc::SrtpTransport::ConnectToRtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 117 · prototype

```
void webrtc::SrtpTransport::ConnectToRtpTransport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020538"></a>

## webrtc::SrtpTransport::CreateSrtpSessions

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 118 · prototype

```
void webrtc::SrtpTransport::CreateSrtpSessions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020539"></a>

## webrtc::SrtpTransport::OnRtpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 120 · prototype

```
void webrtc::SrtpTransport::OnRtpPacketReceived(rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020540"></a>

## webrtc::SrtpTransport::OnRtcpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 122 · prototype

```
void webrtc::SrtpTransport::OnRtcpPacketReceived(rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020541"></a>

## webrtc::SrtpTransport::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 124 · prototype

```
void webrtc::SrtpTransport::OnNetworkRouteChanged(absl::optional<rtc::NetworkRoute> network_route)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020542"></a>

## webrtc::SrtpTransport::OnWritableState

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 128 · prototype

```
void webrtc::SrtpTransport::OnWritableState(rtc::PacketTransportInternal * packet_transport)
```

Комментарий исходника

```
Override the RtpTransport::OnWritableState.
```

<a id="sym-2020543"></a>

## webrtc::SrtpTransport::ProtectRtp

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 130 · prototype

```
bool webrtc::SrtpTransport::ProtectRtp(void * data,int in_len,int max_len,int * out_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020544"></a>

## webrtc::SrtpTransport::ProtectRtp

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 133 · prototype

```
bool webrtc::SrtpTransport::ProtectRtp(void * data,int in_len,int max_len,int * out_len,int64_t * index)
```

Комментарий исходника

```
Overloaded version, outputs packet index.
```

<a id="sym-2020545"></a>

## webrtc::SrtpTransport::ProtectRtcp

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 138 · prototype

```
bool webrtc::SrtpTransport::ProtectRtcp(void * data,int in_len,int max_len,int * out_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020546"></a>

## webrtc::SrtpTransport::UnprotectRtp

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 142 · prototype

```
bool webrtc::SrtpTransport::UnprotectRtp(void * data,int in_len,int * out_len)
```

Комментарий исходника

```
Decrypts/verifies an invidiual RTP/RTCP packet.
If an HMAC is used, this will decrease the packet size.
```

<a id="sym-2020547"></a>

## webrtc::SrtpTransport::UnprotectRtcp

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 144 · prototype

```
bool webrtc::SrtpTransport::UnprotectRtcp(void * data,int in_len,int * out_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020548"></a>

## webrtc::SrtpTransport::MaybeSetKeyParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 146 · prototype

```
bool webrtc::SrtpTransport::MaybeSetKeyParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020549"></a>

## webrtc::SrtpTransport::ParseKeyParams

Source/ThirdParty/WebRTC/5414/Include/pc/srtp_transport.h, строка 147 · prototype

```
bool webrtc::SrtpTransport::ParseKeyParams(const std::string & key_params,uint8_t * key,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020550"></a>

## webrtc::StreamCollection::Create

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 25 · function

```
rtc::scoped_refptr<StreamCollection> webrtc::StreamCollection::Create()
```

AST · строки 25–27

```
26 Возвращает rtc::make_ref_counted<StreamCollection>()
```

<a id="sym-2020551"></a>

## webrtc::StreamCollection::Create

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 29 · function

```
rtc::scoped_refptr<StreamCollection> webrtc::StreamCollection::Create(StreamCollection * streams)
```

AST · строки 29–32

```
31 Возвращает rtc::make_ref_counted<StreamCollection>(streams)
```

<a id="sym-2020552"></a>

## webrtc::StreamCollection::count

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 34 · function

```
size_t webrtc::StreamCollection::count()
```

Возвращает результат media_streams_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает media_streams_.size()
```

<a id="sym-2020553"></a>

## webrtc::StreamCollection::at

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 36 · function

```
MediaStreamInterface * webrtc::StreamCollection::at(size_t index)
```

AST · строки 36–38

```
37 Возвращает media_streams_.at(index).get()
```

<a id="sym-2020554"></a>

## webrtc::StreamCollection::find

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 40 · function

```
MediaStreamInterface * webrtc::StreamCollection::find(const std::string & id)
```

AST · строки 40–48

```
41 Цикл — for (StreamVector::iterator it = media_streams_.begin(); it != media_streams_.end(); ++it)
43   Если ((*it)->id().compare(id) == 0)
44     Возвращает (*it).get()
47 Возвращает NULL
```

<a id="sym-2020555"></a>

## webrtc::StreamCollection::FindAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 50 · function

```
MediaStreamTrackInterface * webrtc::StreamCollection::FindAudioTrack(const std::string & id)
```

AST · строки 50–59

```
51 Цикл — for (size_t i = 0; i < media_streams_.size(); ++i)
52   Объявляет — MediaStreamTrackInterface* track = media_streams_[i]->FindAudioTrack(id).get();
54   Если (track)
55     Возвращает track
58 Возвращает NULL
```

<a id="sym-2020556"></a>

## webrtc::StreamCollection::FindVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 61 · function

```
MediaStreamTrackInterface * webrtc::StreamCollection::FindVideoTrack(const std::string & id)
```

AST · строки 61–70

```
62 Цикл — for (size_t i = 0; i < media_streams_.size(); ++i)
63   Объявляет — MediaStreamTrackInterface* track = media_streams_[i]->FindVideoTrack(id).get();
65   Если (track)
66     Возвращает track
69 Возвращает NULL
```

<a id="sym-2020557"></a>

## webrtc::StreamCollection::AddStream

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 72 · function

```
void webrtc::StreamCollection::AddStream(rtc::scoped_refptr<MediaStreamInterface> stream)
```

AST · строки 72–79

```
73 Цикл — for (StreamVector::iterator it = media_streams_.begin(); it != media_streams_.end(); ++it)
75   Если ((*it)->id().compare(stream->id()) == 0)
76     Завершает вызов без значения
78 Вызывает media_streams_.push_back(std::move(stream))
```

<a id="sym-2020558"></a>

## webrtc::StreamCollection::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 81 · function

```
void webrtc::StreamCollection::RemoveStream(MediaStreamInterface * remove_stream)
```

AST · строки 81–89

```
82 Цикл — for (StreamVector::iterator it = media_streams_.begin(); it != media_streams_.end(); ++it)
84   Если ((*it)->id().compare(remove_stream->id()) == 0)
85     Вызывает media_streams_.erase(it)
86     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2020559"></a>

## webrtc::StreamCollection::StreamCollection

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 92 · function

```
webrtc::StreamCollection::StreamCollection()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-2020560"></a>

## webrtc::StreamCollection::StreamCollection

Source/ThirdParty/WebRTC/5414/Include/pc/stream_collection.h, строка 93 · function

```
webrtc::StreamCollection::StreamCollection(StreamCollection * original)
```

AST · строки 93–94

```
94 Инициализирует — : media_streams_(original->media_streams_)
94 Пустое тело функции.
```

<a id="sym-2020561"></a>

## webrtc::InitializeAndroidObjects

Source/ThirdParty/WebRTC/5414/Include/pc/test/android_test_initializer.h, строка 16 · prototype

```
void webrtc::InitializeAndroidObjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020562"></a>

## FakeAudioCaptureModule::Create

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 49 · prototype

```
rtc::scoped_refptr<FakeAudioCaptureModule> FakeAudioCaptureModule::Create()
```

Комментарий исходника

```
Creates a FakeAudioCaptureModule or returns NULL on failure.
```

<a id="sym-2020563"></a>

## FakeAudioCaptureModule::frames_received

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 54 · prototype

```
int FakeAudioCaptureModule::frames_received() const
```

Комментарий исходника

```
Returns the number of frames that have been successfully pulled by the
instance. Note that correctly detecting success can only be done if the
pulled frame was generated/pushed from a FakeAudioCaptureModule.
```

<a id="sym-2020564"></a>

## FakeAudioCaptureModule::ActiveAudioLayer

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 56 · prototype

```
int32_t FakeAudioCaptureModule::ActiveAudioLayer(AudioLayer * audio_layer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020565"></a>

## FakeAudioCaptureModule::RegisterAudioCallback

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 59 · prototype

```
int32_t FakeAudioCaptureModule::RegisterAudioCallback(webrtc::AudioTransport * audio_callback)
```

Комментарий исходника

```
Note: Calling this method from a callback may result in deadlock.
```

<a id="sym-2020566"></a>

## FakeAudioCaptureModule::Init

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 62 · prototype

```
int32_t FakeAudioCaptureModule::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020567"></a>

## FakeAudioCaptureModule::Terminate

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 63 · prototype

```
int32_t FakeAudioCaptureModule::Terminate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020568"></a>

## FakeAudioCaptureModule::Initialized

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 64 · prototype

```
bool FakeAudioCaptureModule::Initialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020569"></a>

## FakeAudioCaptureModule::PlayoutDevices

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 66 · prototype

```
int16_t FakeAudioCaptureModule::PlayoutDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020570"></a>

## FakeAudioCaptureModule::RecordingDevices

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 67 · prototype

```
int16_t FakeAudioCaptureModule::RecordingDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020571"></a>

## FakeAudioCaptureModule::PlayoutDeviceName

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 68 · prototype

```
int32_t FakeAudioCaptureModule::PlayoutDeviceName(uint16_t index,char name[webrtc::kAdmMaxDeviceNameSize],char guid[webrtc::kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2020572"></a>

## FakeAudioCaptureModule::RecordingDeviceName

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 71 · prototype

```
int32_t FakeAudioCaptureModule::RecordingDeviceName(uint16_t index,char name[webrtc::kAdmMaxDeviceNameSize],char guid[webrtc::kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2020573"></a>

## FakeAudioCaptureModule::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 75 · prototype

```
int32_t FakeAudioCaptureModule::SetPlayoutDevice(uint16_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020574"></a>

## FakeAudioCaptureModule::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 76 · prototype

```
int32_t FakeAudioCaptureModule::SetPlayoutDevice(WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020575"></a>

## FakeAudioCaptureModule::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 77 · prototype

```
int32_t FakeAudioCaptureModule::SetRecordingDevice(uint16_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020576"></a>

## FakeAudioCaptureModule::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 78 · prototype

```
int32_t FakeAudioCaptureModule::SetRecordingDevice(WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020577"></a>

## FakeAudioCaptureModule::PlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 80 · prototype

```
int32_t FakeAudioCaptureModule::PlayoutIsAvailable(bool * available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020578"></a>

## FakeAudioCaptureModule::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 81 · prototype

```
int32_t FakeAudioCaptureModule::InitPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020579"></a>

## FakeAudioCaptureModule::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 82 · prototype

```
bool FakeAudioCaptureModule::PlayoutIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020580"></a>

## FakeAudioCaptureModule::RecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 83 · prototype

```
int32_t FakeAudioCaptureModule::RecordingIsAvailable(bool * available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020581"></a>

## FakeAudioCaptureModule::InitRecording

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 84 · prototype

```
int32_t FakeAudioCaptureModule::InitRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020582"></a>

## FakeAudioCaptureModule::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 85 · prototype

```
bool FakeAudioCaptureModule::RecordingIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020583"></a>

## FakeAudioCaptureModule::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 87 · prototype

```
int32_t FakeAudioCaptureModule::StartPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020584"></a>

## FakeAudioCaptureModule::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 88 · prototype

```
int32_t FakeAudioCaptureModule::StopPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020585"></a>

## FakeAudioCaptureModule::Playing

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 89 · prototype

```
bool FakeAudioCaptureModule::Playing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020586"></a>

## FakeAudioCaptureModule::StartRecording

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 90 · prototype

```
int32_t FakeAudioCaptureModule::StartRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020587"></a>

## FakeAudioCaptureModule::StopRecording

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 91 · prototype

```
int32_t FakeAudioCaptureModule::StopRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020588"></a>

## FakeAudioCaptureModule::Recording

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 92 · prototype

```
bool FakeAudioCaptureModule::Recording() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020589"></a>

## FakeAudioCaptureModule::InitSpeaker

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 94 · prototype

```
int32_t FakeAudioCaptureModule::InitSpeaker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020590"></a>

## FakeAudioCaptureModule::SpeakerIsInitialized

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 95 · prototype

```
bool FakeAudioCaptureModule::SpeakerIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020591"></a>

## FakeAudioCaptureModule::InitMicrophone

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 96 · prototype

```
int32_t FakeAudioCaptureModule::InitMicrophone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2020592"></a>

## FakeAudioCaptureModule::MicrophoneIsInitialized

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 97 · prototype

```
bool FakeAudioCaptureModule::MicrophoneIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020593"></a>

## FakeAudioCaptureModule::SpeakerVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 99 · prototype

```
int32_t FakeAudioCaptureModule::SpeakerVolumeIsAvailable(bool * available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020594"></a>

## FakeAudioCaptureModule::SetSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 100 · prototype

```
int32_t FakeAudioCaptureModule::SetSpeakerVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020595"></a>

## FakeAudioCaptureModule::SpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 101 · prototype

```
int32_t FakeAudioCaptureModule::SpeakerVolume(uint32_t * volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020596"></a>

## FakeAudioCaptureModule::MaxSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 102 · prototype

```
int32_t FakeAudioCaptureModule::MaxSpeakerVolume(uint32_t * max_volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020597"></a>

## FakeAudioCaptureModule::MinSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 103 · prototype

```
int32_t FakeAudioCaptureModule::MinSpeakerVolume(uint32_t * min_volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020598"></a>

## FakeAudioCaptureModule::MicrophoneVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 105 · prototype

```
int32_t FakeAudioCaptureModule::MicrophoneVolumeIsAvailable(bool * available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020599"></a>

## FakeAudioCaptureModule::SetMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 106 · prototype

```
int32_t FakeAudioCaptureModule::SetMicrophoneVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020600"></a>

## FakeAudioCaptureModule::MicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 108 · prototype

```
int32_t FakeAudioCaptureModule::MicrophoneVolume(uint32_t * volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020601"></a>

## FakeAudioCaptureModule::MaxMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 110 · prototype

```
int32_t FakeAudioCaptureModule::MaxMicrophoneVolume(uint32_t * max_volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020602"></a>

## FakeAudioCaptureModule::MinMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 112 · prototype

```
int32_t FakeAudioCaptureModule::MinMicrophoneVolume(uint32_t * min_volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020603"></a>

## FakeAudioCaptureModule::SpeakerMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 114 · prototype

```
int32_t FakeAudioCaptureModule::SpeakerMuteIsAvailable(bool * available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020604"></a>

## FakeAudioCaptureModule::SetSpeakerMute

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 115 · prototype

```
int32_t FakeAudioCaptureModule::SetSpeakerMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020605"></a>

## FakeAudioCaptureModule::SpeakerMute

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 116 · prototype

```
int32_t FakeAudioCaptureModule::SpeakerMute(bool * enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020606"></a>

## FakeAudioCaptureModule::MicrophoneMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 118 · prototype

```
int32_t FakeAudioCaptureModule::MicrophoneMuteIsAvailable(bool * available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020607"></a>

## FakeAudioCaptureModule::SetMicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 119 · prototype

```
int32_t FakeAudioCaptureModule::SetMicrophoneMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020608"></a>

## FakeAudioCaptureModule::MicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 120 · prototype

```
int32_t FakeAudioCaptureModule::MicrophoneMute(bool * enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020609"></a>

## FakeAudioCaptureModule::StereoPlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 122 · prototype

```
int32_t FakeAudioCaptureModule::StereoPlayoutIsAvailable(bool * available) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020610"></a>

## FakeAudioCaptureModule::SetStereoPlayout

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 123 · prototype

```
int32_t FakeAudioCaptureModule::SetStereoPlayout(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020611"></a>

## FakeAudioCaptureModule::StereoPlayout

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 124 · prototype

```
int32_t FakeAudioCaptureModule::StereoPlayout(bool * enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020612"></a>

## FakeAudioCaptureModule::StereoRecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 125 · prototype

```
int32_t FakeAudioCaptureModule::StereoRecordingIsAvailable(bool * available) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020613"></a>

## FakeAudioCaptureModule::SetStereoRecording

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 126 · prototype

```
int32_t FakeAudioCaptureModule::SetStereoRecording(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020614"></a>

## FakeAudioCaptureModule::StereoRecording

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 127 · prototype

```
int32_t FakeAudioCaptureModule::StereoRecording(bool * enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020615"></a>

## FakeAudioCaptureModule::PlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 129 · prototype

```
int32_t FakeAudioCaptureModule::PlayoutDelay(uint16_t * delay_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020616"></a>

## FakeAudioCaptureModule::BuiltInAECIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 131 · function

```
bool FakeAudioCaptureModule::BuiltInAECIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–131

```
131 Возвращает false
```

<a id="sym-2020617"></a>

## FakeAudioCaptureModule::EnableBuiltInAEC

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 132 · function

```
int32_t FakeAudioCaptureModule::EnableBuiltInAEC(bool enable)
```

AST · строки 132–132

```
132 Возвращает -1
```

<a id="sym-2020618"></a>

## FakeAudioCaptureModule::BuiltInAGCIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 133 · function

```
bool FakeAudioCaptureModule::BuiltInAGCIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-2020619"></a>

## FakeAudioCaptureModule::EnableBuiltInAGC

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 134 · function

```
int32_t FakeAudioCaptureModule::EnableBuiltInAGC(bool enable)
```

AST · строки 134–134

```
134 Возвращает -1
```

<a id="sym-2020620"></a>

## FakeAudioCaptureModule::BuiltInNSIsAvailable

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 135 · function

```
bool FakeAudioCaptureModule::BuiltInNSIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–135

```
135 Возвращает false
```

<a id="sym-2020621"></a>

## FakeAudioCaptureModule::EnableBuiltInNS

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 136 · function

```
int32_t FakeAudioCaptureModule::EnableBuiltInNS(bool enable)
```

AST · строки 136–136

```
136 Возвращает -1
```

<a id="sym-2020622"></a>

## FakeAudioCaptureModule::GetPlayoutUnderrunCount

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 138 · function

```
int32_t FakeAudioCaptureModule::GetPlayoutUnderrunCount() const
```

AST · строки 138–138

```
138 Возвращает -1
```

<a id="sym-2020623"></a>

## FakeAudioCaptureModule::GetPlayoutAudioParameters

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 140 · function

```
int FakeAudioCaptureModule::GetPlayoutAudioParameters(webrtc::AudioParameters * params) const
```

AST · строки 140–143

```
142 Возвращает -1
```

<a id="sym-2020624"></a>

## FakeAudioCaptureModule::GetRecordAudioParameters

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 144 · function

```
int FakeAudioCaptureModule::GetRecordAudioParameters(webrtc::AudioParameters * params) const
```

AST · строки 144–146

```
145 Возвращает -1
```

<a id="sym-2020625"></a>

## FakeAudioCaptureModule::FakeAudioCaptureModule

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 157 · prototype

```
FakeAudioCaptureModule::FakeAudioCaptureModule()
```

Комментарий исходника

```
The constructor is protected because the class needs to be created as a
reference counted object (for memory managment reasons). It could be
exposed in which case the burden of proper instantiation would be put on
the creator of a FakeAudioCaptureModule instance. To create an instance of
this class use the Create(..) API.
```

<a id="sym-2020626"></a>

## FakeAudioCaptureModule::~FakeAudioCaptureModule

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 160 · prototype

```
FakeAudioCaptureModule::~FakeAudioCaptureModule()
```

Комментарий исходника

```
The destructor is protected because it is reference counted and should not
be deleted directly.
```

<a id="sym-2020627"></a>

## FakeAudioCaptureModule::Initialize

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 165 · prototype

```
bool FakeAudioCaptureModule::Initialize()
```

Комментарий исходника

```
Initializes the state of the FakeAudioCaptureModule. This API is called on
creation by the Create() API.
```

<a id="sym-2020628"></a>

## FakeAudioCaptureModule::SetSendBuffer

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 167 · prototype

```
void FakeAudioCaptureModule::SetSendBuffer(int value)
```

Комментарий исходника

```
SetBuffer() sets all samples in send_buffer_ to `value`.
```

<a id="sym-2020629"></a>

## FakeAudioCaptureModule::ResetRecBuffer

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 169 · prototype

```
void FakeAudioCaptureModule::ResetRecBuffer()
```

Комментарий исходника

```
Resets rec_buffer_. I.e., sets all rec_buffer_ samples to 0.
```

<a id="sym-2020630"></a>

## FakeAudioCaptureModule::CheckRecBuffer

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 172 · prototype

```
bool FakeAudioCaptureModule::CheckRecBuffer(int value)
```

Комментарий исходника

```
Returns true if rec_buffer_ contains one or more sample greater than or
equal to `value`.
```

<a id="sym-2020631"></a>

## FakeAudioCaptureModule::ShouldStartProcessing

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 176 · prototype

```
bool FakeAudioCaptureModule::ShouldStartProcessing()
```

Комментарий исходника

```
Returns true/false depending on if recording or playback has been
enabled/started.
```

<a id="sym-2020632"></a>

## FakeAudioCaptureModule::UpdateProcessing

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 179 · prototype

```
void FakeAudioCaptureModule::UpdateProcessing(bool start)
```

Комментарий исходника

```
Starts or stops the pushing and pulling of audio frames.
```

<a id="sym-2020633"></a>

## FakeAudioCaptureModule::StartProcessP

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 182 · prototype

```
void FakeAudioCaptureModule::StartProcessP()
```

Комментарий исходника

```
Starts the periodic calling of ProcessFrame() in a thread safe way.
```

<a id="sym-2020634"></a>

## FakeAudioCaptureModule::ProcessFrameP

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 185 · prototype

```
void FakeAudioCaptureModule::ProcessFrameP()
```

Комментарий исходника

```
Periodcally called function that ensures that frames are pulled and pushed
periodically if enabled/started.
```

<a id="sym-2020635"></a>

## FakeAudioCaptureModule::ReceiveFrameP

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 187 · prototype

```
void FakeAudioCaptureModule::ReceiveFrameP()
```

Комментарий исходника

```
Pulls frames from the registered webrtc::AudioTransport.
```

<a id="sym-2020636"></a>

## FakeAudioCaptureModule::SendFrameP

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 189 · prototype

```
void FakeAudioCaptureModule::SendFrameP()
```

Комментарий исходника

```
Pushes frames to the registered webrtc::AudioTransport.
```

<a id="sym-2020637"></a>

## FakeAudioCaptureModule::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 192 · prototype

```
webrtc::AudioTransport * audio_callback_ FakeAudioCaptureModule::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Callback for playout and recording.
```

<a id="sym-2020638"></a>

## FakeAudioCaptureModule::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 194 · prototype

```
bool recording_ FakeAudioCaptureModule::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020639"></a>

## FakeAudioCaptureModule::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 196 · prototype

```
bool playing_ FakeAudioCaptureModule::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020640"></a>

## FakeAudioCaptureModule::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 205 · prototype

```
uint32_t current_mic_level_ FakeAudioCaptureModule::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Input to and output from RecordedDataIsAvailable(..) makes it possible to
modify the current mic level. The implementation does not care about the
mic level so it just feeds back what it receives.
```

<a id="sym-2020641"></a>

## FakeAudioCaptureModule::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 210 · prototype

```
bool started_ FakeAudioCaptureModule::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
next_frame_time_ is updated in a non-drifting manner to indicate the next
wall clock time the next frame should be generated and received. started_
ensures that next_frame_time_ can be initialized properly on first call.
```

<a id="sym-2020642"></a>

## FakeAudioCaptureModule::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_audio_capture_module.h, строка 211 · prototype

```
int64_t next_frame_time_ FakeAudioCaptureModule::RTC_GUARDED_BY(process_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2020643"></a>

## FakeDataChannelController::FakeDataChannelController

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 22 · function

```
FakeDataChannelController::FakeDataChannelController()
```

AST · строки 22–26

```
23 Инициализирует — : send_blocked_(false), transport_available_(false), ready_to_send_(false), transport_error_(false)
26 Пустое тело функции.
```

<a id="sym-2020644"></a>

## FakeDataChannelController::~FakeDataChannelController

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 27 · function

```
FakeDataChannelController::~FakeDataChannelController()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2020645"></a>

## FakeDataChannelController::SendData

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 29 · function

```
bool FakeDataChannelController::SendData(int sid,const webrtc::SendDataParams & params,const rtc::CopyOnWriteBuffer & payload,cricket::SendDataResult * result)
```

AST · строки 29–48

```
33 Вызывает RTC_CHECK(ready_to_send_)
34 Вызывает RTC_CHECK(transport_available_)
35 Если (send_blocked_)
36   Записывает в *result значение cricket::SDR_BLOCK
37   Возвращает false
40 Если (transport_error_)
41   Записывает в *result значение cricket::SDR_ERROR
42   Возвращает false
45 Записывает в last_sid_ значение sid
46 Записывает в last_send_data_params_ значение params
47 Возвращает true
```

<a id="sym-2020646"></a>

## FakeDataChannelController::ConnectDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 50 · function

```
bool FakeDataChannelController::ConnectDataChannel(webrtc::SctpDataChannel * data_channel)
```

AST · строки 50–59

```
51 Вызывает RTC_CHECK(connected_channels_.find(data_channel) == connected_channels_.end())
53 Если (!transport_available_)
54   Возвращает false
56 Операция — RTC_LOG(LS_INFO) << "DataChannel connected " << data_channel
57 Вызывает connected_channels_.insert(data_channel)
58 Возвращает true
```

<a id="sym-2020647"></a>

## FakeDataChannelController::DisconnectDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 61 · function

```
void FakeDataChannelController::DisconnectDataChannel(webrtc::SctpDataChannel * data_channel)
```

AST · строки 61–66

```
62 Вызывает RTC_CHECK(connected_channels_.find(data_channel) != connected_channels_.end())
64 Операция — RTC_LOG(LS_INFO) << "DataChannel disconnected " << data_channel
65 Вызывает connected_channels_.erase(data_channel)
```

<a id="sym-2020648"></a>

## FakeDataChannelController::AddSctpDataStream

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 68 · function

```
void FakeDataChannelController::AddSctpDataStream(int sid)
```

AST · строки 68–75

```
69 Вызывает RTC_CHECK(sid >= 0)
70 Если (!transport_available_)
71   Завершает вызов без значения
73 Вызывает send_ssrcs_.insert(sid)
74 Вызывает recv_ssrcs_.insert(sid)
```

<a id="sym-2020649"></a>

## FakeDataChannelController::RemoveSctpDataStream

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 77 · function

```
void FakeDataChannelController::RemoveSctpDataStream(int sid)
```

AST · строки 77–89

```
78 Вызывает RTC_CHECK(sid >= 0)
79 Вызывает send_ssrcs_.erase(sid)
80 Вызывает recv_ssrcs_.erase(sid)
83 Перебор — for (webrtc::SctpDataChannel* ch : std::set<webrtc::SctpDataChannel*>( connected_channels_.begin(), connected_channels_.end()))
85   Если (connected_channels_.count(ch))
86     Вызывает ch->OnClosingProcedureComplete(sid)
```

<a id="sym-2020650"></a>

## FakeDataChannelController::ReadyToSendData

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 91 · function

```
bool FakeDataChannelController::ReadyToSendData() const
```

AST · строки 91–91

```
91 Возвращает ready_to_send_
```

<a id="sym-2020651"></a>

## FakeDataChannelController::set_send_blocked

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 94 · function

```
void FakeDataChannelController::set_send_blocked(bool blocked)
```

AST · строки 94–108

```
95 Записывает в send_blocked_ значение blocked
96 Если (!blocked)
101   Перебор — for (webrtc::SctpDataChannel* ch : std::set<webrtc::SctpDataChannel*>( connected_channels_.begin(), connected_channels_.end()))
103     Если (connected_channels_.count(ch))
104       Вызывает ch->OnTransportReady(true)
```

<a id="sym-2020652"></a>

## FakeDataChannelController::set_transport_available

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 112 · function

```
void FakeDataChannelController::set_transport_available(bool available)
```

Выполняет присваивание transport_available_ из available. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–114

```
113 Записывает в transport_available_ значение available
```

<a id="sym-2020653"></a>

## FakeDataChannelController::set_ready_to_send

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 118 · function

```
void FakeDataChannelController::set_ready_to_send(bool ready)
```

AST · строки 118–128

```
119 Вызывает RTC_CHECK(transport_available_)
120 Записывает в ready_to_send_ значение ready
121 Если (ready)
122   Объявляет — std::set<webrtc::SctpDataChannel*>::iterator it;
123   Цикл — for (it = connected_channels_.begin(); it != connected_channels_.end(); ++it)
125     Вызывает (*it)->OnTransportReady(true)
```

<a id="sym-2020654"></a>

## FakeDataChannelController::set_transport_error

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 130 · function

```
void FakeDataChannelController::set_transport_error()
```

Выполняет присваивание transport_error_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в transport_error_ значение true
```

<a id="sym-2020655"></a>

## FakeDataChannelController::last_sid

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 132 · function

```
int FakeDataChannelController::last_sid() const
```

AST · строки 132–132

```
132 Возвращает last_sid_
```

<a id="sym-2020656"></a>

## FakeDataChannelController::last_send_data_params

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 133 · function

```
const webrtc::SendDataParams & FakeDataChannelController::last_send_data_params() const
```

Границы Ctags · строки 133–135

```
134 Возвращает last_send_data_params_
```

<a id="sym-2020657"></a>

## FakeDataChannelController::IsConnected

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 137 · function

```
bool FakeDataChannelController::IsConnected(webrtc::SctpDataChannel * data_channel) const
```

AST · строки 137–139

```
138 Возвращает connected_channels_.find(data_channel) != connected_channels_.end()
```

<a id="sym-2020658"></a>

## FakeDataChannelController::IsSendStreamAdded

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 141 · function

```
bool FakeDataChannelController::IsSendStreamAdded(uint32_t stream) const
```

AST · строки 141–143

```
142 Возвращает send_ssrcs_.find(stream) != send_ssrcs_.end()
```

<a id="sym-2020659"></a>

## FakeDataChannelController::IsRecvStreamAdded

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_data_channel_controller.h, строка 145 · function

```
bool FakeDataChannelController::IsRecvStreamAdded(uint32_t stream) const
```

AST · строки 145–147

```
146 Возвращает recv_ssrcs_.find(stream) != recv_ssrcs_.end()
```

<a id="sym-2020660"></a>

## webrtc::FakePeerConnectionBase::local_streams

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 35 · function

```
rtc::scoped_refptr<StreamCollectionInterface> webrtc::FakePeerConnectionBase::local_streams()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–37

```
36 Возвращает nullptr
```

<a id="sym-2020661"></a>

## webrtc::FakePeerConnectionBase::remote_streams

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 39 · function

```
rtc::scoped_refptr<StreamCollectionInterface> webrtc::FakePeerConnectionBase::remote_streams()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–41

```
40 Возвращает nullptr
```

<a id="sym-2020662"></a>

## webrtc::FakePeerConnectionBase::AddStream

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 43 · function

```
bool webrtc::FakePeerConnectionBase::AddStream(MediaStreamInterface * stream)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-2020663"></a>

## webrtc::FakePeerConnectionBase::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 45 · function

```
void webrtc::FakePeerConnectionBase::RemoveStream(MediaStreamInterface * stream)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-2020664"></a>

## webrtc::FakePeerConnectionBase::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 47 · function

```
RTCErrorOr<rtc::scoped_refptr<RtpSenderInterface>> webrtc::FakePeerConnectionBase::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–51

```
50 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented")
```

<a id="sym-2020665"></a>

## webrtc::FakePeerConnectionBase::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 53 · function

```
RTCErrorOr<rtc::scoped_refptr<RtpSenderInterface>> webrtc::FakePeerConnectionBase::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids,const std::vector<RtpEncodingParameters> & init_send_encodings)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–58

```
57 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented")
```

<a id="sym-2020666"></a>

## webrtc::FakePeerConnectionBase::RemoveTrackOrError

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 60 · function

```
RTCError webrtc::FakePeerConnectionBase::RemoveTrackOrError(rtc::scoped_refptr<RtpSenderInterface> sender)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION)
```

<a id="sym-2020667"></a>

## webrtc::FakePeerConnectionBase::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 65 · function

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::FakePeerConnectionBase::AddTransceiver(rtc::scoped_refptr<MediaStreamTrackInterface> track)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented")
```

<a id="sym-2020668"></a>

## webrtc::FakePeerConnectionBase::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 70 · function

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::FakePeerConnectionBase::AddTransceiver(rtc::scoped_refptr<MediaStreamTrackInterface> track,const RtpTransceiverInit & init)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–74

```
73 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented")
```

<a id="sym-2020669"></a>

## webrtc::FakePeerConnectionBase::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 76 · function

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::FakePeerConnectionBase::AddTransceiver(cricket::MediaType media_type)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented")
```

<a id="sym-2020670"></a>

## webrtc::FakePeerConnectionBase::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 81 · function

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::FakePeerConnectionBase::AddTransceiver(cricket::MediaType media_type,const RtpTransceiverInit & init)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–85

```
84 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented")
```

<a id="sym-2020671"></a>

## webrtc::FakePeerConnectionBase::CreateSender

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 87 · function

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::FakePeerConnectionBase::CreateSender(const std::string & kind,const std::string & stream_id)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 87–91

```
90 Возвращает nullptr
```

<a id="sym-2020672"></a>

## webrtc::FakePeerConnectionBase::GetSenders

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 93 · function

```
std::vector<rtc::scoped_refptr<RtpSenderInterface>> webrtc::FakePeerConnectionBase::GetSenders() const
```

AST · строки 93–96

```
95 Возвращает {}
```

<a id="sym-2020673"></a>

## webrtc::FakePeerConnectionBase::GetReceivers

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 98 · function

```
std::vector<rtc::scoped_refptr<RtpReceiverInterface>> webrtc::FakePeerConnectionBase::GetReceivers() const
```

AST · строки 98–101

```
100 Возвращает {}
```

<a id="sym-2020674"></a>

## webrtc::FakePeerConnectionBase::GetTransceivers

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 103 · function

```
std::vector<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::FakePeerConnectionBase::GetTransceivers() const
```

AST · строки 103–106

```
105 Возвращает {}
```

<a id="sym-2020675"></a>

## webrtc::FakePeerConnectionBase::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 108 · function

```
bool webrtc::FakePeerConnectionBase::GetStats(StatsObserver * observer,MediaStreamTrackInterface * track,StatsOutputLevel level)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–112

```
111 Возвращает false
```

<a id="sym-2020676"></a>

## webrtc::FakePeerConnectionBase::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 114 · function

```
void webrtc::FakePeerConnectionBase::GetStats(RTCStatsCollectorCallback * callback)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-2020677"></a>

## webrtc::FakePeerConnectionBase::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 115 · function

```
void webrtc::FakePeerConnectionBase::GetStats(rtc::scoped_refptr<RtpSenderInterface> selector,rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

AST · строки 115–117

```
117 Пустое тело функции.
```

<a id="sym-2020678"></a>

## webrtc::FakePeerConnectionBase::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 118 · function

```
void webrtc::FakePeerConnectionBase::GetStats(rtc::scoped_refptr<RtpReceiverInterface> selector,rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

AST · строки 118–120

```
120 Пустое тело функции.
```

<a id="sym-2020679"></a>

## webrtc::FakePeerConnectionBase::ClearStatsCache

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 122 · function

```
void webrtc::FakePeerConnectionBase::ClearStatsCache()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-2020680"></a>

## webrtc::FakePeerConnectionBase::GetSctpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 124 · function

```
rtc::scoped_refptr<SctpTransportInterface> webrtc::FakePeerConnectionBase::GetSctpTransport() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 124–126

```
125 Возвращает nullptr
```

<a id="sym-2020681"></a>

## webrtc::FakePeerConnectionBase::CreateDataChannelOrError

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 128 · function

```
RTCErrorOr<rtc::scoped_refptr<DataChannelInterface>> webrtc::FakePeerConnectionBase::CreateDataChannelOrError(const std::string & label,const DataChannelInit * config)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION, "Fake function called". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–133

```
131 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION, "Fake function called")
```

<a id="sym-2020682"></a>

## webrtc::FakePeerConnectionBase::local_description

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 135 · function

```
const SessionDescriptionInterface * webrtc::FakePeerConnectionBase::local_description() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 135–137

```
136 Возвращает nullptr
```

<a id="sym-2020683"></a>

## webrtc::FakePeerConnectionBase::remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 138 · function

```
const SessionDescriptionInterface * webrtc::FakePeerConnectionBase::remote_description() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 138–140

```
139 Возвращает nullptr
```

<a id="sym-2020684"></a>

## webrtc::FakePeerConnectionBase::current_local_description

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 142 · function

```
const SessionDescriptionInterface * webrtc::FakePeerConnectionBase::current_local_description() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 142–145

```
144 Возвращает nullptr
```

<a id="sym-2020685"></a>

## webrtc::FakePeerConnectionBase::current_remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 146 · function

```
const SessionDescriptionInterface * webrtc::FakePeerConnectionBase::current_remote_description() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 146–149

```
148 Возвращает nullptr
```

<a id="sym-2020686"></a>

## webrtc::FakePeerConnectionBase::pending_local_description

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 151 · function

```
const SessionDescriptionInterface * webrtc::FakePeerConnectionBase::pending_local_description() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 151–154

```
153 Возвращает nullptr
```

<a id="sym-2020687"></a>

## webrtc::FakePeerConnectionBase::pending_remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 155 · function

```
const SessionDescriptionInterface * webrtc::FakePeerConnectionBase::pending_remote_description() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 155–158

```
157 Возвращает nullptr
```

<a id="sym-2020688"></a>

## webrtc::FakePeerConnectionBase::RestartIce

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 160 · function

```
void webrtc::FakePeerConnectionBase::RestartIce()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-2020689"></a>

## webrtc::FakePeerConnectionBase::CreateOffer

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 162 · function

```
void webrtc::FakePeerConnectionBase::CreateOffer(CreateSessionDescriptionObserver * observer,const RTCOfferAnswerOptions & options)
```

AST · строки 162–163

```
163 Пустое тело функции.
```

<a id="sym-2020690"></a>

## webrtc::FakePeerConnectionBase::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 165 · function

```
void webrtc::FakePeerConnectionBase::CreateAnswer(CreateSessionDescriptionObserver * observer,const RTCOfferAnswerOptions & options)
```

AST · строки 165–166

```
166 Пустое тело функции.
```

<a id="sym-2020691"></a>

## webrtc::FakePeerConnectionBase::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 168 · function

```
void webrtc::FakePeerConnectionBase::SetLocalDescription(SetSessionDescriptionObserver * observer,SessionDescriptionInterface * desc)
```

AST · строки 168–169

```
169 Пустое тело функции.
```

<a id="sym-2020692"></a>

## webrtc::FakePeerConnectionBase::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 171 · function

```
void webrtc::FakePeerConnectionBase::SetRemoteDescription(SetSessionDescriptionObserver * observer,SessionDescriptionInterface * desc)
```

AST · строки 171–172

```
172 Пустое тело функции.
```

<a id="sym-2020693"></a>

## webrtc::FakePeerConnectionBase::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 174 · function

```
void webrtc::FakePeerConnectionBase::SetRemoteDescription(std::unique_ptr<SessionDescriptionInterface> desc,rtc::scoped_refptr<SetRemoteDescriptionObserverInterface> observer)
```

AST · строки 174–177

```
177 Пустое тело функции.
```

<a id="sym-2020694"></a>

## webrtc::FakePeerConnectionBase::GetConfiguration

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 179 · function

```
RTCConfiguration webrtc::FakePeerConnectionBase::GetConfiguration()
```

Возвращает результат RTCConfiguration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает RTCConfiguration()
```

<a id="sym-2020695"></a>

## webrtc::FakePeerConnectionBase::SetConfiguration

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 181 · function

```
RTCError webrtc::FakePeerConnectionBase::SetConfiguration(const PeerConnectionInterface::RTCConfiguration & config)
```

Возвращает результат RTCError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает RTCError()
```

<a id="sym-2020696"></a>

## webrtc::FakePeerConnectionBase::AddIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 186 · function

```
bool webrtc::FakePeerConnectionBase::AddIceCandidate(const IceCandidateInterface * candidate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–188

```
187 Возвращает false
```

<a id="sym-2020697"></a>

## webrtc::FakePeerConnectionBase::RemoveIceCandidates

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 190 · function

```
bool webrtc::FakePeerConnectionBase::RemoveIceCandidates(const std::vector<cricket::Candidate> & candidates)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 190–193

```
192 Возвращает false
```

<a id="sym-2020698"></a>

## webrtc::FakePeerConnectionBase::SetBitrate

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 195 · function

```
RTCError webrtc::FakePeerConnectionBase::SetBitrate(const BitrateSettings & bitrate)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–197

```
196 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION, "Not implemented")
```

<a id="sym-2020699"></a>

## webrtc::FakePeerConnectionBase::SetAudioPlayout

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 199 · function

```
void webrtc::FakePeerConnectionBase::SetAudioPlayout(bool playout)
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-2020700"></a>

## webrtc::FakePeerConnectionBase::SetAudioRecording

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 201 · function

```
void webrtc::FakePeerConnectionBase::SetAudioRecording(bool recording)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-2020701"></a>

## webrtc::FakePeerConnectionBase::LookupDtlsTransportByMid

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 203 · function

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::FakePeerConnectionBase::LookupDtlsTransportByMid(const std::string & mid)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 203–206

```
205 Возвращает nullptr
```

<a id="sym-2020702"></a>

## webrtc::FakePeerConnectionBase::signaling_state

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 208 · function

```
SignalingState webrtc::FakePeerConnectionBase::signaling_state()
```

AST · строки 208–208

```
208 Возвращает SignalingState::kStable
```

<a id="sym-2020703"></a>

## webrtc::FakePeerConnectionBase::ice_connection_state

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 210 · function

```
IceConnectionState webrtc::FakePeerConnectionBase::ice_connection_state()
```

AST · строки 210–212

```
211 Возвращает IceConnectionState::kIceConnectionNew
```

<a id="sym-2020704"></a>

## webrtc::FakePeerConnectionBase::standardized_ice_connection_state

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 214 · function

```
IceConnectionState webrtc::FakePeerConnectionBase::standardized_ice_connection_state()
```

AST · строки 214–216

```
215 Возвращает IceConnectionState::kIceConnectionNew
```

<a id="sym-2020705"></a>

## webrtc::FakePeerConnectionBase::peer_connection_state

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 218 · function

```
PeerConnectionState webrtc::FakePeerConnectionBase::peer_connection_state()
```

AST · строки 218–220

```
219 Возвращает PeerConnectionState::kNew
```

<a id="sym-2020706"></a>

## webrtc::FakePeerConnectionBase::ice_gathering_state

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 222 · function

```
IceGatheringState webrtc::FakePeerConnectionBase::ice_gathering_state()
```

AST · строки 222–224

```
223 Возвращает IceGatheringState::kIceGatheringNew
```

<a id="sym-2020707"></a>

## webrtc::FakePeerConnectionBase::can_trickle_ice_candidates

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 226 · function

```
absl::optional<bool> webrtc::FakePeerConnectionBase::can_trickle_ice_candidates()
```

AST · строки 226–226

```
226 Возвращает absl::nullopt
```

<a id="sym-2020708"></a>

## webrtc::FakePeerConnectionBase::StartRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 228 · function

```
bool webrtc::FakePeerConnectionBase::StartRtcEventLog(std::unique_ptr<RtcEventLogOutput> output,int64_t output_period_ms)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–231

```
230 Возвращает false
```

<a id="sym-2020709"></a>

## webrtc::FakePeerConnectionBase::StartRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 233 · function

```
bool webrtc::FakePeerConnectionBase::StartRtcEventLog(std::unique_ptr<RtcEventLogOutput> output)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–235

```
234 Возвращает false
```

<a id="sym-2020710"></a>

## webrtc::FakePeerConnectionBase::StopRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 237 · function

```
void webrtc::FakePeerConnectionBase::StopRtcEventLog()
```

AST · строки 237–237

```
237 Пустое тело функции.
```

<a id="sym-2020711"></a>

## webrtc::FakePeerConnectionBase::Close

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 239 · function

```
void webrtc::FakePeerConnectionBase::Close()
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-2020712"></a>

## webrtc::FakePeerConnectionBase::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 243 · function

```
rtc::Thread * webrtc::FakePeerConnectionBase::network_thread() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 243–243

```
243 Возвращает nullptr
```

<a id="sym-2020713"></a>

## webrtc::FakePeerConnectionBase::worker_thread

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 244 · function

```
rtc::Thread * webrtc::FakePeerConnectionBase::worker_thread() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 244–244

```
244 Возвращает nullptr
```

<a id="sym-2020714"></a>

## webrtc::FakePeerConnectionBase::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 245 · function

```
rtc::Thread * webrtc::FakePeerConnectionBase::signaling_thread() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 245–245

```
245 Возвращает nullptr
```

<a id="sym-2020715"></a>

## webrtc::FakePeerConnectionBase::session_id

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 247 · function

```
std::string webrtc::FakePeerConnectionBase::session_id() const
```

AST · строки 247–247

```
247 Возвращает ""
```

<a id="sym-2020716"></a>

## webrtc::FakePeerConnectionBase::initial_offerer

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 249 · function

```
bool webrtc::FakePeerConnectionBase::initial_offerer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 249–249

```
249 Возвращает false
```

<a id="sym-2020717"></a>

## webrtc::FakePeerConnectionBase::GetTransceiversInternal

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 253 · function

```
std::vector<rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>>> webrtc::FakePeerConnectionBase::GetTransceiversInternal() const
```

AST · строки 253–255

```
254 Возвращает {}
```

<a id="sym-2020718"></a>

## webrtc::FakePeerConnectionBase::SignalSctpDataChannelCreated

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 257 · function

```
sigslot::signal1<SctpDataChannel * > & webrtc::FakePeerConnectionBase::SignalSctpDataChannelCreated()
```

Границы Ctags · строки 257–259

```
258 Возвращает SignalSctpDataChannelCreated_
```

<a id="sym-2020719"></a>

## webrtc::FakePeerConnectionBase::sctp_transport_name

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 261 · function

```
absl::optional<std::string> webrtc::FakePeerConnectionBase::sctp_transport_name() const
```

AST · строки 261–263

```
262 Возвращает absl::nullopt
```

<a id="sym-2020720"></a>

## webrtc::FakePeerConnectionBase::sctp_mid

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 265 · function

```
absl::optional<std::string> webrtc::FakePeerConnectionBase::sctp_mid() const
```

AST · строки 265–267

```
266 Возвращает absl::nullopt
```

<a id="sym-2020721"></a>

## webrtc::FakePeerConnectionBase::GetTransportStatsByNames

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 269 · function

```
std::map<std::string,cricket::TransportStats> webrtc::FakePeerConnectionBase::GetTransportStatsByNames(const std::set<std::string> & transport_names)
```

AST · строки 269–272

```
271 Возвращает {}
```

<a id="sym-2020722"></a>

## webrtc::FakePeerConnectionBase::GetCallStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 274 · function

```
Call::Stats webrtc::FakePeerConnectionBase::GetCallStats()
```

Возвращает результат Call::Stats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает Call::Stats()
```

<a id="sym-2020723"></a>

## webrtc::FakePeerConnectionBase::GetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 276 · function

```
bool webrtc::FakePeerConnectionBase::GetLocalCertificate(const std::string & transport_name,rtc::scoped_refptr<rtc::RTCCertificate> * certificate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 276–280

```
279 Возвращает false
```

<a id="sym-2020724"></a>

## webrtc::FakePeerConnectionBase::GetRemoteSSLCertChain

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 282 · function

```
std::unique_ptr<rtc::SSLCertChain> webrtc::FakePeerConnectionBase::GetRemoteSSLCertChain(const std::string & transport_name)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 282–285

```
284 Возвращает nullptr
```

<a id="sym-2020725"></a>

## webrtc::FakePeerConnectionBase::IceRestartPending

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 287 · function

```
bool webrtc::FakePeerConnectionBase::IceRestartPending(const std::string & content_name) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 287–289

```
288 Возвращает false
```

<a id="sym-2020726"></a>

## webrtc::FakePeerConnectionBase::NeedsIceRestart

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 291 · function

```
bool webrtc::FakePeerConnectionBase::NeedsIceRestart(const std::string & content_name) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 291–293

```
292 Возвращает false
```

<a id="sym-2020727"></a>

## webrtc::FakePeerConnectionBase::GetSslRole

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 295 · function

```
bool webrtc::FakePeerConnectionBase::GetSslRole(const std::string & content_name,rtc::SSLRole * role)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 295–298

```
297 Возвращает false
```

<a id="sym-2020728"></a>

## webrtc::FakePeerConnectionBase::configuration

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 299 · function

```
const PeerConnectionInterface::RTCConfiguration * webrtc::FakePeerConnectionBase::configuration() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 299–302

```
301 Возвращает nullptr
```

<a id="sym-2020729"></a>

## webrtc::FakePeerConnectionBase::ReportSdpBundleUsage

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 304 · function

```
void webrtc::FakePeerConnectionBase::ReportSdpBundleUsage(const SessionDescriptionInterface & remote_description)
```

AST · строки 304–305

```
305 Пустое тело функции.
```

<a id="sym-2020730"></a>

## webrtc::FakePeerConnectionBase::message_handler

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 307 · function

```
PeerConnectionMessageHandler * webrtc::FakePeerConnectionBase::message_handler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 307–307

```
307 Возвращает nullptr
```

<a id="sym-2020731"></a>

## webrtc::FakePeerConnectionBase::rtp_manager

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 308 · function

```
RtpTransmissionManager * webrtc::FakePeerConnectionBase::rtp_manager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 308–308

```
308 Возвращает nullptr
```

<a id="sym-2020732"></a>

## webrtc::FakePeerConnectionBase::rtp_manager

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 309 · function

```
const RtpTransmissionManager * webrtc::FakePeerConnectionBase::rtp_manager() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 309–309

```
309 Возвращает nullptr
```

<a id="sym-2020733"></a>

## webrtc::FakePeerConnectionBase::dtls_enabled

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 310 · function

```
bool webrtc::FakePeerConnectionBase::dtls_enabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 310–310

```
310 Возвращает false
```

<a id="sym-2020734"></a>

## webrtc::FakePeerConnectionBase::options

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 311 · function

```
const PeerConnectionFactoryInterface::Options * webrtc::FakePeerConnectionBase::options() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 311–313

```
312 Возвращает nullptr
```

<a id="sym-2020735"></a>

## webrtc::FakePeerConnectionBase::GetCryptoOptions

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 315 · function

```
CryptoOptions webrtc::FakePeerConnectionBase::GetCryptoOptions()
```

Возвращает результат CryptoOptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает CryptoOptions()
```

<a id="sym-2020736"></a>

## webrtc::FakePeerConnectionBase::transport_controller_s

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 316 · function

```
JsepTransportController * webrtc::FakePeerConnectionBase::transport_controller_s()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 316–316

```
316 Возвращает nullptr
```

<a id="sym-2020737"></a>

## webrtc::FakePeerConnectionBase::transport_controller_n

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 317 · function

```
JsepTransportController * webrtc::FakePeerConnectionBase::transport_controller_n()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 317–317

```
317 Возвращает nullptr
```

<a id="sym-2020738"></a>

## webrtc::FakePeerConnectionBase::data_channel_controller

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 318 · function

```
DataChannelController * webrtc::FakePeerConnectionBase::data_channel_controller()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 318–318

```
318 Возвращает nullptr
```

<a id="sym-2020739"></a>

## webrtc::FakePeerConnectionBase::port_allocator

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 319 · function

```
cricket::PortAllocator * webrtc::FakePeerConnectionBase::port_allocator()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 319–319

```
319 Возвращает nullptr
```

<a id="sym-2020740"></a>

## webrtc::FakePeerConnectionBase::legacy_stats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 320 · function

```
LegacyStatsCollector * webrtc::FakePeerConnectionBase::legacy_stats()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 320–320

```
320 Возвращает nullptr
```

<a id="sym-2020741"></a>

## webrtc::FakePeerConnectionBase::Observer

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 321 · function

```
PeerConnectionObserver * webrtc::FakePeerConnectionBase::Observer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 321–321

```
321 Возвращает nullptr
```

<a id="sym-2020742"></a>

## webrtc::FakePeerConnectionBase::GetSctpSslRole

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 322 · function

```
bool webrtc::FakePeerConnectionBase::GetSctpSslRole(rtc::SSLRole * role)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 322–322

```
322 Возвращает false
```

<a id="sym-2020743"></a>

## webrtc::FakePeerConnectionBase::ice_connection_state_internal

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 323 · function

```
PeerConnectionInterface::IceConnectionState webrtc::FakePeerConnectionBase::ice_connection_state_internal()
```

AST · строки 323–326

```
325 Возвращает PeerConnectionInterface::IceConnectionState::kIceConnectionNew
```

<a id="sym-2020744"></a>

## webrtc::FakePeerConnectionBase::SetIceConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 327 · function

```
void webrtc::FakePeerConnectionBase::SetIceConnectionState(PeerConnectionInterface::IceConnectionState new_state)
```

AST · строки 327–328

```
328 Пустое тело функции.
```

<a id="sym-2020745"></a>

## webrtc::FakePeerConnectionBase::NoteUsageEvent

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 329 · function

```
void webrtc::FakePeerConnectionBase::NoteUsageEvent(UsageEvent event)
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-2020746"></a>

## webrtc::FakePeerConnectionBase::IsClosed

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 330 · function

```
bool webrtc::FakePeerConnectionBase::IsClosed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 330–330

```
330 Возвращает false
```

<a id="sym-2020747"></a>

## webrtc::FakePeerConnectionBase::IsUnifiedPlan

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 331 · function

```
bool webrtc::FakePeerConnectionBase::IsUnifiedPlan() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 331–331

```
331 Возвращает true
```

<a id="sym-2020748"></a>

## webrtc::FakePeerConnectionBase::ValidateBundleSettings

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 332 · function

```
bool webrtc::FakePeerConnectionBase::ValidateBundleSettings(const cricket::SessionDescription * desc,const std::map<std::string,const cricket::ContentGroup * > & bundle_groups_by_mid)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 332–337

```
336 Возвращает false
```

<a id="sym-2020749"></a>

## webrtc::FakePeerConnectionBase::GetDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 339 · function

```
absl::optional<std::string> webrtc::FakePeerConnectionBase::GetDataMid() const
```

AST · строки 339–341

```
340 Возвращает absl::nullopt
```

<a id="sym-2020750"></a>

## webrtc::FakePeerConnectionBase::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 342 · function

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::FakePeerConnectionBase::AddTransceiver(cricket::MediaType media_type,rtc::scoped_refptr<MediaStreamTrackInterface> track,const RtpTransceiverInit & init,bool fire_callback=true)
```

Возвращает результат RTCError с аргументами RTCErrorType::INTERNAL_ERROR, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–348

```
347 Возвращает RTCError(RTCErrorType::INTERNAL_ERROR, "")
```

<a id="sym-2020751"></a>

## webrtc::FakePeerConnectionBase::StartSctpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 349 · function

```
void webrtc::FakePeerConnectionBase::StartSctpTransport(int local_port,int remote_port,int max_message_size)
```

AST · строки 349–351

```
351 Пустое тело функции.
```

<a id="sym-2020752"></a>

## webrtc::FakePeerConnectionBase::AddRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 353 · function

```
void webrtc::FakePeerConnectionBase::AddRemoteCandidate(const std::string & mid,const cricket::Candidate & candidate)
```

AST · строки 353–354

```
354 Пустое тело функции.
```

<a id="sym-2020753"></a>

## webrtc::FakePeerConnectionBase::call_ptr

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 356 · function

```
Call * webrtc::FakePeerConnectionBase::call_ptr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 356–356

```
356 Возвращает nullptr
```

<a id="sym-2020754"></a>

## webrtc::FakePeerConnectionBase::SrtpRequired

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 357 · function

```
bool webrtc::FakePeerConnectionBase::SrtpRequired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 357–357

```
357 Возвращает false
```

<a id="sym-2020755"></a>

## webrtc::FakePeerConnectionBase::SetupDataChannelTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 358 · function

```
bool webrtc::FakePeerConnectionBase::SetupDataChannelTransport_n(const std::string & mid)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 358–360

```
359 Возвращает false
```

<a id="sym-2020756"></a>

## webrtc::FakePeerConnectionBase::TeardownDataChannelTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 361 · function

```
void webrtc::FakePeerConnectionBase::TeardownDataChannelTransport_n()
```

AST · строки 361–361

```
361 Пустое тело функции.
```

<a id="sym-2020757"></a>

## webrtc::FakePeerConnectionBase::SetSctpDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 362 · function

```
void webrtc::FakePeerConnectionBase::SetSctpDataMid(const std::string & mid)
```

AST · строки 362–362

```
362 Пустое тело функции.
```

<a id="sym-2020758"></a>

## webrtc::FakePeerConnectionBase::ResetSctpDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 363 · function

```
void webrtc::FakePeerConnectionBase::ResetSctpDataMid()
```

AST · строки 363–363

```
363 Пустое тело функции.
```

<a id="sym-2020759"></a>

## webrtc::FakePeerConnectionBase::trials

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_base.h, строка 365 · function

```
const FieldTrialsView & webrtc::FakePeerConnectionBase::trials() const
```

Границы Ctags · строки 365–365

```
365 Возвращает field_trials_
```

<a id="sym-2020760"></a>

## webrtc::FakeVoiceMediaChannelForStats::FakeVoiceMediaChannelForStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 32 · function

```
webrtc::FakeVoiceMediaChannelForStats::FakeVoiceMediaChannelForStats(TaskQueueBase * network_thread)
```

AST · строки 32–35

```
33 Инициализирует — : cricket::FakeVoiceMediaChannel(nullptr, cricket::AudioOptions(), network_thread)
35 Пустое тело функции.
```

<a id="sym-2020761"></a>

## webrtc::FakeVoiceMediaChannelForStats::SetStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 37 · function

```
void webrtc::FakeVoiceMediaChannelForStats::SetStats(const cricket::VoiceMediaInfo & voice_info)
```

Выполняет присваивание stats_ из voice_info. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–39

```
38 Записывает в stats_ значение voice_info
```

<a id="sym-2020762"></a>

## webrtc::FakeVoiceMediaChannelForStats::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 42 · function

```
bool webrtc::FakeVoiceMediaChannelForStats::GetStats(cricket::VoiceMediaInfo * info,bool get_and_clear_legacy_stats)
```

AST · строки 42–49

```
44 Если (stats_)
45   Записывает в *info значение *stats_
46   Возвращает true
48 Возвращает false
```

<a id="sym-2020763"></a>

## webrtc::FakeVideoMediaChannelForStats::FakeVideoMediaChannelForStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 58 · function

```
webrtc::FakeVideoMediaChannelForStats::FakeVideoMediaChannelForStats(TaskQueueBase * network_thread)
```

AST · строки 58–61

```
59 Инициализирует — : cricket::FakeVideoMediaChannel(nullptr, cricket::VideoOptions(), network_thread)
61 Пустое тело функции.
```

<a id="sym-2020764"></a>

## webrtc::FakeVideoMediaChannelForStats::SetStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 63 · function

```
void webrtc::FakeVideoMediaChannelForStats::SetStats(const cricket::VideoMediaInfo & video_info)
```

Выполняет присваивание stats_ из video_info. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–65

```
64 Записывает в stats_ значение video_info
```

<a id="sym-2020765"></a>

## webrtc::FakeVideoMediaChannelForStats::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 68 · function

```
bool webrtc::FakeVideoMediaChannelForStats::GetStats(cricket::VideoMediaInfo * info)
```

AST · строки 68–74

```
69 Если (stats_)
70   Записывает в *info значение *stats_
71   Возвращает true
73 Возвращает false
```

<a id="sym-2020766"></a>

## webrtc::VoiceChannelForTesting::VoiceChannelForTesting

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 85 · function

```
webrtc::VoiceChannelForTesting::VoiceChannelForTesting(rtc::Thread * worker_thread,rtc::Thread * network_thread,rtc::Thread * signaling_thread,std::unique_ptr<cricket::VoiceMediaChannel> channel,const std::string & content_name,bool srtp_required,webrtc::CryptoOptions crypto_options,rtc::UniqueRandomIdGenerator * ssrc_generator,std::string transport_name)
```

AST · строки 85–102

```
94 Инициализирует — : VoiceChannel(worker_thread, network_thread, signaling_thread, std::move(channel), content_name, srtp_required, std::move(crypto_options), ssrc_generator), test_transport_name_(std::move(transport_name))
102 Пустое тело функции.
```

<a id="sym-2020767"></a>

## webrtc::VoiceChannelForTesting::transport_name

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 105 · function

```
absl::string_view webrtc::VoiceChannelForTesting::transport_name() const
```

AST · строки 105–107

```
106 Возвращает test_transport_name_
```

<a id="sym-2020768"></a>

## webrtc::VideoChannelForTesting::VideoChannelForTesting

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 114 · function

```
webrtc::VideoChannelForTesting::VideoChannelForTesting(rtc::Thread * worker_thread,rtc::Thread * network_thread,rtc::Thread * signaling_thread,std::unique_ptr<cricket::VideoMediaChannel> channel,const std::string & content_name,bool srtp_required,webrtc::CryptoOptions crypto_options,rtc::UniqueRandomIdGenerator * ssrc_generator,std::string transport_name)
```

AST · строки 114–131

```
123 Инициализирует — : VideoChannel(worker_thread, network_thread, signaling_thread, std::move(channel), content_name, srtp_required, std::move(crypto_options), ssrc_generator), test_transport_name_(std::move(transport_name))
131 Пустое тело функции.
```

<a id="sym-2020769"></a>

## webrtc::VideoChannelForTesting::transport_name

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 134 · function

```
absl::string_view webrtc::VideoChannelForTesting::transport_name() const
```

AST · строки 134–136

```
135 Возвращает test_transport_name_
```

<a id="sym-2020770"></a>

## webrtc::FakePeerConnectionForStats::FakePeerConnectionForStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 149 · function

```
webrtc::FakePeerConnectionForStats::FakePeerConnectionForStats()
```

AST · строки 149–157

```
150 Инициализирует — : network_thread_(rtc::Thread::Current()), worker_thread_(rtc::Thread::Current()), signaling_thread_(rtc::Thread::Current()), // TODO(hta): remove separate thread variables and use context. dependencies_(MakeDependencies()), context_(ConnectionContext::Create(&dependencies_)), local_streams_(StreamCollection::Create()), remote_streams_(StreamCollection::Create())
157 Пустое тело функции.
```

<a id="sym-2020771"></a>

## webrtc::FakePeerConnectionForStats::~FakePeerConnectionForStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 159 · function

```
webrtc::FakePeerConnectionForStats::~FakePeerConnectionForStats()
```

AST · строки 159–163

```
160 Перебор — for (auto transceiver : transceivers_)
161   Вызывает transceiver->internal()->ClearChannel()
```

<a id="sym-2020772"></a>

## webrtc::FakePeerConnectionForStats::MakeDependencies

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 165 · function

```
PeerConnectionFactoryDependencies webrtc::FakePeerConnectionForStats::MakeDependencies()
```

AST · строки 165–172

```
166 Объявляет — PeerConnectionFactoryDependencies dependencies;
167 Записывает в dependencies.network_thread значение rtc::Thread::Current()
168 Записывает в dependencies.worker_thread значение rtc::Thread::Current()
169 Записывает в dependencies.signaling_thread значение rtc::Thread::Current()
170 Записывает в dependencies.media_engine значение std::make_unique<cricket::FakeMediaEngine>()
171 Возвращает dependencies
```

<a id="sym-2020773"></a>

## webrtc::FakePeerConnectionForStats::mutable_local_streams

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 174 · function

```
rtc::scoped_refptr<StreamCollection> webrtc::FakePeerConnectionForStats::mutable_local_streams()
```

AST · строки 174–176

```
175 Возвращает local_streams_
```

<a id="sym-2020774"></a>

## webrtc::FakePeerConnectionForStats::mutable_remote_streams

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 178 · function

```
rtc::scoped_refptr<StreamCollection> webrtc::FakePeerConnectionForStats::mutable_remote_streams()
```

AST · строки 178–180

```
179 Возвращает remote_streams_
```

<a id="sym-2020775"></a>

## webrtc::FakePeerConnectionForStats::AddSender

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 182 · function

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::FakePeerConnectionForStats::AddSender(rtc::scoped_refptr<RtpSenderInternal> sender)
```

AST · строки 182–191

```
185 Объявляет — auto sender_proxy = RtpSenderProxyWithInternal<RtpSenderInternal>::Create( signaling_thread_, sender);
187 Вызывает GetOrCreateFirstTransceiverOfType(sender->media_type()) ->internal() ->AddSender(sender_proxy)
190 Возвращает sender_proxy
```

<a id="sym-2020776"></a>

## webrtc::FakePeerConnectionForStats::RemoveSender

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 193 · function

```
void webrtc::FakePeerConnectionForStats::RemoveSender(rtc::scoped_refptr<RtpSenderInterface> sender)
```

AST · строки 193–197

```
194 Вызывает GetOrCreateFirstTransceiverOfType(sender->media_type()) ->internal() ->RemoveSender(sender.get())
```

<a id="sym-2020777"></a>

## webrtc::FakePeerConnectionForStats::AddReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 199 · function

```
rtc::scoped_refptr<RtpReceiverInterface> webrtc::FakePeerConnectionForStats::AddReceiver(rtc::scoped_refptr<RtpReceiverInternal> receiver)
```

AST · строки 199–209

```
202 Объявляет — auto receiver_proxy = RtpReceiverProxyWithInternal<RtpReceiverInternal>::Create( signaling_thread_, worker_thread_, receiver);
205 Вызывает GetOrCreateFirstTransceiverOfType(receiver->media_type()) ->internal() ->AddReceiver(receiver_proxy)
208 Возвращает receiver_proxy
```

<a id="sym-2020778"></a>

## webrtc::FakePeerConnectionForStats::RemoveReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 211 · function

```
void webrtc::FakePeerConnectionForStats::RemoveReceiver(rtc::scoped_refptr<RtpReceiverInterface> receiver)
```

AST · строки 211–215

```
212 Вызывает GetOrCreateFirstTransceiverOfType(receiver->media_type()) ->internal() ->RemoveReceiver(receiver.get())
```

<a id="sym-2020779"></a>

## webrtc::FakePeerConnectionForStats::AddVoiceChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 217 · function

```
FakeVoiceMediaChannelForStats * webrtc::FakePeerConnectionForStats::AddVoiceChannel(const std::string & mid,const std::string & transport_name,cricket::VoiceMediaInfo initial_stats=cricket::VoiceMediaInfo ())
```

AST · строки 217–241

```
221 Объявляет — auto voice_media_channel = std::make_unique<FakeVoiceMediaChannelForStats>(network_thread_);
223 Объявляет — auto* voice_media_channel_ptr = voice_media_channel.get();
224 Объявляет — auto voice_channel = std::make_unique<VoiceChannelForTesting>( worker_thread_, network_thread_, signaling_thread_, std::move(voice_media_channel), mid, kDefaultSrtpRequired, webrtc::CryptoOptions(), context_->ssrc_generator(), transport_name);
228 Объявляет — auto transceiver = GetOrCreateFirstTransceiverOfType(cricket::MEDIA_TYPE_AUDIO) ->internal();
231 Если (transceiver->channel())
233   Записывает в transceiver значение CreateTransceiverOfType(cricket::MEDIA_TYPE_AUDIO)->internal()
236 Вызывает RTC_DCHECK(!transceiver->channel())
237 Вызывает transceiver->SetChannel(std::move(voice_channel), [](const std::string&) { return nullptr; })
239 Вызывает voice_media_channel_ptr->SetStats(initial_stats)
240 Возвращает voice_media_channel_ptr
```

<a id="sym-2020780"></a>

## webrtc::FakePeerConnectionForStats::AddVoiceChannel::__anonad810ff10102

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 238 · function

```
webrtc::FakePeerConnectionForStats::AddVoiceChannel::__anonad810ff10102(const std::string&)
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — []
238 Возвращает nullptr
```

<a id="sym-2020781"></a>

## webrtc::FakePeerConnectionForStats::AddVideoChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 243 · function

```
FakeVideoMediaChannelForStats * webrtc::FakePeerConnectionForStats::AddVideoChannel(const std::string & mid,const std::string & transport_name,cricket::VideoMediaInfo initial_stats=cricket::VideoMediaInfo ())
```

AST · строки 243–267

```
247 Объявляет — auto video_media_channel = std::make_unique<FakeVideoMediaChannelForStats>(network_thread_);
249 Объявляет — auto video_media_channel_ptr = video_media_channel.get();
250 Объявляет — auto video_channel = std::make_unique<VideoChannelForTesting>( worker_thread_, network_thread_, signaling_thread_, std::move(video_media_channel), mid, kDefaultSrtpRequired, webrtc::CryptoOptions(), context_->ssrc_generator(), transport_name);
254 Объявляет — auto transceiver = GetOrCreateFirstTransceiverOfType(cricket::MEDIA_TYPE_VIDEO) ->internal();
257 Если (transceiver->channel())
259   Записывает в transceiver значение CreateTransceiverOfType(cricket::MEDIA_TYPE_VIDEO)->internal()
262 Вызывает RTC_DCHECK(!transceiver->channel())
263 Вызывает transceiver->SetChannel(std::move(video_channel), [](const std::string&) { return nullptr; })
265 Вызывает video_media_channel_ptr->SetStats(initial_stats)
266 Возвращает video_media_channel_ptr
```

<a id="sym-2020782"></a>

## webrtc::FakePeerConnectionForStats::AddVideoChannel::__anonad810ff10202

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 264 · function

```
webrtc::FakePeerConnectionForStats::AddVideoChannel::__anonad810ff10202(const std::string&)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — []
264 Возвращает nullptr
```

<a id="sym-2020783"></a>

## webrtc::FakePeerConnectionForStats::AddSctpDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 269 · function

```
void webrtc::FakePeerConnectionForStats::AddSctpDataChannel(const std::string & label)
```

AST · строки 269–271

```
270 Вызывает AddSctpDataChannel(label, InternalDataChannelInit())
```

<a id="sym-2020784"></a>

## webrtc::FakePeerConnectionForStats::AddSctpDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 273 · function

```
void webrtc::FakePeerConnectionForStats::AddSctpDataChannel(const std::string & label,const InternalDataChannelInit & init)
```

AST · строки 273–279

```
276 Вызывает AddSctpDataChannel(SctpDataChannel::Create(&data_channel_controller_, label, init, rtc::Thread::Current(), rtc::Thread::Current()))
```

<a id="sym-2020785"></a>

## webrtc::FakePeerConnectionForStats::AddSctpDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 281 · function

```
void webrtc::FakePeerConnectionForStats::AddSctpDataChannel(rtc::scoped_refptr<SctpDataChannel> data_channel)
```

Передаёт управление sctp_data_channels_.push_back с аргументами data_channel. Сам вызов записан как отдельная инструкция.

AST · строки 281–283

```
282 Вызывает sctp_data_channels_.push_back(data_channel)
```

<a id="sym-2020786"></a>

## webrtc::FakePeerConnectionForStats::SetTransportStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 285 · function

```
void webrtc::FakePeerConnectionForStats::SetTransportStats(const std::string & transport_name,const cricket::TransportChannelStats & channel_stats)
```

Передаёт управление SetTransportStats с аргументами  transport_name, std::vector<cricket::TransportChannelStats>{channel_stats}. Сам вызов записан как отдельная инструкция.

AST · строки 285–290

```
287 Вызывает SetTransportStats( transport_name, std::vector<cricket::TransportChannelStats>{channel_stats})
```

<a id="sym-2020787"></a>

## webrtc::FakePeerConnectionForStats::SetTransportStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 292 · function

```
void webrtc::FakePeerConnectionForStats::SetTransportStats(const std::string & transport_name,const std::vector<cricket::TransportChannelStats> & channel_stats_list)
```

AST · строки 292–299

```
295 Объявляет — cricket::TransportStats transport_stats;
296 Записывает в transport_stats.transport_name значение transport_name
297 Записывает в transport_stats.channel_stats значение channel_stats_list
298 Записывает в transport_stats_by_name_[transport_name] значение transport_stats
```

<a id="sym-2020788"></a>

## webrtc::FakePeerConnectionForStats::SetCallStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 301 · function

```
void webrtc::FakePeerConnectionForStats::SetCallStats(const Call::Stats & call_stats)
```

Выполняет присваивание call_stats_ из call_stats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–301

```
301 Записывает в call_stats_ значение call_stats
```

<a id="sym-2020789"></a>

## webrtc::FakePeerConnectionForStats::SetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 303 · function

```
void webrtc::FakePeerConnectionForStats::SetLocalCertificate(const std::string & transport_name,rtc::scoped_refptr<rtc::RTCCertificate> certificate)
```

AST · строки 303–307

```
306 Записывает в local_certificates_by_transport_[transport_name] значение certificate
```

<a id="sym-2020790"></a>

## webrtc::FakePeerConnectionForStats::SetRemoteCertChain

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 309 · function

```
void webrtc::FakePeerConnectionForStats::SetRemoteCertChain(const std::string & transport_name,std::unique_ptr<rtc::SSLCertChain> chain)
```

AST · строки 309–312

```
311 Записывает в remote_cert_chains_by_transport_[transport_name] значение std::move(chain)
```

<a id="sym-2020791"></a>

## webrtc::FakePeerConnectionForStats::local_streams

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 316 · function

```
rtc::scoped_refptr<StreamCollectionInterface> webrtc::FakePeerConnectionForStats::local_streams()
```

AST · строки 316–318

```
317 Возвращает local_streams_
```

<a id="sym-2020792"></a>

## webrtc::FakePeerConnectionForStats::remote_streams

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 320 · function

```
rtc::scoped_refptr<StreamCollectionInterface> webrtc::FakePeerConnectionForStats::remote_streams()
```

AST · строки 320–322

```
321 Возвращает remote_streams_
```

<a id="sym-2020793"></a>

## webrtc::FakePeerConnectionForStats::GetSenders

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 324 · function

```
std::vector<rtc::scoped_refptr<RtpSenderInterface>> webrtc::FakePeerConnectionForStats::GetSenders() const
```

AST · строки 324–333

```
326 Объявляет — std::vector<rtc::scoped_refptr<RtpSenderInterface>> senders;
327 Перебор — for (auto transceiver : transceivers_)
328   Перебор — for (auto sender : transceiver->internal()->senders())
329     Вызывает senders.push_back(sender)
332 Возвращает senders
```

<a id="sym-2020794"></a>

## webrtc::FakePeerConnectionForStats::GetReceivers

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 335 · function

```
std::vector<rtc::scoped_refptr<RtpReceiverInterface>> webrtc::FakePeerConnectionForStats::GetReceivers() const
```

AST · строки 335–344

```
337 Объявляет — std::vector<rtc::scoped_refptr<RtpReceiverInterface>> receivers;
338 Перебор — for (auto transceiver : transceivers_)
339   Перебор — for (auto receiver : transceiver->internal()->receivers())
340     Вызывает receivers.push_back(receiver)
343 Возвращает receivers
```

<a id="sym-2020795"></a>

## webrtc::FakePeerConnectionForStats::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 348 · function

```
rtc::Thread * webrtc::FakePeerConnectionForStats::network_thread() const
```

AST · строки 348–348

```
348 Возвращает network_thread_
```

<a id="sym-2020796"></a>

## webrtc::FakePeerConnectionForStats::worker_thread

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 350 · function

```
rtc::Thread * webrtc::FakePeerConnectionForStats::worker_thread() const
```

AST · строки 350–350

```
350 Возвращает worker_thread_
```

<a id="sym-2020797"></a>

## webrtc::FakePeerConnectionForStats::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 352 · function

```
rtc::Thread * webrtc::FakePeerConnectionForStats::signaling_thread() const
```

AST · строки 352–352

```
352 Возвращает signaling_thread_
```

<a id="sym-2020798"></a>

## webrtc::FakePeerConnectionForStats::GetTransceiversInternal

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 356 · function

```
std::vector<rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>>> webrtc::FakePeerConnectionForStats::GetTransceiversInternal() const
```

AST · строки 356–358

```
357 Возвращает transceivers_
```

<a id="sym-2020799"></a>

## webrtc::FakePeerConnectionForStats::GetDataChannelStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 360 · function

```
std::vector<DataChannelStats> webrtc::FakePeerConnectionForStats::GetDataChannelStats() const
```

AST · строки 360–366

```
361 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
362 Объявляет — std::vector<DataChannelStats> stats;
363 Перебор — for (const auto& channel : sctp_data_channels_)
364   Вызывает stats.push_back(channel->GetStats())
365 Возвращает stats
```

<a id="sym-2020800"></a>

## webrtc::FakePeerConnectionForStats::GetPooledCandidateStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 368 · function

```
cricket::CandidateStatsList webrtc::FakePeerConnectionForStats::GetPooledCandidateStats() const
```

AST · строки 368–370

```
369 Возвращает {}
```

<a id="sym-2020801"></a>

## webrtc::FakePeerConnectionForStats::GetTransportStatsByNames

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 372 · function

```
std::map<std::string,cricket::TransportStats> webrtc::FakePeerConnectionForStats::GetTransportStatsByNames(const std::set<std::string> & transport_names)
```

AST · строки 372–381

```
374 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
375 Объявляет — std::map<std::string, cricket::TransportStats> transport_stats_by_name;
376 Перебор — for (const std::string& transport_name : transport_names)
377   Записывает в transport_stats_by_name[transport_name] значение GetTransportStatsByName(transport_name)
380 Возвращает transport_stats_by_name
```

<a id="sym-2020802"></a>

## webrtc::FakePeerConnectionForStats::GetCallStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 383 · function

```
Call::Stats webrtc::FakePeerConnectionForStats::GetCallStats()
```

AST · строки 383–383

```
383 Возвращает call_stats_
```

<a id="sym-2020803"></a>

## webrtc::FakePeerConnectionForStats::GetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 385 · function

```
bool webrtc::FakePeerConnectionForStats::GetLocalCertificate(const std::string & transport_name,rtc::scoped_refptr<rtc::RTCCertificate> * certificate)
```

AST · строки 385–395

```
388 Объявляет — auto it = local_certificates_by_transport_.find(transport_name);
389 Если (it != local_certificates_by_transport_.end())
390   Записывает в *certificate значение it->second
391   Возвращает true
392 Иначе
393   Возвращает false
```

<a id="sym-2020804"></a>

## webrtc::FakePeerConnectionForStats::GetRemoteSSLCertChain

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 397 · function

```
std::unique_ptr<rtc::SSLCertChain> webrtc::FakePeerConnectionForStats::GetRemoteSSLCertChain(const std::string & transport_name)
```

AST · строки 397–405

```
399 Объявляет — auto it = remote_cert_chains_by_transport_.find(transport_name);
400 Если (it != remote_cert_chains_by_transport_.end())
401   Возвращает it->second->Clone()
402 Иначе
403   Возвращает nullptr
```

<a id="sym-2020805"></a>

## webrtc::FakePeerConnectionForStats::GetTransportStatsByName

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 408 · function

```
cricket::TransportStats webrtc::FakePeerConnectionForStats::GetTransportStatsByName(const std::string & transport_name)
```

AST · строки 408–422

```
410 Объявляет — auto it = transport_stats_by_name_.find(transport_name);
411 Если (it != transport_stats_by_name_.end())
413   Возвращает it->second
416 Объявляет — cricket::TransportChannelStats channel_stats;
417 Записывает в channel_stats.component значение cricket::ICE_CANDIDATE_COMPONENT_RTP
418 Объявляет — cricket::TransportStats transport_stats;
419 Записывает в transport_stats.transport_name значение transport_name
420 Вызывает transport_stats.channel_stats.push_back(channel_stats)
421 Возвращает transport_stats
```

<a id="sym-2020806"></a>

## webrtc::FakePeerConnectionForStats::GetOrCreateFirstTransceiverOfType

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 425 · function

```
rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>> webrtc::FakePeerConnectionForStats::GetOrCreateFirstTransceiverOfType(cricket::MediaType media_type)
```

AST · строки 425–432

```
426 Перебор — for (auto transceiver : transceivers_)
427   Если (transceiver->internal()->media_type() == media_type)
428     Возвращает transceiver
431 Возвращает CreateTransceiverOfType(media_type)
```

<a id="sym-2020807"></a>

## webrtc::FakePeerConnectionForStats::CreateTransceiverOfType

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_peer_connection_for_stats.h, строка 435 · function

```
rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>> webrtc::FakePeerConnectionForStats::CreateTransceiverOfType(cricket::MediaType media_type)
```

AST · строки 435–441

```
436 Объявляет — auto transceiver = RtpTransceiverProxyWithInternal<RtpTransceiver>::Create( signaling_thread_, rtc::make_ref_counted<RtpTransceiver>(media_type, context_.get()));
439 Вызывает transceivers_.push_back(transceiver)
440 Возвращает transceiver
```

<a id="sym-2020808"></a>

## webrtc::FakePeriodicVideoSource::FakePeriodicVideoSource

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_source.h, строка 40 · function

```
webrtc::FakePeriodicVideoSource::FakePeriodicVideoSource()
```

AST · строки 40–40

```
40 Инициализирует — : FakePeriodicVideoSource(Config())
40 Пустое тело функции.
```

<a id="sym-2020809"></a>

## webrtc::FakePeriodicVideoSource::FakePeriodicVideoSource

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_source.h, строка 41 · function

```
webrtc::FakePeriodicVideoSource::FakePeriodicVideoSource(Config config)
```

AST · строки 41–61

```
42 Инициализирует — : frame_source_( config.width, config.height, config.frame_interval_ms * rtc::kNumMicrosecsPerMillisec, config.timestamp_offset_ms * rtc::kNumMicrosecsPerMillisec), task_queue_(std::make_unique<TaskQueueForTest>( "FakePeriodicVideoTrackSource"))
49 Вызывает thread_checker_.Detach()
50 Вызывает frame_source_.SetRotation(config.rotation)
52 Объявляет — TimeDelta frame_interval = TimeDelta::Millis(config.frame_interval_ms);
53 Вызывает RepeatingTaskHandle::Start(task_queue_->Get(), [this, frame_interval] { if (broadcaster_.wants().rotation_applied) { broadcaster_.OnFrame(frame_source_.GetFrameRotationApplied()); } else { broadcaster_.OnFrame(frame_source_.GetFrame()); } return frame_interval; })
```

<a id="sym-2020810"></a>

## webrtc::FakePeriodicVideoSource::FakePeriodicVideoSource::__anon3a5514770102

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_source.h, строка 53 · function

```
webrtc::FakePeriodicVideoSource::FakePeriodicVideoSource::__anon3a5514770102
```

Лямбда AST · строки 53–60

```
53 Захват лямбды — [this, frame_interval]
54 Если (broadcaster_.wants().rotation_applied)
55   Вызывает broadcaster_.OnFrame(frame_source_.GetFrameRotationApplied())
56 Иначе
57   Вызывает broadcaster_.OnFrame(frame_source_.GetFrame())
59 Возвращает frame_interval
```

<a id="sym-2020811"></a>

## webrtc::FakePeriodicVideoSource::wants

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_source.h, строка 63 · function

```
rtc::VideoSinkWants webrtc::FakePeriodicVideoSource::wants() const
```

AST · строки 63–66

```
64 Объявляет — MutexLock lock(&mutex_);
65 Возвращает wants_
```

<a id="sym-2020812"></a>

## webrtc::FakePeriodicVideoSource::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_source.h, строка 68 · function

```
void webrtc::FakePeriodicVideoSource::RemoveSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

AST · строки 68–71

```
69 Вызывает RTC_DCHECK(thread_checker_.IsCurrent())
70 Вызывает broadcaster_.RemoveSink(sink)
```

<a id="sym-2020813"></a>

## webrtc::FakePeriodicVideoSource::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_source.h, строка 73 · function

```
void webrtc::FakePeriodicVideoSource::AddOrUpdateSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink,const rtc::VideoSinkWants & wants)
```

AST · строки 73–81

```
75 Вызывает RTC_DCHECK(thread_checker_.IsCurrent())
77 Объявляет — MutexLock lock(&mutex_);
78 Записывает в wants_ значение wants
80 Вызывает broadcaster_.AddOrUpdateSink(sink, wants)
```

<a id="sym-2020814"></a>

## webrtc::FakePeriodicVideoSource::Stop

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_source.h, строка 83 · function

```
void webrtc::FakePeriodicVideoSource::Stop()
```

AST · строки 83–86

```
84 Вызывает RTC_DCHECK(task_queue_)
85 Вызывает task_queue_.reset()
```

<a id="sym-2020815"></a>

## webrtc::FakePeriodicVideoTrackSource::FakePeriodicVideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_track_source.h, строка 22 · function

```
webrtc::FakePeriodicVideoTrackSource::FakePeriodicVideoTrackSource(bool remote)
```

AST · строки 22–24

```
23 Инициализирует — : FakePeriodicVideoTrackSource(FakePeriodicVideoSource::Config(), remote)
24 Пустое тело функции.
```

<a id="sym-2020816"></a>

## webrtc::FakePeriodicVideoTrackSource::FakePeriodicVideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_track_source.h, строка 26 · function

```
webrtc::FakePeriodicVideoTrackSource::FakePeriodicVideoTrackSource(FakePeriodicVideoSource::Config config,bool remote)
```

AST · строки 26–28

```
28 Инициализирует — : VideoTrackSource(remote), source_(config)
28 Пустое тело функции.
```

<a id="sym-2020817"></a>

## webrtc::FakePeriodicVideoTrackSource::~FakePeriodicVideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_track_source.h, строка 30 · prototype

```
webrtc::FakePeriodicVideoTrackSource::~FakePeriodicVideoTrackSource()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020818"></a>

## webrtc::FakePeriodicVideoTrackSource::fake_periodic_source

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_track_source.h, строка 32 · function

```
const FakePeriodicVideoSource & webrtc::FakePeriodicVideoTrackSource::fake_periodic_source() const
```

Границы Ctags · строки 32–34

```
33 Возвращает source_
```

<a id="sym-2020819"></a>

## webrtc::FakePeriodicVideoTrackSource::source

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_periodic_video_track_source.h, строка 37 · function

```
rtc::VideoSourceInterface<VideoFrame> * webrtc::FakePeriodicVideoTrackSource::source()
```

Применяет унарный оператор & к source_ и возвращает результат.

AST · строки 37–37

```
37 Возвращает &source_
```

<a id="sym-2020820"></a>

## FakeRTCCertificateGenerator::FakeRTCCertificateGenerator

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 124 · function

```
FakeRTCCertificateGenerator::FakeRTCCertificateGenerator()
```

AST · строки 124–124

```
124 Инициализирует — : should_fail_(false), should_wait_(false)
124 Пустое тело функции.
```

<a id="sym-2020821"></a>

## FakeRTCCertificateGenerator::set_should_fail

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 126 · function

```
void FakeRTCCertificateGenerator::set_should_fail(bool should_fail)
```

Выполняет присваивание should_fail_ из should_fail. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в should_fail_ значение should_fail
```

<a id="sym-2020822"></a>

## FakeRTCCertificateGenerator::set_should_wait

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 130 · function

```
void FakeRTCCertificateGenerator::set_should_wait(bool should_wait)
```

Выполняет присваивание should_wait_ из should_wait. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в should_wait_ значение should_wait
```

<a id="sym-2020823"></a>

## FakeRTCCertificateGenerator::use_original_key

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 132 · function

```
void FakeRTCCertificateGenerator::use_original_key()
```

Выполняет присваивание key_index_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в key_index_ значение 0
```

<a id="sym-2020824"></a>

## FakeRTCCertificateGenerator::use_alternate_key

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 133 · function

```
void FakeRTCCertificateGenerator::use_alternate_key()
```

Выполняет присваивание key_index_ из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в key_index_ значение 1
```

<a id="sym-2020825"></a>

## FakeRTCCertificateGenerator::generated_certificates

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 135 · function

```
int FakeRTCCertificateGenerator::generated_certificates()
```

AST · строки 135–135

```
135 Возвращает generated_certificates_
```

<a id="sym-2020826"></a>

## FakeRTCCertificateGenerator::generated_failures

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 136 · function

```
int FakeRTCCertificateGenerator::generated_failures()
```

AST · строки 136–136

```
136 Возвращает generated_failures_
```

<a id="sym-2020827"></a>

## FakeRTCCertificateGenerator::GenerateCertificateAsync

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 138 · function

```
void FakeRTCCertificateGenerator::GenerateCertificateAsync(const rtc::KeyParams & key_params,const absl::optional<uint64_t> & expires_ms,Callback callback)
```

AST · строки 138–158

```
143 Вызывает RTC_DCHECK(!expires_ms)
146 Если (key_params.type() == rtc::KT_RSA)
147   Вызывает RTC_DCHECK_EQ(key_params.rsa_params().mod_size, 1024)
148   Вызывает RTC_DCHECK_EQ(key_params.rsa_params().pub_exp, 0x10001)
149 Иначе
150   Вызывает RTC_DCHECK_EQ(key_params.type(), rtc::KT_ECDSA)
151   Вызывает RTC_DCHECK_EQ(key_params.ec_curve(), rtc::EC_NIST_P256)
153 Объявляет — rtc::KeyType key_type = key_params.type();
154 Вызывает webrtc::TaskQueueBase::Current()->PostTask( [this, key_type, callback = std::move(callback)]() mutable { GenerateCertificate(key_type, std::move(callback)); })
```

<a id="sym-2020828"></a>

## FakeRTCCertificateGenerator::GenerateCertificateAsync::__anona1e1b4330102

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 155 · function

```
FakeRTCCertificateGenerator::GenerateCertificateAsync::__anona1e1b4330102()
```

Лямбда AST · строки 155–157

```
155 Захват лямбды — [this, key_type, callback = std::move(callback)]
156 Вызывает GenerateCertificate(key_type, std::move(callback))
```

<a id="sym-2020829"></a>

## FakeRTCCertificateGenerator::GenerateCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 160 · function

```
rtc::scoped_refptr<rtc::RTCCertificate> FakeRTCCertificateGenerator::GenerateCertificate()
```

AST · строки 160–170

```
161 Выбор ветви — switch (rtc::KT_DEFAULT)
162   Ветка rtc::KT_RSA
163     Возвращает rtc::RTCCertificate::FromPEM(kRsaPems[0])
164   Ветка rtc::KT_ECDSA
165     Возвращает rtc::RTCCertificate::FromPEM(kEcdsaPems[0])
166   Ветка default
167     Вызывает RTC_DCHECK_NOTREACHED()
168     Возвращает nullptr
```

<a id="sym-2020830"></a>

## FakeRTCCertificateGenerator::get_pem

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 173 · function

```
const rtc::RTCCertificatePEM & FakeRTCCertificateGenerator::get_pem(const rtc::KeyType & key_type) const
```

Границы Ctags · строки 173–183

```
174 Выбор ветви — switch (key_type)
175   Ветка rtc::KT_RSA
176     Возвращает kRsaPems[key_index_]
177   Ветка rtc::KT_ECDSA
178     Возвращает kEcdsaPems[key_index_]
179   Ветка default
180     Вызывает RTC_DCHECK_NOTREACHED()
181     Возвращает kEcdsaPems[key_index_]
```

<a id="sym-2020831"></a>

## FakeRTCCertificateGenerator::get_key

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 184 · function

```
const std::string & FakeRTCCertificateGenerator::get_key(const rtc::KeyType & key_type) const
```

Границы Ctags · строки 184–186

```
185 Возвращает get_pem(key_type).private_key()
```

<a id="sym-2020832"></a>

## FakeRTCCertificateGenerator::get_cert

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 187 · function

```
const std::string & FakeRTCCertificateGenerator::get_cert(const rtc::KeyType & key_type) const
```

Границы Ctags · строки 187–189

```
188 Возвращает get_pem(key_type).certificate()
```

<a id="sym-2020833"></a>

## FakeRTCCertificateGenerator::GenerateCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 191 · function

```
void FakeRTCCertificateGenerator::GenerateCertificate(rtc::KeyType key_type,Callback callback)
```

AST · строки 191–213

```
195 Если (should_wait_)
196   Вызывает webrtc::TaskQueueBase::Current()->PostDelayedTask( [this, key_type, callback = std::move(callback)]() mutable { GenerateCertificate(key_type, std::move(callback)); }, webrtc::TimeDelta::Millis(1))
201   Завершает вызов без значения
203 Если (should_fail_)
204   Операция — ++generated_failures_
205   Вызывает std::move(callback)(nullptr)
206 Иначе
207   Объявляет — rtc::scoped_refptr<rtc::RTCCertificate> certificate = rtc::RTCCertificate::FromPEM(get_pem(key_type));
209   Вызывает RTC_DCHECK(certificate)
210   Операция — ++generated_certificates_
211   Вызывает std::move(callback)(std::move(certificate))
```

<a id="sym-2020834"></a>

## FakeRTCCertificateGenerator::GenerateCertificate::__anona1e1b4330202

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_rtc_certificate_generator.h, строка 197 · function

```
FakeRTCCertificateGenerator::GenerateCertificate::__anona1e1b4330202()
```

Лямбда AST · строки 197–199

```
197 Захват лямбды — [this, key_type, callback = std::move(callback)]
198 Вызывает GenerateCertificate(key_type, std::move(callback))
```

<a id="sym-2020835"></a>

## webrtc::FakeVideoTrackRenderer::FakeVideoTrackRenderer

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_video_track_renderer.h, строка 21 · function

```
webrtc::FakeVideoTrackRenderer::FakeVideoTrackRenderer(VideoTrackInterface * video_track)
```

AST · строки 21–24

```
22 Инициализирует — : video_track_(video_track)
23 Вызывает video_track_->AddOrUpdateSink(this, rtc::VideoSinkWants())
```

<a id="sym-2020836"></a>

## webrtc::FakeVideoTrackRenderer::~FakeVideoTrackRenderer

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_video_track_renderer.h, строка 25 · function

```
webrtc::FakeVideoTrackRenderer::~FakeVideoTrackRenderer()
```

Передаёт управление video_track_->RemoveSink с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает video_track_->RemoveSink(this)
```

<a id="sym-2020837"></a>

## webrtc::FakeVideoTrackSource::Create

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_video_track_source.h, строка 24 · function

```
rtc::scoped_refptr<FakeVideoTrackSource> webrtc::FakeVideoTrackSource::Create(bool is_screencast)
```

AST · строки 24–26

```
25 Возвращает rtc::make_ref_counted<FakeVideoTrackSource>(is_screencast)
```

<a id="sym-2020838"></a>

## webrtc::FakeVideoTrackSource::Create

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_video_track_source.h, строка 28 · function

```
rtc::scoped_refptr<FakeVideoTrackSource> webrtc::FakeVideoTrackSource::Create()
```

Возвращает результат Create с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–30

```
29 Возвращает Create(false)
```

<a id="sym-2020839"></a>

## webrtc::FakeVideoTrackSource::is_screencast

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_video_track_source.h, строка 32 · function

```
bool webrtc::FakeVideoTrackSource::is_screencast() const
```

AST · строки 32–32

```
32 Возвращает is_screencast_
```

<a id="sym-2020840"></a>

## webrtc::FakeVideoTrackSource::InjectFrame

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_video_track_source.h, строка 34 · function

```
void webrtc::FakeVideoTrackSource::InjectFrame(const VideoFrame & frame)
```

Передаёт управление video_broadcaster_.OnFrame с аргументами frame. Сам вызов записан как отдельная инструкция.

AST · строки 34–36

```
35 Вызывает video_broadcaster_.OnFrame(frame)
```

<a id="sym-2020841"></a>

## webrtc::FakeVideoTrackSource::FakeVideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_video_track_source.h, строка 39 · function

```
webrtc::FakeVideoTrackSource::FakeVideoTrackSource(bool is_screencast)
```

AST · строки 39–40

```
40 Инициализирует — : VideoTrackSource(false /* remote */), is_screencast_(is_screencast)
40 Пустое тело функции.
```

<a id="sym-2020842"></a>

## webrtc::FakeVideoTrackSource::~FakeVideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_video_track_source.h, строка 41 · prototype

```
webrtc::FakeVideoTrackSource::~FakeVideoTrackSource()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020843"></a>

## webrtc::FakeVideoTrackSource::source

Source/ThirdParty/WebRTC/5414/Include/pc/test/fake_video_track_source.h, строка 43 · function

```
rtc::VideoSourceInterface<VideoFrame> * webrtc::FakeVideoTrackSource::source()
```

Применяет унарный оператор & к video_broadcaster_ и возвращает результат.

AST · строки 43–45

```
44 Возвращает &video_broadcaster_
```

<a id="sym-2020844"></a>

## webrtc::FrameGeneratorCapturerVideoTrackSource::FrameGeneratorCapturerVideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/test/frame_generator_capturer_video_track_source.h, строка 43 · function

```
webrtc::FrameGeneratorCapturerVideoTrackSource::FrameGeneratorCapturerVideoTrackSource(Config config,Clock * clock,bool is_screencast)
```

AST · строки 43–56

```
46 Инициализирует — : VideoTrackSource(false /* remote */), task_queue_factory_(CreateDefaultTaskQueueFactory()), is_screencast_(is_screencast)
49 Записывает в video_capturer_ значение std::make_unique<test::FrameGeneratorCapturer>( clock, test::CreateSquareFrameGenerator(config.width, config.height, absl::nullopt, config.num_squares_generated), config.frames_per_second, *task_queue_factory_)
55 Вызывает video_capturer_->Init()
```

<a id="sym-2020845"></a>

## webrtc::FrameGeneratorCapturerVideoTrackSource::FrameGeneratorCapturerVideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/test/frame_generator_capturer_video_track_source.h, строка 58 · function

```
webrtc::FrameGeneratorCapturerVideoTrackSource::FrameGeneratorCapturerVideoTrackSource(std::unique_ptr<test::FrameGeneratorCapturer> video_capturer,bool is_screencast)
```

AST · строки 58–63

```
61 Инициализирует — : VideoTrackSource(false /* remote */), video_capturer_(std::move(video_capturer)), is_screencast_(is_screencast)
63 Пустое тело функции.
```

<a id="sym-2020846"></a>

## webrtc::FrameGeneratorCapturerVideoTrackSource::~FrameGeneratorCapturerVideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/test/frame_generator_capturer_video_track_source.h, строка 65 · prototype

```
webrtc::FrameGeneratorCapturerVideoTrackSource::~FrameGeneratorCapturerVideoTrackSource()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020847"></a>

## webrtc::FrameGeneratorCapturerVideoTrackSource::Start

Source/ThirdParty/WebRTC/5414/Include/pc/test/frame_generator_capturer_video_track_source.h, строка 67 · function

```
void webrtc::FrameGeneratorCapturerVideoTrackSource::Start()
```

Передаёт управление SetState с аргументами kLive. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает SetState(kLive)
```

<a id="sym-2020848"></a>

## webrtc::FrameGeneratorCapturerVideoTrackSource::Stop

Source/ThirdParty/WebRTC/5414/Include/pc/test/frame_generator_capturer_video_track_source.h, строка 69 · function

```
void webrtc::FrameGeneratorCapturerVideoTrackSource::Stop()
```

Передаёт управление SetState с аргументами kMuted. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает SetState(kMuted)
```

<a id="sym-2020849"></a>

## webrtc::FrameGeneratorCapturerVideoTrackSource::is_screencast

Source/ThirdParty/WebRTC/5414/Include/pc/test/frame_generator_capturer_video_track_source.h, строка 71 · function

```
bool webrtc::FrameGeneratorCapturerVideoTrackSource::is_screencast() const
```

AST · строки 71–71

```
71 Возвращает is_screencast_
```

<a id="sym-2020850"></a>

## webrtc::FrameGeneratorCapturerVideoTrackSource::source

Source/ThirdParty/WebRTC/5414/Include/pc/test/frame_generator_capturer_video_track_source.h, строка 74 · function

```
rtc::VideoSourceInterface<VideoFrame> * webrtc::FrameGeneratorCapturerVideoTrackSource::source()
```

Возвращает результат video_capturer_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает video_capturer_.get()
```

<a id="sym-2020851"></a>

## webrtc::IceRestartOfferAnswerOptions

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 164 · prototype

```
PeerConnectionInterface::RTCOfferAnswerOptions webrtc::IceRestartOfferAnswerOptions()
```

Комментарий исходника

```
Helper function for constructing offer/answer options to initiate an ICE
restart.
```

<a id="sym-2020852"></a>

## webrtc::RemoveSsrcsAndMsids

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 168 · prototype

```
void webrtc::RemoveSsrcsAndMsids(cricket::SessionDescription * desc)
```

Комментарий исходника

```
Remove all stream information (SSRCs, track IDs, etc.) and "msid-semantic"
attribute from received SDP, simulating a legacy endpoint.
```

<a id="sym-2020853"></a>

## webrtc::RemoveSsrcsAndKeepMsids

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 172 · prototype

```
void webrtc::RemoveSsrcsAndKeepMsids(cricket::SessionDescription * desc)
```

Комментарий исходника

```
Removes all stream information besides the stream ids, simulating an
endpoint that only signals a=msid lines to convey stream_ids.
```

<a id="sym-2020854"></a>

## webrtc::FindFirstMediaStatsIndexByKind

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 176 · prototype

```
int webrtc::FindFirstMediaStatsIndexByKind(const std::string & kind,const std::vector<const webrtc::DEPRECATED_RTCMediaStreamTrackStats * > & media_stats_vec)
```

Комментарий исходника

```
TODO(https://crbug.com/webrtc/14175): Stop depending on "track" stats, the
metrics we're interested in are already available in "inbound-rtp".
```

<a id="sym-2020855"></a>

## webrtc::TaskQueueMetronome::TaskQueueMetronome

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 183 · prototype

```
webrtc::TaskQueueMetronome::TaskQueueMetronome(TimeDelta tick_period)
```

Реализация для этой записи пока не установлена.

<a id="sym-2020856"></a>

## webrtc::TaskQueueMetronome::RequestCallOnNextTick

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 187 · prototype

```
void webrtc::TaskQueueMetronome::RequestCallOnNextTick(absl::AnyInvocable<void ()&&> callback)
```

Комментарий исходника

```
webrtc::Metronome implementation.
```

<a id="sym-2020857"></a>

## webrtc::TaskQueueMetronome::TickPeriod

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 188 · prototype

```
TimeDelta webrtc::TaskQueueMetronome::TickPeriod() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2020858"></a>

## webrtc::SignalingMessageReceiver::ReceiveSdpMessage

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 199 · prototype

```
void webrtc::SignalingMessageReceiver::ReceiveSdpMessage(SdpType type,const std::string & msg)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020859"></a>

## webrtc::SignalingMessageReceiver::ReceiveIceMessage

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 200 · prototype

```
void webrtc::SignalingMessageReceiver::ReceiveIceMessage(const std::string & sdp_mid,int sdp_mline_index,const std::string & msg)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020860"></a>

## webrtc::SignalingMessageReceiver::SignalingMessageReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 205 · function

```
webrtc::SignalingMessageReceiver::SignalingMessageReceiver()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-2020861"></a>

## webrtc::SignalingMessageReceiver::~SignalingMessageReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 206 · function

```
webrtc::SignalingMessageReceiver::~SignalingMessageReceiver()
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-2020862"></a>

## webrtc::MockRtpReceiverObserver::MockRtpReceiverObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 211 · function

```
webrtc::MockRtpReceiverObserver::MockRtpReceiverObserver(cricket::MediaType media_type)
```

AST · строки 211–212

```
212 Инициализирует — : expected_media_type_(media_type)
212 Пустое тело функции.
```

<a id="sym-2020863"></a>

## webrtc::MockRtpReceiverObserver::OnFirstPacketReceived

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 214 · function

```
void webrtc::MockRtpReceiverObserver::OnFirstPacketReceived(cricket::MediaType media_type)
```

AST · строки 214–217

```
215 Вызывает ASSERT_EQ(expected_media_type_, media_type)
216 Записывает в first_packet_received_ значение true
```

<a id="sym-2020864"></a>

## webrtc::MockRtpReceiverObserver::first_packet_received

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 219 · function

```
bool webrtc::MockRtpReceiverObserver::first_packet_received() const
```

AST · строки 219–219

```
219 Возвращает first_packet_received_
```

<a id="sym-2020865"></a>

## webrtc::MockRtpReceiverObserver::~MockRtpReceiverObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 221 · function

```
webrtc::MockRtpReceiverObserver::~MockRtpReceiverObserver()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-2020866"></a>

## webrtc::PeerConnectionIntegrationWrapper::pc_factory

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 239 · function

```
webrtc::PeerConnectionFactoryInterface * webrtc::PeerConnectionIntegrationWrapper::pc_factory() const
```

Возвращает результат peer_connection_factory_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–241

```
240 Возвращает peer_connection_factory_.get()
```

<a id="sym-2020867"></a>

## webrtc::PeerConnectionIntegrationWrapper::pc

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 243 · function

```
webrtc::PeerConnectionInterface * webrtc::PeerConnectionIntegrationWrapper::pc() const
```

Возвращает результат peer_connection_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает peer_connection_.get()
```

<a id="sym-2020868"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateAndSetAndSignalOffer

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 248 · function

```
void webrtc::PeerConnectionIntegrationWrapper::CreateAndSetAndSignalOffer()
```

AST · строки 248–252

```
249 Объявляет — auto offer = CreateOfferAndWait();
250 Вызывает ASSERT_NE(nullptr, offer)
251 Вызывает EXPECT_TRUE(SetLocalDescriptionAndSendSdpMessage(std::move(offer)))
```

<a id="sym-2020869"></a>

## webrtc::PeerConnectionIntegrationWrapper::SetOfferAnswerOptions

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 257 · function

```
void webrtc::PeerConnectionIntegrationWrapper::SetOfferAnswerOptions(const PeerConnectionInterface::RTCOfferAnswerOptions & options)
```

Выполняет присваивание offer_answer_options_ из options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в offer_answer_options_ значение options
```

<a id="sym-2020870"></a>

## webrtc::PeerConnectionIntegrationWrapper::SetReceivedSdpMunger

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 266 · function

```
void webrtc::PeerConnectionIntegrationWrapper::SetReceivedSdpMunger(std::function<void (cricket::SessionDescription *)> munger)
```

AST · строки 266–269

```
268 Записывает в received_sdp_munger_ значение std::move(munger)
```

<a id="sym-2020871"></a>

## webrtc::PeerConnectionIntegrationWrapper::SetGeneratedSdpMunger

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 273 · function

```
void webrtc::PeerConnectionIntegrationWrapper::SetGeneratedSdpMunger(std::function<void (cricket::SessionDescription *)> munger)
```

AST · строки 273–276

```
275 Записывает в generated_sdp_munger_ значение std::move(munger)
```

<a id="sym-2020872"></a>

## webrtc::PeerConnectionIntegrationWrapper::SetRemoteOfferHandler

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 281 · function

```
void webrtc::PeerConnectionIntegrationWrapper::SetRemoteOfferHandler(std::function<void ()> handler)
```

AST · строки 281–283

```
282 Записывает в remote_offer_handler_ значение std::move(handler)
```

<a id="sym-2020873"></a>

## webrtc::PeerConnectionIntegrationWrapper::SetRemoteAsyncResolver

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 285 · function

```
void webrtc::PeerConnectionIntegrationWrapper::SetRemoteAsyncResolver(rtc::MockAsyncResolver * resolver)
```

Выполняет присваивание remote_async_resolver_ из resolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 285–287

```
286 Записывает в remote_async_resolver_ значение resolver
```

<a id="sym-2020874"></a>

## webrtc::PeerConnectionIntegrationWrapper::ice_connection_state_history

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 291 · function

```
std::vector<PeerConnectionInterface::IceConnectionState> webrtc::PeerConnectionIntegrationWrapper::ice_connection_state_history() const
```

AST · строки 291–293

```
292 Возвращает ice_connection_state_history_
```

<a id="sym-2020875"></a>

## webrtc::PeerConnectionIntegrationWrapper::clear_ice_connection_state_history

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 294 · function

```
void webrtc::PeerConnectionIntegrationWrapper::clear_ice_connection_state_history()
```

Передаёт управление ice_connection_state_history_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 294–296

```
295 Вызывает ice_connection_state_history_.clear()
```

<a id="sym-2020876"></a>

## webrtc::PeerConnectionIntegrationWrapper::standardized_ice_connection_state_history

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 301 · function

```
std::vector<PeerConnectionInterface::IceConnectionState> webrtc::PeerConnectionIntegrationWrapper::standardized_ice_connection_state_history() const
```

AST · строки 301–303

```
302 Возвращает standardized_ice_connection_state_history_
```

<a id="sym-2020877"></a>

## webrtc::PeerConnectionIntegrationWrapper::peer_connection_state_history

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 307 · function

```
std::vector<PeerConnectionInterface::PeerConnectionState> webrtc::PeerConnectionIntegrationWrapper::peer_connection_state_history() const
```

AST · строки 307–309

```
308 Возвращает peer_connection_state_history_
```

<a id="sym-2020878"></a>

## webrtc::PeerConnectionIntegrationWrapper::ice_gathering_state_history

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 313 · function

```
std::vector<PeerConnectionInterface::IceGatheringState> webrtc::PeerConnectionIntegrationWrapper::ice_gathering_state_history() const
```

AST · строки 313–315

```
314 Возвращает ice_gathering_state_history_
```

<a id="sym-2020879"></a>

## webrtc::PeerConnectionIntegrationWrapper::ice_candidate_pair_change_history

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 317 · function

```
std::vector<cricket::CandidatePairChangeEvent> webrtc::PeerConnectionIntegrationWrapper::ice_candidate_pair_change_history() const
```

AST · строки 317–319

```
318 Возвращает ice_candidate_pair_change_history_
```

<a id="sym-2020880"></a>

## webrtc::PeerConnectionIntegrationWrapper::peer_connection_signaling_state_history

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 324 · function

```
std::vector<PeerConnectionInterface::SignalingState> webrtc::PeerConnectionIntegrationWrapper::peer_connection_signaling_state_history() const
```

AST · строки 324–326

```
325 Возвращает peer_connection_signaling_state_history_
```

<a id="sym-2020881"></a>

## webrtc::PeerConnectionIntegrationWrapper::AddAudioVideoTracks

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 328 · function

```
void webrtc::PeerConnectionIntegrationWrapper::AddAudioVideoTracks()
```

AST · строки 328–331

```
329 Вызывает AddAudioTrack()
330 Вызывает AddVideoTrack()
```

<a id="sym-2020882"></a>

## webrtc::PeerConnectionIntegrationWrapper::AddAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 333 · function

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::PeerConnectionIntegrationWrapper::AddAudioTrack()
```

AST · строки 333–335

```
334 Возвращает AddTrack(CreateLocalAudioTrack())
```

<a id="sym-2020883"></a>

## webrtc::PeerConnectionIntegrationWrapper::AddVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 337 · function

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::PeerConnectionIntegrationWrapper::AddVideoTrack()
```

AST · строки 337–339

```
338 Возвращает AddTrack(CreateLocalVideoTrack())
```

<a id="sym-2020884"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateLocalAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 341 · function

```
rtc::scoped_refptr<webrtc::AudioTrackInterface> webrtc::PeerConnectionIntegrationWrapper::CreateLocalAudioTrack()
```

AST · строки 341–351

```
342 Объявляет — cricket::AudioOptions options;
344 Записывает в options.highpass_filter значение false
345 Объявляет — rtc::scoped_refptr<webrtc::AudioSourceInterface> source = peer_connection_factory_->CreateAudioSource(options);
349 Возвращает peer_connection_factory_->CreateAudioTrack(rtc::CreateRandomUuid(), source.get())
```

<a id="sym-2020885"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateLocalVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 353 · function

```
rtc::scoped_refptr<webrtc::VideoTrackInterface> webrtc::PeerConnectionIntegrationWrapper::CreateLocalVideoTrack()
```

AST · строки 353–357

```
354 Объявляет — webrtc::FakePeriodicVideoSource::Config config;
355 Записывает в config.timestamp_offset_ms значение rtc::TimeMillis()
356 Возвращает CreateLocalVideoTrackInternal(config)
```

<a id="sym-2020886"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateLocalVideoTrackWithConfig

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 360 · function

```
rtc::scoped_refptr<webrtc::VideoTrackInterface> webrtc::PeerConnectionIntegrationWrapper::CreateLocalVideoTrackWithConfig(webrtc::FakePeriodicVideoSource::Config config)
```

Возвращает результат CreateLocalVideoTrackInternal с аргументами config. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает CreateLocalVideoTrackInternal(config)
```

<a id="sym-2020887"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateLocalVideoTrackWithRotation

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 366 · function

```
rtc::scoped_refptr<webrtc::VideoTrackInterface> webrtc::PeerConnectionIntegrationWrapper::CreateLocalVideoTrackWithRotation(webrtc::VideoRotation rotation)
```

AST · строки 366–371

```
367 Объявляет — webrtc::FakePeriodicVideoSource::Config config;
368 Записывает в config.rotation значение rotation
369 Записывает в config.timestamp_offset_ms значение rtc::TimeMillis()
370 Возвращает CreateLocalVideoTrackInternal(config)
```

<a id="sym-2020888"></a>

## webrtc::PeerConnectionIntegrationWrapper::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 373 · function

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::PeerConnectionIntegrationWrapper::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids={})
```

AST · строки 373–387

```
376 Вызывает EXPECT_TRUE(track)
377 Если (!track)
378   Возвращает nullptr
380 Объявляет — auto result = pc()->AddTrack(track, stream_ids);
381 Вызывает EXPECT_EQ(RTCErrorType::NONE, result.error().type())
382 Если (result.ok())
383   Возвращает result.MoveValue()
384 Иначе
385   Возвращает nullptr
```

<a id="sym-2020889"></a>

## webrtc::PeerConnectionIntegrationWrapper::GetReceiversOfType

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 389 · function

```
std::vector<rtc::scoped_refptr<RtpReceiverInterface>> webrtc::PeerConnectionIntegrationWrapper::GetReceiversOfType(cricket::MediaType media_type)
```

AST · строки 389–398

```
391 Объявляет — std::vector<rtc::scoped_refptr<RtpReceiverInterface>> receivers;
392 Перебор — for (const auto& receiver : pc()->GetReceivers())
393   Если (receiver->media_type() == media_type)
394     Вызывает receivers.push_back(receiver)
397 Возвращает receivers
```

<a id="sym-2020890"></a>

## webrtc::PeerConnectionIntegrationWrapper::GetFirstTransceiverOfType

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 400 · function

```
rtc::scoped_refptr<RtpTransceiverInterface> webrtc::PeerConnectionIntegrationWrapper::GetFirstTransceiverOfType(cricket::MediaType media_type)
```

AST · строки 400–408

```
402 Перебор — for (auto transceiver : pc()->GetTransceivers())
403   Если (transceiver->receiver()->media_type() == media_type)
404     Возвращает transceiver
407 Возвращает nullptr
```

<a id="sym-2020891"></a>

## webrtc::PeerConnectionIntegrationWrapper::SignalingStateStable

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 410 · function

```
bool webrtc::PeerConnectionIntegrationWrapper::SignalingStateStable()
```

AST · строки 410–412

```
411 Возвращает pc()->signaling_state() == webrtc::PeerConnectionInterface::kStable
```

<a id="sym-2020892"></a>

## webrtc::PeerConnectionIntegrationWrapper::IceGatheringStateComplete

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 414 · function

```
bool webrtc::PeerConnectionIntegrationWrapper::IceGatheringStateComplete()
```

AST · строки 414–417

```
415 Возвращает pc()->ice_gathering_state() == webrtc::PeerConnectionInterface::kIceGatheringComplete
```

<a id="sym-2020893"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 419 · function

```
void webrtc::PeerConnectionIntegrationWrapper::CreateDataChannel()
```

Передаёт управление CreateDataChannel с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 419–419

```
419 Вызывает CreateDataChannel(nullptr)
```

<a id="sym-2020894"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 421 · function

```
void webrtc::PeerConnectionIntegrationWrapper::CreateDataChannel(const webrtc::DataChannelInit * init)
```

Передаёт управление CreateDataChannel с аргументами kDataChannelLabel, init. Сам вызов записан как отдельная инструкция.

AST · строки 421–423

```
422 Вызывает CreateDataChannel(kDataChannelLabel, init)
```

<a id="sym-2020895"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 425 · function

```
void webrtc::PeerConnectionIntegrationWrapper::CreateDataChannel(const std::string & label,const webrtc::DataChannelInit * init)
```

AST · строки 425–433

```
427 Объявляет — auto data_channel_or_error = pc()->CreateDataChannelOrError(label, init);
428 Вызывает ASSERT_TRUE(data_channel_or_error.ok())
429 Вызывает data_channels_.push_back(data_channel_or_error.MoveValue())
430 Вызывает ASSERT_TRUE(data_channels_.back().get() != nullptr)
431 Вызывает data_observers_.push_back( std::make_unique<MockDataChannelObserver>(data_channels_.back().get()))
```

<a id="sym-2020896"></a>

## webrtc::PeerConnectionIntegrationWrapper::data_channel

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 436 · function

```
DataChannelInterface * webrtc::PeerConnectionIntegrationWrapper::data_channel()
```

AST · строки 436–441

```
437 Если (data_channels_.size() == 0)
438   Возвращает nullptr
440 Возвращает data_channels_.back().get()
```

<a id="sym-2020897"></a>

## webrtc::PeerConnectionIntegrationWrapper::data_channels

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 443 · function

```
std::vector<rtc::scoped_refptr<DataChannelInterface>> & webrtc::PeerConnectionIntegrationWrapper::data_channels()
```

Границы Ctags · строки 443–445

```
444 Возвращает data_channels_
```

<a id="sym-2020898"></a>

## webrtc::PeerConnectionIntegrationWrapper::data_observer

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 447 · function

```
const MockDataChannelObserver * webrtc::PeerConnectionIntegrationWrapper::data_observer() const
```

AST · строки 447–452

```
448 Если (data_observers_.size() == 0)
449   Возвращает nullptr
451 Возвращает data_observers_.back().get()
```

<a id="sym-2020899"></a>

## webrtc::PeerConnectionIntegrationWrapper::data_observers

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 454 · function

```
std::vector<std::unique_ptr<MockDataChannelObserver>> & webrtc::PeerConnectionIntegrationWrapper::data_observers()
```

Границы Ctags · строки 454–456

```
455 Возвращает data_observers_
```

<a id="sym-2020900"></a>

## webrtc::PeerConnectionIntegrationWrapper::audio_frames_received

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 458 · function

```
int webrtc::PeerConnectionIntegrationWrapper::audio_frames_received() const
```

Возвращает результат fake_audio_capture_module_->frames_received без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–460

```
459 Возвращает fake_audio_capture_module_->frames_received()
```

<a id="sym-2020901"></a>

## webrtc::PeerConnectionIntegrationWrapper::min_video_frames_received_per_track

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 469 · function

```
int webrtc::PeerConnectionIntegrationWrapper::min_video_frames_received_per_track() const
```

AST · строки 469–479

```
470 Объявляет — int min_frames = INT_MAX;
471 Если (fake_video_renderers_.empty())
472   Возвращает 0
475 Перебор — for (const auto& pair : fake_video_renderers_)
476   Записывает в min_frames значение std::min(min_frames, pair.second->num_rendered_frames())
478 Возвращает min_frames
```

<a id="sym-2020902"></a>

## webrtc::PeerConnectionIntegrationWrapper::OldGetStatsForTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 483 · function

```
rtc::scoped_refptr<MockStatsObserver> webrtc::PeerConnectionIntegrationWrapper::OldGetStatsForTrack(webrtc::MediaStreamTrackInterface * track)
```

AST · строки 483–491

```
485 Объявляет — auto observer = rtc::make_ref_counted<MockStatsObserver>();
486 Вызывает EXPECT_TRUE(peer_connection_->GetStats( observer.get(), nullptr, PeerConnectionInterface::kStatsOutputLevelStandard))
489 Вызывает EXPECT_TRUE_WAIT(observer->called(), kDefaultTimeout)
490 Возвращает observer
```

<a id="sym-2020903"></a>

## webrtc::PeerConnectionIntegrationWrapper::OldGetStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 494 · function

```
rtc::scoped_refptr<MockStatsObserver> webrtc::PeerConnectionIntegrationWrapper::OldGetStats()
```

Возвращает результат OldGetStatsForTrack с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–496

```
495 Возвращает OldGetStatsForTrack(nullptr)
```

<a id="sym-2020904"></a>

## webrtc::PeerConnectionIntegrationWrapper::NewGetStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 500 · function

```
rtc::scoped_refptr<const webrtc::RTCStatsReport> webrtc::PeerConnectionIntegrationWrapper::NewGetStats()
```

AST · строки 500–506

```
501 Объявляет — auto callback = rtc::make_ref_counted<webrtc::MockRTCStatsCollectorCallback>();
503 Вызывает peer_connection_->GetStats(callback.get())
504 Вызывает EXPECT_TRUE_WAIT(callback->called(), kDefaultTimeout)
505 Возвращает callback->report()
```

<a id="sym-2020905"></a>

## webrtc::PeerConnectionIntegrationWrapper::rendered_width

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 508 · function

```
int webrtc::PeerConnectionIntegrationWrapper::rendered_width()
```

AST · строки 508–513

```
509 Вызывает EXPECT_FALSE(fake_video_renderers_.empty())
510 Возвращает fake_video_renderers_.empty() ? 0 : fake_video_renderers_.begin()->second->width()
```

<a id="sym-2020906"></a>

## webrtc::PeerConnectionIntegrationWrapper::rendered_height

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 515 · function

```
int webrtc::PeerConnectionIntegrationWrapper::rendered_height()
```

AST · строки 515–520

```
516 Вызывает EXPECT_FALSE(fake_video_renderers_.empty())
517 Возвращает fake_video_renderers_.empty() ? 0 : fake_video_renderers_.begin()->second->height()
```

<a id="sym-2020907"></a>

## webrtc::PeerConnectionIntegrationWrapper::rendered_aspect_ratio

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 522 · function

```
double webrtc::PeerConnectionIntegrationWrapper::rendered_aspect_ratio()
```

AST · строки 522–527

```
523 Если (rendered_height() == 0)
524   Возвращает 0.0
526 Возвращает static_cast<double>(rendered_width()) / rendered_height()
```

<a id="sym-2020908"></a>

## webrtc::PeerConnectionIntegrationWrapper::rendered_rotation

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 529 · function

```
webrtc::VideoRotation webrtc::PeerConnectionIntegrationWrapper::rendered_rotation()
```

AST · строки 529–534

```
530 Вызывает EXPECT_FALSE(fake_video_renderers_.empty())
531 Возвращает fake_video_renderers_.empty() ? webrtc::kVideoRotation_0 : fake_video_renderers_.begin()->second->rotation()
```

<a id="sym-2020909"></a>

## webrtc::PeerConnectionIntegrationWrapper::local_rendered_width

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 536 · function

```
int webrtc::PeerConnectionIntegrationWrapper::local_rendered_width()
```

AST · строки 536–538

```
537 Возвращает local_video_renderer_ ? local_video_renderer_->width() : 0
```

<a id="sym-2020910"></a>

## webrtc::PeerConnectionIntegrationWrapper::local_rendered_height

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 540 · function

```
int webrtc::PeerConnectionIntegrationWrapper::local_rendered_height()
```

AST · строки 540–542

```
541 Возвращает local_video_renderer_ ? local_video_renderer_->height() : 0
```

<a id="sym-2020911"></a>

## webrtc::PeerConnectionIntegrationWrapper::local_rendered_aspect_ratio

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 544 · function

```
double webrtc::PeerConnectionIntegrationWrapper::local_rendered_aspect_ratio()
```

AST · строки 544–550

```
545 Если (local_rendered_height() == 0)
546   Возвращает 0.0
548 Возвращает static_cast<double>(local_rendered_width()) / local_rendered_height()
```

<a id="sym-2020912"></a>

## webrtc::PeerConnectionIntegrationWrapper::number_of_remote_streams

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 552 · function

```
size_t webrtc::PeerConnectionIntegrationWrapper::number_of_remote_streams()
```

AST · строки 552–557

```
553 Если (!pc())
554   Возвращает 0
556 Возвращает pc()->remote_streams()->count()
```

<a id="sym-2020913"></a>

## webrtc::PeerConnectionIntegrationWrapper::remote_streams

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 559 · function

```
StreamCollectionInterface * webrtc::PeerConnectionIntegrationWrapper::remote_streams() const
```

AST · строки 559–565

```
560 Если (!pc())
561   Вызывает ADD_FAILURE()
562   Возвращает nullptr
564 Возвращает pc()->remote_streams().get()
```

<a id="sym-2020914"></a>

## webrtc::PeerConnectionIntegrationWrapper::local_streams

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 567 · function

```
StreamCollectionInterface * webrtc::PeerConnectionIntegrationWrapper::local_streams()
```

AST · строки 567–573

```
568 Если (!pc())
569   Вызывает ADD_FAILURE()
570   Возвращает nullptr
572 Возвращает pc()->local_streams().get()
```

<a id="sym-2020915"></a>

## webrtc::PeerConnectionIntegrationWrapper::signaling_state

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 575 · function

```
webrtc::PeerConnectionInterface::SignalingState webrtc::PeerConnectionIntegrationWrapper::signaling_state()
```

AST · строки 575–577

```
576 Возвращает pc()->signaling_state()
```

<a id="sym-2020916"></a>

## webrtc::PeerConnectionIntegrationWrapper::ice_connection_state

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 579 · function

```
webrtc::PeerConnectionInterface::IceConnectionState webrtc::PeerConnectionIntegrationWrapper::ice_connection_state()
```

AST · строки 579–581

```
580 Возвращает pc()->ice_connection_state()
```

<a id="sym-2020917"></a>

## webrtc::PeerConnectionIntegrationWrapper::standardized_ice_connection_state

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 584 · function

```
webrtc::PeerConnectionInterface::IceConnectionState webrtc::PeerConnectionIntegrationWrapper::standardized_ice_connection_state()
```

AST · строки 584–586

```
585 Возвращает pc()->standardized_ice_connection_state()
```

<a id="sym-2020918"></a>

## webrtc::PeerConnectionIntegrationWrapper::ice_gathering_state

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 588 · function

```
webrtc::PeerConnectionInterface::IceGatheringState webrtc::PeerConnectionIntegrationWrapper::ice_gathering_state()
```

AST · строки 588–590

```
589 Возвращает pc()->ice_gathering_state()
```

<a id="sym-2020919"></a>

## webrtc::PeerConnectionIntegrationWrapper::rtp_receiver_observers

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 597 · function

```
const std::vector<std::unique_ptr<MockRtpReceiverObserver>> & webrtc::PeerConnectionIntegrationWrapper::rtp_receiver_observers()
```

AST · строки 597–599

```
598 Возвращает rtp_receiver_observers_
```

<a id="sym-2020920"></a>

## webrtc::PeerConnectionIntegrationWrapper::ResetRtpReceiverObservers

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 601 · function

```
void webrtc::PeerConnectionIntegrationWrapper::ResetRtpReceiverObservers()
```

AST · строки 601–610

```
602 Вызывает rtp_receiver_observers_.clear()
603 Перебор — for (const rtc::scoped_refptr<RtpReceiverInterface>& receiver : pc()->GetReceivers())
605   Объявляет — std::unique_ptr<MockRtpReceiverObserver> observer( new MockRtpReceiverObserver(receiver->media_type()));
607   Вызывает receiver->SetObserver(observer.get())
608   Вызывает rtp_receiver_observers_.push_back(std::move(observer))
```

<a id="sym-2020921"></a>

## webrtc::PeerConnectionIntegrationWrapper::network_manager

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 612 · function

```
rtc::FakeNetworkManager * webrtc::PeerConnectionIntegrationWrapper::network_manager() const
```

Возвращает результат fake_network_manager_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–614

```
613 Возвращает fake_network_manager_.get()
```

<a id="sym-2020922"></a>

## webrtc::PeerConnectionIntegrationWrapper::port_allocator

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 615 · function

```
cricket::PortAllocator * webrtc::PeerConnectionIntegrationWrapper::port_allocator() const
```

AST · строки 615–615

```
615 Возвращает port_allocator_
```

<a id="sym-2020923"></a>

## webrtc::PeerConnectionIntegrationWrapper::event_log_factory

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 617 · function

```
webrtc::FakeRtcEventLogFactory * webrtc::PeerConnectionIntegrationWrapper::event_log_factory() const
```

AST · строки 617–619

```
618 Возвращает event_log_factory_
```

<a id="sym-2020924"></a>

## webrtc::PeerConnectionIntegrationWrapper::last_candidate_gathered

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 621 · function

```
const cricket::Candidate & webrtc::PeerConnectionIntegrationWrapper::last_candidate_gathered() const
```

Границы Ctags · строки 621–623

```
622 Возвращает last_candidate_gathered_
```

<a id="sym-2020925"></a>

## webrtc::PeerConnectionIntegrationWrapper::error_event

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 624 · function

```
const cricket::IceCandidateErrorEvent & webrtc::PeerConnectionIntegrationWrapper::error_event() const
```

Границы Ctags · строки 624–626

```
625 Возвращает error_event_
```

<a id="sym-2020926"></a>

## webrtc::PeerConnectionIntegrationWrapper::SetMdnsResponder

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 630 · function

```
void webrtc::PeerConnectionIntegrationWrapper::SetMdnsResponder(std::unique_ptr<webrtc::FakeMdnsResponder> mdns_responder)
```

AST · строки 630–635

```
632 Вызывает RTC_DCHECK(mdns_responder != nullptr)
633 Записывает в mdns_responder_ значение mdns_responder.get()
634 Вызывает network_manager()->set_mdns_responder(std::move(mdns_responder))
```

<a id="sym-2020927"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateOfferAndWait

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 638 · function

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionIntegrationWrapper::CreateOfferAndWait()
```

AST · строки 638–643

```
639 Объявляет — auto observer = rtc::make_ref_counted<MockCreateSessionDescriptionObserver>();
641 Вызывает pc()->CreateOffer(observer.get(), offer_answer_options_)
642 Возвращает WaitForDescriptionFromObserver(observer.get())
```

<a id="sym-2020928"></a>

## webrtc::PeerConnectionIntegrationWrapper::Rollback

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 644 · function

```
bool webrtc::PeerConnectionIntegrationWrapper::Rollback()
```

AST · строки 644–647

```
645 Возвращает SetRemoteDescription( webrtc::CreateSessionDescription(SdpType::kRollback, ""))
```

<a id="sym-2020929"></a>

## webrtc::PeerConnectionIntegrationWrapper::StartWatchingDelayStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 650 · function

```
void webrtc::PeerConnectionIntegrationWrapper::StartWatchingDelayStats()
```

AST · строки 650–663

```
652 Объявляет — auto received_stats = NewGetStats();
653 Объявляет — auto rtp_stats = received_stats->GetStatsOfType<webrtc::RTCInboundRTPStreamStats>()[0];
655 Вызывает ASSERT_TRUE(rtp_stats->relative_packet_arrival_delay.is_defined())
656 Вызывает ASSERT_TRUE(rtp_stats->packets_received.is_defined())
657 Вызывает ASSERT_TRUE(rtp_stats->track_id.is_defined())
658 Записывает в rtp_stats_id_ значение rtp_stats->id()
659 Записывает в audio_packets_stat_ значение *rtp_stats->packets_received
660 Записывает в audio_delay_stat_ значение *rtp_stats->relative_packet_arrival_delay
661 Записывает в audio_samples_stat_ значение *rtp_stats->total_samples_received
662 Записывает в audio_concealed_stat_ значение *rtp_stats->concealed_samples
```

<a id="sym-2020930"></a>

## webrtc::PeerConnectionIntegrationWrapper::UpdateDelayStats

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 665 · function

```
void webrtc::PeerConnectionIntegrationWrapper::UpdateDelayStats(std::string tag,int desc_size)
```

AST · строки 665–729

```
666 Объявляет — auto report = NewGetStats();
667 Объявляет — auto rtp_stats = report->GetAs<webrtc::RTCInboundRTPStreamStats>(rtp_stats_id_);
669 Вызывает ASSERT_TRUE(rtp_stats)
670 Объявляет — auto delta_packets = *rtp_stats->packets_received - audio_packets_stat_;
671 Объявляет — auto delta_rpad = *rtp_stats->relative_packet_arrival_delay - audio_delay_stat_;
673 Объявляет — auto recent_delay = delta_packets > 0 ? delta_rpad / delta_packets : -1;
683 Ветка препроцессора — #if !defined(NDEBUG)
684   Операция — EXPECT_GT(0.25, recent_delay) << tag << " size " << desc_size
685   Ветка препроцессора — #else
686     Операция — EXPECT_GT(0.1, recent_delay) << tag << " size " << desc_size
688 Объявляет — auto delta_samples = *rtp_stats->total_samples_received - audio_samples_stat_;
690 Объявляет — auto delta_concealed = *rtp_stats->concealed_samples - audio_concealed_stat_;
701 Ветка препроцессора — #if !defined(NDEBUG)
702   Операция — EXPECT_GT(18000U, delta_concealed) << "Concealed " << delta_concealed << " of " << delta_samples << " samples"
704   Ветка препроцессора — #else
705     Операция — EXPECT_GT(15000U, delta_concealed) << "Concealed " << delta_concealed << " of " << delta_samples << " samples"
713 Если (delta_samples > 0)
714   Ветка препроцессора — #if !defined(NDEBUG)
715     Операция — EXPECT_LT(1.0 * delta_concealed / delta_samples, 0.95) << "Concealed " << delta_concealed << " of " << delta_samples << " samples"
718     Ветка препроцессора — #else
719       Операция — EXPECT_LT(1.0 * delta_concealed / delta_samples, 0.7) << "Concealed " << delta_concealed << " of " << delta_samples << " samples"
725 Записывает в audio_packets_stat_ значение *rtp_stats->packets_received
726 Записывает в audio_delay_stat_ значение *rtp_stats->relative_packet_arrival_delay
727 Записывает в audio_samples_stat_ значение *rtp_stats->total_samples_received
728 Записывает в audio_concealed_stat_ значение *rtp_stats->concealed_samples
```

<a id="sym-2020931"></a>

## webrtc::PeerConnectionIntegrationWrapper::ExpectCandidates

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 732 · function

```
void webrtc::PeerConnectionIntegrationWrapper::ExpectCandidates(int candidate_count)
```

Выполняет присваивание candidates_expected_ из candidate_count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 732–734

```
733 Записывает в candidates_expected_ значение candidate_count
```

<a id="sym-2020932"></a>

## webrtc::PeerConnectionIntegrationWrapper::PeerConnectionIntegrationWrapper

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 738 · function

```
webrtc::PeerConnectionIntegrationWrapper::PeerConnectionIntegrationWrapper(const std::string & debug_name)
```

AST · строки 738–739

```
739 Инициализирует — : debug_name_(debug_name)
739 Пустое тело функции.
```

<a id="sym-2020933"></a>

## webrtc::PeerConnectionIntegrationWrapper::Init

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 741 · function

```
bool webrtc::PeerConnectionIntegrationWrapper::Init(const PeerConnectionFactory::Options * options,const PeerConnectionInterface::RTCConfiguration * config,webrtc::PeerConnectionDependencies dependencies,rtc::SocketServer * socket_server,rtc::Thread * network_thread,rtc::Thread * worker_thread,std::unique_ptr<webrtc::FakeRtcEventLogFactory> event_log_factory,bool reset_encoder_factory,bool reset_decoder_factory,bool create_media_engine)
```

AST · строки 741–828

```
752 Вызывает RTC_DCHECK(!peer_connection_)
753 Вызывает RTC_DCHECK(!peer_connection_factory_)
755 Вызывает fake_network_manager_.reset(new rtc::FakeNetworkManager())
756 Вызывает fake_network_manager_->AddInterface(kDefaultLocalAddress)
758 Объявляет — std::unique_ptr<cricket::PortAllocator> port_allocator( new cricket::BasicPortAllocator( fake_network_manager_.get(), std::make_unique<rtc::BasicPacketSocketFactory>(socket_server)));
762 Записывает в port_allocator_ значение port_allocator.get()
763 Записывает в fake_audio_capture_module_ значение FakeAudioCaptureModule::Create()
764 Если (!fake_audio_capture_module_)
765   Возвращает false
767 Объявляет — rtc::Thread* const signaling_thread = rtc::Thread::Current();
769 Объявляет — webrtc::PeerConnectionFactoryDependencies pc_factory_dependencies;
770 Записывает в pc_factory_dependencies.network_thread значение network_thread
771 Записывает в pc_factory_dependencies.worker_thread значение worker_thread
772 Записывает в pc_factory_dependencies.signaling_thread значение signaling_thread
773 Записывает в pc_factory_dependencies.task_queue_factory значение webrtc::CreateDefaultTaskQueueFactory()
775 Записывает в pc_factory_dependencies.trials значение std::make_unique<FieldTrialBasedConfig>()
776 Записывает в pc_factory_dependencies.metronome значение std::make_unique<TaskQueueMetronome>(TimeDelta::Millis(8))
778 Объявляет — cricket::MediaEngineDependencies media_deps;
779 Записывает в media_deps.task_queue_factory значение pc_factory_dependencies.task_queue_factory.get()
781 Записывает в media_deps.adm значение fake_audio_capture_module_
782 Вызывает webrtc::SetMediaEngineDefaults(&media_deps)
784 Если (reset_encoder_factory)
785   Вызывает media_deps.video_encoder_factory.reset()
787 Если (reset_decoder_factory)
788   Вызывает media_deps.video_decoder_factory.reset()
791 Если (!media_deps.audio_processing)
794   Записывает в media_deps.audio_processing значение AudioProcessingBuilderForTesting().Create()
797 Записывает в media_deps.trials значение pc_factory_dependencies.trials.get()
799 Если (create_media_engine)
800   Записывает в pc_factory_dependencies.media_engine значение cricket::CreateMediaEngine(std::move(media_deps))
803 Записывает в pc_factory_dependencies.call_factory значение webrtc::CreateCallFactory()
804 Если (event_log_factory)
805   Записывает в event_log_factory_ значение event_log_factory.get()
806   Записывает в pc_factory_dependencies.event_log_factory значение std::move(event_log_factory)
807 Иначе
808   Записывает в pc_factory_dependencies.event_log_factory значение std::make_unique<webrtc::RtcEventLogFactory>( pc_factory_dependencies.task_queue_factory.get())
812 Записывает в peer_connection_factory_ значение webrtc::CreateModularPeerConnectionFactory( std::move(pc_factory_dependencies))
815 Если (!peer_connection_factory_)
816   Возвращает false
818 Если (options)
819   Вызывает peer_connection_factory_->SetOptions(*options)
821 Если (config)
822   Записывает в sdp_semantics_ значение config->sdp_semantics
825 Записывает в dependencies.allocator значение std::move(port_allocator)
826 Записывает в peer_connection_ значение CreatePeerConnection(config, std::move(dependencies))
827 Возвращает peer_connection_.get() != nullptr
```

<a id="sym-2020934"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreatePeerConnection

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 830 · function

```
rtc::scoped_refptr<webrtc::PeerConnectionInterface> webrtc::PeerConnectionIntegrationWrapper::CreatePeerConnection(const PeerConnectionInterface::RTCConfiguration * config,webrtc::PeerConnectionDependencies dependencies)
```

AST · строки 830–852

```
833 Объявляет — PeerConnectionInterface::RTCConfiguration modified_config;
834 Записывает в modified_config.sdp_semantics значение sdp_semantics_
837 Если (config)
838   Записывает в modified_config значение *config
844 Вызывает modified_config.set_cpu_adaptation(false)
846 Записывает в dependencies.observer значение this
847 Объявляет — auto peer_connection_or_error = peer_connection_factory_->CreatePeerConnectionOrError( modified_config, std::move(dependencies));
850 Возвращает peer_connection_or_error.ok() ? peer_connection_or_error.MoveValue() : nullptr
```

<a id="sym-2020935"></a>

## webrtc::PeerConnectionIntegrationWrapper::set_signaling_message_receiver

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 854 · function

```
void webrtc::PeerConnectionIntegrationWrapper::set_signaling_message_receiver(SignalingMessageReceiver * signaling_message_receiver)
```

Выполняет присваивание signaling_message_receiver_ из signaling_message_receiver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 854–857

```
856 Записывает в signaling_message_receiver_ значение signaling_message_receiver
```

<a id="sym-2020936"></a>

## webrtc::PeerConnectionIntegrationWrapper::set_signaling_delay_ms

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 859 · function

```
void webrtc::PeerConnectionIntegrationWrapper::set_signaling_delay_ms(int delay_ms)
```

Выполняет присваивание signaling_delay_ms_ из delay_ms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 859–859

```
859 Записывает в signaling_delay_ms_ значение delay_ms
```

<a id="sym-2020937"></a>

## webrtc::PeerConnectionIntegrationWrapper::set_signal_ice_candidates

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 861 · function

```
void webrtc::PeerConnectionIntegrationWrapper::set_signal_ice_candidates(bool signal)
```

Выполняет присваивание signal_ice_candidates_ из signal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 861–863

```
862 Записывает в signal_ice_candidates_ значение signal
```

<a id="sym-2020938"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateLocalVideoTrackInternal

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 865 · function

```
rtc::scoped_refptr<webrtc::VideoTrackInterface> webrtc::PeerConnectionIntegrationWrapper::CreateLocalVideoTrackInternal(webrtc::FakePeriodicVideoSource::Config config)
```

AST · строки 865–882

```
869 Записывает в config.frame_interval_ms значение 100
871 Вызывает video_track_sources_.emplace_back( rtc::make_ref_counted<webrtc::FakePeriodicVideoTrackSource>( config, false /* remote */))
874 Объявляет — rtc::scoped_refptr<webrtc::VideoTrackInterface> track( peer_connection_factory_->CreateVideoTrack( rtc::CreateRandomUuid(), video_track_sources_.back().get()));
877 Если (!local_video_renderer_)
878   Вызывает local_video_renderer_.reset( new webrtc::FakeVideoTrackRenderer(track.get()))
881 Возвращает track
```

<a id="sym-2020939"></a>

## webrtc::PeerConnectionIntegrationWrapper::HandleIncomingOffer

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 884 · function

```
void webrtc::PeerConnectionIntegrationWrapper::HandleIncomingOffer(const std::string & msg)
```

AST · строки 884–902

```
885 Операция — RTC_LOG(LS_INFO) << debug_name_ << ": HandleIncomingOffer"
886 Объявляет — std::unique_ptr<SessionDescriptionInterface> desc = webrtc::CreateSessionDescription(SdpType::kOffer, msg);
888 Если (received_sdp_munger_)
889   Вызывает received_sdp_munger_(desc->description())
892 Вызывает EXPECT_TRUE(SetRemoteDescription(std::move(desc)))
895 Вызывает ResetRtpReceiverObservers()
896 Если (remote_offer_handler_)
897   Вызывает remote_offer_handler_()
899 Объявляет — auto answer = CreateAnswer();
900 Вызывает ASSERT_NE(nullptr, answer)
901 Вызывает EXPECT_TRUE(SetLocalDescriptionAndSendSdpMessage(std::move(answer)))
```

<a id="sym-2020940"></a>

## webrtc::PeerConnectionIntegrationWrapper::HandleIncomingAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 904 · function

```
void webrtc::PeerConnectionIntegrationWrapper::HandleIncomingAnswer(const std::string & msg)
```

AST · строки 904–915

```
905 Операция — RTC_LOG(LS_INFO) << debug_name_ << ": HandleIncomingAnswer"
906 Объявляет — std::unique_ptr<SessionDescriptionInterface> desc = webrtc::CreateSessionDescription(SdpType::kAnswer, msg);
908 Если (received_sdp_munger_)
909   Вызывает received_sdp_munger_(desc->description())
912 Вызывает EXPECT_TRUE(SetRemoteDescription(std::move(desc)))
914 Вызывает ResetRtpReceiverObservers()
```

<a id="sym-2020941"></a>

## webrtc::PeerConnectionIntegrationWrapper::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 918 · function

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionIntegrationWrapper::CreateAnswer()
```

AST · строки 918–923

```
919 Объявляет — auto observer = rtc::make_ref_counted<MockCreateSessionDescriptionObserver>();
921 Вызывает pc()->CreateAnswer(observer.get(), offer_answer_options_)
922 Возвращает WaitForDescriptionFromObserver(observer.get())
```

<a id="sym-2020942"></a>

## webrtc::PeerConnectionIntegrationWrapper::WaitForDescriptionFromObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 925 · function

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionIntegrationWrapper::WaitForDescriptionFromObserver(MockCreateSessionDescriptionObserver * observer)
```

AST · строки 925–936

```
927 Вызывает EXPECT_EQ_WAIT(true, observer->called(), kDefaultTimeout)
928 Если (!observer->result())
929   Возвращает nullptr
931 Объявляет — auto description = observer->MoveDescription();
932 Если (generated_sdp_munger_)
933   Вызывает generated_sdp_munger_(description->description())
935 Возвращает description
```

<a id="sym-2020943"></a>

## webrtc::PeerConnectionIntegrationWrapper::SetLocalDescriptionAndSendSdpMessage

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 943 · function

```
bool webrtc::PeerConnectionIntegrationWrapper::SetLocalDescriptionAndSendSdpMessage(std::unique_ptr<SessionDescriptionInterface> desc)
```

AST · строки 943–958

```
945 Объявляет — auto observer = rtc::make_ref_counted<MockSetSessionDescriptionObserver>();
946 Операция — RTC_LOG(LS_INFO) << debug_name_ << ": SetLocalDescriptionAndSendSdpMessage"
947 Объявляет — SdpType type = desc->GetType();
948 Объявляет — std::string sdp;
949 Вызывает EXPECT_TRUE(desc->ToString(&sdp))
950 Операция — RTC_LOG(LS_INFO) << debug_name_ << ": local SDP contents=\n" << sdp
951 Вызывает pc()->SetLocalDescription(observer.get(), desc.release())
952 Вызывает RemoveUnusedVideoRenderers()
955 Вызывает SendSdpMessage(type, sdp)
956 Вызывает EXPECT_TRUE_WAIT(observer->called(), kDefaultTimeout)
957 Возвращает true
```

<a id="sym-2020944"></a>

## webrtc::PeerConnectionIntegrationWrapper::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 960 · function

```
bool webrtc::PeerConnectionIntegrationWrapper::SetRemoteDescription(std::unique_ptr<SessionDescriptionInterface> desc)
```

AST · строки 960–967

```
961 Объявляет — auto observer = rtc::make_ref_counted<MockSetSessionDescriptionObserver>();
962 Операция — RTC_LOG(LS_INFO) << debug_name_ << ": SetRemoteDescription"
963 Вызывает pc()->SetRemoteDescription(observer.get(), desc.release())
964 Вызывает RemoveUnusedVideoRenderers()
965 Вызывает EXPECT_TRUE_WAIT(observer->called(), kDefaultTimeout)
966 Возвращает observer->result()
```

<a id="sym-2020945"></a>

## webrtc::PeerConnectionIntegrationWrapper::RemoveUnusedVideoRenderers

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 971 · function

```
void webrtc::PeerConnectionIntegrationWrapper::RemoveUnusedVideoRenderers()
```

AST · строки 971–994

```
972 Если (sdp_semantics_ != SdpSemantics::kUnifiedPlan)
973   Завершает вызов без значения
975 Объявляет — auto transceivers = pc()->GetTransceivers();
976 Объявляет — std::set<std::string> active_renderers;
977 Перебор — for (auto& transceiver : transceivers)
981   Если (transceiver->receiver()->media_type() == cricket::MEDIA_TYPE_VIDEO)
982     Вызывает active_renderers.insert(transceiver->receiver()->track()->id())
985 Цикл — for (auto it = fake_video_renderers_.begin(); it != fake_video_renderers_.end();)
988   Если (!active_renderers.count(it->first))
989     Записывает в it значение fake_video_renderers_.erase(it)
990   Иначе
991     Операция — it++
```

<a id="sym-2020946"></a>

## webrtc::PeerConnectionIntegrationWrapper::SendSdpMessage

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 998 · function

```
void webrtc::PeerConnectionIntegrationWrapper::SendSdpMessage(SdpType type,const std::string & msg)
```

AST · строки 998–1009

```
999 Если (signaling_delay_ms_ == 0)
1000   Вызывает RelaySdpMessageIfReceiverExists(type, msg)
1001 Иначе
1002   Вызывает rtc::Thread::Current()->PostDelayedTask( SafeTask(task_safety_.flag(), [this, type, msg] { RelaySdpMessageIfReceiverExists(type, msg); }), TimeDelta::Millis(signaling_delay_ms_))
```

<a id="sym-2020947"></a>

## webrtc::PeerConnectionIntegrationWrapper::SendSdpMessage::__anon19cd08a10102

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1004 · function

```
webrtc::PeerConnectionIntegrationWrapper::SendSdpMessage::__anon19cd08a10102
```

Лямбда AST · строки 1004–1006

```
1004 Захват лямбды — [this, type, msg]
1005 Вызывает RelaySdpMessageIfReceiverExists(type, msg)
```

<a id="sym-2020948"></a>

## webrtc::PeerConnectionIntegrationWrapper::RelaySdpMessageIfReceiverExists

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1011 · function

```
void webrtc::PeerConnectionIntegrationWrapper::RelaySdpMessageIfReceiverExists(SdpType type,const std::string & msg)
```

AST · строки 1011–1015

```
1012 Если (signaling_message_receiver_)
1013   Вызывает signaling_message_receiver_->ReceiveSdpMessage(type, msg)
```

<a id="sym-2020949"></a>

## webrtc::PeerConnectionIntegrationWrapper::SendIceMessage

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1019 · function

```
void webrtc::PeerConnectionIntegrationWrapper::SendIceMessage(const std::string & sdp_mid,int sdp_mline_index,const std::string & msg)
```

AST · строки 1019–1033

```
1022 Если (signaling_delay_ms_ == 0)
1023   Вызывает RelayIceMessageIfReceiverExists(sdp_mid, sdp_mline_index, msg)
1024 Иначе
1025   Вызывает rtc::Thread::Current()->PostDelayedTask( SafeTask(task_safety_.flag(), [this, sdp_mid, sdp_mline_index, msg] { RelayIceMessageIfReceiverExists(sdp_mid, sdp_mline_index, msg); }), TimeDelta::Millis(signaling_delay_ms_))
```

<a id="sym-2020950"></a>

## webrtc::PeerConnectionIntegrationWrapper::SendIceMessage::__anon19cd08a10202

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1027 · function

```
webrtc::PeerConnectionIntegrationWrapper::SendIceMessage::__anon19cd08a10202
```

Лямбда AST · строки 1027–1030

```
1027 Захват лямбды — [this, sdp_mid, sdp_mline_index, msg]
1028 Вызывает RelayIceMessageIfReceiverExists(sdp_mid, sdp_mline_index, msg)
```

<a id="sym-2020951"></a>

## webrtc::PeerConnectionIntegrationWrapper::RelayIceMessageIfReceiverExists

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1035 · function

```
void webrtc::PeerConnectionIntegrationWrapper::RelayIceMessageIfReceiverExists(const std::string & sdp_mid,int sdp_mline_index,const std::string & msg)
```

AST · строки 1035–1042

```
1038 Если (signaling_message_receiver_)
1039   Вызывает signaling_message_receiver_->ReceiveIceMessage(sdp_mid, sdp_mline_index, msg)
```

<a id="sym-2020952"></a>

## webrtc::PeerConnectionIntegrationWrapper::ReceiveSdpMessage

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1045 · function

```
void webrtc::PeerConnectionIntegrationWrapper::ReceiveSdpMessage(SdpType type,const std::string & msg)
```

AST · строки 1045–1051

```
1046 Если (type == SdpType::kOffer)
1047   Вызывает HandleIncomingOffer(msg)
1048 Иначе
1049   Вызывает HandleIncomingAnswer(msg)
```

<a id="sym-2020953"></a>

## webrtc::PeerConnectionIntegrationWrapper::ReceiveIceMessage

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1053 · function

```
void webrtc::PeerConnectionIntegrationWrapper::ReceiveIceMessage(const std::string & sdp_mid,int sdp_mline_index,const std::string & msg)
```

AST · строки 1053–1063

```
1056 Операция — RTC_LOG(LS_INFO) << debug_name_ << ": ReceiveIceMessage"
1057 Объявляет — absl::optional<RTCError> result;
1058 Вызывает pc()->AddIceCandidate(absl::WrapUnique(webrtc::CreateIceCandidate( sdp_mid, sdp_mline_index, msg, nullptr)), [&result](RTCError r) { result = r; })
1061 Вызывает EXPECT_TRUE_WAIT(result.has_value(), kDefaultTimeout)
1062 Вызывает EXPECT_TRUE(result.value().ok())
```

<a id="sym-2020954"></a>

## webrtc::PeerConnectionIntegrationWrapper::ReceiveIceMessage::__anon19cd08a10302

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1060 · function

```
webrtc::PeerConnectionIntegrationWrapper::ReceiveIceMessage::__anon19cd08a10302(RTCError r)
```

Лямбда AST · строки 1060–1060

```
1060 Захват лямбды — [&result]
1060 Записывает в result значение r
```

<a id="sym-2020955"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnSignalingChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1066 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnSignalingChange(webrtc::PeerConnectionInterface::SignalingState new_state)
```

AST · строки 1066–1070

```
1068 Вызывает EXPECT_EQ(pc()->signaling_state(), new_state)
1069 Вызывает peer_connection_signaling_state_history_.push_back(new_state)
```

<a id="sym-2020956"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnAddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1071 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnAddTrack(rtc::scoped_refptr<RtpReceiverInterface> receiver,const std::vector<rtc::scoped_refptr<MediaStreamInterface>> & streams)
```

AST · строки 1071–1082

```
1074 Если (receiver->media_type() == cricket::MEDIA_TYPE_VIDEO)
1075   Объявляет — rtc::scoped_refptr<VideoTrackInterface> video_track( static_cast<VideoTrackInterface*>(receiver->track().get()));
1077   Вызывает ASSERT_TRUE(fake_video_renderers_.find(video_track->id()) == fake_video_renderers_.end())
1079   Записывает в fake_video_renderers_[video_track->id()] значение std::make_unique<FakeVideoTrackRenderer>(video_track.get())
```

<a id="sym-2020957"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnRemoveTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1083 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnRemoveTrack(rtc::scoped_refptr<RtpReceiverInterface> receiver)
```

AST · строки 1083–1093

```
1085 Если (receiver->media_type() == cricket::MEDIA_TYPE_VIDEO)
1086   Объявляет — auto it = fake_video_renderers_.find(receiver->track()->id());
1087   Если (it != fake_video_renderers_.end())
1088     Вызывает fake_video_renderers_.erase(it)
1089   Иначе
1090     Операция — RTC_LOG(LS_ERROR) << "OnRemoveTrack called for non-active renderer"
```

<a id="sym-2020958"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnRenegotiationNeeded

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1094 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnRenegotiationNeeded()
```

AST · строки 1094–1094

```
1094 Пустое тело функции.
```

<a id="sym-2020959"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnIceConnectionChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1095 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnIceConnectionChange(webrtc::PeerConnectionInterface::IceConnectionState new_state)
```

AST · строки 1095–1099

```
1097 Вызывает EXPECT_EQ(pc()->ice_connection_state(), new_state)
1098 Вызывает ice_connection_state_history_.push_back(new_state)
```

<a id="sym-2020960"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnStandardizedIceConnectionChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1100 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnStandardizedIceConnectionChange(webrtc::PeerConnectionInterface::IceConnectionState new_state)
```

Передаёт управление standardized_ice_connection_state_history_.push_back с аргументами new_state. Сам вызов записан как отдельная инструкция.

AST · строки 1100–1103

```
1102 Вызывает standardized_ice_connection_state_history_.push_back(new_state)
```

<a id="sym-2020961"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnConnectionChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1104 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnConnectionChange(webrtc::PeerConnectionInterface::PeerConnectionState new_state)
```

Передаёт управление peer_connection_state_history_.push_back с аргументами new_state. Сам вызов записан как отдельная инструкция.

AST · строки 1104–1107

```
1106 Вызывает peer_connection_state_history_.push_back(new_state)
```

<a id="sym-2020962"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnIceGatheringChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1109 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnIceGatheringChange(webrtc::PeerConnectionInterface::IceGatheringState new_state)
```

AST · строки 1109–1113

```
1111 Вызывает EXPECT_EQ(pc()->ice_gathering_state(), new_state)
1112 Вызывает ice_gathering_state_history_.push_back(new_state)
```

<a id="sym-2020963"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnIceSelectedCandidatePairChanged

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1115 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnIceSelectedCandidatePairChanged(const cricket::CandidatePairChangeEvent & event)
```

Передаёт управление ice_candidate_pair_change_history_.push_back с аргументами event. Сам вызов записан как отдельная инструкция.

AST · строки 1115–1118

```
1117 Вызывает ice_candidate_pair_change_history_.push_back(event)
```

<a id="sym-2020964"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1120 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnIceCandidate(const webrtc::IceCandidateInterface * candidate)
```

AST · строки 1120–1149

```
1121 Операция — RTC_LOG(LS_INFO) << debug_name_ << ": OnIceCandidate"
1123 Если (remote_async_resolver_)
1124   Объявляет — const auto& local_candidate = candidate->candidate();
1125   Если (local_candidate.address().IsUnresolvedIP())
1126     Вызывает RTC_DCHECK(local_candidate.type() == cricket::LOCAL_PORT_TYPE)
1127     Объявляет — rtc::SocketAddress resolved_addr(local_candidate.address());
1128     Объявляет — const auto resolved_ip = mdns_responder_->GetMappedAddressForName( local_candidate.address().hostname());
1130     Вызывает RTC_DCHECK(!resolved_ip.IsNil())
1131     Вызывает resolved_addr.SetResolvedIP(resolved_ip)
1132     Вызывает EXPECT_CALL(*remote_async_resolver_, GetResolvedAddress(_, _)) .WillOnce(DoAll(SetArgPointee<1>(resolved_addr), Return(true)))
1134     Вызывает EXPECT_CALL(*remote_async_resolver_, Destroy(_))
1139 Вызывает EXPECT_GT(candidates_expected_, 1)
1140 Операция — candidates_expected_--
1141 Объявляет — std::string ice_sdp;
1142 Вызывает EXPECT_TRUE(candidate->ToString(&ice_sdp))
1143 Если (signaling_message_receiver_ == nullptr || !signal_ice_candidates_)
1145   Завершает вызов без значения
1147 Вызывает SendIceMessage(candidate->sdp_mid(), candidate->sdp_mline_index(), ice_sdp)
1148 Записывает в last_candidate_gathered_ значение candidate->candidate()
```

<a id="sym-2020965"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnIceCandidateError

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1150 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnIceCandidateError(const std::string & address,int port,const std::string & url,int error_code,const std::string & error_text)
```

AST · строки 1150–1157

```
1155 Записывает в error_event_ значение cricket::IceCandidateErrorEvent(address, port, url, error_code, error_text)
```

<a id="sym-2020966"></a>

## webrtc::PeerConnectionIntegrationWrapper::OnDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1158 · function

```
void webrtc::PeerConnectionIntegrationWrapper::OnDataChannel(rtc::scoped_refptr<DataChannelInterface> data_channel)
```

AST · строки 1158–1164

```
1160 Операция — RTC_LOG(LS_INFO) << debug_name_ << ": OnDataChannel"
1161 Вызывает data_channels_.push_back(data_channel)
1162 Вызывает data_observers_.push_back( std::make_unique<MockDataChannelObserver>(data_channel.get()))
```

<a id="sym-2020967"></a>

## webrtc::MockRtcEventLogOutput::~MockRtcEventLogOutput

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1243 · prototype

```
webrtc::MockRtcEventLogOutput::~MockRtcEventLogOutput()
```

Явное объявление · строки 1243–1243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020968"></a>

## webrtc::MediaExpectations::ExpectBidirectionalAudioAndVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1260 · function

```
void webrtc::MediaExpectations::ExpectBidirectionalAudioAndVideo()
```

AST · строки 1260–1263

```
1261 Вызывает ExpectBidirectionalAudio()
1262 Вызывает ExpectBidirectionalVideo()
```

<a id="sym-2020969"></a>

## webrtc::MediaExpectations::ExpectBidirectionalAudio

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1265 · function

```
void webrtc::MediaExpectations::ExpectBidirectionalAudio()
```

AST · строки 1265–1268

```
1266 Вызывает CallerExpectsSomeAudio()
1267 Вызывает CalleeExpectsSomeAudio()
```

<a id="sym-2020970"></a>

## webrtc::MediaExpectations::ExpectNoAudio

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1270 · function

```
void webrtc::MediaExpectations::ExpectNoAudio()
```

AST · строки 1270–1273

```
1271 Вызывает CallerExpectsNoAudio()
1272 Вызывает CalleeExpectsNoAudio()
```

<a id="sym-2020971"></a>

## webrtc::MediaExpectations::ExpectBidirectionalVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1275 · function

```
void webrtc::MediaExpectations::ExpectBidirectionalVideo()
```

AST · строки 1275–1278

```
1276 Вызывает CallerExpectsSomeVideo()
1277 Вызывает CalleeExpectsSomeVideo()
```

<a id="sym-2020972"></a>

## webrtc::MediaExpectations::ExpectNoVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1280 · function

```
void webrtc::MediaExpectations::ExpectNoVideo()
```

AST · строки 1280–1283

```
1281 Вызывает CallerExpectsNoVideo()
1282 Вызывает CalleeExpectsNoVideo()
```

<a id="sym-2020973"></a>

## webrtc::MediaExpectations::CallerExpectsSomeAudioAndVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1285 · function

```
void webrtc::MediaExpectations::CallerExpectsSomeAudioAndVideo()
```

AST · строки 1285–1288

```
1286 Вызывает CallerExpectsSomeAudio()
1287 Вызывает CallerExpectsSomeVideo()
```

<a id="sym-2020974"></a>

## webrtc::MediaExpectations::CalleeExpectsSomeAudioAndVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1290 · function

```
void webrtc::MediaExpectations::CalleeExpectsSomeAudioAndVideo()
```

AST · строки 1290–1293

```
1291 Вызывает CalleeExpectsSomeAudio()
1292 Вызывает CalleeExpectsSomeVideo()
```

<a id="sym-2020975"></a>

## webrtc::MediaExpectations::CallerExpectsSomeAudio

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1296 · function

```
void webrtc::MediaExpectations::CallerExpectsSomeAudio(int expected_audio_frames=kDefaultExpectedAudioFrameCount)
```

AST · строки 1296–1300

```
1298 Записывает в caller_audio_expectation_ значение kExpectSomeFrames
1299 Записывает в caller_audio_frames_expected_ значение expected_audio_frames
```

<a id="sym-2020976"></a>

## webrtc::MediaExpectations::CallerExpectsNoAudio

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1302 · function

```
void webrtc::MediaExpectations::CallerExpectsNoAudio()
```

AST · строки 1302–1305

```
1303 Записывает в caller_audio_expectation_ значение kExpectNoFrames
1304 Записывает в caller_audio_frames_expected_ значение 0
```

<a id="sym-2020977"></a>

## webrtc::MediaExpectations::CallerExpectsSomeVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1308 · function

```
void webrtc::MediaExpectations::CallerExpectsSomeVideo(int expected_video_frames=kDefaultExpectedVideoFrameCount)
```

AST · строки 1308–1312

```
1310 Записывает в caller_video_expectation_ значение kExpectSomeFrames
1311 Записывает в caller_video_frames_expected_ значение expected_video_frames
```

<a id="sym-2020978"></a>

## webrtc::MediaExpectations::CallerExpectsNoVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1314 · function

```
void webrtc::MediaExpectations::CallerExpectsNoVideo()
```

AST · строки 1314–1317

```
1315 Записывает в caller_video_expectation_ значение kExpectNoFrames
1316 Записывает в caller_video_frames_expected_ значение 0
```

<a id="sym-2020979"></a>

## webrtc::MediaExpectations::CalleeExpectsSomeAudio

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1320 · function

```
void webrtc::MediaExpectations::CalleeExpectsSomeAudio(int expected_audio_frames=kDefaultExpectedAudioFrameCount)
```

AST · строки 1320–1324

```
1322 Записывает в callee_audio_expectation_ значение kExpectSomeFrames
1323 Записывает в callee_audio_frames_expected_ значение expected_audio_frames
```

<a id="sym-2020980"></a>

## webrtc::MediaExpectations::CalleeExpectsNoAudio

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1326 · function

```
void webrtc::MediaExpectations::CalleeExpectsNoAudio()
```

AST · строки 1326–1329

```
1327 Записывает в callee_audio_expectation_ значение kExpectNoFrames
1328 Записывает в callee_audio_frames_expected_ значение 0
```

<a id="sym-2020981"></a>

## webrtc::MediaExpectations::CalleeExpectsSomeVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1332 · function

```
void webrtc::MediaExpectations::CalleeExpectsSomeVideo(int expected_video_frames=kDefaultExpectedVideoFrameCount)
```

AST · строки 1332–1336

```
1334 Записывает в callee_video_expectation_ значение kExpectSomeFrames
1335 Записывает в callee_video_frames_expected_ значение expected_video_frames
```

<a id="sym-2020982"></a>

## webrtc::MediaExpectations::CalleeExpectsNoVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1338 · function

```
void webrtc::MediaExpectations::CalleeExpectsNoVideo()
```

AST · строки 1338–1341

```
1339 Записывает в callee_video_expectation_ значение kExpectNoFrames
1340 Записывает в callee_video_frames_expected_ значение 0
```

<a id="sym-2020983"></a>

## webrtc::MockIceTransport::MockIceTransport

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1355 · function

```
webrtc::MockIceTransport::MockIceTransport(const std::string & name,int component)
```

AST · строки 1355–1359

```
1356 Инициализирует — : internal_(std::make_unique<cricket::FakeIceTransport>( name, component, nullptr /* network_thread */))
1359 Пустое тело функции.
```

<a id="sym-2020984"></a>

## webrtc::MockIceTransport::~MockIceTransport

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1360 · prototype

```
webrtc::MockIceTransport::~MockIceTransport()
```

Явное объявление · строки 1360–1360

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020985"></a>

## webrtc::MockIceTransport::internal

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1361 · function

```
cricket::IceTransportInternal * webrtc::MockIceTransport::internal()
```

Возвращает результат internal_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1361–1361

```
1361 Возвращает internal_.get()
```

<a id="sym-2020986"></a>

## webrtc::MockIceTransportFactory::~MockIceTransportFactory

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1369 · prototype

```
webrtc::MockIceTransportFactory::~MockIceTransportFactory()
```

Явное объявление · строки 1369–1369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2020987"></a>

## webrtc::MockIceTransportFactory::CreateIceTransport

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1370 · function

```
rtc::scoped_refptr<IceTransportInterface> webrtc::MockIceTransportFactory::CreateIceTransport(const std::string & transport_name,int component,IceTransportInit init)
```

AST · строки 1370–1376

```
1374 Вызывает RecordIceTransportCreated()
1375 Возвращает rtc::make_ref_counted<MockIceTransport>(transport_name, component)
```

<a id="sym-2020988"></a>

## webrtc::PeerConnectionIntegrationBaseTest::PeerConnectionIntegrationBaseTest

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1386 · function

```
webrtc::PeerConnectionIntegrationBaseTest::PeerConnectionIntegrationBaseTest(SdpSemantics sdp_semantics,absl::optional<std::string> field_trials=absl::nullopt)
```

AST · строки 1386–1402

```
1389 Инициализирует — : sdp_semantics_(sdp_semantics), ss_(new rtc::VirtualSocketServer()), fss_(new rtc::FirewallSocketServer(ss_.get())), network_thread_(new rtc::Thread(fss_.get())), worker_thread_(rtc::Thread::Create()), // TODO(bugs.webrtc.org/10335): Pass optional ScopedKeyValueConfig. field_trials_(new test::ScopedKeyValueConfig( field_trials.has_value() ? *field_trials : ""))
1397 Вызывает network_thread_->SetName("PCNetworkThread", this)
1398 Вызывает worker_thread_->SetName("PCWorkerThread", this)
1399 Вызывает RTC_CHECK(network_thread_->Start())
1400 Вызывает RTC_CHECK(worker_thread_->Start())
1401 Вызывает webrtc::metrics::Reset()
```

<a id="sym-2020989"></a>

## webrtc::PeerConnectionIntegrationBaseTest::~PeerConnectionIntegrationBaseTest

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1404 · function

```
webrtc::PeerConnectionIntegrationBaseTest::~PeerConnectionIntegrationBaseTest()
```

AST · строки 1404–1427

```
1410 Если (caller_)
1411   Вызывает caller_->set_signaling_message_receiver(nullptr)
1412   Вызывает caller_->pc()->Close()
1413   Операция — delete SetCallerPcWrapperAndReturnCurrent(nullptr)
1415 Если (callee_)
1416   Вызывает callee_->set_signaling_message_receiver(nullptr)
1417   Вызывает callee_->pc()->Close()
1418   Операция — delete SetCalleePcWrapperAndReturnCurrent(nullptr)
1423 Вызывает SendTask(network_thread(), [this] { turn_servers_.clear(); turn_customizers_.clear(); })
```

<a id="sym-2020990"></a>

## webrtc::PeerConnectionIntegrationBaseTest::~PeerConnectionIntegrationBaseTest::__anon19cd08a10402

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1423 · function

```
webrtc::PeerConnectionIntegrationBaseTest::~PeerConnectionIntegrationBaseTest::__anon19cd08a10402
```

Лямбда AST · строки 1423–1426

```
1423 Захват лямбды — [this]
1424 Вызывает turn_servers_.clear()
1425 Вызывает turn_customizers_.clear()
```

<a id="sym-2020991"></a>

## webrtc::PeerConnectionIntegrationBaseTest::SignalingStateStable

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1429 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::SignalingStateStable()
```

AST · строки 1429–1431

```
1430 Возвращает caller_->SignalingStateStable() && callee_->SignalingStateStable()
```

<a id="sym-2020992"></a>

## webrtc::PeerConnectionIntegrationBaseTest::DtlsConnected

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1433 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::DtlsConnected()
```

AST · строки 1433–1445

```
1437 Возвращает (callee()->ice_connection_state() == webrtc::PeerConnectionInterface::kIceConnectionConnected || callee()->ice_connection_state() == webrtc::PeerConnectionInterface::kIceConnectionCompleted) && (caller()->ice_connection_state() == webrtc::PeerConnectionInterface::kIceConnectionConnected || caller()->ice_connection_state() == webrtc::PeerConnectionInterface::kIceConnectionCompleted)
```

<a id="sym-2020993"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrapper

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1449 · function

```
std::unique_ptr<PeerConnectionIntegrationWrapper> webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrapper(const std::string & debug_name,const PeerConnectionFactory::Options * options,const RTCConfiguration * config,webrtc::PeerConnectionDependencies dependencies,std::unique_ptr<webrtc::FakeRtcEventLogFactory> event_log_factory,bool reset_encoder_factory,bool reset_decoder_factory,bool create_media_engine=true)
```

AST · строки 1449–1477

```
1458 Объявляет — RTCConfiguration modified_config;
1459 Если (config)
1460   Записывает в modified_config значение *config
1462 Записывает в modified_config.sdp_semantics значение sdp_semantics_
1463 Если (!dependencies.cert_generator)
1464   Записывает в dependencies.cert_generator значение std::make_unique<FakeRTCCertificateGenerator>()
1467 Объявляет — std::unique_ptr<PeerConnectionIntegrationWrapper> client( new PeerConnectionIntegrationWrapper(debug_name));
1470 Если (!client->Init(options, &modified_config, std::move(dependencies), fss_.get(), network_thread_.get(), worker_thread_.get(), std::move(event_log_factory), reset_encoder_factory, reset_decoder_factory, create_media_engine))
1474   Возвращает nullptr
1476 Возвращает client
```

<a id="sym-2020994"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrapperWithFakeRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1480 · function

```
std::unique_ptr<PeerConnectionIntegrationWrapper> webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrapperWithFakeRtcEventLog(const std::string & debug_name,const PeerConnectionFactory::Options * options,const RTCConfiguration * config,webrtc::PeerConnectionDependencies dependencies)
```

AST · строки 1480–1490

```
1485 Возвращает CreatePeerConnectionWrapper( debug_name, options, config, std::move(dependencies), std::make_unique<webrtc::FakeRtcEventLogFactory>(), /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false)
```

<a id="sym-2020995"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappers

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1492 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappers()
```

AST · строки 1492–1496

```
1493 Возвращает CreatePeerConnectionWrappersWithConfig( PeerConnectionInterface::RTCConfiguration(), PeerConnectionInterface::RTCConfiguration())
```

<a id="sym-2020996"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithSdpSemantics

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1498 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithSdpSemantics(SdpSemantics caller_semantics,SdpSemantics callee_semantics)
```

AST · строки 1498–1521

```
1506 Объявляет — SdpSemantics original_semantics = sdp_semantics_;
1507 Записывает в sdp_semantics_ значение caller_semantics
1508 Записывает в caller_ значение CreatePeerConnectionWrapper( "Caller", nullptr, nullptr, webrtc::PeerConnectionDependencies(nullptr), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false)
1513 Записывает в sdp_semantics_ значение callee_semantics
1514 Записывает в callee_ значение CreatePeerConnectionWrapper( "Callee", nullptr, nullptr, webrtc::PeerConnectionDependencies(nullptr), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false)
1519 Записывает в sdp_semantics_ значение original_semantics
1520 Возвращает caller_ && callee_
```

<a id="sym-2020997"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithConfig

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1523 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithConfig(const PeerConnectionInterface::RTCConfiguration & caller_config,const PeerConnectionInterface::RTCConfiguration & callee_config)
```

AST · строки 1523–1537

```
1526 Записывает в caller_ значение CreatePeerConnectionWrapper( "Caller", nullptr, &caller_config, webrtc::PeerConnectionDependencies(nullptr), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false)
1531 Записывает в callee_ значение CreatePeerConnectionWrapper( "Callee", nullptr, &callee_config, webrtc::PeerConnectionDependencies(nullptr), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false)
1536 Возвращает caller_ && callee_
```

<a id="sym-2020998"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithConfigAndDeps

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1539 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithConfigAndDeps(const PeerConnectionInterface::RTCConfiguration & caller_config,webrtc::PeerConnectionDependencies caller_dependencies,const PeerConnectionInterface::RTCConfiguration & callee_config,webrtc::PeerConnectionDependencies callee_dependencies)
```

AST · строки 1539–1555

```
1544 Записывает в caller_ значение CreatePeerConnectionWrapper("Caller", nullptr, &caller_config, std::move(caller_dependencies), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false)
1549 Записывает в callee_ значение CreatePeerConnectionWrapper("Callee", nullptr, &callee_config, std::move(callee_dependencies), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false)
1554 Возвращает caller_ && callee_
```

<a id="sym-2020999"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithOptions

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1557 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithOptions(const PeerConnectionFactory::Options & caller_options,const PeerConnectionFactory::Options & callee_options)
```

AST · строки 1557–1571

```
1560 Записывает в caller_ значение CreatePeerConnectionWrapper( "Caller", &caller_options, nullptr, webrtc::PeerConnectionDependencies(nullptr), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false)
1565 Записывает в callee_ значение CreatePeerConnectionWrapper( "Callee", &callee_options, nullptr, webrtc::PeerConnectionDependencies(nullptr), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false)
1570 Возвращает caller_ && callee_
```

<a id="sym-2021000"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithFakeRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1573 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithFakeRtcEventLog()
```

AST · строки 1573–1582

```
1574 Объявляет — PeerConnectionInterface::RTCConfiguration default_config;
1575 Записывает в caller_ значение CreatePeerConnectionWrapperWithFakeRtcEventLog( "Caller", nullptr, &default_config, webrtc::PeerConnectionDependencies(nullptr))
1578 Записывает в callee_ значение CreatePeerConnectionWrapperWithFakeRtcEventLog( "Callee", nullptr, &default_config, webrtc::PeerConnectionDependencies(nullptr))
1581 Возвращает caller_ && callee_
```

