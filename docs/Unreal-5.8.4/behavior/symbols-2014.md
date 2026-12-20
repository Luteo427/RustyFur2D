# Записи 2013001–2014000

[По модулям](README.md) · [Предыдущий том](symbols-2013.md) · [Следующий том](symbols-2015.md)

<a id="sym-2013001"></a>

## webrtc::PacketLossStats::ComputeLossCounts

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_loss_stats.h, строка 50 · prototype

```
void webrtc::PacketLossStats::ComputeLossCounts(int * out_single_loss_count,int * out_multiple_loss_event_count,int * out_multiple_loss_packet_count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013002"></a>

## webrtc::PacketLossStats::PruneBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_loss_stats.h, строка 53 · prototype

```
void webrtc::PacketLossStats::PruneBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013003"></a>

## webrtc::PacketSequencer::PacketSequencer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 30 · prototype

```
webrtc::PacketSequencer::PacketSequencer(uint32_t media_ssrc,absl::optional<uint32_t> rtx_ssrc,bool require_marker_before_media_padding,Clock * clock)
```

Комментарий исходника

```
If `require_marker_before_media_padding_` is true, padding packets on the
media ssrc is not allowed unless the last sequenced media packet had the
marker bit set (i.e. don't insert padding packets between the first and
last packets of a video frame).
Packets with unknown SSRCs will be ignored.
```

<a id="sym-2013004"></a>

## webrtc::PacketSequencer::Sequence

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 37 · prototype

```
void webrtc::PacketSequencer::Sequence(RtpPacketToSend & packet)
```

Комментарий исходника

```
Assigns sequence number, and in the case of non-RTX padding also timestamps
and payload type.
```

<a id="sym-2013005"></a>

## webrtc::PacketSequencer::set_media_sequence_number

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 39 · function

```
void webrtc::PacketSequencer::set_media_sequence_number(uint16_t sequence_number)
```

Выполняет присваивание media_sequence_number_ из sequence_number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–41

```
40 Записывает в media_sequence_number_ значение sequence_number
```

<a id="sym-2013006"></a>

## webrtc::PacketSequencer::set_rtx_sequence_number

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 42 · function

```
void webrtc::PacketSequencer::set_rtx_sequence_number(uint16_t sequence_number)
```

Выполняет присваивание rtx_sequence_number_ из sequence_number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–44

```
43 Записывает в rtx_sequence_number_ значение sequence_number
```

<a id="sym-2013007"></a>

## webrtc::PacketSequencer::SetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 46 · prototype

