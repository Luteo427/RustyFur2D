# Записи 2027001–2028000

[По модулям](README.md) · [Предыдущий том](symbols-2027.md) · [Следующий том](symbols-2029.md)

<a id="sym-2027001"></a>

## webrtc::test::CallClient::~CallClient

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 108 · prototype

```
webrtc::test::CallClient::~CallClient()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027002"></a>

## webrtc::test::CallClient::CallClient

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 110 · prototype

```
webrtc::test::CallClient::CallClient(const CallClient &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027003"></a>

## webrtc::test::CallClient::operator =

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 111 · prototype

```
CallClient & webrtc::test::CallClient::operator =(const CallClient &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027004"></a>

## webrtc::test::CallClient::StatsPrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 113 · prototype

```
ColumnPrinter webrtc::test::CallClient::StatsPrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027005"></a>

## webrtc::test::CallClient::GetStats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 114 · prototype

```
Call::Stats webrtc::test::CallClient::GetStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027006"></a>

## webrtc::test::CallClient::send_bandwidth

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 115 · function

```
DataRate webrtc::test::CallClient::send_bandwidth()
```

AST · строки 115–117

```
116 Возвращает DataRate::BitsPerSec(GetStats().send_bandwidth_bps)
```

<a id="sym-2027007"></a>

## webrtc::test::CallClient::target_rate

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 118 · prototype

```
DataRate webrtc::test::CallClient::target_rate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027008"></a>

## webrtc::test::CallClient::stable_target_rate

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 119 · prototype

```
DataRate webrtc::test::CallClient::stable_target_rate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027009"></a>

## webrtc::test::CallClient::padding_rate

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 120 · prototype

```
DataRate webrtc::test::CallClient::padding_rate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027010"></a>

## webrtc::test::CallClient::UpdateBitrateConstraints

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 121 · prototype

```
void webrtc::test::CallClient::UpdateBitrateConstraints(const BitrateConstraints & constraints)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027011"></a>

## webrtc::test::CallClient::SetRemoteBitrate

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 122 · prototype

```
void webrtc::test::CallClient::SetRemoteBitrate(DataRate bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027012"></a>

## webrtc::test::CallClient::OnPacketReceived

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 124 · prototype

```
void webrtc::test::CallClient::OnPacketReceived(EmulatedIpPacket packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027013"></a>

## webrtc::test::CallClient::GetLogWriter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 125 · prototype

```
std::unique_ptr<RtcEventLogOutput> webrtc::test::CallClient::GetLogWriter(std::string name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027014"></a>

## webrtc::test::CallClient::SendTask

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 130 · prototype

```
void webrtc::test::CallClient::SendTask(std::function<void ()> task)
```

Комментарий исходника

```
Exposed publicly so that tests can execute tasks such as querying stats
for media streams in the expected runtime environment (essentially what
CallClient does internally for GetStats()).
```

<a id="sym-2027015"></a>

## webrtc::test::CallClient::GetNextVideoSsrc

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 142 · prototype

```
uint32_t webrtc::test::CallClient::GetNextVideoSsrc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027016"></a>

## webrtc::test::CallClient::GetNextVideoLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 143 · prototype

```
uint32_t webrtc::test::CallClient::GetNextVideoLocalSsrc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027017"></a>

## webrtc::test::CallClient::GetNextAudioSsrc

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 144 · prototype

```
uint32_t webrtc::test::CallClient::GetNextAudioSsrc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027018"></a>

## webrtc::test::CallClient::GetNextAudioLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 145 · prototype

```
uint32_t webrtc::test::CallClient::GetNextAudioLocalSsrc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027019"></a>

## webrtc::test::CallClient::GetNextRtxSsrc

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 146 · prototype

```
uint32_t webrtc::test::CallClient::GetNextRtxSsrc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027020"></a>

## webrtc::test::CallClient::Bind

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 147 · prototype

```
int16_t webrtc::test::CallClient::Bind(EmulatedEndpoint * endpoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027021"></a>

## webrtc::test::CallClient::UnBind

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 148 · prototype

```
void webrtc::test::CallClient::UnBind()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027022"></a>

## webrtc::test::CallClientPair::~CallClientPair

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 174 · prototype

```
webrtc::test::CallClientPair::~CallClientPair()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027023"></a>

## webrtc::test::CallClientPair::CallClientPair

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 176 · prototype

```
webrtc::test::CallClientPair::CallClientPair(const CallClientPair &)
```

Явное объявление · строки 176–176

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027024"></a>

## webrtc::test::CallClientPair::operator =

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 177 · prototype

```
CallClientPair & webrtc::test::CallClientPair::operator =(const CallClientPair &)
```

Явное объявление · строки 177–177

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027025"></a>

## webrtc::test::CallClientPair::first

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 179 · function

```
CallClient * webrtc::test::CallClientPair::first()
```

AST · строки 179–179

```
179 Возвращает first_
```

<a id="sym-2027026"></a>

## webrtc::test::CallClientPair::second

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 180 · function

```
CallClient * webrtc::test::CallClientPair::second()
```

AST · строки 180–180

```
180 Возвращает second_
```

<a id="sym-2027027"></a>

## webrtc::test::CallClientPair::forward

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 181 · function

```
std::pair<CallClient *,CallClient * > webrtc::test::CallClientPair::forward()
```

AST · строки 181–181

```
181 Возвращает {first(), second()}
```

<a id="sym-2027028"></a>

## webrtc::test::CallClientPair::reverse

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 182 · function

```
std::pair<CallClient *,CallClient * > webrtc::test::CallClientPair::reverse()
```

AST · строки 182–182

```
182 Возвращает {second(), first()}
```

<a id="sym-2027029"></a>

## webrtc::test::CallClientPair::CallClientPair

Source/ThirdParty/WebRTC/5414/Include/test/scenario/call_client.h, строка 186 · function

```
webrtc::test::CallClientPair::CallClientPair(CallClient * first,CallClient * second)
```

AST · строки 186–187

```
187 Инициализирует — : first_(first), second_(second)
187 Пустое тело функции.
```

<a id="sym-2027030"></a>

## webrtc::test::ColumnPrinter::ColumnPrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 24 · prototype

```
webrtc::test::ColumnPrinter::ColumnPrinter(const ColumnPrinter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027031"></a>

## webrtc::test::ColumnPrinter::~ColumnPrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 25 · prototype

```
webrtc::test::ColumnPrinter::~ColumnPrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027032"></a>

## webrtc::test::ColumnPrinter::Fixed

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 26 · prototype

```
ColumnPrinter webrtc::test::ColumnPrinter::Fixed(const char * headers,std::string fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027033"></a>

## webrtc::test::ColumnPrinter::Lambda

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 27 · prototype

```
ColumnPrinter webrtc::test::ColumnPrinter::Lambda(const char * headers,std::function<void (rtc::SimpleStringBuilder &)> printer,size_t max_length=256)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027034"></a>

## webrtc::test::ColumnPrinter::ColumnPrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 39 · prototype

```
webrtc::test::ColumnPrinter::ColumnPrinter(const char * headers,std::function<void (rtc::SimpleStringBuilder &)> printer,size_t max_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027035"></a>

## webrtc::test::StatesPrinter::StatesPrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 46 · prototype

```
webrtc::test::StatesPrinter::StatesPrinter(std::unique_ptr<RtcEventLogOutput> writer,std::vector<ColumnPrinter> printers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027036"></a>

## webrtc::test::StatesPrinter::~StatesPrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 49 · prototype

```
webrtc::test::StatesPrinter::~StatesPrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027037"></a>

## webrtc::test::StatesPrinter::StatesPrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 51 · prototype

```
webrtc::test::StatesPrinter::StatesPrinter(const StatesPrinter &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027038"></a>

## webrtc::test::StatesPrinter::operator =

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 52 · prototype

```
StatesPrinter & webrtc::test::StatesPrinter::operator =(const StatesPrinter &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027039"></a>

## webrtc::test::StatesPrinter::PrintHeaders

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 54 · prototype

```
void webrtc::test::StatesPrinter::PrintHeaders()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027040"></a>

## webrtc::test::StatesPrinter::PrintRow

Source/ThirdParty/WebRTC/5414/Include/test/scenario/column_printer.h, строка 55 · prototype

```
void webrtc::test::StatesPrinter::PrintRow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027041"></a>

## webrtc::test::CreateHardwareEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/test/scenario/hardware_codecs.h, строка 20 · prototype

```
std::unique_ptr<VideoEncoderFactory> webrtc::test::CreateHardwareEncoderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027042"></a>

## webrtc::test::CreateHardwareDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/test/scenario/hardware_codecs.h, строка 21 · prototype

```
std::unique_ptr<VideoDecoderFactory> webrtc::test::CreateHardwareDecoderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027043"></a>

## webrtc::test::SimulationNode::SimulationNode

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 34 · prototype

```
webrtc::test::SimulationNode::SimulationNode(NetworkSimulationConfig config,SimulatedNetwork * behavior,EmulatedNetworkNode * network_node)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027044"></a>

## webrtc::test::SimulationNode::CreateBehavior

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 37 · prototype

```
std::unique_ptr<SimulatedNetwork> webrtc::test::SimulationNode::CreateBehavior(NetworkSimulationConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027045"></a>

## webrtc::test::SimulationNode::UpdateConfig

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 40 · prototype

```
void webrtc::test::SimulationNode::UpdateConfig(std::function<void (NetworkSimulationConfig *)> modifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027046"></a>

## webrtc::test::SimulationNode::PauseTransmissionUntil

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 41 · prototype

```
void webrtc::test::SimulationNode::PauseTransmissionUntil(Timestamp until)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027047"></a>

## webrtc::test::SimulationNode::ConfigPrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 42 · prototype

```
ColumnPrinter webrtc::test::SimulationNode::ConfigPrinter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027048"></a>

## webrtc::test::SimulationNode::node

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 43 · function

```
EmulatedNetworkNode * webrtc::test::SimulationNode::node()
```

AST · строки 43–43

```
43 Возвращает network_node_
```

<a id="sym-2027049"></a>

## webrtc::test::NetworkNodeTransport::NetworkNodeTransport

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 53 · prototype

```
webrtc::test::NetworkNodeTransport::NetworkNodeTransport(Clock * sender_clock,Call * sender_call)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027050"></a>

## webrtc::test::NetworkNodeTransport::SendRtp

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 56 · prototype

```
bool webrtc::test::NetworkNodeTransport::SendRtp(const uint8_t * packet,size_t length,const PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027051"></a>

## webrtc::test::NetworkNodeTransport::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 59 · prototype

```
bool webrtc::test::NetworkNodeTransport::SendRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027052"></a>

## webrtc::test::NetworkNodeTransport::Connect

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 61 · prototype

```
void webrtc::test::NetworkNodeTransport::Connect(EmulatedEndpoint * endpoint,const rtc::SocketAddress & receiver_address,DataSize packet_overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027053"></a>

## webrtc::test::NetworkNodeTransport::Disconnect

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 64 · prototype

```
void webrtc::test::NetworkNodeTransport::Disconnect()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027054"></a>

## webrtc::test::NetworkNodeTransport::packet_overhead

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 66 · function

```
DataSize webrtc::test::NetworkNodeTransport::packet_overhead()
```

AST · строки 66–69

```
67 Объявляет — MutexLock lock(&mutex_);
68 Возвращает packet_overhead_
```

<a id="sym-2027055"></a>

## webrtc::test::NetworkNodeTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 75 · prototype

```
EmulatedEndpoint * endpoint_ webrtc::test::NetworkNodeTransport::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027056"></a>

## webrtc::test::NetworkNodeTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 76 · prototype

```
rtc::SocketAddress local_address_ webrtc::test::NetworkNodeTransport::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027057"></a>

## webrtc::test::NetworkNodeTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 77 · prototype

```
rtc::SocketAddress remote_address_ webrtc::test::NetworkNodeTransport::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027058"></a>

## webrtc::test::NetworkNodeTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 78 · prototype

```
DataSize packet_overhead_ webrtc::test::NetworkNodeTransport::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027059"></a>

## webrtc::test::NetworkNodeTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/scenario/network_node.h, строка 79 · prototype

```
rtc::NetworkRoute current_network_route_ webrtc::test::NetworkNodeTransport::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027060"></a>

## webrtc::test::VideoFramesStats::AddFrameInfo

Source/ThirdParty/WebRTC/5414/Include/test/scenario/performance_stats.h, строка 46 · prototype

```
void webrtc::test::VideoFramesStats::AddFrameInfo(const VideoFrameBuffer & frame,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027061"></a>

## webrtc::test::VideoFramesStats::AddStats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/performance_stats.h, строка 47 · prototype

```
void webrtc::test::VideoFramesStats::AddStats(const VideoFramesStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027062"></a>

## webrtc::test::VideoQualityStats::AddStats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/performance_stats.h, строка 77 · prototype

```
void webrtc::test::VideoQualityStats::AddStats(const VideoQualityStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027063"></a>

## webrtc::test::Scenario::Scenario

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 45 · prototype

```
webrtc::test::Scenario::Scenario()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027064"></a>

## webrtc::test::Scenario::Scenario

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 46 · prototype

```
webrtc::test::Scenario::Scenario(const testing::TestInfo * test_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027065"></a>

## webrtc::test::Scenario::Scenario

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 47 · prototype

```
webrtc::test::Scenario::Scenario(absl::string_view file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027066"></a>

## webrtc::test::Scenario::Scenario

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 48 · prototype

```
webrtc::test::Scenario::Scenario(absl::string_view file_name,bool real_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027067"></a>

## webrtc::test::Scenario::Scenario

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 49 · prototype

```
webrtc::test::Scenario::Scenario(std::unique_ptr<LogWriterFactoryInterface> log_writer_manager,bool real_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027068"></a>

## webrtc::test::Scenario::~Scenario

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 52 · prototype

```
webrtc::test::Scenario::~Scenario()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027069"></a>

## webrtc::test::Scenario::Scenario

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 54 · prototype

```
webrtc::test::Scenario::Scenario(const Scenario &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027070"></a>

## webrtc::test::Scenario::operator =

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 55 · prototype

```
Scenario & webrtc::test::Scenario::operator =(const Scenario &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027071"></a>

## webrtc::test::Scenario::net

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 57 · function

```
NetworkEmulationManagerImpl * webrtc::test::Scenario::net()
```

Применяет унарный оператор & к network_manager_ и возвращает результат.

AST · строки 57–57

```
57 Возвращает &network_manager_
```

<a id="sym-2027072"></a>

## webrtc::test::Scenario::CreateSimulationNode

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 59 · prototype

```
EmulatedNetworkNode * webrtc::test::Scenario::CreateSimulationNode(NetworkSimulationConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027073"></a>

## webrtc::test::Scenario::CreateSimulationNode

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 60 · prototype

```
EmulatedNetworkNode * webrtc::test::Scenario::CreateSimulationNode(std::function<void (NetworkSimulationConfig *)> config_modifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027074"></a>

## webrtc::test::Scenario::CreateMutableSimulationNode

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 63 · prototype

```
SimulationNode * webrtc::test::Scenario::CreateMutableSimulationNode(NetworkSimulationConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027075"></a>

## webrtc::test::Scenario::CreateMutableSimulationNode

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 64 · prototype

```
SimulationNode * webrtc::test::Scenario::CreateMutableSimulationNode(std::function<void (NetworkSimulationConfig *)> config_modifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027076"></a>

## webrtc::test::Scenario::CreateClient

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 67 · prototype

```
CallClient * webrtc::test::Scenario::CreateClient(absl::string_view name,CallClientConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027077"></a>

## webrtc::test::Scenario::CreateClient

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 68 · prototype

```
CallClient * webrtc::test::Scenario::CreateClient(absl::string_view name,std::function<void (CallClientConfig *)> config_modifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027078"></a>

## webrtc::test::Scenario::CreateRoutes

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 72 · prototype

```
CallClientPair * webrtc::test::Scenario::CreateRoutes(CallClient * first,std::vector<EmulatedNetworkNode * > send_link,CallClient * second,std::vector<EmulatedNetworkNode * > return_link)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027079"></a>

## webrtc::test::Scenario::CreateRoutes

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 77 · prototype

```
CallClientPair * webrtc::test::Scenario::CreateRoutes(CallClient * first,std::vector<EmulatedNetworkNode * > send_link,DataSize first_overhead,CallClient * second,std::vector<EmulatedNetworkNode * > return_link,DataSize second_overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027080"></a>

## webrtc::test::Scenario::ChangeRoute

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 84 · prototype

```
void webrtc::test::Scenario::ChangeRoute(std::pair<CallClient *,CallClient * > clients,std::vector<EmulatedNetworkNode * > over_nodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027081"></a>

## webrtc::test::Scenario::ChangeRoute

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 87 · prototype

```
void webrtc::test::Scenario::ChangeRoute(std::pair<CallClient *,CallClient * > clients,std::vector<EmulatedNetworkNode * > over_nodes,DataSize overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027082"></a>

## webrtc::test::Scenario::CreateVideoStream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 91 · prototype

```
VideoStreamPair * webrtc::test::Scenario::CreateVideoStream(std::pair<CallClient *,CallClient * > clients,std::function<void (VideoStreamConfig *)> config_modifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027083"></a>

## webrtc::test::Scenario::CreateVideoStream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 94 · prototype

```
VideoStreamPair * webrtc::test::Scenario::CreateVideoStream(std::pair<CallClient *,CallClient * > clients,VideoStreamConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027084"></a>

## webrtc::test::Scenario::CreateAudioStream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 98 · prototype

```
AudioStreamPair * webrtc::test::Scenario::CreateAudioStream(std::pair<CallClient *,CallClient * > clients,std::function<void (AudioStreamConfig *)> config_modifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027085"></a>

## webrtc::test::Scenario::CreateAudioStream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 101 · prototype

```
AudioStreamPair * webrtc::test::Scenario::CreateAudioStream(std::pair<CallClient *,CallClient * > clients,AudioStreamConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027086"></a>

## webrtc::test::Scenario::Every

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 107 · prototype

```
void webrtc::test::Scenario::Every(TimeDelta interval,absl::AnyInvocable<void (TimeDelta)> function)
```

Комментарий исходника

```
Runs the provided function with a fixed interval. For real time tests,
`function` starts being called after `interval` from the call to Every().
```

<a id="sym-2027087"></a>

## webrtc::test::Scenario::Every

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 108 · prototype

```
void webrtc::test::Scenario::Every(TimeDelta interval,absl::AnyInvocable<void ()> function)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027088"></a>

## webrtc::test::Scenario::Post

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 112 · prototype

```
void webrtc::test::Scenario::Post(absl::AnyInvocable<void ()&&> function)
```

Комментарий исходника

```
Runs the provided function on the internal task queue. This ensure that
it's run on the main thread for simulated time tests.
```

<a id="sym-2027089"></a>

## webrtc::test::Scenario::At

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 117 · prototype

```
void webrtc::test::Scenario::At(TimeDelta offset,absl::AnyInvocable<void ()&&> function)
```

Комментарий исходника

```
Runs the provided function after given duration has passed. For real time
tests, `function` is called after `target_time_since_start` from the call
to Every().
```

<a id="sym-2027090"></a>

## webrtc::test::Scenario::NetworkDelayedAction

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 120 · prototype

```
void webrtc::test::Scenario::NetworkDelayedAction(std::vector<EmulatedNetworkNode * > over_nodes,size_t packet_size,std::function<void ()> action)
```

Комментарий исходника

```
Sends a packet over the nodes and runs `action` when it has been delivered.
```

<a id="sym-2027091"></a>

## webrtc::test::Scenario::RunFor

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 125 · prototype

```
void webrtc::test::Scenario::RunFor(TimeDelta duration)
```

Комментарий исходника

```
Runs the scenario for the given time.
```

<a id="sym-2027092"></a>

## webrtc::test::Scenario::RunUntil

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 127 · prototype

```
void webrtc::test::Scenario::RunUntil(TimeDelta target_time_since_start)
```

Комментарий исходника

```
Runs the scenario until `target_time_since_start`.
```

<a id="sym-2027093"></a>

## webrtc::test::Scenario::RunUntil

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 131 · prototype

```
void webrtc::test::Scenario::RunUntil(TimeDelta target_time_since_start,TimeDelta check_interval,std::function<bool ()> exit_function)
```

Комментарий исходника

```
Runs the scenario until `target_time_since_start` or `exit_function`
returns true. `exit_function` is polled after each `check_interval` has
passed.
```

<a id="sym-2027094"></a>

## webrtc::test::Scenario::Start

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 134 · prototype

```
void webrtc::test::Scenario::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027095"></a>

## webrtc::test::Scenario::Stop

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 135 · prototype

```
void webrtc::test::Scenario::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027096"></a>

## webrtc::test::Scenario::TriggerPacketBurst

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 138 · prototype

```
void webrtc::test::Scenario::TriggerPacketBurst(std::vector<EmulatedNetworkNode * > over_nodes,size_t num_packets,size_t packet_size)
```

Комментарий исходника

```
Triggers sending of dummy packets over the given nodes.
```

<a id="sym-2027097"></a>

## webrtc::test::Scenario::TimePrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 142 · prototype

```
ColumnPrinter webrtc::test::Scenario::TimePrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027098"></a>

## webrtc::test::Scenario::CreatePrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 143 · prototype

```
StatesPrinter * webrtc::test::Scenario::CreatePrinter(absl::string_view name,TimeDelta interval,std::vector<ColumnPrinter> printers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027099"></a>

## webrtc::test::Scenario::Now

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 148 · prototype

```
Timestamp webrtc::test::Scenario::Now()
```

Комментарий исходника

```
Returns the current time.
```

<a id="sym-2027100"></a>

## webrtc::test::Scenario::TimeSinceStart

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 150 · prototype

```
TimeDelta webrtc::test::Scenario::TimeSinceStart()
```

Комментарий исходника

```
Return the duration of the current session so far.
```

<a id="sym-2027101"></a>

## webrtc::test::Scenario::GetLogWriter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 152 · function

```
std::unique_ptr<RtcEventLogOutput> webrtc::test::Scenario::GetLogWriter(absl::string_view name)
```

AST · строки 152–156

```
153 Если (!log_writer_factory_ || name.empty())
154   Возвращает nullptr
155 Возвращает log_writer_factory_->Create(name)
```

<a id="sym-2027102"></a>

## webrtc::test::Scenario::GetLogWriterFactory

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 157 · function

```
std::unique_ptr<LogWriterFactoryInterface> webrtc::test::Scenario::GetLogWriterFactory(absl::string_view name)
```

AST · строки 157–163

```
159 Если (!log_writer_factory_ || name.empty())
160   Возвращает nullptr
161 Возвращает std::make_unique<LogWriterFactoryAddPrefix>( log_writer_factory_.get(), name)
```

<a id="sym-2027103"></a>

## webrtc::test::Scenario::TimeUntilTarget

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario.h, строка 166 · prototype

```
TimeDelta webrtc::test::Scenario::TimeUntilTarget(TimeDelta target_time_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027104"></a>

## webrtc::test::TransportControllerConfig::Rates::Rates

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 43 · prototype

```
webrtc::test::TransportControllerConfig::Rates::Rates()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027105"></a>

## webrtc::test::TransportControllerConfig::Rates::Rates

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 44 · prototype

```
webrtc::test::TransportControllerConfig::Rates::Rates(const Rates &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027106"></a>

## webrtc::test::TransportControllerConfig::Rates::~Rates

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 45 · prototype

```
webrtc::test::TransportControllerConfig::Rates::~Rates()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027107"></a>

## webrtc::test::PacketStreamConfig::PacketStreamConfig

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 60 · prototype

```
webrtc::test::PacketStreamConfig::PacketStreamConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027108"></a>

## webrtc::test::PacketStreamConfig::PacketStreamConfig

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 61 · prototype

```
webrtc::test::PacketStreamConfig::PacketStreamConfig(const PacketStreamConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027109"></a>

## webrtc::test::PacketStreamConfig::~PacketStreamConfig

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 62 · prototype

```
webrtc::test::PacketStreamConfig::~PacketStreamConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027110"></a>

## webrtc::test::VideoStreamConfig::Encoder::Encoder

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 118 · prototype

```
webrtc::test::VideoStreamConfig::Encoder::Encoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027111"></a>

## webrtc::test::VideoStreamConfig::Encoder::Encoder

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 119 · prototype

```
webrtc::test::VideoStreamConfig::Encoder::Encoder(const Encoder &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027112"></a>

## webrtc::test::VideoStreamConfig::Encoder::~Encoder

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 120 · prototype

```
webrtc::test::VideoStreamConfig::Encoder::~Encoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027113"></a>

## webrtc::test::VideoStreamConfig::Stream::Stream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 150 · prototype

```
webrtc::test::VideoStreamConfig::Stream::Stream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027114"></a>

## webrtc::test::VideoStreamConfig::Stream::Stream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 151 · prototype

```
webrtc::test::VideoStreamConfig::Stream::Stream(const Stream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027115"></a>

## webrtc::test::VideoStreamConfig::Stream::~Stream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 152 · prototype

```
webrtc::test::VideoStreamConfig::Stream::~Stream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027116"></a>

## webrtc::test::AudioStreamConfig::AudioStreamConfig

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 172 · prototype

```
webrtc::test::AudioStreamConfig::AudioStreamConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027117"></a>

## webrtc::test::AudioStreamConfig::AudioStreamConfig

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 173 · prototype

```
webrtc::test::AudioStreamConfig::AudioStreamConfig(const AudioStreamConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027118"></a>

## webrtc::test::AudioStreamConfig::~AudioStreamConfig

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 174 · prototype

```
webrtc::test::AudioStreamConfig::~AudioStreamConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027119"></a>

## webrtc::test::AudioStreamConfig::Encoder::Encoder

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 192 · prototype

```
webrtc::test::AudioStreamConfig::Encoder::Encoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027120"></a>

## webrtc::test::AudioStreamConfig::Encoder::Encoder

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 193 · prototype

```
webrtc::test::AudioStreamConfig::Encoder::Encoder(const Encoder &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027121"></a>

## webrtc::test::AudioStreamConfig::Encoder::~Encoder

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 194 · prototype

```
webrtc::test::AudioStreamConfig::Encoder::~Encoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027122"></a>

## webrtc::test::AudioStreamConfig::Stream::Stream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 203 · prototype

```
webrtc::test::AudioStreamConfig::Stream::Stream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027123"></a>

## webrtc::test::AudioStreamConfig::Stream::Stream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 204 · prototype

```
webrtc::test::AudioStreamConfig::Stream::Stream(const Stream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027124"></a>

## webrtc::test::AudioStreamConfig::Stream::~Stream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/scenario_config.h, строка 205 · prototype

```
webrtc::test::AudioStreamConfig::Stream::~Stream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027125"></a>

## webrtc::test::VideoLayerAnalyzer::HandleCapturedFrame

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 32 · prototype

```
void webrtc::test::VideoLayerAnalyzer::HandleCapturedFrame(const VideoFramePair & sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027126"></a>

## webrtc::test::VideoLayerAnalyzer::HandleRenderedFrame

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 33 · prototype

```
void webrtc::test::VideoLayerAnalyzer::HandleRenderedFrame(const VideoFramePair & sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027127"></a>

## webrtc::test::VideoLayerAnalyzer::HandleFramePair

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 34 · prototype

```
void webrtc::test::VideoLayerAnalyzer::HandleFramePair(VideoFramePair sample,double psnr,RtcEventLogOutput * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027128"></a>

## webrtc::test::VideoQualityAnalyzer::VideoQualityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 46 · prototype

```
webrtc::test::VideoQualityAnalyzer::VideoQualityAnalyzer(VideoQualityAnalyzerConfig config=VideoQualityAnalyzerConfig (),std::unique_ptr<RtcEventLogOutput> writer=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027129"></a>

## webrtc::test::VideoQualityAnalyzer::~VideoQualityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 49 · prototype

```
webrtc::test::VideoQualityAnalyzer::~VideoQualityAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027130"></a>

## webrtc::test::VideoQualityAnalyzer::HandleFramePair

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 50 · prototype

```
void webrtc::test::VideoQualityAnalyzer::HandleFramePair(VideoFramePair sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027131"></a>

## webrtc::test::VideoQualityAnalyzer::layer_stats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 51 · prototype

```
std::vector<VideoQualityStats> webrtc::test::VideoQualityAnalyzer::layer_stats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027132"></a>

## webrtc::test::VideoQualityAnalyzer::stats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 52 · prototype

```
VideoQualityStats & webrtc::test::VideoQualityAnalyzer::stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027133"></a>

## webrtc::test::VideoQualityAnalyzer::PrintHeaders

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 53 · prototype

```
void webrtc::test::VideoQualityAnalyzer::PrintHeaders()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027134"></a>

## webrtc::test::VideoQualityAnalyzer::PrintFrameInfo

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 54 · prototype

```
void webrtc::test::VideoQualityAnalyzer::PrintFrameInfo(const VideoFramePair & sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027135"></a>

## webrtc::test::VideoQualityAnalyzer::Handler

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 55 · prototype

```
std::function<void (const VideoFramePair &)> webrtc::test::VideoQualityAnalyzer::Handler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027136"></a>

## webrtc::test::VideoQualityAnalyzer::HandleFramePair

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 58 · prototype

```
void webrtc::test::VideoQualityAnalyzer::HandleFramePair(VideoFramePair sample,double psnr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027137"></a>

## webrtc::test::CallStatsCollector::AddStats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 67 · prototype

```
void webrtc::test::CallStatsCollector::AddStats(Call::Stats sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027138"></a>

## webrtc::test::CallStatsCollector::stats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 68 · function

```
CollectedCallStats & webrtc::test::CallStatsCollector::stats()
```

Границы Ctags · строки 68–68

```
68 Возвращает stats_
```

<a id="sym-2027139"></a>

## webrtc::test::AudioReceiveStatsCollector::AddStats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 75 · prototype

```
void webrtc::test::AudioReceiveStatsCollector::AddStats(AudioReceiveStreamInterface::Stats sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027140"></a>

## webrtc::test::AudioReceiveStatsCollector::stats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 76 · function

```
CollectedAudioReceiveStats & webrtc::test::AudioReceiveStatsCollector::stats()
```

Границы Ctags · строки 76–76

```
76 Возвращает stats_
```

<a id="sym-2027141"></a>

## webrtc::test::VideoSendStatsCollector::AddStats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 83 · prototype

```
void webrtc::test::VideoSendStatsCollector::AddStats(VideoSendStream::Stats sample,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027142"></a>

## webrtc::test::VideoSendStatsCollector::stats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 84 · function

```
CollectedVideoSendStats & webrtc::test::VideoSendStatsCollector::stats()
```

Границы Ctags · строки 84–84

```
84 Возвращает stats_
```

<a id="sym-2027143"></a>

## webrtc::test::VideoReceiveStatsCollector::AddStats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 93 · prototype

```
void webrtc::test::VideoReceiveStatsCollector::AddStats(VideoReceiveStreamInterface::Stats sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027144"></a>

## webrtc::test::VideoReceiveStatsCollector::stats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/stats_collection.h, строка 94 · function

```
CollectedVideoReceiveStats & webrtc::test::VideoReceiveStatsCollector::stats()
```

Границы Ctags · строки 94–94

```
94 Возвращает stats_
```

<a id="sym-2027145"></a>

## webrtc::test::VideoFrameMatcher::VideoFrameMatcher

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 34 · prototype

```
webrtc::test::VideoFrameMatcher::VideoFrameMatcher(std::vector<std::function<void (const VideoFramePair &)>> frame_pair_handlers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027146"></a>

## webrtc::test::VideoFrameMatcher::~VideoFrameMatcher

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 37 · prototype

```
webrtc::test::VideoFrameMatcher::~VideoFrameMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027147"></a>

## webrtc::test::VideoFrameMatcher::RegisterLayer

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 38 · prototype

```
void webrtc::test::VideoFrameMatcher::RegisterLayer(int layer_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027148"></a>

## webrtc::test::VideoFrameMatcher::OnCapturedFrame

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 39 · prototype

```
void webrtc::test::VideoFrameMatcher::OnCapturedFrame(const VideoFrame & frame,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027149"></a>

## webrtc::test::VideoFrameMatcher::OnDecodedFrame

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 40 · prototype

```
void webrtc::test::VideoFrameMatcher::OnDecodedFrame(const VideoFrame & frame,int layer_id,Timestamp render_time,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027150"></a>

## webrtc::test::VideoFrameMatcher::Active

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 44 · prototype

```
bool webrtc::test::VideoFrameMatcher::Active() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027151"></a>

## webrtc::test::VideoFrameMatcher::HandleMatch

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 71 · prototype

```
void webrtc::test::VideoFrameMatcher::HandleMatch(CapturedFrame captured,int layer_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027152"></a>

## webrtc::test::VideoFrameMatcher::Finalize

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 72 · prototype

```
void webrtc::test::VideoFrameMatcher::Finalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027153"></a>

## webrtc::test::CapturedFrameTap::CapturedFrameTap

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 81 · prototype

```
webrtc::test::CapturedFrameTap::CapturedFrameTap(Clock * clock,VideoFrameMatcher * matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027154"></a>

## webrtc::test::CapturedFrameTap::CapturedFrameTap

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 82 · prototype

```
webrtc::test::CapturedFrameTap::CapturedFrameTap(CapturedFrameTap &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027155"></a>

## webrtc::test::CapturedFrameTap::operator =

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 83 · prototype

```
CapturedFrameTap & webrtc::test::CapturedFrameTap::operator =(CapturedFrameTap &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027156"></a>

## webrtc::test::CapturedFrameTap::OnFrame

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 85 · prototype

```
void webrtc::test::CapturedFrameTap::OnFrame(const VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027157"></a>

## webrtc::test::CapturedFrameTap::OnDiscardedFrame

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 86 · prototype

```
void webrtc::test::CapturedFrameTap::OnDiscardedFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027158"></a>

## webrtc::test::ForwardingCapturedFrameTap::ForwardingCapturedFrameTap

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 98 · prototype

```
webrtc::test::ForwardingCapturedFrameTap::ForwardingCapturedFrameTap(Clock * clock,VideoFrameMatcher * matcher,rtc::VideoSourceInterface<VideoFrame> * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027159"></a>

## webrtc::test::ForwardingCapturedFrameTap::ForwardingCapturedFrameTap

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 101 · prototype

```
webrtc::test::ForwardingCapturedFrameTap::ForwardingCapturedFrameTap(ForwardingCapturedFrameTap &)
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027160"></a>

## webrtc::test::ForwardingCapturedFrameTap::operator =

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 102 · prototype

```
ForwardingCapturedFrameTap & webrtc::test::ForwardingCapturedFrameTap::operator =(ForwardingCapturedFrameTap &)
```

Явное объявление · строки 102–102

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027161"></a>

## webrtc::test::ForwardingCapturedFrameTap::OnFrame

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 105 · prototype

```
void webrtc::test::ForwardingCapturedFrameTap::OnFrame(const VideoFrame & frame)
```

Комментарий исходника

```
VideoSinkInterface interface
```

<a id="sym-2027162"></a>

## webrtc::test::ForwardingCapturedFrameTap::OnDiscardedFrame

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 106 · prototype

```
void webrtc::test::ForwardingCapturedFrameTap::OnDiscardedFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027163"></a>

## webrtc::test::ForwardingCapturedFrameTap::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 109 · prototype

```
void webrtc::test::ForwardingCapturedFrameTap::AddOrUpdateSink(VideoSinkInterface<VideoFrame> * sink,const rtc::VideoSinkWants & wants)
```

Комментарий исходника

```
VideoSourceInterface interface
```

<a id="sym-2027164"></a>

## webrtc::test::ForwardingCapturedFrameTap::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 111 · prototype

```
void webrtc::test::ForwardingCapturedFrameTap::RemoveSink(VideoSinkInterface<VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027165"></a>

## webrtc::test::DecodedFrameTap::DecodedFrameTap

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 123 · prototype

```
webrtc::test::DecodedFrameTap::DecodedFrameTap(Clock * clock,VideoFrameMatcher * matcher,int layer_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027166"></a>

## webrtc::test::DecodedFrameTap::OnFrame

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_frame_matcher.h, строка 125 · prototype

```
void webrtc::test::DecodedFrameTap::OnFrame(const VideoFrame & frame)
```

Комментарий исходника

```
VideoSinkInterface interface
```

<a id="sym-2027167"></a>

## webrtc::test::SendVideoStream::~SendVideoStream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 34 · prototype

```
webrtc::test::SendVideoStream::~SendVideoStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027168"></a>

## webrtc::test::SendVideoStream::SendVideoStream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 36 · prototype

```
webrtc::test::SendVideoStream::SendVideoStream(const SendVideoStream &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027169"></a>

## webrtc::test::SendVideoStream::operator =

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 37 · prototype

```
SendVideoStream & webrtc::test::SendVideoStream::operator =(const SendVideoStream &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027170"></a>

## webrtc::test::SendVideoStream::SetCaptureFramerate

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 39 · prototype

```
void webrtc::test::SendVideoStream::SetCaptureFramerate(int framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027171"></a>

## webrtc::test::SendVideoStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 40 · prototype

```
VideoSendStream::Stats webrtc::test::SendVideoStream::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027172"></a>

## webrtc::test::SendVideoStream::StatsPrinter

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 41 · prototype

```
ColumnPrinter webrtc::test::SendVideoStream::StatsPrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027173"></a>

## webrtc::test::SendVideoStream::Start

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 42 · prototype

```
void webrtc::test::SendVideoStream::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027174"></a>

## webrtc::test::SendVideoStream::Stop

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 43 · prototype

```
void webrtc::test::SendVideoStream::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027175"></a>

## webrtc::test::SendVideoStream::UpdateConfig

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 44 · prototype

```
void webrtc::test::SendVideoStream::UpdateConfig(std::function<void (VideoStreamConfig *)> modifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027176"></a>

## webrtc::test::SendVideoStream::UpdateActiveLayers

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 45 · prototype

```
void webrtc::test::SendVideoStream::UpdateActiveLayers(std::vector<bool> active_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027177"></a>

## webrtc::test::SendVideoStream::UsingSsrc

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 46 · prototype

```
bool webrtc::test::SendVideoStream::UsingSsrc(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027178"></a>

## webrtc::test::SendVideoStream::UsingRtxSsrc

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 47 · prototype

```
bool webrtc::test::SendVideoStream::UsingRtxSsrc(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027179"></a>

## webrtc::test::SendVideoStream::SendVideoStream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 54 · prototype

```
webrtc::test::SendVideoStream::SendVideoStream(CallClient * sender,VideoStreamConfig config,Transport * send_transport,VideoFrameMatcher * matcher)
```

Комментарий исходника

```
Handles RTCP feedback for this stream.
```

<a id="sym-2027180"></a>

## webrtc::test::SendVideoStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 64 · prototype

```
VideoStreamConfig config_ webrtc::test::SendVideoStream::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027181"></a>

## webrtc::test::SendVideoStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 66 · prototype

```
std::vector<test::FakeEncoder * > fake_encoders_ webrtc::test::SendVideoStream::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027182"></a>

## webrtc::test::ReceiveVideoStream::~ReceiveVideoStream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 77 · prototype

```
webrtc::test::ReceiveVideoStream::~ReceiveVideoStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027183"></a>

## webrtc::test::ReceiveVideoStream::ReceiveVideoStream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 79 · prototype

```
webrtc::test::ReceiveVideoStream::ReceiveVideoStream(const ReceiveVideoStream &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027184"></a>

## webrtc::test::ReceiveVideoStream::operator =

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 80 · prototype

```
ReceiveVideoStream & webrtc::test::ReceiveVideoStream::operator =(const ReceiveVideoStream &)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027185"></a>

## webrtc::test::ReceiveVideoStream::Start

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 82 · prototype

```
void webrtc::test::ReceiveVideoStream::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027186"></a>

## webrtc::test::ReceiveVideoStream::Stop

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 83 · prototype

```
void webrtc::test::ReceiveVideoStream::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027187"></a>

## webrtc::test::ReceiveVideoStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 84 · prototype

```
VideoReceiveStreamInterface::Stats webrtc::test::ReceiveVideoStream::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027188"></a>

## webrtc::test::ReceiveVideoStream::ReceiveVideoStream

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 89 · prototype

```
webrtc::test::ReceiveVideoStream::ReceiveVideoStream(CallClient * receiver,VideoStreamConfig config,SendVideoStream * send_stream,size_t chosen_stream,Transport * feedback_transport,VideoFrameMatcher * matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027189"></a>

## webrtc::test::VideoStreamPair::~VideoStreamPair

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 111 · prototype

```
webrtc::test::VideoStreamPair::~VideoStreamPair()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027190"></a>

## webrtc::test::VideoStreamPair::VideoStreamPair

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 113 · prototype

```
webrtc::test::VideoStreamPair::VideoStreamPair(const VideoStreamPair &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027191"></a>

## webrtc::test::VideoStreamPair::operator =

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 114 · prototype

```
VideoStreamPair & webrtc::test::VideoStreamPair::operator =(const VideoStreamPair &)
```

Явное объявление · строки 114–114

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027192"></a>

## webrtc::test::VideoStreamPair::send

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 116 · function

```
SendVideoStream * webrtc::test::VideoStreamPair::send()
```

Применяет унарный оператор & к send_stream_ и возвращает результат.

AST · строки 116–116

```
116 Возвращает &send_stream_
```

<a id="sym-2027193"></a>

## webrtc::test::VideoStreamPair::receive

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 117 · function

```
ReceiveVideoStream * webrtc::test::VideoStreamPair::receive()
```

Применяет унарный оператор & к receive_stream_ и возвращает результат.

AST · строки 117–117

```
117 Возвращает &receive_stream_
```

<a id="sym-2027194"></a>

## webrtc::test::VideoStreamPair::matcher

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 118 · function

```
VideoFrameMatcher * webrtc::test::VideoStreamPair::matcher()
```

Применяет унарный оператор & к matcher_ и возвращает результат.

AST · строки 118–118

```
118 Возвращает &matcher_
```

<a id="sym-2027195"></a>

## webrtc::test::VideoStreamPair::VideoStreamPair

Source/ThirdParty/WebRTC/5414/Include/test/scenario/video_stream.h, строка 122 · prototype

```
webrtc::test::VideoStreamPair::VideoStreamPair(CallClient * sender,CallClient * receiver,VideoStreamConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027196"></a>

## webrtc::test::ScopedKeyValueConfig::~ScopedKeyValueConfig

Source/ThirdParty/WebRTC/5414/Include/test/scoped_key_value_config.h, строка 28 · prototype

```
webrtc::test::ScopedKeyValueConfig::~ScopedKeyValueConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027197"></a>

## webrtc::test::ScopedKeyValueConfig::ScopedKeyValueConfig

Source/ThirdParty/WebRTC/5414/Include/test/scoped_key_value_config.h, строка 29 · prototype

```
webrtc::test::ScopedKeyValueConfig::ScopedKeyValueConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027198"></a>

## webrtc::test::ScopedKeyValueConfig::ScopedKeyValueConfig

Source/ThirdParty/WebRTC/5414/Include/test/scoped_key_value_config.h, строка 30 · prototype

```
webrtc::test::ScopedKeyValueConfig::ScopedKeyValueConfig(absl::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027199"></a>

## webrtc::test::ScopedKeyValueConfig::ScopedKeyValueConfig

Source/ThirdParty/WebRTC/5414/Include/test/scoped_key_value_config.h, строка 31 · prototype

```
webrtc::test::ScopedKeyValueConfig::ScopedKeyValueConfig(ScopedKeyValueConfig & parent,absl::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027200"></a>

## webrtc::test::ScopedKeyValueConfig::ScopedKeyValueConfig

Source/ThirdParty/WebRTC/5414/Include/test/scoped_key_value_config.h, строка 34 · prototype

```
webrtc::test::ScopedKeyValueConfig::ScopedKeyValueConfig(ScopedKeyValueConfig * parent,absl::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027201"></a>

## webrtc::test::ScopedKeyValueConfig::GetRoot

Source/ThirdParty/WebRTC/5414/Include/test/scoped_key_value_config.h, строка 35 · prototype

```
ScopedKeyValueConfig * webrtc::test::ScopedKeyValueConfig::GetRoot(ScopedKeyValueConfig * n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027202"></a>

## webrtc::test::ScopedKeyValueConfig::GetValue

Source/ThirdParty/WebRTC/5414/Include/test/scoped_key_value_config.h, строка 36 · prototype

```
std::string webrtc::test::ScopedKeyValueConfig::GetValue(absl::string_view key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027203"></a>

## webrtc::test::ScopedKeyValueConfig::LookupRecurse

Source/ThirdParty/WebRTC/5414/Include/test/scoped_key_value_config.h, строка 37 · prototype

```
std::string webrtc::test::ScopedKeyValueConfig::LookupRecurse(absl::string_view key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027204"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/test/test_flags.h, строка 18 · prototype

```
ABSL_DECLARE_FLAG(std::string,force_fieldtrials)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2027205"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/test/test_flags.h, строка 19 · prototype

```
ABSL_DECLARE_FLAG(std::vector<std::string>,plot)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2027206"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/test/test_flags.h, строка 20 · prototype

```
ABSL_DECLARE_FLAG(std::string,isolated_script_test_perf_output)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2027207"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/test/test_flags.h, строка 21 · prototype

```
ABSL_DECLARE_FLAG(std::string,webrtc_test_metrics_output_path)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2027208"></a>

## webrtc::TestMain::~TestMain

Source/ThirdParty/WebRTC/5414/Include/test/test_main_lib.h, строка 21 · function

```
webrtc::TestMain::~TestMain()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-2027209"></a>

## webrtc::TestMain::Create

Source/ThirdParty/WebRTC/5414/Include/test/test_main_lib.h, строка 23 · prototype

```
std::unique_ptr<TestMain> webrtc::TestMain::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027210"></a>

## webrtc::TestMain::Init

Source/ThirdParty/WebRTC/5414/Include/test/test_main_lib.h, строка 28 · prototype

```
int webrtc::TestMain::Init()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027211"></a>

## webrtc::TestMain::Init

Source/ThirdParty/WebRTC/5414/Include/test/test_main_lib.h, строка 30 · prototype

```
int webrtc::TestMain::Init(int * argc,char * argv[])
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027212"></a>

## webrtc::TestMain::Run

Source/ThirdParty/WebRTC/5414/Include/test/test_main_lib.h, строка 33 · prototype

```
int webrtc::TestMain::Run(int argc,char * argv[])
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027213"></a>

## webrtc::TestMain::TestMain

Source/ThirdParty/WebRTC/5414/Include/test/test_main_lib.h, строка 36 · prototype

```
webrtc::TestMain::TestMain()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2027214"></a>

## webrtc::test::TestVideoCapturer::FramePreprocessor::~FramePreprocessor

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 30 · prototype

```
webrtc::test::TestVideoCapturer::FramePreprocessor::~FramePreprocessor()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2027215"></a>

## webrtc::test::TestVideoCapturer::FramePreprocessor::Preprocess

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 32 · prototype

```
VideoFrame webrtc::test::TestVideoCapturer::FramePreprocessor::Preprocess(const VideoFrame & frame)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027216"></a>

## webrtc::test::TestVideoCapturer::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 37 · prototype

```
void webrtc::test::TestVideoCapturer::AddOrUpdateSink(rtc::VideoSinkInterface<VideoFrame> * sink,const rtc::VideoSinkWants & wants)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027217"></a>

## webrtc::test::TestVideoCapturer::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 39 · prototype

```
void webrtc::test::TestVideoCapturer::RemoveSink(rtc::VideoSinkInterface<VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027218"></a>

## webrtc::test::TestVideoCapturer::SetFramePreprocessor

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 40 · function

```
void webrtc::test::TestVideoCapturer::SetFramePreprocessor(std::unique_ptr<FramePreprocessor> preprocessor)
```

AST · строки 40–43

```
41 Объявляет — MutexLock lock(&lock_);
42 Записывает в preprocessor_ значение std::move(preprocessor)
```

<a id="sym-2027219"></a>

## webrtc::test::TestVideoCapturer::OnOutputFormatRequest

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 44 · prototype

```
void webrtc::test::TestVideoCapturer::OnOutputFormatRequest(int width,int height,const absl::optional<int> & max_fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027220"></a>

## webrtc::test::TestVideoCapturer::OnFrame

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 49 · prototype

```
void webrtc::test::TestVideoCapturer::OnFrame(const VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027221"></a>

## webrtc::test::TestVideoCapturer::GetSinkWants

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 50 · prototype

```
rtc::VideoSinkWants webrtc::test::TestVideoCapturer::GetSinkWants()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027222"></a>

## webrtc::test::TestVideoCapturer::UpdateVideoAdapter

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 53 · prototype

```
void webrtc::test::TestVideoCapturer::UpdateVideoAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027223"></a>

## webrtc::test::TestVideoCapturer::MaybePreprocess

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 54 · prototype

```
VideoFrame webrtc::test::TestVideoCapturer::MaybePreprocess(const VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027224"></a>

## webrtc::test::TestVideoCapturer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/test_video_capturer.h, строка 57 · prototype

```
std::unique_ptr<FramePreprocessor> preprocessor_ webrtc::test::TestVideoCapturer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027225"></a>

## webrtc::test::CopyToFileAudioCapturer::CopyToFileAudioCapturer

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/copy_to_file_audio_capturer.h, строка 32 · prototype

```
webrtc::test::CopyToFileAudioCapturer::CopyToFileAudioCapturer(std::unique_ptr<TestAudioDeviceModule::Capturer> delegate,std::string stream_dump_file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027226"></a>

## webrtc::test::CopyToFileAudioCapturer::SamplingFrequency

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/copy_to_file_audio_capturer.h, строка 37 · prototype

```
int webrtc::test::CopyToFileAudioCapturer::SamplingFrequency() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027227"></a>

## webrtc::test::CopyToFileAudioCapturer::NumChannels

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/copy_to_file_audio_capturer.h, строка 38 · prototype

```
int webrtc::test::CopyToFileAudioCapturer::NumChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027228"></a>

## webrtc::test::CopyToFileAudioCapturer::Capture

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/copy_to_file_audio_capturer.h, строка 39 · prototype

```
bool webrtc::test::CopyToFileAudioCapturer::Capture(rtc::BufferT<int16_t> * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027229"></a>

## webrtc::test::OutputPath

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 43 · prototype

```
std::string webrtc::test::OutputPath()
```

Комментарий исходника

```
Returns the absolute path to the output directory where log files and other
test artifacts should be put. The output directory is generally a directory
named "out" at the project root. This root is assumed to be two levels above
where the test binary is located; this is because tests execute in a dir
out/Whatever relative to the project root. This convention is also followed
in Chromium.

The exception is Android where we use /sdcard/ instead.

If symbolic links occur in the path they will be resolved and the actual
directory will be returned.

Returns the path WITH a trailing path delimiter. If the project root is not
found, the current working directory ("./") is returned as a fallback.
```

<a id="sym-2027230"></a>

## webrtc::test::TempFilename

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 48 · prototype

```
std::string webrtc::test::TempFilename(absl::string_view dir,absl::string_view prefix)
```

Комментарий исходника

```
Generates an empty file with a unique name in the specified directory and
returns the file name and path.
TODO(titovartem) rename to TempFile and next method to TempFilename
```

<a id="sym-2027231"></a>

## webrtc::test::GenerateTempFilename

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 52 · prototype

```
std::string webrtc::test::GenerateTempFilename(absl::string_view dir,absl::string_view prefix)
```

Комментарий исходника

```
Generates a unique file name that can be used for file creation. Doesn't
create any files.
```

<a id="sym-2027232"></a>

## webrtc::test::ResourcePath

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 64 · prototype

```
std::string webrtc::test::ResourcePath(absl::string_view name,absl::string_view extension)
```

Комментарий исходника

```
Returns a path to a resource file in [project-root]/resources/ dir.
Returns an absolute path

Arguments:
name - Name of the resource file. If a plain filename (no directory path)
is supplied, the file is assumed to be located in resources/
If a directory path is prepended to the filename, a subdirectory
hierarchy reflecting that path is assumed to be present.
extension - File extension, without the dot, i.e. "bmp" or "yuv".
```

<a id="sym-2027233"></a>

## webrtc::test::JoinFilename

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 67 · prototype

```
std::string webrtc::test::JoinFilename(absl::string_view dir,absl::string_view name)
```

Комментарий исходника

```
Joins directory name and file name, separated by the path delimiter.
```

<a id="sym-2027234"></a>

## webrtc::test::WorkingDir

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 72 · prototype

```
std::string webrtc::test::WorkingDir()
```

Комментарий исходника

```
Gets the current working directory for the executing program.
Returns "./" if for some reason it is not possible to find the working
directory.
```

<a id="sym-2027235"></a>

## webrtc::test::ReadDirectory

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 78 · prototype

```
absl::optional<std::vector<std::string>> webrtc::test::ReadDirectory(absl::string_view path)
```

Комментарий исходника

```
Reads the content of a directory and, in case of success, returns a vector
of strings with one element for each found file or directory. Each element is
a path created by prepending `dir` to the file/directory name. "." and ".."
are never added in the returned vector.
```

<a id="sym-2027236"></a>

## webrtc::test::CreateDir

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 83 · prototype

```
bool webrtc::test::CreateDir(absl::string_view directory_name)
```

Комментарий исходника

```
Creates a directory if it not already exists.
Returns true if successful. Will print an error message to stderr and return
false if a file with the same name already exists.
```

<a id="sym-2027237"></a>

## webrtc::test::RemoveDir

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 86 · prototype

```
bool webrtc::test::RemoveDir(absl::string_view directory_name)
```

Комментарий исходника

```
Removes a directory, which must already be empty.
```

<a id="sym-2027238"></a>

## webrtc::test::RemoveFile

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 89 · prototype

```
bool webrtc::test::RemoveFile(absl::string_view file_name)
```

Комментарий исходника

```
Removes a file.
```

<a id="sym-2027239"></a>

## webrtc::test::FileExists

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 94 · prototype

```
bool webrtc::test::FileExists(absl::string_view file_name)
```

Комментарий исходника

```
Checks if a file exists.
TOOD(alito): Merge these once absl::string_view adoption is complete for this
file.
```

<a id="sym-2027240"></a>

## webrtc::test::DirExists

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 97 · prototype

```
bool webrtc::test::DirExists(absl::string_view directory_name)
```

Комментарий исходника

```
Checks if a directory exists.
```

<a id="sym-2027241"></a>

## webrtc::test::DirName

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 100 · prototype

```
std::string webrtc::test::DirName(absl::string_view path)
```

Комментарий исходника

```
Strips the rightmost path segment from a path.
```

<a id="sym-2027242"></a>

## webrtc::test::GetFileSize

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils.h, строка 104 · prototype

```
size_t webrtc::test::GetFileSize(absl::string_view filename)
```

Комментарий исходника

```
File size of the supplied file in bytes. Will return 0 if the file is
empty or if the file does not exist/is readable.
```

<a id="sym-2027243"></a>

## webrtc::test::internal::OutputPath

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils_override.h, строка 36 · prototype

```
std::string webrtc::test::internal::OutputPath()
```

Комментарий исходника

```
Returns the absolute path to the output directory where log files and other
test artifacts should be put. The output directory is generally a directory
named "out" at the project root. This root is assumed to be two levels above
where the test binary is located; this is because tests execute in a dir
out/Whatever relative to the project root. This convention is also followed
in Chromium.

The exception is Android where we use /sdcard/ instead.

If symbolic links occur in the path they will be resolved and the actual
directory will be returned.

Returns the path WITH a trailing path delimiter. If the project root is not
found, the current working directory ("./") is returned as a fallback.
```

<a id="sym-2027244"></a>

## webrtc::test::internal::WorkingDir

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils_override.h, строка 41 · prototype

```
std::string webrtc::test::internal::WorkingDir()
```

Комментарий исходника

```
Gets the current working directory for the executing program.
Returns "./" if for some reason it is not possible to find the working
directory.
```

<a id="sym-2027245"></a>

## webrtc::test::internal::ResourcePath

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/file_utils_override.h, строка 51 · prototype

```
std::string webrtc::test::internal::ResourcePath(absl::string_view name,absl::string_view extension)
```

Комментарий исходника

```
Returns a full path to a resource file in the resources_dir dir.

Arguments:
name - Name of the resource file. If a plain filename (no directory path)
is supplied, the file is assumed to be located in resources/
If a directory path is prepended to the filename, a subdirectory
hierarchy reflecting that path is assumed to be present.
extension - File extension, without the dot, i.e. "bmp" or "yuv".
```

<a id="sym-2027246"></a>

## webrtc::test::FixedFpsVideoFrameWriterAdapter::FixedFpsVideoFrameWriterAdapter

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/fixed_fps_video_frame_writer_adapter.h, строка 51 · prototype

```
webrtc::test::FixedFpsVideoFrameWriterAdapter::FixedFpsVideoFrameWriterAdapter(int fps,Clock * clock,std::unique_ptr<VideoFrameWriter> delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027247"></a>

## webrtc::test::FixedFpsVideoFrameWriterAdapter::WriteFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/fixed_fps_video_frame_writer_adapter.h, строка 56 · prototype

```
bool webrtc::test::FixedFpsVideoFrameWriterAdapter::WriteFrame(const webrtc::VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027248"></a>

## webrtc::test::FixedFpsVideoFrameWriterAdapter::Close

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/fixed_fps_video_frame_writer_adapter.h, строка 60 · prototype

```
void webrtc::test::FixedFpsVideoFrameWriterAdapter::Close()
```

Комментарий исходника

```
Closes adapter and underlying delegate. User mustn't call to the WriteFrame
after calling this method.
```

<a id="sym-2027249"></a>

## webrtc::test::FixedFpsVideoFrameWriterAdapter::WriteMissedSlotsExceptLast

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/fixed_fps_video_frame_writer_adapter.h, строка 68 · prototype

```
bool webrtc::test::FixedFpsVideoFrameWriterAdapter::WriteMissedSlotsExceptLast(Timestamp now)
```

Комментарий исходника

```
Writes `last_frame_` for each "slot" from `last_frame_time_` up to now
excluding the last one.
Updates `last_frame_time_` to the position of the last NOT WRITTEN frame.
Returns true if all writes were successful, otherwise retuns false. In such
case it is not guranteed how many frames were actually written.
```

<a id="sym-2027250"></a>

## webrtc::test::FixedFpsVideoFrameWriterAdapter::Now

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/fixed_fps_video_frame_writer_adapter.h, строка 69 · prototype

```
Timestamp webrtc::test::FixedFpsVideoFrameWriterAdapter::Now() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027251"></a>

## webrtc::test::FrameReader::~FrameReader

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 28 · function

```
webrtc::test::FrameReader::~FrameReader()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-2027252"></a>

## webrtc::test::FrameReader::Init

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 33 · prototype

```
bool webrtc::test::FrameReader::Init()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027253"></a>

## webrtc::test::FrameReader::ReadFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 37 · prototype

```
rtc::scoped_refptr<I420Buffer> webrtc::test::FrameReader::ReadFrame()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027254"></a>

## webrtc::test::FrameReader::Close

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 41 · prototype

```
void webrtc::test::FrameReader::Close()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027255"></a>

## webrtc::test::FrameReader::FrameLength

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 44 · prototype

```
size_t webrtc::test::FrameReader::FrameLength()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027256"></a>

## webrtc::test::FrameReader::NumberOfFrames

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 46 · prototype

```
int webrtc::test::FrameReader::NumberOfFrames()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027257"></a>

## webrtc::test::YuvFrameReaderImpl::DropperUtil::DropperUtil

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 54 · prototype

```
webrtc::test::YuvFrameReaderImpl::DropperUtil::DropperUtil(int source_fps,int target_fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027258"></a>

## webrtc::test::YuvFrameReaderImpl::DropperUtil::UpdateLevel

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 57 · prototype

```
DropDecision webrtc::test::YuvFrameReaderImpl::DropperUtil::UpdateLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027259"></a>

## webrtc::test::YuvFrameReaderImpl::YuvFrameReaderImpl

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 68 · prototype

```
webrtc::test::YuvFrameReaderImpl::YuvFrameReaderImpl(std::string input_filename,int width,int height)
```

Комментарий исходника

```
Creates a file handler. The input file is assumed to exist and be readable.
Parameters:
input_filename          The file to read from.
width, height           Size of each frame to read.
```

<a id="sym-2027260"></a>

## webrtc::test::YuvFrameReaderImpl::YuvFrameReaderImpl

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 69 · prototype

```
webrtc::test::YuvFrameReaderImpl::YuvFrameReaderImpl(std::string input_filename,int input_width,int input_height,int desired_width,int desired_height,RepeatMode repeat_mode,absl::optional<int> clip_fps,int target_fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027261"></a>

## webrtc::test::YuvFrameReaderImpl::Init

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 78 · prototype

```
bool webrtc::test::YuvFrameReaderImpl::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027262"></a>

## webrtc::test::YuvFrameReaderImpl::ReadFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 79 · prototype

```
rtc::scoped_refptr<I420Buffer> webrtc::test::YuvFrameReaderImpl::ReadFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027263"></a>

## webrtc::test::YuvFrameReaderImpl::Close

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 80 · prototype

```
void webrtc::test::YuvFrameReaderImpl::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027264"></a>

## webrtc::test::YuvFrameReaderImpl::FrameLength

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 81 · prototype

```
size_t webrtc::test::YuvFrameReaderImpl::FrameLength()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027265"></a>

## webrtc::test::YuvFrameReaderImpl::NumberOfFrames

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 82 · prototype

```
int webrtc::test::YuvFrameReaderImpl::NumberOfFrames()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027266"></a>

## webrtc::test::Y4mFrameReaderImpl::Y4mFrameReaderImpl

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 106 · prototype

```
webrtc::test::Y4mFrameReaderImpl::Y4mFrameReaderImpl(std::string input_filename,int width,int height)
```

Комментарий исходника

```
Creates a file handler. The input file is assumed to exist and be readable.
Parameters:
input_filename          The file to read from.
width, height           Size of each frame to read.
```

<a id="sym-2027267"></a>

## webrtc::test::Y4mFrameReaderImpl::Init

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 108 · prototype

```
bool webrtc::test::Y4mFrameReaderImpl::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027268"></a>

## webrtc::test::Y4mFrameReaderImpl::ReadFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_reader.h, строка 109 · prototype

```
rtc::scoped_refptr<I420Buffer> webrtc::test::Y4mFrameReaderImpl::ReadFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027269"></a>

## webrtc::test::FrameWriter::~FrameWriter

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 26 · function

```
webrtc::test::FrameWriter::~FrameWriter()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-2027270"></a>

## webrtc::test::FrameWriter::Init

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 31 · prototype

```
bool webrtc::test::FrameWriter::Init()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027271"></a>

## webrtc::test::FrameWriter::WriteFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 35 · prototype

```
bool webrtc::test::FrameWriter::WriteFrame(const uint8_t * frame_buffer)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027272"></a>

## webrtc::test::FrameWriter::Close

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 39 · prototype

```
void webrtc::test::FrameWriter::Close()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027273"></a>

## webrtc::test::FrameWriter::FrameLength

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 42 · prototype

```
size_t webrtc::test::FrameWriter::FrameLength()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027274"></a>

## webrtc::test::YuvFrameWriterImpl::YuvFrameWriterImpl

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 54 · prototype

```
webrtc::test::YuvFrameWriterImpl::YuvFrameWriterImpl(std::string output_filename,int width,int height)
```

Комментарий исходника

```
Creates a file handler. The input file is assumed to exist and be readable
and the output file must be writable.
Parameters:
output_filename         The file to write. Will be overwritten if already
existing.
width, height           Size of each frame to read.
```

<a id="sym-2027275"></a>

## webrtc::test::YuvFrameWriterImpl::Init

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 56 · prototype

```
bool webrtc::test::YuvFrameWriterImpl::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027276"></a>

## webrtc::test::YuvFrameWriterImpl::WriteFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 57 · prototype

```
bool webrtc::test::YuvFrameWriterImpl::WriteFrame(const uint8_t * frame_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027277"></a>

## webrtc::test::YuvFrameWriterImpl::Close

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 58 · prototype

```
void webrtc::test::YuvFrameWriterImpl::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027278"></a>

## webrtc::test::YuvFrameWriterImpl::FrameLength

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 59 · prototype

```
size_t webrtc::test::YuvFrameWriterImpl::FrameLength()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027279"></a>

## webrtc::test::Y4mFrameWriterImpl::Y4mFrameWriterImpl

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 73 · prototype

```
webrtc::test::Y4mFrameWriterImpl::Y4mFrameWriterImpl(std::string output_filename,int width,int height,int frame_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027280"></a>

## webrtc::test::Y4mFrameWriterImpl::Init

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 78 · prototype

```
bool webrtc::test::Y4mFrameWriterImpl::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027281"></a>

## webrtc::test::Y4mFrameWriterImpl::WriteFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 79 · prototype

```
bool webrtc::test::Y4mFrameWriterImpl::WriteFrame(const uint8_t * frame_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027282"></a>

## webrtc::test::JpegFrameWriter::JpegFrameWriter

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 88 · prototype

```
webrtc::test::JpegFrameWriter::JpegFrameWriter(const std::string & output_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027283"></a>

## webrtc::test::JpegFrameWriter::WriteFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/frame_writer.h, строка 91 · prototype

```
bool webrtc::test::JpegFrameWriter::WriteFrame(const VideoFrame & input_frame,int quality)
```

Комментарий исходника

```
Quality can be from 0 (worst) to 100 (best). Best quality is still lossy.
WriteFrame can be called only once. Subsequent calls will fail.
```

<a id="sym-2027284"></a>

## webrtc::test::IOSOutputPath

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ios_file_utils.h, строка 21 · prototype

```
std::string webrtc::test::IOSOutputPath()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027285"></a>

## webrtc::test::IOSRootPath

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ios_file_utils.h, строка 22 · prototype

```
std::string webrtc::test::IOSRootPath()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027286"></a>

## webrtc::test::IOSResourcePath

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ios_file_utils.h, строка 23 · prototype

```
std::string webrtc::test::IOSResourcePath(absl::string_view name,absl::string_view extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027287"></a>

## webrtc::test::IvfVideoFrameGenerator::IvfVideoFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ivf_video_frame_generator.h, строка 33 · prototype

```
webrtc::test::IvfVideoFrameGenerator::IvfVideoFrameGenerator(const std::string & file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027288"></a>

## webrtc::test::IvfVideoFrameGenerator::NextFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ivf_video_frame_generator.h, строка 36 · prototype

```
VideoFrameData webrtc::test::IvfVideoFrameGenerator::NextFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027289"></a>

## webrtc::test::IvfVideoFrameGenerator::ChangeResolution

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ivf_video_frame_generator.h, строка 37 · prototype

```
void webrtc::test::IvfVideoFrameGenerator::ChangeResolution(size_t width,size_t height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027290"></a>

## webrtc::test::IvfVideoFrameGenerator::DecodedCallback::DecodedCallback

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ivf_video_frame_generator.h, строка 42 · function

```
webrtc::test::IvfVideoFrameGenerator::DecodedCallback::DecodedCallback(IvfVideoFrameGenerator * reader)
```

AST · строки 42–43

```
43 Инициализирует — : reader_(reader)
43 Пустое тело функции.
```

<a id="sym-2027291"></a>

## webrtc::test::IvfVideoFrameGenerator::DecodedCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ivf_video_frame_generator.h, строка 45 · prototype

```
int32_t webrtc::test::IvfVideoFrameGenerator::DecodedCallback::Decoded(VideoFrame & decoded_image)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027292"></a>

## webrtc::test::IvfVideoFrameGenerator::DecodedCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ivf_video_frame_generator.h, строка 46 · prototype

```
int32_t webrtc::test::IvfVideoFrameGenerator::DecodedCallback::Decoded(VideoFrame & decoded_image,int64_t decode_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027293"></a>

## webrtc::test::IvfVideoFrameGenerator::DecodedCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ivf_video_frame_generator.h, строка 47 · prototype

```
void webrtc::test::IvfVideoFrameGenerator::DecodedCallback::Decoded(VideoFrame & decoded_image,absl::optional<int32_t> decode_time_ms,absl::optional<uint8_t> qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027294"></a>

## webrtc::test::IvfVideoFrameGenerator::OnFrameDecoded

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ivf_video_frame_generator.h, строка 55 · prototype

```
void webrtc::test::IvfVideoFrameGenerator::OnFrameDecoded(const VideoFrame & decoded_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027295"></a>

## webrtc::test::IvfVideoFrameGenerator::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ivf_video_frame_generator.h, строка 56 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::test::IvfVideoFrameGenerator::CreateVideoDecoder(VideoCodecType codec_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027296"></a>

## webrtc::test::IvfVideoFrameGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/ivf_video_frame_generator.h, строка 81 · prototype

```
absl::optional<VideoFrame> next_frame_ webrtc::test::IvfVideoFrameGenerator::RTC_GUARDED_BY(frame_decode_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027297"></a>

## webrtc::test::GetNSExecutablePath

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/mac_file_utils.h, строка 19 · prototype

```
void webrtc::test::GetNSExecutablePath(std::string * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027298"></a>

## webrtc::test::PrintResult

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test.h, строка 49 · prototype

```
void webrtc::test::PrintResult(absl::string_view measurement,absl::string_view modifier,absl::string_view user_story,double value,absl::string_view units,bool important,ImproveDirection improve_direction=ImproveDirection::kNone)
```

Комментарий исходника

```
Prints a performance test result.

For example,
PrintResult("ramp_up_time_", "turn_over_tcp",
"bwe_15s", 1234.2, "ms", false);

will show up in the http://chromeperf.appspot.com under

(test binary name) > (bot) > ramp_up_time_turn_over_tcp > bwe_15s.

The `measurement` + `modifier` is what we're measuring. `user_story` is the
scenario we're testing under.

The binary this runs in must be hooked up as a perf test in the WebRTC
recipes for this to actually be uploaded to chromeperf.appspot.com.
```

<a id="sym-2027299"></a>

## webrtc::test::PrintResultMeanAndError

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test.h, строка 61 · prototype

```
void webrtc::test::PrintResultMeanAndError(absl::string_view measurement,absl::string_view modifier,absl::string_view user_story,double mean,double error,absl::string_view units,bool important,ImproveDirection improve_direction=ImproveDirection::kNone)
```

Комментарий исходника

```
Like PrintResult(), but prints a (mean, standard deviation) result pair.
The |<values>| should be two comma-separated numbers, the mean and
standard deviation (or other error metric) of the measurement.
DEPRECATED: soon unsupported.
```

<a id="sym-2027300"></a>

## webrtc::test::PrintResultList

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test.h, строка 75 · prototype

```
void webrtc::test::PrintResultList(absl::string_view measurement,absl::string_view modifier,absl::string_view user_story,rtc::ArrayView<const double> values,absl::string_view units,bool important,ImproveDirection improve_direction=ImproveDirection::kNone)
```

Комментарий исходника

```
Like PrintResult(), but prints an entire list of results. The `values`
will generally be a list of comma-separated numbers. A typical
post-processing step might produce plots of their mean and standard
deviation.
```

<a id="sym-2027301"></a>

## webrtc::test::PrintResult

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test.h, строка 86 · prototype

```
void webrtc::test::PrintResult(absl::string_view measurement,absl::string_view modifier,absl::string_view user_story,const SamplesStatsCounter & counter,absl::string_view units,bool important,ImproveDirection improve_direction=ImproveDirection::kNone)
```

Комментарий исходника

```
Like PrintResult(), but prints a (mean, standard deviation) from stats
counter. Also add specified metric to the plotable metrics output.
```

<a id="sym-2027302"></a>

## webrtc::test::GetPerfResults

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test.h, строка 99 · prototype

```
std::string webrtc::test::GetPerfResults()
```

Комментарий исходника

```
Returns a string-encoded proto as described in
tracing/tracing/proto/histogram.proto in
https://github.com/catapult-project/catapult/blob/master/.
If you want to print the proto in human readable format, use
tracing/bin/proto2json from third_party/catapult in your WebRTC checkout.
```

<a id="sym-2027303"></a>

## webrtc::test::PrintPlottableResults

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test.h, строка 105 · prototype

```
void webrtc::test::PrintPlottableResults(const std::vector<std::string> & desired_graphs)
```

Комментарий исходника

```
Print into stdout plottable metrics for further post processing.
`desired_graphs` - list of metrics, that should be plotted. If empty - all
available metrics will be plotted. If some of `desired_graphs` are missing
they will be skipped.
```

<a id="sym-2027304"></a>

## webrtc::test::WritePerfResults

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test.h, строка 111 · prototype

```
bool webrtc::test::WritePerfResults(const std::string & output_path)
```

Комментарий исходника

```
Call GetPerfResults() and write its output to a file. Returns false if we
failed to write to the file. If you want to print the proto in human readable
format, use tracing/bin/proto2json from third_party/catapult in your WebRTC
checkout.
```

<a id="sym-2027305"></a>

## webrtc::test::SetPerfResultsOutput

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test.h, строка 116 · prototype

```
void webrtc::test::SetPerfResultsOutput(FILE * output)
```

Комментарий исходника

```
By default, human-readable perf results are printed to stdout. Set the FILE*
to where they should be printing instead. These results are not used to
upload to the dashboard, however - this is only through WritePerfResults.
```

<a id="sym-2027306"></a>

## webrtc::test::ClearPerfResults

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test.h, строка 119 · prototype

```
void webrtc::test::ClearPerfResults()
```

Комментарий исходника

```
Only for use by tests.
```

<a id="sym-2027307"></a>

## webrtc::test::CreateHistogramWriter

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test_histogram_writer.h, строка 19 · prototype

```
PerfTestResultWriter * webrtc::test::CreateHistogramWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027308"></a>

## webrtc::test::PerfTestResultWriter::~PerfTestResultWriter

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test_result_writer.h, строка 27 · prototype

```
webrtc::test::PerfTestResultWriter::~PerfTestResultWriter()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2027309"></a>

## webrtc::test::PerfTestResultWriter::ClearResults

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test_result_writer.h, строка 29 · prototype

```
void webrtc::test::PerfTestResultWriter::ClearResults()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027310"></a>

## webrtc::test::PerfTestResultWriter::LogResult

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test_result_writer.h, строка 30 · prototype

```
void webrtc::test::PerfTestResultWriter::LogResult(absl::string_view graph_name,absl::string_view trace_name,double value,absl::string_view units,bool important,webrtc::test::ImproveDirection improve_direction)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027311"></a>

## webrtc::test::PerfTestResultWriter::LogResultMeanAndError

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test_result_writer.h, строка 36 · prototype

```
void webrtc::test::PerfTestResultWriter::LogResultMeanAndError(absl::string_view graph_name,absl::string_view trace_name,double mean,double error,absl::string_view units,bool important,webrtc::test::ImproveDirection improve_direction)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027312"></a>

## webrtc::test::PerfTestResultWriter::LogResultList

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test_result_writer.h, строка 44 · prototype

```
void webrtc::test::PerfTestResultWriter::LogResultList(absl::string_view graph_name,absl::string_view trace_name,rtc::ArrayView<const double> values,absl::string_view units,bool important,webrtc::test::ImproveDirection improve_direction)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027313"></a>

## webrtc::test::PerfTestResultWriter::Serialize

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/perf_test_result_writer.h, строка 52 · prototype

```
std::string webrtc::test::PerfTestResultWriter::Serialize() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027314"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/resources_dir_flag.h, строка 18 · prototype

```
ABSL_DECLARE_FLAG(std::string,resources_dir)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2027315"></a>

## webrtc::test::GetTestArtifactsDir

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/test_artifacts.h, строка 24 · prototype

```
bool webrtc::test::GetTestArtifactsDir(std::string * out_dir)
```

Комментарий исходника

```
If the test_artifacts_dir flag is set, returns true and copies the location
of the dir to `out_dir`. Otherwise, return false.
```

<a id="sym-2027316"></a>

## webrtc::test::WriteToTestArtifactsDir

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/test_artifacts.h, строка 31 · prototype

```
bool webrtc::test::WriteToTestArtifactsDir(const char * filename,const uint8_t * buffer,size_t length)
```

Комментарий исходника

```
Writes a `length` bytes array `buffer` to `filename` in isolated output
directory defined by swarming. If the file is existing, content will be
appended. Otherwise a new file will be created. This function returns false
if isolated output directory has not been defined, or `filename` indicates an
invalid or non-writable file, or underlying file system errors.
```

<a id="sym-2027317"></a>

## webrtc::test::WriteToTestArtifactsDir

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/test_artifacts.h, строка 35 · prototype

```
bool webrtc::test::WriteToTestArtifactsDir(const char * filename,const std::string & content)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027318"></a>

## webrtc::test::Y4mVideoFrameWriterImpl::Y4mVideoFrameWriterImpl

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/video_frame_writer.h, строка 28 · prototype

```
webrtc::test::Y4mVideoFrameWriterImpl::Y4mVideoFrameWriterImpl(std::string output_file_name,int width,int height,int fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027319"></a>

## webrtc::test::Y4mVideoFrameWriterImpl::~Y4mVideoFrameWriterImpl

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/video_frame_writer.h, строка 32 · prototype

```
webrtc::test::Y4mVideoFrameWriterImpl::~Y4mVideoFrameWriterImpl()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2027320"></a>

## webrtc::test::Y4mVideoFrameWriterImpl::WriteFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/video_frame_writer.h, строка 34 · prototype

```
bool webrtc::test::Y4mVideoFrameWriterImpl::WriteFrame(const webrtc::VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027321"></a>

## webrtc::test::Y4mVideoFrameWriterImpl::Close

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/video_frame_writer.h, строка 35 · prototype

```
void webrtc::test::Y4mVideoFrameWriterImpl::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027322"></a>

## webrtc::test::YuvVideoFrameWriterImpl::YuvVideoFrameWriterImpl

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/video_frame_writer.h, строка 47 · prototype

```
webrtc::test::YuvVideoFrameWriterImpl::YuvVideoFrameWriterImpl(std::string output_file_name,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027323"></a>

## webrtc::test::YuvVideoFrameWriterImpl::~YuvVideoFrameWriterImpl

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/video_frame_writer.h, строка 48 · prototype

```
webrtc::test::YuvVideoFrameWriterImpl::~YuvVideoFrameWriterImpl()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2027324"></a>

## webrtc::test::YuvVideoFrameWriterImpl::WriteFrame

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/video_frame_writer.h, строка 50 · prototype

```
bool webrtc::test::YuvVideoFrameWriterImpl::WriteFrame(const webrtc::VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027325"></a>

## webrtc::test::YuvVideoFrameWriterImpl::Close

Source/ThirdParty/WebRTC/5414/Include/test/testsupport/video_frame_writer.h, строка 51 · prototype

```
void webrtc::test::YuvVideoFrameWriterImpl::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027326"></a>

## webrtc::ExternalTimeController::ExternalTimeController

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/external_time_controller.h, строка 32 · prototype

```
webrtc::ExternalTimeController::ExternalTimeController(ControlledAlarmClock * alarm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027327"></a>

## webrtc::ExternalTimeController::GetClock

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/external_time_controller.h, строка 35 · prototype

```
Clock * webrtc::ExternalTimeController::GetClock()
```

Комментарий исходника

```
Implementation of TimeController.
```

<a id="sym-2027328"></a>

## webrtc::ExternalTimeController::GetTaskQueueFactory

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/external_time_controller.h, строка 36 · prototype

```
TaskQueueFactory * webrtc::ExternalTimeController::GetTaskQueueFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027329"></a>

## webrtc::ExternalTimeController::AdvanceTime

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/external_time_controller.h, строка 37 · prototype

```
void webrtc::ExternalTimeController::AdvanceTime(TimeDelta duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027330"></a>

## webrtc::ExternalTimeController::CreateThread

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/external_time_controller.h, строка 38 · prototype

```
std::unique_ptr<rtc::Thread> webrtc::ExternalTimeController::CreateThread(const std::string & name,std::unique_ptr<rtc::SocketServer> socket_server)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027331"></a>

## webrtc::ExternalTimeController::GetMainThread

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/external_time_controller.h, строка 41 · prototype

```
rtc::Thread * webrtc::ExternalTimeController::GetMainThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027332"></a>

## webrtc::ExternalTimeController::CreateTaskQueue

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/external_time_controller.h, строка 44 · prototype

```
std::unique_ptr<TaskQueueBase,TaskQueueDeleter> webrtc::ExternalTimeController::CreateTaskQueue(absl::string_view name,TaskQueueFactory::Priority priority) const
```

Комментарий исходника

```
Implementation of TaskQueueFactory.
```

<a id="sym-2027333"></a>

## webrtc::ExternalTimeController::Run

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/external_time_controller.h, строка 53 · prototype

```
void webrtc::ExternalTimeController::Run()
```

Комментарий исходника

```
Executes any tasks scheduled at or before the current time.  May call
`ScheduleNext` to schedule the next call to `Run`.
```

<a id="sym-2027334"></a>

## webrtc::ExternalTimeController::UpdateTime

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/external_time_controller.h, строка 55 · prototype

```
void webrtc::ExternalTimeController::UpdateTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027335"></a>

## webrtc::ExternalTimeController::ScheduleNext

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/external_time_controller.h, строка 56 · prototype

```
void webrtc::ExternalTimeController::ScheduleNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027336"></a>

## webrtc::RealTimeController::RealTimeController

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/real_time_controller.h, строка 24 · prototype

```
webrtc::RealTimeController::RealTimeController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027337"></a>

## webrtc::RealTimeController::GetClock

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/real_time_controller.h, строка 26 · prototype

```
Clock * webrtc::RealTimeController::GetClock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027338"></a>

## webrtc::RealTimeController::GetTaskQueueFactory

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/real_time_controller.h, строка 27 · prototype

```
TaskQueueFactory * webrtc::RealTimeController::GetTaskQueueFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027339"></a>

## webrtc::RealTimeController::CreateThread

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/real_time_controller.h, строка 28 · prototype

```
std::unique_ptr<rtc::Thread> webrtc::RealTimeController::CreateThread(const std::string & name,std::unique_ptr<rtc::SocketServer> socket_server)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027340"></a>

## webrtc::RealTimeController::GetMainThread

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/real_time_controller.h, строка 31 · prototype

```
rtc::Thread * webrtc::RealTimeController::GetMainThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027341"></a>

## webrtc::RealTimeController::AdvanceTime

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/real_time_controller.h, строка 32 · prototype

```
void webrtc::RealTimeController::AdvanceTime(TimeDelta duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027342"></a>

## webrtc::SimulatedTaskQueue::SimulatedTaskQueue

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 28 · prototype

```
webrtc::SimulatedTaskQueue::SimulatedTaskQueue(sim_time_impl::SimulatedTimeControllerImpl * handler,absl::string_view name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027343"></a>

## webrtc::SimulatedTaskQueue::~SimulatedTaskQueue

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 31 · prototype

```
webrtc::SimulatedTaskQueue::~SimulatedTaskQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027344"></a>

## webrtc::SimulatedTaskQueue::RunReady

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 33 · prototype

```
void webrtc::SimulatedTaskQueue::RunReady(Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027345"></a>

## webrtc::SimulatedTaskQueue::GetNextRunTime

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 35 · function

```
Timestamp webrtc::SimulatedTaskQueue::GetNextRunTime() const
```

AST · строки 35–38

```
36 Объявляет — MutexLock lock(&lock_);
37 Возвращает next_run_time_
```

<a id="sym-2027346"></a>

## webrtc::SimulatedTaskQueue::GetAsTaskQueue

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 39 · function

```
TaskQueueBase * webrtc::SimulatedTaskQueue::GetAsTaskQueue()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 39–39

```
39 Возвращает this
```

<a id="sym-2027347"></a>

## webrtc::SimulatedTaskQueue::Delete

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 42 · prototype

```
void webrtc::SimulatedTaskQueue::Delete()
```

Комментарий исходника

```
TaskQueueBase interface
```

<a id="sym-2027348"></a>

## webrtc::SimulatedTaskQueue::PostTask

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 43 · prototype

```
void webrtc::SimulatedTaskQueue::PostTask(absl::AnyInvocable<void ()&&> task)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027349"></a>

## webrtc::SimulatedTaskQueue::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 44 · prototype

```
void webrtc::SimulatedTaskQueue::PostDelayedTask(absl::AnyInvocable<void ()&&> task,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027350"></a>

## webrtc::SimulatedTaskQueue::PostDelayedHighPrecisionTask

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 46 · prototype

```
void webrtc::SimulatedTaskQueue::PostDelayedHighPrecisionTask(absl::AnyInvocable<void ()&&> task,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027351"></a>

## webrtc::SimulatedTaskQueue::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 56 · prototype

```
std::deque<absl::AnyInvocable<void ()&&>> ready_tasks_ webrtc::SimulatedTaskQueue::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027352"></a>

## webrtc::SimulatedTaskQueue::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 58 · prototype

```
std::map<Timestamp,std::vector<absl::AnyInvocable<void ()&&>>> delayed_tasks_ webrtc::SimulatedTaskQueue::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027353"></a>

## webrtc::SimulatedTaskQueue::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_task_queue.h, строка 60 · prototype

```
Timestamp next_run_time_ webrtc::SimulatedTaskQueue::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027354"></a>

## webrtc::SimulatedThread::SimulatedThread

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 24 · prototype

```
webrtc::SimulatedThread::SimulatedThread(sim_time_impl::SimulatedTimeControllerImpl * handler,absl::string_view name,std::unique_ptr<rtc::SocketServer> socket_server)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027355"></a>

## webrtc::SimulatedThread::RunReady

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 29 · prototype

```
void webrtc::SimulatedThread::RunReady(Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027356"></a>

## webrtc::SimulatedThread::GetNextRunTime

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 31 · function

```
Timestamp webrtc::SimulatedThread::GetNextRunTime() const
```

AST · строки 31–34

```
32 Объявляет — MutexLock lock(&lock_);
33 Возвращает next_run_time_
```

<a id="sym-2027357"></a>

## webrtc::SimulatedThread::GetAsTaskQueue

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 36 · function

```
TaskQueueBase * webrtc::SimulatedThread::GetAsTaskQueue()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 36–36

```
36 Возвращает this
```

<a id="sym-2027358"></a>

## webrtc::SimulatedThread::BlockingCall

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 39 · prototype

```
void webrtc::SimulatedThread::BlockingCall(rtc::FunctionView<void ()> functor)
```

Комментарий исходника

```
Thread interface
```

<a id="sym-2027359"></a>

## webrtc::SimulatedThread::PostTask

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 40 · prototype

```
void webrtc::SimulatedThread::PostTask(absl::AnyInvocable<void ()&&> task)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027360"></a>

## webrtc::SimulatedThread::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 41 · prototype

```
void webrtc::SimulatedThread::PostDelayedTask(absl::AnyInvocable<void ()&&> task,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027361"></a>

## webrtc::SimulatedThread::PostDelayedHighPrecisionTask

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 43 · prototype

```
void webrtc::SimulatedThread::PostDelayedHighPrecisionTask(absl::AnyInvocable<void ()&&> task,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027362"></a>

## webrtc::SimulatedThread::Stop

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 46 · prototype

```
void webrtc::SimulatedThread::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027363"></a>

## webrtc::SimulatedThread::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 53 · prototype

```
Timestamp next_run_time_ webrtc::SimulatedThread::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027364"></a>

## webrtc::SimulatedMainThread::SimulatedMainThread

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 58 · prototype

```
webrtc::SimulatedMainThread::SimulatedMainThread(sim_time_impl::SimulatedTimeControllerImpl * handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027365"></a>

## webrtc::SimulatedMainThread::~SimulatedMainThread

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_thread.h, строка 60 · prototype

```
webrtc::SimulatedMainThread::~SimulatedMainThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027366"></a>

## webrtc::sim_time_impl::SimulatedSequenceRunner::~SimulatedSequenceRunner

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 32 · prototype

```
webrtc::sim_time_impl::SimulatedSequenceRunner::~SimulatedSequenceRunner()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2027367"></a>

## webrtc::sim_time_impl::SimulatedSequenceRunner::GetNextRunTime

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 34 · prototype

```
Timestamp webrtc::sim_time_impl::SimulatedSequenceRunner::GetNextRunTime() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027368"></a>

## webrtc::sim_time_impl::SimulatedSequenceRunner::RunReady

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 36 · prototype

```
void webrtc::sim_time_impl::SimulatedSequenceRunner::RunReady(Timestamp at_time)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027369"></a>

## webrtc::sim_time_impl::SimulatedSequenceRunner::GetAsTaskQueue

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 42 · prototype

```
TaskQueueBase * webrtc::sim_time_impl::SimulatedSequenceRunner::GetAsTaskQueue()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2027370"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::SimulatedTimeControllerImpl

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 48 · prototype

```
webrtc::sim_time_impl::SimulatedTimeControllerImpl::SimulatedTimeControllerImpl(Timestamp start_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027371"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::CreateTaskQueue

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 51 · prototype

```
std::unique_ptr<TaskQueueBase,TaskQueueDeleter> webrtc::sim_time_impl::SimulatedTimeControllerImpl::CreateTaskQueue(absl::string_view name,Priority priority) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2027372"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::YieldExecution

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 58 · prototype

```
void webrtc::sim_time_impl::SimulatedTimeControllerImpl::YieldExecution()
```

Комментарий исходника

```
Implements the YieldInterface by running ready tasks on all task queues,
except that if this method is called from a task, the task queue running
that task is skipped.
```

<a id="sym-2027373"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::CreateThread

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 61 · prototype

```
std::unique_ptr<rtc::Thread> webrtc::sim_time_impl::SimulatedTimeControllerImpl::CreateThread(const std::string & name,std::unique_ptr<rtc::SocketServer> socket_server)
```

Комментарий исходника

```
Create thread using provided `socket_server`.
```

<a id="sym-2027374"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::RunReadyRunners

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 68 · prototype

```
void webrtc::sim_time_impl::SimulatedTimeControllerImpl::RunReadyRunners()
```

Комментарий исходника

```
Runs all runners in `runners_` that has tasks or modules ready for
execution.
```

<a id="sym-2027375"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::CurrentTime

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 70 · prototype

```
Timestamp webrtc::sim_time_impl::SimulatedTimeControllerImpl::CurrentTime() const
```

Комментарий исходника

```
Return `current_time_`.
```

<a id="sym-2027376"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::NextRunTime

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 72 · prototype

```
Timestamp webrtc::sim_time_impl::SimulatedTimeControllerImpl::NextRunTime() const
```

Комментарий исходника

```
Return min of runner->GetNextRunTime() for runner in `runners_`.
```

<a id="sym-2027377"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::AdvanceTime

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 74 · prototype

```
void webrtc::sim_time_impl::SimulatedTimeControllerImpl::AdvanceTime(Timestamp target_time)
```

Комментарий исходника

```
Set `current_time_` to `target_time`.
```

<a id="sym-2027378"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::Register

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 76 · prototype

```
void webrtc::sim_time_impl::SimulatedTimeControllerImpl::Register(SimulatedSequenceRunner * runner)
```

Комментарий исходника

```
Adds `runner` to `runners_`.
```

<a id="sym-2027379"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::Unregister

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 78 · prototype

```
void webrtc::sim_time_impl::SimulatedTimeControllerImpl::Unregister(SimulatedSequenceRunner * runner)
```

Комментарий исходника

```
Removes `runner` from `runners_`.
```

<a id="sym-2027380"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::StartYield

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 81 · prototype

```
void webrtc::sim_time_impl::SimulatedTimeControllerImpl::StartYield(TaskQueueBase * yielding_from)
```

Комментарий исходника

```
Indicates that `yielding_from` is not ready to run.
```

<a id="sym-2027381"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::StopYield

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 83 · prototype

```
void webrtc::sim_time_impl::SimulatedTimeControllerImpl::StopYield(TaskQueueBase * yielding_from)
```

Комментарий исходника

```
Indicates that processing can be continued on `yielding_from`.
```

<a id="sym-2027382"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 89 · prototype

```
Timestamp current_time_ webrtc::sim_time_impl::SimulatedTimeControllerImpl::RTC_GUARDED_BY(time_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027383"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 91 · prototype

```
std::vector<SimulatedSequenceRunner * > runners_ webrtc::sim_time_impl::SimulatedTimeControllerImpl::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2027384"></a>

## webrtc::sim_time_impl::SimulatedTimeControllerImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 95 · prototype

```
std::list<SimulatedSequenceRunner * > ready_runners_ webrtc::sim_time_impl::SimulatedTimeControllerImpl::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Used in RunReadyRunners() to keep track of ready runners that are to be
processed in a round robin fashion. the reason it's a member is so that
runners can removed from here by Unregister().
```

<a id="sym-2027385"></a>

## webrtc::TokenTaskQueue::Delete

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 108 · function

```
void webrtc::TokenTaskQueue::Delete()
```

Передаёт управление RTC_DCHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–108

```
108 Вызывает RTC_DCHECK_NOTREACHED()
```

<a id="sym-2027386"></a>

## webrtc::TokenTaskQueue::PostTask

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 109 · function

```
void webrtc::TokenTaskQueue::PostTask(absl::AnyInvocable<void ()&&>)
```

Передаёт управление RTC_DCHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает RTC_DCHECK_NOTREACHED()
```

<a id="sym-2027387"></a>

## webrtc::TokenTaskQueue::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 112 · function

```
void webrtc::TokenTaskQueue::PostDelayedTask(absl::AnyInvocable<void ()&&>,TimeDelta)
```

Передаёт управление RTC_DCHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает RTC_DCHECK_NOTREACHED()
```

<a id="sym-2027388"></a>

## webrtc::TokenTaskQueue::PostDelayedHighPrecisionTask

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 116 · function

```
void webrtc::TokenTaskQueue::PostDelayedHighPrecisionTask(absl::AnyInvocable<void ()&&>,TimeDelta)
```

Передаёт управление RTC_DCHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает RTC_DCHECK_NOTREACHED()
```

<a id="sym-2027389"></a>

## webrtc::GlobalSimulatedTimeController::GlobalSimulatedTimeController

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 129 · prototype

```
webrtc::GlobalSimulatedTimeController::GlobalSimulatedTimeController(Timestamp start_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027390"></a>

## webrtc::GlobalSimulatedTimeController::GetClock

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 132 · prototype

```
Clock * webrtc::GlobalSimulatedTimeController::GetClock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027391"></a>

## webrtc::GlobalSimulatedTimeController::GetTaskQueueFactory

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 133 · prototype

```
TaskQueueFactory * webrtc::GlobalSimulatedTimeController::GetTaskQueueFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027392"></a>

## webrtc::GlobalSimulatedTimeController::CreateThread

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 134 · prototype

```
std::unique_ptr<rtc::Thread> webrtc::GlobalSimulatedTimeController::CreateThread(const std::string & name,std::unique_ptr<rtc::SocketServer> socket_server)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027393"></a>

## webrtc::GlobalSimulatedTimeController::GetMainThread

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 137 · prototype

```
rtc::Thread * webrtc::GlobalSimulatedTimeController::GetMainThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027394"></a>

## webrtc::GlobalSimulatedTimeController::AdvanceTime

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 139 · prototype

```
void webrtc::GlobalSimulatedTimeController::AdvanceTime(TimeDelta duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027395"></a>

## webrtc::GlobalSimulatedTimeController::Register

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 145 · prototype

```
void webrtc::GlobalSimulatedTimeController::Register(sim_time_impl::SimulatedSequenceRunner * runner)
```

Комментарий исходника

```
Makes the simulated time controller aware of a custom
SimulatedSequenceRunner.
TODO(bugs.webrtc.org/11581): remove method once the ModuleRtpRtcpImpl2 unit
test stops using it.
```

<a id="sym-2027396"></a>

## webrtc::GlobalSimulatedTimeController::Unregister

Source/ThirdParty/WebRTC/5414/Include/test/time_controller/simulated_time_controller.h, строка 150 · prototype

```
void webrtc::GlobalSimulatedTimeController::Unregister(sim_time_impl::SimulatedSequenceRunner * runner)
```

Комментарий исходника

```
Removes a previously installed custom SimulatedSequenceRunner from the
simulated time controller.
TODO(bugs.webrtc.org/11581): remove method once the ModuleRtpRtcpImpl2 unit
test stops using it.
```

<a id="sym-2027397"></a>

## webrtc::test::VcmCapturer::Create

Source/ThirdParty/WebRTC/5414/Include/test/vcm_capturer.h, строка 26 · prototype

```
VcmCapturer * webrtc::test::VcmCapturer::Create(size_t width,size_t height,size_t target_fps,size_t capture_device_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027398"></a>

## webrtc::test::VcmCapturer::~VcmCapturer

Source/ThirdParty/WebRTC/5414/Include/test/vcm_capturer.h, строка 30 · prototype

```
webrtc::test::VcmCapturer::~VcmCapturer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027399"></a>

## webrtc::test::VcmCapturer::OnFrame

Source/ThirdParty/WebRTC/5414/Include/test/vcm_capturer.h, строка 32 · prototype

```
void webrtc::test::VcmCapturer::OnFrame(const VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027400"></a>

## webrtc::test::VcmCapturer::VcmCapturer

Source/ThirdParty/WebRTC/5414/Include/test/vcm_capturer.h, строка 35 · prototype

```
webrtc::test::VcmCapturer::VcmCapturer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027401"></a>

## webrtc::test::VcmCapturer::Init

Source/ThirdParty/WebRTC/5414/Include/test/vcm_capturer.h, строка 36 · prototype

```
bool webrtc::test::VcmCapturer::Init(size_t width,size_t height,size_t target_fps,size_t capture_device_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027402"></a>

## webrtc::test::VcmCapturer::Destroy

Source/ThirdParty/WebRTC/5414/Include/test/vcm_capturer.h, строка 40 · prototype

```
void webrtc::test::VcmCapturer::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027403"></a>

## webrtc::test::CodecSettings

Source/ThirdParty/WebRTC/5414/Include/test/video_codec_settings.h, строка 27 · function

```
void webrtc::test::CodecSettings(VideoCodecType codec_type,VideoCodec * settings)
```

AST · строки 27–64

```
28 Записывает в *settings значение {}
30 Записывает в settings->width значение kTestWidth
31 Записывает в settings->height значение kTestHeight
33 Записывает в settings->startBitrate значение kTestStartBitrateKbps
34 Записывает в settings->maxBitrate значение 0
35 Записывает в settings->minBitrate значение kTestMinBitrateKbps
37 Записывает в settings->maxFramerate значение kTestFrameRate
39 Записывает в settings->active значение true
41 Записывает в settings->qpMax значение 56
42 Записывает в settings->numberOfSimulcastStreams значение 0
44 Записывает в settings->timing_frame_thresholds значение { kTestTimingFramesDelayMs, kTestOutlierFrameSizePercent, }
49 Записывает в settings->codecType значение codec_type
50 Выбор ветви — switch (codec_type)
51   Ветка kVideoCodecVP8
52     Записывает в *(settings->VP8()) значение VideoEncoder::GetDefaultVp8Settings()
53     Завершает вызов без значения
54   Ветка kVideoCodecVP9
55     Записывает в *(settings->VP9()) значение VideoEncoder::GetDefaultVp9Settings()
56     Завершает вызов без значения
57   Ветка kVideoCodecH264
59     Записывает в *(settings->H264()) значение VideoEncoder::GetDefaultH264Settings()
60     Завершает вызов без значения
61   Ветка default
62     Завершает вызов без значения
```

<a id="sym-2027404"></a>

## webrtc::test::VideoDecoderProxyFactory::VideoDecoderProxyFactory

Source/ThirdParty/WebRTC/5414/Include/test/video_decoder_proxy_factory.h, строка 28 · function

```
webrtc::test::VideoDecoderProxyFactory::VideoDecoderProxyFactory(VideoDecoder * decoder)
```

AST · строки 28–29

```
29 Инициализирует — : decoder_(decoder)
29 Пустое тело функции.
```

<a id="sym-2027405"></a>

## webrtc::test::VideoDecoderProxyFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/test/video_decoder_proxy_factory.h, строка 32 · function

```
std::vector<SdpVideoFormat> webrtc::test::VideoDecoderProxyFactory::GetSupportedFormats() const
```

AST · строки 32–35

```
33 Вызывает RTC_DCHECK_NOTREACHED()
34 Возвращает {}
```

<a id="sym-2027406"></a>

## webrtc::test::VideoDecoderProxyFactory::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/test/video_decoder_proxy_factory.h, строка 37 · function

```
std::unique_ptr<VideoDecoder> webrtc::test::VideoDecoderProxyFactory::CreateVideoDecoder(const SdpVideoFormat & format)
```

AST · строки 37–40

```
39 Возвращает std::make_unique<DecoderProxy>(decoder_)
```

<a id="sym-2027407"></a>

## webrtc::test::VideoDecoderProxyFactory::DecoderProxy::DecoderProxy

Source/ThirdParty/WebRTC/5414/Include/test/video_decoder_proxy_factory.h, строка 47 · function

```
webrtc::test::VideoDecoderProxyFactory::DecoderProxy::DecoderProxy(VideoDecoder * decoder)
```

AST · строки 47–47

```
47 Инициализирует — : decoder_(decoder)
47 Пустое тело функции.
```

<a id="sym-2027408"></a>

## webrtc::test::VideoDecoderProxyFactory::DecoderProxy::Decode

Source/ThirdParty/WebRTC/5414/Include/test/video_decoder_proxy_factory.h, строка 50 · function

```
int32_t webrtc::test::VideoDecoderProxyFactory::DecoderProxy::Decode(const EncodedImage & input_image,bool missing_frames,int64_t render_time_ms)
```

Возвращает результат decoder_->Decode с аргументами input_image, missing_frames, render_time_ms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–54

```
53 Возвращает decoder_->Decode(input_image, missing_frames, render_time_ms)
```

<a id="sym-2027409"></a>

## webrtc::test::VideoDecoderProxyFactory::DecoderProxy::Configure

Source/ThirdParty/WebRTC/5414/Include/test/video_decoder_proxy_factory.h, строка 55 · function

```
bool webrtc::test::VideoDecoderProxyFactory::DecoderProxy::Configure(const Settings & settings)
```

Возвращает результат decoder_->Configure с аргументами settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает decoder_->Configure(settings)
```

<a id="sym-2027410"></a>

## webrtc::test::VideoDecoderProxyFactory::DecoderProxy::RegisterDecodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/test/video_decoder_proxy_factory.h, строка 58 · function

```
int32_t webrtc::test::VideoDecoderProxyFactory::DecoderProxy::RegisterDecodeCompleteCallback(DecodedImageCallback * callback)
```

Возвращает результат decoder_->RegisterDecodeCompleteCallback с аргументами callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает decoder_->RegisterDecodeCompleteCallback(callback)
```

<a id="sym-2027411"></a>

## webrtc::test::VideoDecoderProxyFactory::DecoderProxy::Release

Source/ThirdParty/WebRTC/5414/Include/test/video_decoder_proxy_factory.h, строка 62 · function

```
int32_t webrtc::test::VideoDecoderProxyFactory::DecoderProxy::Release()
```

Возвращает результат decoder_->Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает decoder_->Release()
```

<a id="sym-2027412"></a>

## webrtc::test::VideoDecoderProxyFactory::DecoderProxy::GetDecoderInfo

Source/ThirdParty/WebRTC/5414/Include/test/video_decoder_proxy_factory.h, строка 63 · function

```
DecoderInfo webrtc::test::VideoDecoderProxyFactory::DecoderProxy::GetDecoderInfo() const
```

Возвращает результат decoder_->GetDecoderInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает decoder_->GetDecoderInfo()
```

<a id="sym-2027413"></a>

## webrtc::test::VideoDecoderProxyFactory::DecoderProxy::ImplementationName

Source/ThirdParty/WebRTC/5414/Include/test/video_decoder_proxy_factory.h, строка 66 · function

```
const char * webrtc::test::VideoDecoderProxyFactory::DecoderProxy::ImplementationName() const
```

Возвращает результат decoder_->ImplementationName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает decoder_->ImplementationName()
```

<a id="sym-2027414"></a>

## webrtc::test::VideoEncoderNullableProxyFactory::VideoEncoderNullableProxyFactory

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_nullable_proxy_factory.h, строка 26 · function

```
webrtc::test::VideoEncoderNullableProxyFactory::VideoEncoderNullableProxyFactory(VideoEncoder * encoder,EncoderSelectorInterface * encoder_selector)
```

AST · строки 26–29

```
29 Инициализирует — : VideoEncoderProxyFactory(encoder, encoder_selector)
29 Пустое тело функции.
```

<a id="sym-2027415"></a>

## webrtc::test::VideoEncoderNullableProxyFactory::~VideoEncoderNullableProxyFactory

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_nullable_proxy_factory.h, строка 31 · prototype

```
webrtc::test::VideoEncoderNullableProxyFactory::~VideoEncoderNullableProxyFactory()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2027416"></a>

## webrtc::test::VideoEncoderNullableProxyFactory::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_nullable_proxy_factory.h, строка 33 · function

```
std::unique_ptr<VideoEncoder> webrtc::test::VideoEncoderNullableProxyFactory::CreateVideoEncoder(const SdpVideoFormat & format)
```

AST · строки 33–39

```
35 Если (!encoder_)
36   Возвращает nullptr
38 Возвращает VideoEncoderProxyFactory::CreateVideoEncoder(format)
```

<a id="sym-2027417"></a>

## webrtc::test::__anon163517b80111::kCapabilities

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 24 · prototype

```
const VideoEncoder::Capabilities webrtc::test::__anon163517b80111::kCapabilities(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027418"></a>

## webrtc::test::VideoEncoderProxyFactory::VideoEncoderProxyFactory

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 32 · function

```
webrtc::test::VideoEncoderProxyFactory::VideoEncoderProxyFactory(VideoEncoder * encoder)
```

AST · строки 32–33

```
33 Инициализирует — : VideoEncoderProxyFactory(encoder, nullptr)
33 Пустое тело функции.
```

<a id="sym-2027419"></a>

## webrtc::test::VideoEncoderProxyFactory::VideoEncoderProxyFactory

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 35 · function

```
webrtc::test::VideoEncoderProxyFactory::VideoEncoderProxyFactory(VideoEncoder * encoder,EncoderSelectorInterface * encoder_selector)
```

AST · строки 35–41

```
37 Инициализирует — : encoder_(encoder), encoder_selector_(encoder_selector), num_simultaneous_encoder_instances_(0), max_num_simultaneous_encoder_instances_(0)
40 Пустое тело функции.
```

<a id="sym-2027420"></a>

## webrtc::test::VideoEncoderProxyFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 44 · function

```
std::vector<SdpVideoFormat> webrtc::test::VideoEncoderProxyFactory::GetSupportedFormats() const
```

AST · строки 44–47

```
45 Вызывает RTC_DCHECK_NOTREACHED()
46 Возвращает {}
```

<a id="sym-2027421"></a>

## webrtc::test::VideoEncoderProxyFactory::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 49 · function

```
std::unique_ptr<VideoEncoder> webrtc::test::VideoEncoderProxyFactory::CreateVideoEncoder(const SdpVideoFormat & format)
```

AST · строки 49–56

```
51 Операция — ++num_simultaneous_encoder_instances_
52 Записывает в max_num_simultaneous_encoder_instances_ значение std::max(max_num_simultaneous_encoder_instances_, num_simultaneous_encoder_instances_)
55 Возвращает std::make_unique<EncoderProxy>(encoder_, this)
```

<a id="sym-2027422"></a>

## webrtc::test::VideoEncoderProxyFactory::GetEncoderSelector

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 58 · function

```
std::unique_ptr<EncoderSelectorInterface> webrtc::test::VideoEncoderProxyFactory::GetEncoderSelector() const
```

AST · строки 58–65

```
60 Если (encoder_selector_ != nullptr)
61   Возвращает std::make_unique<EncoderSelectorProxy>(encoder_selector_)
64 Возвращает nullptr
```

<a id="sym-2027423"></a>

## webrtc::test::VideoEncoderProxyFactory::GetMaxNumberOfSimultaneousEncoderInstances

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 67 · function

```
int webrtc::test::VideoEncoderProxyFactory::GetMaxNumberOfSimultaneousEncoderInstances()
```

AST · строки 67–69

```
68 Возвращает max_num_simultaneous_encoder_instances_
```

<a id="sym-2027424"></a>

## webrtc::test::VideoEncoderProxyFactory::OnDestroyVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 72 · function

```
void webrtc::test::VideoEncoderProxyFactory::OnDestroyVideoEncoder()
```

AST · строки 72–75

```
73 Вызывает RTC_CHECK_GT(num_simultaneous_encoder_instances_, 0)
74 Операция — --num_simultaneous_encoder_instances_
```

<a id="sym-2027425"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderProxy::EncoderProxy

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 81 · function

```
webrtc::test::VideoEncoderProxyFactory::EncoderProxy::EncoderProxy(VideoEncoder * encoder,VideoEncoderProxyFactory * encoder_factory)
```

AST · строки 81–83

```
83 Инициализирует — : encoder_(encoder), encoder_factory_(encoder_factory)
83 Пустое тело функции.
```

<a id="sym-2027426"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderProxy::~EncoderProxy

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 84 · function

```
webrtc::test::VideoEncoderProxyFactory::EncoderProxy::~EncoderProxy()
```

Передаёт управление encoder_factory_->OnDestroyVideoEncoder без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает encoder_factory_->OnDestroyVideoEncoder()
```

<a id="sym-2027427"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderProxy::SetFecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 87 · function

```
void webrtc::test::VideoEncoderProxyFactory::EncoderProxy::SetFecControllerOverride(FecControllerOverride * fec_controller_override)
```

Передаёт управление encoder_->SetFecControllerOverride с аргументами fec_controller_override. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает encoder_->SetFecControllerOverride(fec_controller_override)
```

<a id="sym-2027428"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderProxy::Encode

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 92 · function

```
int32_t webrtc::test::VideoEncoderProxyFactory::EncoderProxy::Encode(const VideoFrame & input_image,const std::vector<VideoFrameType> * frame_types)
```

Возвращает результат encoder_->Encode с аргументами input_image, frame_types. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает encoder_->Encode(input_image, frame_types)
```

<a id="sym-2027429"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderProxy::InitEncode

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 97 · function

```
int32_t webrtc::test::VideoEncoderProxyFactory::EncoderProxy::InitEncode(const VideoCodec * config,const Settings & settings)
```

Возвращает результат encoder_->InitEncode с аргументами config, settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает encoder_->InitEncode(config, settings)
```

<a id="sym-2027430"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderProxy::RegisterEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 102 · function

```
int32_t webrtc::test::VideoEncoderProxyFactory::EncoderProxy::RegisterEncodeCompleteCallback(EncodedImageCallback * callback)
```

Возвращает результат encoder_->RegisterEncodeCompleteCallback с аргументами callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает encoder_->RegisterEncodeCompleteCallback(callback)
```

<a id="sym-2027431"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderProxy::Release

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 107 · function

```
int32_t webrtc::test::VideoEncoderProxyFactory::EncoderProxy::Release()
```

Возвращает результат encoder_->Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает encoder_->Release()
```

<a id="sym-2027432"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderProxy::SetRates

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 109 · function

```
void webrtc::test::VideoEncoderProxyFactory::EncoderProxy::SetRates(const RateControlParameters & parameters)
```

Передаёт управление encoder_->SetRates с аргументами parameters. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает encoder_->SetRates(parameters)
```

<a id="sym-2027433"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderProxy::GetEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 113 · function

```
VideoEncoder::EncoderInfo webrtc::test::VideoEncoderProxyFactory::EncoderProxy::GetEncoderInfo() const
```

Возвращает результат encoder_->GetEncoderInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает encoder_->GetEncoderInfo()
```

<a id="sym-2027434"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderSelectorProxy::EncoderSelectorProxy

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 123 · function

```
webrtc::test::VideoEncoderProxyFactory::EncoderSelectorProxy::EncoderSelectorProxy(EncoderSelectorInterface * encoder_selector)
```

AST · строки 123–124

```
124 Инициализирует — : encoder_selector_(encoder_selector)
124 Пустое тело функции.
```

<a id="sym-2027435"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderSelectorProxy::OnCurrentEncoder

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 126 · function

```
void webrtc::test::VideoEncoderProxyFactory::EncoderSelectorProxy::OnCurrentEncoder(const SdpVideoFormat & format)
```

Передаёт управление encoder_selector_->OnCurrentEncoder с аргументами format. Сам вызов записан как отдельная инструкция.

AST · строки 126–128

```
127 Вызывает encoder_selector_->OnCurrentEncoder(format)
```

<a id="sym-2027436"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderSelectorProxy::OnAvailableBitrate

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 130 · function

```
absl::optional<SdpVideoFormat> webrtc::test::VideoEncoderProxyFactory::EncoderSelectorProxy::OnAvailableBitrate(const DataRate & rate)
```

Возвращает результат encoder_selector_->OnAvailableBitrate с аргументами rate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает encoder_selector_->OnAvailableBitrate(rate)
```

<a id="sym-2027437"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderSelectorProxy::OnResolutionChange

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 135 · function

```
absl::optional<SdpVideoFormat> webrtc::test::VideoEncoderProxyFactory::EncoderSelectorProxy::OnResolutionChange(const RenderResolution & resolution)
```

Возвращает результат encoder_selector_->OnResolutionChange с аргументами resolution. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает encoder_selector_->OnResolutionChange(resolution)
```

<a id="sym-2027438"></a>

## webrtc::test::VideoEncoderProxyFactory::EncoderSelectorProxy::OnEncoderBroken

Source/ThirdParty/WebRTC/5414/Include/test/video_encoder_proxy_factory.h, строка 140 · function

```
absl::optional<SdpVideoFormat> webrtc::test::VideoEncoderProxyFactory::EncoderSelectorProxy::OnEncoderBroken()
```

Возвращает результат encoder_selector_->OnEncoderBroken без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает encoder_selector_->OnEncoderBroken()
```

<a id="sym-2027439"></a>

## webrtc::test::VideoRenderer::Create

Source/ThirdParty/WebRTC/5414/Include/test/video_renderer.h, строка 25 · prototype

```
VideoRenderer * webrtc::test::VideoRenderer::Create(const char * window_title,size_t width,size_t height)
```

Комментарий исходника

```
Creates a platform-specific renderer if possible, or a null implementation
if failing.
```

<a id="sym-2027440"></a>

## webrtc::test::VideoRenderer::CreatePlatformRenderer

Source/ThirdParty/WebRTC/5414/Include/test/video_renderer.h, строка 33 · prototype

```
VideoRenderer * webrtc::test::VideoRenderer::CreatePlatformRenderer(const char * window_title,size_t width,size_t height)
```

Комментарий исходника

```
Returns a renderer rendering to a platform specific window if possible,
NULL if none can be created.
Creates a platform-specific renderer if possible, returns NULL if a
platform renderer could not be created. This occurs, for instance, when
running without an X environment on Linux.
```

<a id="sym-2027441"></a>

## webrtc::test::VideoRenderer::~VideoRenderer

Source/ThirdParty/WebRTC/5414/Include/test/video_renderer.h, строка 36 · function

```
webrtc::test::VideoRenderer::~VideoRenderer()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-2027442"></a>

## webrtc::test::VideoRenderer::VideoRenderer

Source/ThirdParty/WebRTC/5414/Include/test/video_renderer.h, строка 39 · function

```
webrtc::test::VideoRenderer::VideoRenderer()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-2027443"></a>

## webrtc::test::D3dRenderer::Create

Source/ThirdParty/WebRTC/5414/Include/test/win/d3d_renderer.h, строка 25 · prototype

```
D3dRenderer * webrtc::test::D3dRenderer::Create(const char * window_title,size_t width,size_t height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027444"></a>

## webrtc::test::D3dRenderer::~D3dRenderer

Source/ThirdParty/WebRTC/5414/Include/test/win/d3d_renderer.h, строка 28 · prototype

```
webrtc::test::D3dRenderer::~D3dRenderer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027445"></a>

## webrtc::test::D3dRenderer::OnFrame

Source/ThirdParty/WebRTC/5414/Include/test/win/d3d_renderer.h, строка 30 · prototype

```
void webrtc::test::D3dRenderer::OnFrame(const webrtc::VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027446"></a>

## webrtc::test::D3dRenderer::D3dRenderer

Source/ThirdParty/WebRTC/5414/Include/test/win/d3d_renderer.h, строка 33 · prototype

```
webrtc::test::D3dRenderer::D3dRenderer(size_t width,size_t height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027447"></a>

## webrtc::test::D3dRenderer::WindowProc

Source/ThirdParty/WebRTC/5414/Include/test/win/d3d_renderer.h, строка 35 · prototype

```
LRESULT WINAPI webrtc::test::D3dRenderer::WindowProc(HWND hwnd,UINT msg,WPARAM wparam,LPARAM lparam)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027448"></a>

## webrtc::test::D3dRenderer::Init

Source/ThirdParty/WebRTC/5414/Include/test/win/d3d_renderer.h, строка 39 · prototype

```
bool webrtc::test::D3dRenderer::Init(const char * window_title)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027449"></a>

## webrtc::test::D3dRenderer::Resize

Source/ThirdParty/WebRTC/5414/Include/test/win/d3d_renderer.h, строка 40 · prototype

```
void webrtc::test::D3dRenderer::Resize(size_t width,size_t height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027450"></a>

## webrtc::test::D3dRenderer::Destroy

Source/ThirdParty/WebRTC/5414/Include/test/win/d3d_renderer.h, строка 41 · prototype

```
void webrtc::test::D3dRenderer::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027451"></a>

## absl::algorithm_internal::EqualTo::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/algorithm.h, строка 39 · function

```
bool absl::algorithm_internal::EqualTo::operator ()(const T & a,const U & b) const
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 39–41

```
40 Возвращает a == b
```

<a id="sym-2027452"></a>

## absl::algorithm_internal::EqualImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/algorithm.h, строка 45 · function

```
bool absl::algorithm_internal::EqualImpl(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2,Pred pred,std::input_iterator_tag,std::input_iterator_tag)
```

AST · строки 45–55

```
48 Цикл с условием — while (true)
49   Если (first1 == last1)
49     Возвращает first2 == last2
50   Если (first2 == last2)
50     Возвращает false
51   Если (!pred(*first1, *first2))
51     Возвращает false
52   Операция — ++first1
53   Операция — ++first2
```

<a id="sym-2027453"></a>

## absl::algorithm_internal::EqualImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/algorithm.h, строка 58 · function

```
bool absl::algorithm_internal::EqualImpl(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2,Pred && pred,std::random_access_iterator_tag,std::random_access_iterator_tag)
```

AST · строки 58–63

```
61 Возвращает (last1 - first1 == last2 - first2) && std::equal(first1, last1, first2, std::forward<Pred>(pred))
```

<a id="sym-2027454"></a>

## absl::algorithm_internal::EqualImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/algorithm.h, строка 69 · function

```
bool absl::algorithm_internal::EqualImpl(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2,algorithm_internal::EqualTo,std::random_access_iterator_tag,std::random_access_iterator_tag)
```

AST · строки 69–75

```
73 Возвращает (last1 - first1 == last2 - first2) && std::equal(first1, last1, first2)
```

<a id="sym-2027455"></a>

## absl::algorithm_internal::RotateImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/algorithm.h, строка 78 · function

```
It absl::algorithm_internal::RotateImpl(It first,It middle,It last,std::true_type)
```

Возвращает результат std::rotate с аргументами first, middle, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает std::rotate(first, middle, last)
```

<a id="sym-2027456"></a>

## absl::algorithm_internal::RotateImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/algorithm.h, строка 83 · function

```
It absl::algorithm_internal::RotateImpl(It first,It middle,It last,std::false_type)
```

AST · строки 83–86

```
84 Вызывает std::rotate(first, middle, last)
85 Возвращает std::next(first, std::distance(middle, last))
```

<a id="sym-2027457"></a>

## absl::equal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/algorithm.h, строка 104 · function

```
bool absl::equal(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2,Pred && pred)
```

AST с фрагментами · строки 104–110

```
106 Возвращает algorithm_internal::EqualImpl( first1, last1, first2, last2, std::forward<Pred>(pred), typename std::iterator_traits<InputIter1>::iterator_category{}, typename std::iterator_traits<InputIter2>::iterator_category{})
```

<a id="sym-2027458"></a>

## absl::equal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/algorithm.h, строка 115 · function

```
bool absl::equal(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2)
```

Возвращает результат absl::equal с аргументами first1, last1, first2, last2, algorithm_internal::EqualTo{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–119

```
117 Возвращает absl::equal(first1, last1, first2, last2, algorithm_internal::EqualTo{})
```

<a id="sym-2027459"></a>

## absl::linear_search

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/algorithm.h, строка 131 · function

```
bool absl::linear_search(InputIterator first,InputIterator last,const EqualityComparable & value)
```

AST · строки 131–134

```
133 Возвращает std::find(first, last, value) != last
```

<a id="sym-2027460"></a>

## absl::rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/algorithm.h, строка 148 · function

```
ForwardIterator absl::rotate(ForwardIterator first,ForwardIterator middle,ForwardIterator last)
```

AST · строки 148–154

```
150 Возвращает algorithm_internal::RotateImpl( first, middle, last, std::is_same<decltype(std::rotate(first, middle, last)), ForwardIterator>())
```

<a id="sym-2027461"></a>

## absl::container_algorithm_internal::c_begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 100 · function

```
ContainerIter<C> absl::container_algorithm_internal::c_begin(C & c)
```

Возвращает результат begin с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает begin(c)
```

<a id="sym-2027462"></a>

## absl::container_algorithm_internal::c_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 103 · function

```
ContainerIter<C> absl::container_algorithm_internal::c_end(C & c)
```

Возвращает результат end с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает end(c)
```

<a id="sym-2027463"></a>

## absl::container_algorithm_internal::c_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 119 · function

```
decltype(c.size ()) absl::container_algorithm_internal::c_size(C & c)
```

Возвращает результат c.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–121

```
120 Возвращает c.size()
```

<a id="sym-2027464"></a>

## absl::container_algorithm_internal::c_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 124 · function

```
std::size_t absl::container_algorithm_internal::c_size(T (&)[N])
```

AST · строки 124–126

```
125 Возвращает N
```

<a id="sym-2027465"></a>

## absl::c_linear_search

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 141 · function

```
bool absl::c_linear_search(const C & c,EqualityComparable && value)
```

AST · строки 141–145

```
142 Возвращает linear_search(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<EqualityComparable>(value))
```

<a id="sym-2027466"></a>

## absl::c_distance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 156 · function

```
container_algorithm_internal::ContainerDifferenceType<const C> absl::c_distance(const C & c)
```

AST · строки 156–160

```
158 Возвращает std::distance(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2027467"></a>

## absl::c_all_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 171 · function

```
bool absl::c_all_of(const C & c,Pred && pred)
```

AST · строки 171–175

```
172 Возвращает std::all_of(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2027468"></a>

## absl::c_any_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 182 · function

```
bool absl::c_any_of(const C & c,Pred && pred)
```

AST · строки 182–186

```
183 Возвращает std::any_of(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2027469"></a>

## absl::c_none_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 193 · function

```
bool absl::c_none_of(const C & c,Pred && pred)
```

AST · строки 193–197

```
194 Возвращает std::none_of(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2027470"></a>

## absl::c_for_each

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 204 · function

```
decay_t<Function> absl::c_for_each(C && c,Function && f)
```

AST · строки 204–208

```
205 Возвращает std::for_each(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Function>(f))
```

<a id="sym-2027471"></a>

## absl::c_find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 215 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_find(C & c,T && value)
```

AST · строки 215–219

```
216 Возвращает std::find(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<T>(value))
```

<a id="sym-2027472"></a>

## absl::c_find_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 226 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_find_if(C & c,Pred && pred)
```

AST · строки 226–230

```
227 Возвращает std::find_if(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2027473"></a>

## absl::c_find_if_not

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 237 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_find_if_not(C & c,Pred && pred)
```

AST · строки 237–242

```
239 Возвращает std::find_if_not(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2027474"></a>

## absl::c_find_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 249 · function

```
container_algorithm_internal::ContainerIter<Sequence1> absl::c_find_end(Sequence1 & sequence,Sequence2 & subsequence)
```

AST · строки 249–255

```
251 Возвращает std::find_end(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(subsequence), container_algorithm_internal::c_end(subsequence))
```

<a id="sym-2027475"></a>

## absl::c_find_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 260 · function

```
container_algorithm_internal::ContainerIter<Sequence1> absl::c_find_end(Sequence1 & sequence,Sequence2 & subsequence,BinaryPredicate && pred)
```

AST · строки 260–267

```
262 Возвращает std::find_end(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(subsequence), container_algorithm_internal::c_end(subsequence), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2027476"></a>

## absl::c_find_first_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 275 · function

```
container_algorithm_internal::ContainerIter<C1> absl::c_find_first_of(C1 & container,C2 & options)
```

AST · строки 275–281

```
277 Возвращает std::find_first_of(container_algorithm_internal::c_begin(container), container_algorithm_internal::c_end(container), container_algorithm_internal::c_begin(options), container_algorithm_internal::c_end(options))
```

<a id="sym-2027477"></a>

## absl::c_find_first_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 286 · function

```
container_algorithm_internal::ContainerIter<C1> absl::c_find_first_of(C1 & container,C2 & options,BinaryPredicate && pred)
```

AST · строки 286–293

```
288 Возвращает std::find_first_of(container_algorithm_internal::c_begin(container), container_algorithm_internal::c_end(container), container_algorithm_internal::c_begin(options), container_algorithm_internal::c_end(options), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2027478"></a>

## absl::c_adjacent_find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 300 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_adjacent_find(Sequence & sequence)
```

AST · строки 300–304

```
302 Возвращает std::adjacent_find(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027479"></a>

## absl::c_adjacent_find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 309 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_adjacent_find(Sequence & sequence,BinaryPredicate && pred)
```

AST · строки 309–314

```
311 Возвращает std::adjacent_find(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2027480"></a>

## absl::c_count

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 321 · function

```
container_algorithm_internal::ContainerDifferenceType<const C> absl::c_count(const C & c,T && value)
```

AST · строки 321–326

```
323 Возвращает std::count(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<T>(value))
```

<a id="sym-2027481"></a>

## absl::c_count_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 333 · function

```
container_algorithm_internal::ContainerDifferenceType<const C> absl::c_count_if(const C & c,Pred && pred)
```

AST · строки 333–338

```
335 Возвращает std::count_if(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2027482"></a>

## absl::c_mismatch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 347 · function

```
container_algorithm_internal::ContainerIterPairType<C1,C2> absl::c_mismatch(C1 & c1,C2 & c2)
```

AST · строки 347–362

```
348 Объявляет — auto first1 = container_algorithm_internal::c_begin(c1);
349 Объявляет — auto last1 = container_algorithm_internal::c_end(c1);
350 Объявляет — auto first2 = container_algorithm_internal::c_begin(c2);
351 Объявляет — auto last2 = container_algorithm_internal::c_end(c2);
353 Цикл — for (; first1 != last1 && first2 != last2; ++first1, (void)++first2)
356   Если (!(*first1 == *first2))
357     Выходит из ближайшего цикла или switch — break;
361 Возвращает std::make_pair(first1, first2)
```

<a id="sym-2027483"></a>

## absl::c_mismatch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 369 · function

```
container_algorithm_internal::ContainerIterPairType<C1,C2> absl::c_mismatch(C1 & c1,C2 & c2,BinaryPredicate pred)
```

AST · строки 369–382

```
370 Объявляет — auto first1 = container_algorithm_internal::c_begin(c1);
371 Объявляет — auto last1 = container_algorithm_internal::c_end(c1);
372 Объявляет — auto first2 = container_algorithm_internal::c_begin(c2);
373 Объявляет — auto last2 = container_algorithm_internal::c_end(c2);
375 Цикл — for (; first1 != last1 && first2 != last2; ++first1, (void)++first2)
376   Если (!pred(*first1, *first2))
377     Выходит из ближайшего цикла или switch — break;
381 Возвращает std::make_pair(first1, first2)
```

<a id="sym-2027484"></a>

## absl::c_equal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 402 · function

```
bool absl::c_equal(const C1 & c1,const C2 & c2)
```

AST · строки 402–408

```
403 Возвращает ((container_algorithm_internal::c_size(c1) == container_algorithm_internal::c_size(c2)) && std::equal(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2)))
```

<a id="sym-2027485"></a>

## absl::c_equal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 413 · function

```
bool absl::c_equal(const C1 & c1,const C2 & c2,BinaryPredicate && pred)
```

AST · строки 413–420

```
414 Возвращает ((container_algorithm_internal::c_size(c1) == container_algorithm_internal::c_size(c2)) && std::equal(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), std::forward<BinaryPredicate>(pred)))
```

<a id="sym-2027486"></a>

## absl::c_is_permutation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 427 · function

```
bool absl::c_is_permutation(const C1 & c1,const C2 & c2)
```

AST · строки 427–432

```
428 Объявляет — using std::begin;
429 Объявляет — using std::end;
430 Возвращает c1.size() == c2.size() && std::is_permutation(begin(c1), end(c1), begin(c2))
```

<a id="sym-2027487"></a>

## absl::c_is_permutation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 437 · function

```
bool absl::c_is_permutation(const C1 & c1,const C2 & c2,BinaryPredicate && pred)
```

AST · строки 437–443

```
438 Объявляет — using std::begin;
439 Объявляет — using std::end;
440 Возвращает c1.size() == c2.size() && std::is_permutation(begin(c1), end(c1), begin(c2), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2027488"></a>

## absl::c_search

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 450 · function

```
container_algorithm_internal::ContainerIter<Sequence1> absl::c_search(Sequence1 & sequence,Sequence2 & subsequence)
```

AST · строки 450–456

```
452 Возвращает std::search(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(subsequence), container_algorithm_internal::c_end(subsequence))
```

<a id="sym-2027489"></a>

## absl::c_search

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 461 · function

```
container_algorithm_internal::ContainerIter<Sequence1> absl::c_search(Sequence1 & sequence,Sequence2 & subsequence,BinaryPredicate && pred)
```

AST · строки 461–468

```
463 Возвращает std::search(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(subsequence), container_algorithm_internal::c_end(subsequence), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2027490"></a>

## absl::c_search_n

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 475 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_search_n(Sequence & sequence,Size count,T && value)
```

AST · строки 475–480

```
477 Возвращает std::search_n(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), count, std::forward<T>(value))
```

<a id="sym-2027491"></a>

## absl::c_search_n

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 486 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_search_n(Sequence & sequence,Size count,T && value,BinaryPredicate && pred)
```

AST · строки 486–492

```
488 Возвращает std::search_n(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), count, std::forward<T>(value), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2027492"></a>

## absl::c_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 503 · function

```
OutputIterator absl::c_copy(const InputSequence & input,OutputIterator output)
```

AST · строки 503–506

```
504 Возвращает std::copy(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output)
```

<a id="sym-2027493"></a>

## absl::c_copy_n

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 513 · function

```
OutputIterator absl::c_copy_n(const C & input,Size n,OutputIterator output)
```

AST · строки 513–515

```
514 Возвращает std::copy_n(container_algorithm_internal::c_begin(input), n, output)
```

<a id="sym-2027494"></a>

## absl::c_copy_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 522 · function

```
OutputIterator absl::c_copy_if(const InputSequence & input,OutputIterator output,Pred && pred)
```

AST · строки 522–527

```
524 Возвращает std::copy_if(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output, std::forward<Pred>(pred))
```

<a id="sym-2027495"></a>

## absl::c_copy_backward

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 534 · function

```
BidirectionalIterator absl::c_copy_backward(const C & src,BidirectionalIterator dest)
```

AST · строки 534–538

```
536 Возвращает std::copy_backward(container_algorithm_internal::c_begin(src), container_algorithm_internal::c_end(src), dest)
```

<a id="sym-2027496"></a>

## absl::c_move

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 545 · function

```
OutputIterator absl::c_move(C && src,OutputIterator dest)
```

AST · строки 545–548

```
546 Возвращает std::move(container_algorithm_internal::c_begin(src), container_algorithm_internal::c_end(src), dest)
```

<a id="sym-2027497"></a>

## absl::c_move_backward

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 555 · function

```
BidirectionalIterator absl::c_move_backward(C && src,BidirectionalIterator dest)
```

AST · строки 555–558

```
556 Возвращает std::move_backward(container_algorithm_internal::c_begin(src), container_algorithm_internal::c_end(src), dest)
```

<a id="sym-2027498"></a>

## absl::c_swap_ranges

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 566 · function

```
container_algorithm_internal::ContainerIter<C2> absl::c_swap_ranges(C1 & c1,C2 & c2)
```

AST · строки 566–577

```
567 Объявляет — auto first1 = container_algorithm_internal::c_begin(c1);
568 Объявляет — auto last1 = container_algorithm_internal::c_end(c1);
569 Объявляет — auto first2 = container_algorithm_internal::c_begin(c2);
570 Объявляет — auto last2 = container_algorithm_internal::c_end(c2);
572 Объявляет — using std::swap;
573 Цикл — for (; first1 != last1 && first2 != last2; ++first1, (void)++first2)
574   Вызывает swap(*first1, *first2)
576 Возвращает first2
```

<a id="sym-2027499"></a>

## absl::c_transform

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 586 · function

```
OutputIterator absl::c_transform(const InputSequence & input,OutputIterator output,UnaryOp && unary_op)
```

AST · строки 586–591

```
588 Возвращает std::transform(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output, std::forward<UnaryOp>(unary_op))
```

<a id="sym-2027500"></a>

## absl::c_transform

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 598 · function

```
OutputIterator absl::c_transform(const InputSequence1 & input1,const InputSequence2 & input2,OutputIterator output,BinaryOp && binary_op)
```

AST · строки 598–611

```
601 Объявляет — auto first1 = container_algorithm_internal::c_begin(input1);
602 Объявляет — auto last1 = container_algorithm_internal::c_end(input1);
603 Объявляет — auto first2 = container_algorithm_internal::c_begin(input2);
604 Объявляет — auto last2 = container_algorithm_internal::c_end(input2);
605 Цикл — for (; first1 != last1 && first2 != last2; ++first1, (void)++first2, ++output)
607   Записывает в *output значение binary_op(*first1, *first2)
610 Возвращает output
```

<a id="sym-2027501"></a>

## absl::c_replace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 619 · function

```
void absl::c_replace(Sequence & sequence,const T & old_value,const T & new_value)
```

AST · строки 619–623

```
620 Вызывает std::replace(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), old_value, new_value)
```

<a id="sym-2027502"></a>

## absl::c_replace_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 631 · function

```
void absl::c_replace_if(C & c,Pred && pred,T && new_value)
```

AST · строки 631–635

```
632 Вызывает std::replace_if(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred), std::forward<T>(new_value))
```

<a id="sym-2027503"></a>

## absl::c_replace_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 643 · function

```
OutputIterator absl::c_replace_copy(const C & c,OutputIterator result,T && old_value,T && new_value)
```

AST · строки 643–649

```
645 Возвращает std::replace_copy(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, std::forward<T>(old_value), std::forward<T>(new_value))
```

<a id="sym-2027504"></a>

## absl::c_replace_copy_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 657 · function

```
OutputIterator absl::c_replace_copy_if(const C & c,OutputIterator result,Pred && pred,T && new_value)
```

AST · строки 657–663

```
659 Возвращает std::replace_copy_if(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, std::forward<Pred>(pred), std::forward<T>(new_value))
```

<a id="sym-2027505"></a>

## absl::c_fill

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 670 · function

```
void absl::c_fill(C & c,T && value)
```

AST · строки 670–673

```
671 Вызывает std::fill(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<T>(value))
```

<a id="sym-2027506"></a>

## absl::c_fill_n

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 680 · function

```
void absl::c_fill_n(C & c,Size n,T && value)
```

AST · строки 680–683

```
681 Вызывает std::fill_n(container_algorithm_internal::c_begin(c), n, std::forward<T>(value))
```

<a id="sym-2027507"></a>

## absl::c_generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 690 · function

```
void absl::c_generate(C & c,Generator && gen)
```

AST · строки 690–694

```
691 Вызывает std::generate(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Generator>(gen))
```

<a id="sym-2027508"></a>

## absl::c_generate_n

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 702 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_generate_n(C & c,Size n,Generator && gen)
```

AST · строки 702–706

```
704 Возвращает std::generate_n(container_algorithm_internal::c_begin(c), n, std::forward<Generator>(gen))
```

<a id="sym-2027509"></a>

## absl::c_remove_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 719 · function

```
OutputIterator absl::c_remove_copy(const C & c,OutputIterator result,T && value)
```

AST · строки 719–723

```
720 Возвращает std::remove_copy(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, std::forward<T>(value))
```

<a id="sym-2027510"></a>

## absl::c_remove_copy_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 731 · function

```
OutputIterator absl::c_remove_copy_if(const C & c,OutputIterator result,Pred && pred)
```

AST · строки 731–736

```
733 Возвращает std::remove_copy_if(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, std::forward<Pred>(pred))
```

<a id="sym-2027511"></a>

## absl::c_unique_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 744 · function

```
OutputIterator absl::c_unique_copy(const C & c,OutputIterator result)
```

AST · строки 744–747

```
745 Возвращает std::unique_copy(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result)
```

<a id="sym-2027512"></a>

## absl::c_unique_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 752 · function

```
OutputIterator absl::c_unique_copy(const C & c,OutputIterator result,BinaryPredicate && pred)
```

AST · строки 752–757

```
754 Возвращает std::unique_copy(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, std::forward<BinaryPredicate>(pred))
```

<a id="sym-2027513"></a>

## absl::c_reverse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 764 · function

```
void absl::c_reverse(Sequence & sequence)
```

AST · строки 764–767

```
765 Вызывает std::reverse(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027514"></a>

## absl::c_reverse_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 774 · function

```
OutputIterator absl::c_reverse_copy(const C & sequence,OutputIterator result)
```

AST · строки 774–778

```
775 Возвращает std::reverse_copy(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), result)
```

<a id="sym-2027515"></a>

## absl::c_rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 787 · function

```
Iterator absl::c_rotate(C & sequence,Iterator middle)
```

AST · строки 787–790

```
788 Возвращает absl::rotate(container_algorithm_internal::c_begin(sequence), middle, container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027516"></a>

## absl::c_rotate_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 798 · function

```
OutputIterator absl::c_rotate_copy(const C & sequence,container_algorithm_internal::ContainerIter<const C> middle,OutputIterator result)
```

AST · строки 798–805

```
802 Возвращает std::rotate_copy(container_algorithm_internal::c_begin(sequence), middle, container_algorithm_internal::c_end(sequence), result)
```

<a id="sym-2027517"></a>

## absl::c_shuffle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 813 · function

```
void absl::c_shuffle(RandomAccessContainer & c,UniformRandomBitGenerator && gen)
```

AST · строки 813–817

```
814 Вызывает std::shuffle(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<UniformRandomBitGenerator>(gen))
```

<a id="sym-2027518"></a>

## absl::c_is_partitioned

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 829 · function

```
bool absl::c_is_partitioned(const C & c,Pred && pred)
```

AST · строки 829–833

```
830 Возвращает std::is_partitioned(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2027519"></a>

## absl::c_partition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 842 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_partition(C & c,Pred && pred)
```

AST · строки 842–846

```
843 Возвращает std::partition(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2027520"></a>

## absl::c_stable_partition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 856 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_stable_partition(C & c,Pred && pred)
```

AST · строки 856–861

```
858 Возвращает std::stable_partition(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2027521"></a>

## absl::c_partition_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 871 · function

```
std::pair<OutputIterator1,OutputIterator2> absl::c_partition_copy(const C & c,OutputIterator1 out_true,OutputIterator2 out_false,Pred && pred)
```

AST · строки 871–877

```
874 Возвращает std::partition_copy(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), out_true, out_false, std::forward<Pred>(pred))
```

<a id="sym-2027522"></a>

## absl::c_partition_point

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 885 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_partition_point(C & c,Pred && pred)
```

AST · строки 885–890

```
887 Возвращает std::partition_point(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2027523"></a>

## absl::c_sort

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 901 · function

```
void absl::c_sort(C & c)
```

AST · строки 901–904

```
902 Вызывает std::sort(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2027524"></a>

## absl::c_sort

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 909 · function

```
void absl::c_sort(C & c,LessThan && comp)
```

AST · строки 909–913

```
910 Вызывает std::sort(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2027525"></a>

## absl::c_stable_sort

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 921 · function

```
void absl::c_stable_sort(C & c)
```

AST · строки 921–924

```
922 Вызывает std::stable_sort(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2027526"></a>

## absl::c_stable_sort

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 929 · function

```
void absl::c_stable_sort(C & c,LessThan && comp)
```

AST · строки 929–933

```
930 Вызывает std::stable_sort(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2027527"></a>

## absl::c_is_sorted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 940 · function

```
bool absl::c_is_sorted(const C & c)
```

AST · строки 940–943

```
941 Возвращает std::is_sorted(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2027528"></a>

## absl::c_is_sorted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 948 · function

```
bool absl::c_is_sorted(const C & c,LessThan && comp)
```

AST · строки 948–952

```
949 Возвращает std::is_sorted(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2027529"></a>

## absl::c_partial_sort

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 960 · function

```
void absl::c_partial_sort(RandomAccessContainer & sequence,container_algorithm_internal::ContainerIter<RandomAccessContainer> middle)
```

AST · строки 960–965

```
963 Вызывает std::partial_sort(container_algorithm_internal::c_begin(sequence), middle, container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027530"></a>

## absl::c_partial_sort

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 970 · function

```
void absl::c_partial_sort(RandomAccessContainer & sequence,container_algorithm_internal::ContainerIter<RandomAccessContainer> middle,LessThan && comp)
```

AST · строки 970–977

```
974 Вызывает std::partial_sort(container_algorithm_internal::c_begin(sequence), middle, container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2027531"></a>

## absl::c_partial_sort_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 988 · function

```
container_algorithm_internal::ContainerIter<RandomAccessContainer> absl::c_partial_sort_copy(const C & sequence,RandomAccessContainer & result)
```

AST · строки 988–993

```
989 Возвращает std::partial_sort_copy(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(result), container_algorithm_internal::c_end(result))
```

<a id="sym-2027532"></a>

## absl::c_partial_sort_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 999 · function

```
container_algorithm_internal::ContainerIter<RandomAccessContainer> absl::c_partial_sort_copy(const C & sequence,RandomAccessContainer & result,LessThan && comp)
```

AST · строки 999–1006

```
1001 Возвращает std::partial_sort_copy(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(result), container_algorithm_internal::c_end(result), std::forward<LessThan>(comp))
```

<a id="sym-2027533"></a>

## absl::c_is_sorted_until

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1014 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_is_sorted_until(C & c)
```

AST · строки 1014–1017

```
1015 Возвращает std::is_sorted_until(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2027534"></a>

## absl::c_is_sorted_until

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1022 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_is_sorted_until(C & c,LessThan && comp)
```

AST · строки 1022–1027

```
1024 Возвращает std::is_sorted_until(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2027535"></a>

## absl::c_nth_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1037 · function

```
void absl::c_nth_element(RandomAccessContainer & sequence,container_algorithm_internal::ContainerIter<RandomAccessContainer> nth)
```

AST · строки 1037–1042

```
1040 Вызывает std::nth_element(container_algorithm_internal::c_begin(sequence), nth, container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027536"></a>

## absl::c_nth_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1047 · function

```
void absl::c_nth_element(RandomAccessContainer & sequence,container_algorithm_internal::ContainerIter<RandomAccessContainer> nth,LessThan && comp)
```

AST · строки 1047–1054

```
1051 Вызывает std::nth_element(container_algorithm_internal::c_begin(sequence), nth, container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2027537"></a>

## absl::c_lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1066 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_lower_bound(Sequence & sequence,T && value)
```

AST · строки 1066–1071

```
1068 Возвращает std::lower_bound(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(value))
```

<a id="sym-2027538"></a>

## absl::c_lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1076 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_lower_bound(Sequence & sequence,T && value,LessThan && comp)
```

AST · строки 1076–1081

```
1078 Возвращает std::lower_bound(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(value), std::forward<LessThan>(comp))
```

<a id="sym-2027539"></a>

## absl::c_upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1089 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_upper_bound(Sequence & sequence,T && value)
```

AST · строки 1089–1094

```
1091 Возвращает std::upper_bound(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(value))
```

<a id="sym-2027540"></a>

## absl::c_upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1099 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_upper_bound(Sequence & sequence,T && value,LessThan && comp)
```

AST · строки 1099–1104

```
1101 Возвращает std::upper_bound(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(value), std::forward<LessThan>(comp))
```

<a id="sym-2027541"></a>

## absl::c_equal_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1113 · function

```
container_algorithm_internal::ContainerIterPairType<Sequence,Sequence> absl::c_equal_range(Sequence & sequence,T && value)
```

AST · строки 1113–1117

```
1114 Возвращает std::equal_range(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(value))
```

<a id="sym-2027542"></a>

## absl::c_equal_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1123 · function

```
container_algorithm_internal::ContainerIterPairType<Sequence,Sequence> absl::c_equal_range(Sequence & sequence,T && value,LessThan && comp)
```

AST · строки 1123–1127

```
1124 Возвращает std::equal_range(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(value), std::forward<LessThan>(comp))
```

<a id="sym-2027543"></a>

## absl::c_binary_search

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1135 · function

```
bool absl::c_binary_search(Sequence && sequence,T && value)
```

AST · строки 1135–1139

```
1136 Возвращает std::binary_search(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(value))
```

<a id="sym-2027544"></a>

## absl::c_binary_search

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1144 · function

```
bool absl::c_binary_search(Sequence && sequence,T && value,LessThan && comp)
```

AST · строки 1144–1149

```
1145 Возвращает std::binary_search(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(value), std::forward<LessThan>(comp))
```

<a id="sym-2027545"></a>

## absl::c_merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1160 · function

```
OutputIterator absl::c_merge(const C1 & c1,const C2 & c2,OutputIterator result)
```

AST · строки 1160–1165

```
1161 Возвращает std::merge(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), result)
```

<a id="sym-2027546"></a>

## absl::c_merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1170 · function

```
OutputIterator absl::c_merge(const C1 & c1,const C2 & c2,OutputIterator result,LessThan && comp)
```

AST · строки 1170–1177

```
1172 Возвращает std::merge(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), result, std::forward<LessThan>(comp))
```

<a id="sym-2027547"></a>

## absl::c_inplace_merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1184 · function

```
void absl::c_inplace_merge(C & c,container_algorithm_internal::ContainerIter<C> middle)
```

AST · строки 1184–1188

```
1186 Вызывает std::inplace_merge(container_algorithm_internal::c_begin(c), middle, container_algorithm_internal::c_end(c))
```

<a id="sym-2027548"></a>

## absl::c_inplace_merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1193 · function

```
void absl::c_inplace_merge(C & c,container_algorithm_internal::ContainerIter<C> middle,LessThan && comp)
```

AST · строки 1193–1199

```
1196 Вызывает std::inplace_merge(container_algorithm_internal::c_begin(c), middle, container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2027549"></a>

## absl::c_includes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1207 · function

```
bool absl::c_includes(const C1 & c1,const C2 & c2)
```

AST · строки 1207–1212

```
1208 Возвращает std::includes(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2))
```

<a id="sym-2027550"></a>

## absl::c_includes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1217 · function

```
bool absl::c_includes(const C1 & c1,const C2 & c2,LessThan && comp)
```

AST · строки 1217–1223

```
1218 Возвращает std::includes(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), std::forward<LessThan>(comp))
```

<a id="sym-2027551"></a>

## absl::c_set_union

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1237 · function

```
OutputIterator absl::c_set_union(const C1 & c1,const C2 & c2,OutputIterator output)
```

AST · строки 1237–1242

```
1238 Возвращает std::set_union(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output)
```

<a id="sym-2027552"></a>

## absl::c_set_union

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1253 · function

```
OutputIterator absl::c_set_union(const C1 & c1,const C2 & c2,OutputIterator output,LessThan && comp)
```

AST · строки 1253–1260

```
1255 Возвращает std::set_union(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output, std::forward<LessThan>(comp))
```

<a id="sym-2027553"></a>

## absl::c_set_intersection

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1273 · function

```
OutputIterator absl::c_set_intersection(const C1 & c1,const C2 & c2,OutputIterator output)
```

AST · строки 1273–1284

```
1278 Вызывает assert(absl::c_is_sorted(c1))
1279 Вызывает assert(absl::c_is_sorted(c2))
1280 Возвращает std::set_intersection(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output)
```

<a id="sym-2027554"></a>

## absl::c_set_intersection

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1295 · function

```
OutputIterator absl::c_set_intersection(const C1 & c1,const C2 & c2,OutputIterator output,LessThan && comp)
```

AST · строки 1295–1307

```
1300 Вызывает assert(absl::c_is_sorted(c1, comp))
1301 Вызывает assert(absl::c_is_sorted(c2, comp))
1302 Возвращает std::set_intersection(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output, std::forward<LessThan>(comp))
```

<a id="sym-2027555"></a>

## absl::c_set_difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1321 · function

```
OutputIterator absl::c_set_difference(const C1 & c1,const C2 & c2,OutputIterator output)
```

AST · строки 1321–1327

```
1323 Возвращает std::set_difference(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output)
```

<a id="sym-2027556"></a>

## absl::c_set_difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1338 · function

```
OutputIterator absl::c_set_difference(const C1 & c1,const C2 & c2,OutputIterator output,LessThan && comp)
```

AST · строки 1338–1345

```
1340 Возвращает std::set_difference(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output, std::forward<LessThan>(comp))
```

<a id="sym-2027557"></a>

## absl::c_set_symmetric_difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1359 · function

```
OutputIterator absl::c_set_symmetric_difference(const C1 & c1,const C2 & c2,OutputIterator output)
```

AST · строки 1359–1366

```
1361 Возвращает std::set_symmetric_difference( container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output)
```

<a id="sym-2027558"></a>

## absl::c_set_symmetric_difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1377 · function

```
OutputIterator absl::c_set_symmetric_difference(const C1 & c1,const C2 & c2,OutputIterator output,LessThan && comp)
```

AST · строки 1377–1386

```
1380 Возвращает std::set_symmetric_difference( container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output, std::forward<LessThan>(comp))
```

<a id="sym-2027559"></a>

## absl::c_push_heap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1397 · function

```
void absl::c_push_heap(RandomAccessContainer & sequence)
```

AST · строки 1397–1400

```
1398 Вызывает std::push_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027560"></a>

## absl::c_push_heap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1405 · function

```
void absl::c_push_heap(RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1405–1409

```
1406 Вызывает std::push_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2027561"></a>

## absl::c_pop_heap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1416 · function

```
void absl::c_pop_heap(RandomAccessContainer & sequence)
```

AST · строки 1416–1419

```
1417 Вызывает std::pop_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027562"></a>

## absl::c_pop_heap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1424 · function

```
void absl::c_pop_heap(RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1424–1428

```
1425 Вызывает std::pop_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2027563"></a>

## absl::c_make_heap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1435 · function

```
void absl::c_make_heap(RandomAccessContainer & sequence)
```

AST · строки 1435–1438

```
1436 Вызывает std::make_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027564"></a>

## absl::c_make_heap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1443 · function

```
void absl::c_make_heap(RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1443–1447

```
1444 Вызывает std::make_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2027565"></a>

## absl::c_sort_heap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1454 · function

```
void absl::c_sort_heap(RandomAccessContainer & sequence)
```

AST · строки 1454–1457

```
1455 Вызывает std::sort_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027566"></a>

## absl::c_sort_heap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1462 · function

```
void absl::c_sort_heap(RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1462–1466

```
1463 Вызывает std::sort_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2027567"></a>

## absl::c_is_heap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1473 · function

```
bool absl::c_is_heap(const RandomAccessContainer & sequence)
```

AST · строки 1473–1476

```
1474 Возвращает std::is_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027568"></a>

## absl::c_is_heap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1481 · function

```
bool absl::c_is_heap(const RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1481–1485

```
1482 Возвращает std::is_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2027569"></a>

## absl::c_is_heap_until

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1493 · function

```
container_algorithm_internal::ContainerIter<RandomAccessContainer> absl::c_is_heap_until(RandomAccessContainer & sequence)
```

AST · строки 1493–1496

```
1494 Возвращает std::is_heap_until(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027570"></a>

## absl::c_is_heap_until

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1502 · function

```
container_algorithm_internal::ContainerIter<RandomAccessContainer> absl::c_is_heap_until(RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1502–1506

```
1503 Возвращает std::is_heap_until(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2027571"></a>

## absl::c_min_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1518 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_min_element(Sequence & sequence)
```

AST · строки 1518–1522

```
1520 Возвращает std::min_element(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027572"></a>

## absl::c_min_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1527 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_min_element(Sequence & sequence,LessThan && comp)
```

AST · строки 1527–1532

```
1529 Возвращает std::min_element(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2027573"></a>

## absl::c_max_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1540 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_max_element(Sequence & sequence)
```

AST · строки 1540–1544

```
1542 Возвращает std::max_element(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2027574"></a>

## absl::c_max_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1549 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_max_element(Sequence & sequence,LessThan && comp)
```

AST · строки 1549–1554

```
1551 Возвращает std::max_element(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2027575"></a>

## absl::c_minmax_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1564 · function

```
container_algorithm_internal::ContainerIterPairType<C,C> absl::c_minmax_element(C & c)
```

AST · строки 1564–1567

```
1565 Возвращает std::minmax_element(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2027576"></a>

## absl::c_minmax_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1573 · function

```
container_algorithm_internal::ContainerIterPairType<C,C> absl::c_minmax_element(C & c,LessThan && comp)
```

AST · строки 1573–1577

```
1574 Возвращает std::minmax_element(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2027577"></a>

## absl::c_lexicographical_compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1591 · function

```
bool absl::c_lexicographical_compare(Sequence1 && sequence1,Sequence2 && sequence2)
```

AST · строки 1591–1597

```
1592 Возвращает std::lexicographical_compare( container_algorithm_internal::c_begin(sequence1), container_algorithm_internal::c_end(sequence1), container_algorithm_internal::c_begin(sequence2), container_algorithm_internal::c_end(sequence2))
```

<a id="sym-2027578"></a>

## absl::c_lexicographical_compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1602 · function

```
bool absl::c_lexicographical_compare(Sequence1 && sequence1,Sequence2 && sequence2,LessThan && comp)
```

AST · строки 1602–1610

```
1604 Возвращает std::lexicographical_compare( container_algorithm_internal::c_begin(sequence1), container_algorithm_internal::c_end(sequence1), container_algorithm_internal::c_begin(sequence2), container_algorithm_internal::c_end(sequence2), std::forward<LessThan>(comp))
```

<a id="sym-2027579"></a>

## absl::c_next_permutation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1618 · function

```
bool absl::c_next_permutation(C & c)
```

AST · строки 1618–1621

```
1619 Возвращает std::next_permutation(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2027580"></a>

## absl::c_next_permutation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1626 · function

```
bool absl::c_next_permutation(C & c,LessThan && comp)
```

AST · строки 1626–1630

```
1627 Возвращает std::next_permutation(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2027581"></a>

## absl::c_prev_permutation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1638 · function

```
bool absl::c_prev_permutation(C & c)
```

AST · строки 1638–1641

```
1639 Возвращает std::prev_permutation(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2027582"></a>

## absl::c_prev_permutation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1646 · function

```
bool absl::c_prev_permutation(C & c,LessThan && comp)
```

AST · строки 1646–1650

```
1647 Возвращает std::prev_permutation(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2027583"></a>

## absl::c_iota

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1662 · function

```
void absl::c_iota(Sequence & sequence,T && value)
```

AST · строки 1662–1666

```
1663 Вызывает std::iota(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(value))
```

<a id="sym-2027584"></a>

## absl::c_accumulate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1677 · function

```
decay_t<T> absl::c_accumulate(const Sequence & sequence,T && init)
```

AST · строки 1677–1681

```
1678 Возвращает std::accumulate(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(init))
```

<a id="sym-2027585"></a>

## absl::c_accumulate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1686 · function

```
decay_t<T> absl::c_accumulate(const Sequence & sequence,T && init,BinaryOp && binary_op)
```

AST · строки 1686–1692

```
1688 Возвращает std::accumulate(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(init), std::forward<BinaryOp>(binary_op))
```

<a id="sym-2027586"></a>

## absl::c_inner_product

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1703 · function

```
decay_t<T> absl::c_inner_product(const Sequence1 & factors1,const Sequence2 & factors2,T && sum)
```

AST · строки 1703–1709

```
1705 Возвращает std::inner_product(container_algorithm_internal::c_begin(factors1), container_algorithm_internal::c_end(factors1), container_algorithm_internal::c_begin(factors2), std::forward<T>(sum))
```

<a id="sym-2027587"></a>

## absl::c_inner_product

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1716 · function

```
decay_t<T> absl::c_inner_product(const Sequence1 & factors1,const Sequence2 & factors2,T && sum,BinaryOp1 && op1,BinaryOp2 && op2)
```

AST · строки 1716–1723

```
1718 Возвращает std::inner_product(container_algorithm_internal::c_begin(factors1), container_algorithm_internal::c_end(factors1), container_algorithm_internal::c_begin(factors2), std::forward<T>(sum), std::forward<BinaryOp1>(op1), std::forward<BinaryOp2>(op2))
```

<a id="sym-2027588"></a>

## absl::c_adjacent_difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1731 · function

```
OutputIt absl::c_adjacent_difference(const InputSequence & input,OutputIt output_first)
```

AST · строки 1731–1736

```
1733 Возвращает std::adjacent_difference(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output_first)
```

<a id="sym-2027589"></a>

## absl::c_adjacent_difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1741 · function

```
OutputIt absl::c_adjacent_difference(const InputSequence & input,OutputIt output_first,BinaryOp && op)
```

AST · строки 1741–1746

```
1743 Возвращает std::adjacent_difference(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output_first, std::forward<BinaryOp>(op))
```

<a id="sym-2027590"></a>

## absl::c_partial_sum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1755 · function

```
OutputIt absl::c_partial_sum(const InputSequence & input,OutputIt output_first)
```

AST · строки 1755–1759

```
1756 Возвращает std::partial_sum(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output_first)
```

<a id="sym-2027591"></a>

## absl::c_partial_sum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/algorithm/container.h, строка 1764 · function

```
OutputIt absl::c_partial_sum(const InputSequence & input,OutputIt output_first,BinaryOp && op)
```

AST · строки 1764–1769

```
1766 Возвращает std::partial_sum(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output_first, std::forward<BinaryOp>(op))
```

<a id="sym-2027592"></a>

## absl::base_internal::ControlWord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 49 · prototype

```
std::atomic<uint32_t> * absl::base_internal::ControlWord(absl::once_flag * flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027593"></a>

## absl::call_once

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 77 · prototype

```
void absl::call_once(absl::once_flag & flag,Callable && fn,Args &&...args)
```

[Разбор связанной реализации](symbols-2028.md#sym-2027603)

Комментарий исходника

```
call_once()

For all invocations using a given `once_flag`, invokes a given `fn` exactly
once across all threads. The first call to `call_once()` with a particular
`once_flag` argument (that does not throw an exception) will run the
specified function with the provided `args`; other calls with the same
`once_flag` argument will not run the function, but will wait
for the provided function to finish running (if it is still running).

This mechanism provides a safe, simple, and fast mechanism for one-time
initialization in a multi-threaded process.

Example:

class MyInitClass {
public:
...
mutable absl::once_flag once_;

MyInitClass* init() const {
absl::call_once(once_, &MyInitClass::Init, this);
return ptr_;
}
```

<a id="sym-2027594"></a>

## absl::once_flag::once_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 87 · function

```
absl::once_flag::once_flag()
```

AST · строки 87–87

```
87 Инициализирует — : control_(0)
87 Пустое тело функции.
```

<a id="sym-2027595"></a>

## absl::once_flag::once_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 88 · prototype

```
absl::once_flag::once_flag(const once_flag &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027596"></a>

## absl::once_flag::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 89 · prototype

```
once_flag & absl::once_flag::operator =(const once_flag &)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027597"></a>

## absl::base_internal::LowLevelCallOnce

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 106 · prototype

```
void absl::base_internal::LowLevelCallOnce(absl::once_flag * flag,Callable && fn,Args &&...args)
```

[Разбор связанной реализации](symbols-2028.md#sym-2027602)

Комментарий исходника

```
Like call_once, but uses KERNEL_ONLY scheduling. Intended to be used to
initialize entities used by the scheduler implementation.
```

<a id="sym-2027598"></a>

## absl::base_internal::SchedulingHelper::SchedulingHelper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 112 · function

```
absl::base_internal::SchedulingHelper::SchedulingHelper(base_internal::SchedulingMode mode)
```

AST · строки 112–116

```
112 Инициализирует — : mode_(mode)
113 Если (mode_ == base_internal::SCHEDULE_KERNEL_ONLY)
114   Записывает в guard_result_ значение base_internal::SchedulingGuard::DisableRescheduling()
```

<a id="sym-2027599"></a>

## absl::base_internal::SchedulingHelper::~SchedulingHelper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 118 · function

```
absl::base_internal::SchedulingHelper::~SchedulingHelper()
```

AST · строки 118–122

```
119 Если (mode_ == base_internal::SCHEDULE_KERNEL_ONLY)
120   Вызывает base_internal::SchedulingGuard::EnableRescheduling(guard_result_)
```

<a id="sym-2027600"></a>

## absl::base_internal::CallOnceImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 147 · function

```
ABSL_ATTRIBUTE_NOINLINE void absl::base_internal::CallOnceImpl(std::atomic<uint32_t> * control,base_internal::SchedulingMode scheduling_mode,Callable && fn,Args &&...args)
```

AST · строки 147–186

```
150 Ветка препроцессора — #ifndef NDEBUG
152   Объявляет — uint32_t old_control = control->load(std::memory_order_relaxed);
153   Если (old_control != kOnceInit && old_control != kOnceRunning && old_control != kOnceWaiter && old_control != kOnceDone)
157     Вызывает ABSL_RAW_LOG(FATAL, "Unexpected value for control word: 0x%lx", static_cast<unsigned long>(old_control))
162 Объявляет — static const base_internal::SpinLockWaitTransition trans[] = { {kOnceInit, kOnceRunning, true}, {kOnceRunning, kOnceWaiter, false}, {kOnceDone, kOnceDone, true}};
168 Объявляет — base_internal::SchedulingHelper maybe_disable_scheduling(scheduling_mode);
173 Объявляет — uint32_t old_control = kOnceInit;
174 Если (control->compare_exchange_strong(old_control, kOnceRunning, std::memory_order_relaxed) || base_internal::SpinLockWait(control, ABSL_ARRAYSIZE(trans), trans, scheduling_mode) == kOnceInit)
178   Вызывает base_internal::invoke(std::forward<Callable>(fn), std::forward<Args>(args)...)
180   Записывает в old_control значение control->exchange(base_internal::kOnceDone, std::memory_order_release)
182   Если (old_control == base_internal::kOnceWaiter)
183     Вызывает base_internal::SpinLockWake(control, true)
```

<a id="sym-2027601"></a>

## absl::base_internal::ControlWord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 188 · function

```
std::atomic<uint32_t> * absl::base_internal::ControlWord(once_flag * flag)
```

Применяет унарный оператор & к flag->control_ и возвращает результат.

AST · строки 188–190

```
189 Возвращает &flag->control_
```

<a id="sym-2027602"></a>

## absl::base_internal::LowLevelCallOnce

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 193 · function

```
void absl::base_internal::LowLevelCallOnce(absl::once_flag * flag,Callable && fn,Args &&...args)
```

AST · строки 193–201

```
194 Объявляет — std::atomic<uint32_t>* once = base_internal::ControlWord(flag);
195 Объявляет — uint32_t s = once->load(std::memory_order_acquire);
196 Если (ABSL_PREDICT_FALSE(s != base_internal::kOnceDone))
197   Вызывает base_internal::CallOnceImpl(once, base_internal::SCHEDULE_KERNEL_ONLY, std::forward<Callable>(fn), std::forward<Args>(args)...)
```

<a id="sym-2027603"></a>

## absl::call_once

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/call_once.h, строка 206 · function

```
void absl::call_once(absl::once_flag & flag,Callable && fn,Args &&...args)
```

AST · строки 206–214

```
207 Объявляет — std::atomic<uint32_t>* once = base_internal::ControlWord(&flag);
208 Объявляет — uint32_t s = once->load(std::memory_order_acquire);
209 Если (ABSL_PREDICT_FALSE(s != base_internal::kOnceDone))
210   Вызывает base_internal::CallOnceImpl( once, base_internal::SCHEDULE_COOPERATIVE_AND_KERNEL, std::forward<Callable>(fn), std::forward<Args>(args)...)
```

<a id="sym-2027604"></a>

## absl::implicit_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/casts.h, строка 93 · function

```
ABSL_NAMESPACE_BEGIN To absl::implicit_cast(typename absl::internal::identity_t<To> to)
```

AST · строки 93–95

```
94 Возвращает to
```

<a id="sym-2027605"></a>

## absl::bit_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/casts.h, строка 163 · function

```
Dest absl::bit_cast(const Source & source)
```

Возвращает результат __builtin_bit_cast с аргументами Dest, source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает __builtin_bit_cast(Dest, source)
```

<a id="sym-2027606"></a>

## AnnotateRWLockCreate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 198 · prototype

```
ABSL_INTERNAL_BEGIN_EXTERN_C void AnnotateRWLockCreate(const char * file,int line,const volatile void * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027607"></a>

## AnnotateRWLockCreateStatic

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 200 · prototype

```
void AnnotateRWLockCreateStatic(const char * file,int line,const volatile void * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027608"></a>

## AnnotateRWLockDestroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 202 · prototype

```
void AnnotateRWLockDestroy(const char * file,int line,const volatile void * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027609"></a>

## AnnotateRWLockAcquired

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 204 · prototype

```
void AnnotateRWLockAcquired(const char * file,int line,const volatile void * lock,long is_w)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027610"></a>

## AnnotateRWLockReleased

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 206 · prototype

```
void AnnotateRWLockReleased(const char * file,int line,const volatile void * lock,long is_w)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027611"></a>

## AnnotateBenignRace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 208 · prototype

```
void AnnotateBenignRace(const char * file,int line,const volatile void * address,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027612"></a>

## AnnotateBenignRaceSized

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 210 · prototype

```
void AnnotateBenignRaceSized(const char * file,int line,const volatile void * address,size_t size,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027613"></a>

## AnnotateThreadName

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 213 · prototype

```
void AnnotateThreadName(const char * file,int line,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027614"></a>

## AnnotateEnableRaceDetection

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 214 · prototype

```
void AnnotateEnableRaceDetection(const char * file,int line,int enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027615"></a>

## AnnotateIgnoreReadsBegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 309 · prototype

```
ABSL_INTERNAL_END_EXTERN_C ABSL_INTERNAL_BEGIN_EXTERN_C void AnnotateIgnoreReadsBegin(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027616"></a>

## AnnotateIgnoreReadsEnd

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 311 · prototype

```
void AnnotateIgnoreReadsEnd(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027617"></a>

## AnnotateIgnoreWritesBegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 365 · prototype

```
ABSL_INTERNAL_END_EXTERN_C ABSL_INTERNAL_BEGIN_EXTERN_C void AnnotateIgnoreWritesBegin(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027618"></a>

## AnnotateIgnoreWritesEnd

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 366 · prototype

```
void AnnotateIgnoreWritesEnd(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027619"></a>

## absl::base_internal::AnnotateUnprotectedRead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/dynamic_annotations.h, строка 413 · function

```
T absl::base_internal::AnnotateUnprotectedRead(const volatile T & x)
```

AST · строки 413–418

```
414 Вызывает ABSL_ANNOTATE_IGNORE_READS_BEGIN()
415 Объявляет — T res = x;
416 Вызывает ABSL_ANNOTATE_IGNORE_READS_END()
417 Возвращает res
```

<a id="sym-2027620"></a>

## absl::base_internal::AtomicHook::AtomicHook

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 78 · function

```
absl::base_internal::AtomicHook::AtomicHook()
```

AST · строки 78–78

```
78 Инициализирует — : AtomicHook(DummyFunction)
78 Пустое тело функции.
```

<a id="sym-2027621"></a>

## absl::base_internal::AtomicHook::AtomicHook

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 83 · function

```
absl::base_internal::AtomicHook::AtomicHook(FnPtr default_fn)
```

AST · строки 83–84

```
84 Инициализирует — : hook_(default_fn), default_fn_(default_fn)
84 Пустое тело функции.
```

<a id="sym-2027622"></a>

## absl::base_internal::AtomicHook::AtomicHook

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 86 · function

```
absl::base_internal::AtomicHook::AtomicHook(FnPtr default_fn)
```

AST · строки 86–87

```
87 Инициализирует — : hook_(kUninitialized), default_fn_(default_fn)
87 Пустое тело функции.
```

<a id="sym-2027623"></a>

## absl::base_internal::AtomicHook::AtomicHook

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 95 · function

```
absl::base_internal::AtomicHook::AtomicHook(FnPtr default_fn)
```

AST · строки 95–98

```
96 Инициализирует — : /* hook_(deliberately omitted), */ default_fn_(default_fn)
97 Операция — static_assert(kUninitialized == 0, "here we rely on zero-initialization");
```

<a id="sym-2027624"></a>

## absl::base_internal::AtomicHook::Store

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 107 · function

```
void absl::base_internal::AtomicHook::Store(FnPtr fn)
```

AST · строки 107–111

```
108 Объявляет — bool success = DoStore(fn);
109 Вызывает static_cast<void>(success)
110 Вызывает assert(success)
```

<a id="sym-2027625"></a>

## absl::base_internal::AtomicHook::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 116 · function

```
ReturnType absl::base_internal::AtomicHook::operator ()(CallArgs &&...args) const
```

AST · строки 116–118

```
117 Возвращает DoLoad()(std::forward<CallArgs>(args)...)
```

<a id="sym-2027626"></a>

## absl::base_internal::AtomicHook::Load

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 129 · function

```
FnPtr absl::base_internal::AtomicHook::Load() const
```

AST · строки 129–132

```
130 Объявляет — FnPtr ptr = DoLoad();
131 Возвращает (ptr == DummyFunction) ? nullptr : ptr
```

<a id="sym-2027627"></a>

## absl::base_internal::AtomicHook::DummyFunction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 135 · function

```
ReturnType absl::base_internal::AtomicHook::DummyFunction(Args...)
```

Возвращает результат ReturnType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает ReturnType()
```

<a id="sym-2027628"></a>

## absl::base_internal::AtomicHook::DoLoad

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 148 · function

```
FnPtr absl::base_internal::AtomicHook::DoLoad() const
```

Возвращает результат hook_.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает hook_.load(std::memory_order_acquire)
```

<a id="sym-2027629"></a>

## absl::base_internal::AtomicHook::DoStore

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 152 · function

```
bool absl::base_internal::AtomicHook::DoStore(FnPtr fn)
```

AST · строки 152–159

```
153 Вызывает assert(fn)
154 Объявляет — FnPtr expected = default_fn_;
155 Объявляет — const bool store_succeeded = hook_.compare_exchange_strong( expected, fn, std::memory_order_acq_rel, std::memory_order_acquire);
157 Объявляет — const bool same_value_already_stored = (expected == fn);
158 Возвращает store_succeeded || same_value_already_stored
```

<a id="sym-2027630"></a>

## absl::base_internal::AtomicHook::DoLoad

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 169 · function

```
FnPtr absl::base_internal::AtomicHook::DoLoad() const
```

AST · строки 169–175

```
170 Объявляет — const intptr_t value = hook_.load(std::memory_order_acquire);
171 Если (value == kUninitialized)
172   Возвращает default_fn_
174 Возвращает reinterpret_cast<FnPtr>(value)
```

<a id="sym-2027631"></a>

## absl::base_internal::AtomicHook::DoStore

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook.h, строка 177 · function

```
bool absl::base_internal::AtomicHook::DoStore(FnPtr fn)
```

AST · строки 177–185

```
178 Вызывает assert(fn)
179 Объявляет — const auto value = reinterpret_cast<intptr_t>(fn);
180 Объявляет — intptr_t expected = kUninitialized;
181 Объявляет — const bool store_succeeded = hook_.compare_exchange_strong( expected, value, std::memory_order_acq_rel, std::memory_order_acquire);
183 Объявляет — const bool same_value_already_stored = (expected == value);
184 Возвращает store_succeeded || same_value_already_stored
```

<a id="sym-2027632"></a>

## absl::atomic_hook_internal::DefaultFunc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook_test_helper.h, строка 27 · prototype

```
void absl::atomic_hook_internal::DefaultFunc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027633"></a>

## absl::atomic_hook_internal::RegisterFunc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/atomic_hook_test_helper.h, строка 28 · prototype

```
void absl::atomic_hook_internal::RegisterFunc(VoidF func)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027634"></a>

## absl::base_internal::CycleClock::Now

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/cycleclock.h, строка 68 · prototype

```
int64_t absl::base_internal::CycleClock::Now()
```

[Разбор связанной реализации](symbols-2028.md#sym-2027642)

Комментарий исходника

```
CycleClock::Now()

Returns the value of a cycle counter that counts at a rate that is
approximately constant.
```

<a id="sym-2027635"></a>

## absl::base_internal::CycleClock::Frequency

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/cycleclock.h, строка 74 · prototype

```
double absl::base_internal::CycleClock::Frequency()
```

[Разбор связанной реализации](symbols-2028.md#sym-2027643)

Комментарий исходника

```
CycleClock::Frequency()

Returns the amount by which `CycleClock::Now()` increases per second. Note
that this value may not necessarily match the core CPU clock frequency.
```

<a id="sym-2027636"></a>

## absl::base_internal::CycleClock::LoadCycleClockSource

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/cycleclock.h, строка 78 · prototype

```
CycleClockSourceFunc absl::base_internal::CycleClock::LoadCycleClockSource()
```

[Разбор связанной реализации](symbols-2028.md#sym-2027641)

<a id="sym-2027637"></a>

## absl::base_internal::CycleClock::CycleClock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/cycleclock.h, строка 86 · prototype

```
absl::base_internal::CycleClock::CycleClock()
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027638"></a>

## absl::base_internal::CycleClock::CycleClock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/cycleclock.h, строка 87 · prototype

```
absl::base_internal::CycleClock::CycleClock(const CycleClock &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027639"></a>

## absl::base_internal::CycleClock::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/cycleclock.h, строка 88 · prototype

```
CycleClock & absl::base_internal::CycleClock::operator =(const CycleClock &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027640"></a>

## absl::base_internal::CycleClockSource::Register

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/cycleclock.h, строка 102 · prototype

```
void absl::base_internal::CycleClockSource::Register(CycleClockSourceFunc source)
```

Комментарий исходника

```
CycleClockSource::Register()

Register a function that provides an alternate source for the unscaled CPU
cycle count value. The source function must be async signal safe, must not
call CycleClock::Now(), and must have a frequency that matches that of the
unscaled clock used by CycleClock. A nullptr value resets CycleClock to use
the default source.
```

<a id="sym-2027641"></a>

## absl::base_internal::CycleClock::LoadCycleClockSource

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/cycleclock.h, строка 107 · function

```
CycleClockSourceFunc absl::base_internal::CycleClock::LoadCycleClockSource()
```

AST · строки 107–121

```
108 Ветка препроцессора — #if !defined(__x86_64__)
111   Если (cycle_clock_source_.load(std::memory_order_relaxed) == nullptr)
112     Возвращает nullptr
120 Возвращает cycle_clock_source_.load(std::memory_order_acquire)
```

<a id="sym-2027642"></a>

## absl::base_internal::CycleClock::Now

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/cycleclock.h, строка 125 · function

```
int64_t absl::base_internal::CycleClock::Now()
```

AST · строки 125–131

```
126 Объявляет — auto fn = LoadCycleClockSource();
127 Если (fn == nullptr)
128   Возвращает base_internal::UnscaledCycleClock::Now() >> kShift
130 Возвращает fn() >> kShift
```

<a id="sym-2027643"></a>

## absl::base_internal::CycleClock::Frequency

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/cycleclock.h, строка 134 · function

```
double absl::base_internal::CycleClock::Frequency()
```

AST · строки 134–136

```
135 Возвращает kFrequencyScale * base_internal::UnscaledCycleClock::Frequency()
```

<a id="sym-2027644"></a>

## __mmap2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/direct_mmap.h, строка 55 · prototype

```
void * __mmap2(void *,size_t,int,int,int,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027645"></a>

## absl::base_internal::DirectMmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/direct_mmap.h, строка 74 · function

```
void * absl::base_internal::DirectMmap(void * start,size_t length,int prot,int flags,int fd,off64_t offset)
```

AST · строки 74–134

```
76 Ветка препроцессора — #if defined(__i386__) || defined(__ARM_ARCH_3__) || defined(__ARM_EABI__) || \
85   Объявляет — static int pagesize = 0;
86   Если (pagesize == 0)
87     Ветка препроцессора — #if defined(__wasm__) || defined(__asmjs__)
88       Записывает в pagesize значение getpagesize()
89       Ветка препроцессора — #else
90         Записывает в pagesize значение sysconf(_SC_PAGESIZE)
93   Если (offset < 0 || offset % pagesize != 0)
94     Записывает в errno значение EINVAL
95     Возвращает MAP_FAILED
97   Ветка препроцессора — #ifdef __BIONIC__
100     Возвращает __mmap2(start, length, prot, flags, fd, static_cast<size_t>(offset / pagesize))
102     Ветка препроцессора — #else
103       Возвращает reinterpret_cast<void*>( syscall(SYS_mmap2, start, length, prot, flags, fd, static_cast<off_t>(offset / pagesize)))
107   Ветка препроцессора — #elif defined(__s390x__)
109     Объявляет — unsigned long buf[6] = {reinterpret_cast<unsigned long>(start), // NOLINT static_cast<unsigned long>(length), // NOLINT static_cast<unsigned long>(prot), // NOLINT static_cast<unsigned long>(flags), // NOLINT static_cast<unsigned long>(fd), // NOLINT static_cast<unsigned long>(offset)};
115     Возвращает reinterpret_cast<void*>(syscall(SYS_mmap, buf))
116     Ветка препроцессора — #elif defined(__x86_64__)
123       Операция — #define MMAP_SYSCALL_ARG(x) ((uint64_t)(uintptr_t)(x))
124       Возвращает reinterpret_cast<void*>( syscall(SYS_mmap, MMAP_SYSCALL_ARG(start), MMAP_SYSCALL_ARG(length), MMAP_SYSCALL_ARG(prot), MMAP_SYSCALL_ARG(flags), MMAP_SYSCALL_ARG(fd), static_cast<uint64_t>(offset)))
128       Операция — #undef MMAP_SYSCALL_ARG
129       Ветка препроцессора — #else // Remaining 64-bit aritectures.
130         Операция — static_assert(sizeof(unsigned long) == 8, "Platform is not 64-bit");
131         Возвращает reinterpret_cast<void*>( syscall(SYS_mmap, start, length, prot, flags, fd, offset))
```

<a id="sym-2027646"></a>

## absl::base_internal::DirectMunmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/direct_mmap.h, строка 136 · function

```
int absl::base_internal::DirectMunmap(void * start,size_t length)
```

AST · строки 136–138

```
137 Возвращает static_cast<int>(syscall(SYS_munmap, start, length))
```

<a id="sym-2027647"></a>

## absl::base_internal::DirectMmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/direct_mmap.h, строка 153 · function

```
void * absl::base_internal::DirectMmap(void * start,size_t length,int prot,int flags,int fd,off_t offset)
```

Возвращает результат mmap с аргументами start, length, prot, flags, fd, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает mmap(start, length, prot, flags, fd, offset)
```

<a id="sym-2027648"></a>

## absl::base_internal::DirectMunmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/direct_mmap.h, строка 158 · function

```
int absl::base_internal::DirectMunmap(void * start,size_t length)
```

Возвращает результат munmap с аргументами start, length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает munmap(start, length)
```

<a id="sym-2027649"></a>

## absl::gbswap_64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 30 · function

```
ABSL_NAMESPACE_BEGIN uint64_t absl::gbswap_64(uint64_t host_int)
```

AST · строки 30–45

```
31 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_bswap64) || defined(__GNUC__)
32   Возвращает __builtin_bswap64(host_int)
33   Ветка препроцессора — #elif defined(_MSC_VER)
34     Возвращает _byteswap_uint64(host_int)
35     Ветка препроцессора — #else
36       Возвращает (((host_int & uint64_t{0xFF}) << 56) | ((host_int & uint64_t{0xFF00}) << 40) | ((host_int & uint64_t{0xFF0000}) << 24) | ((host_int & uint64_t{0xFF000000}) << 8) | ((host_int & uint64_t{0xFF00000000}) >> 8) | ((host_int & uint64_t{0xFF0000000000}) >> 24) | ((host_int & uint64_t{0xFF000000000000}) >> 40) | ((host_int & uint64_t{0xFF00000000000000}) >> 56))
```

<a id="sym-2027650"></a>

## absl::gbswap_32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 47 · function

```
uint32_t absl::gbswap_32(uint32_t host_int)
```

AST · строки 47–58

```
48 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_bswap32) || defined(__GNUC__)
49   Возвращает __builtin_bswap32(host_int)
50   Ветка препроцессора — #elif defined(_MSC_VER)
51     Возвращает _byteswap_ulong(host_int)
52     Ветка препроцессора — #else
53       Возвращает (((host_int & uint32_t{0xFF}) << 24) | ((host_int & uint32_t{0xFF00}) << 8) | ((host_int & uint32_t{0xFF0000}) >> 8) | ((host_int & uint32_t{0xFF000000}) >> 24))
```

<a id="sym-2027651"></a>

## absl::gbswap_16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 60 · function

```
uint16_t absl::gbswap_16(uint16_t host_int)
```

AST · строки 60–69

```
61 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_bswap16) || defined(__GNUC__)
62   Возвращает __builtin_bswap16(host_int)
63   Ветка препроцессора — #elif defined(_MSC_VER)
64     Возвращает _byteswap_ushort(host_int)
65     Ветка препроцессора — #else
66       Возвращает (((host_int & uint16_t{0xFF}) << 8) | ((host_int & uint16_t{0xFF00}) >> 8))
```

<a id="sym-2027652"></a>

## absl::ghtons

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 75 · function

```
uint16_t absl::ghtons(uint16_t x)
```

Возвращает результат gbswap_16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает gbswap_16(x)
```

<a id="sym-2027653"></a>

## absl::ghtonl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 76 · function

```
uint32_t absl::ghtonl(uint32_t x)
```

Возвращает результат gbswap_32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает gbswap_32(x)
```

<a id="sym-2027654"></a>

## absl::ghtonll

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 77 · function

```
uint64_t absl::ghtonll(uint64_t x)
```

Возвращает результат gbswap_64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает gbswap_64(x)
```

<a id="sym-2027655"></a>

## absl::ghtons

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 84 · function

```
uint16_t absl::ghtons(uint16_t x)
```

AST · строки 84–84

```
84 Возвращает x
```

<a id="sym-2027656"></a>

## absl::ghtonl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 85 · function

```
uint32_t absl::ghtonl(uint32_t x)
```

AST · строки 85–85

```
85 Возвращает x
```

<a id="sym-2027657"></a>

## absl::ghtonll

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 86 · function

```
uint64_t absl::ghtonll(uint64_t x)
```

AST · строки 86–86

```
86 Возвращает x
```

<a id="sym-2027658"></a>

## absl::gntohs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 94 · function

```
uint16_t absl::gntohs(uint16_t x)
```

Возвращает результат ghtons с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает ghtons(x)
```

<a id="sym-2027659"></a>

## absl::gntohl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 95 · function

```
uint32_t absl::gntohl(uint32_t x)
```

Возвращает результат ghtonl с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает ghtonl(x)
```

<a id="sym-2027660"></a>

## absl::gntohll

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 96 · function

```
uint64_t absl::gntohll(uint64_t x)
```

Возвращает результат ghtonll с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает ghtonll(x)
```

<a id="sym-2027661"></a>

## absl::little_endian::FromHost16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 106 · function

```
uint16_t absl::little_endian::FromHost16(uint16_t x)
```

AST · строки 106–106

```
106 Возвращает x
```

<a id="sym-2027662"></a>

## absl::little_endian::ToHost16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 107 · function

```
uint16_t absl::little_endian::ToHost16(uint16_t x)
```

AST · строки 107–107

```
107 Возвращает x
```

<a id="sym-2027663"></a>

## absl::little_endian::FromHost32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 109 · function

```
uint32_t absl::little_endian::FromHost32(uint32_t x)
```

AST · строки 109–109

```
109 Возвращает x
```

<a id="sym-2027664"></a>

## absl::little_endian::ToHost32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 110 · function

```
uint32_t absl::little_endian::ToHost32(uint32_t x)
```

AST · строки 110–110

```
110 Возвращает x
```

<a id="sym-2027665"></a>

## absl::little_endian::FromHost64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 112 · function

```
uint64_t absl::little_endian::FromHost64(uint64_t x)
```

AST · строки 112–112

```
112 Возвращает x
```

<a id="sym-2027666"></a>

## absl::little_endian::ToHost64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 113 · function

```
uint64_t absl::little_endian::ToHost64(uint64_t x)
```

AST · строки 113–113

```
113 Возвращает x
```

<a id="sym-2027667"></a>

## absl::little_endian::IsLittleEndian

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 115 · function

```
bool absl::little_endian::IsLittleEndian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-2027668"></a>

## absl::little_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 132 · function

```
uint8_t absl::little_endian::FromHost(uint8_t x)
```

AST · строки 132–132

```
132 Возвращает x
```

<a id="sym-2027669"></a>

## absl::little_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 133 · function

```
uint16_t absl::little_endian::FromHost(uint16_t x)
```

Возвращает результат FromHost16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает FromHost16(x)
```

<a id="sym-2027670"></a>

## absl::little_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 134 · function

```
uint32_t absl::little_endian::FromHost(uint32_t x)
```

Возвращает результат FromHost32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает FromHost32(x)
```

<a id="sym-2027671"></a>

## absl::little_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 135 · function

```
uint64_t absl::little_endian::FromHost(uint64_t x)
```

Возвращает результат FromHost64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает FromHost64(x)
```

<a id="sym-2027672"></a>

## absl::little_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 136 · function

```
uint8_t absl::little_endian::ToHost(uint8_t x)
```

AST · строки 136–136

```
136 Возвращает x
```

<a id="sym-2027673"></a>

## absl::little_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 137 · function

```
uint16_t absl::little_endian::ToHost(uint16_t x)
```

Возвращает результат ToHost16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает ToHost16(x)
```

<a id="sym-2027674"></a>

## absl::little_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 138 · function

```
uint32_t absl::little_endian::ToHost(uint32_t x)
```

Возвращает результат ToHost32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает ToHost32(x)
```

<a id="sym-2027675"></a>

## absl::little_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 139 · function

```
uint64_t absl::little_endian::ToHost(uint64_t x)
```

Возвращает результат ToHost64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает ToHost64(x)
```

<a id="sym-2027676"></a>

## absl::little_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 141 · function

```
int8_t absl::little_endian::FromHost(int8_t x)
```

AST · строки 141–141

```
141 Возвращает x
```

<a id="sym-2027677"></a>

## absl::little_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 142 · function

```
int16_t absl::little_endian::FromHost(int16_t x)
```

AST · строки 142–144

```
143 Возвращает bit_cast<int16_t>(FromHost16(bit_cast<uint16_t>(x)))
```

<a id="sym-2027678"></a>

## absl::little_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 145 · function

```
int32_t absl::little_endian::FromHost(int32_t x)
```

AST · строки 145–147

```
146 Возвращает bit_cast<int32_t>(FromHost32(bit_cast<uint32_t>(x)))
```

<a id="sym-2027679"></a>

## absl::little_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 148 · function

```
int64_t absl::little_endian::FromHost(int64_t x)
```

AST · строки 148–150

```
149 Возвращает bit_cast<int64_t>(FromHost64(bit_cast<uint64_t>(x)))
```

<a id="sym-2027680"></a>

## absl::little_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 151 · function

```
int8_t absl::little_endian::ToHost(int8_t x)
```

AST · строки 151–151

```
151 Возвращает x
```

<a id="sym-2027681"></a>

## absl::little_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 152 · function

```
int16_t absl::little_endian::ToHost(int16_t x)
```

AST · строки 152–154

```
153 Возвращает bit_cast<int16_t>(ToHost16(bit_cast<uint16_t>(x)))
```

<a id="sym-2027682"></a>

## absl::little_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 155 · function

```
int32_t absl::little_endian::ToHost(int32_t x)
```

AST · строки 155–157

```
156 Возвращает bit_cast<int32_t>(ToHost32(bit_cast<uint32_t>(x)))
```

<a id="sym-2027683"></a>

## absl::little_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 158 · function

```
int64_t absl::little_endian::ToHost(int64_t x)
```

AST · строки 158–160

```
159 Возвращает bit_cast<int64_t>(ToHost64(bit_cast<uint64_t>(x)))
```

<a id="sym-2027684"></a>

## absl::little_endian::Load16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 163 · function

```
uint16_t absl::little_endian::Load16(const void * p)
```

AST · строки 163–165

```
164 Возвращает ToHost16(ABSL_INTERNAL_UNALIGNED_LOAD16(p))
```

<a id="sym-2027685"></a>

## absl::little_endian::Store16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 167 · function

```
void absl::little_endian::Store16(void * p,uint16_t v)
```

AST · строки 167–169

```
168 Вызывает ABSL_INTERNAL_UNALIGNED_STORE16(p, FromHost16(v))
```

<a id="sym-2027686"></a>

## absl::little_endian::Load32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 171 · function

```
uint32_t absl::little_endian::Load32(const void * p)
```

AST · строки 171–173

```
172 Возвращает ToHost32(ABSL_INTERNAL_UNALIGNED_LOAD32(p))
```

<a id="sym-2027687"></a>

## absl::little_endian::Store32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 175 · function

```
void absl::little_endian::Store32(void * p,uint32_t v)
```

AST · строки 175–177

```
176 Вызывает ABSL_INTERNAL_UNALIGNED_STORE32(p, FromHost32(v))
```

<a id="sym-2027688"></a>

## absl::little_endian::Load64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 179 · function

```
uint64_t absl::little_endian::Load64(const void * p)
```

AST · строки 179–181

```
180 Возвращает ToHost64(ABSL_INTERNAL_UNALIGNED_LOAD64(p))
```

<a id="sym-2027689"></a>

## absl::little_endian::Store64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 183 · function

```
void absl::little_endian::Store64(void * p,uint64_t v)
```

AST · строки 183–185

```
184 Вызывает ABSL_INTERNAL_UNALIGNED_STORE64(p, FromHost64(v))
```

<a id="sym-2027690"></a>

## absl::big_endian::FromHost16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 196 · function

```
uint16_t absl::big_endian::FromHost16(uint16_t x)
```

Возвращает результат gbswap_16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает gbswap_16(x)
```

<a id="sym-2027691"></a>

## absl::big_endian::ToHost16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 197 · function

```
uint16_t absl::big_endian::ToHost16(uint16_t x)
```

Возвращает результат gbswap_16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает gbswap_16(x)
```

<a id="sym-2027692"></a>

## absl::big_endian::FromHost32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 199 · function

```
uint32_t absl::big_endian::FromHost32(uint32_t x)
```

Возвращает результат gbswap_32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает gbswap_32(x)
```

<a id="sym-2027693"></a>

## absl::big_endian::ToHost32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 200 · function

```
uint32_t absl::big_endian::ToHost32(uint32_t x)
```

Возвращает результат gbswap_32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает gbswap_32(x)
```

<a id="sym-2027694"></a>

## absl::big_endian::FromHost64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 202 · function

```
uint64_t absl::big_endian::FromHost64(uint64_t x)
```

Возвращает результат gbswap_64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает gbswap_64(x)
```

<a id="sym-2027695"></a>

## absl::big_endian::ToHost64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 203 · function

```
uint64_t absl::big_endian::ToHost64(uint64_t x)
```

Возвращает результат gbswap_64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает gbswap_64(x)
```

<a id="sym-2027696"></a>

## absl::big_endian::IsLittleEndian

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 205 · function

```
bool absl::big_endian::IsLittleEndian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 205–205

```
205 Возвращает true
```

<a id="sym-2027697"></a>

## absl::big_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 222 · function

```
uint8_t absl::big_endian::FromHost(uint8_t x)
```

AST · строки 222–222

```
222 Возвращает x
```

<a id="sym-2027698"></a>

## absl::big_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 223 · function

```
uint16_t absl::big_endian::FromHost(uint16_t x)
```

Возвращает результат FromHost16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает FromHost16(x)
```

<a id="sym-2027699"></a>

## absl::big_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 224 · function

```
uint32_t absl::big_endian::FromHost(uint32_t x)
```

Возвращает результат FromHost32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает FromHost32(x)
```

<a id="sym-2027700"></a>

## absl::big_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 225 · function

```
uint64_t absl::big_endian::FromHost(uint64_t x)
```

Возвращает результат FromHost64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает FromHost64(x)
```

<a id="sym-2027701"></a>

## absl::big_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 226 · function

```
uint8_t absl::big_endian::ToHost(uint8_t x)
```

AST · строки 226–226

```
226 Возвращает x
```

<a id="sym-2027702"></a>

## absl::big_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 227 · function

```
uint16_t absl::big_endian::ToHost(uint16_t x)
```

Возвращает результат ToHost16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает ToHost16(x)
```

<a id="sym-2027703"></a>

## absl::big_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 228 · function

```
uint32_t absl::big_endian::ToHost(uint32_t x)
```

Возвращает результат ToHost32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает ToHost32(x)
```

<a id="sym-2027704"></a>

## absl::big_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 229 · function

```
uint64_t absl::big_endian::ToHost(uint64_t x)
```

Возвращает результат ToHost64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает ToHost64(x)
```

<a id="sym-2027705"></a>

## absl::big_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 231 · function

```
int8_t absl::big_endian::FromHost(int8_t x)
```

AST · строки 231–231

```
231 Возвращает x
```

<a id="sym-2027706"></a>

## absl::big_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 232 · function

```
int16_t absl::big_endian::FromHost(int16_t x)
```

AST · строки 232–234

```
233 Возвращает bit_cast<int16_t>(FromHost16(bit_cast<uint16_t>(x)))
```

<a id="sym-2027707"></a>

## absl::big_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 235 · function

```
int32_t absl::big_endian::FromHost(int32_t x)
```

AST · строки 235–237

```
236 Возвращает bit_cast<int32_t>(FromHost32(bit_cast<uint32_t>(x)))
```

<a id="sym-2027708"></a>

## absl::big_endian::FromHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 238 · function

```
int64_t absl::big_endian::FromHost(int64_t x)
```

AST · строки 238–240

```
239 Возвращает bit_cast<int64_t>(FromHost64(bit_cast<uint64_t>(x)))
```

<a id="sym-2027709"></a>

## absl::big_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 241 · function

```
int8_t absl::big_endian::ToHost(int8_t x)
```

AST · строки 241–241

```
241 Возвращает x
```

<a id="sym-2027710"></a>

## absl::big_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 242 · function

```
int16_t absl::big_endian::ToHost(int16_t x)
```

AST · строки 242–244

```
243 Возвращает bit_cast<int16_t>(ToHost16(bit_cast<uint16_t>(x)))
```

<a id="sym-2027711"></a>

## absl::big_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 245 · function

```
int32_t absl::big_endian::ToHost(int32_t x)
```

AST · строки 245–247

```
246 Возвращает bit_cast<int32_t>(ToHost32(bit_cast<uint32_t>(x)))
```

<a id="sym-2027712"></a>

## absl::big_endian::ToHost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 248 · function

```
int64_t absl::big_endian::ToHost(int64_t x)
```

AST · строки 248–250

```
249 Возвращает bit_cast<int64_t>(ToHost64(bit_cast<uint64_t>(x)))
```

<a id="sym-2027713"></a>

## absl::big_endian::Load16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 253 · function

```
uint16_t absl::big_endian::Load16(const void * p)
```

AST · строки 253–255

```
254 Возвращает ToHost16(ABSL_INTERNAL_UNALIGNED_LOAD16(p))
```

<a id="sym-2027714"></a>

## absl::big_endian::Store16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 257 · function

```
void absl::big_endian::Store16(void * p,uint16_t v)
```

AST · строки 257–259

```
258 Вызывает ABSL_INTERNAL_UNALIGNED_STORE16(p, FromHost16(v))
```

<a id="sym-2027715"></a>

## absl::big_endian::Load32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 261 · function

```
uint32_t absl::big_endian::Load32(const void * p)
```

AST · строки 261–263

```
262 Возвращает ToHost32(ABSL_INTERNAL_UNALIGNED_LOAD32(p))
```

<a id="sym-2027716"></a>

## absl::big_endian::Store32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 265 · function

```
void absl::big_endian::Store32(void * p,uint32_t v)
```

AST · строки 265–267

```
266 Вызывает ABSL_INTERNAL_UNALIGNED_STORE32(p, FromHost32(v))
```

<a id="sym-2027717"></a>

## absl::big_endian::Load64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 269 · function

```
uint64_t absl::big_endian::Load64(const void * p)
```

AST · строки 269–271

```
270 Возвращает ToHost64(ABSL_INTERNAL_UNALIGNED_LOAD64(p))
```

<a id="sym-2027718"></a>

## absl::big_endian::Store64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/endian.h, строка 273 · function

```
void absl::big_endian::Store64(void * p,uint64_t v)
```

AST · строки 273–275

```
274 Вызывает ABSL_INTERNAL_UNALIGNED_STORE64(p, FromHost64(v))
```

<a id="sym-2027719"></a>

## absl::base_internal::ErrnoSaver::ErrnoSaver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/errno_saver.h, строка 31 · function

```
absl::base_internal::ErrnoSaver::ErrnoSaver()
```

AST · строки 31–31

```
31 Инициализирует — : saved_errno_(errno)
31 Пустое тело функции.
```

<a id="sym-2027720"></a>

## absl::base_internal::ErrnoSaver::~ErrnoSaver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/errno_saver.h, строка 32 · function

```
absl::base_internal::ErrnoSaver::~ErrnoSaver()
```

Выполняет присваивание errno из saved_errno_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в errno значение saved_errno_
```

<a id="sym-2027721"></a>

## absl::base_internal::ErrnoSaver::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/errno_saver.h, строка 33 · function

```
int absl::base_internal::ErrnoSaver::operator ()() const
```

AST · строки 33–33

```
33 Возвращает saved_errno_
```

<a id="sym-2027722"></a>

## testing::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 46 · function

```
TypeSpec testing::operator |(TypeSpec a,TypeSpec b)
```

AST · строки 46–49

```
47 Операция — using T = absl::underlying_type_t<TypeSpec>;
48 Возвращает static_cast<TypeSpec>(static_cast<T>(a) | static_cast<T>(b))
```

<a id="sym-2027723"></a>

## testing::operator &

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 51 · function

```
TypeSpec testing::operator &(TypeSpec a,TypeSpec b)
```

AST · строки 51–54

```
52 Операция — using T = absl::underlying_type_t<TypeSpec>;
53 Возвращает static_cast<TypeSpec>(static_cast<T>(a) & static_cast<T>(b))
```

<a id="sym-2027724"></a>

## testing::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 56 · function

```
AllocSpec testing::operator |(AllocSpec a,AllocSpec b)
```

AST · строки 56–59

```
57 Операция — using T = absl::underlying_type_t<AllocSpec>;
58 Возвращает static_cast<AllocSpec>(static_cast<T>(a) | static_cast<T>(b))
```

<a id="sym-2027725"></a>

## testing::operator &

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 61 · function

```
AllocSpec testing::operator &(AllocSpec a,AllocSpec b)
```

AST · строки 61–64

```
62 Операция — using T = absl::underlying_type_t<AllocSpec>;
63 Возвращает static_cast<AllocSpec>(static_cast<T>(a) & static_cast<T>(b))
```

<a id="sym-2027726"></a>

## testing::exceptions_internal::GetSpecString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 68 · prototype

```
std::string testing::exceptions_internal::GetSpecString(TypeSpec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027727"></a>

## testing::exceptions_internal::GetSpecString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 69 · prototype

```
std::string testing::exceptions_internal::GetSpecString(AllocSpec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027728"></a>

## testing::exceptions_internal::TestException::TestException

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 78 · function

```
testing::exceptions_internal::TestException::TestException(absl::string_view msg)
```

AST · строки 78–78

```
78 Инициализирует — : msg_(msg)
78 Пустое тело функции.
```

<a id="sym-2027729"></a>

## testing::exceptions_internal::TestException::~TestException

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 79 · function

```
testing::exceptions_internal::TestException::~TestException()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-2027730"></a>

## testing::exceptions_internal::TestException::what

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 80 · function

```
const char * testing::exceptions_internal::TestException::what() const
```

Возвращает результат msg_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает msg_.c_str()
```

<a id="sym-2027731"></a>

## testing::exceptions_internal::TestBadAllocException::TestBadAllocException

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 93 · function

```
testing::exceptions_internal::TestBadAllocException::TestBadAllocException(absl::string_view msg)
```

AST · строки 93–93

```
93 Инициализирует — : TestException(msg)
93 Пустое тело функции.
```

<a id="sym-2027732"></a>

## testing::exceptions_internal::SetCountdown

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 101 · function

```
void testing::exceptions_internal::SetCountdown(int i=0)
```

Выполняет присваивание countdown из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в countdown значение i
```

<a id="sym-2027733"></a>

## testing::exceptions_internal::UnsetCountdown

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 103 · function

```
void testing::exceptions_internal::UnsetCountdown()
```

Передаёт управление SetCountdown с аргументами -1. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает SetCountdown(-1)
```

<a id="sym-2027734"></a>

## testing::exceptions_internal::MaybeThrow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 105 · prototype

```
void testing::exceptions_internal::MaybeThrow(absl::string_view msg,bool throw_bad_alloc=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027735"></a>

## testing::exceptions_internal::FailureMessage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 107 · prototype

```
testing::AssertionResult testing::exceptions_internal::FailureMessage(const TestException & e,int countdown)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027736"></a>

## testing::exceptions_internal::ConstructorTracker::ConstructorTracker

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 120 · function

```
testing::exceptions_internal::ConstructorTracker::ConstructorTracker(int count)
```

AST · строки 120–123

```
120 Инициализирует — : countdown_(count)
121 Вызывает assert(current_tracker_instance_ == nullptr)
122 Записывает в current_tracker_instance_ значение this
```

<a id="sym-2027737"></a>

## testing::exceptions_internal::ConstructorTracker::~ConstructorTracker

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 125 · function

```
testing::exceptions_internal::ConstructorTracker::~ConstructorTracker()
```

AST · строки 125–137

```
126 Вызывает assert(current_tracker_instance_ == this)
127 Записывает в current_tracker_instance_ значение nullptr
129 Перебор — for (auto& it : address_map_)
130   Объявляет — void* address = it.first;
131   Объявляет — TrackedAddress& tracked_address = it.second;
132   Если (tracked_address.is_alive)
133     Операция — ADD_FAILURE() << ErrorMessage(address, tracked_address.description, countdown_, "Object was not destroyed.")
```

<a id="sym-2027738"></a>

## testing::exceptions_internal::ConstructorTracker::ObjectConstructed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 139 · function

```
void testing::exceptions_internal::ConstructorTracker::ObjectConstructed(void * address,std::string description)
```

AST · строки 139–152

```
140 Если (!CurrentlyTracking())
140   Завершает вызов без значения
142 Объявляет — TrackedAddress& tracked_address = current_tracker_instance_->address_map_[address];
144 Если (tracked_address.is_alive)
145   Операция — ADD_FAILURE() << ErrorMessage( address, tracked_address.description, current_tracker_instance_->countdown_, "Object was re-constructed. Current object was constructed by " + description)
151 Записывает в tracked_address значение {true, std::move(description)}
```

<a id="sym-2027739"></a>

## testing::exceptions_internal::ConstructorTracker::ObjectDestructed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 154 · function

```
void testing::exceptions_internal::ConstructorTracker::ObjectDestructed(void * address)
```

AST · строки 154–168

```
155 Если (!CurrentlyTracking())
155   Завершает вызов без значения
157 Объявляет — auto it = current_tracker_instance_->address_map_.find(address);
159 Если (it == current_tracker_instance_->address_map_.end())
159   Завершает вызов без значения
161 Объявляет — TrackedAddress& tracked_address = it->second;
162 Если (!tracked_address.is_alive)
163   Операция — ADD_FAILURE() << ErrorMessage(address, tracked_address.description, current_tracker_instance_->countdown_, "Object was re-destroyed.")
167 Записывает в tracked_address.is_alive значение false
```

<a id="sym-2027740"></a>

## testing::exceptions_internal::ConstructorTracker::CurrentlyTracking

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 171 · function

```
bool testing::exceptions_internal::ConstructorTracker::CurrentlyTracking()
```

Результат определяет оператор != для левого операнда current_tracker_instance_ и правого операнда nullptr.

AST · строки 171–173

```
172 Возвращает current_tracker_instance_ != nullptr
```

<a id="sym-2027741"></a>

## testing::exceptions_internal::ConstructorTracker::ErrorMessage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 175 · function

```
std::string testing::exceptions_internal::ConstructorTracker::ErrorMessage(void * address,const std::string & address_description,int countdown,const std::string & error_description)
```

Возвращает результат absl::Substitute с аргументами  "With coundtown at $0:\n" "  $1\n" "  Object originally constructed by $2\n" "  Object address: $3\n", countdown, error_description, address_description, address. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–185

```
179 Возвращает absl::Substitute( "With coundtown at $0:\n" "  $1\n" "  Object originally constructed by $2\n" "  Object address: $3\n", countdown, error_description, address_description, address)
```

<a id="sym-2027742"></a>

## testing::exceptions_internal::TrackedObject::TrackedObject

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 195 · prototype

```
testing::exceptions_internal::TrackedObject::TrackedObject(const TrackedObject &)
```

Явное объявление · строки 195–195

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027743"></a>

## testing::exceptions_internal::TrackedObject::TrackedObject

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 196 · prototype

```
testing::exceptions_internal::TrackedObject::TrackedObject(TrackedObject &&)
```

Явное объявление · строки 196–196

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027744"></a>

## testing::exceptions_internal::TrackedObject::TrackedObject

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 199 · function

```
testing::exceptions_internal::TrackedObject::TrackedObject(std::string description)
```

AST · строки 199–201

```
200 Вызывает ConstructorTracker::ObjectConstructed(this, std::move(description))
```

<a id="sym-2027745"></a>

## testing::exceptions_internal::TrackedObject::~TrackedObject

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 203 · function

```
testing::exceptions_internal::TrackedObject::~TrackedObject()
```

Передаёт управление ConstructorTracker::ObjectDestructed с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает ConstructorTracker::ObjectDestructed(this)
```

<a id="sym-2027746"></a>

## testing::ThrowingBool::ThrowingBool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 215 · function

```
testing::ThrowingBool::ThrowingBool(bool b)
```

AST · строки 215–215

```
215 Инициализирует — : b_(b)
215 Пустое тело функции.
```

<a id="sym-2027747"></a>

## testing::ThrowingBool::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 216 · function

```
testing::ThrowingBool::operator bool() const
```

Границы Ctags · строки 216–219

```
217 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
218 Возвращает b_
```

<a id="sym-2027748"></a>

## testing::ThrowingValue::IsSpecified

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 258 · function

```
bool testing::ThrowingValue::IsSpecified(TypeSpec spec)
```

AST · строки 258–260

```
259 Возвращает static_cast<bool>(Spec & spec)
```

<a id="sym-2027749"></a>

## testing::ThrowingValue::ThrowingValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 266 · function

```
testing::ThrowingValue::ThrowingValue()
```

AST · строки 266–269

```
266 Инициализирует — : TrackedObject(GetInstanceString(kDefaultValue))
267 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
268 Записывает в dummy_ значение kDefaultValue
```

<a id="sym-2027750"></a>

## testing::ThrowingValue::ThrowingValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 271 · function

```
testing::ThrowingValue::ThrowingValue(const ThrowingValue & other)
```

AST · строки 271–278

```
273 Инициализирует — : TrackedObject(GetInstanceString(other.dummy_))
274 Если (!IsSpecified(TypeSpec::kNoThrowCopy))
275   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
277 Записывает в dummy_ значение other.dummy_
```

<a id="sym-2027751"></a>

## testing::ThrowingValue::ThrowingValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 280 · function

```
testing::ThrowingValue::ThrowingValue(ThrowingValue && other)
```

AST · строки 280–287

```
282 Инициализирует — : TrackedObject(GetInstanceString(other.dummy_))
283 Если (!IsSpecified(TypeSpec::kNoThrowMove))
284   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
286 Записывает в dummy_ значение other.dummy_
```

<a id="sym-2027752"></a>

## testing::ThrowingValue::ThrowingValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 289 · function

```
testing::ThrowingValue::ThrowingValue(int i)
```

AST · строки 289–292

```
289 Инициализирует — : TrackedObject(GetInstanceString(i))
290 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
291 Записывает в dummy_ значение i
```

<a id="sym-2027753"></a>

## testing::ThrowingValue::ThrowingValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 294 · function

```
testing::ThrowingValue::ThrowingValue(int i,exceptions_internal::NoThrowTag)
```

AST · строки 294–295

```
295 Инициализирует — : TrackedObject(GetInstanceString(i)), dummy_(i)
295 Пустое тело функции.
```

<a id="sym-2027754"></a>

## testing::ThrowingValue::~ThrowingValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 298 · prototype

```
testing::ThrowingValue::~ThrowingValue()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2027755"></a>

## testing::ThrowingValue::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 300 · function

```
ThrowingValue & testing::ThrowingValue::operator =(const ThrowingValue & other)
```

Границы Ctags · строки 300–308

```
302 Записывает в dummy_ значение kBadValue
303 Если (!IsSpecified(TypeSpec::kNoThrowCopy))
304   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
306 Записывает в dummy_ значение other.dummy_
307 Возвращает *this
```

<a id="sym-2027756"></a>

## testing::ThrowingValue::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 310 · function

```
ThrowingValue & testing::ThrowingValue::operator =(ThrowingValue && other)
```

Границы Ctags · строки 310–318

```
312 Записывает в dummy_ значение kBadValue
313 Если (!IsSpecified(TypeSpec::kNoThrowMove))
314   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
316 Записывает в dummy_ значение other.dummy_
317 Возвращает *this
```

<a id="sym-2027757"></a>

## testing::ThrowingValue::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 321 · function

```
ThrowingValue testing::ThrowingValue::operator +(const ThrowingValue & other) const
```

AST · строки 321–324

```
322 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
323 Возвращает ThrowingValue(dummy_ + other.dummy_, nothrow_ctor)
```

<a id="sym-2027758"></a>

## testing::ThrowingValue::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 326 · function

```
ThrowingValue testing::ThrowingValue::operator +() const
```

AST · строки 326–329

```
327 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
328 Возвращает ThrowingValue(dummy_, nothrow_ctor)
```

<a id="sym-2027759"></a>

## testing::ThrowingValue::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 331 · function

```
ThrowingValue testing::ThrowingValue::operator -(const ThrowingValue & other) const
```

AST · строки 331–334

```
332 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
333 Возвращает ThrowingValue(dummy_ - other.dummy_, nothrow_ctor)
```

<a id="sym-2027760"></a>

## testing::ThrowingValue::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 336 · function

```
ThrowingValue testing::ThrowingValue::operator -() const
```

AST · строки 336–339

```
337 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
338 Возвращает ThrowingValue(-dummy_, nothrow_ctor)
```

<a id="sym-2027761"></a>

## testing::ThrowingValue::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 341 · function

```
ThrowingValue & testing::ThrowingValue::operator ++()
```

Границы Ctags · строки 341–345

```
342 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
343 Операция — ++dummy_
344 Возвращает *this
```

<a id="sym-2027762"></a>

## testing::ThrowingValue::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 347 · function

```
ThrowingValue testing::ThrowingValue::operator ++(int)
```

AST · строки 347–352

```
348 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
349 Объявляет — auto out = ThrowingValue(dummy_, nothrow_ctor);
350 Операция — ++dummy_
351 Возвращает out
```

<a id="sym-2027763"></a>

## testing::ThrowingValue::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 354 · function

```
ThrowingValue & testing::ThrowingValue::operator --()
```

Границы Ctags · строки 354–358

```
355 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
356 Операция — --dummy_
357 Возвращает *this
```

<a id="sym-2027764"></a>

## testing::ThrowingValue::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 360 · function

```
ThrowingValue testing::ThrowingValue::operator --(int)
```

AST · строки 360–365

```
361 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
362 Объявляет — auto out = ThrowingValue(dummy_, nothrow_ctor);
363 Операция — --dummy_
364 Возвращает out
```

<a id="sym-2027765"></a>

## testing::ThrowingValue::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 367 · function

```
ThrowingValue testing::ThrowingValue::operator *(const ThrowingValue & other) const
```

AST · строки 367–370

```
368 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
369 Возвращает ThrowingValue(dummy_ * other.dummy_, nothrow_ctor)
```

<a id="sym-2027766"></a>

## testing::ThrowingValue::operator /

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 372 · function

```
ThrowingValue testing::ThrowingValue::operator /(const ThrowingValue & other) const
```

AST · строки 372–375

```
373 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
374 Возвращает ThrowingValue(dummy_ / other.dummy_, nothrow_ctor)
```

<a id="sym-2027767"></a>

## testing::ThrowingValue::operator %

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 377 · function

```
ThrowingValue testing::ThrowingValue::operator %(const ThrowingValue & other) const
```

AST · строки 377–380

```
378 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
379 Возвращает ThrowingValue(dummy_ % other.dummy_, nothrow_ctor)
```

<a id="sym-2027768"></a>

## testing::ThrowingValue::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 382 · function

```
ThrowingValue testing::ThrowingValue::operator <<(int shift) const
```

AST · строки 382–385

```
383 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
384 Возвращает ThrowingValue(dummy_ << shift, nothrow_ctor)
```

<a id="sym-2027769"></a>

## testing::ThrowingValue::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 387 · function

```
ThrowingValue testing::ThrowingValue::operator >>(int shift) const
```

AST · строки 387–390

```
388 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
389 Возвращает ThrowingValue(dummy_ >> shift, nothrow_ctor)
```

<a id="sym-2027770"></a>

## testing::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 395 · function

```
ThrowingBool testing::operator ==(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 395–399

```
397 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
398 Возвращает a.dummy_ == b.dummy_
```

<a id="sym-2027771"></a>

## testing::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 400 · function

```
ThrowingBool testing::operator !=(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 400–404

```
402 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
403 Возвращает a.dummy_ != b.dummy_
```

<a id="sym-2027772"></a>

## testing::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 405 · function

```
ThrowingBool testing::operator <(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 405–409

```
407 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
408 Возвращает a.dummy_ < b.dummy_
```

<a id="sym-2027773"></a>

## testing::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 410 · function

```
ThrowingBool testing::operator <=(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 410–414

```
412 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
413 Возвращает a.dummy_ <= b.dummy_
```

<a id="sym-2027774"></a>

## testing::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 415 · function

```
ThrowingBool testing::operator >(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 415–419

```
417 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
418 Возвращает a.dummy_ > b.dummy_
```

<a id="sym-2027775"></a>

## testing::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 420 · function

```
ThrowingBool testing::operator >=(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 420–424

```
422 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
423 Возвращает a.dummy_ >= b.dummy_
```

<a id="sym-2027776"></a>

## testing::ThrowingValue::operator !

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 427 · function

```
ThrowingBool testing::ThrowingValue::operator !() const
```

AST · строки 427–430

```
428 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
429 Возвращает !dummy_
```

<a id="sym-2027777"></a>

## testing::ThrowingValue::operator &&

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 432 · function

```
ThrowingBool testing::ThrowingValue::operator &&(const ThrowingValue & other) const
```

AST · строки 432–435

```
433 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
434 Возвращает dummy_ && other.dummy_
```

<a id="sym-2027778"></a>

## testing::ThrowingValue::operator ||

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 437 · function

```
ThrowingBool testing::ThrowingValue::operator ||(const ThrowingValue & other) const
```

AST · строки 437–440

```
438 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
439 Возвращает dummy_ || other.dummy_
```

<a id="sym-2027779"></a>

## testing::ThrowingValue::operator ~

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 443 · function

```
ThrowingValue testing::ThrowingValue::operator ~() const
```

AST · строки 443–446

```
444 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
445 Возвращает ThrowingValue(~dummy_, nothrow_ctor)
```

<a id="sym-2027780"></a>

## testing::ThrowingValue::operator &

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 448 · function

```
ThrowingValue testing::ThrowingValue::operator &(const ThrowingValue & other) const
```

AST · строки 448–451

```
449 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
450 Возвращает ThrowingValue(dummy_ & other.dummy_, nothrow_ctor)
```

<a id="sym-2027781"></a>

## testing::ThrowingValue::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 453 · function

```
ThrowingValue testing::ThrowingValue::operator |(const ThrowingValue & other) const
```

AST · строки 453–456

```
454 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
455 Возвращает ThrowingValue(dummy_ | other.dummy_, nothrow_ctor)
```

<a id="sym-2027782"></a>

## testing::ThrowingValue::operator ^

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 458 · function

```
ThrowingValue testing::ThrowingValue::operator ^(const ThrowingValue & other) const
```

AST · строки 458–461

```
459 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
460 Возвращает ThrowingValue(dummy_ ^ other.dummy_, nothrow_ctor)
```

<a id="sym-2027783"></a>

## testing::ThrowingValue::operator +=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 464 · function

```
ThrowingValue & testing::ThrowingValue::operator +=(const ThrowingValue & other)
```

Границы Ctags · строки 464–468

```
465 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
466 Обновляет dummy_ операцией += с other.dummy_
467 Возвращает *this
```

<a id="sym-2027784"></a>

## testing::ThrowingValue::operator -=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 470 · function

```
ThrowingValue & testing::ThrowingValue::operator -=(const ThrowingValue & other)
```

Границы Ctags · строки 470–474

```
471 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
472 Обновляет dummy_ операцией -= с other.dummy_
473 Возвращает *this
```

<a id="sym-2027785"></a>

## testing::ThrowingValue::operator *=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 476 · function

```
ThrowingValue & testing::ThrowingValue::operator *=(const ThrowingValue & other)
```

Границы Ctags · строки 476–480

```
477 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
478 Обновляет dummy_ операцией *= с other.dummy_
479 Возвращает *this
```

<a id="sym-2027786"></a>

## testing::ThrowingValue::operator /=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 482 · function

```
ThrowingValue & testing::ThrowingValue::operator /=(const ThrowingValue & other)
```

Границы Ctags · строки 482–486

```
483 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
484 Обновляет dummy_ операцией /= с other.dummy_
485 Возвращает *this
```

<a id="sym-2027787"></a>

## testing::ThrowingValue::operator %=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 488 · function

```
ThrowingValue & testing::ThrowingValue::operator %=(const ThrowingValue & other)
```

Границы Ctags · строки 488–492

```
489 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
490 Обновляет dummy_ операцией %= с other.dummy_
491 Возвращает *this
```

<a id="sym-2027788"></a>

## testing::ThrowingValue::operator &=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 494 · function

```
ThrowingValue & testing::ThrowingValue::operator &=(const ThrowingValue & other)
```

Границы Ctags · строки 494–498

```
495 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
496 Обновляет dummy_ операцией &= с other.dummy_
497 Возвращает *this
```

<a id="sym-2027789"></a>

## testing::ThrowingValue::operator |=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 500 · function

```
ThrowingValue & testing::ThrowingValue::operator |=(const ThrowingValue & other)
```

Границы Ctags · строки 500–504

```
501 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
502 Обновляет dummy_ операцией |= с other.dummy_
503 Возвращает *this
```

<a id="sym-2027790"></a>

## testing::ThrowingValue::operator ^=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 506 · function

```
ThrowingValue & testing::ThrowingValue::operator ^=(const ThrowingValue & other)
```

Границы Ctags · строки 506–510

```
507 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
508 Обновляет dummy_ операцией ^= с other.dummy_
509 Возвращает *this
```

<a id="sym-2027791"></a>

## testing::ThrowingValue::operator <<=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 512 · function

```
ThrowingValue & testing::ThrowingValue::operator <<=(int shift)
```

Границы Ctags · строки 512–516

```
513 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
514 Обновляет dummy_ операцией <<= с shift
515 Возвращает *this
```

<a id="sym-2027792"></a>

## testing::ThrowingValue::operator >>=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 518 · function

```
ThrowingValue & testing::ThrowingValue::operator >>=(int shift)
```

Границы Ctags · строки 518–522

```
519 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
520 Обновляет dummy_ операцией >>= с shift
521 Возвращает *this
```

<a id="sym-2027793"></a>

## testing::ThrowingValue::operator &

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 525 · prototype

```
void testing::ThrowingValue::operator &() const
```

Явное объявление · строки 525–525

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027794"></a>

## testing::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 528 · function

```
std::ostream & testing::operator <<(std::ostream & os,const ThrowingValue & tv)
```

Границы Ctags · строки 528–531

```
529 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
530 Возвращает os << GetInstanceString(tv.dummy_)
```

<a id="sym-2027795"></a>

## testing::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 533 · function

```
std::istream & testing::operator >>(std::istream & is,const ThrowingValue &)
```

Границы Ctags · строки 533–536

```
534 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
535 Возвращает is
```

<a id="sym-2027796"></a>

## testing::ThrowingValue::operator new

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 539 · function

```
void * testing::ThrowingValue::operator new(size_t s)
```

AST · строки 539–545

```
541 Если (!IsSpecified(TypeSpec::kNoThrowNew))
542   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION, true)
544 Возвращает ::operator new(s)
```

<a id="sym-2027797"></a>

## testing::ThrowingValue::operator new[]

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 547 · function

```
void * testing::ThrowingValue::operator new[](size_t s)
```

AST · строки 547–553

```
549 Если (!IsSpecified(TypeSpec::kNoThrowNew))
550   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION, true)
552 Возвращает ::operator new[](s)
```

<a id="sym-2027798"></a>

## testing::ThrowingValue::operator new

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 556 · function

```
void * testing::ThrowingValue::operator new(size_t s,Args &&...args)
```

AST · строки 556–562

```
558 Если (!IsSpecified(TypeSpec::kNoThrowNew))
559   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION, true)
561 Возвращает ::operator new(s, std::forward<Args>(args)...)
```

<a id="sym-2027799"></a>

## testing::ThrowingValue::operator new[]

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 565 · function

```
void * testing::ThrowingValue::operator new[](size_t s,Args &&...args)
```

AST · строки 565–571

```
567 Если (!IsSpecified(TypeSpec::kNoThrowNew))
568   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION, true)
570 Возвращает ::operator new[](s, std::forward<Args>(args)...)
```

<a id="sym-2027800"></a>

## testing::ThrowingValue::operator delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 575 · function

```
void testing::ThrowingValue::operator delete(void * p)
```

AST · строки 575–575

```
575 Вызывает ::operator delete(p)
```

<a id="sym-2027801"></a>

## testing::ThrowingValue::operator delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 578 · function

```
void testing::ThrowingValue::operator delete(void * p,Args &&...args)
```

AST · строки 578–580

```
579 Вызывает ::operator delete(p, std::forward<Args>(args)...)
```

<a id="sym-2027802"></a>

## testing::ThrowingValue::operator delete[]

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 582 · function

```
void testing::ThrowingValue::operator delete[](void * p)
```

AST · строки 582–582

```
582 Возвращает ::operator delete[](p)
```

<a id="sym-2027803"></a>

## testing::ThrowingValue::operator delete[]

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 585 · function

```
void testing::ThrowingValue::operator delete[](void * p,Args &&...args)
```

AST · строки 585–587

```
586 Возвращает ::operator delete[](p, std::forward<Args>(args)...)
```

<a id="sym-2027804"></a>

## testing::ThrowingValue::Get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 591 · function

```
int & testing::ThrowingValue::Get()
```

Границы Ctags · строки 591–591

```
591 Возвращает dummy_
```

<a id="sym-2027805"></a>

## testing::ThrowingValue::Get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 592 · function

```
const int & testing::ThrowingValue::Get() const
```

Границы Ctags · строки 592–592

```
592 Возвращает dummy_
```

<a id="sym-2027806"></a>

## testing::ThrowingValue::GetInstanceString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 595 · function

```
std::string testing::ThrowingValue::GetInstanceString(int dummy)
```

AST · строки 595–599

```
596 Возвращает absl::StrCat("ThrowingValue<", exceptions_internal::GetSpecString(Spec), ">(", dummy, ")")
```

<a id="sym-2027807"></a>

## testing::operator ,

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 606 · prototype

```
void testing::operator ,(const ThrowingValue<Spec> &,T &&)
```

Явное объявление · строки 606–606

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027808"></a>

## testing::operator ,

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 608 · prototype

```
void testing::operator ,(T &&,const ThrowingValue<Spec> &)
```

Явное объявление · строки 608–608

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027809"></a>

## testing::ThrowingAllocator::IsSpecified

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 631 · function

```
bool testing::ThrowingAllocator::IsSpecified(AllocSpec spec)
```

AST · строки 631–633

```
632 Возвращает static_cast<bool>(Spec & spec)
```

<a id="sym-2027810"></a>

## testing::ThrowingAllocator::ThrowingAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 653 · function

```
testing::ThrowingAllocator::ThrowingAllocator()
```

AST · строки 653–656

```
653 Инициализирует — : TrackedObject(GetInstanceString(next_id_))
654 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
655 Записывает в dummy_ значение std::make_shared<const int>(next_id_++)
```

<a id="sym-2027811"></a>

## testing::ThrowingAllocator::ThrowingAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 659 · function

```
testing::ThrowingAllocator::ThrowingAllocator(const ThrowingAllocator<U,Spec> & other)
```

AST · строки 659–661

```
660 Инициализирует — : TrackedObject(GetInstanceString(*other.State())), dummy_(other.State())
661 Пустое тело функции.
```

<a id="sym-2027812"></a>

## testing::ThrowingAllocator::ThrowingAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 665 · function

```
testing::ThrowingAllocator::ThrowingAllocator(const ThrowingAllocator & other)
```

AST · строки 665–667

```
666 Инициализирует — : TrackedObject(GetInstanceString(*other.State())), dummy_(other.State())
667 Пустое тело функции.
```

<a id="sym-2027813"></a>

## testing::ThrowingAllocator::ThrowingAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 670 · function

```
testing::ThrowingAllocator::ThrowingAllocator(ThrowingAllocator<U,Spec> && other)
```

AST · строки 670–672

```
671 Инициализирует — : TrackedObject(GetInstanceString(*other.State())), dummy_(std::move(other.State()))
672 Пустое тело функции.
```

<a id="sym-2027814"></a>

## testing::ThrowingAllocator::ThrowingAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 674 · function

```
testing::ThrowingAllocator::ThrowingAllocator(ThrowingAllocator && other)
```

AST · строки 674–676

```
675 Инициализирует — : TrackedObject(GetInstanceString(*other.State())), dummy_(std::move(other.State()))
676 Пустое тело функции.
```

<a id="sym-2027815"></a>

## testing::ThrowingAllocator::~ThrowingAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 678 · prototype

```
testing::ThrowingAllocator::~ThrowingAllocator()
```

Явное объявление · строки 678–678

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2027816"></a>

## testing::ThrowingAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 680 · function

```
ThrowingAllocator & testing::ThrowingAllocator::operator =(const ThrowingAllocator & other)
```

Границы Ctags · строки 680–683

```
681 Записывает в dummy_ значение other.State()
682 Возвращает *this
```

<a id="sym-2027817"></a>

## testing::ThrowingAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 686 · function

```
ThrowingAllocator & testing::ThrowingAllocator::operator =(const ThrowingAllocator<U,Spec> & other)
```

Границы Ctags · строки 686–690

```
688 Записывает в dummy_ значение other.State()
689 Возвращает *this
```

<a id="sym-2027818"></a>

## testing::ThrowingAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 693 · function

```
ThrowingAllocator & testing::ThrowingAllocator::operator =(ThrowingAllocator<U,Spec> && other)
```

Границы Ctags · строки 693–696

```
694 Записывает в dummy_ значение std::move(other.State())
695 Возвращает *this
```

<a id="sym-2027819"></a>

## testing::ThrowingAllocator::allocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 703 · function

```
pointer testing::ThrowingAllocator::allocate(size_type n)
```

AST · строки 703–707

```
705 Вызывает ReadStateAndMaybeThrow(ABSL_PRETTY_FUNCTION)
706 Возвращает static_cast<pointer>(::operator new(n * sizeof(T)))
```

<a id="sym-2027820"></a>

## testing::ThrowingAllocator::allocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 709 · function

```
pointer testing::ThrowingAllocator::allocate(size_type n,const_void_pointer)
```

Возвращает результат allocate с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–712

```
711 Возвращает allocate(n)
```

<a id="sym-2027821"></a>

## testing::ThrowingAllocator::deallocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 714 · function

```
void testing::ThrowingAllocator::deallocate(pointer ptr,size_type)
```

AST · строки 714–717

```
715 Вызывает ReadState()
716 Вызывает ::operator delete(static_cast<void*>(ptr))
```

<a id="sym-2027822"></a>

## testing::ThrowingAllocator::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 720 · function

```
void testing::ThrowingAllocator::construct(U * ptr,Args &&...args)
```

AST · строки 720–724

```
722 Вызывает ReadStateAndMaybeThrow(ABSL_PRETTY_FUNCTION)
723 Операция — ::new (static_cast<void*>(ptr)) U(std::forward<Args>(args)...)
```

<a id="sym-2027823"></a>

## testing::ThrowingAllocator::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 727 · function

```
void testing::ThrowingAllocator::destroy(U * p)
```

AST · строки 727–730

```
728 Вызывает ReadState()
729 Вызывает p->~U()
```

<a id="sym-2027824"></a>

## testing::ThrowingAllocator::max_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 732 · function

```
size_type testing::ThrowingAllocator::max_size() const
```

AST · строки 732–734

```
733 Возвращает (std::numeric_limits<difference_type>::max)() / sizeof(value_type)
```

<a id="sym-2027825"></a>

## testing::ThrowingAllocator::select_on_container_copy_construction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 736 · function

```
ThrowingAllocator testing::ThrowingAllocator::select_on_container_copy_construction()
```

AST · строки 736–740

```
738 Вызывает ReadStateAndMaybeThrow(ABSL_PRETTY_FUNCTION)
739 Возвращает *this
```

<a id="sym-2027826"></a>

## testing::ThrowingAllocator::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 743 · function

```
bool testing::ThrowingAllocator::operator ==(const ThrowingAllocator<U,Spec> & other) const
```

Результат определяет оператор == для левого операнда dummy_ и правого операнда other.dummy_.

AST · строки 743–745

```
744 Возвращает dummy_ == other.dummy_
```

<a id="sym-2027827"></a>

## testing::ThrowingAllocator::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 748 · function

```
bool testing::ThrowingAllocator::operator !=(const ThrowingAllocator<U,Spec> & other) const
```

Результат определяет оператор != для левого операнда dummy_ и правого операнда other.dummy_.

AST · строки 748–750

```
749 Возвращает dummy_ != other.dummy_
```

<a id="sym-2027828"></a>

## testing::ThrowingAllocator::GetInstanceString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 756 · function

```
std::string testing::ThrowingAllocator::GetInstanceString(int dummy)
```

AST · строки 756–760

```
757 Возвращает absl::StrCat("ThrowingAllocator<", exceptions_internal::GetSpecString(Spec), ">(", dummy, ")")
```

<a id="sym-2027829"></a>

## testing::ThrowingAllocator::State

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 762 · function

```
const std::shared_ptr<const int> & testing::ThrowingAllocator::State() const
```

Границы Ctags · строки 762–762

```
762 Возвращает dummy_
```

<a id="sym-2027830"></a>

## testing::ThrowingAllocator::State

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 763 · function

```
std::shared_ptr<const int> & testing::ThrowingAllocator::State()
```

Границы Ctags · строки 763–763

```
763 Возвращает dummy_
```

<a id="sym-2027831"></a>

## testing::ThrowingAllocator::ReadState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 765 · function

```
void testing::ThrowingAllocator::ReadState()
```

AST · строки 765–769

```
768 Если (*dummy_ < 0)
768   Вызывает std::abort()
```

<a id="sym-2027832"></a>

## testing::ThrowingAllocator::ReadStateAndMaybeThrow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 771 · function

```
void testing::ThrowingAllocator::ReadStateAndMaybeThrow(absl::string_view msg) const
```

AST · строки 771–776

```
772 Если (!IsSpecified(AllocSpec::kNoThrowAllocate))
773   Вызывает exceptions_internal::MaybeThrow( absl::Substitute("Allocator id $0 threw from $1", *dummy_, msg))
```

<a id="sym-2027833"></a>

## testing::TestThrowingCtor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 789 · function

```
void testing::TestThrowingCtor(Args &&...args)
```

AST · строки 789–803

```
790 Объявляет — struct Cleanup { ~Cleanup() { exceptions_internal::UnsetCountdown(); } } c;
793 Цикл — for (int count = 0;; ++count)
794   Объявляет — exceptions_internal::ConstructorTracker ct(count);
795   Вызывает exceptions_internal::SetCountdown(count)
796   Защищённый блок — try
797     Объявляет — T temp(std::forward<Args>(args)...);
798     Вызывает static_cast<void>(temp)
799     Выходит из ближайшего цикла или switch — break;
800     Обработчик исключения — catch (const exceptions_internal::TestException&)
```

<a id="sym-2027834"></a>

## testing::TestThrowingCtor::Cleanup::~Cleanup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 791 · function

```
testing::TestThrowingCtor::Cleanup::~Cleanup()
```

Передаёт управление exceptions_internal::UnsetCountdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 791–791

```
791 Вызывает exceptions_internal::UnsetCountdown()
```

<a id="sym-2027835"></a>

## testing::TestNothrowOp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 809 · function

```
testing::AssertionResult testing::TestNothrowOp(const Operation & operation)
```

AST · строки 809–826

```
810 Объявляет — struct Cleanup { Cleanup() { exceptions_internal::SetCountdown(); } ~Cleanup() { exceptions_internal::UnsetCountdown(); } } c;
814 Защищённый блок — try
815   Вызывает operation()
816   Возвращает testing::AssertionSuccess()
817   Обработчик исключения — catch (const exceptions_internal::TestException&)
818     Возвращает testing::AssertionFailure() << "TestException thrown during call to operation() when nothrow " "guarantee was expected."
821   Обработчик исключения — catch (...)
822     Возвращает testing::AssertionFailure() << "Unknown exception thrown during call to operation() when " "nothrow guarantee was expected."
```

<a id="sym-2027836"></a>

## testing::TestNothrowOp::Cleanup::Cleanup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 811 · function

```
testing::TestNothrowOp::Cleanup::Cleanup()
```

Передаёт управление exceptions_internal::SetCountdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 811–811

```
811 Вызывает exceptions_internal::SetCountdown()
```

<a id="sym-2027837"></a>

## testing::TestNothrowOp::Cleanup::~Cleanup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 812 · function

```
testing::TestNothrowOp::Cleanup::~Cleanup()
```

Передаёт управление exceptions_internal::UnsetCountdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 812–812

```
812 Вызывает exceptions_internal::UnsetCountdown()
```

<a id="sym-2027838"></a>

## testing::exceptions_internal::DefaultFactory::DefaultFactory

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 836 · function

```
testing::exceptions_internal::DefaultFactory::DefaultFactory(const T & t)
```

AST · строки 836–836

```
836 Инициализирует — : t_(t)
836 Пустое тело функции.
```

<a id="sym-2027839"></a>

## testing::exceptions_internal::DefaultFactory::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 837 · function

```
std::unique_ptr<T> testing::exceptions_internal::DefaultFactory::operator ()() const
```

AST · строки 837–837

```
837 Возвращает absl::make_unique<T>(t_)
```

<a id="sym-2027840"></a>

## testing::MakeExceptionSafetyTester

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 865 · prototype

```
exceptions_internal::ExceptionSafetyTestBuilder<> testing::MakeExceptionSafetyTester()
```

Комментарий исходника

```
Constructs an empty ExceptionSafetyTestBuilder. All
ExceptionSafetyTestBuilder objects are immutable and all With[thing] mutation
methods return new instances of ExceptionSafetyTestBuilder.

In order to test a T for exception safety, a factory for that T, a testable
operation, and at least one contract callback returning an assertion
result must be applied using the respective methods.
```

<a id="sym-2027841"></a>

## testing::exceptions_internal::ExceptionSafetyTest::ExceptionSafetyTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 895 · function

```
testing::exceptions_internal::ExceptionSafetyTest::ExceptionSafetyTest(const Factory & f,const Operation & op,const Contracts &...contracts)
```

AST · строки 895–897

```
897 Инициализирует — : factory_(f), operation_(op), contracts_{WrapContract(contracts)...}
897 Пустое тело функции.
```

<a id="sym-2027842"></a>

## testing::exceptions_internal::ExceptionSafetyTest::Test

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 899 · function

```
AssertionResult testing::exceptions_internal::ExceptionSafetyTest::Test() const
```

AST · строки 899–920

```
900 Цикл — for (int count = 0;; ++count)
901   Объявляет — exceptions_internal::ConstructorTracker ct(count);
903   Перебор — for (const auto& contract : contracts_)
904     Объявляет — auto t_ptr = factory_();
905     Защищённый блок — try
906       Вызывает SetCountdown(count)
907       Вызывает operation_(t_ptr.get())
911       Вызывает UnsetCountdown()
912       Возвращает AssertionSuccess()
913       Обработчик исключения — catch (const exceptions_internal::TestException& e)
914         Если (!contract(t_ptr.get()))
915           Возвращает AssertionFailure() << e.what() << " failed contract check"
```

<a id="sym-2027843"></a>

## testing::exceptions_internal::ExceptionSafetyTest::WrapContract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 924 · function

```
Contract testing::exceptions_internal::ExceptionSafetyTest::WrapContract(const ContractFn & contract)
```

AST · строки 924–926

```
925 Возвращает [contract](T* t_ptr) { return AssertionResult(contract(t_ptr)); }
```

<a id="sym-2027844"></a>

## testing::exceptions_internal::ExceptionSafetyTest::WrapContract::__anon83a92ee10102

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 925 · function

```
testing::exceptions_internal::ExceptionSafetyTest::WrapContract::__anon83a92ee10102(T* t_ptr)
```

Лямбда AST · строки 925–925

```
925 Захват лямбды — [contract]
925 Возвращает AssertionResult(contract(t_ptr))
```

<a id="sym-2027845"></a>

## testing::exceptions_internal::ExceptionSafetyTest::WrapContract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 928 · function

```
Contract testing::exceptions_internal::ExceptionSafetyTest::WrapContract(StrongGuaranteeTagType)
```

AST · строки 928–930

```
929 Возвращает [this](T* t_ptr) { return AssertionResult(*factory_() == *t_ptr); }
```

<a id="sym-2027846"></a>

## testing::exceptions_internal::ExceptionSafetyTest::WrapContract::__anon83a92ee10202

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 929 · function

```
testing::exceptions_internal::ExceptionSafetyTest::WrapContract::__anon83a92ee10202(T* t_ptr)
```

Лямбда AST · строки 929–929

```
929 Захват лямбды — [this]
929 Возвращает AssertionResult(*factory_() == *t_ptr)
```

<a id="sym-2027847"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::WithInitialValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 985 · function

```
ExceptionSafetyTestBuilder<DefaultFactory<T>,Operation,Contracts...> testing::exceptions_internal::ExceptionSafetyTestBuilder::WithInitialValue(const T & t) const
```

AST · строки 985–987

```
986 Возвращает WithFactory(DefaultFactory<T>(t))
```

<a id="sym-2027848"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::WithFactory

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 998 · function

```
ExceptionSafetyTestBuilder<absl::decay_t<NewFactory>,Operation,Contracts...> testing::exceptions_internal::ExceptionSafetyTestBuilder::WithFactory(const NewFactory & new_factory) const
```

AST · строки 998–1000

```
999 Возвращает {new_factory, operation_, contracts_}
```

<a id="sym-2027849"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::WithOperation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 1009 · function

```
ExceptionSafetyTestBuilder<Factory,absl::decay_t<NewOperation>,Contracts...> testing::exceptions_internal::ExceptionSafetyTestBuilder::WithOperation(const NewOperation & new_operation) const
```

AST · строки 1009–1011

```
1010 Возвращает {factory_, new_operation, contracts_}
```

<a id="sym-2027850"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::WithContracts

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 1029 · function

```
ExceptionSafetyTestBuilder<Factory,Operation,Contracts...,absl::decay_t<MoreContracts>...> testing::exceptions_internal::ExceptionSafetyTestBuilder::WithContracts(const MoreContracts &...more_contracts) const
```

AST · строки 1029–1034

```
1030 Возвращает { factory_, operation_, std::tuple_cat(contracts_, std::tuple<absl::decay_t<MoreContracts>...>( more_contracts...))}
```

<a id="sym-2027851"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::Test

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 1055 · function

```
testing::AssertionResult testing::exceptions_internal::ExceptionSafetyTestBuilder::Test(const NewOperation & new_operation) const
```

AST · строки 1055–1057

```
1056 Возвращает TestImpl(new_operation, absl::index_sequence_for<Contracts...>())
```

<a id="sym-2027852"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::Test

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 1074 · function

```
testing::AssertionResult testing::exceptions_internal::ExceptionSafetyTestBuilder::Test() const
```

Возвращает результат Test с аргументами operation_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1076

```
1075 Возвращает Test(operation_)
```

<a id="sym-2027853"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::ExceptionSafetyTestBuilder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 1084 · function

```
testing::exceptions_internal::ExceptionSafetyTestBuilder::ExceptionSafetyTestBuilder()
```

AST · строки 1084–1084

```
1084 Пустое тело функции.
```

<a id="sym-2027854"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::ExceptionSafetyTestBuilder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 1086 · function

```
testing::exceptions_internal::ExceptionSafetyTestBuilder::ExceptionSafetyTestBuilder(const Factory & f,const Operation & o,const std::tuple<Contracts...> & i)
```

AST · строки 1086–1088

```
1088 Инициализирует — : factory_(f), operation_(o), contracts_(i)
1088 Пустое тело функции.
```

<a id="sym-2027855"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::TestImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/exception_safety_testing.h, строка 1091 · function

```
testing::AssertionResult testing::exceptions_internal::ExceptionSafetyTestBuilder::TestImpl(SelectedOperation selected_operation,absl::index_sequence<Indices...>) const
```

AST · строки 1091–1096

```
1093 Возвращает ExceptionSafetyTest<FactoryElementType<Factory>>( factory_, selected_operation, std::get<Indices>(contracts_)...) .Test()
```

<a id="sym-2027856"></a>

## absl::base_internal::FastTypeId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/fast_type_id.h, строка 42 · function

```
FastTypeIdType absl::base_internal::FastTypeId()
```

AST · строки 42–44

```
43 Возвращает &FastTypeTag<Type>::dummy_var
```

<a id="sym-2027857"></a>

## absl::base_internal::HideMask

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/hide_ptr.h, строка 28 · function

```
uintptr_t absl::base_internal::HideMask()
```

AST · строки 28–30

```
29 Возвращает (uintptr_t{0xF03A5F7BU} << (sizeof(uintptr_t) - 4) * 8) | 0xF03A5F7BU
```

<a id="sym-2027858"></a>

## absl::base_internal::HidePtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/hide_ptr.h, строка 36 · function

```
uintptr_t absl::base_internal::HidePtr(T * ptr)
```

AST · строки 36–38

```
37 Возвращает reinterpret_cast<uintptr_t>(ptr) ^ HideMask()
```

<a id="sym-2027859"></a>

## absl::base_internal::UnhidePtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/hide_ptr.h, строка 43 · function

```
T * absl::base_internal::UnhidePtr(uintptr_t hidden)
```

AST · строки 43–45

```
44 Возвращает reinterpret_cast<T*>(hidden ^ HideMask())
```

<a id="sym-2027860"></a>

## absl::inline_variable_testing_internal::ABSL_INTERNAL_INLINE_CONSTEXPR

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/inline_variable_testing.h, строка 34 · prototype

```
absl::inline_variable_testing_internal::ABSL_INTERNAL_INLINE_CONSTEXPR(void (*)(),inline_variable_fun_ptr,nullptr)
```

[Одноимённые определения макроса](macros.md#macro-11)

<a id="sym-2027861"></a>

## absl::inline_variable_testing_internal::get_foo_a

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/inline_variable_testing.h, строка 36 · prototype

```
const Foo & absl::inline_variable_testing_internal::get_foo_a()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027862"></a>

## absl::inline_variable_testing_internal::get_foo_b

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/inline_variable_testing.h, строка 37 · prototype

```
const Foo & absl::inline_variable_testing_internal::get_foo_b()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027863"></a>

## absl::inline_variable_testing_internal::get_int_a

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/inline_variable_testing.h, строка 39 · prototype

```
const int & absl::inline_variable_testing_internal::get_int_a()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027864"></a>

## absl::inline_variable_testing_internal::get_int_b

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/inline_variable_testing.h, строка 40 · prototype

```
const int & absl::inline_variable_testing_internal::get_int_b()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027865"></a>

## absl::base_internal::MemFunAndRef::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/invoke.h, строка 104 · function

```
decltype((std::declval<Obj> ().* std::declval<MemFun> ())(std::declval<Args> ()...)) absl::base_internal::MemFunAndRef::Invoke(MemFun && mem_fun,Obj && obj,Args &&...args)
```

AST · строки 104–117

```
107 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(11, 0)
108   Операция — #pragma GCC diagnostic push
109   Операция — #pragma GCC diagnostic ignored "-Warray-bounds"
110   Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
112 Возвращает (std::forward<Obj>(obj).* std::forward<MemFun>(mem_fun))(std::forward<Args>(args)...)
114 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(11, 0)
115   Операция — #pragma GCC diagnostic pop
```

<a id="sym-2027866"></a>

## absl::base_internal::MemFunAndPtr::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/invoke.h, строка 135 · function

```
decltype(((* std::declval<Ptr> ()).* std::declval<MemFun> ())(std::declval<Args> ()...)) absl::base_internal::MemFunAndPtr::Invoke(MemFun && mem_fun,Ptr && ptr,Args &&...args)
```

AST · строки 135–138

```
136 Возвращает ((*std::forward<Ptr>(ptr)).* std::forward<MemFun>(mem_fun))(std::forward<Args>(args)...)
```

<a id="sym-2027867"></a>

## absl::base_internal::DataMemAndRef::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/invoke.h, строка 154 · function

```
decltype(std::declval<Ref> ().* std::declval<DataMem> ()) absl::base_internal::DataMemAndRef::Invoke(DataMem && data_mem,Ref && ref)
```

AST · строки 154–157

```
156 Возвращает std::forward<Ref>(ref).*std::forward<DataMem>(data_mem)
```

<a id="sym-2027868"></a>

## absl::base_internal::DataMemAndPtr::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/invoke.h, строка 172 · function

```
decltype((* std::declval<Ptr> ()).* std::declval<DataMem> ()) absl::base_internal::DataMemAndPtr::Invoke(DataMem && data_mem,Ptr && ptr)
```

AST · строки 172–175

```
174 Возвращает (*std::forward<Ptr>(ptr)).*std::forward<DataMem>(data_mem)
```

<a id="sym-2027869"></a>

## absl::base_internal::Callable::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/invoke.h, строка 183 · function

```
decltype(std::declval<F> ()(std::declval<Args> ()...)) absl::base_internal::Callable::Invoke(F && f,Args &&...args)
```

AST · строки 183–186

```
185 Возвращает std::forward<F>(f)(std::forward<Args>(args)...)
```

<a id="sym-2027870"></a>

## absl::base_internal::invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/invoke.h, строка 211 · function

```
invoke_result_t<F,Args...> absl::base_internal::invoke(F && f,Args &&...args)
```

AST · строки 211–214

```
212 Возвращает Invoker<F, Args...>::type::Invoke(std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2027871"></a>

## absl::base_internal::LowLevelAlloc::Alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_alloc.h, строка 71 · prototype

```
void * absl::base_internal::LowLevelAlloc::Alloc(size_t request)
```

Комментарий исходника

```
Returns a pointer to a block of at least "request" bytes
that have been newly allocated from the specific arena.
for Alloc() call the DefaultArena() is used.
Returns 0 if passed request==0.
Does not return 0 under other circumstances; it crashes if memory
is not available.
```

<a id="sym-2027872"></a>

## absl::base_internal::LowLevelAlloc::AllocWithArena

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_alloc.h, строка 72 · prototype

```
void * absl::base_internal::LowLevelAlloc::AllocWithArena(size_t request,Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027873"></a>

## absl::base_internal::LowLevelAlloc::Free

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_alloc.h, строка 80 · prototype

```
void absl::base_internal::LowLevelAlloc::Free(void * s)
```

Комментарий исходника

```
Deallocates a region of memory that was previously allocated with
Alloc().   Does nothing if passed 0.   "s" must be either 0,
or must have been returned from a call to Alloc() and not yet passed to
Free() since that call to Alloc().  The space is returned to the arena
from which it was allocated.
```

<a id="sym-2027874"></a>

## absl::base_internal::LowLevelAlloc::NewArena

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_alloc.h, строка 106 · prototype

```
Arena * absl::base_internal::LowLevelAlloc::NewArena(uint32_t flags)
```

Комментарий исходника

```
Construct a new arena.  The allocation of the underlying metadata honors
the provided flags.  For example, the call NewArena(kAsyncSignalSafe)
is itself async-signal-safe, as well as generatating an arena that provides
async-signal-safe Alloc/Free.
```

<a id="sym-2027875"></a>

## absl::base_internal::LowLevelAlloc::DeleteArena

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_alloc.h, строка 113 · prototype

```
bool absl::base_internal::LowLevelAlloc::DeleteArena(Arena * arena)
```

Комментарий исходника

```
Destroys an arena allocated by NewArena and returns true,
provided no allocated blocks remain in the arena.
If allocated blocks remain in the arena, does nothing and
returns false.
It is illegal to attempt to destroy the DefaultArena().
```

<a id="sym-2027876"></a>

## absl::base_internal::LowLevelAlloc::DefaultArena

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_alloc.h, строка 116 · prototype

```
Arena * absl::base_internal::LowLevelAlloc::DefaultArena()
```

Комментарий исходника

```
The default arena that always exists.
```

<a id="sym-2027877"></a>

## absl::base_internal::LowLevelAlloc::LowLevelAlloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_alloc.h, строка 119 · prototype

```
absl::base_internal::LowLevelAlloc::LowLevelAlloc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027878"></a>

## __google_disable_rescheduling

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 28 · prototype

```
bool __google_disable_rescheduling(void)
```

Комментарий исходника

```
The following two declarations exist so SchedulingGuard may friend them with
the appropriate language linkage.  These callbacks allow libc internals, such
as function level statics, to schedule cooperatively when locking.
```

<a id="sym-2027879"></a>

## __google_enable_rescheduling

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 29 · prototype

```
void __google_enable_rescheduling(bool disable_result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027880"></a>

## absl::synchronization_internal::MutexDelay

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 37 · prototype

```
int absl::synchronization_internal::MutexDelay(int32_t c,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027881"></a>

## absl::base_internal::SchedulingGuard::ReschedulingIsAllowed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 63 · prototype

```
bool absl::base_internal::SchedulingGuard::ReschedulingIsAllowed()
```

[Разбор связанной реализации](symbols-2028.md#sym-2027890)

Комментарий исходника

```
Returns true iff the calling thread may be cooperatively rescheduled.
```

<a id="sym-2027882"></a>

## absl::base_internal::SchedulingGuard::SchedulingGuard

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 64 · prototype

```
absl::base_internal::SchedulingGuard::SchedulingGuard(const SchedulingGuard &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027883"></a>

## absl::base_internal::SchedulingGuard::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 65 · prototype

```
SchedulingGuard & absl::base_internal::SchedulingGuard::operator =(const SchedulingGuard &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027884"></a>

## absl::base_internal::SchedulingGuard::DisableRescheduling

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 73 · prototype

```
bool absl::base_internal::SchedulingGuard::DisableRescheduling()
```

[Разбор связанной реализации](symbols-2028.md#sym-2027891)

Комментарий исходника

```
Disable cooperative rescheduling of the calling thread.  It may still
initiate scheduling operations (e.g. wake-ups), however, it may not itself
reschedule.  Nestable.  The returned result is opaque, clients should not
attempt to interpret it.
REQUIRES: Result must be passed to a pairing EnableScheduling().
```

<a id="sym-2027885"></a>

## absl::base_internal::SchedulingGuard::EnableRescheduling

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 78 · prototype

```
void absl::base_internal::SchedulingGuard::EnableRescheduling(bool disable_result)
```

[Разбор связанной реализации](symbols-2028.md#sym-2027892)

Комментарий исходника

```
Marks the end of a rescheduling disabled region, previously started by
DisableRescheduling().
REQUIRES: Pairs with innermost call (and result) of DisableRescheduling().
```

<a id="sym-2027886"></a>

## absl::base_internal::SchedulingGuard::ScopedDisable::ScopedDisable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 83 · function

```
absl::base_internal::SchedulingGuard::ScopedDisable::ScopedDisable()
```

AST · строки 83–83

```
83 Записывает в disabled значение SchedulingGuard::DisableRescheduling()
```

<a id="sym-2027887"></a>

## absl::base_internal::SchedulingGuard::ScopedDisable::~ScopedDisable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 84 · function

```
absl::base_internal::SchedulingGuard::ScopedDisable::~ScopedDisable()
```

Передаёт управление SchedulingGuard::EnableRescheduling с аргументами disabled. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает SchedulingGuard::EnableRescheduling(disabled)
```

<a id="sym-2027888"></a>

## absl::base_internal::SchedulingGuard::ScopedEnable::ScopedEnable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 93 · prototype

```
absl::base_internal::SchedulingGuard::ScopedEnable::ScopedEnable()
```

[Разбор связанной реализации](symbols-2028.md#sym-2027893)

<a id="sym-2027889"></a>

## absl::base_internal::SchedulingGuard::ScopedEnable::~ScopedEnable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 94 · prototype

```
absl::base_internal::SchedulingGuard::ScopedEnable::~ScopedEnable()
```

[Разбор связанной реализации](symbols-2028.md#sym-2027894)

<a id="sym-2027890"></a>

## absl::base_internal::SchedulingGuard::ReschedulingIsAllowed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 112 · function

```
bool absl::base_internal::SchedulingGuard::ReschedulingIsAllowed()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–114

```
113 Возвращает false
```

<a id="sym-2027891"></a>

## absl::base_internal::SchedulingGuard::DisableRescheduling

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 116 · function

```
bool absl::base_internal::SchedulingGuard::DisableRescheduling()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–118

```
117 Возвращает false
```

<a id="sym-2027892"></a>

## absl::base_internal::SchedulingGuard::EnableRescheduling

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 120 · function

```
void absl::base_internal::SchedulingGuard::EnableRescheduling(bool)
```

AST · строки 120–122

```
121 Завершает вызов без значения
```

<a id="sym-2027893"></a>

## absl::base_internal::SchedulingGuard::ScopedEnable::ScopedEnable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 124 · function

```
absl::base_internal::SchedulingGuard::ScopedEnable::ScopedEnable()
```

Границы Ctags · строки 124–125

```
125 Пустое тело функции.
```

<a id="sym-2027894"></a>

## absl::base_internal::SchedulingGuard::ScopedEnable::~ScopedEnable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h, строка 126 · function

```
absl::base_internal::SchedulingGuard::ScopedEnable::~ScopedEnable()
```

Передаёт управление ABSL_RAW_CHECK с аргументами scheduling_disabled_depth_ == 0, "disable unused warning". Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 126–128

```
127 Вызывает ABSL_RAW_CHECK(scheduling_disabled_depth_ == 0, "disable unused warning")
```

<a id="sym-2027895"></a>

## absl::base_internal::PrefetchT0

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 75 · prototype

```
void absl::base_internal::PrefetchT0(const void * addr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2028.md#sym-2027899) · [вариант 2](symbols-2028.md#sym-2027903) · [вариант 3](symbols-2028.md#sym-2027907)

<a id="sym-2027896"></a>

## absl::base_internal::PrefetchT1

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 76 · prototype

```
void absl::base_internal::PrefetchT1(const void * addr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2028.md#sym-2027900) · [вариант 2](symbols-2028.md#sym-2027904) · [вариант 3](symbols-2028.md#sym-2027908)

<a id="sym-2027897"></a>

## absl::base_internal::PrefetchT2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 77 · prototype

```
void absl::base_internal::PrefetchT2(const void * addr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2028.md#sym-2027901) · [вариант 2](symbols-2028.md#sym-2027905) · [вариант 3](symbols-2028.md#sym-2027909)

<a id="sym-2027898"></a>

## absl::base_internal::PrefetchNta

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 78 · prototype

```
void absl::base_internal::PrefetchNta(const void * addr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2028.md#sym-2027902) · [вариант 2](symbols-2028.md#sym-2027906) · [вариант 3](symbols-2028.md#sym-2027910)

<a id="sym-2027899"></a>

## absl::base_internal::PrefetchT0

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 93 · function

```
void absl::base_internal::PrefetchT0(const void * addr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__)
```

Передаёт управление __builtin_prefetch с аргументами addr, 0, 3. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает __builtin_prefetch(addr, 0, 3)
```

<a id="sym-2027900"></a>

## absl::base_internal::PrefetchT1

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 97 · function

```
void absl::base_internal::PrefetchT1(const void * addr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__)
```

Передаёт управление __builtin_prefetch с аргументами addr, 0, 2. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает __builtin_prefetch(addr, 0, 2)
```

<a id="sym-2027901"></a>

## absl::base_internal::PrefetchT2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 101 · function

```
void absl::base_internal::PrefetchT2(const void * addr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__)
```

Передаёт управление __builtin_prefetch с аргументами addr, 0, 1. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает __builtin_prefetch(addr, 0, 1)
```

<a id="sym-2027902"></a>

## absl::base_internal::PrefetchNta

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 105 · function

```
void absl::base_internal::PrefetchNta(const void * addr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__)
```

Передаёт управление __builtin_prefetch с аргументами addr, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает __builtin_prefetch(addr, 0, 0)
```

<a id="sym-2027903"></a>

## absl::base_internal::PrefetchT0

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 114 · function

```
void absl::base_internal::PrefetchT0(const void * addr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__) → #elif defined(ABSL_INTERNAL_HAVE_SSE)
```

AST · строки 114–116

```
115 Вызывает _mm_prefetch(reinterpret_cast<const char*>(addr), _MM_HINT_T0)
```

<a id="sym-2027904"></a>

## absl::base_internal::PrefetchT1

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 117 · function

```
void absl::base_internal::PrefetchT1(const void * addr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__) → #elif defined(ABSL_INTERNAL_HAVE_SSE)
```

AST · строки 117–119

```
118 Вызывает _mm_prefetch(reinterpret_cast<const char*>(addr), _MM_HINT_T1)
```

<a id="sym-2027905"></a>

## absl::base_internal::PrefetchT2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 120 · function

```
void absl::base_internal::PrefetchT2(const void * addr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__) → #elif defined(ABSL_INTERNAL_HAVE_SSE)
```

AST · строки 120–122

```
121 Вызывает _mm_prefetch(reinterpret_cast<const char*>(addr), _MM_HINT_T2)
```

<a id="sym-2027906"></a>

## absl::base_internal::PrefetchNta

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 123 · function

```
void absl::base_internal::PrefetchNta(const void * addr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__) → #elif defined(ABSL_INTERNAL_HAVE_SSE)
```

AST · строки 123–125

```
124 Вызывает _mm_prefetch(reinterpret_cast<const char*>(addr), _MM_HINT_NTA)
```

<a id="sym-2027907"></a>

## absl::base_internal::PrefetchT0

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 128 · function

```
void absl::base_internal::PrefetchT0(const void *)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__) → #elif defined(ABSL_INTERNAL_HAVE_SSE) → #else
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-2027908"></a>

## absl::base_internal::PrefetchT1

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 129 · function

```
void absl::base_internal::PrefetchT1(const void *)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__) → #elif defined(ABSL_INTERNAL_HAVE_SSE) → #else
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-2027909"></a>

## absl::base_internal::PrefetchT2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 130 · function

```
void absl::base_internal::PrefetchT2(const void *)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__) → #elif defined(ABSL_INTERNAL_HAVE_SSE) → #else
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-2027910"></a>

## absl::base_internal::PrefetchNta

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/prefetch.h, строка 131 · function

```
void absl::base_internal::PrefetchNta(const void *)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_BASE_INTERNAL_PREFETCH_H_
#if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__) → #elif defined(ABSL_INTERNAL_HAVE_SSE) → #else
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-2027911"></a>

## absl::raw_log_internal::RawLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/raw_logging.h, строка 108 · prototype

```
void absl::raw_log_internal::RawLog(absl::LogSeverity severity,const char * file,int line,const char * format,...)
```

Комментарий исходника

```
Helper function to implement ABSL_RAW_LOG
Logs format... at "severity" level, reporting it
as called from file:line.
This does not allocate memory or acquire locks.
```

<a id="sym-2027912"></a>

## absl::raw_log_internal::AsyncSignalSafeWriteToStderr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/raw_logging.h, строка 113 · prototype

```
void absl::raw_log_internal::AsyncSignalSafeWriteToStderr(const char * s,size_t len)
```

Комментарий исходника

```
Writes the provided buffer directly to stderr, in a signal-safe, low-level
manner.
```

<a id="sym-2027913"></a>

## absl::raw_log_internal::Basename

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/raw_logging.h, строка 118 · function

```
const char * absl::raw_log_internal::Basename(const char * fname,int offset)
```

AST · строки 118–122

```
119 Возвращает offset == 0 || fname[offset - 1] == '/' || fname[offset - 1] == '\\' ? fname + offset : Basename(fname, offset - 1)
```

<a id="sym-2027914"></a>

## absl::raw_log_internal::RawLoggingFullySupported

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/raw_logging.h, строка 130 · prototype

```
bool absl::raw_log_internal::RawLoggingFullySupported()
```

Комментарий исходника

```
For testing only.
Returns true if raw logging is fully supported. When it is not
fully supported, no messages will be emitted, but a log at FATAL
severity will cause an abort.

TODO(gfalcon): Come up with a better name for this method.
```

<a id="sym-2027915"></a>

## absl::raw_log_internal::RegisterLogFilterAndPrefixHook

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/raw_logging.h, строка 187 · prototype

```
void absl::raw_log_internal::RegisterLogFilterAndPrefixHook(LogFilterAndPrefixHook func)
```

Комментарий исходника

```
Registers hooks of the above types.  Only a single hook of each type may be
registered.  It is an error to call these functions multiple times with
different input arguments.

These functions are safe to call at any point during initialization; they do
not block or malloc, and are async-signal safe.
```

<a id="sym-2027916"></a>

## absl::raw_log_internal::RegisterAbortHook

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/raw_logging.h, строка 188 · prototype

```
void absl::raw_log_internal::RegisterAbortHook(AbortHook func)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027917"></a>

## absl::raw_log_internal::RegisterInternalLogFunction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/raw_logging.h, строка 189 · prototype

```
void absl::raw_log_internal::RegisterInternalLogFunction(InternalLogFunction func)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027918"></a>

## absl::base_internal::ScopedSetEnv::ScopedSetEnv

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/scoped_set_env.h, строка 30 · prototype

```
absl::base_internal::ScopedSetEnv::ScopedSetEnv(const char * var_name,const char * new_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027919"></a>

## absl::base_internal::ScopedSetEnv::~ScopedSetEnv

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/scoped_set_env.h, строка 31 · prototype

```
absl::base_internal::ScopedSetEnv::~ScopedSetEnv()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027920"></a>

## absl::base_internal::SpinLock::SpinLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 50 · function

```
absl::base_internal::SpinLock::SpinLock()
```

AST · строки 50–52

```
50 Инициализирует — : lockword_(kSpinLockCooperative)
51 Вызывает ABSL_TSAN_MUTEX_CREATE(this, __tsan_mutex_not_static)
```

<a id="sym-2027921"></a>

## absl::base_internal::SpinLock::SpinLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 56 · prototype

```
absl::base_internal::SpinLock::SpinLock(base_internal::SchedulingMode mode)
```

Комментарий исходника

```
Constructors that allow non-cooperative spinlocks to be created for use
inside thread schedulers.  Normal clients should not use these.
```

<a id="sym-2027922"></a>

## absl::base_internal::SpinLock::SpinLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 59 · function

```
absl::base_internal::SpinLock::SpinLock(absl::ConstInitType,base_internal::SchedulingMode mode)
```

AST · строки 59–60

```
60 Инициализирует — : lockword_(IsCooperative(mode) ? kSpinLockCooperative : 0)
60 Пустое тело функции.
```

<a id="sym-2027923"></a>

## absl::base_internal::SpinLock::~SpinLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 66 · function

```
absl::base_internal::SpinLock::~SpinLock()
```

Передаёт управление ABSL_TSAN_MUTEX_DESTROY с аргументами this, __tsan_mutex_not_static. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает ABSL_TSAN_MUTEX_DESTROY(this, __tsan_mutex_not_static)
```

<a id="sym-2027924"></a>

## absl::base_internal::SpinLock::~SpinLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 68 · prototype

```
absl::base_internal::SpinLock::~SpinLock()
```

[Разбор связанной реализации](symbols-2028.md#sym-2027923)

<a id="sym-2027925"></a>

## absl::base_internal::SpinLock::Lock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 72 · function

```
void absl::base_internal::SpinLock::Lock()
```

Границы Ctags · строки 72–78

```
73 Вызывает ABSL_TSAN_MUTEX_PRE_LOCK(this, 0)
74 Если (!TryLockImpl())
75   Вызывает SlowLock()
77 Вызывает ABSL_TSAN_MUTEX_POST_LOCK(this, 0, 0)
```

<a id="sym-2027926"></a>

## absl::base_internal::SpinLock::TryLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 84 · function

```
bool absl::base_internal::SpinLock::TryLock()
```

Границы Ctags · строки 84–91

```
85 Вызывает ABSL_TSAN_MUTEX_PRE_LOCK(this, __tsan_mutex_try_lock)
86 Объявляет — bool res = TryLockImpl();
87 Вызывает ABSL_TSAN_MUTEX_POST_LOCK( this, __tsan_mutex_try_lock | (res ? 0 : __tsan_mutex_try_lock_failed), 0)
90 Возвращает res
```

<a id="sym-2027927"></a>

## absl::base_internal::SpinLock::Unlock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 94 · function

```
void absl::base_internal::SpinLock::Unlock()
```

Границы Ctags · строки 94–110

```
95 Вызывает ABSL_TSAN_MUTEX_PRE_UNLOCK(this, 0)
96 Объявляет — uint32_t lock_value = lockword_.load(std::memory_order_relaxed);
97 Записывает в lock_value значение lockword_.exchange(lock_value & kSpinLockCooperative, std::memory_order_release)
100 Если ((lock_value & kSpinLockDisabledScheduling) != 0)
101   Вызывает base_internal::SchedulingGuard::EnableRescheduling(true)
103 Если ((lock_value & kWaitTimeMask) != 0)
107   Вызывает SlowUnlock(lock_value)
109 Вызывает ABSL_TSAN_MUTEX_POST_UNLOCK(this, 0)
```

<a id="sym-2027928"></a>

## absl::base_internal::SpinLock::IsHeld

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 115 · function

```
bool absl::base_internal::SpinLock::IsHeld() const
```

AST · строки 115–117

```
116 Возвращает (lockword_.load(std::memory_order_relaxed) & kSpinLockHeld) != 0
```

<a id="sym-2027929"></a>

## absl::base_internal::SpinLock::AssertHeld

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 121 · function

```
void absl::base_internal::SpinLock::AssertHeld() const
```

Границы Ctags · строки 121–125

```
122 Если (!IsHeld())
123   Вызывает ABSL_RAW_LOG(FATAL, "thread should hold the lock on SpinLock")
```

<a id="sym-2027930"></a>

## absl::base_internal::SpinLock::EncodeWaitCycles

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 132 · prototype

```
uint32_t absl::base_internal::SpinLock::EncodeWaitCycles(int64_t wait_start_time,int64_t wait_end_time)
```

Комментарий исходника

```
Store number of cycles between wait_start_time and wait_end_time in a
lock value.
```

<a id="sym-2027931"></a>

## absl::base_internal::SpinLock::DecodeWaitCycles

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 136 · prototype

```
int64_t absl::base_internal::SpinLock::DecodeWaitCycles(uint32_t lock_value)
```

Комментарий исходника

```
Extract number of wait cycles in a lock value.
```

<a id="sym-2027932"></a>

## absl::base_internal::SpinLock::IsCooperative

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 169 · function

```
bool absl::base_internal::SpinLock::IsCooperative(base_internal::SchedulingMode scheduling_mode)
```

Результат определяет оператор == для левого операнда scheduling_mode и правого операнда base_internal::SCHEDULE_COOPERATIVE_AND_KERNEL.

AST · строки 169–172

```
171 Возвращает scheduling_mode == base_internal::SCHEDULE_COOPERATIVE_AND_KERNEL
```

<a id="sym-2027933"></a>

## absl::base_internal::SpinLock::TryLockInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 174 · prototype

```
uint32_t absl::base_internal::SpinLock::TryLockInternal(uint32_t lock_value,uint32_t wait_cycles)
```

[Разбор связанной реализации](symbols-2028.md#sym-2027945)

<a id="sym-2027934"></a>

## absl::base_internal::SpinLock::SlowLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 175 · prototype

```
void absl::base_internal::SpinLock::SlowLock()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 75](symbols-2028.md#sym-2027925)

<a id="sym-2027935"></a>

## absl::base_internal::SpinLock::SlowUnlock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 176 · prototype

```
void absl::base_internal::SpinLock::SlowUnlock(uint32_t lock_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 107](symbols-2028.md#sym-2027927)

<a id="sym-2027936"></a>

## absl::base_internal::SpinLock::SpinLoop

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 177 · prototype

```
uint32_t absl::base_internal::SpinLock::SpinLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027937"></a>

## absl::base_internal::SpinLock::TryLockImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 179 · function

```
bool absl::base_internal::SpinLock::TryLockImpl()
```

AST · строки 179–182

```
180 Объявляет — uint32_t lock_value = lockword_.load(std::memory_order_relaxed);
181 Возвращает (TryLockInternal(lock_value, 0) & kSpinLockHeld) == 0
```

<a id="sym-2027938"></a>

## absl::base_internal::SpinLock::SpinLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 186 · prototype

```
absl::base_internal::SpinLock::SpinLock(const SpinLock &)
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027939"></a>

## absl::base_internal::SpinLock::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 187 · prototype

```
SpinLock & absl::base_internal::SpinLock::operator =(const SpinLock &)
```

Явное объявление · строки 187–187

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027940"></a>

## absl::base_internal::SpinLockHolder::ABSL_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 194 · function

```
SpinLock * l absl::base_internal::SpinLockHolder::ABSL_EXCLUSIVE_LOCK_FUNCTION(l)
```

AST · строки 194–197

```
195 Инициализирует — : lock_(l)
196 Вызывает l->Lock()
```

<a id="sym-2027941"></a>

## absl::base_internal::SpinLockHolder::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 198 · function

```
~SpinLockHolder () absl::base_internal::SpinLockHolder::ABSL_UNLOCK_FUNCTION()
```

Передаёт управление lock_->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает lock_->Unlock()
```

<a id="sym-2027942"></a>

## absl::base_internal::SpinLockHolder::SpinLockHolder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 200 · prototype

```
absl::base_internal::SpinLockHolder::SpinLockHolder(const SpinLockHolder &)
```

Явное объявление · строки 200–200

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027943"></a>

## absl::base_internal::SpinLockHolder::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 201 · prototype

```
SpinLockHolder & absl::base_internal::SpinLockHolder::operator =(const SpinLockHolder &)
```

Явное объявление · строки 201–201

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2027944"></a>

## absl::base_internal::RegisterSpinLockProfiler

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 214 · prototype

```
void absl::base_internal::RegisterSpinLockProfiler(void (* fn)(const void * lock,int64_t wait_cycles))
```

Комментарий исходника

```
Register a hook for profiling support.

The function pointer registered here will be called whenever a spinlock is
contended.  The callback is given an opaque handle to the contended spinlock
and the number of wait cycles.  This is thread-safe, but only a single
profiler can be registered.  It is an error to call this function multiple
times with different arguments.
```

<a id="sym-2027945"></a>

## absl::base_internal::SpinLock::TryLockInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock.h, строка 223 · function

```
uint32_t absl::base_internal::SpinLock::TryLockInternal(uint32_t lock_value,uint32_t wait_cycles)
```

AST · строки 223–246

```
225 Если ((lock_value & kSpinLockHeld) != 0)
226   Возвращает lock_value
229 Объявляет — uint32_t sched_disabled_bit = 0;
230 Если ((lock_value & kSpinLockCooperative) == 0)
233   Если (base_internal::SchedulingGuard::DisableRescheduling())
234     Записывает в sched_disabled_bit значение kSpinLockDisabledScheduling
238 Если (!lockword_.compare_exchange_strong( lock_value, kSpinLockHeld | lock_value | wait_cycles | sched_disabled_bit, std::memory_order_acquire, std::memory_order_relaxed))
242   Вызывает base_internal::SchedulingGuard::EnableRescheduling(sched_disabled_bit != 0)
245 Возвращает lock_value
```

<a id="sym-2027946"></a>

## absl::base_internal::SpinLockWait

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock_wait.h, строка 44 · prototype

```
uint32_t absl::base_internal::SpinLockWait(std::atomic<uint32_t> * w,int n,const SpinLockWaitTransition trans[],SchedulingMode scheduling_mode)
```

Комментарий исходника

```
Wait until *w can transition from trans[i].from to trans[i].to for some i
satisfying 0<=i<n && trans[i].done, atomically make the transition,
then return the old value of *w.   Make any other atomic transitions
where !trans[i].done, but continue waiting.

Wakeups for threads blocked on SpinLockWait do not respect priorities.
```

<a id="sym-2027947"></a>

## absl::base_internal::SpinLockWake

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock_wait.h, строка 52 · prototype

```
void absl::base_internal::SpinLockWake(std::atomic<uint32_t> * w,bool all)
```

[Разбор связанной реализации](symbols-2028.md#sym-2027952)

Комментарий исходника

```
If possible, wake some thread that has called SpinLockDelay(w, ...). If `all`
is true, wake all such threads. On some systems, this may be a no-op; on
those systems, threads calling SpinLockDelay() will always wake eventually
even if SpinLockWake() is never called.
```

<a id="sym-2027948"></a>

## absl::base_internal::SpinLockDelay

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock_wait.h, строка 58 · prototype

```
void absl::base_internal::SpinLockDelay(std::atomic<uint32_t> * w,uint32_t value,int loop,base_internal::SchedulingMode scheduling_mode)
```

Комментарий исходника

```
Wait for an appropriate spin delay on iteration "loop" of a
spin loop on location *w, whose previously observed value was "value".
SpinLockDelay() may do nothing, may yield the CPU, may sleep a clock tick,
or may wait for a call to SpinLockWake(w).
```

<a id="sym-2027949"></a>

## absl::base_internal::SpinLockSuggestedDelayNS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock_wait.h, строка 63 · prototype

```
int absl::base_internal::SpinLockSuggestedDelayNS(int loop)
```

Комментарий исходника

```
Helper used by AbslInternalSpinLockDelay.
Returns a suggested delay in nanoseconds for iteration number "loop".
```

<a id="sym-2027950"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock_wait.h, строка 76 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalSpinLockWake)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2027951"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock_wait.h, строка 78 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalSpinLockDelay)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2027952"></a>

## absl::base_internal::SpinLockWake

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock_wait.h, строка 83 · function

```
void absl::base_internal::SpinLockWake(std::atomic<uint32_t> * w,bool all)
```

Границы Ctags · строки 83–86

```
85 Вызывает ABSL_INTERNAL_C_SYMBOL(AbslInternalSpinLockWake)(w, all)
```

<a id="sym-2027953"></a>

## absl::base_internal::SpinLockDelay

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/spinlock_wait.h, строка 88 · function

```
void absl::base_internal::SpinLockDelay(std::atomic<uint32_t> * w,uint32_t value,int loop,absl::base_internal::SchedulingMode scheduling_mode)
```

Границы Ctags · строки 88–93

```
91 Вызывает ABSL_INTERNAL_C_SYMBOL(AbslInternalSpinLockDelay) (w, value, loop, scheduling_mode)
```

<a id="sym-2027954"></a>

## absl::base_internal::StrError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/strerror.h, строка 33 · prototype

```
std::string absl::base_internal::StrError(int errnum)
```

Комментарий исходника

```
A portable and thread-safe alternative to C89's `strerror`.

The C89 specification of `strerror` is not suitable for use in a
multi-threaded application as the returned string may be changed by calls to
`strerror` from another thread.  The many non-stdlib alternatives differ
enough in their names, availability, and semantics to justify this wrapper
around them.  `errno` will not be modified by a call to `absl::StrError`.
```

<a id="sym-2027955"></a>

## absl::base_internal::NominalCPUFrequency

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/sysinfo.h, строка 43 · prototype

```
double absl::base_internal::NominalCPUFrequency()
```

Комментарий исходника

```
Nominal core processor cycles per second of each processor.   This is _not_
necessarily the frequency of the CycleClock counter (see cycleclock.h)
Thread-safe.
```

<a id="sym-2027956"></a>

## absl::base_internal::NumCPUs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/sysinfo.h, строка 46 · prototype

```
int absl::base_internal::NumCPUs()
```

Комментарий исходника

```
Number of logical processors (hyperthreads) in system. Thread-safe.
```

<a id="sym-2027957"></a>

## absl::base_internal::GetTID

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/sysinfo.h, строка 61 · prototype

```
pid_t absl::base_internal::GetTID()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027958"></a>

## absl::base_internal::GetCachedTID

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/sysinfo.h, строка 68 · prototype

```
pid_t absl::base_internal::GetCachedTID()
```

Комментарий исходника

```
Like GetTID(), but caches the result in thread-local storage in order
to avoid unnecessary system calls. Note that there are some cases where
one must call through to GetTID directly, which is why this exists as a
separate function. For example, GetCachedTID() is not safe to call in
an asynchronous signal-handling context nor right after a call to fork().
```

<a id="sym-2027959"></a>

## absl::base_internal::PerThreadSynch::thread_identity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/thread_identity.h, строка 61 · function

```
ThreadIdentity * absl::base_internal::PerThreadSynch::thread_identity()
```

AST · строки 61–63

```
62 Возвращает reinterpret_cast<ThreadIdentity*>(this)
```

<a id="sym-2027960"></a>

## absl::base_internal::CurrentThreadIdentityIfPresent

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/thread_identity.h, строка 173 · prototype

```
ThreadIdentity * absl::base_internal::CurrentThreadIdentityIfPresent()
```

[Разбор связанной реализации](symbols-2028.md#sym-2027963)

Комментарий исходника

```
Returns the ThreadIdentity object representing the calling thread; guaranteed
to be unique for its lifetime.  The returned object will remain valid for the
program's lifetime; although it may be re-assigned to a subsequent thread.
If one does not exist, return nullptr instead.

Does not malloc(*), and is async-signal safe.
[*] Technically pthread_setspecific() does malloc on first use; however this
is handled internally within tcmalloc's initialization already.

New ThreadIdentity objects can be constructed and associated with a thread
by calling GetOrCreateCurrentThreadIdentity() in per-thread-sem.h.
```

<a id="sym-2027961"></a>

## absl::base_internal::SetCurrentThreadIdentity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/thread_identity.h, строка 180 · prototype

```
void absl::base_internal::SetCurrentThreadIdentity(ThreadIdentity * identity,ThreadIdentityReclaimerFunction reclaimer)
```

Комментарий исходника

```
Sets the current thread identity to the given value.  'reclaimer' is a
pointer to the global function for cleaning up instances on thread
destruction.
```

<a id="sym-2027962"></a>

## absl::base_internal::ClearCurrentThreadIdentity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/thread_identity.h, строка 186 · prototype

```
void absl::base_internal::ClearCurrentThreadIdentity()
```

Комментарий исходника

```
Removes the currently associated ThreadIdentity from the running thread.
This must be called from inside the ThreadIdentityReclaimerFunction, and only
from that function.
```

<a id="sym-2027963"></a>

## absl::base_internal::CurrentThreadIdentityIfPresent

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/thread_identity.h, строка 251 · function

```
ThreadIdentity * absl::base_internal::CurrentThreadIdentityIfPresent()
```

AST · строки 251–253

```
252 Возвращает thread_identity_ptr
```

<a id="sym-2027964"></a>

## absl::base_internal::ThrowStdLogicError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 42 · prototype

```
void absl::base_internal::ThrowStdLogicError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027965"></a>

## absl::base_internal::ThrowStdLogicError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 43 · prototype

```
void absl::base_internal::ThrowStdLogicError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027966"></a>

## absl::base_internal::ThrowStdInvalidArgument

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 44 · prototype

```
void absl::base_internal::ThrowStdInvalidArgument(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027967"></a>

## absl::base_internal::ThrowStdInvalidArgument

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 45 · prototype

```
void absl::base_internal::ThrowStdInvalidArgument(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027968"></a>

## absl::base_internal::ThrowStdDomainError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 46 · prototype

```
void absl::base_internal::ThrowStdDomainError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027969"></a>

## absl::base_internal::ThrowStdDomainError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 47 · prototype

```
void absl::base_internal::ThrowStdDomainError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027970"></a>

## absl::base_internal::ThrowStdLengthError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 48 · prototype

```
void absl::base_internal::ThrowStdLengthError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027971"></a>

## absl::base_internal::ThrowStdLengthError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 49 · prototype

```
void absl::base_internal::ThrowStdLengthError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027972"></a>

## absl::base_internal::ThrowStdOutOfRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 50 · prototype

```
void absl::base_internal::ThrowStdOutOfRange(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027973"></a>

## absl::base_internal::ThrowStdOutOfRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 51 · prototype

```
void absl::base_internal::ThrowStdOutOfRange(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027974"></a>

## absl::base_internal::ThrowStdRuntimeError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 52 · prototype

```
void absl::base_internal::ThrowStdRuntimeError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027975"></a>

## absl::base_internal::ThrowStdRuntimeError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 53 · prototype

```
void absl::base_internal::ThrowStdRuntimeError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027976"></a>

## absl::base_internal::ThrowStdRangeError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 54 · prototype

```
void absl::base_internal::ThrowStdRangeError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027977"></a>

## absl::base_internal::ThrowStdRangeError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 55 · prototype

```
void absl::base_internal::ThrowStdRangeError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027978"></a>

## absl::base_internal::ThrowStdOverflowError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 56 · prototype

```
void absl::base_internal::ThrowStdOverflowError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027979"></a>

## absl::base_internal::ThrowStdOverflowError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 57 · prototype

```
void absl::base_internal::ThrowStdOverflowError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027980"></a>

## absl::base_internal::ThrowStdUnderflowError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 58 · prototype

```
void absl::base_internal::ThrowStdUnderflowError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027981"></a>

## absl::base_internal::ThrowStdUnderflowError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 59 · prototype

```
void absl::base_internal::ThrowStdUnderflowError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2027982"></a>

## absl::base_internal::ThrowStdBadFunctionCall

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 61 · prototype

```
void absl::base_internal::ThrowStdBadFunctionCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027983"></a>

## absl::base_internal::ThrowStdBadAlloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/throw_delegate.h, строка 62 · prototype

```
void absl::base_internal::ThrowStdBadAlloc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2027984"></a>

## absl::base_internal::UnalignedLoad16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/unaligned_access.h, строка 38 · function

```
uint16_t absl::base_internal::UnalignedLoad16(const void * p)
```

AST · строки 38–42

```
39 Объявляет — uint16_t t;
40 Вызывает memcpy(&t, p, sizeof t)
41 Возвращает t
```

<a id="sym-2027985"></a>

## absl::base_internal::UnalignedLoad32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/unaligned_access.h, строка 44 · function

```
uint32_t absl::base_internal::UnalignedLoad32(const void * p)
```

AST · строки 44–48

```
45 Объявляет — uint32_t t;
46 Вызывает memcpy(&t, p, sizeof t)
47 Возвращает t
```

<a id="sym-2027986"></a>

## absl::base_internal::UnalignedLoad64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/unaligned_access.h, строка 50 · function

```
uint64_t absl::base_internal::UnalignedLoad64(const void * p)
```

AST · строки 50–54

```
51 Объявляет — uint64_t t;
52 Вызывает memcpy(&t, p, sizeof t)
53 Возвращает t
```

<a id="sym-2027987"></a>

## absl::base_internal::UnalignedStore16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/unaligned_access.h, строка 56 · function

```
void absl::base_internal::UnalignedStore16(void * p,uint16_t v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-2027988"></a>

## absl::base_internal::UnalignedStore32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/unaligned_access.h, строка 58 · function

```
void absl::base_internal::UnalignedStore32(void * p,uint32_t v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-2027989"></a>

## absl::base_internal::UnalignedStore64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/unaligned_access.h, строка 60 · function

```
void absl::base_internal::UnalignedStore64(void * p,uint64_t v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-2027990"></a>

## absl::base_internal::UnscaledCycleClock::UnscaledCycleClock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/unscaledcycleclock.h, строка 62 · prototype

```
absl::base_internal::UnscaledCycleClock::UnscaledCycleClock()
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2027991"></a>

## absl::base_internal::UnscaledCycleClock::Now

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/unscaledcycleclock.h, строка 66 · prototype

```
int64_t absl::base_internal::UnscaledCycleClock::Now()
```

[Разбор связанной реализации](symbols-2028.md#sym-2027993)

Комментарий исходника

```
Return the value of a cycle counter that counts at a rate that is
approximately constant.
```

<a id="sym-2027992"></a>

## absl::base_internal::UnscaledCycleClock::Frequency

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/unscaledcycleclock.h, строка 72 · prototype

```
double absl::base_internal::UnscaledCycleClock::Frequency()
```

Комментарий исходника

```
Return the how much UnscaledCycleClock::Now() increases per second.
This is not necessarily the core CPU clock frequency.
It may be the nominal value report by the kernel, rather than a measured
value.
```

<a id="sym-2027993"></a>

## absl::base_internal::UnscaledCycleClock::Now

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/internal/unscaledcycleclock.h, строка 82 · function

```
int64_t absl::base_internal::UnscaledCycleClock::Now()
```

AST · строки 82–86

```
83 Объявляет — uint64_t low, high;
84 Операция — __asm__ volatile("rdtsc" : "=a"(low), "=d"(high))
85 Возвращает static_cast<int64_t>((high << 32) | low)
```

<a id="sym-2027994"></a>

## absl::LogSeverities

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/log_severity.h, строка 80 · function

```
std::array<absl::LogSeverity,4> absl::LogSeverities()
```

AST · строки 80–83

```
81 Возвращает {{absl::LogSeverity::kInfo, absl::LogSeverity::kWarning, absl::LogSeverity::kError, absl::LogSeverity::kFatal}}
```

<a id="sym-2027995"></a>

## absl::LogSeverityName

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/log_severity.h, строка 89 · function

```
const char * absl::LogSeverityName(absl::LogSeverity s)
```

AST · строки 89–97

```
90 Возвращает s == absl::LogSeverity::kInfo ? "INFO" : s == absl::LogSeverity::kWarning ? "WARNING" : s == absl::LogSeverity::kError ? "ERROR" : s == absl::LogSeverity::kFatal ? "FATAL" : "UNKNOWN"
```

<a id="sym-2027996"></a>

## absl::NormalizeLogSeverity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/log_severity.h, строка 103 · function

```
absl::LogSeverity absl::NormalizeLogSeverity(absl::LogSeverity s)
```

AST · строки 103–107

```
104 Возвращает s < absl::LogSeverity::kInfo ? absl::LogSeverity::kInfo : s > absl::LogSeverity::kFatal ? absl::LogSeverity::kError : s
```

<a id="sym-2027997"></a>

## absl::NormalizeLogSeverity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/log_severity.h, строка 108 · function

```
absl::LogSeverity absl::NormalizeLogSeverity(int s)
```

AST · строки 108–110

```
109 Возвращает absl::NormalizeLogSeverity(static_cast<absl::LogSeverity>(s))
```

<a id="sym-2027998"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/log_severity.h, строка 116 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,absl::LogSeverity s)
```

Комментарий исходника

```
operator<<

The exact representation of a streamed `absl::LogSeverity` is deliberately
unspecified; do not rely on it.
```

<a id="sym-2027999"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/log_severity.h, строка 131 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,absl::LogSeverityAtLeast s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028000"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/log_severity.h, строка 146 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,absl::LogSeverityAtMost s)
```

Реализация для этой записи пока не установлена.