```
void webrtc::PacketSequencer::SetRtpState(const RtpState & state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013008"></a>

## webrtc::PacketSequencer::PopulateRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 47 · prototype

```
void webrtc::PacketSequencer::PopulateRtpState(RtpState & state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013009"></a>

## webrtc::PacketSequencer::media_sequence_number

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 49 · function

```
uint16_t webrtc::PacketSequencer::media_sequence_number() const
```

AST · строки 49–49

```
49 Возвращает media_sequence_number_
```

<a id="sym-2013010"></a>

## webrtc::PacketSequencer::rtx_sequence_number

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 50 · function

```
uint16_t webrtc::PacketSequencer::rtx_sequence_number() const
```

AST · строки 50–50

```
50 Возвращает rtx_sequence_number_
```

<a id="sym-2013011"></a>

## webrtc::PacketSequencer::CanSendPaddingOnMediaSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 54 · prototype

```
bool webrtc::PacketSequencer::CanSendPaddingOnMediaSsrc() const
```

Комментарий исходника

```
Checks whether it is allowed to send padding on the media SSRC at this
time, e.g. that we don't send padding in the middle of a video frame.
```

<a id="sym-2013012"></a>

## webrtc::PacketSequencer::UpdateLastPacketState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 57 · prototype

```
void webrtc::PacketSequencer::UpdateLastPacketState(const RtpPacketToSend & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013013"></a>

## webrtc::PacketSequencer::PopulatePaddingFields

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_sequencer.h, строка 58 · prototype

```
void webrtc::PacketSequencer::PopulatePaddingFields(RtpPacketToSend & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013014"></a>

## webrtc::StreamStatisticianImplInterface::~StreamStatisticianImplInterface

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 34 · prototype

```
webrtc::StreamStatisticianImplInterface::~StreamStatisticianImplInterface()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013015"></a>

## webrtc::StreamStatisticianImplInterface::MaybeAppendReportBlockAndReset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 35 · prototype

```
void webrtc::StreamStatisticianImplInterface::MaybeAppendReportBlockAndReset(std::vector<rtcp::ReportBlock> & report_blocks)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013016"></a>

## webrtc::StreamStatisticianImplInterface::SetMaxReorderingThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 37 · prototype

```
void webrtc::StreamStatisticianImplInterface::SetMaxReorderingThreshold(int max_reordering_threshold)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013017"></a>

## webrtc::StreamStatisticianImplInterface::EnableRetransmitDetection

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 38 · prototype

```
void webrtc::StreamStatisticianImplInterface::EnableRetransmitDetection(bool enable)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013018"></a>

## webrtc::StreamStatisticianImplInterface::UpdateCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 39 · prototype

```
void webrtc::StreamStatisticianImplInterface::UpdateCounters(const RtpPacketReceived & packet)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013019"></a>

## webrtc::StreamStatisticianImpl::StreamStatisticianImpl

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 45 · prototype

```
webrtc::StreamStatisticianImpl::StreamStatisticianImpl(uint32_t ssrc,Clock * clock,int max_reordering_threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013020"></a>

## webrtc::StreamStatisticianImpl::GetStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 51 · prototype

```
RtpReceiveStats webrtc::StreamStatisticianImpl::GetStats() const
```

Комментарий исходника

```
Implements StreamStatistician
```

<a id="sym-2013021"></a>

## webrtc::StreamStatisticianImpl::GetFractionLostInPercent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 52 · prototype

```
absl::optional<int> webrtc::StreamStatisticianImpl::GetFractionLostInPercent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013022"></a>

## webrtc::StreamStatisticianImpl::GetReceiveStreamDataCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 53 · prototype

```
StreamDataCounters webrtc::StreamStatisticianImpl::GetReceiveStreamDataCounters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013023"></a>

## webrtc::StreamStatisticianImpl::BitrateReceived

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 54 · prototype

```
uint32_t webrtc::StreamStatisticianImpl::BitrateReceived() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013024"></a>

## webrtc::StreamStatisticianImpl::MaybeAppendReportBlockAndReset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 57 · prototype

```
void webrtc::StreamStatisticianImpl::MaybeAppendReportBlockAndReset(std::vector<rtcp::ReportBlock> & report_blocks)
```

Комментарий исходника

```
Implements StreamStatisticianImplInterface
```

<a id="sym-2013025"></a>

## webrtc::StreamStatisticianImpl::SetMaxReorderingThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 59 · prototype

```
void webrtc::StreamStatisticianImpl::SetMaxReorderingThreshold(int max_reordering_threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013026"></a>

## webrtc::StreamStatisticianImpl::EnableRetransmitDetection

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 60 · prototype

```
void webrtc::StreamStatisticianImpl::EnableRetransmitDetection(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013027"></a>

## webrtc::StreamStatisticianImpl::UpdateCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 62 · prototype

```
void webrtc::StreamStatisticianImpl::UpdateCounters(const RtpPacketReceived & packet)
```

Комментарий исходника

```
Updates StreamStatistician for incoming packets.
```

<a id="sym-2013028"></a>

## webrtc::StreamStatisticianImpl::IsRetransmitOfOldPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 65 · prototype

```
bool webrtc::StreamStatisticianImpl::IsRetransmitOfOldPacket(const RtpPacketReceived & packet,int64_t now_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013029"></a>

## webrtc::StreamStatisticianImpl::UpdateJitter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 67 · prototype

```
void webrtc::StreamStatisticianImpl::UpdateJitter(const RtpPacketReceived & packet,int64_t receive_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013030"></a>

## webrtc::StreamStatisticianImpl::ReviseFrequencyAndJitter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 68 · prototype

```
void webrtc::StreamStatisticianImpl::ReviseFrequencyAndJitter(int payload_type_frequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013031"></a>

## webrtc::StreamStatisticianImpl::UpdateOutOfOrder

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 71 · prototype

```
bool webrtc::StreamStatisticianImpl::UpdateOutOfOrder(const RtpPacketReceived & packet,int64_t sequence_number,int64_t now_ms)
```

Комментарий исходника

```
Updates StreamStatistician for out of order packets.
Returns true if packet considered to be out of order.
```

<a id="sym-2013032"></a>

## webrtc::StreamStatisticianImpl::ReceivedRtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 75 · function

```
bool webrtc::StreamStatisticianImpl::ReceivedRtpPacket() const
```

Результат определяет оператор >= для левого операнда received_seq_first_ и правого операнда 0.

AST · строки 75–75

```
75 Возвращает received_seq_first_ >= 0
```

<a id="sym-2013033"></a>

## webrtc::StreamStatisticianLocked::StreamStatisticianLocked

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 120 · function

```
webrtc::StreamStatisticianLocked::StreamStatisticianLocked(uint32_t ssrc,Clock * clock,int max_reordering_threshold)
```

AST · строки 120–123

```
123 Инициализирует — : impl_(ssrc, clock, max_reordering_threshold)
123 Пустое тело функции.
```

<a id="sym-2013034"></a>

## webrtc::StreamStatisticianLocked::~StreamStatisticianLocked

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 124 · prototype

```
webrtc::StreamStatisticianLocked::~StreamStatisticianLocked()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013035"></a>

## webrtc::StreamStatisticianLocked::GetStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 126 · function

```
RtpReceiveStats webrtc::StreamStatisticianLocked::GetStats() const
```

AST · строки 126–129

```
127 Объявляет — MutexLock lock(&stream_lock_);
128 Возвращает impl_.GetStats()
```

<a id="sym-2013036"></a>

## webrtc::StreamStatisticianLocked::GetFractionLostInPercent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 130 · function

```
absl::optional<int> webrtc::StreamStatisticianLocked::GetFractionLostInPercent() const
```

AST · строки 130–133

```
131 Объявляет — MutexLock lock(&stream_lock_);
132 Возвращает impl_.GetFractionLostInPercent()
```

<a id="sym-2013037"></a>

## webrtc::StreamStatisticianLocked::GetReceiveStreamDataCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 134 · function

```
StreamDataCounters webrtc::StreamStatisticianLocked::GetReceiveStreamDataCounters() const
```

AST · строки 134–137

```
135 Объявляет — MutexLock lock(&stream_lock_);
136 Возвращает impl_.GetReceiveStreamDataCounters()
```

<a id="sym-2013038"></a>

## webrtc::StreamStatisticianLocked::BitrateReceived

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 138 · function

```
uint32_t webrtc::StreamStatisticianLocked::BitrateReceived() const
```

AST · строки 138–141

```
139 Объявляет — MutexLock lock(&stream_lock_);
140 Возвращает impl_.BitrateReceived()
```

<a id="sym-2013039"></a>

## webrtc::StreamStatisticianLocked::MaybeAppendReportBlockAndReset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 142 · function

```
void webrtc::StreamStatisticianLocked::MaybeAppendReportBlockAndReset(std::vector<rtcp::ReportBlock> & report_blocks)
```

AST · строки 142–146

```
144 Объявляет — MutexLock lock(&stream_lock_);
145 Вызывает impl_.MaybeAppendReportBlockAndReset(report_blocks)
```

<a id="sym-2013040"></a>

## webrtc::StreamStatisticianLocked::SetMaxReorderingThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 147 · function

```
void webrtc::StreamStatisticianLocked::SetMaxReorderingThreshold(int max_reordering_threshold)
```

AST · строки 147–150

```
148 Объявляет — MutexLock lock(&stream_lock_);
149 Возвращает impl_.SetMaxReorderingThreshold(max_reordering_threshold)
```

<a id="sym-2013041"></a>

## webrtc::StreamStatisticianLocked::EnableRetransmitDetection

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 151 · function

```
void webrtc::StreamStatisticianLocked::EnableRetransmitDetection(bool enable)
```

AST · строки 151–154

```
152 Объявляет — MutexLock lock(&stream_lock_);
153 Возвращает impl_.EnableRetransmitDetection(enable)
```

<a id="sym-2013042"></a>

## webrtc::StreamStatisticianLocked::UpdateCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 155 · function

```
void webrtc::StreamStatisticianLocked::UpdateCounters(const RtpPacketReceived & packet)
```

AST · строки 155–158

```
156 Объявляет — MutexLock lock(&stream_lock_);
157 Возвращает impl_.UpdateCounters(packet)
```

<a id="sym-2013043"></a>

## webrtc::ReceiveStatisticsImpl::ReceiveStatisticsImpl

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 168 · prototype

```
webrtc::ReceiveStatisticsImpl::ReceiveStatisticsImpl(Clock * clock,std::function<std::unique_ptr<StreamStatisticianImplInterface> (uint32_t ssrc,Clock * clock,int max_reordering_threshold)> stream_statistician_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013044"></a>

## webrtc::ReceiveStatisticsImpl::~ReceiveStatisticsImpl

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 174 · prototype

```
webrtc::ReceiveStatisticsImpl::~ReceiveStatisticsImpl()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013045"></a>

## webrtc::ReceiveStatisticsImpl::RtcpReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 177 · prototype

```
std::vector<rtcp::ReportBlock> webrtc::ReceiveStatisticsImpl::RtcpReportBlocks(size_t max_blocks)
```

Комментарий исходника

```
Implements ReceiveStatisticsProvider.
```

<a id="sym-2013046"></a>

## webrtc::ReceiveStatisticsImpl::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 180 · prototype

```
void webrtc::ReceiveStatisticsImpl::OnRtpPacket(const RtpPacketReceived & packet)
```

Комментарий исходника

```
Implements RtpPacketSinkInterface
```

<a id="sym-2013047"></a>

## webrtc::ReceiveStatisticsImpl::GetStatistician

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 183 · prototype

```
StreamStatistician * webrtc::ReceiveStatisticsImpl::GetStatistician(uint32_t ssrc) const
```

Комментарий исходника

```
Implements ReceiveStatistics.
```

<a id="sym-2013048"></a>

## webrtc::ReceiveStatisticsImpl::SetMaxReorderingThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 184 · prototype

```
void webrtc::ReceiveStatisticsImpl::SetMaxReorderingThreshold(int max_reordering_threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013049"></a>

## webrtc::ReceiveStatisticsImpl::SetMaxReorderingThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 185 · prototype

```
void webrtc::ReceiveStatisticsImpl::SetMaxReorderingThreshold(uint32_t ssrc,int max_reordering_threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013050"></a>

## webrtc::ReceiveStatisticsImpl::EnableRetransmitDetection

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 187 · prototype

```
void webrtc::ReceiveStatisticsImpl::EnableRetransmitDetection(uint32_t ssrc,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013051"></a>

## webrtc::ReceiveStatisticsImpl::GetOrCreateStatistician

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 190 · prototype

```
StreamStatisticianImplInterface * webrtc::ReceiveStatisticsImpl::GetOrCreateStatistician(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013052"></a>

## webrtc::ReceiveStatisticsLocked::ReceiveStatisticsLocked

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 210 · function

```
webrtc::ReceiveStatisticsLocked::ReceiveStatisticsLocked(Clock * clock,std::function<std::unique_ptr<StreamStatisticianImplInterface> (uint32_t ssrc,Clock * clock,int max_reordering_threshold)> stream_statitician_factory)
```

AST · строки 210–216

```
216 Инициализирует — : impl_(clock, std::move(stream_statitician_factory))
216 Пустое тело функции.
```

<a id="sym-2013053"></a>

## webrtc::ReceiveStatisticsLocked::~ReceiveStatisticsLocked

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 217 · prototype

```
webrtc::ReceiveStatisticsLocked::~ReceiveStatisticsLocked()
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013054"></a>

## webrtc::ReceiveStatisticsLocked::RtcpReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 218 · function

```
std::vector<rtcp::ReportBlock> webrtc::ReceiveStatisticsLocked::RtcpReportBlocks(size_t max_blocks)
```

AST · строки 218–221

```
219 Объявляет — MutexLock lock(&receive_statistics_lock_);
220 Возвращает impl_.RtcpReportBlocks(max_blocks)
```

<a id="sym-2013055"></a>

## webrtc::ReceiveStatisticsLocked::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 222 · function

```
void webrtc::ReceiveStatisticsLocked::OnRtpPacket(const RtpPacketReceived & packet)
```

AST · строки 222–225

```
223 Объявляет — MutexLock lock(&receive_statistics_lock_);
224 Возвращает impl_.OnRtpPacket(packet)
```

<a id="sym-2013056"></a>

## webrtc::ReceiveStatisticsLocked::GetStatistician

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 226 · function

```
StreamStatistician * webrtc::ReceiveStatisticsLocked::GetStatistician(uint32_t ssrc) const
```

AST · строки 226–229

```
227 Объявляет — MutexLock lock(&receive_statistics_lock_);
228 Возвращает impl_.GetStatistician(ssrc)
```

<a id="sym-2013057"></a>

## webrtc::ReceiveStatisticsLocked::SetMaxReorderingThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 230 · function

```
void webrtc::ReceiveStatisticsLocked::SetMaxReorderingThreshold(int max_reordering_threshold)
```

AST · строки 230–233

```
231 Объявляет — MutexLock lock(&receive_statistics_lock_);
232 Возвращает impl_.SetMaxReorderingThreshold(max_reordering_threshold)
```

<a id="sym-2013058"></a>

## webrtc::ReceiveStatisticsLocked::SetMaxReorderingThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 234 · function

```
void webrtc::ReceiveStatisticsLocked::SetMaxReorderingThreshold(uint32_t ssrc,int max_reordering_threshold)
```

AST · строки 234–238

```
236 Объявляет — MutexLock lock(&receive_statistics_lock_);
237 Возвращает impl_.SetMaxReorderingThreshold(ssrc, max_reordering_threshold)
```

<a id="sym-2013059"></a>

## webrtc::ReceiveStatisticsLocked::EnableRetransmitDetection

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/receive_statistics_impl.h, строка 239 · function

```
void webrtc::ReceiveStatisticsLocked::EnableRetransmitDetection(uint32_t ssrc,bool enable)
```

AST · строки 239–242

```
240 Объявляет — MutexLock lock(&receive_statistics_lock_);
241 Возвращает impl_.EnableRetransmitDetection(ssrc, enable)
```

<a id="sym-2013060"></a>

## webrtc::RtcpNackStats::RtcpNackStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_nack_stats.h, строка 20 · prototype

```
webrtc::RtcpNackStats::RtcpNackStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013061"></a>

## webrtc::RtcpNackStats::ReportRequest

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_nack_stats.h, строка 25 · prototype

```
void webrtc::RtcpNackStats::ReportRequest(uint16_t sequence_number)
```

Комментарий исходника

```
Updates stats with requested sequence number.
This function should be called for each NACK request to calculate the
number of unique NACKed RTP packets.
```

<a id="sym-2013062"></a>

## webrtc::RtcpNackStats::requests

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_nack_stats.h, строка 28 · function

```
uint32_t webrtc::RtcpNackStats::requests() const
```

AST · строки 28–28

```
28 Возвращает requests_
```

<a id="sym-2013063"></a>

## webrtc::RtcpNackStats::unique_requests

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_nack_stats.h, строка 31 · function

```
uint32_t webrtc::RtcpNackStats::unique_requests() const
```

AST · строки 31–31

```
31 Возвращает unique_requests_
```

<a id="sym-2013064"></a>

## webrtc::rtcp::RtcpPacket::~RtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 59 · prototype

```
webrtc::rtcp::RtcpPacket::~RtcpPacket()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013065"></a>

## webrtc::rtcp::RtcpPacket::SetSenderSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 61 · function

```
void webrtc::rtcp::RtcpPacket::SetSenderSsrc(uint32_t ssrc)
```

Выполняет присваивание sender_ssrc_ из ssrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в sender_ssrc_ значение ssrc
```

<a id="sym-2013066"></a>

## webrtc::rtcp::RtcpPacket::sender_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 62 · function

```
uint32_t webrtc::rtcp::RtcpPacket::sender_ssrc() const
```

AST · строки 62–62

```
62 Возвращает sender_ssrc_
```

<a id="sym-2013067"></a>

## webrtc::rtcp::RtcpPacket::Build

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 66 · prototype

```
rtc::Buffer webrtc::rtcp::RtcpPacket::Build() const
```

Комментарий исходника

```
Convenience method mostly used for test. Creates packet without
fragmentation using BlockLength() to allocate big enough buffer.
```

<a id="sym-2013068"></a>

## webrtc::rtcp::RtcpPacket::Build

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 69 · prototype

```
bool webrtc::rtcp::RtcpPacket::Build(size_t max_length,PacketReadyCallback callback) const
```

Комментарий исходника

```
Returns true if call to Create succeeded.
```

<a id="sym-2013069"></a>

## webrtc::rtcp::RtcpPacket::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 72 · prototype

```
size_t webrtc::rtcp::RtcpPacket::BlockLength() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013070"></a>

## webrtc::rtcp::RtcpPacket::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 77 · prototype

```
bool webrtc::rtcp::RtcpPacket::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013071"></a>

## webrtc::rtcp::RtcpPacket::RtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 85 · function

```
webrtc::rtcp::RtcpPacket::RtcpPacket()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-2013072"></a>

## webrtc::rtcp::RtcpPacket::CreateHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 87 · prototype

```
void webrtc::rtcp::RtcpPacket::CreateHeader(size_t count_or_format,uint8_t packet_type,size_t block_length,uint8_t * buffer,size_t * pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013073"></a>

## webrtc::rtcp::RtcpPacket::CreateHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 93 · prototype

```
void webrtc::rtcp::RtcpPacket::CreateHeader(size_t count_or_format,uint8_t packet_type,size_t block_length,bool padding,uint8_t * buffer,size_t * pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013074"></a>

## webrtc::rtcp::RtcpPacket::OnBufferFull

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 100 · prototype

```
bool webrtc::rtcp::RtcpPacket::OnBufferFull(uint8_t * packet,size_t * index,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013075"></a>

## webrtc::rtcp::RtcpPacket::HeaderLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet.h, строка 104 · prototype

```
size_t webrtc::rtcp::RtcpPacket::HeaderLength() const
```

Комментарий исходника

```
Size of the rtcp packet as written in header.
```

<a id="sym-2013076"></a>

## webrtc::rtcp::App::App

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 27 · prototype

```
webrtc::rtcp::App::App()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013077"></a>

## webrtc::rtcp::App::App

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 28 · prototype

```
webrtc::rtcp::App::App(App &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013078"></a>

## webrtc::rtcp::App::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 32 · prototype

```
bool webrtc::rtcp::App::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013079"></a>

## webrtc::rtcp::App::SetSubType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 34 · prototype

```
void webrtc::rtcp::App::SetSubType(uint8_t subtype)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013080"></a>

## webrtc::rtcp::App::SetName

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 35 · function

```
void webrtc::rtcp::App::SetName(uint32_t name)
```

Выполняет присваивание name_ из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в name_ значение name
```

<a id="sym-2013081"></a>

## webrtc::rtcp::App::SetData

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 36 · prototype

```
void webrtc::rtcp::App::SetData(const uint8_t * data,size_t data_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013082"></a>

## webrtc::rtcp::App::sub_type

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 38 · function

```
uint8_t webrtc::rtcp::App::sub_type() const
```

AST · строки 38–38

```
38 Возвращает sub_type_
```

<a id="sym-2013083"></a>

## webrtc::rtcp::App::name

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 39 · function

```
uint32_t webrtc::rtcp::App::name() const
```

AST · строки 39–39

```
39 Возвращает name_
```

<a id="sym-2013084"></a>

## webrtc::rtcp::App::data_size

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 40 · function

```
size_t webrtc::rtcp::App::data_size() const
```

Возвращает результат data_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает data_.size()
```

<a id="sym-2013085"></a>

## webrtc::rtcp::App::data

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 41 · function

```
const uint8_t * webrtc::rtcp::App::data() const
```

Возвращает результат data_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает data_.data()
```

<a id="sym-2013086"></a>

## webrtc::rtcp::App::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 43 · prototype

```
size_t webrtc::rtcp::App::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013087"></a>

## webrtc::rtcp::App::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 45 · prototype

```
bool webrtc::rtcp::App::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013088"></a>

## webrtc::rtcp::App::NameToInt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/app.h, строка 50 · function

```
uint32_t webrtc::rtcp::App::NameToInt(const char name[5])
```

AST · строки 50–54

```
51 Возвращает static_cast<uint32_t>(name[0]) << 24 | static_cast<uint32_t>(name[1]) << 16 | static_cast<uint32_t>(name[2]) << 8 | static_cast<uint32_t>(name[3])
```

<a id="sym-2013089"></a>

## webrtc::rtcp::Bye::Bye

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/bye.h, строка 29 · prototype

```
webrtc::rtcp::Bye::Bye()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013090"></a>

## webrtc::rtcp::Bye::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/bye.h, строка 33 · prototype

```
bool webrtc::rtcp::Bye::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013091"></a>

## webrtc::rtcp::Bye::SetCsrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/bye.h, строка 35 · prototype

```
bool webrtc::rtcp::Bye::SetCsrcs(std::vector<uint32_t> csrcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013092"></a>

## webrtc::rtcp::Bye::SetReason

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/bye.h, строка 36 · prototype

```
void webrtc::rtcp::Bye::SetReason(absl::string_view reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013093"></a>

## webrtc::rtcp::Bye::csrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/bye.h, строка 38 · function

```
const std::vector<uint32_t> & webrtc::rtcp::Bye::csrcs() const
```

Границы Ctags · строки 38–38

```
38 Возвращает csrcs_
```

<a id="sym-2013094"></a>

## webrtc::rtcp::Bye::reason

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/bye.h, строка 39 · function

```
const std::string & webrtc::rtcp::Bye::reason() const
```

Границы Ctags · строки 39–39

```
39 Возвращает reason_
```

<a id="sym-2013095"></a>

## webrtc::rtcp::Bye::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/bye.h, строка 41 · prototype

```
size_t webrtc::rtcp::Bye::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013096"></a>

## webrtc::rtcp::Bye::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/bye.h, строка 43 · prototype

```
bool webrtc::rtcp::Bye::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013097"></a>

## webrtc::rtcp::CommonHeader::CommonHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 22 · function

```
webrtc::rtcp::CommonHeader::CommonHeader()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-2013098"></a>

## webrtc::rtcp::CommonHeader::CommonHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 23 · prototype

```
webrtc::rtcp::CommonHeader::CommonHeader(const CommonHeader &)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013099"></a>

## webrtc::rtcp::CommonHeader::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 24 · prototype

```
CommonHeader & webrtc::rtcp::CommonHeader::operator =(const CommonHeader &)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2013100"></a>

## webrtc::rtcp::CommonHeader::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 26 · prototype

```
bool webrtc::rtcp::CommonHeader::Parse(const uint8_t * buffer,size_t size_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013101"></a>

## webrtc::rtcp::CommonHeader::type

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 28 · function

```
uint8_t webrtc::rtcp::CommonHeader::type() const
```

AST · строки 28–28

```
28 Возвращает packet_type_
```

<a id="sym-2013102"></a>

## webrtc::rtcp::CommonHeader::fmt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 31 · function

```
uint8_t webrtc::rtcp::CommonHeader::fmt() const
```

AST · строки 31–31

```
31 Возвращает count_or_format_
```

<a id="sym-2013103"></a>

## webrtc::rtcp::CommonHeader::count

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 32 · function

```
uint8_t webrtc::rtcp::CommonHeader::count() const
```

AST · строки 32–32

```
32 Возвращает count_or_format_
```

<a id="sym-2013104"></a>

## webrtc::rtcp::CommonHeader::payload_size_bytes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 33 · function

```
size_t webrtc::rtcp::CommonHeader::payload_size_bytes() const
```

AST · строки 33–33

```
33 Возвращает payload_size_
```

<a id="sym-2013105"></a>

## webrtc::rtcp::CommonHeader::payload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 34 · function

```
const uint8_t * webrtc::rtcp::CommonHeader::payload() const
```

AST · строки 34–34

```
34 Возвращает payload_
```

<a id="sym-2013106"></a>

## webrtc::rtcp::CommonHeader::packet_size

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 35 · function

```
size_t webrtc::rtcp::CommonHeader::packet_size() const
```

AST · строки 35–37

```
36 Возвращает kHeaderSizeBytes + payload_size_ + padding_size_
```

<a id="sym-2013107"></a>

## webrtc::rtcp::CommonHeader::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/common_header.h, строка 39 · function

```
const uint8_t * webrtc::rtcp::CommonHeader::NextPacket() const
```

AST · строки 39–41

```
40 Возвращает payload_ + payload_size_ + padding_size_
```

<a id="sym-2013108"></a>

## webrtc::rtcp::CompoundPacket::CompoundPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/compound_packet.h, строка 25 · prototype

```
webrtc::rtcp::CompoundPacket::CompoundPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013109"></a>

## webrtc::rtcp::CompoundPacket::CompoundPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/compound_packet.h, строка 28 · prototype

```
webrtc::rtcp::CompoundPacket::CompoundPacket(const CompoundPacket &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013110"></a>

## webrtc::rtcp::CompoundPacket::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/compound_packet.h, строка 29 · prototype

```
CompoundPacket & webrtc::rtcp::CompoundPacket::operator =(const CompoundPacket &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013111"></a>

## webrtc::rtcp::CompoundPacket::Append

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/compound_packet.h, строка 31 · prototype

```
void webrtc::rtcp::CompoundPacket::Append(std::unique_ptr<RtcpPacket> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013112"></a>

## webrtc::rtcp::CompoundPacket::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/compound_packet.h, строка 34 · prototype

```
size_t webrtc::rtcp::CompoundPacket::BlockLength() const
```

Комментарий исходника

```
Size of this packet in bytes (i.e. total size of nested packets).
```

<a id="sym-2013113"></a>

## webrtc::rtcp::CompoundPacket::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/compound_packet.h, строка 36 · prototype

```
bool webrtc::rtcp::CompoundPacket::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Комментарий исходника

```
Returns true if all calls to Create succeeded.
```

<a id="sym-2013114"></a>

## webrtc::rtcp::ReceiveTimeInfo::ReceiveTimeInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 24 · function

```
webrtc::rtcp::ReceiveTimeInfo::ReceiveTimeInfo()
```

AST · строки 24–24

```
24 Инициализирует — : ssrc(0), last_rr(0), delay_since_last_rr(0)
24 Пустое тело функции.
```

<a id="sym-2013115"></a>

## webrtc::rtcp::ReceiveTimeInfo::ReceiveTimeInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 25 · function

```
webrtc::rtcp::ReceiveTimeInfo::ReceiveTimeInfo(uint32_t ssrc,uint32_t last_rr,uint32_t delay)
```

AST · строки 25–26

```
26 Инициализирует — : ssrc(ssrc), last_rr(last_rr), delay_since_last_rr(delay)
26 Пустое тело функции.
```

<a id="sym-2013116"></a>

## webrtc::rtcp::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 33 · function

```
bool webrtc::rtcp::operator ==(const ReceiveTimeInfo & lhs,const ReceiveTimeInfo & rhs)
```

AST · строки 33–36

```
34 Возвращает lhs.ssrc == rhs.ssrc && lhs.last_rr == rhs.last_rr && lhs.delay_since_last_rr == rhs.delay_since_last_rr
```

<a id="sym-2013117"></a>

## webrtc::rtcp::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 38 · function

```
bool webrtc::rtcp::operator !=(const ReceiveTimeInfo & lhs,const ReceiveTimeInfo & rhs)
```

AST · строки 38–40

```
39 Возвращает !(lhs == rhs)
```

<a id="sym-2013118"></a>

## webrtc::rtcp::Dlrr::Dlrr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 47 · prototype

```
webrtc::rtcp::Dlrr::Dlrr()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013119"></a>

## webrtc::rtcp::Dlrr::Dlrr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 48 · prototype

```
webrtc::rtcp::Dlrr::Dlrr(const Dlrr & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013120"></a>

## webrtc::rtcp::Dlrr::~Dlrr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 49 · prototype

```
webrtc::rtcp::Dlrr::~Dlrr()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013121"></a>

## webrtc::rtcp::Dlrr::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 51 · prototype

```
Dlrr & webrtc::rtcp::Dlrr::operator =(const Dlrr & other)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2013122"></a>

## webrtc::rtcp::Dlrr::operator bool

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 54 · function

```
webrtc::rtcp::Dlrr::operator bool() const
```

Границы Ctags · строки 54–54

```
54 Возвращает !sub_blocks_.empty()
```

<a id="sym-2013123"></a>

## webrtc::rtcp::Dlrr::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 58 · prototype

```
bool webrtc::rtcp::Dlrr::Parse(const uint8_t * buffer,uint16_t block_length_32bits)
```

Комментарий исходника

```
Second parameter is value read from block header,
i.e. size of block in 32bits excluding block header itself.
```

<a id="sym-2013124"></a>

## webrtc::rtcp::Dlrr::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 60 · prototype

```
size_t webrtc::rtcp::Dlrr::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013125"></a>

## webrtc::rtcp::Dlrr::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 63 · prototype

```
void webrtc::rtcp::Dlrr::Create(uint8_t * buffer) const
```

Комментарий исходника

```
Fills buffer with the Dlrr.
Consumes BlockLength() bytes.
```

<a id="sym-2013126"></a>

## webrtc::rtcp::Dlrr::ClearItems

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 65 · function

```
void webrtc::rtcp::Dlrr::ClearItems()
```

Передаёт управление sub_blocks_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает sub_blocks_.clear()
```

<a id="sym-2013127"></a>

## webrtc::rtcp::Dlrr::AddDlrrItem

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 66 · function

```
void webrtc::rtcp::Dlrr::AddDlrrItem(const ReceiveTimeInfo & time_info)
```

Передаёт управление sub_blocks_.push_back с аргументами time_info. Сам вызов записан как отдельная инструкция.

AST · строки 66–68

```
67 Вызывает sub_blocks_.push_back(time_info)
```

<a id="sym-2013128"></a>

## webrtc::rtcp::Dlrr::sub_blocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/dlrr.h, строка 70 · function

```
const std::vector<ReceiveTimeInfo> & webrtc::rtcp::Dlrr::sub_blocks() const
```

Границы Ctags · строки 70–70

```
70 Возвращает sub_blocks_
```

<a id="sym-2013129"></a>

## webrtc::rtcp::ExtendedReports::ExtendedReports

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 32 · prototype

```
webrtc::rtcp::ExtendedReports::ExtendedReports()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013130"></a>

## webrtc::rtcp::ExtendedReports::ExtendedReports

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 33 · prototype

```
webrtc::rtcp::ExtendedReports::ExtendedReports(const ExtendedReports & xr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013131"></a>

## webrtc::rtcp::ExtendedReports::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 37 · prototype

```
bool webrtc::rtcp::ExtendedReports::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013132"></a>

## webrtc::rtcp::ExtendedReports::SetRrtr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 39 · prototype

```
void webrtc::rtcp::ExtendedReports::SetRrtr(const Rrtr & rrtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013133"></a>

## webrtc::rtcp::ExtendedReports::AddDlrrItem

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 40 · prototype

```
bool webrtc::rtcp::ExtendedReports::AddDlrrItem(const ReceiveTimeInfo & time_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013134"></a>

## webrtc::rtcp::ExtendedReports::SetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 41 · prototype

```
void webrtc::rtcp::ExtendedReports::SetTargetBitrate(const TargetBitrate & target_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013135"></a>

## webrtc::rtcp::ExtendedReports::rrtr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 43 · function

```
const absl::optional<Rrtr> & webrtc::rtcp::ExtendedReports::rrtr() const
```

Границы Ctags · строки 43–43

```
43 Возвращает rrtr_block_
```

<a id="sym-2013136"></a>

## webrtc::rtcp::ExtendedReports::dlrr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 44 · function

```
const Dlrr & webrtc::rtcp::ExtendedReports::dlrr() const
```

Границы Ctags · строки 44–44

```
44 Возвращает dlrr_block_
```

<a id="sym-2013137"></a>

## webrtc::rtcp::ExtendedReports::target_bitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 45 · function

```
const absl::optional<TargetBitrate> & webrtc::rtcp::ExtendedReports::target_bitrate() const
```

Границы Ctags · строки 45–47

```
46 Возвращает target_bitrate_
```

<a id="sym-2013138"></a>

## webrtc::rtcp::ExtendedReports::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 49 · prototype

```
size_t webrtc::rtcp::ExtendedReports::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013139"></a>

## webrtc::rtcp::ExtendedReports::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 51 · prototype

```
bool webrtc::rtcp::ExtendedReports::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013140"></a>

## webrtc::rtcp::ExtendedReports::RrtrLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 59 · function

```
size_t webrtc::rtcp::ExtendedReports::RrtrLength() const
```

Выбирает возвращаемое выражение по условию rrtr_block_. При истинном условии вычисляется Rrtr::kLength, при ложном — 0.

AST · строки 59–59

```
59 Возвращает rrtr_block_ ? Rrtr::kLength : 0
```

<a id="sym-2013141"></a>

## webrtc::rtcp::ExtendedReports::DlrrLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 60 · function

```
size_t webrtc::rtcp::ExtendedReports::DlrrLength() const
```

Возвращает результат dlrr_block_.BlockLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает dlrr_block_.BlockLength()
```

<a id="sym-2013142"></a>

## webrtc::rtcp::ExtendedReports::TargetBitrateLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 61 · prototype

```
size_t webrtc::rtcp::ExtendedReports::TargetBitrateLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013143"></a>

## webrtc::rtcp::ExtendedReports::ParseRrtrBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 63 · prototype

```
void webrtc::rtcp::ExtendedReports::ParseRrtrBlock(const uint8_t * block,uint16_t block_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013144"></a>

## webrtc::rtcp::ExtendedReports::ParseDlrrBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 64 · prototype

```
void webrtc::rtcp::ExtendedReports::ParseDlrrBlock(const uint8_t * block,uint16_t block_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013145"></a>

## webrtc::rtcp::ExtendedReports::ParseTargetBitrateBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/extended_reports.h, строка 65 · prototype

```
void webrtc::rtcp::ExtendedReports::ParseTargetBitrateBlock(const uint8_t * block,uint16_t block_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013146"></a>

## webrtc::rtcp::Fir::Request::Request

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 26 · function

```
webrtc::rtcp::Fir::Request::Request()
```

AST · строки 26–26

```
26 Инициализирует — : ssrc(0), seq_nr(0)
26 Пустое тело функции.
```

<a id="sym-2013147"></a>

## webrtc::rtcp::Fir::Request::Request

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 27 · function

```
webrtc::rtcp::Fir::Request::Request(uint32_t ssrc,uint8_t seq_nr)
```

AST · строки 27–27

```
27 Инициализирует — : ssrc(ssrc), seq_nr(seq_nr)
27 Пустое тело функции.
```

<a id="sym-2013148"></a>

## webrtc::rtcp::Fir::Fir

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 32 · prototype

```
webrtc::rtcp::Fir::Fir()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013149"></a>

## webrtc::rtcp::Fir::Fir

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 33 · prototype

```
webrtc::rtcp::Fir::Fir(const Fir & fir)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013150"></a>

## webrtc::rtcp::Fir::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 37 · prototype

```
bool webrtc::rtcp::Fir::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013151"></a>

## webrtc::rtcp::Fir::AddRequestTo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 39 · function

```
void webrtc::rtcp::Fir::AddRequestTo(uint32_t ssrc,uint8_t seq_num)
```

Передаёт управление items_.emplace_back с аргументами ssrc, seq_num. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает items_.emplace_back(ssrc, seq_num)
```

<a id="sym-2013152"></a>

## webrtc::rtcp::Fir::requests

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 42 · function

```
const std::vector<Request> & webrtc::rtcp::Fir::requests() const
```

Границы Ctags · строки 42–42

```
42 Возвращает items_
```

<a id="sym-2013153"></a>

## webrtc::rtcp::Fir::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 44 · prototype

```
size_t webrtc::rtcp::Fir::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013154"></a>

## webrtc::rtcp::Fir::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 46 · prototype

```
bool webrtc::rtcp::Fir::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013155"></a>

## webrtc::rtcp::Fir::SetMediaSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 55 · prototype

```
void webrtc::rtcp::Fir::SetMediaSsrc(uint32_t ssrc)
```

Комментарий исходника

```
SSRC of media source is not used in FIR packet. Shadow base functions.
```

<a id="sym-2013156"></a>

## webrtc::rtcp::Fir::media_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/fir.h, строка 56 · prototype

```
uint32_t webrtc::rtcp::Fir::media_ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013157"></a>

## webrtc::rtcp::LossNotification::LossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/loss_notification.h, строка 23 · prototype

```
webrtc::rtcp::LossNotification::LossNotification()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013158"></a>

## webrtc::rtcp::LossNotification::LossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/loss_notification.h, строка 24 · prototype

```
webrtc::rtcp::LossNotification::LossNotification(uint16_t last_decoded,uint16_t last_received,bool decodability_flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013159"></a>

## webrtc::rtcp::LossNotification::LossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/loss_notification.h, строка 27 · prototype

```
webrtc::rtcp::LossNotification::LossNotification(const LossNotification & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013160"></a>

## webrtc::rtcp::LossNotification::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/loss_notification.h, строка 30 · prototype

```
size_t webrtc::rtcp::LossNotification::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013161"></a>

## webrtc::rtcp::LossNotification::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/loss_notification.h, строка 33 · prototype

```
ABSL_MUST_USE_RESULT bool webrtc::rtcp::LossNotification::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013162"></a>

## webrtc::rtcp::LossNotification::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/loss_notification.h, строка 40 · prototype

```
ABSL_MUST_USE_RESULT bool webrtc::rtcp::LossNotification::Parse(const CommonHeader & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013163"></a>

## webrtc::rtcp::LossNotification::Set

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/loss_notification.h, строка 49 · prototype

```
ABSL_MUST_USE_RESULT bool webrtc::rtcp::LossNotification::Set(uint16_t last_decoded,uint16_t last_received,bool decodability_flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013164"></a>

## webrtc::rtcp::LossNotification::last_decoded

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/loss_notification.h, строка 55 · function

```
uint16_t webrtc::rtcp::LossNotification::last_decoded() const
```

AST · строки 55–55

```
55 Возвращает last_decoded_
```

<a id="sym-2013165"></a>

## webrtc::rtcp::LossNotification::last_received

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/loss_notification.h, строка 58 · function

```
uint16_t webrtc::rtcp::LossNotification::last_received() const
```

AST · строки 58–58

```
58 Возвращает last_received_
```

<a id="sym-2013166"></a>

## webrtc::rtcp::LossNotification::decodability_flag

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/loss_notification.h, строка 70 · function

```
bool webrtc::rtcp::LossNotification::decodability_flag() const
```

AST · строки 70–70

```
70 Возвращает decodability_flag_
```

<a id="sym-2013167"></a>

## webrtc::rtcp::Nack::Nack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/nack.h, строка 25 · prototype

```
webrtc::rtcp::Nack::Nack()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013168"></a>

## webrtc::rtcp::Nack::Nack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/nack.h, строка 26 · prototype

```
webrtc::rtcp::Nack::Nack(const Nack &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013169"></a>

## webrtc::rtcp::Nack::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/nack.h, строка 30 · prototype

```
bool webrtc::rtcp::Nack::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013170"></a>

## webrtc::rtcp::Nack::SetPacketIds

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/nack.h, строка 32 · prototype

```
void webrtc::rtcp::Nack::SetPacketIds(const uint16_t * nack_list,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013171"></a>

## webrtc::rtcp::Nack::SetPacketIds

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/nack.h, строка 33 · prototype

```
void webrtc::rtcp::Nack::SetPacketIds(std::vector<uint16_t> nack_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013172"></a>

## webrtc::rtcp::Nack::packet_ids

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/nack.h, строка 34 · function

```
const std::vector<uint16_t> & webrtc::rtcp::Nack::packet_ids() const
```

Границы Ctags · строки 34–34

```
34 Возвращает packet_ids_
```

<a id="sym-2013173"></a>

## webrtc::rtcp::Nack::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/nack.h, строка 36 · prototype

```
size_t webrtc::rtcp::Nack::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013174"></a>

## webrtc::rtcp::Nack::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/nack.h, строка 38 · prototype

```
bool webrtc::rtcp::Nack::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013175"></a>

## webrtc::rtcp::Nack::Pack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/nack.h, строка 50 · prototype

```
void webrtc::rtcp::Nack::Pack()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013176"></a>

## webrtc::rtcp::Nack::Unpack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/nack.h, строка 51 · prototype

```
void webrtc::rtcp::Nack::Unpack()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013177"></a>

## webrtc::rtcp::Pli::Pli

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/pli.h, строка 23 · prototype

```
webrtc::rtcp::Pli::Pli()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013178"></a>

## webrtc::rtcp::Pli::Pli

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/pli.h, строка 24 · prototype

```
webrtc::rtcp::Pli::Pli(const Pli & pli)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013179"></a>

## webrtc::rtcp::Pli::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/pli.h, строка 27 · prototype

```
bool webrtc::rtcp::Pli::Parse(const CommonHeader & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013180"></a>

## webrtc::rtcp::Pli::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/pli.h, строка 29 · prototype

```
size_t webrtc::rtcp::Pli::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013181"></a>

## webrtc::rtcp::Pli::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/pli.h, строка 31 · prototype

```
bool webrtc::rtcp::Pli::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013182"></a>

## webrtc::rtcp::Psfb::Psfb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/psfb.h, строка 30 · prototype

```
webrtc::rtcp::Psfb::Psfb()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013183"></a>

## webrtc::rtcp::Psfb::~Psfb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/psfb.h, строка 31 · prototype

```
webrtc::rtcp::Psfb::~Psfb()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013184"></a>

## webrtc::rtcp::Psfb::SetMediaSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/psfb.h, строка 33 · function

```
void webrtc::rtcp::Psfb::SetMediaSsrc(uint32_t ssrc)
```

Выполняет присваивание media_ssrc_ из ssrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в media_ssrc_ значение ssrc
```

<a id="sym-2013185"></a>

## webrtc::rtcp::Psfb::media_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/psfb.h, строка 35 · function

```
uint32_t webrtc::rtcp::Psfb::media_ssrc() const
```

AST · строки 35–35

```
35 Возвращает media_ssrc_
```

<a id="sym-2013186"></a>

## webrtc::rtcp::Psfb::ParseCommonFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/psfb.h, строка 39 · prototype

```
void webrtc::rtcp::Psfb::ParseCommonFeedback(const uint8_t * payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013187"></a>

## webrtc::rtcp::Psfb::CreateCommonFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/psfb.h, строка 40 · prototype

```
void webrtc::rtcp::Psfb::CreateCommonFeedback(uint8_t * payload) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013188"></a>

## webrtc::rtcp::RapidResyncRequest::RapidResyncRequest

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rapid_resync_request.h, строка 25 · function

```
webrtc::rtcp::RapidResyncRequest::RapidResyncRequest()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-2013189"></a>

## webrtc::rtcp::RapidResyncRequest::~RapidResyncRequest

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rapid_resync_request.h, строка 26 · function

```
webrtc::rtcp::RapidResyncRequest::~RapidResyncRequest()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-2013190"></a>

## webrtc::rtcp::RapidResyncRequest::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rapid_resync_request.h, строка 29 · prototype

```
bool webrtc::rtcp::RapidResyncRequest::Parse(const CommonHeader & header)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013191"></a>

## webrtc::rtcp::RapidResyncRequest::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rapid_resync_request.h, строка 31 · prototype

```
size_t webrtc::rtcp::RapidResyncRequest::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013192"></a>

## webrtc::rtcp::RapidResyncRequest::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rapid_resync_request.h, строка 33 · prototype

```
bool webrtc::rtcp::RapidResyncRequest::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013193"></a>

## webrtc::rtcp::ReceiverReport::ReceiverReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/receiver_report.h, строка 31 · prototype

```
webrtc::rtcp::ReceiverReport::ReceiverReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013194"></a>

## webrtc::rtcp::ReceiverReport::ReceiverReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/receiver_report.h, строка 32 · prototype

```
webrtc::rtcp::ReceiverReport::ReceiverReport(const ReceiverReport &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013195"></a>

## webrtc::rtcp::ReceiverReport::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/receiver_report.h, строка 36 · prototype

```
bool webrtc::rtcp::ReceiverReport::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013196"></a>

## webrtc::rtcp::ReceiverReport::AddReportBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/receiver_report.h, строка 38 · prototype

```
bool webrtc::rtcp::ReceiverReport::AddReportBlock(const ReportBlock & block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013197"></a>

## webrtc::rtcp::ReceiverReport::SetReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/receiver_report.h, строка 39 · prototype

```
bool webrtc::rtcp::ReceiverReport::SetReportBlocks(std::vector<ReportBlock> blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013198"></a>

## webrtc::rtcp::ReceiverReport::report_blocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/receiver_report.h, строка 41 · function

```
const std::vector<ReportBlock> & webrtc::rtcp::ReceiverReport::report_blocks() const
```

Границы Ctags · строки 41–43

```
42 Возвращает report_blocks_
```

<a id="sym-2013199"></a>

## webrtc::rtcp::ReceiverReport::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/receiver_report.h, строка 45 · prototype

```
size_t webrtc::rtcp::ReceiverReport::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013200"></a>

## webrtc::rtcp::ReceiverReport::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/receiver_report.h, строка 47 · prototype

```
bool webrtc::rtcp::ReceiverReport::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013201"></a>

## webrtc::rtcp::Remb::Remb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 27 · prototype

```
webrtc::rtcp::Remb::Remb()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013202"></a>

## webrtc::rtcp::Remb::Remb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 28 · prototype

```
webrtc::rtcp::Remb::Remb(const Remb &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013203"></a>

## webrtc::rtcp::Remb::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 32 · prototype

```
bool webrtc::rtcp::Remb::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013204"></a>

## webrtc::rtcp::Remb::SetSsrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 34 · prototype

```
bool webrtc::rtcp::Remb::SetSsrcs(std::vector<uint32_t> ssrcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013205"></a>

## webrtc::rtcp::Remb::SetBitrateBps

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 35 · function

```
void webrtc::rtcp::Remb::SetBitrateBps(int64_t bitrate_bps)
```

Выполняет присваивание bitrate_bps_ из bitrate_bps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bitrate_bps_ значение bitrate_bps
```

<a id="sym-2013206"></a>

## webrtc::rtcp::Remb::bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 37 · function

```
int64_t webrtc::rtcp::Remb::bitrate_bps() const
```

AST · строки 37–37

```
37 Возвращает bitrate_bps_
```

<a id="sym-2013207"></a>

## webrtc::rtcp::Remb::ssrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 38 · function

```
const std::vector<uint32_t> & webrtc::rtcp::Remb::ssrcs() const
```

Границы Ctags · строки 38–38

```
38 Возвращает ssrcs_
```

<a id="sym-2013208"></a>

## webrtc::rtcp::Remb::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 40 · prototype

```
size_t webrtc::rtcp::Remb::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013209"></a>

## webrtc::rtcp::Remb::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 42 · prototype

```
bool webrtc::rtcp::Remb::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013210"></a>

## webrtc::rtcp::Remb::SetMediaSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 51 · prototype

```
void webrtc::rtcp::Remb::SetMediaSsrc(uint32_t)
```

Комментарий исходника

```
Media ssrc is unused, shadow base class setter and getter.
```

<a id="sym-2013211"></a>

## webrtc::rtcp::Remb::media_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remb.h, строка 52 · prototype

```
uint32_t webrtc::rtcp::Remb::media_ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013212"></a>

## webrtc::rtcp::RemoteEstimateSerializer::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remote_estimate.h, строка 25 · prototype

```
bool webrtc::rtcp::RemoteEstimateSerializer::Parse(rtc::ArrayView<const uint8_t> src,NetworkStateEstimate * target) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013213"></a>

## webrtc::rtcp::RemoteEstimateSerializer::Serialize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remote_estimate.h, строка 27 · prototype

```
rtc::Buffer webrtc::rtcp::RemoteEstimateSerializer::Serialize(const NetworkStateEstimate & src) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013214"></a>

## webrtc::rtcp::RemoteEstimateSerializer::~RemoteEstimateSerializer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remote_estimate.h, строка 28 · prototype

```
webrtc::rtcp::RemoteEstimateSerializer::~RemoteEstimateSerializer()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013215"></a>

## webrtc::rtcp::GetRemoteEstimateSerializer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remote_estimate.h, строка 33 · prototype

```
const RemoteEstimateSerializer * webrtc::rtcp::GetRemoteEstimateSerializer()
```

Комментарий исходника

```
Using a static global implementation to avoid incurring initialization
overhead of the serializer every time RemoteEstimate is created.
```

<a id="sym-2013216"></a>

## webrtc::rtcp::RemoteEstimate::RemoteEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remote_estimate.h, строка 40 · prototype

```
webrtc::rtcp::RemoteEstimate::RemoteEstimate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013217"></a>

## webrtc::rtcp::RemoteEstimate::RemoteEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remote_estimate.h, строка 41 · prototype

```
webrtc::rtcp::RemoteEstimate::RemoteEstimate(App && app)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013218"></a>

## webrtc::rtcp::RemoteEstimate::GetTimestampPeriod

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remote_estimate.h, строка 45 · prototype

```
TimeDelta webrtc::rtcp::RemoteEstimate::GetTimestampPeriod()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013219"></a>

## webrtc::rtcp::RemoteEstimate::ParseData

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remote_estimate.h, строка 47 · prototype

```
bool webrtc::rtcp::RemoteEstimate::ParseData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013220"></a>

## webrtc::rtcp::RemoteEstimate::SetEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remote_estimate.h, строка 48 · prototype

```
void webrtc::rtcp::RemoteEstimate::SetEstimate(NetworkStateEstimate estimate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013221"></a>

## webrtc::rtcp::RemoteEstimate::estimate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/remote_estimate.h, строка 49 · function

```
NetworkStateEstimate webrtc::rtcp::RemoteEstimate::estimate() const
```

AST · строки 49–49

```
49 Возвращает estimate_
```

<a id="sym-2013222"></a>

## webrtc::rtcp::ReportBlock::ReportBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 27 · prototype

```
webrtc::rtcp::ReportBlock::ReportBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013223"></a>

## webrtc::rtcp::ReportBlock::~ReportBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 28 · function

```
webrtc::rtcp::ReportBlock::~ReportBlock()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-2013224"></a>

## webrtc::rtcp::ReportBlock::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 30 · prototype

```
bool webrtc::rtcp::ReportBlock::Parse(const uint8_t * buffer,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013225"></a>

## webrtc::rtcp::ReportBlock::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 34 · prototype

```
void webrtc::rtcp::ReportBlock::Create(uint8_t * buffer) const
```

Комментарий исходника

```
Fills buffer with the ReportBlock.
Consumes ReportBlock::kLength bytes.
```

<a id="sym-2013226"></a>

## webrtc::rtcp::ReportBlock::SetMediaSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 36 · function

```
void webrtc::rtcp::ReportBlock::SetMediaSsrc(uint32_t ssrc)
```

Выполняет присваивание source_ssrc_ из ssrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в source_ssrc_ значение ssrc
```

<a id="sym-2013227"></a>

## webrtc::rtcp::ReportBlock::SetFractionLost

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 37 · function

```
void webrtc::rtcp::ReportBlock::SetFractionLost(uint8_t fraction_lost)
```

Выполняет присваивание fraction_lost_ из fraction_lost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–39

```
38 Записывает в fraction_lost_ значение fraction_lost
```

<a id="sym-2013228"></a>

## webrtc::rtcp::ReportBlock::SetCumulativeLost

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 40 · prototype

```
bool webrtc::rtcp::ReportBlock::SetCumulativeLost(int32_t cumulative_lost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013229"></a>

## webrtc::rtcp::ReportBlock::SetExtHighestSeqNum

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 41 · function

```
void webrtc::rtcp::ReportBlock::SetExtHighestSeqNum(uint32_t ext_highest_seq_num)
```

Выполняет присваивание extended_high_seq_num_ из ext_highest_seq_num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–43

```
42 Записывает в extended_high_seq_num_ значение ext_highest_seq_num
```

<a id="sym-2013230"></a>

## webrtc::rtcp::ReportBlock::SetJitter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 44 · function

```
void webrtc::rtcp::ReportBlock::SetJitter(uint32_t jitter)
```

Выполняет присваивание jitter_ из jitter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в jitter_ значение jitter
```

<a id="sym-2013231"></a>

## webrtc::rtcp::ReportBlock::SetLastSr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 45 · function

```
void webrtc::rtcp::ReportBlock::SetLastSr(uint32_t last_sr)
```

Выполняет присваивание last_sr_ из last_sr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в last_sr_ значение last_sr
```

<a id="sym-2013232"></a>

## webrtc::rtcp::ReportBlock::SetDelayLastSr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 46 · function

```
void webrtc::rtcp::ReportBlock::SetDelayLastSr(uint32_t delay_last_sr)
```

Выполняет присваивание delay_since_last_sr_ из delay_last_sr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–48

```
47 Записывает в delay_since_last_sr_ значение delay_last_sr
```

<a id="sym-2013233"></a>

## webrtc::rtcp::ReportBlock::source_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 50 · function

```
uint32_t webrtc::rtcp::ReportBlock::source_ssrc() const
```

AST · строки 50–50

```
50 Возвращает source_ssrc_
```

<a id="sym-2013234"></a>

## webrtc::rtcp::ReportBlock::fraction_lost

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 51 · function

```
uint8_t webrtc::rtcp::ReportBlock::fraction_lost() const
```

AST · строки 51–51

```
51 Возвращает fraction_lost_
```

<a id="sym-2013235"></a>

## webrtc::rtcp::ReportBlock::cumulative_lost_signed

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 52 · function

```
int32_t webrtc::rtcp::ReportBlock::cumulative_lost_signed() const
```

AST · строки 52–52

```
52 Возвращает cumulative_lost_
```

<a id="sym-2013236"></a>

## webrtc::rtcp::ReportBlock::cumulative_lost

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 54 · prototype

```
uint32_t webrtc::rtcp::ReportBlock::cumulative_lost() const
```

Комментарий исходника

```
Deprecated - returns max(0, cumulative_lost_), not negative values.
```

<a id="sym-2013237"></a>

## webrtc::rtcp::ReportBlock::extended_high_seq_num

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 55 · function

```
uint32_t webrtc::rtcp::ReportBlock::extended_high_seq_num() const
```

AST · строки 55–55

```
55 Возвращает extended_high_seq_num_
```

<a id="sym-2013238"></a>

## webrtc::rtcp::ReportBlock::jitter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 56 · function

```
uint32_t webrtc::rtcp::ReportBlock::jitter() const
```

AST · строки 56–56

```
56 Возвращает jitter_
```

<a id="sym-2013239"></a>

## webrtc::rtcp::ReportBlock::last_sr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 57 · function

```
uint32_t webrtc::rtcp::ReportBlock::last_sr() const
```

AST · строки 57–57

```
57 Возвращает last_sr_
```

<a id="sym-2013240"></a>

## webrtc::rtcp::ReportBlock::delay_since_last_sr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/report_block.h, строка 58 · function

```
uint32_t webrtc::rtcp::ReportBlock::delay_since_last_sr() const
```

AST · строки 58–58

```
58 Возвращает delay_since_last_sr_
```

<a id="sym-2013241"></a>

## webrtc::rtcp::Rrtr::Rrtr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rrtr.h, строка 29 · function

```
webrtc::rtcp::Rrtr::Rrtr()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-2013242"></a>

## webrtc::rtcp::Rrtr::Rrtr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rrtr.h, строка 30 · prototype

```
webrtc::rtcp::Rrtr::Rrtr(const Rrtr &)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013243"></a>

## webrtc::rtcp::Rrtr::~Rrtr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rrtr.h, строка 31 · function

```
webrtc::rtcp::Rrtr::~Rrtr()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-2013244"></a>

## webrtc::rtcp::Rrtr::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rrtr.h, строка 33 · prototype

```
Rrtr & webrtc::rtcp::Rrtr::operator =(const Rrtr &)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2013245"></a>

## webrtc::rtcp::Rrtr::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rrtr.h, строка 35 · prototype

```
void webrtc::rtcp::Rrtr::Parse(const uint8_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013246"></a>

## webrtc::rtcp::Rrtr::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rrtr.h, строка 39 · prototype

```
void webrtc::rtcp::Rrtr::Create(uint8_t * buffer) const
```

Комментарий исходника

```
Fills buffer with the Rrtr.
Consumes Rrtr::kLength bytes.
```

<a id="sym-2013247"></a>

## webrtc::rtcp::Rrtr::SetNtp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rrtr.h, строка 41 · function

```
void webrtc::rtcp::Rrtr::SetNtp(NtpTime ntp)
```

Выполняет присваивание ntp_ из ntp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в ntp_ значение ntp
```

<a id="sym-2013248"></a>

## webrtc::rtcp::Rrtr::ntp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rrtr.h, строка 43 · function

```
NtpTime webrtc::rtcp::Rrtr::ntp() const
```

AST · строки 43–43

```
43 Возвращает ntp_
```

<a id="sym-2013249"></a>

## webrtc::rtcp::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rrtr.h, строка 49 · function

```
bool webrtc::rtcp::operator ==(const Rrtr & rrtr1,const Rrtr & rrtr2)
```

AST · строки 49–51

```
50 Возвращает rrtr1.ntp() == rrtr2.ntp()
```

<a id="sym-2013250"></a>

## webrtc::rtcp::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rrtr.h, строка 53 · function

```
bool webrtc::rtcp::operator !=(const Rrtr & rrtr1,const Rrtr & rrtr2)
```

AST · строки 53–55

```
54 Возвращает !(rrtr1 == rrtr2)
```

<a id="sym-2013251"></a>

## webrtc::rtcp::Rtpfb::Rtpfb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rtpfb.h, строка 29 · prototype

```
webrtc::rtcp::Rtpfb::Rtpfb()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013252"></a>

## webrtc::rtcp::Rtpfb::~Rtpfb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rtpfb.h, строка 30 · prototype

```
webrtc::rtcp::Rtpfb::~Rtpfb()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013253"></a>

## webrtc::rtcp::Rtpfb::SetMediaSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rtpfb.h, строка 32 · function

```
void webrtc::rtcp::Rtpfb::SetMediaSsrc(uint32_t ssrc)
```

Выполняет присваивание media_ssrc_ из ssrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в media_ssrc_ значение ssrc
```

<a id="sym-2013254"></a>

## webrtc::rtcp::Rtpfb::media_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rtpfb.h, строка 34 · function

```
uint32_t webrtc::rtcp::Rtpfb::media_ssrc() const
```

AST · строки 34–34

```
34 Возвращает media_ssrc_
```

<a id="sym-2013255"></a>

## webrtc::rtcp::Rtpfb::ParseCommonFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rtpfb.h, строка 38 · prototype

```
void webrtc::rtcp::Rtpfb::ParseCommonFeedback(const uint8_t * payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013256"></a>

## webrtc::rtcp::Rtpfb::CreateCommonFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/rtpfb.h, строка 39 · prototype

```
void webrtc::rtcp::Rtpfb::CreateCommonFeedback(uint8_t * payload) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013257"></a>

## webrtc::rtcp::Sdes::Sdes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sdes.h, строка 33 · prototype

```
webrtc::rtcp::Sdes::Sdes()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013258"></a>

## webrtc::rtcp::Sdes::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sdes.h, строка 37 · prototype

```
bool webrtc::rtcp::Sdes::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013259"></a>

## webrtc::rtcp::Sdes::AddCName

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sdes.h, строка 39 · prototype

```
bool webrtc::rtcp::Sdes::AddCName(uint32_t ssrc,absl::string_view cname)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013260"></a>

## webrtc::rtcp::Sdes::chunks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sdes.h, строка 41 · function

```
const std::vector<Chunk> & webrtc::rtcp::Sdes::chunks() const
```

Границы Ctags · строки 41–41

```
41 Возвращает chunks_
```

<a id="sym-2013261"></a>

## webrtc::rtcp::Sdes::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sdes.h, строка 43 · prototype

```
size_t webrtc::rtcp::Sdes::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013262"></a>

## webrtc::rtcp::Sdes::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sdes.h, строка 45 · prototype

```
bool webrtc::rtcp::Sdes::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013263"></a>

## webrtc::rtcp::SenderReport::SenderReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 29 · prototype

```
webrtc::rtcp::SenderReport::SenderReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013264"></a>

## webrtc::rtcp::SenderReport::SenderReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 30 · prototype

```
webrtc::rtcp::SenderReport::SenderReport(const SenderReport &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013265"></a>

## webrtc::rtcp::SenderReport::SenderReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 31 · prototype

```
webrtc::rtcp::SenderReport::SenderReport(SenderReport &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013266"></a>

## webrtc::rtcp::SenderReport::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 32 · prototype

```
SenderReport & webrtc::rtcp::SenderReport::operator =(const SenderReport &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013267"></a>

## webrtc::rtcp::SenderReport::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 33 · prototype

```
SenderReport & webrtc::rtcp::SenderReport::operator =(SenderReport &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013268"></a>

## webrtc::rtcp::SenderReport::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 37 · prototype

```
bool webrtc::rtcp::SenderReport::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013269"></a>

## webrtc::rtcp::SenderReport::SetNtp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 39 · function

```
void webrtc::rtcp::SenderReport::SetNtp(NtpTime ntp)
```

Выполняет присваивание ntp_ из ntp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в ntp_ значение ntp
```

<a id="sym-2013270"></a>

## webrtc::rtcp::SenderReport::SetRtpTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 40 · function

```
void webrtc::rtcp::SenderReport::SetRtpTimestamp(uint32_t rtp_timestamp)
```

Выполняет присваивание rtp_timestamp_ из rtp_timestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–42

```
41 Записывает в rtp_timestamp_ значение rtp_timestamp
```

<a id="sym-2013271"></a>

## webrtc::rtcp::SenderReport::SetPacketCount

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 43 · function

```
void webrtc::rtcp::SenderReport::SetPacketCount(uint32_t packet_count)
```

Выполняет присваивание sender_packet_count_ из packet_count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–45

```
44 Записывает в sender_packet_count_ значение packet_count
```

<a id="sym-2013272"></a>

## webrtc::rtcp::SenderReport::SetOctetCount

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 46 · function

```
void webrtc::rtcp::SenderReport::SetOctetCount(uint32_t octet_count)
```

Выполняет присваивание sender_octet_count_ из octet_count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–48

```
47 Записывает в sender_octet_count_ значение octet_count
```

<a id="sym-2013273"></a>

## webrtc::rtcp::SenderReport::AddReportBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 49 · prototype

```
bool webrtc::rtcp::SenderReport::AddReportBlock(const ReportBlock & block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013274"></a>

## webrtc::rtcp::SenderReport::SetReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 50 · prototype

```
bool webrtc::rtcp::SenderReport::SetReportBlocks(std::vector<ReportBlock> blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013275"></a>

## webrtc::rtcp::SenderReport::ClearReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 51 · function

```
void webrtc::rtcp::SenderReport::ClearReportBlocks()
```

Передаёт управление report_blocks_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает report_blocks_.clear()
```

<a id="sym-2013276"></a>

## webrtc::rtcp::SenderReport::ntp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 53 · function

```
NtpTime webrtc::rtcp::SenderReport::ntp() const
```

AST · строки 53–53

```
53 Возвращает ntp_
```

<a id="sym-2013277"></a>

## webrtc::rtcp::SenderReport::rtp_timestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 54 · function

```
uint32_t webrtc::rtcp::SenderReport::rtp_timestamp() const
```

AST · строки 54–54

```
54 Возвращает rtp_timestamp_
```

<a id="sym-2013278"></a>

## webrtc::rtcp::SenderReport::sender_packet_count

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 55 · function

```
uint32_t webrtc::rtcp::SenderReport::sender_packet_count() const
```

AST · строки 55–55

```
55 Возвращает sender_packet_count_
```

<a id="sym-2013279"></a>

## webrtc::rtcp::SenderReport::sender_octet_count

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 56 · function

```
uint32_t webrtc::rtcp::SenderReport::sender_octet_count() const
```

AST · строки 56–56

```
56 Возвращает sender_octet_count_
```

<a id="sym-2013280"></a>

## webrtc::rtcp::SenderReport::report_blocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 58 · function

```
const std::vector<ReportBlock> & webrtc::rtcp::SenderReport::report_blocks() const
```

Границы Ctags · строки 58–60

```
59 Возвращает report_blocks_
```

<a id="sym-2013281"></a>

## webrtc::rtcp::SenderReport::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 62 · prototype

```
size_t webrtc::rtcp::SenderReport::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013282"></a>

## webrtc::rtcp::SenderReport::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/sender_report.h, строка 64 · prototype

```
bool webrtc::rtcp::SenderReport::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013283"></a>

## webrtc::rtcp::TargetBitrate::BitrateItem::BitrateItem

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 30 · prototype

```
webrtc::rtcp::TargetBitrate::BitrateItem::BitrateItem()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013284"></a>

## webrtc::rtcp::TargetBitrate::BitrateItem::BitrateItem

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 31 · prototype

```
webrtc::rtcp::TargetBitrate::BitrateItem::BitrateItem(uint8_t spatial_layer,uint8_t temporal_layer,uint32_t target_bitrate_kbps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013285"></a>

## webrtc::rtcp::TargetBitrate::TargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 40 · prototype

```
webrtc::rtcp::TargetBitrate::TargetBitrate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013286"></a>

## webrtc::rtcp::TargetBitrate::TargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 41 · prototype

```
webrtc::rtcp::TargetBitrate::TargetBitrate(const TargetBitrate &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013287"></a>

## webrtc::rtcp::TargetBitrate::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 42 · prototype

```
TargetBitrate & webrtc::rtcp::TargetBitrate::operator =(const TargetBitrate &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013288"></a>

## webrtc::rtcp::TargetBitrate::~TargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 43 · prototype

```
webrtc::rtcp::TargetBitrate::~TargetBitrate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013289"></a>

## webrtc::rtcp::TargetBitrate::AddTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 45 · prototype

```
void webrtc::rtcp::TargetBitrate::AddTargetBitrate(uint8_t spatial_layer,uint8_t temporal_layer,uint32_t target_bitrate_kbps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013290"></a>

## webrtc::rtcp::TargetBitrate::GetTargetBitrates

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 49 · prototype

```
const std::vector<BitrateItem> & webrtc::rtcp::TargetBitrate::GetTargetBitrates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013291"></a>

## webrtc::rtcp::TargetBitrate::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 51 · prototype

```
void webrtc::rtcp::TargetBitrate::Parse(const uint8_t * block,uint16_t block_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013292"></a>

## webrtc::rtcp::TargetBitrate::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 53 · prototype

```
size_t webrtc::rtcp::TargetBitrate::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013293"></a>

## webrtc::rtcp::TargetBitrate::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/target_bitrate.h, строка 55 · prototype

```
void webrtc::rtcp::TargetBitrate::Create(uint8_t * buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013294"></a>

## webrtc::rtcp::TmmbItem::TmmbItem

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmb_item.h, строка 26 · function

```
webrtc::rtcp::TmmbItem::TmmbItem()
```

AST · строки 26–26

```
26 Инициализирует — : ssrc_(0), bitrate_bps_(0), packet_overhead_(0)
26 Пустое тело функции.
```

<a id="sym-2013295"></a>

## webrtc::rtcp::TmmbItem::TmmbItem

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmb_item.h, строка 27 · prototype

```
webrtc::rtcp::TmmbItem::TmmbItem(uint32_t ssrc,uint64_t bitrate_bps,uint16_t overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013296"></a>

## webrtc::rtcp::TmmbItem::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmb_item.h, строка 29 · prototype

```
bool webrtc::rtcp::TmmbItem::Parse(const uint8_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013297"></a>

## webrtc::rtcp::TmmbItem::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmb_item.h, строка 30 · prototype

```
void webrtc::rtcp::TmmbItem::Create(uint8_t * buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013298"></a>

## webrtc::rtcp::TmmbItem::set_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmb_item.h, строка 32 · function

```
void webrtc::rtcp::TmmbItem::set_ssrc(uint32_t ssrc)
```

Выполняет присваивание ssrc_ из ssrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в ssrc_ значение ssrc
```

<a id="sym-2013299"></a>

## webrtc::rtcp::TmmbItem::set_bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmb_item.h, строка 33 · function

```
void webrtc::rtcp::TmmbItem::set_bitrate_bps(uint64_t bitrate_bps)
```

Выполняет присваивание bitrate_bps_ из bitrate_bps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в bitrate_bps_ значение bitrate_bps
```

<a id="sym-2013300"></a>

## webrtc::rtcp::TmmbItem::set_packet_overhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmb_item.h, строка 34 · prototype

```
void webrtc::rtcp::TmmbItem::set_packet_overhead(uint16_t overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013301"></a>

## webrtc::rtcp::TmmbItem::ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmb_item.h, строка 36 · function

```
uint32_t webrtc::rtcp::TmmbItem::ssrc() const
```

AST · строки 36–36

```
36 Возвращает ssrc_
```

<a id="sym-2013302"></a>

## webrtc::rtcp::TmmbItem::bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmb_item.h, строка 37 · function

```
uint64_t webrtc::rtcp::TmmbItem::bitrate_bps() const
```

AST · строки 37–37

```
37 Возвращает bitrate_bps_
```

<a id="sym-2013303"></a>

## webrtc::rtcp::TmmbItem::packet_overhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmb_item.h, строка 38 · function

```
uint16_t webrtc::rtcp::TmmbItem::packet_overhead() const
```

AST · строки 38–38

```
38 Возвращает packet_overhead_
```

<a id="sym-2013304"></a>

## webrtc::rtcp::Tmmbn::Tmmbn

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbn.h, строка 29 · prototype

```
webrtc::rtcp::Tmmbn::Tmmbn()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013305"></a>

## webrtc::rtcp::Tmmbn::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbn.h, строка 33 · prototype

```
bool webrtc::rtcp::Tmmbn::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013306"></a>

## webrtc::rtcp::Tmmbn::AddTmmbr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbn.h, строка 35 · prototype

```
void webrtc::rtcp::Tmmbn::AddTmmbr(const TmmbItem & item)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013307"></a>

## webrtc::rtcp::Tmmbn::items

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbn.h, строка 37 · function

```
const std::vector<TmmbItem> & webrtc::rtcp::Tmmbn::items() const
```

Границы Ctags · строки 37–37

```
37 Возвращает items_
```

<a id="sym-2013308"></a>

## webrtc::rtcp::Tmmbn::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbn.h, строка 39 · prototype

```
size_t webrtc::rtcp::Tmmbn::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013309"></a>

## webrtc::rtcp::Tmmbn::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbn.h, строка 41 · prototype

```
bool webrtc::rtcp::Tmmbn::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013310"></a>

## webrtc::rtcp::Tmmbn::SetMediaSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbn.h, строка 48 · prototype

```
void webrtc::rtcp::Tmmbn::SetMediaSsrc(uint32_t ssrc)
```

Комментарий исходника

```
Media ssrc is unused, shadow base class setter and getter.
```

<a id="sym-2013311"></a>

## webrtc::rtcp::Tmmbn::media_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbn.h, строка 49 · prototype

```
uint32_t webrtc::rtcp::Tmmbn::media_ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013312"></a>

## webrtc::rtcp::Tmmbr::Tmmbr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbr.h, строка 29 · prototype

```
webrtc::rtcp::Tmmbr::Tmmbr()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013313"></a>

## webrtc::rtcp::Tmmbr::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbr.h, строка 33 · prototype

```
bool webrtc::rtcp::Tmmbr::Parse(const CommonHeader & packet)
```

Комментарий исходника

```
Parse assumes header is already parsed and validated.
```

<a id="sym-2013314"></a>

## webrtc::rtcp::Tmmbr::AddTmmbr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbr.h, строка 35 · prototype

```
void webrtc::rtcp::Tmmbr::AddTmmbr(const TmmbItem & item)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013315"></a>

## webrtc::rtcp::Tmmbr::requests

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbr.h, строка 37 · function

```
const std::vector<TmmbItem> & webrtc::rtcp::Tmmbr::requests() const
```

Границы Ctags · строки 37–37

```
37 Возвращает items_
```

<a id="sym-2013316"></a>

## webrtc::rtcp::Tmmbr::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbr.h, строка 39 · prototype

```
size_t webrtc::rtcp::Tmmbr::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013317"></a>

## webrtc::rtcp::Tmmbr::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbr.h, строка 41 · prototype

```
bool webrtc::rtcp::Tmmbr::Create(uint8_t * packet,size_t * index,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013318"></a>

## webrtc::rtcp::Tmmbr::SetMediaSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/tmmbr.h, строка 48 · prototype

```
void webrtc::rtcp::Tmmbr::SetMediaSsrc(uint32_t ssrc)
```

Комментарий исходника

```
Media ssrc is unused, shadow base class setter.
```

<a id="sym-2013319"></a>

## webrtc::rtcp::TransportFeedback::ReceivedPacket::ReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 31 · function

```
webrtc::rtcp::TransportFeedback::ReceivedPacket::ReceivedPacket(uint16_t sequence_number,int16_t delta_ticks)
```

AST · строки 31–34

```
32 Инициализирует — : sequence_number_(sequence_number), delta_ticks_(delta_ticks), received_(true)
34 Пустое тело функции.
```

<a id="sym-2013320"></a>

## webrtc::rtcp::TransportFeedback::ReceivedPacket::ReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 35 · function

```
webrtc::rtcp::TransportFeedback::ReceivedPacket::ReceivedPacket(uint16_t sequence_number)
```

AST · строки 35–36

```
36 Инициализирует — : sequence_number_(sequence_number), received_(false)
36 Пустое тело функции.
```

<a id="sym-2013321"></a>

## webrtc::rtcp::TransportFeedback::ReceivedPacket::ReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 37 · prototype

```
webrtc::rtcp::TransportFeedback::ReceivedPacket::ReceivedPacket(const ReceivedPacket &)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013322"></a>

## webrtc::rtcp::TransportFeedback::ReceivedPacket::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 38 · prototype

```
ReceivedPacket & webrtc::rtcp::TransportFeedback::ReceivedPacket::operator =(const ReceivedPacket &)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2013323"></a>

## webrtc::rtcp::TransportFeedback::ReceivedPacket::sequence_number

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 40 · function

```
uint16_t webrtc::rtcp::TransportFeedback::ReceivedPacket::sequence_number() const
```

AST · строки 40–40

```
40 Возвращает sequence_number_
```

<a id="sym-2013324"></a>

## webrtc::rtcp::TransportFeedback::ReceivedPacket::delta_ticks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 41 · function

```
int16_t webrtc::rtcp::TransportFeedback::ReceivedPacket::delta_ticks() const
```

AST · строки 41–41

```
41 Возвращает delta_ticks_
```

<a id="sym-2013325"></a>

## webrtc::rtcp::TransportFeedback::ReceivedPacket::delta

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 42 · function

```
TimeDelta webrtc::rtcp::TransportFeedback::ReceivedPacket::delta() const
```

AST · строки 42–42

```
42 Возвращает delta_ticks_ * kDeltaTick
```

<a id="sym-2013326"></a>

## webrtc::rtcp::TransportFeedback::ReceivedPacket::received

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 43 · function

```
bool webrtc::rtcp::TransportFeedback::ReceivedPacket::received() const
```

AST · строки 43–43

```
43 Возвращает received_
```

<a id="sym-2013327"></a>

## webrtc::rtcp::TransportFeedback::TransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 57 · prototype

```
webrtc::rtcp::TransportFeedback::TransportFeedback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013328"></a>

## webrtc::rtcp::TransportFeedback::TransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 61 · prototype

```
webrtc::rtcp::TransportFeedback::TransportFeedback(bool include_timestamps,bool include_lost=false)
```

Комментарий исходника

```
If `include_timestamps` is set to false, the created packet will not
contain the receive delta block.
```

<a id="sym-2013329"></a>

## webrtc::rtcp::TransportFeedback::TransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 63 · prototype

```
webrtc::rtcp::TransportFeedback::TransportFeedback(const TransportFeedback &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013330"></a>

## webrtc::rtcp::TransportFeedback::TransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 64 · prototype

```
webrtc::rtcp::TransportFeedback::TransportFeedback(TransportFeedback &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013331"></a>

## webrtc::rtcp::TransportFeedback::SetBase

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 68 · prototype

```
void webrtc::rtcp::TransportFeedback::SetBase(uint16_t base_sequence,Timestamp ref_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013332"></a>

## webrtc::rtcp::TransportFeedback::SetFeedbackSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 71 · prototype

```
void webrtc::rtcp::TransportFeedback::SetFeedbackSequenceNumber(uint8_t feedback_sequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013333"></a>

## webrtc::rtcp::TransportFeedback::AddReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 73 · prototype

```
bool webrtc::rtcp::TransportFeedback::AddReceivedPacket(uint16_t sequence_number,Timestamp timestamp)
```

Комментарий исходника

```
NOTE: This method requires increasing sequence numbers (excepting wraps).
```

<a id="sym-2013334"></a>

## webrtc::rtcp::TransportFeedback::GetReceivedPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 74 · prototype

```
const std::vector<ReceivedPacket> & webrtc::rtcp::TransportFeedback::GetReceivedPackets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013335"></a>

## webrtc::rtcp::TransportFeedback::GetAllPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 75 · prototype

```
const std::vector<ReceivedPacket> & webrtc::rtcp::TransportFeedback::GetAllPackets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013336"></a>

## webrtc::rtcp::TransportFeedback::GetBaseSequence

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 77 · prototype

```
uint16_t webrtc::rtcp::TransportFeedback::GetBaseSequence() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013337"></a>

## webrtc::rtcp::TransportFeedback::GetPacketStatusCount

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 80 · function

```
size_t webrtc::rtcp::TransportFeedback::GetPacketStatusCount() const
```

AST · строки 80–80

```
80 Возвращает num_seq_no_
```

<a id="sym-2013338"></a>

## webrtc::rtcp::TransportFeedback::BaseTime

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 83 · prototype

```
Timestamp webrtc::rtcp::TransportFeedback::BaseTime() const
```

Комментарий исходника

```
Get the reference time including any precision loss.
```

<a id="sym-2013339"></a>

## webrtc::rtcp::TransportFeedback::GetBaseDelta

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 86 · prototype

```
TimeDelta webrtc::rtcp::TransportFeedback::GetBaseDelta(Timestamp prev_timestamp) const
```

Комментарий исходника

```
Get the unwrapped delta between current base time and `prev_timestamp`.
```

<a id="sym-2013340"></a>

## webrtc::rtcp::TransportFeedback::IncludeTimestamps

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 89 · function

```
bool webrtc::rtcp::TransportFeedback::IncludeTimestamps() const
```

AST · строки 89–89

```
89 Возвращает include_timestamps_
```

<a id="sym-2013341"></a>

## webrtc::rtcp::TransportFeedback::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 91 · prototype

```
bool webrtc::rtcp::TransportFeedback::Parse(const CommonHeader & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013342"></a>

## webrtc::rtcp::TransportFeedback::ParseFrom

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 92 · prototype

```
std::unique_ptr<TransportFeedback> webrtc::rtcp::TransportFeedback::ParseFrom(const uint8_t * buffer,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013343"></a>

## webrtc::rtcp::TransportFeedback::IsConsistent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 96 · prototype

```
bool webrtc::rtcp::TransportFeedback::IsConsistent() const
```

Комментарий исходника

```
Pre and postcondition for all public methods. Should always return true.
This function is for tests.
```

<a id="sym-2013344"></a>

## webrtc::rtcp::TransportFeedback::BlockLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 98 · prototype

```
size_t webrtc::rtcp::TransportFeedback::BlockLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013345"></a>

## webrtc::rtcp::TransportFeedback::PaddingLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 99 · prototype

```
size_t webrtc::rtcp::TransportFeedback::PaddingLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013346"></a>

## webrtc::rtcp::TransportFeedback::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 101 · prototype

```
bool webrtc::rtcp::TransportFeedback::Create(uint8_t * packet,size_t * position,size_t max_length,PacketReadyCallback callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013347"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::LastChunk

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 116 · prototype

```
webrtc::rtcp::TransportFeedback::LastChunk::LastChunk()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013348"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::Empty

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 118 · prototype

```
bool webrtc::rtcp::TransportFeedback::LastChunk::Empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013349"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 119 · prototype

```
void webrtc::rtcp::TransportFeedback::LastChunk::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013350"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::CanAdd

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 122 · prototype

```
bool webrtc::rtcp::TransportFeedback::LastChunk::CanAdd(DeltaSize delta_size) const
```

Комментарий исходника

```
Return if delta sizes still can be encoded into single chunk with added
`delta_size`.
```

<a id="sym-2013351"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::Add

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 124 · prototype

```
void webrtc::rtcp::TransportFeedback::LastChunk::Add(DeltaSize delta_size)
```

Комментарий исходника

```
Add `delta_size`, assumes `CanAdd(delta_size)`,
```

<a id="sym-2013352"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::AddMissingPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 126 · prototype

```
void webrtc::rtcp::TransportFeedback::LastChunk::AddMissingPackets(size_t num_missing)
```

Комментарий исходника

```
Equivalent to calling Add(0) `num_missing` times. Assumes `Empty()`.
```

<a id="sym-2013353"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::Emit

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 130 · prototype

```
uint16_t webrtc::rtcp::TransportFeedback::LastChunk::Emit()
```

Комментарий исходника

```
Encode chunk as large as possible removing encoded delta sizes.
Assume CanAdd() == false for some valid delta_size.
```

<a id="sym-2013354"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::EncodeLast

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 132 · prototype

```
uint16_t webrtc::rtcp::TransportFeedback::LastChunk::EncodeLast() const
```

Комментарий исходника

```
Encode all stored delta_sizes into single chunk, pad with 0s if needed.
```

<a id="sym-2013355"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::Decode

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 135 · prototype

```
void webrtc::rtcp::TransportFeedback::LastChunk::Decode(uint16_t chunk,size_t max_size)
```

Комментарий исходника

```
Decode up to `max_size` delta sizes from `chunk`.
```

<a id="sym-2013356"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::AppendTo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 137 · prototype

```
void webrtc::rtcp::TransportFeedback::LastChunk::AppendTo(std::vector<DeltaSize> * deltas) const
```

Комментарий исходника

```
Appends content of the Lastchunk to `deltas`.
```

<a id="sym-2013357"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::EncodeOneBit

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 145 · prototype

```
uint16_t webrtc::rtcp::TransportFeedback::LastChunk::EncodeOneBit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013358"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::DecodeOneBit

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 146 · prototype

```
void webrtc::rtcp::TransportFeedback::LastChunk::DecodeOneBit(uint16_t chunk,size_t max_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013359"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::EncodeTwoBit

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 148 · prototype

```
uint16_t webrtc::rtcp::TransportFeedback::LastChunk::EncodeTwoBit(size_t size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013360"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::DecodeTwoBit

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 149 · prototype

```
void webrtc::rtcp::TransportFeedback::LastChunk::DecodeTwoBit(uint16_t chunk,size_t max_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013361"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::EncodeRunLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 151 · prototype

```
uint16_t webrtc::rtcp::TransportFeedback::LastChunk::EncodeRunLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013362"></a>

## webrtc::rtcp::TransportFeedback::LastChunk::DecodeRunLength

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 152 · prototype

```
void webrtc::rtcp::TransportFeedback::LastChunk::DecodeRunLength(uint16_t chunk,size_t max_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013363"></a>

## webrtc::rtcp::TransportFeedback::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 161 · prototype

```
void webrtc::rtcp::TransportFeedback::Clear()
```

Комментарий исходника

```
Reset packet to consistent empty state.
```

<a id="sym-2013364"></a>

## webrtc::rtcp::TransportFeedback::AddDeltaSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 163 · prototype

```
bool webrtc::rtcp::TransportFeedback::AddDeltaSize(DeltaSize delta_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013365"></a>

## webrtc::rtcp::TransportFeedback::AddMissingPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_packet/transport_feedback.h, строка 165 · prototype

```
bool webrtc::rtcp::TransportFeedback::AddMissingPackets(size_t num_missing_packets)
```

Комментарий исходника

```
Adds `num_missing_packets` deltas of size 0.
```

<a id="sym-2013366"></a>

## webrtc::RTCPReceiver::ModuleRtpRtcp::SetTmmbn

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 53 · prototype

```
void webrtc::RTCPReceiver::ModuleRtpRtcp::SetTmmbn(std::vector<rtcp::TmmbItem> bounding_set)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013367"></a>

## webrtc::RTCPReceiver::ModuleRtpRtcp::OnRequestSendReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 54 · prototype

```
void webrtc::RTCPReceiver::ModuleRtpRtcp::OnRequestSendReport()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013368"></a>

## webrtc::RTCPReceiver::ModuleRtpRtcp::OnReceivedNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 55 · prototype

```
void webrtc::RTCPReceiver::ModuleRtpRtcp::OnReceivedNack(const std::vector<uint16_t> & nack_sequence_numbers)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013369"></a>

## webrtc::RTCPReceiver::ModuleRtpRtcp::OnReceivedRtcpReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 57 · prototype

```
void webrtc::RTCPReceiver::ModuleRtpRtcp::OnReceivedRtcpReportBlocks(const ReportBlockList & report_blocks)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013370"></a>

## webrtc::RTCPReceiver::ModuleRtpRtcp::~ModuleRtpRtcp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 61 · prototype

```
webrtc::RTCPReceiver::ModuleRtpRtcp::~ModuleRtpRtcp()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013371"></a>

## webrtc::RTCPReceiver::NonSenderRttStats::NonSenderRttStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 66 · prototype

```
webrtc::RTCPReceiver::NonSenderRttStats::NonSenderRttStats()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013372"></a>

## webrtc::RTCPReceiver::NonSenderRttStats::NonSenderRttStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 67 · prototype

```
webrtc::RTCPReceiver::NonSenderRttStats::NonSenderRttStats(const NonSenderRttStats &)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013373"></a>

## webrtc::RTCPReceiver::NonSenderRttStats::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 68 · prototype

```
NonSenderRttStats & webrtc::RTCPReceiver::NonSenderRttStats::operator =(const NonSenderRttStats &)
```

Явное объявление · строки 68–68

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2013374"></a>

## webrtc::RTCPReceiver::NonSenderRttStats::~NonSenderRttStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 69 · prototype

```
webrtc::RTCPReceiver::NonSenderRttStats::~NonSenderRttStats()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013375"></a>

## webrtc::RTCPReceiver::NonSenderRttStats::Update

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 70 · function

```
void webrtc::RTCPReceiver::NonSenderRttStats::Update(TimeDelta non_sender_rtt_seconds)
```

AST · строки 70–74

```
71 Записывает в round_trip_time_ значение non_sender_rtt_seconds
72 Обновляет total_round_trip_time_ операцией += с non_sender_rtt_seconds
73 Операция — round_trip_time_measurements_++
```

<a id="sym-2013376"></a>

## webrtc::RTCPReceiver::NonSenderRttStats::Invalidate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 75 · function

```
void webrtc::RTCPReceiver::NonSenderRttStats::Invalidate()
```

Передаёт управление round_trip_time_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает round_trip_time_.reset()
```

<a id="sym-2013377"></a>

## webrtc::RTCPReceiver::NonSenderRttStats::round_trip_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 77 · function

```
absl::optional<TimeDelta> webrtc::RTCPReceiver::NonSenderRttStats::round_trip_time() const
```

AST · строки 77–79

```
78 Возвращает round_trip_time_
```

<a id="sym-2013378"></a>

## webrtc::RTCPReceiver::NonSenderRttStats::total_round_trip_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 81 · function

```
TimeDelta webrtc::RTCPReceiver::NonSenderRttStats::total_round_trip_time() const
```

AST · строки 81–81

```
81 Возвращает total_round_trip_time_
```

<a id="sym-2013379"></a>

## webrtc::RTCPReceiver::NonSenderRttStats::round_trip_time_measurements

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 83 · function

```
int webrtc::RTCPReceiver::NonSenderRttStats::round_trip_time_measurements() const
```

AST · строки 83–85

```
84 Возвращает round_trip_time_measurements_
```

<a id="sym-2013380"></a>

## webrtc::RTCPReceiver::RTCPReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 93 · prototype

```
webrtc::RTCPReceiver::RTCPReceiver(const RtpRtcpInterface::Configuration & config,ModuleRtpRtcp * owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013381"></a>

## webrtc::RTCPReceiver::RTCPReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 96 · prototype

```
webrtc::RTCPReceiver::RTCPReceiver(const RtpRtcpInterface::Configuration & config,ModuleRtpRtcpImpl2 * owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013382"></a>

## webrtc::RTCPReceiver::~RTCPReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 99 · prototype

```
webrtc::RTCPReceiver::~RTCPReceiver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013383"></a>

## webrtc::RTCPReceiver::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 101 · function

```
void webrtc::RTCPReceiver::IncomingPacket(const uint8_t * packet,size_t packet_size)
```

AST · строки 101–103

```
102 Вызывает IncomingPacket(rtc::MakeArrayView(packet, packet_size))
```

<a id="sym-2013384"></a>

## webrtc::RTCPReceiver::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 104 · prototype

```
void webrtc::RTCPReceiver::IncomingPacket(rtc::ArrayView<const uint8_t> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013385"></a>

## webrtc::RTCPReceiver::LastReceivedReportBlockMs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 106 · prototype

```
int64_t webrtc::RTCPReceiver::LastReceivedReportBlockMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013386"></a>

## webrtc::RTCPReceiver::set_local_media_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 108 · prototype

```
void webrtc::RTCPReceiver::set_local_media_ssrc(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013387"></a>

## webrtc::RTCPReceiver::local_media_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 109 · prototype

```
uint32_t webrtc::RTCPReceiver::local_media_ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013388"></a>

## webrtc::RTCPReceiver::SetRemoteSSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 111 · prototype

```
void webrtc::RTCPReceiver::SetRemoteSSRC(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013389"></a>

## webrtc::RTCPReceiver::RemoteSSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 112 · prototype

```
uint32_t webrtc::RTCPReceiver::RemoteSSRC() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013390"></a>

## webrtc::RTCPReceiver::receiver_only

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 114 · function

```
bool webrtc::RTCPReceiver::receiver_only() const
```

AST · строки 114–114

```
114 Возвращает receiver_only_
```

<a id="sym-2013391"></a>

## webrtc::RTCPReceiver::NTP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 124 · prototype

```
bool webrtc::RTCPReceiver::NTP(uint32_t * received_ntp_secs,uint32_t * received_ntp_frac,uint32_t * rtcp_arrival_time_secs,uint32_t * rtcp_arrival_time_frac,uint32_t * rtcp_timestamp,uint32_t * remote_sender_packet_count,uint64_t * remote_sender_octet_count,uint64_t * remote_sender_reports_count) const
```

Комментарий исходника

```
Get received NTP.
The types for the arguments below derive from the specification:
- `remote_sender_packet_count`: `RTCSentRtpStreamStats.packetsSent` [1]
- `remote_sender_octet_count`: `RTCSentRtpStreamStats.bytesSent` [1]
- `remote_sender_reports_count`:
`RTCRemoteOutboundRtpStreamStats.reportsSent` [2]
[1] https://www.w3.org/TR/webrtc-stats/#remoteoutboundrtpstats-dict*
[2] https://www.w3.org/TR/webrtc-stats/#dom-rtcsentrtpstreamstats
```

<a id="sym-2013392"></a>

## webrtc::RTCPReceiver::ConsumeReceivedXrReferenceTimeInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 133 · prototype

```
std::vector<rtcp::ReceiveTimeInfo> webrtc::RTCPReceiver::ConsumeReceivedXrReferenceTimeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013393"></a>

## webrtc::RTCPReceiver::RTT

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 136 · prototype

```
int32_t webrtc::RTCPReceiver::RTT(uint32_t remote_ssrc,int64_t * last_rtt_ms,int64_t * avg_rtt_ms,int64_t * min_rtt_ms,int64_t * max_rtt_ms) const
```

Комментарий исходника

```
Get rtt.
```

<a id="sym-2013394"></a>

## webrtc::RTCPReceiver::GetNonSenderRTT

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 143 · prototype

```
NonSenderRttStats webrtc::RTCPReceiver::GetNonSenderRTT() const
```

Комментарий исходника

```
Returns non-sender RTT metrics for the remote SSRC.
```

<a id="sym-2013395"></a>

## webrtc::RTCPReceiver::SetNonSenderRttMeasurement

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 145 · prototype

```
void webrtc::RTCPReceiver::SetNonSenderRttMeasurement(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013396"></a>

## webrtc::RTCPReceiver::GetAndResetXrRrRtt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 146 · prototype

```
bool webrtc::RTCPReceiver::GetAndResetXrRrRtt(int64_t * rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013397"></a>

## webrtc::RTCPReceiver::OnPeriodicRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 150 · prototype

```
absl::optional<TimeDelta> webrtc::RTCPReceiver::OnPeriodicRttUpdate(Timestamp newer_than,bool sending)
```

Комментарий исходника

```
Called once per second on the worker thread to do rtt calculations.
Returns an optional rtt value if one is available.
```

<a id="sym-2013398"></a>

## webrtc::RTCPReceiver::GetLatestReportBlockData

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 156 · prototype

```
std::vector<ReportBlockData> webrtc::RTCPReceiver::GetLatestReportBlockData() const
```

Комментарий исходника

```
A snapshot of Report Blocks with additional data of interest to statistics.
Within this list, the source SSRC is unique and ReportBlockData represents
the latest Report Block that was received for that SSRC.
```

<a id="sym-2013399"></a>

## webrtc::RTCPReceiver::RtcpRrTimeout

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 160 · prototype

```
bool webrtc::RTCPReceiver::RtcpRrTimeout()
```

Комментарий исходника

```
Returns true if we haven't received an RTCP RR for several RTCP
intervals, but only triggers true once.
```

<a id="sym-2013400"></a>

## webrtc::RTCPReceiver::RtcpRrSequenceNumberTimeout

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 166 · prototype

```
bool webrtc::RTCPReceiver::RtcpRrSequenceNumberTimeout()
```

Комментарий исходника

```
Returns true if we haven't received an RTCP RR telling the receive side
has not received RTP packets for too long, i.e. extended highest sequence
number hasn't increased for several RTCP intervals. The function only
returns true once until a new RR is received.
```

<a id="sym-2013401"></a>

## webrtc::RTCPReceiver::TmmbrReceived

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 168 · prototype

```
std::vector<rtcp::TmmbItem> webrtc::RTCPReceiver::TmmbrReceived()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013402"></a>

## webrtc::RTCPReceiver::UpdateTmmbrTimers

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 170 · prototype

```
bool webrtc::RTCPReceiver::UpdateTmmbrTimers()
```

Комментарий исходника

```
Return true if new bandwidth should be set.
```

<a id="sym-2013403"></a>

## webrtc::RTCPReceiver::BoundingSet

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 171 · prototype

```
std::vector<rtcp::TmmbItem> webrtc::RTCPReceiver::BoundingSet(bool * tmmbr_owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013404"></a>

## webrtc::RTCPReceiver::NotifyTmmbrUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 173 · prototype

```
void webrtc::RTCPReceiver::NotifyTmmbrUpdated()
```

Комментарий исходника

```
Set new bandwidth and notify remote clients about it.
```

<a id="sym-2013405"></a>

## webrtc::RTCPReceiver::CustomSequenceChecker::CustomSequenceChecker

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 179 · function

```
webrtc::RTCPReceiver::CustomSequenceChecker::CustomSequenceChecker(bool disable_checks)
```

AST · строки 179–180

```
180 Инициализирует — : disable_checks_(disable_checks)
180 Пустое тело функции.
```

<a id="sym-2013406"></a>

## webrtc::RTCPReceiver::CustomSequenceChecker::IsCurrent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 181 · function

```
bool webrtc::RTCPReceiver::CustomSequenceChecker::IsCurrent() const
```

AST · строки 181–185

```
182 Если (disable_checks_)
183   Возвращает true
184 Возвращает SequenceChecker::IsCurrent()
```

<a id="sym-2013407"></a>

## webrtc::RTCPReceiver::RegisteredSsrcs::RegisteredSsrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 206 · prototype

```
webrtc::RTCPReceiver::RegisteredSsrcs::RegisteredSsrcs(bool disable_sequence_checker,const RtpRtcpInterface::Configuration & config)
```

Комментарий исходника

```
Initializes the set of registered local SSRCS by extracting them from the
provided `config`. The `disable_sequence_checker` flag is a workaround
to be able to use a sequence checker without breaking downstream
code that currently doesn't follow the same threading rules as webrtc.
```

<a id="sym-2013408"></a>

## webrtc::RTCPReceiver::RegisteredSsrcs::contains

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 210 · prototype

```
bool webrtc::RTCPReceiver::RegisteredSsrcs::contains(uint32_t ssrc) const
```

Комментарий исходника

```
Indicates if `ssrc` is in the set of registered local SSRCs.
```

<a id="sym-2013409"></a>

## webrtc::RTCPReceiver::RegisteredSsrcs::media_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 211 · prototype

```
uint32_t webrtc::RTCPReceiver::RegisteredSsrcs::media_ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013410"></a>

## webrtc::RTCPReceiver::RegisteredSsrcs::set_media_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 212 · prototype

```
void webrtc::RTCPReceiver::RegisteredSsrcs::set_media_ssrc(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013411"></a>

## webrtc::RTCPReceiver::RegisteredSsrcs::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 217 · prototype

```
absl::InlinedVector<uint32_t,kMaxSsrcs> ssrcs_ webrtc::RTCPReceiver::RegisteredSsrcs::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013412"></a>

## webrtc::RTCPReceiver::RrtrInformation::RrtrInformation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 240 · function

```
webrtc::RTCPReceiver::RrtrInformation::RrtrInformation(uint32_t ssrc,uint32_t received_remote_mid_ntp_time,uint32_t local_receive_mid_ntp_time)
```

AST · строки 240–245

```
243 Инициализирует — : ssrc(ssrc), received_remote_mid_ntp_time(received_remote_mid_ntp_time), local_receive_mid_ntp_time(local_receive_mid_ntp_time)
245 Пустое тело функции.
```

<a id="sym-2013413"></a>

## webrtc::RTCPReceiver::LastFirStatus::LastFirStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 255 · function

```
webrtc::RTCPReceiver::LastFirStatus::LastFirStatus(int64_t now_ms,uint8_t sequence_number)
```

AST · строки 255–256

```
256 Инициализирует — : request_ms(now_ms), sequence_number(sequence_number)
256 Пустое тело функции.
```

<a id="sym-2013414"></a>

## webrtc::RTCPReceiver::RttStats::RttStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 263 · prototype

```
webrtc::RTCPReceiver::RttStats::RttStats()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013415"></a>

## webrtc::RTCPReceiver::RttStats::RttStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 264 · prototype

```
webrtc::RTCPReceiver::RttStats::RttStats(const RttStats &)
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013416"></a>

## webrtc::RTCPReceiver::RttStats::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 265 · prototype

```
RttStats & webrtc::RTCPReceiver::RttStats::operator =(const RttStats &)
```

Явное объявление · строки 265–265

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2013417"></a>

## webrtc::RTCPReceiver::RttStats::AddRtt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 267 · prototype

```
void webrtc::RTCPReceiver::RttStats::AddRtt(TimeDelta rtt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013418"></a>

## webrtc::RTCPReceiver::RttStats::last_rtt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 269 · function

```
TimeDelta webrtc::RTCPReceiver::RttStats::last_rtt() const
```

AST · строки 269–269

```
269 Возвращает last_rtt_
```

<a id="sym-2013419"></a>

## webrtc::RTCPReceiver::RttStats::min_rtt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 270 · function

```
TimeDelta webrtc::RTCPReceiver::RttStats::min_rtt() const
```

AST · строки 270–270

```
270 Возвращает min_rtt_
```

<a id="sym-2013420"></a>

## webrtc::RTCPReceiver::RttStats::max_rtt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 271 · function

```
TimeDelta webrtc::RTCPReceiver::RttStats::max_rtt() const
```

AST · строки 271–271

```
271 Возвращает max_rtt_
```

<a id="sym-2013421"></a>

## webrtc::RTCPReceiver::RttStats::average_rtt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 272 · function

```
TimeDelta webrtc::RTCPReceiver::RttStats::average_rtt() const
```

AST · строки 272–272

```
272 Возвращает sum_rtt_ / num_rtts_
```

<a id="sym-2013422"></a>

## webrtc::RTCPReceiver::ParseCompoundPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 282 · prototype

```
bool webrtc::RTCPReceiver::ParseCompoundPacket(rtc::ArrayView<const uint8_t> packet,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013423"></a>

## webrtc::RTCPReceiver::TriggerCallbacksFromRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 285 · prototype

```
void webrtc::RTCPReceiver::TriggerCallbacksFromRtcpPacket(const PacketInformation & packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013424"></a>

## webrtc::RTCPReceiver::FindOrCreateTmmbrInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 288 · prototype

```
TmmbrInformation * webrtc::RTCPReceiver::FindOrCreateTmmbrInfo(uint32_t remote_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013425"></a>

## webrtc::RTCPReceiver::UpdateTmmbrRemoteIsAlive

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 291 · prototype

```
void webrtc::RTCPReceiver::UpdateTmmbrRemoteIsAlive(uint32_t remote_ssrc)
```

Комментарий исходника

```
Update TmmbrInformation (if present) is alive.
```

<a id="sym-2013426"></a>

## webrtc::RTCPReceiver::GetTmmbrInformation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 293 · prototype

```
TmmbrInformation * webrtc::RTCPReceiver::GetTmmbrInformation(uint32_t remote_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013427"></a>

## webrtc::RTCPReceiver::HandleSenderReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 296 · prototype

```
void webrtc::RTCPReceiver::HandleSenderReport(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013428"></a>

## webrtc::RTCPReceiver::HandleReceiverReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 300 · prototype

```
void webrtc::RTCPReceiver::HandleReceiverReport(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013429"></a>

## webrtc::RTCPReceiver::HandleReportBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 304 · prototype

```
void webrtc::RTCPReceiver::HandleReportBlock(const rtcp::ReportBlock & report_block,PacketInformation * packet_information,uint32_t remote_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013430"></a>

## webrtc::RTCPReceiver::HandleSdes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 309 · prototype

```
void webrtc::RTCPReceiver::HandleSdes(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013431"></a>

## webrtc::RTCPReceiver::HandleXr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 313 · prototype

```
void webrtc::RTCPReceiver::HandleXr(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information,bool & contains_dlrr,uint32_t & ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013432"></a>

## webrtc::RTCPReceiver::HandleXrReceiveReferenceTime

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 319 · prototype

```
void webrtc::RTCPReceiver::HandleXrReceiveReferenceTime(uint32_t sender_ssrc,const rtcp::Rrtr & rrtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013433"></a>

## webrtc::RTCPReceiver::HandleXrDlrrReportBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 323 · prototype

```
void webrtc::RTCPReceiver::HandleXrDlrrReportBlock(uint32_t ssrc,const rtcp::ReceiveTimeInfo & rti)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013434"></a>

## webrtc::RTCPReceiver::HandleXrTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 326 · prototype

```
void webrtc::RTCPReceiver::HandleXrTargetBitrate(uint32_t ssrc,const rtcp::TargetBitrate & target_bitrate,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013435"></a>

## webrtc::RTCPReceiver::HandleNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 331 · prototype

```
void webrtc::RTCPReceiver::HandleNack(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013436"></a>

## webrtc::RTCPReceiver::HandleApp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 335 · prototype

```
void webrtc::RTCPReceiver::HandleApp(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013437"></a>

## webrtc::RTCPReceiver::HandleBye

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 339 · prototype

```
void webrtc::RTCPReceiver::HandleBye(const rtcp::CommonHeader & rtcp_block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013438"></a>

## webrtc::RTCPReceiver::HandlePli

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 342 · prototype

```
void webrtc::RTCPReceiver::HandlePli(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013439"></a>

## webrtc::RTCPReceiver::HandlePsfbApp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 346 · prototype

```
void webrtc::RTCPReceiver::HandlePsfbApp(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013440"></a>

## webrtc::RTCPReceiver::HandleTmmbr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 350 · prototype

```
void webrtc::RTCPReceiver::HandleTmmbr(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013441"></a>

## webrtc::RTCPReceiver::HandleTmmbn

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 354 · prototype

```
void webrtc::RTCPReceiver::HandleTmmbn(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013442"></a>

## webrtc::RTCPReceiver::HandleSrReq

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 358 · prototype

```
void webrtc::RTCPReceiver::HandleSrReq(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013443"></a>

## webrtc::RTCPReceiver::HandleFir

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 362 · prototype

```
void webrtc::RTCPReceiver::HandleFir(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013444"></a>

## webrtc::RTCPReceiver::HandleTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 366 · prototype

```
void webrtc::RTCPReceiver::HandleTransportFeedback(const rtcp::CommonHeader & rtcp_block,PacketInformation * packet_information)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013445"></a>

## webrtc::RTCPReceiver::RtcpRrTimeoutLocked

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 370 · prototype

```
bool webrtc::RTCPReceiver::RtcpRrTimeoutLocked(Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013446"></a>

## webrtc::RTCPReceiver::RtcpRrSequenceNumberTimeoutLocked

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 373 · prototype

```
bool webrtc::RTCPReceiver::RtcpRrSequenceNumberTimeoutLocked(Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013447"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 391 · prototype

```
uint32_t remote_ssrc_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013448"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 394 · prototype

```
NtpTime remote_sender_ntp_time_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Received sender report.
```

<a id="sym-2013449"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 395 · prototype

```
uint32_t remote_sender_rtp_time_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013450"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 397 · prototype

```
NtpTime last_received_sr_ntp_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
When did we receive the last send report.
```

<a id="sym-2013451"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 398 · prototype

```
uint32_t remote_sender_packet_count_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013452"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 399 · prototype

```
uint64_t remote_sender_octet_count_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013453"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 400 · prototype

```
uint64_t remote_sender_reports_count_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013454"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 404 · prototype

```
std::list<RrtrInformation> received_rrtrs_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013455"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 407 · prototype

```
flat_map<uint32_t,std::list<RrtrInformation>::iterator> received_rrtrs_ssrc_it_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013456"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 410 · prototype

```
bool xr_rrtr_status_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Estimated rtt, zero when there is no valid estimate.
```

<a id="sym-2013457"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 413 · prototype

```
int64_t oldest_tmmbr_info_ms_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013458"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 416 · prototype

```
flat_map<uint32_t,TmmbrInformation> tmmbr_infos_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013459"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 419 · prototype

```
flat_map<uint32_t,RttStats> rtts_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Round-Trip Time per remote sender ssrc.
```

<a id="sym-2013460"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 422 · prototype

```
flat_map<uint32_t,NonSenderRttStats> non_sender_rtts_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013461"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 426 · prototype

```
flat_map<uint32_t,ReportBlockData> received_report_blocks_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013462"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 428 · prototype

```
flat_map<uint32_t,LastFirStatus> last_fir_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013463"></a>

## webrtc::RTCPReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_receiver.h, строка 431 · prototype

```
Timestamp last_received_rb_ webrtc::RTCPReceiver::RTC_GUARDED_BY(rtcp_receiver_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The last time we received an RTCP Report block for this module.
```

<a id="sym-2013464"></a>

## webrtc::RTCPSender::Configuration::FromRtpRtcpConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 51 · prototype

```
Configuration webrtc::RTCPSender::Configuration::FromRtpRtcpConfiguration(const RtpRtcpInterface::Configuration & config)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/11581): Remove this temporary conversion utility
once rtc_rtcp_impl.cc/h are gone.
```

<a id="sym-2013465"></a>

## webrtc::RTCPSender::FeedbackState::FeedbackState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 86 · prototype

```
webrtc::RTCPSender::FeedbackState::FeedbackState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013466"></a>

## webrtc::RTCPSender::FeedbackState::FeedbackState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 87 · prototype

```
webrtc::RTCPSender::FeedbackState::FeedbackState(const FeedbackState &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013467"></a>

## webrtc::RTCPSender::FeedbackState::FeedbackState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 88 · prototype

```
webrtc::RTCPSender::FeedbackState::FeedbackState(FeedbackState &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013468"></a>

## webrtc::RTCPSender::FeedbackState::~FeedbackState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 90 · prototype

```
webrtc::RTCPSender::FeedbackState::~FeedbackState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013469"></a>

## webrtc::RTCPSender::RTCPSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 106 · prototype

```
webrtc::RTCPSender::RTCPSender(Configuration config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013470"></a>

## webrtc::RTCPSender::RTCPSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 108 · prototype

```
webrtc::RTCPSender::RTCPSender()
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013471"></a>

## webrtc::RTCPSender::RTCPSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 109 · prototype

```
webrtc::RTCPSender::RTCPSender(const RTCPSender &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013472"></a>

## webrtc::RTCPSender::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 110 · prototype

```
RTCPSender & webrtc::RTCPSender::operator =(const RTCPSender &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013473"></a>

## webrtc::RTCPSender::~RTCPSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 112 · prototype

```
webrtc::RTCPSender::~RTCPSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013474"></a>

## webrtc::RTCPSender::Status

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 114 · prototype

```
RtcpMode webrtc::RTCPSender::Status() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013475"></a>

## webrtc::RTCPSender::SetRTCPStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 115 · prototype

```
void webrtc::RTCPSender::SetRTCPStatus(RtcpMode method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013476"></a>

## webrtc::RTCPSender::Sending

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 117 · prototype

```
bool webrtc::RTCPSender::Sending() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013477"></a>

## webrtc::RTCPSender::SetSendingStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 118 · prototype

```
void webrtc::RTCPSender::SetSendingStatus(const FeedbackState & feedback_state,bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013478"></a>

## webrtc::RTCPSender::SetNonSenderRttMeasurement

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 122 · prototype

```
void webrtc::RTCPSender::SetNonSenderRttMeasurement(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013479"></a>

## webrtc::RTCPSender::SetTimestampOffset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 125 · prototype

```
void webrtc::RTCPSender::SetTimestampOffset(uint32_t timestamp_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013480"></a>

## webrtc::RTCPSender::SetLastRtpTime

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 128 · prototype

```
void webrtc::RTCPSender::SetLastRtpTime(uint32_t rtp_timestamp,absl::optional<Timestamp> capture_time,absl::optional<int8_t> payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013481"></a>

## webrtc::RTCPSender::SetRtpClockRate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 133 · prototype

```
void webrtc::RTCPSender::SetRtpClockRate(int8_t payload_type,int rtp_clock_rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013482"></a>

## webrtc::RTCPSender::SSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 136 · prototype

```
uint32_t webrtc::RTCPSender::SSRC() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013483"></a>

## webrtc::RTCPSender::SetSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 137 · prototype

```
void webrtc::RTCPSender::SetSsrc(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013484"></a>

## webrtc::RTCPSender::SetRemoteSSRC

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 139 · prototype

```
void webrtc::RTCPSender::SetRemoteSSRC(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013485"></a>

## webrtc::RTCPSender::SetCNAME

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 141 · prototype

```
int32_t webrtc::RTCPSender::SetCNAME(absl::string_view cName)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013486"></a>

## webrtc::RTCPSender::TimeToSendRTCPReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 144 · prototype

```
bool webrtc::RTCPSender::TimeToSendRTCPReport(bool sendKeyframeBeforeRTP=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013487"></a>

## webrtc::RTCPSender::SendRTCP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 147 · prototype

```
int32_t webrtc::RTCPSender::SendRTCP(const FeedbackState & feedback_state,RTCPPacketType packetType,int32_t nackSize=0,const uint16_t * nackList=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013488"></a>

## webrtc::RTCPSender::SendLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 153 · prototype

```
int32_t webrtc::RTCPSender::SendLossNotification(const FeedbackState & feedback_state,uint16_t last_decoded_seq_num,uint16_t last_received_seq_num,bool decodability_flag,bool buffering_allowed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013489"></a>

## webrtc::RTCPSender::SetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 160 · prototype

```
void webrtc::RTCPSender::SetRemb(int64_t bitrate_bps,std::vector<uint32_t> ssrcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013490"></a>

## webrtc::RTCPSender::UnsetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 163 · prototype

```
void webrtc::RTCPSender::UnsetRemb()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013491"></a>

## webrtc::RTCPSender::TMMBR

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 165 · prototype

```
bool webrtc::RTCPSender::TMMBR() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013492"></a>

## webrtc::RTCPSender::SetMaxRtpPacketSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 167 · prototype

```
void webrtc::RTCPSender::SetMaxRtpPacketSize(size_t max_packet_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013493"></a>

## webrtc::RTCPSender::SetTmmbn

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 170 · prototype

```
void webrtc::RTCPSender::SetTmmbn(std::vector<rtcp::TmmbItem> bounding_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013494"></a>

## webrtc::RTCPSender::SetCsrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 173 · prototype

```
void webrtc::RTCPSender::SetCsrcs(const std::vector<uint32_t> & csrcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013495"></a>

## webrtc::RTCPSender::SetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 176 · prototype

```
void webrtc::RTCPSender::SetTargetBitrate(unsigned int target_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013496"></a>

## webrtc::RTCPSender::SetVideoBitrateAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 178 · prototype

```
void webrtc::RTCPSender::SetVideoBitrateAllocation(const VideoBitrateAllocation & bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013497"></a>

## webrtc::RTCPSender::SendCombinedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 180 · prototype

```
void webrtc::RTCPSender::SendCombinedRtcpPacket(std::vector<std::unique_ptr<rtcp::RtcpPacket>> rtcp_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013498"></a>

## webrtc::RTCPSender::ComputeCompoundRTCPPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 188 · prototype

```
absl::optional<int32_t> webrtc::RTCPSender::ComputeCompoundRTCPPacket(const FeedbackState & feedback_state,RTCPPacketType packet_type,int32_t nack_size,const uint16_t * nack_list,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013499"></a>

## webrtc::RTCPSender::PrepareReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 196 · prototype

```
void webrtc::RTCPSender::PrepareReport(const FeedbackState & feedback_state)
```

Комментарий исходника

```
Determine which RTCP messages should be sent and setup flags.
```

<a id="sym-2013500"></a>

## webrtc::RTCPSender::CreateReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 199 · prototype

```
std::vector<rtcp::ReportBlock> webrtc::RTCPSender::CreateReportBlocks(const FeedbackState & feedback_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013501"></a>

## webrtc::RTCPSender::BuildSR

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 203 · prototype

```
void webrtc::RTCPSender::BuildSR(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013502"></a>

## webrtc::RTCPSender::BuildRR

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 205 · prototype

```
void webrtc::RTCPSender::BuildRR(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013503"></a>

## webrtc::RTCPSender::BuildSDES

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 207 · prototype

```
void webrtc::RTCPSender::BuildSDES(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013504"></a>

## webrtc::RTCPSender::BuildPLI

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 209 · prototype

```
void webrtc::RTCPSender::BuildPLI(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013505"></a>

## webrtc::RTCPSender::BuildREMB

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 211 · prototype

```
void webrtc::RTCPSender::BuildREMB(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013506"></a>

## webrtc::RTCPSender::BuildTMMBR

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 213 · prototype

```
void webrtc::RTCPSender::BuildTMMBR(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013507"></a>

## webrtc::RTCPSender::BuildTMMBN

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 215 · prototype

```
void webrtc::RTCPSender::BuildTMMBN(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013508"></a>

## webrtc::RTCPSender::BuildAPP

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 217 · prototype

```
void webrtc::RTCPSender::BuildAPP(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013509"></a>

## webrtc::RTCPSender::BuildLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 219 · prototype

```
void webrtc::RTCPSender::BuildLossNotification(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013510"></a>

## webrtc::RTCPSender::BuildExtendedReports

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 221 · prototype

```
void webrtc::RTCPSender::BuildExtendedReports(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013511"></a>

## webrtc::RTCPSender::BuildBYE

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 223 · prototype

```
void webrtc::RTCPSender::BuildBYE(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013512"></a>

## webrtc::RTCPSender::BuildFIR

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 225 · prototype

```
void webrtc::RTCPSender::BuildFIR(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013513"></a>

## webrtc::RTCPSender::BuildNACK

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 227 · prototype

```
void webrtc::RTCPSender::BuildNACK(const RtcpContext & context,PacketSender & sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013514"></a>

## webrtc::RTCPSender::SetNextRtcpSendEvaluationDuration

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 231 · prototype

```
void webrtc::RTCPSender::SetNextRtcpSendEvaluationDuration(TimeDelta duration)
```

Комментарий исходника

```
`duration` being TimeDelta::Zero() means schedule immediately.
```

<a id="sym-2013515"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 239 · prototype

```
uint32_t ssrc_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
TODO(bugs.webrtc.org/11581): `mutex_rtcp_sender_` shouldn't be required if
we consistently run network related operations on the network thread.
This is currently not possible due to callbacks from the process thread in
ModuleRtpRtcpImpl2.
```

<a id="sym-2013516"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 241 · prototype

```
Random random_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013517"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 242 · prototype

```
RtcpMode method_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013518"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 254 · prototype

```
bool sending_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013519"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 257 · prototype

```
absl::optional<Timestamp> next_time_to_send_rtcp_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013520"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 259 · prototype

```
uint32_t timestamp_offset_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013521"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 260 · prototype

```
uint32_t last_rtp_timestamp_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013522"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 262 · prototype

```
absl::optional<Timestamp> last_frame_capture_time_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013523"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 264 · prototype

```
uint32_t remote_ssrc_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
SSRC that we receive on our RTP channel
```

<a id="sym-2013524"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 265 · prototype

```
std::string cname_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013525"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 268 · prototype

```
ReceiveStatisticsProvider * receive_statistics_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013526"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 271 · prototype

```
std::vector<uint32_t> csrcs_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
send CSRCs
```

<a id="sym-2013527"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 274 · prototype

```
uint8_t sequence_number_fir_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Full intra request
```

<a id="sym-2013528"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 276 · prototype

```
rtcp::LossNotification loss_notification_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013529"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 279 · prototype

```
int64_t remb_bitrate_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
REMB
```

<a id="sym-2013530"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 280 · prototype

```
std::vector<uint32_t> remb_ssrcs_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013531"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 282 · prototype

```
std::vector<rtcp::TmmbItem> tmmbn_to_send_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013532"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 283 · prototype

```
uint32_t tmmbr_send_bps_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013533"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 284 · prototype

```
uint32_t packet_oh_send_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013534"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 285 · prototype

```
size_t max_packet_size_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013535"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 289 · prototype

```
bool xr_send_receiver_reference_time_enabled_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013536"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 292 · prototype

```
RtcpPacketTypeCounter packet_type_counter_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013537"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 294 · prototype

```
RtcpNackStats nack_stats_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013538"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 297 · prototype

```
VideoBitrateAllocation video_bitrate_allocation_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013539"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 298 · prototype

```
bool send_video_bitrate_allocation_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013540"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 300 · prototype

```
std::map<int8_t,int> rtp_clock_rates_khz_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013541"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 301 · prototype

```
int8_t last_payload_type_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013542"></a>

## webrtc::RTCPSender::CheckAndUpdateLayerStructure

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 303 · prototype

```
absl::optional<VideoBitrateAllocation> webrtc::RTCPSender::CheckAndUpdateLayerStructure(const VideoBitrateAllocation & bitrate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013543"></a>

## webrtc::RTCPSender::SetFlag

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 307 · prototype

```
void webrtc::RTCPSender::SetFlag(uint32_t type,bool is_volatile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013544"></a>

## webrtc::RTCPSender::IsFlagPresent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 309 · prototype

```
bool webrtc::RTCPSender::IsFlagPresent(uint32_t type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013545"></a>

## webrtc::RTCPSender::ConsumeFlag

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 311 · prototype

```
bool webrtc::RTCPSender::ConsumeFlag(uint32_t type,bool forced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013546"></a>

## webrtc::RTCPSender::AllVolatileFlagsConsumed

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 313 · prototype

```
bool webrtc::RTCPSender::AllVolatileFlagsConsumed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013547"></a>

## webrtc::RTCPSender::ReportFlag::ReportFlag

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 316 · function

```
webrtc::RTCPSender::ReportFlag::ReportFlag(uint32_t type,bool is_volatile)
```

AST · строки 316–317

```
317 Инициализирует — : type(type), is_volatile(is_volatile)
317 Пустое тело функции.
```

<a id="sym-2013548"></a>

## webrtc::RTCPSender::ReportFlag::operator <

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 318 · function

```
bool webrtc::RTCPSender::ReportFlag::operator <(const ReportFlag & flag) const
```

Результат определяет оператор < для левого операнда type и правого операнда flag.type.

AST · строки 318–318

```
318 Возвращает type < flag.type
```

<a id="sym-2013549"></a>

## webrtc::RTCPSender::ReportFlag::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 319 · function

```
bool webrtc::RTCPSender::ReportFlag::operator ==(const ReportFlag & flag) const
```

Результат определяет оператор == для левого операнда type и правого операнда flag.type.

AST · строки 319–319

```
319 Возвращает type == flag.type
```

<a id="sym-2013550"></a>

## webrtc::RTCPSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_sender.h, строка 324 · prototype

```
std::set<ReportFlag> report_flags_ webrtc::RTCPSender::RTC_GUARDED_BY(mutex_rtcp_sender_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013551"></a>

## webrtc::RtcpTransceiver::RtcpTransceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 32 · prototype

```
webrtc::RtcpTransceiver::RtcpTransceiver(const RtcpTransceiverConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013552"></a>

## webrtc::RtcpTransceiver::RtcpTransceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 33 · prototype

```
webrtc::RtcpTransceiver::RtcpTransceiver(const RtcpTransceiver &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013553"></a>

## webrtc::RtcpTransceiver::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 34 · prototype

```
RtcpTransceiver & webrtc::RtcpTransceiver::operator =(const RtcpTransceiver &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013554"></a>

## webrtc::RtcpTransceiver::Stop

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 47 · prototype

```
void webrtc::RtcpTransceiver::Stop(absl::AnyInvocable<void ()&&> on_destroyed)
```

Комментарий исходника

```
Start asynchronious destruction of the RtcpTransceiver.
It is safe to call destructor right after Stop exits.
No other methods can be called.
Note that interfaces provided in constructor or registered with AddObserver
still might be used by the transceiver on the task queue
until `on_destroyed` runs.
```

<a id="sym-2013555"></a>

## webrtc::RtcpTransceiver::AddMediaReceiverRtcpObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 51 · prototype

```
void webrtc::RtcpTransceiver::AddMediaReceiverRtcpObserver(uint32_t remote_ssrc,MediaReceiverRtcpObserver * observer)
```

Комментарий исходника

```
Registers observer to be notified about incoming rtcp packets.
Calls to observer will be done on the `config.task_queue`.
```

<a id="sym-2013556"></a>

## webrtc::RtcpTransceiver::RemoveMediaReceiverRtcpObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 55 · prototype

```
void webrtc::RtcpTransceiver::RemoveMediaReceiverRtcpObserver(uint32_t remote_ssrc,MediaReceiverRtcpObserver * observer,absl::AnyInvocable<void ()&&> on_removed)
```

Комментарий исходника

```
Deregisters the observer. Might return before observer is deregistered.
Runs `on_removed` when observer is deregistered.
```

<a id="sym-2013557"></a>

## webrtc::RtcpTransceiver::SetReadyToSend

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 63 · prototype

```
void webrtc::RtcpTransceiver::SetReadyToSend(bool ready)
```

Комментарий исходника

```
Enables/disables sending rtcp packets eventually.
Packets may be sent after the SetReadyToSend(false) returns, but no new
packets will be scheduled.
```

<a id="sym-2013558"></a>

## webrtc::RtcpTransceiver::ReceivePacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 66 · prototype

```
void webrtc::RtcpTransceiver::ReceivePacket(rtc::CopyOnWriteBuffer packet)
```

Комментарий исходника

```
Handles incoming rtcp packets.
```

<a id="sym-2013559"></a>

## webrtc::RtcpTransceiver::SendCompoundPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 69 · prototype

```
void webrtc::RtcpTransceiver::SendCompoundPacket()
```

Комментарий исходника

```
Sends RTCP packets starting with a sender or receiver report.
```

<a id="sym-2013560"></a>

## webrtc::RtcpTransceiver::SetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 74 · prototype

```
void webrtc::RtcpTransceiver::SetRemb(int64_t bitrate_bps,std::vector<uint32_t> ssrcs)
```

Комментарий исходника

```
(REMB) Receiver Estimated Max Bitrate.
Includes REMB in following compound packets and sends a REMB message
immediately if 'RtcpTransceiverConfig::send_remb_on_change' is set.
```

<a id="sym-2013561"></a>

## webrtc::RtcpTransceiver::UnsetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 76 · prototype

```
void webrtc::RtcpTransceiver::UnsetRemb()
```

Комментарий исходника

```
Stops sending REMB in following compound packets.
```

<a id="sym-2013562"></a>

## webrtc::RtcpTransceiver::SendCombinedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 81 · prototype

```
void webrtc::RtcpTransceiver::SendCombinedRtcpPacket(std::vector<std::unique_ptr<rtcp::RtcpPacket>> rtcp_packets)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/8239): Remove SendCombinedRtcpPacket
and move generating of the TransportFeedback message inside
RtcpTransceiverImpl when there is one RtcpTransceiver per rtp transport.
```

<a id="sym-2013563"></a>

## webrtc::RtcpTransceiver::SendNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 85 · prototype

```
void webrtc::RtcpTransceiver::SendNack(uint32_t ssrc,std::vector<uint16_t> sequence_numbers)
```

Комментарий исходника

```
Reports missing packets, https://tools.ietf.org/html/rfc4585#section-6.2.1
```

<a id="sym-2013564"></a>

## webrtc::RtcpTransceiver::SendPictureLossIndication

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 89 · prototype

```
void webrtc::RtcpTransceiver::SendPictureLossIndication(uint32_t ssrc)
```

Комментарий исходника

```
Requests new key frame.
using PLI, https://tools.ietf.org/html/rfc4585#section-6.3.1.1
```

<a id="sym-2013565"></a>

## webrtc::RtcpTransceiver::SendFullIntraRequest

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 92 · prototype

```
void webrtc::RtcpTransceiver::SendFullIntraRequest(std::vector<uint32_t> ssrcs)
```

Комментарий исходника

```
using FIR, https://tools.ietf.org/html/rfc5104#section-4.3.1.2
Use the SendFullIntraRequest(ssrcs, true) instead.
```

<a id="sym-2013566"></a>

## webrtc::RtcpTransceiver::SendFullIntraRequest

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver.h, строка 95 · prototype

```
void webrtc::RtcpTransceiver::SendFullIntraRequest(std::vector<uint32_t> ssrcs,bool new_request)
```

Комментарий исходника

```
If new_request is true then requested sequence no. will increase for each
requested ssrc.
```

<a id="sym-2013567"></a>

## webrtc::NetworkLinkRtcpObserver::~NetworkLinkRtcpObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 40 · prototype

```
webrtc::NetworkLinkRtcpObserver::~NetworkLinkRtcpObserver()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013568"></a>

## webrtc::NetworkLinkRtcpObserver::OnTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 42 · function

```
void webrtc::NetworkLinkRtcpObserver::OnTransportFeedback(Timestamp receive_time,const rtcp::TransportFeedback & feedback)
```

AST · строки 42–43

```
43 Пустое тело функции.
```

<a id="sym-2013569"></a>

## webrtc::NetworkLinkRtcpObserver::OnReceiverEstimatedMaxBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 44 · function

```
void webrtc::NetworkLinkRtcpObserver::OnReceiverEstimatedMaxBitrate(Timestamp receive_time,DataRate bitrate)
```

AST · строки 44–45

```
45 Пустое тело функции.
```

<a id="sym-2013570"></a>

## webrtc::NetworkLinkRtcpObserver::OnReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 46 · function

```
void webrtc::NetworkLinkRtcpObserver::OnReportBlocks(Timestamp receive_time,rtc::ArrayView<const rtcp::ReportBlock> report_blocks)
```

AST · строки 46–48

```
48 Пустое тело функции.
```

<a id="sym-2013571"></a>

## webrtc::NetworkLinkRtcpObserver::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 49 · function

```
void webrtc::NetworkLinkRtcpObserver::OnRttUpdate(Timestamp receive_time,TimeDelta rtt)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-2013572"></a>

## webrtc::MediaReceiverRtcpObserver::~MediaReceiverRtcpObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 57 · prototype

```
webrtc::MediaReceiverRtcpObserver::~MediaReceiverRtcpObserver()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013573"></a>

## webrtc::MediaReceiverRtcpObserver::OnSenderReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 59 · function

```
void webrtc::MediaReceiverRtcpObserver::OnSenderReport(uint32_t sender_ssrc,NtpTime ntp_time,uint32_t rtp_time)
```

AST · строки 59–61

```
61 Пустое тело функции.
```

<a id="sym-2013574"></a>

## webrtc::MediaReceiverRtcpObserver::OnBye

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 62 · function

```
void webrtc::MediaReceiverRtcpObserver::OnBye(uint32_t sender_ssrc)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-2013575"></a>

## webrtc::MediaReceiverRtcpObserver::OnBitrateAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 63 · function

```
void webrtc::MediaReceiverRtcpObserver::OnBitrateAllocation(uint32_t sender_ssrc,const VideoBitrateAllocation & allocation)
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-2013576"></a>

## webrtc::RtpStreamRtcpHandler::~RtpStreamRtcpHandler

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 70 · prototype

```
webrtc::RtpStreamRtcpHandler::~RtpStreamRtcpHandler()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013577"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::RtpStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 75 · prototype

```
webrtc::RtpStreamRtcpHandler::RtpStats::RtpStats()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013578"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::RtpStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 76 · prototype

```
webrtc::RtpStreamRtcpHandler::RtpStats::RtpStats(const RtpStats &)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013579"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 77 · prototype

```
RtpStats & webrtc::RtpStreamRtcpHandler::RtpStats::operator =(const RtpStats &)
```

Явное объявление · строки 77–77

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2013580"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::~RtpStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 78 · prototype

```
webrtc::RtpStreamRtcpHandler::RtpStats::~RtpStats()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013581"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::num_sent_packets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 80 · function

```
size_t webrtc::RtpStreamRtcpHandler::RtpStats::num_sent_packets() const
```

AST · строки 80–80

```
80 Возвращает num_sent_packets_
```

<a id="sym-2013582"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::num_sent_bytes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 81 · function

```
size_t webrtc::RtpStreamRtcpHandler::RtpStats::num_sent_bytes() const
```

AST · строки 81–81

```
81 Возвращает num_sent_bytes_
```

<a id="sym-2013583"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::last_capture_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 82 · function

```
Timestamp webrtc::RtpStreamRtcpHandler::RtpStats::last_capture_time() const
```

AST · строки 82–82

```
82 Возвращает last_capture_time_
```

<a id="sym-2013584"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::last_rtp_timestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 83 · function

```
uint32_t webrtc::RtpStreamRtcpHandler::RtpStats::last_rtp_timestamp() const
```

AST · строки 83–83

```
83 Возвращает last_rtp_timestamp_
```

<a id="sym-2013585"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::last_clock_rate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 84 · function

```
int webrtc::RtpStreamRtcpHandler::RtpStats::last_clock_rate() const
```

AST · строки 84–84

```
84 Возвращает last_clock_rate_
```

<a id="sym-2013586"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::set_num_sent_packets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 86 · function

```
void webrtc::RtpStreamRtcpHandler::RtpStats::set_num_sent_packets(size_t v)
```

Выполняет присваивание num_sent_packets_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в num_sent_packets_ значение v
```

<a id="sym-2013587"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::set_num_sent_bytes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 87 · function

```
void webrtc::RtpStreamRtcpHandler::RtpStats::set_num_sent_bytes(size_t v)
```

Выполняет присваивание num_sent_bytes_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в num_sent_bytes_ значение v
```

<a id="sym-2013588"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::set_last_capture_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 88 · function

```
void webrtc::RtpStreamRtcpHandler::RtpStats::set_last_capture_time(Timestamp v)
```

Выполняет присваивание last_capture_time_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в last_capture_time_ значение v
```

<a id="sym-2013589"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::set_last_rtp_timestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 89 · function

```
void webrtc::RtpStreamRtcpHandler::RtpStats::set_last_rtp_timestamp(uint32_t v)
```

Выполняет присваивание last_rtp_timestamp_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в last_rtp_timestamp_ значение v
```

<a id="sym-2013590"></a>

## webrtc::RtpStreamRtcpHandler::RtpStats::set_last_clock_rate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 90 · function

```
void webrtc::RtpStreamRtcpHandler::RtpStats::set_last_clock_rate(int v)
```

Выполняет присваивание last_clock_rate_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в last_clock_rate_ значение v
```

<a id="sym-2013591"></a>

## webrtc::RtpStreamRtcpHandler::SentStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 99 · prototype

```
RtpStats webrtc::RtpStreamRtcpHandler::SentStats()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013592"></a>

## webrtc::RtpStreamRtcpHandler::OnNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 101 · function

```
void webrtc::RtpStreamRtcpHandler::OnNack(uint32_t sender_ssrc,rtc::ArrayView<const uint16_t> sequence_numbers)
```

AST · строки 101–102

```
102 Пустое тело функции.
```

<a id="sym-2013593"></a>

## webrtc::RtpStreamRtcpHandler::OnFir

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 103 · function

```
void webrtc::RtpStreamRtcpHandler::OnFir(uint32_t sender_ssrc)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-2013594"></a>

## webrtc::RtpStreamRtcpHandler::OnPli

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 104 · function

```
void webrtc::RtpStreamRtcpHandler::OnPli(uint32_t sender_ssrc)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-2013595"></a>

## webrtc::RtpStreamRtcpHandler::OnReportBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 105 · function

```
void webrtc::RtpStreamRtcpHandler::OnReportBlock(uint32_t sender_ssrc,const rtcp::ReportBlock & report_block)
```

AST · строки 105–106

```
106 Пустое тело функции.
```

<a id="sym-2013596"></a>

## webrtc::RtcpTransceiverConfig::RtcpTransceiverConfig

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 110 · prototype

```
webrtc::RtcpTransceiverConfig::RtcpTransceiverConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013597"></a>

## webrtc::RtcpTransceiverConfig::RtcpTransceiverConfig

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 111 · prototype

```
webrtc::RtcpTransceiverConfig::RtcpTransceiverConfig(const RtcpTransceiverConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013598"></a>

## webrtc::RtcpTransceiverConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 112 · prototype

```
RtcpTransceiverConfig & webrtc::RtcpTransceiverConfig::operator =(const RtcpTransceiverConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013599"></a>

## webrtc::RtcpTransceiverConfig::~RtcpTransceiverConfig

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 113 · prototype

```
webrtc::RtcpTransceiverConfig::~RtcpTransceiverConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013600"></a>

## webrtc::RtcpTransceiverConfig::Validate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_config.h, строка 117 · prototype

```
bool webrtc::RtcpTransceiverConfig::Validate() const
```

Комментарий исходника

```
Logs the error and returns false if configuration miss key objects or
is inconsistant. May log warnings.
```

<a id="sym-2013601"></a>

## webrtc::RtcpTransceiverImpl::RtcpTransceiverImpl

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 39 · prototype

```
webrtc::RtcpTransceiverImpl::RtcpTransceiverImpl(const RtcpTransceiverConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013602"></a>

## webrtc::RtcpTransceiverImpl::RtcpTransceiverImpl

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 40 · prototype

```
webrtc::RtcpTransceiverImpl::RtcpTransceiverImpl(const RtcpTransceiverImpl &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013603"></a>

## webrtc::RtcpTransceiverImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 41 · prototype

```
RtcpTransceiverImpl & webrtc::RtcpTransceiverImpl::operator =(const RtcpTransceiverImpl &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013604"></a>

## webrtc::RtcpTransceiverImpl::~RtcpTransceiverImpl

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 42 · prototype

```
webrtc::RtcpTransceiverImpl::~RtcpTransceiverImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013605"></a>

## webrtc::RtcpTransceiverImpl::StopPeriodicTask

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 44 · function

```
void webrtc::RtcpTransceiverImpl::StopPeriodicTask()
```

Передаёт управление periodic_task_handle_.Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает periodic_task_handle_.Stop()
```

<a id="sym-2013606"></a>

## webrtc::RtcpTransceiverImpl::AddMediaReceiverRtcpObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 46 · prototype

```
void webrtc::RtcpTransceiverImpl::AddMediaReceiverRtcpObserver(uint32_t remote_ssrc,MediaReceiverRtcpObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013607"></a>

## webrtc::RtcpTransceiverImpl::RemoveMediaReceiverRtcpObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 48 · prototype

```
void webrtc::RtcpTransceiverImpl::RemoveMediaReceiverRtcpObserver(uint32_t remote_ssrc,MediaReceiverRtcpObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013608"></a>

## webrtc::RtcpTransceiverImpl::AddMediaSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 53 · prototype

```
bool webrtc::RtcpTransceiverImpl::AddMediaSender(uint32_t local_ssrc,RtpStreamRtcpHandler * handler)
```

Комментарий исходника

```
Returns false on failure, e.g. when there is already an handler for the
`local_ssrc`.
```

<a id="sym-2013609"></a>

## webrtc::RtcpTransceiverImpl::RemoveMediaSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 54 · prototype

```
bool webrtc::RtcpTransceiverImpl::RemoveMediaSender(uint32_t local_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013610"></a>

## webrtc::RtcpTransceiverImpl::SetReadyToSend

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 56 · prototype

```
void webrtc::RtcpTransceiverImpl::SetReadyToSend(bool ready)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013611"></a>

## webrtc::RtcpTransceiverImpl::ReceivePacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 58 · prototype

```
void webrtc::RtcpTransceiverImpl::ReceivePacket(rtc::ArrayView<const uint8_t> packet,Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013612"></a>

## webrtc::RtcpTransceiverImpl::SendCompoundPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 60 · prototype

```
void webrtc::RtcpTransceiverImpl::SendCompoundPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013613"></a>

## webrtc::RtcpTransceiverImpl::SetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 62 · prototype

```
void webrtc::RtcpTransceiverImpl::SetRemb(int64_t bitrate_bps,std::vector<uint32_t> ssrcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013614"></a>

## webrtc::RtcpTransceiverImpl::UnsetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 63 · prototype

```
void webrtc::RtcpTransceiverImpl::UnsetRemb()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013615"></a>

## webrtc::RtcpTransceiverImpl::sender_ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 65 · function

```
uint32_t webrtc::RtcpTransceiverImpl::sender_ssrc() const
```

AST · строки 65–65

```
65 Возвращает config_.feedback_ssrc
```

<a id="sym-2013616"></a>

## webrtc::RtcpTransceiverImpl::SendRawPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 66 · prototype

```
void webrtc::RtcpTransceiverImpl::SendRawPacket(rtc::ArrayView<const uint8_t> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013617"></a>

## webrtc::RtcpTransceiverImpl::SendNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 68 · prototype

```
void webrtc::RtcpTransceiverImpl::SendNack(uint32_t ssrc,std::vector<uint16_t> sequence_numbers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013618"></a>

## webrtc::RtcpTransceiverImpl::SendPictureLossIndication

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 70 · prototype

```
void webrtc::RtcpTransceiverImpl::SendPictureLossIndication(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013619"></a>

## webrtc::RtcpTransceiverImpl::SendFullIntraRequest

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 73 · prototype

```
void webrtc::RtcpTransceiverImpl::SendFullIntraRequest(rtc::ArrayView<const uint32_t> ssrcs,bool new_request)
```

Комментарий исходника

```
If new_request is true then requested sequence no. will increase for each
requested ssrc.
```

<a id="sym-2013620"></a>

## webrtc::RtcpTransceiverImpl::SendCombinedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 78 · prototype

```
void webrtc::RtcpTransceiverImpl::SendCombinedRtcpPacket(std::vector<std::unique_ptr<rtcp::RtcpPacket>> rtcp_packets)
```

Комментарий исходника

```
SendCombinedRtcpPacket ignores rtcp mode and does not send a compound
message. https://tools.ietf.org/html/rfc4585#section-3.1
```

<a id="sym-2013621"></a>

## webrtc::RtcpTransceiverImpl::HandleReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 93 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleReceivedPacket(const rtcp::CommonHeader & rtcp_packet_header,Timestamp now,std::vector<rtcp::ReportBlock> & report_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013622"></a>

## webrtc::RtcpTransceiverImpl::HandleBye

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 97 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleBye(const rtcp::CommonHeader & rtcp_packet_header)
```

Комментарий исходника

```
Individual rtcp packet handlers.
```

<a id="sym-2013623"></a>

## webrtc::RtcpTransceiverImpl::HandleSenderReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 98 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleSenderReport(const rtcp::CommonHeader & rtcp_packet_header,Timestamp now,std::vector<rtcp::ReportBlock> & report_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013624"></a>

## webrtc::RtcpTransceiverImpl::HandleReceiverReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 101 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleReceiverReport(const rtcp::CommonHeader & rtcp_packet_header,std::vector<rtcp::ReportBlock> & report_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013625"></a>

## webrtc::RtcpTransceiverImpl::CallbackOnReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 103 · prototype

```
void webrtc::RtcpTransceiverImpl::CallbackOnReportBlocks(uint32_t sender_ssrc,rtc::ArrayView<const rtcp::ReportBlock> report_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013626"></a>

## webrtc::RtcpTransceiverImpl::HandlePayloadSpecificFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 106 · prototype

```
void webrtc::RtcpTransceiverImpl::HandlePayloadSpecificFeedback(const rtcp::CommonHeader & rtcp_packet_header,Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013627"></a>

## webrtc::RtcpTransceiverImpl::HandleRtpFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 109 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleRtpFeedback(const rtcp::CommonHeader & rtcp_packet_header,Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013628"></a>

## webrtc::RtcpTransceiverImpl::HandleFir

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 111 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleFir(const rtcp::CommonHeader & rtcp_packet_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013629"></a>

## webrtc::RtcpTransceiverImpl::HandlePli

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 112 · prototype

```
void webrtc::RtcpTransceiverImpl::HandlePli(const rtcp::CommonHeader & rtcp_packet_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013630"></a>

## webrtc::RtcpTransceiverImpl::HandleRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 113 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleRemb(const rtcp::CommonHeader & rtcp_packet_header,Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013631"></a>

## webrtc::RtcpTransceiverImpl::HandleNack

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 114 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleNack(const rtcp::CommonHeader & rtcp_packet_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013632"></a>

## webrtc::RtcpTransceiverImpl::HandleTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 115 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleTransportFeedback(const rtcp::CommonHeader & rtcp_packet_header,Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013633"></a>

## webrtc::RtcpTransceiverImpl::HandleExtendedReports

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 117 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleExtendedReports(const rtcp::CommonHeader & rtcp_packet_header,Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013634"></a>

## webrtc::RtcpTransceiverImpl::HandleDlrr

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 120 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleDlrr(const rtcp::Dlrr & dlrr,Timestamp now)
```

Комментарий исходника

```
Extended Reports blocks handlers.
```

<a id="sym-2013635"></a>

## webrtc::RtcpTransceiverImpl::HandleTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 121 · prototype

```
void webrtc::RtcpTransceiverImpl::HandleTargetBitrate(const rtcp::TargetBitrate & target_bitrate,uint32_t remote_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013636"></a>

## webrtc::RtcpTransceiverImpl::ProcessReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 123 · prototype

```
void webrtc::RtcpTransceiverImpl::ProcessReportBlocks(Timestamp now,rtc::ArrayView<const rtcp::ReportBlock> report_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013637"></a>

## webrtc::RtcpTransceiverImpl::ReschedulePeriodicCompoundPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 127 · prototype

```
void webrtc::RtcpTransceiverImpl::ReschedulePeriodicCompoundPackets()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013638"></a>

## webrtc::RtcpTransceiverImpl::SchedulePeriodicCompoundPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 128 · prototype

```
void webrtc::RtcpTransceiverImpl::SchedulePeriodicCompoundPackets(TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013639"></a>

## webrtc::RtcpTransceiverImpl::FillReports

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 137 · prototype

```
std::vector<uint32_t> webrtc::RtcpTransceiverImpl::FillReports(Timestamp now,ReservedBytes reserved_bytes,PacketSender & rtcp_sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013640"></a>

## webrtc::RtcpTransceiverImpl::CreateCompoundPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 143 · prototype

```
void webrtc::RtcpTransceiverImpl::CreateCompoundPacket(Timestamp now,size_t reserved_bytes,PacketSender & rtcp_sender)
```

Комментарий исходника

```
Creates compound RTCP packet, as defined in
https://tools.ietf.org/html/rfc5506#section-2
```

<a id="sym-2013641"></a>

## webrtc::RtcpTransceiverImpl::SendPeriodicCompoundPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 148 · prototype

```
void webrtc::RtcpTransceiverImpl::SendPeriodicCompoundPacket()
```

Комментарий исходника

```
Sends RTCP packets.
```

<a id="sym-2013642"></a>

## webrtc::RtcpTransceiverImpl::SendImmediateFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 149 · prototype

```
void webrtc::RtcpTransceiverImpl::SendImmediateFeedback(const rtcp::RtcpPacket & rtcp_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013643"></a>

## webrtc::RtcpTransceiverImpl::CreateReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtcp_transceiver_impl.h, строка 151 · prototype

```
std::vector<rtcp::ReportBlock> webrtc::RtcpTransceiverImpl::CreateReportBlocks(Timestamp now,size_t num_max_blocks)
```

Комментарий исходника

```
Generate Report Blocks to be send in Sender or Receiver Reports.
```

<a id="sym-2013644"></a>

## webrtc::RtpDependencyDescriptorExtension::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_extension.h, строка 30 · function

```
absl::string_view webrtc::RtpDependencyDescriptorExtension::Uri()
```

AST · строки 30–32

```
31 Возвращает RtpExtension::kDependencyDescriptorUri
```

<a id="sym-2013645"></a>

## webrtc::RtpDependencyDescriptorExtension::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_extension.h, строка 34 · prototype

```
bool webrtc::RtpDependencyDescriptorExtension::Parse(rtc::ArrayView<const uint8_t> data,const FrameDependencyStructure * structure,DependencyDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013646"></a>

## webrtc::RtpDependencyDescriptorExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_extension.h, строка 38 · function

```
size_t webrtc::RtpDependencyDescriptorExtension::ValueSize(const FrameDependencyStructure & structure,const DependencyDescriptor & descriptor)
```

Возвращает результат ValueSize с аргументами structure, kAllChainsAreActive, descriptor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает ValueSize(structure, kAllChainsAreActive, descriptor)
```

<a id="sym-2013647"></a>

## webrtc::RtpDependencyDescriptorExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_extension.h, строка 42 · prototype

```
size_t webrtc::RtpDependencyDescriptorExtension::ValueSize(const FrameDependencyStructure & structure,std::bitset<32> active_chains,const DependencyDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013648"></a>

## webrtc::RtpDependencyDescriptorExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_extension.h, строка 45 · function

```
bool webrtc::RtpDependencyDescriptorExtension::Write(rtc::ArrayView<uint8_t> data,const FrameDependencyStructure & structure,const DependencyDescriptor & descriptor)
```

Возвращает результат Write с аргументами data, structure, kAllChainsAreActive, descriptor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–49

```
48 Возвращает Write(data, structure, kAllChainsAreActive, descriptor)
```

<a id="sym-2013649"></a>

## webrtc::RtpDependencyDescriptorExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_extension.h, строка 50 · prototype

```
bool webrtc::RtpDependencyDescriptorExtension::Write(rtc::ArrayView<uint8_t> data,const FrameDependencyStructure & structure,std::bitset<32> active_chains,const DependencyDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013650"></a>

## webrtc::RtpDependencyDescriptorReader::RtpDependencyDescriptorReader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 26 · prototype

```
webrtc::RtpDependencyDescriptorReader::RtpDependencyDescriptorReader(rtc::ArrayView<const uint8_t> raw_data,const FrameDependencyStructure * structure,DependencyDescriptor * descriptor)
```

Комментарий исходника

```
Parses the dependency descriptor.
```

<a id="sym-2013651"></a>

## webrtc::RtpDependencyDescriptorReader::RtpDependencyDescriptorReader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 29 · prototype

```
webrtc::RtpDependencyDescriptorReader::RtpDependencyDescriptorReader(const RtpDependencyDescriptorReader &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013652"></a>

## webrtc::RtpDependencyDescriptorReader::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 30 · prototype

```
RtpDependencyDescriptorReader & webrtc::RtpDependencyDescriptorReader::operator =(const RtpDependencyDescriptorReader &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013653"></a>

## webrtc::RtpDependencyDescriptorReader::ParseSuccessful

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 34 · function

```
bool webrtc::RtpDependencyDescriptorReader::ParseSuccessful()
```

Возвращает результат buffer_.Ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает buffer_.Ok()
```

<a id="sym-2013654"></a>

## webrtc::RtpDependencyDescriptorReader::ReadTemplateDependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 38 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadTemplateDependencyStructure()
```

Комментарий исходника

```
Functions to read template dependency structure.
```

<a id="sym-2013655"></a>

## webrtc::RtpDependencyDescriptorReader::ReadTemplateLayers

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 39 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadTemplateLayers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013656"></a>

## webrtc::RtpDependencyDescriptorReader::ReadTemplateDtis

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 40 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadTemplateDtis()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013657"></a>

## webrtc::RtpDependencyDescriptorReader::ReadTemplateFdiffs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 41 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadTemplateFdiffs()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013658"></a>

## webrtc::RtpDependencyDescriptorReader::ReadTemplateChains

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 42 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadTemplateChains()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013659"></a>

## webrtc::RtpDependencyDescriptorReader::ReadResolutions

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 43 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadResolutions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013660"></a>

## webrtc::RtpDependencyDescriptorReader::ReadMandatoryFields

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 46 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadMandatoryFields()
```

Комментарий исходника

```
Function to read details for the current frame.
```

<a id="sym-2013661"></a>

## webrtc::RtpDependencyDescriptorReader::ReadExtendedFields

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 47 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadExtendedFields()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013662"></a>

## webrtc::RtpDependencyDescriptorReader::ReadFrameDependencyDefinition

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 48 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadFrameDependencyDefinition()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013663"></a>

## webrtc::RtpDependencyDescriptorReader::ReadFrameDtis

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 50 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadFrameDtis()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013664"></a>

## webrtc::RtpDependencyDescriptorReader::ReadFrameFdiffs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 51 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadFrameFdiffs()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013665"></a>

## webrtc::RtpDependencyDescriptorReader::ReadFrameChains

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_reader.h, строка 52 · prototype

```
void webrtc::RtpDependencyDescriptorReader::ReadFrameChains()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013666"></a>

## webrtc::RtpDependencyDescriptorWriter::RtpDependencyDescriptorWriter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 27 · prototype

```
webrtc::RtpDependencyDescriptorWriter::RtpDependencyDescriptorWriter(rtc::ArrayView<uint8_t> data,const FrameDependencyStructure & structure,std::bitset<32> active_chains,const DependencyDescriptor & descriptor)
```

Комментарий исходника

```
Assumes `structure` and `descriptor` are valid and
`descriptor` matches the `structure`.
```

<a id="sym-2013667"></a>

## webrtc::RtpDependencyDescriptorWriter::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 34 · prototype

```
bool webrtc::RtpDependencyDescriptorWriter::Write()
```

Комментарий исходника

```
Serializes DependencyDescriptor rtp header extension.
Returns false if `data` is too small to serialize the `descriptor`.
```

<a id="sym-2013668"></a>

## webrtc::RtpDependencyDescriptorWriter::ValueSizeBits

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 38 · prototype

```
int webrtc::RtpDependencyDescriptorWriter::ValueSizeBits() const
```

Комментарий исходника

```
Returns minimum number of bits needed to serialize descriptor with respect
to the `structure`. Returns 0 if `descriptor` can't be serialized.
```

<a id="sym-2013669"></a>

## webrtc::RtpDependencyDescriptorWriter::StructureSizeBits

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 52 · prototype

```
int webrtc::RtpDependencyDescriptorWriter::StructureSizeBits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013670"></a>

## webrtc::RtpDependencyDescriptorWriter::CalculateMatch

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 53 · prototype

```
TemplateMatch webrtc::RtpDependencyDescriptorWriter::CalculateMatch(TemplateIterator frame_template) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013671"></a>

## webrtc::RtpDependencyDescriptorWriter::FindBestTemplate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 54 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::FindBestTemplate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013672"></a>

## webrtc::RtpDependencyDescriptorWriter::ShouldWriteActiveDecodeTargetsBitmask

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 55 · prototype

```
bool webrtc::RtpDependencyDescriptorWriter::ShouldWriteActiveDecodeTargetsBitmask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013673"></a>

## webrtc::RtpDependencyDescriptorWriter::HasExtendedFields

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 56 · prototype

```
bool webrtc::RtpDependencyDescriptorWriter::HasExtendedFields() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013674"></a>

## webrtc::RtpDependencyDescriptorWriter::TemplateId

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 57 · prototype

```
uint64_t webrtc::RtpDependencyDescriptorWriter::TemplateId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013675"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteBits

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 59 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteBits(uint64_t val,size_t bit_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013676"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteNonSymmetric

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 60 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteNonSymmetric(uint32_t value,uint32_t num_values)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013677"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteTemplateDependencyStructure

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 63 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteTemplateDependencyStructure()
```

Комментарий исходника

```
Functions to read template dependency structure.
```

<a id="sym-2013678"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteTemplateLayers

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 64 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteTemplateLayers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013679"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteTemplateDtis

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 65 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteTemplateDtis()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013680"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteTemplateFdiffs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 66 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteTemplateFdiffs()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013681"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteTemplateChains

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 67 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteTemplateChains()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013682"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteResolutions

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 68 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteResolutions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013683"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteMandatoryFields

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 71 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteMandatoryFields()
```

Комментарий исходника

```
Function to read details for the current frame.
```

<a id="sym-2013684"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteExtendedFields

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 72 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteExtendedFields()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013685"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteFrameDependencyDefinition

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 73 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteFrameDependencyDefinition()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013686"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteFrameDtis

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 75 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteFrameDtis()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013687"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteFrameFdiffs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 76 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteFrameFdiffs()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013688"></a>

## webrtc::RtpDependencyDescriptorWriter::WriteFrameChains

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_dependency_descriptor_writer.h, строка 77 · prototype

```
void webrtc::RtpDependencyDescriptorWriter::WriteFrameChains()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013689"></a>

## webrtc::RtpDescriptorAuthentication

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_descriptor_authentication.h, строка 22 · prototype

```
std::vector<uint8_t> webrtc::RtpDescriptorAuthentication(const RTPVideoHeader & rtp_video_header)
```

Комментарий исходника

```
Converts frame dependencies into array of bytes for authentication.
```

<a id="sym-2013690"></a>

## webrtc::RtpPacketizer::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format.h, строка 38 · prototype

```
std::unique_ptr<RtpPacketizer> webrtc::RtpPacketizer::Create(absl::optional<VideoCodecType> type,rtc::ArrayView<const uint8_t> payload,PayloadSizeLimits limits,const RTPVideoHeader & rtp_video_header)
```

Комментарий исходника

```
If type is not set, returns a raw packetizer.
```

<a id="sym-2013691"></a>

## webrtc::RtpPacketizer::~RtpPacketizer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format.h, строка 45 · prototype

```
webrtc::RtpPacketizer::~RtpPacketizer()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013692"></a>

## webrtc::RtpPacketizer::NumPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format.h, строка 48 · prototype

```
size_t webrtc::RtpPacketizer::NumPackets() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013693"></a>

## webrtc::RtpPacketizer::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format.h, строка 53 · prototype

```
bool webrtc::RtpPacketizer::NextPacket(RtpPacketToSend * packet)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2013694"></a>

## webrtc::RtpPacketizer::SplitAboutEqually

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format.h, строка 57 · prototype

```
std::vector<int> webrtc::RtpPacketizer::SplitAboutEqually(int payload_len,const PayloadSizeLimits & limits)
```

Комментарий исходника

```
Split payload_len into sum of integers with respect to `limits`.
Returns empty vector on failure.
```

<a id="sym-2013695"></a>

## webrtc::RtpPacketizerH264::RtpPacketizerH264

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 43 · prototype

```
webrtc::RtpPacketizerH264::RtpPacketizerH264(rtc::ArrayView<const uint8_t> payload,PayloadSizeLimits limits,H264PacketizationMode packetization_mode)
```

Комментарий исходника

```
Initialize with payload from encoder.
The payload_data must be exactly one encoded H264 frame.
```

<a id="sym-2013696"></a>

## webrtc::RtpPacketizerH264::RtpPacketizerH264

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 49 · prototype

```
webrtc::RtpPacketizerH264::RtpPacketizerH264(const RtpPacketizerH264 &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013697"></a>

## webrtc::RtpPacketizerH264::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 50 · prototype

```
RtpPacketizerH264 & webrtc::RtpPacketizerH264::operator =(const RtpPacketizerH264 &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013698"></a>

## webrtc::RtpPacketizerH264::NumPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 52 · prototype

```
size_t webrtc::RtpPacketizerH264::NumPackets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013699"></a>

## webrtc::RtpPacketizerH264::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 57 · prototype

```
bool webrtc::RtpPacketizerH264::NextPacket(RtpPacketToSend * rtp_packet)
```

Комментарий исходника

```
Get the next payload with H264 payload header.
Write payload and set marker bit of the `packet`.
Returns true on success, false otherwise.
```

<a id="sym-2013700"></a>

## webrtc::RtpPacketizerH264::PacketUnit::PacketUnit

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 67 · function

```
webrtc::RtpPacketizerH264::PacketUnit::PacketUnit(rtc::ArrayView<const uint8_t> source_fragment,bool first_fragment,bool last_fragment,bool aggregated,uint8_t header)
```

AST · строки 67–76

```
72 Инициализирует — : source_fragment(source_fragment), first_fragment(first_fragment), last_fragment(last_fragment), aggregated(aggregated), header(header)
76 Пустое тело функции.
```

<a id="sym-2013701"></a>

## webrtc::RtpPacketizerH264::GeneratePackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 85 · prototype

```
bool webrtc::RtpPacketizerH264::GeneratePackets(H264PacketizationMode packetization_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013702"></a>

## webrtc::RtpPacketizerH264::PacketizeFuA

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 86 · prototype

```
bool webrtc::RtpPacketizerH264::PacketizeFuA(size_t fragment_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013703"></a>

## webrtc::RtpPacketizerH264::PacketizeStapA

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 87 · prototype

```
size_t webrtc::RtpPacketizerH264::PacketizeStapA(size_t fragment_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013704"></a>

## webrtc::RtpPacketizerH264::PacketizeSingleNalu

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 88 · prototype

```
bool webrtc::RtpPacketizerH264::PacketizeSingleNalu(size_t fragment_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013705"></a>

## webrtc::RtpPacketizerH264::NextAggregatePacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 90 · prototype

```
void webrtc::RtpPacketizerH264::NextAggregatePacket(RtpPacketToSend * rtp_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013706"></a>

## webrtc::RtpPacketizerH264::NextFragmentPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_h264.h, строка 91 · prototype

```
void webrtc::RtpPacketizerH264::NextFragmentPacket(RtpPacketToSend * rtp_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013707"></a>

## webrtc::RtpPacketizerGeneric::RtpPacketizerGeneric

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_video_generic.h, строка 38 · prototype

```
webrtc::RtpPacketizerGeneric::RtpPacketizerGeneric(rtc::ArrayView<const uint8_t> payload,PayloadSizeLimits limits,const RTPVideoHeader & rtp_video_header)
```

Комментарий исходника

```
Initialize with payload from encoder.
The payload_data must be exactly one encoded generic frame.
Packets returned by `NextPacket` will contain the generic payload header.
```

<a id="sym-2013708"></a>

## webrtc::RtpPacketizerGeneric::RtpPacketizerGeneric

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_video_generic.h, строка 45 · prototype

```
webrtc::RtpPacketizerGeneric::RtpPacketizerGeneric(rtc::ArrayView<const uint8_t> payload,PayloadSizeLimits limits)
```

Комментарий исходника

```
Initialize with payload from encoder.
The payload_data must be exactly one encoded generic frame.
Packets returned by `NextPacket` will contain raw payload without the
generic payload header.
```

<a id="sym-2013709"></a>

## webrtc::RtpPacketizerGeneric::RtpPacketizerGeneric

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_video_generic.h, строка 50 · prototype

```
webrtc::RtpPacketizerGeneric::RtpPacketizerGeneric(const RtpPacketizerGeneric &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013710"></a>

## webrtc::RtpPacketizerGeneric::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_video_generic.h, строка 51 · prototype

```
RtpPacketizerGeneric & webrtc::RtpPacketizerGeneric::operator =(const RtpPacketizerGeneric &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013711"></a>

## webrtc::RtpPacketizerGeneric::NumPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_video_generic.h, строка 53 · prototype

```
size_t webrtc::RtpPacketizerGeneric::NumPackets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013712"></a>

## webrtc::RtpPacketizerGeneric::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_video_generic.h, строка 58 · prototype

```
bool webrtc::RtpPacketizerGeneric::NextPacket(RtpPacketToSend * packet)
```

Комментарий исходника

```
Get the next payload.
Write payload and set marker bit of the `packet`.
Returns true on success, false otherwise.
```

<a id="sym-2013713"></a>

## webrtc::RtpPacketizerGeneric::BuildHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_video_generic.h, строка 62 · prototype

```
void webrtc::RtpPacketizerGeneric::BuildHeader(const RTPVideoHeader & rtp_video_header)
```

Комментарий исходника

```
Fills header_ and header_size_ members.
```

<a id="sym-2013714"></a>

## webrtc::RtpPacketizerVp8::RtpPacketizerVp8

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8.h, строка 46 · prototype

```
webrtc::RtpPacketizerVp8::RtpPacketizerVp8(rtc::ArrayView<const uint8_t> payload,PayloadSizeLimits limits,const RTPVideoHeaderVP8 & hdr_info)
```

Комментарий исходника

```
Initialize with payload from encoder.
The payload_data must be exactly one encoded VP8 frame.
```

<a id="sym-2013715"></a>

## webrtc::RtpPacketizerVp8::RtpPacketizerVp8

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8.h, строка 52 · prototype

```
webrtc::RtpPacketizerVp8::RtpPacketizerVp8(const RtpPacketizerVp8 &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013716"></a>

## webrtc::RtpPacketizerVp8::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8.h, строка 53 · prototype

```
RtpPacketizerVp8 & webrtc::RtpPacketizerVp8::operator =(const RtpPacketizerVp8 &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013717"></a>

## webrtc::RtpPacketizerVp8::NumPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8.h, строка 55 · prototype

```
size_t webrtc::RtpPacketizerVp8::NumPackets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013718"></a>

## webrtc::RtpPacketizerVp8::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8.h, строка 60 · prototype

```
bool webrtc::RtpPacketizerVp8::NextPacket(RtpPacketToSend * packet)
```

Комментарий исходника

```
Get the next payload with VP8 payload header.
Write payload and set marker bit of the `packet`.
Returns true on success, false otherwise.
```

<a id="sym-2013719"></a>

## webrtc::RtpPacketizerVp8::BuildHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8.h, строка 65 · prototype

```
RawHeader webrtc::RtpPacketizerVp8::BuildHeader(const RTPVideoHeaderVP8 & header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013720"></a>

## webrtc::RtpFormatVp8TestHelper::RtpFormatVp8TestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 29 · prototype

```
webrtc::RtpFormatVp8TestHelper::RtpFormatVp8TestHelper(const RTPVideoHeaderVP8 * hdr,size_t payload_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013721"></a>

## webrtc::RtpFormatVp8TestHelper::~RtpFormatVp8TestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 30 · prototype

```
webrtc::RtpFormatVp8TestHelper::~RtpFormatVp8TestHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013722"></a>

## webrtc::RtpFormatVp8TestHelper::RtpFormatVp8TestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 32 · prototype

```
webrtc::RtpFormatVp8TestHelper::RtpFormatVp8TestHelper(const RtpFormatVp8TestHelper &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013723"></a>

## webrtc::RtpFormatVp8TestHelper::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 33 · prototype

```
RtpFormatVp8TestHelper & webrtc::RtpFormatVp8TestHelper::operator =(const RtpFormatVp8TestHelper &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013724"></a>

## webrtc::RtpFormatVp8TestHelper::GetAllPacketsAndCheck

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 35 · prototype

```
void webrtc::RtpFormatVp8TestHelper::GetAllPacketsAndCheck(RtpPacketizerVp8 * packetizer,rtc::ArrayView<const size_t> expected_sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013725"></a>

## webrtc::RtpFormatVp8TestHelper::payload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 38 · function

```
rtc::ArrayView<const uint8_t> webrtc::RtpFormatVp8TestHelper::payload() const
```

AST · строки 38–38

```
38 Возвращает payload_
```

<a id="sym-2013726"></a>

## webrtc::RtpFormatVp8TestHelper::payload_size

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 39 · function

```
size_t webrtc::RtpFormatVp8TestHelper::payload_size() const
```

Возвращает результат payload_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает payload_.size()
```

<a id="sym-2013727"></a>

## webrtc::RtpFormatVp8TestHelper::CheckHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 43 · prototype

```
int webrtc::RtpFormatVp8TestHelper::CheckHeader(rtc::ArrayView<const uint8_t> rtp_payload,bool first)
```

Комментарий исходника

```
Returns header size, i.e. payload offset.
```

<a id="sym-2013728"></a>

## webrtc::RtpFormatVp8TestHelper::CheckPictureID

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 44 · prototype

```
void webrtc::RtpFormatVp8TestHelper::CheckPictureID(rtc::ArrayView<const uint8_t> rtp_payload,int * offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013729"></a>

## webrtc::RtpFormatVp8TestHelper::CheckTl0PicIdx

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 45 · prototype

```
void webrtc::RtpFormatVp8TestHelper::CheckTl0PicIdx(rtc::ArrayView<const uint8_t> rtp_payload,int * offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013730"></a>

## webrtc::RtpFormatVp8TestHelper::CheckTIDAndKeyIdx

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 46 · prototype

```
void webrtc::RtpFormatVp8TestHelper::CheckTIDAndKeyIdx(rtc::ArrayView<const uint8_t> rtp_payload,int * offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013731"></a>

## webrtc::RtpFormatVp8TestHelper::CheckPayload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp8_test_helper.h, строка 48 · prototype

```
void webrtc::RtpFormatVp8TestHelper::CheckPayload(const uint8_t * data_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013732"></a>

## webrtc::RtpPacketizerVp9::RtpPacketizerVp9

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp9.h, строка 39 · prototype

```
webrtc::RtpPacketizerVp9::RtpPacketizerVp9(rtc::ArrayView<const uint8_t> payload,PayloadSizeLimits limits,const RTPVideoHeaderVP9 & hdr)
```

Комментарий исходника

```
The `payload` must be one encoded VP9 layer frame.
```

<a id="sym-2013733"></a>

## webrtc::RtpPacketizerVp9::RtpPacketizerVp9

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp9.h, строка 45 · prototype

```
webrtc::RtpPacketizerVp9::RtpPacketizerVp9(const RtpPacketizerVp9 &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013734"></a>

## webrtc::RtpPacketizerVp9::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp9.h, строка 46 · prototype

```
RtpPacketizerVp9 & webrtc::RtpPacketizerVp9::operator =(const RtpPacketizerVp9 &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013735"></a>

## webrtc::RtpPacketizerVp9::NumPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp9.h, строка 48 · prototype

```
size_t webrtc::RtpPacketizerVp9::NumPackets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013736"></a>

## webrtc::RtpPacketizerVp9::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp9.h, строка 53 · prototype

```
bool webrtc::RtpPacketizerVp9::NextPacket(RtpPacketToSend * packet)
```

Комментарий исходника

```
Gets the next payload with VP9 payload header.
Write payload and set marker bit of the `packet`.
Returns true on success, false otherwise.
```

<a id="sym-2013737"></a>

## webrtc::RtpPacketizerVp9::WriteHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_format_vp9.h, строка 59 · prototype

```
bool webrtc::RtpPacketizerVp9::WriteHeader(bool layer_begin,bool layer_end,rtc::ArrayView<uint8_t> rtp_payload) const
```

Комментарий исходника

```
Writes the payload descriptor header.
`layer_begin` and `layer_end` indicates the postision of the packet in
the layer frame. Returns false on failure.
```

<a id="sym-2013738"></a>

## webrtc::RtpGenericFrameDescriptor::RtpGenericFrameDescriptor

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 32 · prototype

```
webrtc::RtpGenericFrameDescriptor::RtpGenericFrameDescriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013739"></a>

## webrtc::RtpGenericFrameDescriptor::RtpGenericFrameDescriptor

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 33 · prototype

```
webrtc::RtpGenericFrameDescriptor::RtpGenericFrameDescriptor(const RtpGenericFrameDescriptor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013740"></a>

## webrtc::RtpGenericFrameDescriptor::~RtpGenericFrameDescriptor

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 34 · prototype

```
webrtc::RtpGenericFrameDescriptor::~RtpGenericFrameDescriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013741"></a>

## webrtc::RtpGenericFrameDescriptor::FirstPacketInSubFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 36 · function

```
bool webrtc::RtpGenericFrameDescriptor::FirstPacketInSubFrame() const
```

AST · строки 36–36

```
36 Возвращает beginning_of_subframe_
```

<a id="sym-2013742"></a>

## webrtc::RtpGenericFrameDescriptor::SetFirstPacketInSubFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 37 · function

```
void webrtc::RtpGenericFrameDescriptor::SetFirstPacketInSubFrame(bool first)
```

Выполняет присваивание beginning_of_subframe_ из first. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в beginning_of_subframe_ значение first
```

<a id="sym-2013743"></a>

## webrtc::RtpGenericFrameDescriptor::LastPacketInSubFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 38 · function

```
bool webrtc::RtpGenericFrameDescriptor::LastPacketInSubFrame() const
```

AST · строки 38–38

```
38 Возвращает end_of_subframe_
```

<a id="sym-2013744"></a>

## webrtc::RtpGenericFrameDescriptor::SetLastPacketInSubFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 39 · function

```
void webrtc::RtpGenericFrameDescriptor::SetLastPacketInSubFrame(bool last)
```

Выполняет присваивание end_of_subframe_ из last. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в end_of_subframe_ значение last
```

<a id="sym-2013745"></a>

## webrtc::RtpGenericFrameDescriptor::TemporalLayer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 43 · prototype

```
int webrtc::RtpGenericFrameDescriptor::TemporalLayer() const
```

Комментарий исходника

```
Properties below undefined if !FirstPacketInSubFrame()
Valid range for temporal layer: [0, 7]
```

<a id="sym-2013746"></a>

## webrtc::RtpGenericFrameDescriptor::SetTemporalLayer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 44 · prototype

```
void webrtc::RtpGenericFrameDescriptor::SetTemporalLayer(int temporal_layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013747"></a>

## webrtc::RtpGenericFrameDescriptor::SpatialLayer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 48 · prototype

```
int webrtc::RtpGenericFrameDescriptor::SpatialLayer() const
```

Комментарий исходника

```
Frame might by used, possible indirectly, for spatial layer sid iff
(bitmask & (1 << sid)) != 0
```

<a id="sym-2013748"></a>

## webrtc::RtpGenericFrameDescriptor::SpatialLayersBitmask

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 49 · prototype

```
uint8_t webrtc::RtpGenericFrameDescriptor::SpatialLayersBitmask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013749"></a>

## webrtc::RtpGenericFrameDescriptor::SetSpatialLayersBitmask

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 50 · prototype

```
void webrtc::RtpGenericFrameDescriptor::SetSpatialLayersBitmask(uint8_t spatial_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013750"></a>

## webrtc::RtpGenericFrameDescriptor::Width

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 52 · function

```
int webrtc::RtpGenericFrameDescriptor::Width() const
```

AST · строки 52–52

```
52 Возвращает width_
```

<a id="sym-2013751"></a>

## webrtc::RtpGenericFrameDescriptor::Height

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 53 · function

```
int webrtc::RtpGenericFrameDescriptor::Height() const
```

AST · строки 53–53

```
53 Возвращает height_
```

<a id="sym-2013752"></a>

## webrtc::RtpGenericFrameDescriptor::SetResolution

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 54 · prototype

```
void webrtc::RtpGenericFrameDescriptor::SetResolution(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013753"></a>

## webrtc::RtpGenericFrameDescriptor::FrameId

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 56 · prototype

```
uint16_t webrtc::RtpGenericFrameDescriptor::FrameId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013754"></a>

## webrtc::RtpGenericFrameDescriptor::SetFrameId

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 57 · prototype

```
void webrtc::RtpGenericFrameDescriptor::SetFrameId(uint16_t frame_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013755"></a>

## webrtc::RtpGenericFrameDescriptor::FrameDependenciesDiffs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 59 · prototype

```
rtc::ArrayView<const uint16_t> webrtc::RtpGenericFrameDescriptor::FrameDependenciesDiffs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013756"></a>

## webrtc::RtpGenericFrameDescriptor::ClearFrameDependencies

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 60 · function

```
void webrtc::RtpGenericFrameDescriptor::ClearFrameDependencies()
```

Выполняет присваивание num_frame_deps_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в num_frame_deps_ значение 0
```

<a id="sym-2013757"></a>

## webrtc::RtpGenericFrameDescriptor::AddFrameDependencyDiff

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor.h, строка 62 · prototype

```
bool webrtc::RtpGenericFrameDescriptor::AddFrameDependencyDiff(uint16_t fdiff)
```

Комментарий исходника

```
Returns false on failure, i.e. number of dependencies is too large.
```

<a id="sym-2013758"></a>

## webrtc::RtpGenericFrameDescriptorExtension00::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor_extension.h, строка 28 · function

```
absl::string_view webrtc::RtpGenericFrameDescriptorExtension00::Uri()
```

AST · строки 28–30

```
29 Возвращает RtpExtension::kGenericFrameDescriptorUri00
```

<a id="sym-2013759"></a>

## webrtc::RtpGenericFrameDescriptorExtension00::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor_extension.h, строка 33 · prototype

```
bool webrtc::RtpGenericFrameDescriptorExtension00::Parse(rtc::ArrayView<const uint8_t> data,RtpGenericFrameDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013760"></a>

## webrtc::RtpGenericFrameDescriptorExtension00::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor_extension.h, строка 35 · prototype

```
size_t webrtc::RtpGenericFrameDescriptorExtension00::ValueSize(const RtpGenericFrameDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013761"></a>

## webrtc::RtpGenericFrameDescriptorExtension00::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_generic_frame_descriptor_extension.h, строка 36 · prototype

```
bool webrtc::RtpGenericFrameDescriptorExtension00::Write(rtc::ArrayView<uint8_t> data,const RtpGenericFrameDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013762"></a>

## webrtc::RtpHeaderExtensionSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extension_size.h, строка 27 · prototype

```
int webrtc::RtpHeaderExtensionSize(rtc::ArrayView<const RtpExtensionSize> extensions,const RtpHeaderExtensionMap & registered_extensions)
```

Комментарий исходника

```
Calculates rtp header extension size in bytes assuming packet contain
all `extensions` with provided `value_size`.
Counts only extensions present among `registered_extensions`.
```

<a id="sym-2013763"></a>

## webrtc::AbsoluteSendTime::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 37 · function

```
absl::string_view webrtc::AbsoluteSendTime::Uri()
```

AST · строки 37–39

```
38 Возвращает RtpExtension::kAbsSendTimeUri
```

<a id="sym-2013764"></a>

## webrtc::AbsoluteSendTime::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 41 · prototype

```
bool webrtc::AbsoluteSendTime::Parse(rtc::ArrayView<const uint8_t> data,uint32_t * time_24bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013765"></a>

## webrtc::AbsoluteSendTime::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 42 · function

```
size_t webrtc::AbsoluteSendTime::ValueSize(uint32_t time_24bits)
```

AST · строки 42–42

```
42 Возвращает kValueSizeBytes
```

<a id="sym-2013766"></a>

## webrtc::AbsoluteSendTime::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 43 · prototype

```
bool webrtc::AbsoluteSendTime::Write(rtc::ArrayView<uint8_t> data,uint32_t time_24bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013767"></a>

## webrtc::AbsoluteSendTime::To24Bits

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 45 · function

```
uint32_t webrtc::AbsoluteSendTime::To24Bits(Timestamp time)
```

AST · строки 45–51

```
46 Объявляет — int64_t time_us = time.us() % (int64_t{1 << 6} * 1'000'000);
47 Объявляет — int64_t time6x18 = (time_us << 18) / 1'000'000;
48 Вызывает RTC_DCHECK_GE(time6x18, 0)
49 Вызывает RTC_DCHECK_LT(time6x18, 1 << 24)
50 Возвращает static_cast<uint32_t>(time6x18)
```

<a id="sym-2013768"></a>

## webrtc::AbsoluteCaptureTimeExtension::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 61 · function

```
absl::string_view webrtc::AbsoluteCaptureTimeExtension::Uri()
```

AST · строки 61–63

```
62 Возвращает RtpExtension::kAbsoluteCaptureTimeUri
```

<a id="sym-2013769"></a>

## webrtc::AbsoluteCaptureTimeExtension::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 65 · prototype

```
bool webrtc::AbsoluteCaptureTimeExtension::Parse(rtc::ArrayView<const uint8_t> data,AbsoluteCaptureTime * extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013770"></a>

## webrtc::AbsoluteCaptureTimeExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 67 · prototype

```
size_t webrtc::AbsoluteCaptureTimeExtension::ValueSize(const AbsoluteCaptureTime & extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013771"></a>

## webrtc::AbsoluteCaptureTimeExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 68 · prototype

```
bool webrtc::AbsoluteCaptureTimeExtension::Write(rtc::ArrayView<uint8_t> data,const AbsoluteCaptureTime & extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013772"></a>

## webrtc::AudioLevel::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 76 · function

```
absl::string_view webrtc::AudioLevel::Uri()
```

AST · строки 76–78

```
77 Возвращает RtpExtension::kAudioLevelUri
```

<a id="sym-2013773"></a>

## webrtc::AudioLevel::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 80 · prototype

```
bool webrtc::AudioLevel::Parse(rtc::ArrayView<const uint8_t> data,bool * voice_activity,uint8_t * audio_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013774"></a>

## webrtc::AudioLevel::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 83 · function

```
size_t webrtc::AudioLevel::ValueSize(bool voice_activity,uint8_t audio_level)
```

AST · строки 83–85

```
84 Возвращает kValueSizeBytes
```

<a id="sym-2013775"></a>

## webrtc::AudioLevel::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 86 · prototype

```
bool webrtc::AudioLevel::Write(rtc::ArrayView<uint8_t> data,bool voice_activity,uint8_t audio_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013776"></a>

## webrtc::CsrcAudioLevel::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 95 · function

```
absl::string_view webrtc::CsrcAudioLevel::Uri()
```

AST · строки 95–97

```
96 Возвращает RtpExtension::kCsrcAudioLevelsUri
```

<a id="sym-2013777"></a>

## webrtc::CsrcAudioLevel::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 99 · prototype

```
bool webrtc::CsrcAudioLevel::Parse(rtc::ArrayView<const uint8_t> data,std::vector<uint8_t> * csrc_audio_levels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013778"></a>

## webrtc::CsrcAudioLevel::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 101 · prototype

```
size_t webrtc::CsrcAudioLevel::ValueSize(rtc::ArrayView<const uint8_t> csrc_audio_levels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013779"></a>

## webrtc::CsrcAudioLevel::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 102 · prototype

```
bool webrtc::CsrcAudioLevel::Write(rtc::ArrayView<uint8_t> data,rtc::ArrayView<const uint8_t> csrc_audio_levels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013780"></a>

## webrtc::TransmissionOffset::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 111 · function

```
absl::string_view webrtc::TransmissionOffset::Uri()
```

AST · строки 111–113

```
112 Возвращает RtpExtension::kTimestampOffsetUri
```

<a id="sym-2013781"></a>

## webrtc::TransmissionOffset::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 115 · prototype

```
bool webrtc::TransmissionOffset::Parse(rtc::ArrayView<const uint8_t> data,int32_t * rtp_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013782"></a>

## webrtc::TransmissionOffset::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 116 · function

```
size_t webrtc::TransmissionOffset::ValueSize(int32_t rtp_time)
```

AST · строки 116–116

```
116 Возвращает kValueSizeBytes
```

<a id="sym-2013783"></a>

## webrtc::TransmissionOffset::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 117 · prototype

```
bool webrtc::TransmissionOffset::Write(rtc::ArrayView<uint8_t> data,int32_t rtp_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013784"></a>

## webrtc::TransportSequenceNumber::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 125 · function

```
absl::string_view webrtc::TransportSequenceNumber::Uri()
```

AST · строки 125–127

```
126 Возвращает RtpExtension::kTransportSequenceNumberUri
```

<a id="sym-2013785"></a>

## webrtc::TransportSequenceNumber::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 129 · prototype

```
bool webrtc::TransportSequenceNumber::Parse(rtc::ArrayView<const uint8_t> data,uint16_t * transport_sequence_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013786"></a>

## webrtc::TransportSequenceNumber::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 131 · function

```
size_t webrtc::TransportSequenceNumber::ValueSize(uint16_t)
```

AST · строки 131–133

```
132 Возвращает kValueSizeBytes
```

<a id="sym-2013787"></a>

## webrtc::TransportSequenceNumber::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 134 · prototype

```
bool webrtc::TransportSequenceNumber::Write(rtc::ArrayView<uint8_t> data,uint16_t transport_sequence_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013788"></a>

## webrtc::TransportSequenceNumberV2::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 144 · function

```
absl::string_view webrtc::TransportSequenceNumberV2::Uri()
```

AST · строки 144–146

```
145 Возвращает RtpExtension::kTransportSequenceNumberV2Uri
```

<a id="sym-2013789"></a>

## webrtc::TransportSequenceNumberV2::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 148 · prototype

```
bool webrtc::TransportSequenceNumberV2::Parse(rtc::ArrayView<const uint8_t> data,uint16_t * transport_sequence_number,absl::optional<FeedbackRequest> * feedback_request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013790"></a>

## webrtc::TransportSequenceNumberV2::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 151 · function

```
size_t webrtc::TransportSequenceNumberV2::ValueSize(uint16_t,const absl::optional<FeedbackRequest> & feedback_request)
```

Выбирает возвращаемое выражение по условию feedback_request. При истинном условии вычисляется kValueSizeBytes, при ложном — kValueSizeBytesWithoutFeedbackRequest.

AST · строки 151–156

```
154 Возвращает feedback_request ? kValueSizeBytes : kValueSizeBytesWithoutFeedbackRequest
```

<a id="sym-2013791"></a>

## webrtc::TransportSequenceNumberV2::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 157 · prototype

```
bool webrtc::TransportSequenceNumberV2::Write(rtc::ArrayView<uint8_t> data,uint16_t transport_sequence_number,const absl::optional<FeedbackRequest> & feedback_request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013792"></a>

## webrtc::VideoOrientation::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 170 · function

```
absl::string_view webrtc::VideoOrientation::Uri()
```

AST · строки 170–172

```
171 Возвращает RtpExtension::kVideoRotationUri
```

<a id="sym-2013793"></a>

## webrtc::VideoOrientation::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 174 · prototype

```
bool webrtc::VideoOrientation::Parse(rtc::ArrayView<const uint8_t> data,VideoRotation * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013794"></a>

## webrtc::VideoOrientation::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 175 · function

```
size_t webrtc::VideoOrientation::ValueSize(VideoRotation)
```

AST · строки 175–175

```
175 Возвращает kValueSizeBytes
```

<a id="sym-2013795"></a>

## webrtc::VideoOrientation::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 176 · prototype

```
bool webrtc::VideoOrientation::Write(rtc::ArrayView<uint8_t> data,VideoRotation value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013796"></a>

## webrtc::VideoOrientation::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 177 · prototype

```
bool webrtc::VideoOrientation::Parse(rtc::ArrayView<const uint8_t> data,uint8_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013797"></a>

## webrtc::VideoOrientation::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 178 · function

```
size_t webrtc::VideoOrientation::ValueSize(uint8_t value)
```

AST · строки 178–178

```
178 Возвращает kValueSizeBytes
```

<a id="sym-2013798"></a>

## webrtc::VideoOrientation::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 179 · prototype

```
bool webrtc::VideoOrientation::Write(rtc::ArrayView<uint8_t> data,uint8_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013799"></a>

## webrtc::PlayoutDelayLimits::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 187 · function

```
absl::string_view webrtc::PlayoutDelayLimits::Uri()
```

AST · строки 187–189

```
188 Возвращает RtpExtension::kPlayoutDelayUri
```

<a id="sym-2013800"></a>

## webrtc::PlayoutDelayLimits::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 198 · prototype

```
bool webrtc::PlayoutDelayLimits::Parse(rtc::ArrayView<const uint8_t> data,VideoPlayoutDelay * playout_delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013801"></a>

## webrtc::PlayoutDelayLimits::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 200 · function

```
size_t webrtc::PlayoutDelayLimits::ValueSize(const VideoPlayoutDelay &)
```

AST · строки 200–200

```
200 Возвращает kValueSizeBytes
```

<a id="sym-2013802"></a>

## webrtc::PlayoutDelayLimits::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 201 · prototype

```
bool webrtc::PlayoutDelayLimits::Write(rtc::ArrayView<uint8_t> data,const VideoPlayoutDelay & playout_delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013803"></a>

## webrtc::VideoContentTypeExtension::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 210 · function

```
absl::string_view webrtc::VideoContentTypeExtension::Uri()
```

AST · строки 210–212

```
211 Возвращает RtpExtension::kVideoContentTypeUri
```

<a id="sym-2013804"></a>

## webrtc::VideoContentTypeExtension::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 214 · prototype

```
bool webrtc::VideoContentTypeExtension::Parse(rtc::ArrayView<const uint8_t> data,VideoContentType * content_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013805"></a>

## webrtc::VideoContentTypeExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 216 · function

```
size_t webrtc::VideoContentTypeExtension::ValueSize(VideoContentType)
```

AST · строки 216–216

```
216 Возвращает kValueSizeBytes
```

<a id="sym-2013806"></a>

## webrtc::VideoContentTypeExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 217 · prototype

```
bool webrtc::VideoContentTypeExtension::Write(rtc::ArrayView<uint8_t> data,VideoContentType content_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013807"></a>

## webrtc::VideoTimingExtension::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 226 · function

```
absl::string_view webrtc::VideoTimingExtension::Uri()
```

AST · строки 226–228

```
227 Возвращает RtpExtension::kVideoTimingUri
```

<a id="sym-2013808"></a>

## webrtc::VideoTimingExtension::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 240 · prototype

```
bool webrtc::VideoTimingExtension::Parse(rtc::ArrayView<const uint8_t> data,VideoSendTiming * timing)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013809"></a>

## webrtc::VideoTimingExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 242 · function

```
size_t webrtc::VideoTimingExtension::ValueSize(const VideoSendTiming &)
```

AST · строки 242–242

```
242 Возвращает kValueSizeBytes
```

<a id="sym-2013810"></a>

## webrtc::VideoTimingExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 243 · prototype

```
bool webrtc::VideoTimingExtension::Write(rtc::ArrayView<uint8_t> data,const VideoSendTiming & timing)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013811"></a>

## webrtc::VideoTimingExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 246 · function

```
size_t webrtc::VideoTimingExtension::ValueSize(uint16_t time_delta_ms,uint8_t idx)
```

AST · строки 246–248

```
247 Возвращает kValueSizeBytes
```

<a id="sym-2013812"></a>

## webrtc::VideoTimingExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 250 · prototype

```
bool webrtc::VideoTimingExtension::Write(rtc::ArrayView<uint8_t> data,uint16_t time_delta_ms,uint8_t offset)
```

Комментарий исходника

```
Writes only single time delta to position idx.
```

<a id="sym-2013813"></a>

## webrtc::ColorSpaceExtension::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 261 · function

```
absl::string_view webrtc::ColorSpaceExtension::Uri()
```

AST · строки 261–263

```
262 Возвращает RtpExtension::kColorSpaceUri
```

<a id="sym-2013814"></a>

## webrtc::ColorSpaceExtension::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 265 · prototype

```
bool webrtc::ColorSpaceExtension::Parse(rtc::ArrayView<const uint8_t> data,ColorSpace * color_space)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013815"></a>

## webrtc::ColorSpaceExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 267 · function

```
size_t webrtc::ColorSpaceExtension::ValueSize(const ColorSpace & color_space)
```

AST · строки 267–270

```
268 Возвращает color_space.hdr_metadata() ? kValueSizeBytes : kValueSizeBytesWithoutHdrMetadata
```

<a id="sym-2013816"></a>

## webrtc::ColorSpaceExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 271 · prototype

```
bool webrtc::ColorSpaceExtension::Write(rtc::ArrayView<uint8_t> data,const ColorSpace & color_space)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013817"></a>

## webrtc::ColorSpaceExtension::CombineRangeAndChromaSiting

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 279 · prototype

```
uint8_t webrtc::ColorSpaceExtension::CombineRangeAndChromaSiting(ColorSpace::RangeID range,ColorSpace::ChromaSiting chroma_siting_horizontal,ColorSpace::ChromaSiting chroma_siting_vertical)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013818"></a>

## webrtc::ColorSpaceExtension::ParseHdrMetadata

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 283 · prototype

```
size_t webrtc::ColorSpaceExtension::ParseHdrMetadata(rtc::ArrayView<const uint8_t> data,HdrMetadata * hdr_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013819"></a>

## webrtc::ColorSpaceExtension::ParseChromaticity

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 285 · prototype

```
size_t webrtc::ColorSpaceExtension::ParseChromaticity(const uint8_t * data,HdrMasteringMetadata::Chromaticity * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013820"></a>

## webrtc::ColorSpaceExtension::ParseLuminance

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 287 · prototype

```
size_t webrtc::ColorSpaceExtension::ParseLuminance(const uint8_t * data,float * f,int denominator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013821"></a>

## webrtc::ColorSpaceExtension::WriteHdrMetadata

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 288 · prototype

```
size_t webrtc::ColorSpaceExtension::WriteHdrMetadata(rtc::ArrayView<uint8_t> data,const HdrMetadata & hdr_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013822"></a>

## webrtc::ColorSpaceExtension::WriteChromaticity

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 290 · prototype

```
size_t webrtc::ColorSpaceExtension::WriteChromaticity(uint8_t * data,const HdrMasteringMetadata::Chromaticity & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013823"></a>

## webrtc::ColorSpaceExtension::WriteLuminance

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 292 · prototype

```
size_t webrtc::ColorSpaceExtension::WriteLuminance(uint8_t * data,float f,int denominator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013824"></a>

## webrtc::BaseRtpStringExtension::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 304 · prototype

```
bool webrtc::BaseRtpStringExtension::Parse(rtc::ArrayView<const uint8_t> data,std::string * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013825"></a>

## webrtc::BaseRtpStringExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 305 · function

```
size_t webrtc::BaseRtpStringExtension::ValueSize(absl::string_view str)
```

Возвращает результат str.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает str.size()
```

<a id="sym-2013826"></a>

## webrtc::BaseRtpStringExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 306 · prototype

```
bool webrtc::BaseRtpStringExtension::Write(rtc::ArrayView<uint8_t> data,absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013827"></a>

## webrtc::RtpStreamId::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 312 · function

```
absl::string_view webrtc::RtpStreamId::Uri()
```

AST · строки 312–312

```
312 Возвращает RtpExtension::kRidUri
```

<a id="sym-2013828"></a>

## webrtc::RepairedRtpStreamId::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 318 · function

```
absl::string_view webrtc::RepairedRtpStreamId::Uri()
```

AST · строки 318–320

```
319 Возвращает RtpExtension::kRepairedRidUri
```

<a id="sym-2013829"></a>

## webrtc::RtpMid::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 326 · function

```
absl::string_view webrtc::RtpMid::Uri()
```

AST · строки 326–326

```
326 Возвращает RtpExtension::kMidUri
```

<a id="sym-2013830"></a>

## webrtc::InbandComfortNoiseExtension::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 337 · function

```
absl::string_view webrtc::InbandComfortNoiseExtension::Uri()
```

AST · строки 337–337

```
337 Возвращает kUri
```

<a id="sym-2013831"></a>

## webrtc::InbandComfortNoiseExtension::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 339 · prototype

```
bool webrtc::InbandComfortNoiseExtension::Parse(rtc::ArrayView<const uint8_t> data,absl::optional<uint8_t> * level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013832"></a>

## webrtc::InbandComfortNoiseExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 341 · function

```
size_t webrtc::InbandComfortNoiseExtension::ValueSize(absl::optional<uint8_t> level)
```

AST · строки 341–343

```
342 Возвращает kValueSizeBytes
```

<a id="sym-2013833"></a>

## webrtc::InbandComfortNoiseExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 344 · prototype

```
bool webrtc::InbandComfortNoiseExtension::Write(rtc::ArrayView<uint8_t> data,absl::optional<uint8_t> level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013834"></a>

## webrtc::VideoFrameTrackingIdExtension::Uri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 353 · function

```
absl::string_view webrtc::VideoFrameTrackingIdExtension::Uri()
```

AST · строки 353–355

```
354 Возвращает RtpExtension::kVideoFrameTrackingIdUri
```

<a id="sym-2013835"></a>

## webrtc::VideoFrameTrackingIdExtension::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 357 · prototype

```
bool webrtc::VideoFrameTrackingIdExtension::Parse(rtc::ArrayView<const uint8_t> data,uint16_t * video_frame_tracking_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013836"></a>

## webrtc::VideoFrameTrackingIdExtension::ValueSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 359 · function

```
size_t webrtc::VideoFrameTrackingIdExtension::ValueSize(uint16_t)
```

AST · строки 359–361

```
360 Возвращает kValueSizeBytes
```

<a id="sym-2013837"></a>

## webrtc::VideoFrameTrackingIdExtension::Write

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_header_extensions.h, строка 362 · prototype

```
bool webrtc::VideoFrameTrackingIdExtension::Write(rtc::ArrayView<uint8_t> data,uint16_t video_frame_tracking_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013838"></a>

## webrtc::RtpPacket::RtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 35 · prototype

```
webrtc::RtpPacket::RtpPacket()
```

Комментарий исходника

```
`extensions` required for SetExtension/ReserveExtension functions during
packet creating and used if available in Parse function.
Adding and getting extensions will fail until `extensions` is
provided via constructor or IdentifyExtensions function.
|*extensions| is only accessed during construction; the pointer is not
stored.
```

<a id="sym-2013839"></a>

## webrtc::RtpPacket::RtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 36 · prototype

```
webrtc::RtpPacket::RtpPacket(const ExtensionManager * extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013840"></a>

## webrtc::RtpPacket::RtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 37 · prototype

```
webrtc::RtpPacket::RtpPacket(const RtpPacket &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013841"></a>

## webrtc::RtpPacket::RtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 38 · prototype

```
webrtc::RtpPacket::RtpPacket(const ExtensionManager * extensions,size_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013842"></a>

## webrtc::RtpPacket::~RtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 39 · prototype

```
webrtc::RtpPacket::~RtpPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013843"></a>

## webrtc::RtpPacket::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 41 · prototype

```
RtpPacket & webrtc::RtpPacket::operator =(const RtpPacket &)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2013844"></a>

## webrtc::RtpPacket::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 47 · prototype

```
bool webrtc::RtpPacket::Parse(const uint8_t * buffer,size_t size)
```

Комментарий исходника

```
Parse and copy given buffer into Packet.
Does not require extension map to be registered (map is only required to
read or allocate extensions in methods GetExtension, AllocateExtension,
etc.)
```

<a id="sym-2013845"></a>

## webrtc::RtpPacket::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 48 · prototype

```
bool webrtc::RtpPacket::Parse(rtc::ArrayView<const uint8_t> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013846"></a>

## webrtc::RtpPacket::Parse

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 51 · prototype

```
bool webrtc::RtpPacket::Parse(rtc::CopyOnWriteBuffer packet)
```

Комментарий исходника

```
Parse and move given buffer into Packet.
```

<a id="sym-2013847"></a>

## webrtc::RtpPacket::IdentifyExtensions

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 54 · prototype

```
void webrtc::RtpPacket::IdentifyExtensions(ExtensionManager extensions)
```

Комментарий исходника

```
Maps extensions id to their types.
```

<a id="sym-2013848"></a>

## webrtc::RtpPacket::Marker

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 57 · function

```
bool webrtc::RtpPacket::Marker() const
```

AST · строки 57–57

```
57 Возвращает marker_
```

<a id="sym-2013849"></a>

## webrtc::RtpPacket::PayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 58 · function

```
uint8_t webrtc::RtpPacket::PayloadType() const
```

AST · строки 58–58

```
58 Возвращает payload_type_
```

<a id="sym-2013850"></a>

## webrtc::RtpPacket::SequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 59 · function

```
uint16_t webrtc::RtpPacket::SequenceNumber() const
```

AST · строки 59–59

```
59 Возвращает sequence_number_
```

<a id="sym-2013851"></a>

## webrtc::RtpPacket::Timestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 60 · function

```
uint32_t webrtc::RtpPacket::Timestamp() const
```

AST · строки 60–60

```
60 Возвращает timestamp_
```

<a id="sym-2013852"></a>

## webrtc::RtpPacket::Ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 61 · function

```
uint32_t webrtc::RtpPacket::Ssrc() const
```

AST · строки 61–61

```
61 Возвращает ssrc_
```

<a id="sym-2013853"></a>

## webrtc::RtpPacket::Csrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 62 · prototype

```
std::vector<uint32_t> webrtc::RtpPacket::Csrcs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013854"></a>

## webrtc::RtpPacket::headers_size

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 64 · function

```
size_t webrtc::RtpPacket::headers_size() const
```

AST · строки 64–64

```
64 Возвращает payload_offset_
```

<a id="sym-2013855"></a>

## webrtc::RtpPacket::payload_size

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 67 · function

```
size_t webrtc::RtpPacket::payload_size() const
```

AST · строки 67–67

```
67 Возвращает payload_size_
```

<a id="sym-2013856"></a>

## webrtc::RtpPacket::has_padding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 68 · function

```
bool webrtc::RtpPacket::has_padding() const
```

AST · строки 68–68

```
68 Возвращает buffer_[0] & 0x20
```

<a id="sym-2013857"></a>

## webrtc::RtpPacket::padding_size

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 69 · function

```
size_t webrtc::RtpPacket::padding_size() const
```

AST · строки 69–69

```
69 Возвращает padding_size_
```

<a id="sym-2013858"></a>

## webrtc::RtpPacket::payload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 70 · function

```
rtc::ArrayView<const uint8_t> webrtc::RtpPacket::payload() const
```

AST · строки 70–72

```
71 Возвращает rtc::MakeArrayView(data() + payload_offset_, payload_size_)
```

<a id="sym-2013859"></a>

## webrtc::RtpPacket::PayloadBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 73 · function

```
rtc::CopyOnWriteBuffer webrtc::RtpPacket::PayloadBuffer() const
```

Возвращает результат buffer_.Slice с аргументами payload_offset_, payload_size_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–75

```
74 Возвращает buffer_.Slice(payload_offset_, payload_size_)
```

<a id="sym-2013860"></a>

## webrtc::RtpPacket::Buffer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 78 · function

```
rtc::CopyOnWriteBuffer webrtc::RtpPacket::Buffer() const
```

AST · строки 78–78

```
78 Возвращает buffer_
```

<a id="sym-2013861"></a>

## webrtc::RtpPacket::capacity

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 79 · function

```
size_t webrtc::RtpPacket::capacity() const
```

Возвращает результат buffer_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает buffer_.capacity()
```

<a id="sym-2013862"></a>

## webrtc::RtpPacket::size

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 80 · function

```
size_t webrtc::RtpPacket::size() const
```

AST · строки 80–82

```
81 Возвращает payload_offset_ + payload_size_ + padding_size_
```

<a id="sym-2013863"></a>

## webrtc::RtpPacket::data

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 83 · function

```
const uint8_t * webrtc::RtpPacket::data() const
```

Возвращает результат buffer_.cdata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает buffer_.cdata()
```

<a id="sym-2013864"></a>

## webrtc::RtpPacket::FreeCapacity

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 84 · function

```
size_t webrtc::RtpPacket::FreeCapacity() const
```

AST · строки 84–84

```
84 Возвращает capacity() - size()
```

<a id="sym-2013865"></a>

## webrtc::RtpPacket::MaxPayloadSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 85 · function

```
size_t webrtc::RtpPacket::MaxPayloadSize() const
```

AST · строки 85–85

```
85 Возвращает capacity() - headers_size()
```

<a id="sym-2013866"></a>

## webrtc::RtpPacket::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 88 · prototype

```
void webrtc::RtpPacket::Clear()
```

Комментарий исходника

```
Reset fields and buffer.
```

<a id="sym-2013867"></a>

## webrtc::RtpPacket::CopyHeaderFrom

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 91 · prototype

```
void webrtc::RtpPacket::CopyHeaderFrom(const RtpPacket & packet)
```

Комментарий исходника

```
Header setters.
```

<a id="sym-2013868"></a>

## webrtc::RtpPacket::SetMarker

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 92 · prototype

```
void webrtc::RtpPacket::SetMarker(bool marker_bit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013869"></a>

## webrtc::RtpPacket::SetPayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 93 · prototype

```
void webrtc::RtpPacket::SetPayloadType(uint8_t payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013870"></a>

## webrtc::RtpPacket::SetSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 94 · prototype

```
void webrtc::RtpPacket::SetSequenceNumber(uint16_t seq_no)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013871"></a>

## webrtc::RtpPacket::SetTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 95 · prototype

```
void webrtc::RtpPacket::SetTimestamp(uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013872"></a>

## webrtc::RtpPacket::SetSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 96 · prototype

```
void webrtc::RtpPacket::SetSsrc(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013873"></a>

## webrtc::RtpPacket::ZeroMutableExtensions

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 100 · prototype

```
void webrtc::RtpPacket::ZeroMutableExtensions()
```

Комментарий исходника

```
Fills with zeroes mutable extensions,
which are modified after FEC protection is generated.
```

<a id="sym-2013874"></a>

## webrtc::RtpPacket::RemoveExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 106 · prototype

```
bool webrtc::RtpPacket::RemoveExtension(ExtensionType type)
```

Комментарий исходника

```
Removes extension of given `type`, returns false is extension was not
registered in packet's extension map or not present in the packet. Only
extension that should be removed must be registered, other extensions may
not be registered and will be preserved as is.
```

<a id="sym-2013875"></a>

## webrtc::RtpPacket::SetCsrcs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 111 · prototype

```
void webrtc::RtpPacket::SetCsrcs(rtc::ArrayView<const uint32_t> csrcs)
```

Комментарий исходника

```
Writes csrc list. Assumes:
a) There is enough room left in buffer.
b) Extension headers, payload or padding data has not already been added.
```

<a id="sym-2013876"></a>

## webrtc::RtpPacket::HasExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 115 · prototype

```
bool webrtc::RtpPacket::HasExtension() const
```

[Разбор связанной реализации](symbols-2014.md#sym-2013901)

Комментарий исходника

```
Header extensions.
```

<a id="sym-2013877"></a>

## webrtc::RtpPacket::HasExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 116 · prototype

```
bool webrtc::RtpPacket::HasExtension(ExtensionType type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013878"></a>

## webrtc::RtpPacket::IsRegistered

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 121 · prototype

```
bool webrtc::RtpPacket::IsRegistered() const
```

[Разбор связанной реализации](symbols-2014.md#sym-2013902)

Комментарий исходника

```
Returns whether there is an associated id for the extension and thus it is
possible to set the extension.
```

<a id="sym-2013879"></a>

## webrtc::RtpPacket::GetExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 124 · prototype

```
bool webrtc::RtpPacket::GetExtension(FirstValue,Values...) const
```

[Разбор связанной реализации](symbols-2014.md#sym-2013903)

<a id="sym-2013880"></a>

## webrtc::RtpPacket::GetExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 127 · prototype

```
absl::optional<typename Extension::value_type> webrtc::RtpPacket::GetExtension() const
```

[Разбор связанной реализации](symbols-2014.md#sym-2013904)

<a id="sym-2013881"></a>

## webrtc::RtpPacket::GetRawExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 131 · prototype

```
rtc::ArrayView<const uint8_t> webrtc::RtpPacket::GetRawExtension() const
```

[Разбор связанной реализации](symbols-2014.md#sym-2013905)

Комментарий исходника

```
Returns view of the raw extension or empty view on failure.
```

<a id="sym-2013882"></a>

## webrtc::RtpPacket::SetExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 134 · prototype

```
bool webrtc::RtpPacket::SetExtension(const Values &...)
```

[Разбор связанной реализации](symbols-2014.md#sym-2013906)

<a id="sym-2013883"></a>

## webrtc::RtpPacket::ReserveExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 137 · prototype

```
bool webrtc::RtpPacket::ReserveExtension()
```

[Разбор связанной реализации](symbols-2014.md#sym-2013907)

<a id="sym-2013884"></a>

## webrtc::RtpPacket::AllocateExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 141 · prototype

```
rtc::ArrayView<uint8_t> webrtc::RtpPacket::AllocateExtension(ExtensionType type,size_t length)
```

Комментарий исходника

```
Find or allocate an extension `type`. Returns view of size `length`
to write raw extension to or an empty view on failure.
```

<a id="sym-2013885"></a>

## webrtc::RtpPacket::FindExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 145 · prototype

```
rtc::ArrayView<const uint8_t> webrtc::RtpPacket::FindExtension(ExtensionType type) const
```

Комментарий исходника

```
Find an extension `type`.
Returns view of the raw extension or empty view on failure.
```

<a id="sym-2013886"></a>

## webrtc::RtpPacket::SetPayloadSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 148 · prototype

```
uint8_t * webrtc::RtpPacket::SetPayloadSize(size_t size_bytes)
```

Комментарий исходника

```
Reserve size_bytes for payload. Returns nullptr on failure.
```

<a id="sym-2013887"></a>

## webrtc::RtpPacket::AllocatePayload

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 150 · prototype

```
uint8_t * webrtc::RtpPacket::AllocatePayload(size_t size_bytes)
```

Комментарий исходника

```
Same as SetPayloadSize but doesn't guarantee to keep current payload.
```

<a id="sym-2013888"></a>

## webrtc::RtpPacket::SetPadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 152 · prototype

```
bool webrtc::RtpPacket::SetPadding(size_t padding_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013889"></a>

## webrtc::RtpPacket::ToString

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 155 · prototype

```
std::string webrtc::RtpPacket::ToString() const
```

Комментарий исходника

```
Returns debug string of RTP packet (without detailed extension info).
```

<a id="sym-2013890"></a>

## webrtc::RtpPacket::ExtensionInfo::ExtensionInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 159 · function

```
webrtc::RtpPacket::ExtensionInfo::ExtensionInfo(uint8_t id)
```

AST · строки 159–159

```
159 Инициализирует — : ExtensionInfo(id, 0, 0)
159 Пустое тело функции.
```

<a id="sym-2013891"></a>

## webrtc::RtpPacket::ExtensionInfo::ExtensionInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 160 · function

```
webrtc::RtpPacket::ExtensionInfo::ExtensionInfo(uint8_t id,uint8_t length,uint16_t offset)
```

AST · строки 160–161

```
161 Инициализирует — : id(id), length(length), offset(offset)
161 Пустое тело функции.
```

<a id="sym-2013892"></a>

## webrtc::RtpPacket::ParseBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 169 · prototype

```
bool webrtc::RtpPacket::ParseBuffer(const uint8_t * buffer,size_t size)
```

Комментарий исходника

```
Helper function for Parse. Fill header fields using data in given buffer,
but does not touch packet own buffer, leaving packet in invalid state.
```

<a id="sym-2013893"></a>

## webrtc::RtpPacket::FindExtensionInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 173 · prototype

```
const ExtensionInfo * webrtc::RtpPacket::FindExtensionInfo(int id) const
```

Комментарий исходника

```
Returns pointer to extension info for a given id. Returns nullptr if not
found.
```

<a id="sym-2013894"></a>

## webrtc::RtpPacket::FindOrCreateExtensionInfo

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 177 · prototype

```
ExtensionInfo & webrtc::RtpPacket::FindOrCreateExtensionInfo(int id)
```

Комментарий исходника

```
Returns reference to extension info for a given id. Creates a new entry
with the specified id if not found.
```

<a id="sym-2013895"></a>

## webrtc::RtpPacket::AllocateRawExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 181 · prototype

```
rtc::ArrayView<uint8_t> webrtc::RtpPacket::AllocateRawExtension(int id,size_t length)
```

Комментарий исходника

```
Allocates and returns place to store rtp header extension.
Returns empty arrayview on failure.
```

<a id="sym-2013896"></a>

## webrtc::RtpPacket::PromoteToTwoByteHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 185 · prototype

```
void webrtc::RtpPacket::PromoteToTwoByteHeaderExtension()
```

Комментарий исходника

```
Promotes existing one-byte header extensions to two-byte header extensions
by rewriting the data and updates the corresponding extension offsets.
```

<a id="sym-2013897"></a>

## webrtc::RtpPacket::SetExtensionLengthMaybeAddZeroPadding

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 187 · prototype

```
uint16_t webrtc::RtpPacket::SetExtensionLengthMaybeAddZeroPadding(size_t extensions_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013898"></a>

## webrtc::RtpPacket::WriteAt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 189 · function

```
uint8_t * webrtc::RtpPacket::WriteAt(size_t offset)
```

AST · строки 189–189

```
189 Возвращает buffer_.MutableData() + offset
```

<a id="sym-2013899"></a>

## webrtc::RtpPacket::WriteAt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 190 · function

```
void webrtc::RtpPacket::WriteAt(size_t offset,uint8_t byte)
```

AST · строки 190–192

```
191 Записывает в buffer_.MutableData()[offset] значение byte
```

<a id="sym-2013900"></a>

## webrtc::RtpPacket::ReadAt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 193 · function

```
const uint8_t * webrtc::RtpPacket::ReadAt(size_t offset) const
```

AST · строки 193–193

```
193 Возвращает buffer_.data() + offset
```

<a id="sym-2013901"></a>

## webrtc::RtpPacket::HasExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 212 · function

```
bool webrtc::RtpPacket::HasExtension() const
```

Возвращает результат HasExtension с аргументами Extension::kId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–214

```
213 Возвращает HasExtension(Extension::kId)
```

<a id="sym-2013902"></a>

## webrtc::RtpPacket::IsRegistered

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 217 · function

```
bool webrtc::RtpPacket::IsRegistered() const
```

Возвращает результат extensions_.IsRegistered с аргументами Extension::kId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
218 Возвращает extensions_.IsRegistered(Extension::kId)
```

<a id="sym-2013903"></a>

## webrtc::RtpPacket::GetExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 222 · function

```
bool webrtc::RtpPacket::GetExtension(FirstValue first,Values...values) const
```

AST · строки 222–227

```
223 Объявляет — auto raw = FindExtension(Extension::kId);
224 Если (raw.empty())
225   Возвращает false
226 Возвращает Extension::Parse(raw, first, values...)
```

<a id="sym-2013904"></a>

## webrtc::RtpPacket::GetExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 230 · function

```
absl::optional<typename Extension::value_type> webrtc::RtpPacket::GetExtension() const
```

AST · строки 230–236

```
231 Объявляет — absl::optional<typename Extension::value_type> result;
232 Объявляет — auto raw = FindExtension(Extension::kId);
233 Если (raw.empty() || !Extension::Parse(raw, &result.emplace()))
234   Записывает в result значение absl::nullopt
235 Возвращает result
```

<a id="sym-2013905"></a>

## webrtc::RtpPacket::GetRawExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 239 · function

```
rtc::ArrayView<const uint8_t> webrtc::RtpPacket::GetRawExtension() const
```

Возвращает результат FindExtension с аргументами Extension::kId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–241

```
240 Возвращает FindExtension(Extension::kId)
```

<a id="sym-2013906"></a>

## webrtc::RtpPacket::SetExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 244 · function

```
bool webrtc::RtpPacket::SetExtension(const Values &...values)
```

AST · строки 244–250

```
245 Объявляет — const size_t value_size = Extension::ValueSize(values...);
246 Объявляет — auto buffer = AllocateExtension(Extension::kId, value_size);
247 Если (buffer.empty())
248   Возвращает false
249 Возвращает Extension::Write(buffer, values...)
```

<a id="sym-2013907"></a>

## webrtc::RtpPacket::ReserveExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet.h, строка 253 · function

```
bool webrtc::RtpPacket::ReserveExtension()
```

AST · строки 253–259

```
254 Объявляет — auto buffer = AllocateExtension(Extension::kId, Extension::kValueSizeBytes);
255 Если (buffer.empty())
256   Возвращает false
257 Вызывает memset(buffer.data(), 0, Extension::kValueSizeBytes)
258 Возвращает true
```

<a id="sym-2013908"></a>

## webrtc::RtpPacketHistory::RtpPacketHistory

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 51 · prototype

```
webrtc::RtpPacketHistory::RtpPacketHistory(Clock * clock,bool enable_padding_prio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013909"></a>

## webrtc::RtpPacketHistory::RtpPacketHistory

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 53 · prototype

```
webrtc::RtpPacketHistory::RtpPacketHistory()
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013910"></a>

## webrtc::RtpPacketHistory::RtpPacketHistory

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 54 · prototype

```
webrtc::RtpPacketHistory::RtpPacketHistory(const RtpPacketHistory &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2013911"></a>

## webrtc::RtpPacketHistory::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 55 · prototype

```
RtpPacketHistory & webrtc::RtpPacketHistory::operator =(const RtpPacketHistory &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2013912"></a>

## webrtc::RtpPacketHistory::~RtpPacketHistory

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 57 · prototype

```
webrtc::RtpPacketHistory::~RtpPacketHistory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013913"></a>

## webrtc::RtpPacketHistory::SetStorePacketsStatus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 61 · prototype

```
void webrtc::RtpPacketHistory::SetStorePacketsStatus(StorageMode mode,size_t number_to_store)
```

Комментарий исходника

```
Set/get storage mode. Note that setting the state will clear the history,
even if setting the same state as is currently used.
```

<a id="sym-2013914"></a>

## webrtc::RtpPacketHistory::GetStorageMode

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 62 · prototype

```
StorageMode webrtc::RtpPacketHistory::GetStorageMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013915"></a>

## webrtc::RtpPacketHistory::SetRtt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 66 · prototype

```
void webrtc::RtpPacketHistory::SetRtt(TimeDelta rtt)
```

Комментарий исходника

```
Set RTT, used to avoid premature retransmission and to prevent over-writing
a packet in the history before we are reasonably sure it has been received.
```

<a id="sym-2013916"></a>

## webrtc::RtpPacketHistory::PutRtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 68 · prototype

```
void webrtc::RtpPacketHistory::PutRtpPacket(std::unique_ptr<RtpPacketToSend> packet,Timestamp send_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013917"></a>

## webrtc::RtpPacketHistory::GetPacketAndMarkAsPending

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 75 · prototype

```
std::unique_ptr<RtpPacketToSend> webrtc::RtpPacketHistory::GetPacketAndMarkAsPending(uint16_t sequence_number)
```

Комментарий исходника

```
Gets stored RTP packet corresponding to the input |sequence number|.
Returns nullptr if packet is not found or was (re)sent too recently.
If a packet copy is returned, it will be marked as pending transmission but
does not update send time, that must be done by MarkPacketAsSent().
```

<a id="sym-2013918"></a>

## webrtc::RtpPacketHistory::GetPacketAndMarkAsPending

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 83 · prototype

```
std::unique_ptr<RtpPacketToSend> webrtc::RtpPacketHistory::GetPacketAndMarkAsPending(uint16_t sequence_number,rtc::FunctionView<std::unique_ptr<RtpPacketToSend> (const RtpPacketToSend &)> encapsulate)
```

Комментарий исходника

```
In addition to getting packet and marking as sent, this method takes an
encapsulator function that takes a reference to the packet and outputs a
copy that may be wrapped in a container, eg RTX.
If the the encapsulator returns nullptr, the retransmit is aborted and the
packet will not be marked as pending.
```

<a id="sym-2013919"></a>

## webrtc::RtpPacketHistory::MarkPacketAsSent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 90 · prototype

```
void webrtc::RtpPacketHistory::MarkPacketAsSent(uint16_t sequence_number)
```

Комментарий исходника

```
Updates the send time for the given packet and increments the transmission
counter. Marks the packet as no longer being in the pacer queue.
```

<a id="sym-2013920"></a>

## webrtc::RtpPacketHistory::GetPacketState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 94 · prototype

```
bool webrtc::RtpPacketHistory::GetPacketState(uint16_t sequence_number) const
```

Комментарий исходника

```
Returns true if history contains packet with `sequence_number` and it can
be retransmitted.
```

<a id="sym-2013921"></a>

## webrtc::RtpPacketHistory::GetPayloadPaddingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 100 · prototype

```
std::unique_ptr<RtpPacketToSend> webrtc::RtpPacketHistory::GetPayloadPaddingPacket()
```

Комментарий исходника

```
Get the packet (if any) from the history, that is deemed most likely to
the remote side. This is calculated from heuristics such as packet age
and times retransmitted. Updated the send time of the packet, so is not
a const method.
```

<a id="sym-2013922"></a>

## webrtc::RtpPacketHistory::GetPayloadPaddingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 106 · prototype

```
std::unique_ptr<RtpPacketToSend> webrtc::RtpPacketHistory::GetPayloadPaddingPacket(rtc::FunctionView<std::unique_ptr<RtpPacketToSend> (const RtpPacketToSend &)> encapsulate)
```

Комментарий исходника

```
Same as GetPayloadPaddingPacket(void), but adds an encapsulation
that can be used for instance to encapsulate the packet in an RTX
container, or to abort getting the packet if the function returns
nullptr.
```

<a id="sym-2013923"></a>

## webrtc::RtpPacketHistory::CullAcknowledgedPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 111 · prototype

```
void webrtc::RtpPacketHistory::CullAcknowledgedPackets(rtc::ArrayView<const uint16_t> sequence_numbers)
```

Комментарий исходника

```
Cull packets that have been acknowledged as received by the remote end.
```

<a id="sym-2013924"></a>

## webrtc::RtpPacketHistory::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 115 · prototype

```
void webrtc::RtpPacketHistory::Clear()
```

Комментарий исходника

```
Remove all pending packets from the history, but keep storage mode and
capacity.
```

<a id="sym-2013925"></a>

## webrtc::RtpPacketHistory::StoredPacket::StoredPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 124 · prototype

```
webrtc::RtpPacketHistory::StoredPacket::StoredPacket()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013926"></a>

## webrtc::RtpPacketHistory::StoredPacket::StoredPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 125 · prototype

```
webrtc::RtpPacketHistory::StoredPacket::StoredPacket(std::unique_ptr<RtpPacketToSend> packet,Timestamp send_time,uint64_t insert_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013927"></a>

## webrtc::RtpPacketHistory::StoredPacket::StoredPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 128 · prototype

```
webrtc::RtpPacketHistory::StoredPacket::StoredPacket(StoredPacket &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013928"></a>

## webrtc::RtpPacketHistory::StoredPacket::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 129 · prototype

```
StoredPacket & webrtc::RtpPacketHistory::StoredPacket::operator =(StoredPacket &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013929"></a>

## webrtc::RtpPacketHistory::StoredPacket::~StoredPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 130 · prototype

```
webrtc::RtpPacketHistory::StoredPacket::~StoredPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013930"></a>

## webrtc::RtpPacketHistory::StoredPacket::insert_order

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 132 · function

```
uint64_t webrtc::RtpPacketHistory::StoredPacket::insert_order() const
```

AST · строки 132–132

```
132 Возвращает insert_order_
```

<a id="sym-2013931"></a>

## webrtc::RtpPacketHistory::StoredPacket::times_retransmitted

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 133 · function

```
size_t webrtc::RtpPacketHistory::StoredPacket::times_retransmitted() const
```

AST · строки 133–133

```
133 Возвращает times_retransmitted_
```

<a id="sym-2013932"></a>

## webrtc::RtpPacketHistory::StoredPacket::IncrementTimesRetransmitted

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 134 · prototype

```
void webrtc::RtpPacketHistory::StoredPacket::IncrementTimesRetransmitted(PacketPrioritySet * priority_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013933"></a>

## webrtc::RtpPacketHistory::StoredPacket::send_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 137 · function

```
Timestamp webrtc::RtpPacketHistory::StoredPacket::send_time() const
```

AST · строки 137–137

```
137 Возвращает send_time_
```

<a id="sym-2013934"></a>

## webrtc::RtpPacketHistory::StoredPacket::set_send_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 138 · function

```
void webrtc::RtpPacketHistory::StoredPacket::set_send_time(Timestamp value)
```

Выполняет присваивание send_time_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в send_time_ значение value
```

<a id="sym-2013935"></a>

## webrtc::RtpPacketHistory::MoreUseful::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 157 · prototype

```
bool webrtc::RtpPacketHistory::MoreUseful::operator ()(StoredPacket * lhs,StoredPacket * rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013936"></a>

## webrtc::RtpPacketHistory::VerifyRtt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 161 · prototype

```
bool webrtc::RtpPacketHistory::VerifyRtt(const StoredPacket & packet) const
```

Комментарий исходника

```
Helper method to check if packet has too recently been sent.
```

<a id="sym-2013937"></a>

## webrtc::RtpPacketHistory::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 163 · prototype

```
void webrtc::RtpPacketHistory::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013938"></a>

## webrtc::RtpPacketHistory::CullOldPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 164 · prototype

```
void webrtc::RtpPacketHistory::CullOldPackets()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013939"></a>

## webrtc::RtpPacketHistory::RemovePacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 167 · prototype

```
std::unique_ptr<RtpPacketToSend> webrtc::RtpPacketHistory::RemovePacket(int packet_index)
```

Комментарий исходника

```
Removes the packet from the history, and context/mapping that has been
stored. Returns the RTP packet instance contained within the StoredPacket.
```

<a id="sym-2013940"></a>

## webrtc::RtpPacketHistory::GetPacketIndex

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 169 · prototype

```
int webrtc::RtpPacketHistory::GetPacketIndex(uint16_t sequence_number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2013941"></a>

## webrtc::RtpPacketHistory::GetStoredPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 171 · prototype

```
StoredPacket * webrtc::RtpPacketHistory::GetStoredPacket(uint16_t sequence_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013942"></a>

## webrtc::RtpPacketHistory::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 177 · prototype

```
size_t number_to_store_ webrtc::RtpPacketHistory::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013943"></a>

## webrtc::RtpPacketHistory::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 178 · prototype

```
StorageMode mode_ webrtc::RtpPacketHistory::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013944"></a>

## webrtc::RtpPacketHistory::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 179 · prototype

```
TimeDelta rtt_ webrtc::RtpPacketHistory::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2013945"></a>

## webrtc::RtpPacketHistory::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 187 · prototype

```
std::deque<StoredPacket> packet_history_ webrtc::RtpPacketHistory::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Queue of stored packets, ordered by sequence number, with older packets in
the front and new packets being added to the back. Note that there may be
wrap-arounds so the back may have a lower sequence number.
Packets may also be removed out-of-order, in which case there will be
instances of StoredPacket with `packet_` set to nullptr. The first and last
entry in the queue will however always be populated.
```

<a id="sym-2013946"></a>

## webrtc::RtpPacketHistory::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 190 · prototype

```
uint64_t packets_inserted_ webrtc::RtpPacketHistory::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Total number of packets with inserted.
```

<a id="sym-2013947"></a>

## webrtc::RtpPacketHistory::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_history.h, строка 193 · prototype

```
PacketPrioritySet padding_priority_ webrtc::RtpPacketHistory::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Objects from `packet_history_` ordered by "most likely to be useful", used
in GetPayloadPaddingPacket().
```

<a id="sym-2013948"></a>

## webrtc::RtpPacketReceived::RtpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 30 · prototype

```
webrtc::RtpPacketReceived::RtpPacketReceived()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013949"></a>

## webrtc::RtpPacketReceived::RtpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 31 · prototype

```
webrtc::RtpPacketReceived::RtpPacketReceived(const ExtensionManager * extensions,webrtc::Timestamp arrival_time=webrtc::Timestamp::MinusInfinity ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2013950"></a>

## webrtc::RtpPacketReceived::RtpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 34 · prototype

```
webrtc::RtpPacketReceived::RtpPacketReceived(const RtpPacketReceived & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013951"></a>

## webrtc::RtpPacketReceived::RtpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 35 · prototype

```
webrtc::RtpPacketReceived::RtpPacketReceived(RtpPacketReceived && packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013952"></a>

## webrtc::RtpPacketReceived::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 37 · prototype

```
RtpPacketReceived & webrtc::RtpPacketReceived::operator =(const RtpPacketReceived & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013953"></a>

## webrtc::RtpPacketReceived::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 38 · prototype

```
RtpPacketReceived & webrtc::RtpPacketReceived::operator =(RtpPacketReceived && packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013954"></a>

## webrtc::RtpPacketReceived::~RtpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 40 · prototype

```
webrtc::RtpPacketReceived::~RtpPacketReceived()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013955"></a>

## webrtc::RtpPacketReceived::GetHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 44 · prototype

```
void webrtc::RtpPacketReceived::GetHeader(RTPHeader * header) const
```

Комментарий исходника

```
TODO(danilchap): Remove this function when all code update to use RtpPacket
directly. Function is there just for easier backward compatibilty.
```

<a id="sym-2013956"></a>

## webrtc::RtpPacketReceived::arrival_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 48 · function

```
webrtc::Timestamp webrtc::RtpPacketReceived::arrival_time() const
```

AST · строки 48–48

```
48 Возвращает arrival_time_
```

<a id="sym-2013957"></a>

## webrtc::RtpPacketReceived::set_arrival_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 49 · function

```
void webrtc::RtpPacketReceived::set_arrival_time(webrtc::Timestamp time)
```

Выполняет присваивание arrival_time_ из time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в arrival_time_ значение time
```

<a id="sym-2013958"></a>

## webrtc::RtpPacketReceived::recovered

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 52 · function

```
bool webrtc::RtpPacketReceived::recovered() const
```

AST · строки 52–52

```
52 Возвращает recovered_
```

<a id="sym-2013959"></a>

## webrtc::RtpPacketReceived::set_recovered

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 53 · function

```
void webrtc::RtpPacketReceived::set_recovered(bool value)
```

Выполняет присваивание recovered_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в recovered_ значение value
```

<a id="sym-2013960"></a>

## webrtc::RtpPacketReceived::payload_type_frequency

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 55 · function

```
int webrtc::RtpPacketReceived::payload_type_frequency() const
```

AST · строки 55–55

```
55 Возвращает payload_type_frequency_
```

<a id="sym-2013961"></a>

## webrtc::RtpPacketReceived::set_payload_type_frequency

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 56 · function

```
void webrtc::RtpPacketReceived::set_payload_type_frequency(int value)
```

Выполняет присваивание payload_type_frequency_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–58

```
57 Записывает в payload_type_frequency_ значение value
```

<a id="sym-2013962"></a>

## webrtc::RtpPacketReceived::additional_data

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 62 · function

```
rtc::scoped_refptr<rtc::RefCountedBase> webrtc::RtpPacketReceived::additional_data() const
```

AST · строки 62–64

```
63 Возвращает additional_data_
```

<a id="sym-2013963"></a>

## webrtc::RtpPacketReceived::set_additional_data

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_received.h, строка 65 · function

```
void webrtc::RtpPacketReceived::set_additional_data(rtc::scoped_refptr<rtc::RefCountedBase> data)
```

AST · строки 65–67

```
66 Записывает в additional_data_ значение std::move(data)
```

<a id="sym-2013964"></a>

## webrtc::RtpPacketToSend::RtpPacketToSend

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 38 · prototype

```
webrtc::RtpPacketToSend::RtpPacketToSend(const ExtensionManager * extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013965"></a>

## webrtc::RtpPacketToSend::RtpPacketToSend

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 39 · prototype

```
webrtc::RtpPacketToSend::RtpPacketToSend(const ExtensionManager * extensions,size_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013966"></a>

## webrtc::RtpPacketToSend::RtpPacketToSend

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 40 · prototype

```
webrtc::RtpPacketToSend::RtpPacketToSend(const RtpPacketToSend & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013967"></a>

## webrtc::RtpPacketToSend::RtpPacketToSend

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 41 · prototype

```
webrtc::RtpPacketToSend::RtpPacketToSend(RtpPacketToSend && packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013968"></a>

## webrtc::RtpPacketToSend::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 43 · prototype

```
RtpPacketToSend & webrtc::RtpPacketToSend::operator =(const RtpPacketToSend & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013969"></a>

## webrtc::RtpPacketToSend::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 44 · prototype

```
RtpPacketToSend & webrtc::RtpPacketToSend::operator =(RtpPacketToSend && packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013970"></a>

## webrtc::RtpPacketToSend::~RtpPacketToSend

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 46 · prototype

```
webrtc::RtpPacketToSend::~RtpPacketToSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2013971"></a>

## webrtc::RtpPacketToSend::capture_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 49 · function

```
webrtc::Timestamp webrtc::RtpPacketToSend::capture_time() const
```

AST · строки 49–49

```
49 Возвращает capture_time_
```

<a id="sym-2013972"></a>

## webrtc::RtpPacketToSend::set_capture_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 50 · function

```
void webrtc::RtpPacketToSend::set_capture_time(webrtc::Timestamp time)
```

Выполняет присваивание capture_time_ из time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в capture_time_ значение time
```

<a id="sym-2013973"></a>

## webrtc::RtpPacketToSend::set_packet_type

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 52 · function

```
void webrtc::RtpPacketToSend::set_packet_type(RtpPacketMediaType type)
```

Выполняет присваивание packet_type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в packet_type_ значение type
```

<a id="sym-2013974"></a>

## webrtc::RtpPacketToSend::packet_type

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 53 · function

```
absl::optional<RtpPacketMediaType> webrtc::RtpPacketToSend::packet_type() const
```

AST · строки 53–55

```
54 Возвращает packet_type_
```

<a id="sym-2013975"></a>

## webrtc::RtpPacketToSend::set_retransmitted_sequence_number

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 60 · function

```
void webrtc::RtpPacketToSend::set_retransmitted_sequence_number(uint16_t sequence_number)
```

Выполняет присваивание retransmitted_sequence_number_ из sequence_number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–62

```
61 Записывает в retransmitted_sequence_number_ значение sequence_number
```

<a id="sym-2013976"></a>

## webrtc::RtpPacketToSend::retransmitted_sequence_number

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 63 · function

```
absl::optional<uint16_t> webrtc::RtpPacketToSend::retransmitted_sequence_number() const
```

AST · строки 63–65

```
64 Возвращает retransmitted_sequence_number_
```

<a id="sym-2013977"></a>

## webrtc::RtpPacketToSend::set_allow_retransmission

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 67 · function

```
void webrtc::RtpPacketToSend::set_allow_retransmission(bool allow_retransmission)
```

Выполняет присваивание allow_retransmission_ из allow_retransmission. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–69

```
68 Записывает в allow_retransmission_ значение allow_retransmission
```

<a id="sym-2013978"></a>

## webrtc::RtpPacketToSend::allow_retransmission

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 70 · function

```
bool webrtc::RtpPacketToSend::allow_retransmission() const
```

AST · строки 70–70

```
70 Возвращает allow_retransmission_
```

<a id="sym-2013979"></a>

## webrtc::RtpPacketToSend::additional_data

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 74 · function

```
rtc::scoped_refptr<rtc::RefCountedBase> webrtc::RtpPacketToSend::additional_data() const
```

AST · строки 74–76

```
75 Возвращает additional_data_
```

<a id="sym-2013980"></a>

## webrtc::RtpPacketToSend::set_additional_data

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 77 · function

```
void webrtc::RtpPacketToSend::set_additional_data(rtc::scoped_refptr<rtc::RefCountedBase> data)
```

AST · строки 77–79

```
78 Записывает в additional_data_ значение std::move(data)
```

<a id="sym-2013981"></a>

## webrtc::RtpPacketToSend::set_packetization_finish_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 81 · function

```
void webrtc::RtpPacketToSend::set_packetization_finish_time(webrtc::Timestamp time)
```

AST · строки 81–85

```
82 Вызывает SetExtension<VideoTimingExtension>( VideoSendTiming::GetDeltaCappedMs(time - capture_time_), VideoTimingExtension::kPacketizationFinishDeltaOffset)
```

<a id="sym-2013982"></a>

## webrtc::RtpPacketToSend::set_pacer_exit_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 87 · function

```
void webrtc::RtpPacketToSend::set_pacer_exit_time(webrtc::Timestamp time)
```

AST · строки 87–91

```
88 Вызывает SetExtension<VideoTimingExtension>( VideoSendTiming::GetDeltaCappedMs(time - capture_time_), VideoTimingExtension::kPacerExitDeltaOffset)
```

<a id="sym-2013983"></a>

## webrtc::RtpPacketToSend::set_network_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 93 · function

```
void webrtc::RtpPacketToSend::set_network_time(webrtc::Timestamp time)
```

AST · строки 93–97

```
94 Вызывает SetExtension<VideoTimingExtension>( VideoSendTiming::GetDeltaCappedMs(time - capture_time_), VideoTimingExtension::kNetworkTimestampDeltaOffset)
```

<a id="sym-2013984"></a>

## webrtc::RtpPacketToSend::set_network2_time

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 99 · function

```
void webrtc::RtpPacketToSend::set_network2_time(webrtc::Timestamp time)
```

AST · строки 99–103

```
100 Вызывает SetExtension<VideoTimingExtension>( VideoSendTiming::GetDeltaCappedMs(time - capture_time_), VideoTimingExtension::kNetwork2TimestampDeltaOffset)
```

<a id="sym-2013985"></a>

## webrtc::RtpPacketToSend::set_first_packet_of_frame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 106 · function

```
void webrtc::RtpPacketToSend::set_first_packet_of_frame(bool is_first_packet)
```

Выполняет присваивание is_first_packet_of_frame_ из is_first_packet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–108

```
107 Записывает в is_first_packet_of_frame_ значение is_first_packet
```

<a id="sym-2013986"></a>

## webrtc::RtpPacketToSend::is_first_packet_of_frame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 109 · function

```
bool webrtc::RtpPacketToSend::is_first_packet_of_frame() const
```

AST · строки 109–109

```
109 Возвращает is_first_packet_of_frame_
```

<a id="sym-2013987"></a>

## webrtc::RtpPacketToSend::set_is_key_frame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 112 · function

```
void webrtc::RtpPacketToSend::set_is_key_frame(bool is_key_frame)
```

Выполняет присваивание is_key_frame_ из is_key_frame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в is_key_frame_ значение is_key_frame
```

<a id="sym-2013988"></a>

## webrtc::RtpPacketToSend::is_key_frame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 113 · function

```
bool webrtc::RtpPacketToSend::is_key_frame() const
```

AST · строки 113–113

```
113 Возвращает is_key_frame_
```

<a id="sym-2013989"></a>

## webrtc::RtpPacketToSend::set_fec_protect_packet

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 116 · function

```
void webrtc::RtpPacketToSend::set_fec_protect_packet(bool protect)
```

Выполняет присваивание fec_protect_packet_ из protect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в fec_protect_packet_ значение protect
```

<a id="sym-2013990"></a>

## webrtc::RtpPacketToSend::fec_protect_packet

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 117 · function

```
bool webrtc::RtpPacketToSend::fec_protect_packet() const
```

AST · строки 117–117

```
117 Возвращает fec_protect_packet_
```

<a id="sym-2013991"></a>

## webrtc::RtpPacketToSend::set_is_red

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 121 · function

```
void webrtc::RtpPacketToSend::set_is_red(bool is_red)
```

Выполняет присваивание is_red_ из is_red. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в is_red_ значение is_red
```

<a id="sym-2013992"></a>

## webrtc::RtpPacketToSend::is_red

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 122 · function

```
bool webrtc::RtpPacketToSend::is_red() const
```

AST · строки 122–122

```
122 Возвращает is_red_
```

<a id="sym-2013993"></a>

## webrtc::RtpPacketToSend::set_time_in_send_queue

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 126 · function

```
void webrtc::RtpPacketToSend::set_time_in_send_queue(TimeDelta time_in_send_queue)
```

Выполняет присваивание time_in_send_queue_ из time_in_send_queue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–128

```
127 Записывает в time_in_send_queue_ значение time_in_send_queue
```

<a id="sym-2013994"></a>

## webrtc::RtpPacketToSend::time_in_send_queue

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packet_to_send.h, строка 129 · function

```
absl::optional<TimeDelta> webrtc::RtpPacketToSend::time_in_send_queue() const
```

AST · строки 129–131

```
130 Возвращает time_in_send_queue_
```

<a id="sym-2013995"></a>

## webrtc::RtpPacketizerAv1::RtpPacketizerAv1

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1.h, строка 27 · prototype

```
webrtc::RtpPacketizerAv1::RtpPacketizerAv1(rtc::ArrayView<const uint8_t> payload,PayloadSizeLimits limits,VideoFrameType frame_type,bool is_last_frame_in_picture)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013996"></a>

## webrtc::RtpPacketizerAv1::~RtpPacketizerAv1

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1.h, строка 31 · prototype

```
webrtc::RtpPacketizerAv1::~RtpPacketizerAv1()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2013997"></a>

## webrtc::RtpPacketizerAv1::NumPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1.h, строка 33 · function

```
size_t webrtc::RtpPacketizerAv1::NumPackets() const
```

AST · строки 33–33

```
33 Возвращает packets_.size() - packet_index_
```

<a id="sym-2013998"></a>

## webrtc::RtpPacketizerAv1::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1.h, строка 34 · prototype

```
bool webrtc::RtpPacketizerAv1::NextPacket(RtpPacketToSend * packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2013999"></a>

## webrtc::RtpPacketizerAv1::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1.h, строка 44 · function

```
webrtc::RtpPacketizerAv1::Packet::Packet(int first_obu_index)
```

AST · строки 44–44

```
44 Инициализирует — : first_obu(first_obu_index)
44 Пустое тело функции.
```

<a id="sym-2014000"></a>

## webrtc::RtpPacketizerAv1::ParseObus

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/rtp_packetizer_av1.h, строка 56 · prototype

```
std::vector<Obu> webrtc::RtpPacketizerAv1::ParseObus(rtc::ArrayView<const uint8_t> payload)
```

Комментарий исходника

```
Parses the payload into serie of OBUs.
```

