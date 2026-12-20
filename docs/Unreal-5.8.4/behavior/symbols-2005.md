# Записи 2004001–2005000

[По модулям](README.md) · [Предыдущий том](symbols-2004.md) · [Следующий том](symbols-2006.md)

<a id="sym-2004001"></a>

## webrtc::RtcEventAudioPlayout::RtcEventAudioPlayout

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 45 · prototype

```
webrtc::RtcEventAudioPlayout::RtcEventAudioPlayout(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004002"></a>

## webrtc::RtcEventAudioPlayout::~RtcEventAudioPlayout

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 46 · prototype

```
webrtc::RtcEventAudioPlayout::~RtcEventAudioPlayout()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004003"></a>

## webrtc::RtcEventAudioPlayout::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 48 · function

```
Type webrtc::RtcEventAudioPlayout::GetType() const
```

AST · строки 48–48

```
48 Возвращает kType
```

<a id="sym-2004004"></a>

## webrtc::RtcEventAudioPlayout::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 49 · function

```
bool webrtc::RtcEventAudioPlayout::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-2004005"></a>

## webrtc::RtcEventAudioPlayout::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 51 · prototype

```
std::unique_ptr<RtcEventAudioPlayout> webrtc::RtcEventAudioPlayout::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004006"></a>

## webrtc::RtcEventAudioPlayout::ssrc

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 53 · function

```
uint32_t webrtc::RtcEventAudioPlayout::ssrc() const
```

AST · строки 53–53

```
53 Возвращает ssrc_
```

<a id="sym-2004007"></a>

## webrtc::RtcEventAudioPlayout::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 55 · function

```
std::string webrtc::RtcEventAudioPlayout::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

Возвращает результат RtcEventAudioPlayout::definition_.EncodeBatch с аргументами batch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает RtcEventAudioPlayout::definition_.EncodeBatch(batch)
```

<a id="sym-2004008"></a>

## webrtc::RtcEventAudioPlayout::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 59 · function

```
RtcEventLogParseStatus webrtc::RtcEventAudioPlayout::Parse(absl::string_view encoded_bytes,bool batched,std::map<uint32_t,std::vector<LoggedAudioPlayoutEvent>> & output)
```

AST · строки 59–70

```
63 Объявляет — std::vector<LoggedAudioPlayoutEvent> temp_output;
64 Объявляет — auto status = RtcEventAudioPlayout::definition_.ParseBatch( encoded_bytes, batched, temp_output);
66 Перебор — for (const LoggedAudioPlayoutEvent& event : temp_output)
67   Вызывает output[event.ssrc].push_back(event)
69 Возвращает status
```

<a id="sym-2004009"></a>

## webrtc::RtcEventAudioPlayout::RtcEventAudioPlayout

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_playout.h, строка 73 · prototype

```
webrtc::RtcEventAudioPlayout::RtcEventAudioPlayout(const RtcEventAudioPlayout & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004010"></a>

## webrtc::LoggedAudioRecvConfig::LoggedAudioRecvConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 27 · prototype

```
webrtc::LoggedAudioRecvConfig::LoggedAudioRecvConfig()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004011"></a>

## webrtc::LoggedAudioRecvConfig::LoggedAudioRecvConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 28 · function

```
webrtc::LoggedAudioRecvConfig::LoggedAudioRecvConfig(Timestamp timestamp,const rtclog::StreamConfig config)
```

AST · строки 28–29

```
29 Инициализирует — : timestamp(timestamp), config(config)
29 Пустое тело функции.
```

<a id="sym-2004012"></a>

## webrtc::LoggedAudioRecvConfig::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 31 · function

```
int64_t webrtc::LoggedAudioRecvConfig::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает timestamp.us()
```

<a id="sym-2004013"></a>

## webrtc::LoggedAudioRecvConfig::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 32 · function

```
int64_t webrtc::LoggedAudioRecvConfig::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает timestamp.ms()
```

<a id="sym-2004014"></a>

## webrtc::LoggedAudioRecvConfig::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 33 · function

```
Timestamp webrtc::LoggedAudioRecvConfig::log_time() const
```

AST · строки 33–33

```
33 Возвращает timestamp
```

<a id="sym-2004015"></a>

## webrtc::RtcEventAudioReceiveStreamConfig::RtcEventAudioReceiveStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 43 · prototype

```
webrtc::RtcEventAudioReceiveStreamConfig::RtcEventAudioReceiveStreamConfig(std::unique_ptr<rtclog::StreamConfig> config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004016"></a>

## webrtc::RtcEventAudioReceiveStreamConfig::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 47 · function

```
Type webrtc::RtcEventAudioReceiveStreamConfig::GetType() const
```

AST · строки 47–47

```
47 Возвращает kType
```

<a id="sym-2004017"></a>

## webrtc::RtcEventAudioReceiveStreamConfig::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 48 · function

```
bool webrtc::RtcEventAudioReceiveStreamConfig::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-2004018"></a>

## webrtc::RtcEventAudioReceiveStreamConfig::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 50 · prototype

```
std::unique_ptr<RtcEventAudioReceiveStreamConfig> webrtc::RtcEventAudioReceiveStreamConfig::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004019"></a>

## webrtc::RtcEventAudioReceiveStreamConfig::config

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 52 · function

```
const rtclog::StreamConfig & webrtc::RtcEventAudioReceiveStreamConfig::config() const
```

Границы Ctags · строки 52–52

```
52 Возвращает *config_
```

<a id="sym-2004020"></a>

## webrtc::RtcEventAudioReceiveStreamConfig::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 54 · function

```
std::string webrtc::RtcEventAudioReceiveStreamConfig::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 54–57

```
56 Возвращает ""
```

<a id="sym-2004021"></a>

## webrtc::RtcEventAudioReceiveStreamConfig::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 59 · function

```
RtcEventLogParseStatus webrtc::RtcEventAudioReceiveStreamConfig::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedAudioRecvConfig> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–65

```
64 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004022"></a>

## webrtc::RtcEventAudioReceiveStreamConfig::RtcEventAudioReceiveStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_receive_stream_config.h, строка 68 · prototype

```
webrtc::RtcEventAudioReceiveStreamConfig::RtcEventAudioReceiveStreamConfig(const RtcEventAudioReceiveStreamConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004023"></a>

## webrtc::LoggedAudioSendConfig::LoggedAudioSendConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 26 · prototype

```
webrtc::LoggedAudioSendConfig::LoggedAudioSendConfig()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004024"></a>

## webrtc::LoggedAudioSendConfig::LoggedAudioSendConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 27 · function

```
webrtc::LoggedAudioSendConfig::LoggedAudioSendConfig(Timestamp timestamp,const rtclog::StreamConfig config)
```

AST · строки 27–28

```
28 Инициализирует — : timestamp(timestamp), config(config)
28 Пустое тело функции.
```

<a id="sym-2004025"></a>

## webrtc::LoggedAudioSendConfig::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 30 · function

```
int64_t webrtc::LoggedAudioSendConfig::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает timestamp.us()
```

<a id="sym-2004026"></a>

## webrtc::LoggedAudioSendConfig::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 31 · function

```
int64_t webrtc::LoggedAudioSendConfig::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает timestamp.ms()
```

<a id="sym-2004027"></a>

## webrtc::LoggedAudioSendConfig::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 32 · function

```
Timestamp webrtc::LoggedAudioSendConfig::log_time() const
```

AST · строки 32–32

```
32 Возвращает timestamp
```

<a id="sym-2004028"></a>

## webrtc::RtcEventAudioSendStreamConfig::RtcEventAudioSendStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 42 · prototype

```
webrtc::RtcEventAudioSendStreamConfig::RtcEventAudioSendStreamConfig(std::unique_ptr<rtclog::StreamConfig> config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004029"></a>

## webrtc::RtcEventAudioSendStreamConfig::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 46 · function

```
Type webrtc::RtcEventAudioSendStreamConfig::GetType() const
```

AST · строки 46–46

```
46 Возвращает kType
```

<a id="sym-2004030"></a>

## webrtc::RtcEventAudioSendStreamConfig::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 47 · function

```
bool webrtc::RtcEventAudioSendStreamConfig::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-2004031"></a>

## webrtc::RtcEventAudioSendStreamConfig::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 49 · prototype

```
std::unique_ptr<RtcEventAudioSendStreamConfig> webrtc::RtcEventAudioSendStreamConfig::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004032"></a>

## webrtc::RtcEventAudioSendStreamConfig::config

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 51 · function

```
const rtclog::StreamConfig & webrtc::RtcEventAudioSendStreamConfig::config() const
```

Границы Ctags · строки 51–51

```
51 Возвращает *config_
```

<a id="sym-2004033"></a>

## webrtc::RtcEventAudioSendStreamConfig::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 53 · function

```
std::string webrtc::RtcEventAudioSendStreamConfig::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 53–56

```
55 Возвращает ""
```

<a id="sym-2004034"></a>

## webrtc::RtcEventAudioSendStreamConfig::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 58 · function

```
RtcEventLogParseStatus webrtc::RtcEventAudioSendStreamConfig::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedAudioSendConfig> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–64

```
63 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004035"></a>

## webrtc::RtcEventAudioSendStreamConfig::RtcEventAudioSendStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_audio_send_stream_config.h, строка 67 · prototype

```
webrtc::RtcEventAudioSendStreamConfig::RtcEventAudioSendStreamConfig(const RtcEventAudioSendStreamConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004036"></a>

## webrtc::LoggedStartEvent::LoggedStartEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 28 · prototype

```
webrtc::LoggedStartEvent::LoggedStartEvent()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004037"></a>

## webrtc::LoggedStartEvent::LoggedStartEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 30 · function

```
webrtc::LoggedStartEvent::LoggedStartEvent(Timestamp timestamp)
```

AST · строки 30–31

```
31 Инициализирует — : LoggedStartEvent(timestamp, timestamp)
31 Пустое тело функции.
```

<a id="sym-2004038"></a>

## webrtc::LoggedStartEvent::LoggedStartEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 33 · function

```
webrtc::LoggedStartEvent::LoggedStartEvent(Timestamp timestamp,Timestamp utc_start_time)
```

AST · строки 33–34

```
34 Инициализирует — : timestamp(timestamp), utc_start_time(utc_start_time)
34 Пустое тело функции.
```

<a id="sym-2004039"></a>

## webrtc::LoggedStartEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 36 · function

```
int64_t webrtc::LoggedStartEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает timestamp.us()
```

<a id="sym-2004040"></a>

## webrtc::LoggedStartEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 37 · function

```
int64_t webrtc::LoggedStartEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает timestamp.ms()
```

<a id="sym-2004041"></a>

## webrtc::LoggedStartEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 38 · function

```
Timestamp webrtc::LoggedStartEvent::log_time() const
```

AST · строки 38–38

```
38 Возвращает timestamp
```

<a id="sym-2004042"></a>

## webrtc::LoggedStartEvent::utc_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 40 · function

```
Timestamp webrtc::LoggedStartEvent::utc_time() const
```

AST · строки 40–40

```
40 Возвращает utc_start_time
```

<a id="sym-2004043"></a>

## webrtc::RtcEventBeginLog::RtcEventBeginLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 50 · prototype

```
webrtc::RtcEventBeginLog::RtcEventBeginLog(Timestamp timestamp,Timestamp utc_start_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004044"></a>

## webrtc::RtcEventBeginLog::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 53 · function

```
Type webrtc::RtcEventBeginLog::GetType() const
```

AST · строки 53–53

```
53 Возвращает kType
```

<a id="sym-2004045"></a>

## webrtc::RtcEventBeginLog::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 54 · function

```
bool webrtc::RtcEventBeginLog::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-2004046"></a>

## webrtc::RtcEventBeginLog::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 56 · prototype

```
std::string webrtc::RtcEventBeginLog::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004047"></a>

## webrtc::RtcEventBeginLog::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 58 · prototype

```
RtcEventLogParseStatus webrtc::RtcEventBeginLog::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedStartEvent> & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004048"></a>

## webrtc::RtcEventBeginLog::RtcEventBeginLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_begin_log.h, строка 63 · prototype

```
webrtc::RtcEventBeginLog::RtcEventBeginLog(const RtcEventBeginLog & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004049"></a>

## webrtc::RtcEventLogEnum::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 40 · function

```
uint64_t webrtc::RtcEventLogEnum::Encode(BandwidthUsage x)
```

AST · строки 40–53

```
41 Выбор ветви — switch (x)
42   Ветка BandwidthUsage::kBwNormal
43     Возвращает kBwNormal
44   Ветка BandwidthUsage::kBwUnderusing
45     Возвращает kBwUnderusing
46   Ветка BandwidthUsage::kBwOverusing
47     Возвращает kBwOverusing
48   Ветка BandwidthUsage::kLast
49     Вызывает RTC_DCHECK_NOTREACHED()
51 Вызывает RTC_DCHECK_NOTREACHED()
52 Возвращает std::numeric_limits<uint64_t>::max()
```

<a id="sym-2004050"></a>

## webrtc::RtcEventLogEnum::Decode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 54 · function

```
RtcEventLogParseStatusOr<BandwidthUsage> webrtc::RtcEventLogEnum::Decode(uint64_t x)
```

AST · строки 54–65

```
55 Выбор ветви — switch (x)
56   Ветка kBwNormal
57     Возвращает BandwidthUsage::kBwNormal
58   Ветка kBwUnderusing
59     Возвращает BandwidthUsage::kBwUnderusing
60   Ветка kBwOverusing
61     Возвращает BandwidthUsage::kBwOverusing
63 Возвращает RtcEventLogParseStatus::Error("Failed to decode BandwidthUsage enum", __FILE__, __LINE__)
```

<a id="sym-2004051"></a>

## webrtc::LoggedBweDelayBasedUpdate::LoggedBweDelayBasedUpdate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 69 · prototype

```
webrtc::LoggedBweDelayBasedUpdate::LoggedBweDelayBasedUpdate()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004052"></a>

## webrtc::LoggedBweDelayBasedUpdate::LoggedBweDelayBasedUpdate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 70 · function

```
webrtc::LoggedBweDelayBasedUpdate::LoggedBweDelayBasedUpdate(Timestamp timestamp,int32_t bitrate_bps,BandwidthUsage detector_state)
```

AST · строки 70–75

```
73 Инициализирует — : timestamp(timestamp), bitrate_bps(bitrate_bps), detector_state(detector_state)
75 Пустое тело функции.
```

<a id="sym-2004053"></a>

## webrtc::LoggedBweDelayBasedUpdate::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 77 · function

```
int64_t webrtc::LoggedBweDelayBasedUpdate::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает timestamp.us()
```

<a id="sym-2004054"></a>

## webrtc::LoggedBweDelayBasedUpdate::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 78 · function

```
int64_t webrtc::LoggedBweDelayBasedUpdate::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает timestamp.ms()
```

<a id="sym-2004055"></a>

## webrtc::LoggedBweDelayBasedUpdate::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 79 · function

```
Timestamp webrtc::LoggedBweDelayBasedUpdate::log_time() const
```

AST · строки 79–79

```
79 Возвращает timestamp
```

<a id="sym-2004056"></a>

## webrtc::RtcEventBweUpdateDelayBased::RtcEventBweUpdateDelayBased

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 90 · prototype

```
webrtc::RtcEventBweUpdateDelayBased::RtcEventBweUpdateDelayBased(int32_t bitrate_bps,BandwidthUsage detector_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004057"></a>

## webrtc::RtcEventBweUpdateDelayBased::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 94 · function

```
Type webrtc::RtcEventBweUpdateDelayBased::GetType() const
```

AST · строки 94–94

```
94 Возвращает kType
```

<a id="sym-2004058"></a>

## webrtc::RtcEventBweUpdateDelayBased::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 95 · function

```
bool webrtc::RtcEventBweUpdateDelayBased::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–95

```
95 Возвращает false
```

<a id="sym-2004059"></a>

## webrtc::RtcEventBweUpdateDelayBased::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 97 · prototype

```
std::unique_ptr<RtcEventBweUpdateDelayBased> webrtc::RtcEventBweUpdateDelayBased::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004060"></a>

## webrtc::RtcEventBweUpdateDelayBased::bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 99 · function

```
int32_t webrtc::RtcEventBweUpdateDelayBased::bitrate_bps() const
```

AST · строки 99–99

```
99 Возвращает bitrate_bps_
```

<a id="sym-2004061"></a>

## webrtc::RtcEventBweUpdateDelayBased::detector_state

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 100 · function

```
BandwidthUsage webrtc::RtcEventBweUpdateDelayBased::detector_state() const
```

AST · строки 100–100

```
100 Возвращает detector_state_
```

<a id="sym-2004062"></a>

## webrtc::RtcEventBweUpdateDelayBased::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 102 · function

```
std::string webrtc::RtcEventBweUpdateDelayBased::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

Возвращает результат RtcEventBweUpdateDelayBased::definition_.EncodeBatch с аргументами batch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–104

```
103 Возвращает RtcEventBweUpdateDelayBased::definition_.EncodeBatch(batch)
```

<a id="sym-2004063"></a>

## webrtc::RtcEventBweUpdateDelayBased::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 106 · function

```
RtcEventLogParseStatus webrtc::RtcEventBweUpdateDelayBased::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedBweDelayBasedUpdate> & output)
```

Возвращает результат RtcEventBweUpdateDelayBased::definition_.ParseBatch с аргументами encoded_bytes, batched, output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–112

```
110 Возвращает RtcEventBweUpdateDelayBased::definition_.ParseBatch(encoded_bytes, batched, output)
```

<a id="sym-2004064"></a>

## webrtc::RtcEventBweUpdateDelayBased::RtcEventBweUpdateDelayBased

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_delay_based.h, строка 115 · prototype

```
webrtc::RtcEventBweUpdateDelayBased::RtcEventBweUpdateDelayBased(const RtcEventBweUpdateDelayBased & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004065"></a>

## webrtc::LoggedBweLossBasedUpdate::LoggedBweLossBasedUpdate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 28 · prototype

```
webrtc::LoggedBweLossBasedUpdate::LoggedBweLossBasedUpdate()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004066"></a>

## webrtc::LoggedBweLossBasedUpdate::LoggedBweLossBasedUpdate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 29 · function

```
webrtc::LoggedBweLossBasedUpdate::LoggedBweLossBasedUpdate(Timestamp timestamp,int32_t bitrate_bps,uint8_t fraction_lost,int32_t expected_packets)
```

AST · строки 29–36

```
33 Инициализирует — : timestamp(timestamp), bitrate_bps(bitrate_bps), fraction_lost(fraction_lost), expected_packets(expected_packets)
36 Пустое тело функции.
```

<a id="sym-2004067"></a>

## webrtc::LoggedBweLossBasedUpdate::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 38 · function

```
int64_t webrtc::LoggedBweLossBasedUpdate::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает timestamp.us()
```

<a id="sym-2004068"></a>

## webrtc::LoggedBweLossBasedUpdate::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 39 · function

```
int64_t webrtc::LoggedBweLossBasedUpdate::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает timestamp.ms()
```

<a id="sym-2004069"></a>

## webrtc::LoggedBweLossBasedUpdate::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 40 · function

```
Timestamp webrtc::LoggedBweLossBasedUpdate::log_time() const
```

AST · строки 40–40

```
40 Возвращает timestamp
```

<a id="sym-2004070"></a>

## webrtc::RtcEventBweUpdateLossBased::RtcEventBweUpdateLossBased

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 52 · prototype

```
webrtc::RtcEventBweUpdateLossBased::RtcEventBweUpdateLossBased(int32_t bitrate_bps_,uint8_t fraction_loss_,int32_t total_packets_)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004071"></a>

## webrtc::RtcEventBweUpdateLossBased::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 57 · function

```
Type webrtc::RtcEventBweUpdateLossBased::GetType() const
```

AST · строки 57–57

```
57 Возвращает kType
```

<a id="sym-2004072"></a>

## webrtc::RtcEventBweUpdateLossBased::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 58 · function

```
bool webrtc::RtcEventBweUpdateLossBased::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-2004073"></a>

## webrtc::RtcEventBweUpdateLossBased::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 60 · prototype

```
std::unique_ptr<RtcEventBweUpdateLossBased> webrtc::RtcEventBweUpdateLossBased::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004074"></a>

## webrtc::RtcEventBweUpdateLossBased::bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 62 · function

```
int32_t webrtc::RtcEventBweUpdateLossBased::bitrate_bps() const
```

AST · строки 62–62

```
62 Возвращает bitrate_bps_
```

<a id="sym-2004075"></a>

## webrtc::RtcEventBweUpdateLossBased::fraction_loss

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 63 · function

```
uint8_t webrtc::RtcEventBweUpdateLossBased::fraction_loss() const
```

AST · строки 63–63

```
63 Возвращает fraction_loss_
```

<a id="sym-2004076"></a>

## webrtc::RtcEventBweUpdateLossBased::total_packets

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 64 · function

```
int32_t webrtc::RtcEventBweUpdateLossBased::total_packets() const
```

AST · строки 64–64

```
64 Возвращает total_packets_
```

<a id="sym-2004077"></a>

## webrtc::RtcEventBweUpdateLossBased::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 66 · function

```
std::string webrtc::RtcEventBweUpdateLossBased::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 66–69

```
68 Возвращает ""
```

<a id="sym-2004078"></a>

## webrtc::RtcEventBweUpdateLossBased::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 71 · function

```
RtcEventLogParseStatus webrtc::RtcEventBweUpdateLossBased::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedBweLossBasedUpdate> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–77

```
76 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004079"></a>

## webrtc::RtcEventBweUpdateLossBased::RtcEventBweUpdateLossBased

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_bwe_update_loss_based.h, строка 80 · prototype

```
webrtc::RtcEventBweUpdateLossBased::RtcEventBweUpdateLossBased(const RtcEventBweUpdateLossBased & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004080"></a>

## webrtc::RtcEventDefinitionImpl::EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_definition.h, строка 40 · function

```
void webrtc::RtcEventDefinitionImpl::EncodeImpl(EventEncoder &,rtc::ArrayView<const RtcEvent * >) const
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-2004081"></a>

## webrtc::RtcEventDefinitionImpl::ParseImpl

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_definition.h, строка 41 · function

```
RtcEventLogParseStatus webrtc::RtcEventDefinitionImpl::ParseImpl(EventParser &,rtc::ArrayView<LoggedType>) const
```

Возвращает результат RtcEventLogParseStatus::Success без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает RtcEventLogParseStatus::Success()
```

<a id="sym-2004082"></a>

## webrtc::RtcEventDefinitionImpl::RtcEventDefinitionImpl

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_definition.h, строка 51 · function

```
webrtc::RtcEventDefinitionImpl::RtcEventDefinitionImpl(RtcEventFieldDefinition<EventType,LoggedType,T> field,RtcEventFieldDefinition<EventType,LoggedType,Ts>...rest)
```

AST · строки 51–54

```
54 Инициализирует — : field_(field), rest_(rest...)
54 Пустое тело функции.
```

<a id="sym-2004083"></a>

## webrtc::RtcEventDefinitionImpl::EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_definition.h, строка 56 · function

```
void webrtc::RtcEventDefinitionImpl::EncodeImpl(EventEncoder & encoder,rtc::ArrayView<const RtcEvent * > batch) const
```

AST · строки 56–61

```
58 Объявляет — auto values = ExtractRtcEventMember(batch, field_.event_member);
59 Вызывает encoder.EncodeField(field_.params, values)
60 Вызывает rest_.EncodeImpl(encoder, batch)
```

<a id="sym-2004084"></a>

## webrtc::RtcEventDefinitionImpl::ParseImpl

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_definition.h, строка 63 · function

```
RtcEventLogParseStatus webrtc::RtcEventDefinitionImpl::ParseImpl(EventParser & parser,rtc::ArrayView<LoggedType> output_batch) const
```

AST · строки 63–76

```
66 Объявляет — RtcEventLogParseStatusOr<rtc::ArrayView<uint64_t>> result = parser.ParseNumericField(field_.params);
68 Если (!result.ok())
69   Возвращает result.status()
70 Объявляет — auto status = PopulateRtcEventMember(result.value(), field_.logged_member, output_batch);
72 Если (!status.ok())
73   Возвращает status
75 Возвращает rest_.ParseImpl(parser, output_batch)
```

<a id="sym-2004085"></a>

## webrtc::RtcEventDefinition::RtcEventDefinition

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_definition.h, строка 108 · function

```
webrtc::RtcEventDefinition::RtcEventDefinition(EventParameters params,RtcEventFieldDefinition<EventType,LoggedType,Ts>...fields)
```

AST · строки 108–111

```
111 Инициализирует — : params_(params), fields_(fields...)
111 Пустое тело функции.
```

<a id="sym-2004086"></a>

## webrtc::RtcEventDefinition::EncodeBatch

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_definition.h, строка 113 · function

```
std::string webrtc::RtcEventDefinition::EncodeBatch(rtc::ArrayView<const RtcEvent * > batch) const
```

AST · строки 113–117

```
114 Объявляет — EventEncoder encoder(params_, batch);
115 Вызывает fields_.EncodeImpl(encoder, batch)
116 Возвращает encoder.AsString()
```

<a id="sym-2004087"></a>

## webrtc::RtcEventDefinition::ParseBatch

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_definition.h, строка 119 · function

```
RtcEventLogParseStatus webrtc::RtcEventDefinition::ParseBatch(absl::string_view s,bool batched,std::vector<LoggedType> & output) const
```

AST · строки 119–143

```
122 Объявляет — EventParser parser;
123 Объявляет — auto status = parser.Initialize(s, batched);
124 Если (!status.ok())
125   Возвращает status
127 Объявляет — rtc::ArrayView<LoggedType> output_batch = ExtendLoggedBatch(output, parser.NumEventsInBatch());
130 Объявляет — constexpr FieldParameters timestamp_params{"timestamp_ms", FieldParameters::kTimestampField, FieldType::kVarInt, 64};
133 Объявляет — RtcEventLogParseStatusOr<rtc::ArrayView<uint64_t>> result = parser.ParseNumericField(timestamp_params);
135 Если (!result.ok())
136   Возвращает result.status()
137 Записывает в status значение PopulateRtcEventTimestamp(result.value(), &LoggedType::timestamp, output_batch)
139 Если (!status.ok())
140   Возвращает status
142 Возвращает fields_.ParseImpl(parser, output_batch)
```

<a id="sym-2004088"></a>

## webrtc::LoggedDtlsTransportState::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 27 · function

```
int64_t webrtc::LoggedDtlsTransportState::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает timestamp.us()
```

<a id="sym-2004089"></a>

## webrtc::LoggedDtlsTransportState::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 28 · function

```
int64_t webrtc::LoggedDtlsTransportState::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает timestamp.ms()
```

<a id="sym-2004090"></a>

## webrtc::LoggedDtlsTransportState::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 29 · function

```
Timestamp webrtc::LoggedDtlsTransportState::log_time() const
```

AST · строки 29–29

```
29 Возвращает timestamp
```

<a id="sym-2004091"></a>

## webrtc::RtcEventDtlsTransportState::RtcEventDtlsTransportState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 39 · prototype

```
webrtc::RtcEventDtlsTransportState::RtcEventDtlsTransportState(DtlsTransportState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004092"></a>

## webrtc::RtcEventDtlsTransportState::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 42 · function

```
Type webrtc::RtcEventDtlsTransportState::GetType() const
```

AST · строки 42–42

```
42 Возвращает kType
```

<a id="sym-2004093"></a>

## webrtc::RtcEventDtlsTransportState::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 43 · function

```
bool webrtc::RtcEventDtlsTransportState::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-2004094"></a>

## webrtc::RtcEventDtlsTransportState::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 45 · prototype

```
std::unique_ptr<RtcEventDtlsTransportState> webrtc::RtcEventDtlsTransportState::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004095"></a>

## webrtc::RtcEventDtlsTransportState::dtls_transport_state

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 47 · function

```
DtlsTransportState webrtc::RtcEventDtlsTransportState::dtls_transport_state() const
```

AST · строки 47–49

```
48 Возвращает dtls_transport_state_
```

<a id="sym-2004096"></a>

## webrtc::RtcEventDtlsTransportState::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 51 · function

```
std::string webrtc::RtcEventDtlsTransportState::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 51–54

```
53 Возвращает ""
```

<a id="sym-2004097"></a>

## webrtc::RtcEventDtlsTransportState::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 56 · function

```
RtcEventLogParseStatus webrtc::RtcEventDtlsTransportState::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedDtlsTransportState> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–62

```
61 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004098"></a>

## webrtc::RtcEventDtlsTransportState::RtcEventDtlsTransportState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_transport_state.h, строка 65 · prototype

```
webrtc::RtcEventDtlsTransportState::RtcEventDtlsTransportState(const RtcEventDtlsTransportState & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004099"></a>

## webrtc::LoggedDtlsWritableState::LoggedDtlsWritableState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 26 · prototype

```
webrtc::LoggedDtlsWritableState::LoggedDtlsWritableState()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004100"></a>

## webrtc::LoggedDtlsWritableState::LoggedDtlsWritableState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 27 · function

```
webrtc::LoggedDtlsWritableState::LoggedDtlsWritableState(bool writable)
```

AST · строки 27–27

```
27 Инициализирует — : writable(writable)
27 Пустое тело функции.
```

<a id="sym-2004101"></a>

## webrtc::LoggedDtlsWritableState::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 29 · function

```
int64_t webrtc::LoggedDtlsWritableState::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает timestamp.us()
```

<a id="sym-2004102"></a>

## webrtc::LoggedDtlsWritableState::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 30 · function

```
int64_t webrtc::LoggedDtlsWritableState::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает timestamp.ms()
```

<a id="sym-2004103"></a>

## webrtc::LoggedDtlsWritableState::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 31 · function

```
Timestamp webrtc::LoggedDtlsWritableState::log_time() const
```

AST · строки 31–31

```
31 Возвращает timestamp
```

<a id="sym-2004104"></a>

## webrtc::RtcEventDtlsWritableState::RtcEventDtlsWritableState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 41 · prototype

```
webrtc::RtcEventDtlsWritableState::RtcEventDtlsWritableState(bool writable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004105"></a>

## webrtc::RtcEventDtlsWritableState::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 44 · function

```
Type webrtc::RtcEventDtlsWritableState::GetType() const
```

AST · строки 44–44

```
44 Возвращает kType
```

<a id="sym-2004106"></a>

## webrtc::RtcEventDtlsWritableState::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 45 · function

```
bool webrtc::RtcEventDtlsWritableState::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-2004107"></a>

## webrtc::RtcEventDtlsWritableState::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 47 · prototype

```
std::unique_ptr<RtcEventDtlsWritableState> webrtc::RtcEventDtlsWritableState::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004108"></a>

## webrtc::RtcEventDtlsWritableState::writable

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 49 · function

```
bool webrtc::RtcEventDtlsWritableState::writable() const
```

AST · строки 49–49

```
49 Возвращает writable_
```

<a id="sym-2004109"></a>

## webrtc::RtcEventDtlsWritableState::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 51 · function

```
std::string webrtc::RtcEventDtlsWritableState::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 51–54

```
53 Возвращает ""
```

<a id="sym-2004110"></a>

## webrtc::RtcEventDtlsWritableState::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 56 · function

```
RtcEventLogParseStatus webrtc::RtcEventDtlsWritableState::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedDtlsWritableState> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–62

```
61 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004111"></a>

## webrtc::RtcEventDtlsWritableState::RtcEventDtlsWritableState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_dtls_writable_state.h, строка 65 · prototype

```
webrtc::RtcEventDtlsWritableState::RtcEventDtlsWritableState(const RtcEventDtlsWritableState & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004112"></a>

## webrtc::LoggedStopEvent::LoggedStopEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 29 · prototype

```
webrtc::LoggedStopEvent::LoggedStopEvent()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004113"></a>

## webrtc::LoggedStopEvent::LoggedStopEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 31 · function

```
webrtc::LoggedStopEvent::LoggedStopEvent(Timestamp timestamp)
```

AST · строки 31–31

```
31 Инициализирует — : timestamp(timestamp)
31 Пустое тело функции.
```

<a id="sym-2004114"></a>

## webrtc::LoggedStopEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 33 · function

```
int64_t webrtc::LoggedStopEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает timestamp.us()
```

<a id="sym-2004115"></a>

## webrtc::LoggedStopEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 34 · function

```
int64_t webrtc::LoggedStopEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает timestamp.ms()
```

<a id="sym-2004116"></a>

## webrtc::LoggedStopEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 35 · function

```
Timestamp webrtc::LoggedStopEvent::log_time() const
```

AST · строки 35–35

```
35 Возвращает timestamp
```

<a id="sym-2004117"></a>

## webrtc::RtcEventEndLog::RtcEventEndLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 44 · prototype

```
webrtc::RtcEventEndLog::RtcEventEndLog(Timestamp timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004118"></a>

## webrtc::RtcEventEndLog::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 47 · function

```
Type webrtc::RtcEventEndLog::GetType() const
```

AST · строки 47–47

```
47 Возвращает kType
```

<a id="sym-2004119"></a>

## webrtc::RtcEventEndLog::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 48 · function

```
bool webrtc::RtcEventEndLog::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-2004120"></a>

## webrtc::RtcEventEndLog::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 50 · prototype

```
std::string webrtc::RtcEventEndLog::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004121"></a>

## webrtc::RtcEventEndLog::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 52 · prototype

```
RtcEventLogParseStatus webrtc::RtcEventEndLog::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedStopEvent> & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004122"></a>

## webrtc::RtcEventEndLog::RtcEventEndLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_end_log.h, строка 57 · prototype

```
webrtc::RtcEventEndLog::RtcEventEndLog(const RtcEventEndLog & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004123"></a>

## webrtc::EventEncoder::EventEncoder

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 71 · prototype

```
webrtc::EventEncoder::EventEncoder(EventParameters params,rtc::ArrayView<const RtcEvent * > batch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004124"></a>

## webrtc::EventEncoder::EncodeField

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 73 · prototype

```
void webrtc::EventEncoder::EncodeField(const FieldParameters & params,const std::vector<uint64_t> & values,const std::vector<bool> * positions=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004125"></a>

## webrtc::EventEncoder::EncodeField

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 77 · prototype

```
void webrtc::EventEncoder::EncodeField(const FieldParameters & params,const ValuesWithPositions & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004126"></a>

## webrtc::EventEncoder::EncodeField

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 80 · prototype

```
void webrtc::EventEncoder::EncodeField(const FieldParameters & params,const std::vector<absl::string_view> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004127"></a>

## webrtc::EventEncoder::AsString

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 83 · prototype

```
std::string webrtc::EventEncoder::AsString()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004128"></a>

## webrtc::EncodeSingleValue

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 91 · prototype

```
std::string webrtc::EncodeSingleValue(uint64_t value,FieldType field_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004129"></a>

## webrtc::EncodeDeltasV3

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 92 · prototype

```
std::string webrtc::EncodeDeltasV3(FixedLengthEncodingParametersV3 params,uint64_t base,rtc::ArrayView<const uint64_t> values)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004130"></a>

## webrtc::ExtractRtcEventMember

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 107 · function

```
std::vector<uint64_t> webrtc::ExtractRtcEventMember(rtc::ArrayView<const RtcEvent * > batch,const T E::* member)
```

AST с фрагментами · строки 107–118

```
110 Объявляет — std::vector<uint64_t> values;
111 Вызывает values.reserve(batch.size())
112 Перебор — for (const RtcEvent* event : batch)
113   Вызывает RTC_CHECK_EQ(event->GetType(), E::kType)
114   Объявляет — T value = static_cast<const E*>(event)->*member;
115   Вызывает values.push_back(EncodeAsUnsigned(value))
117 Возвращает values
```

<a id="sym-2004131"></a>

## webrtc::ExtractRtcEventMember

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 129 · function

```
ValuesWithPositions webrtc::ExtractRtcEventMember(rtc::ArrayView<const RtcEvent * > batch,const absl::optional<T> E::* member)
```

AST с фрагментами · строки 129–143

```
131 Объявляет — ValuesWithPositions result;
132 Вызывает result.position_mask.reserve(batch.size())
133 Вызывает result.values.reserve(batch.size())
134 Перебор — for (const RtcEvent* event : batch)
135   Вызывает RTC_CHECK_EQ(event->GetType(), E::kType)
136   Объявляет — absl::optional<T> field = static_cast<const E*>(event)->*member;
137   Вызывает result.position_mask.push_back(field.has_value())
138   Если (field.has_value())
139     Вызывает result.values.push_back(EncodeAsUnsigned(field.value()))
142 Возвращает result
```

<a id="sym-2004132"></a>

## webrtc::ExtractRtcEventMember

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 150 · function

```
std::vector<uint64_t> webrtc::ExtractRtcEventMember(rtc::ArrayView<const RtcEvent * > batch,const T E::* member)
```

AST с фрагментами · строки 150–161

```
153 Объявляет — std::vector<uint64_t> values;
154 Вызывает values.reserve(batch.size())
155 Перебор — for (const RtcEvent* event : batch)
156   Вызывает RTC_CHECK_EQ(event->GetType(), E::kType)
157   Объявляет — T value = static_cast<const E*>(event)->*member;
158   Вызывает values.push_back(RtcEventLogEnum<T>::Encode(value))
160 Возвращает values
```

<a id="sym-2004133"></a>

## webrtc::ExtractRtcEventMember

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding.h, строка 165 · function

```
std::vector<absl::string_view> webrtc::ExtractRtcEventMember(rtc::ArrayView<const RtcEvent * > batch,const std::string E::* member)
```

AST с фрагментами · строки 165–176

```
168 Объявляет — std::vector<absl::string_view> values;
169 Вызывает values.reserve(batch.size())
170 Перебор — for (const RtcEvent* event : batch)
171   Вызывает RTC_CHECK_EQ(event->GetType(), E::kType)
172   Объявляет — absl::string_view str = static_cast<const E*>(event)->*member;
173   Вызывает values.push_back(str)
175 Возвращает values
```

<a id="sym-2004134"></a>

## RtcEventLogParseStatus::Success

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 32 · function

```
RtcEventLogParseStatus RtcEventLogParseStatus::Success()
```

Возвращает результат RtcEventLogParseStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает RtcEventLogParseStatus()
```

<a id="sym-2004135"></a>

## RtcEventLogParseStatus::Error

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 33 · function

```
RtcEventLogParseStatus RtcEventLogParseStatus::Error(absl::string_view error,absl::string_view file,int line)
```

Возвращает результат RtcEventLogParseStatus с аргументами error, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–37

```
36 Возвращает RtcEventLogParseStatus(error, file, line)
```

<a id="sym-2004136"></a>

## RtcEventLogParseStatus::ok

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 39 · function

```
bool RtcEventLogParseStatus::ok() const
```

Возвращает результат error_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает error_.empty()
```

<a id="sym-2004137"></a>

## RtcEventLogParseStatus::operator bool

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 40 · function

```
RtcEventLogParseStatus::operator bool() const
```

Возвращает результат ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–42

```
41 Возвращает ok()
```

<a id="sym-2004138"></a>

## RtcEventLogParseStatus::message

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 44 · function

```
std::string RtcEventLogParseStatus::message() const
```

AST · строки 44–44

```
44 Возвращает error_
```

<a id="sym-2004139"></a>

## RtcEventLogParseStatus::RtcEventLogParseStatus

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 47 · function

```
RtcEventLogParseStatus::RtcEventLogParseStatus()
```

AST · строки 47–47

```
47 Инициализирует — : error_()
47 Пустое тело функции.
```

<a id="sym-2004140"></a>

## RtcEventLogParseStatus::RtcEventLogParseStatus

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 48 · function

```
RtcEventLogParseStatus::RtcEventLogParseStatus(absl::string_view error,absl::string_view file,int line)
```

AST · строки 48–52

```
51 Инициализирует — : error_(std::string(error) + " (" + std::string(file) + ": " + std::to_string(line) + ")")
52 Пустое тело функции.
```

<a id="sym-2004141"></a>

## RtcEventLogParseStatusOr::RtcEventLogParseStatusOr

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 60 · function

```
RtcEventLogParseStatusOr::RtcEventLogParseStatusOr(RtcEventLogParseStatus status)
```

AST · строки 60–61

```
61 Инициализирует — : status_(status), value_()
61 Пустое тело функции.
```

<a id="sym-2004142"></a>

## RtcEventLogParseStatusOr::RtcEventLogParseStatusOr

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 62 · function

```
RtcEventLogParseStatusOr::RtcEventLogParseStatusOr(const T & value)
```

AST · строки 62–63

```
63 Инициализирует — : status_(), value_(value)
63 Пустое тело функции.
```

<a id="sym-2004143"></a>

## RtcEventLogParseStatusOr::ok

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 65 · function

```
bool RtcEventLogParseStatusOr::ok() const
```

Возвращает результат status_.ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает status_.ok()
```

<a id="sym-2004144"></a>

## RtcEventLogParseStatusOr::message

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 67 · function

```
std::string RtcEventLogParseStatusOr::message() const
```

Возвращает результат status_.message без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает status_.message()
```

<a id="sym-2004145"></a>

## RtcEventLogParseStatusOr::status

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 69 · function

```
RtcEventLogParseStatus RtcEventLogParseStatusOr::status() const
```

AST · строки 69–69

```
69 Возвращает status_
```

<a id="sym-2004146"></a>

## RtcEventLogParseStatusOr::value

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 71 · function

```
const T & RtcEventLogParseStatusOr::value() const
```

Границы Ctags · строки 71–74

```
72 Вызывает RTC_DCHECK(ok())
73 Возвращает value_
```

<a id="sym-2004147"></a>

## RtcEventLogParseStatusOr::value

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 76 · function

```
T & RtcEventLogParseStatusOr::value()
```

Границы Ctags · строки 76–79

```
77 Вызывает RTC_DCHECK(ok())
78 Возвращает value_
```

<a id="sym-2004148"></a>

## RtcEventLogParseStatusOr::Error

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 81 · function

```
RtcEventLogParseStatusOr RtcEventLogParseStatusOr::Error(absl::string_view error,absl::string_view file,int line)
```

Возвращает результат RtcEventLogParseStatusOr с аргументами error, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–85

```
84 Возвращает RtcEventLogParseStatusOr(error, file, line)
```

<a id="sym-2004149"></a>

## RtcEventLogParseStatusOr::RtcEventLogParseStatusOr

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 88 · function

```
RtcEventLogParseStatusOr::RtcEventLogParseStatusOr()
```

AST · строки 88–88

```
88 Инициализирует — : status_()
88 Пустое тело функции.
```

<a id="sym-2004150"></a>

## RtcEventLogParseStatusOr::RtcEventLogParseStatusOr

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 89 · function

```
RtcEventLogParseStatusOr::RtcEventLogParseStatusOr(absl::string_view error,absl::string_view file,int line)
```

AST · строки 89–92

```
92 Инициализирует — : status_(error, file, line), value_()
92 Пустое тело функции.
```

<a id="sym-2004151"></a>

## webrtc::EventParser::EventParser

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 107 · prototype

```
webrtc::EventParser::EventParser()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004152"></a>

## webrtc::EventParser::Initialize

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 112 · prototype

```
RtcEventLogParseStatus webrtc::EventParser::Initialize(absl::string_view s,bool batched)
```

Комментарий исходника

```
N.B: This method stores a abls::string_view into the string to be
parsed. The caller is responsible for ensuring that the actual string
remains unmodified and outlives the EventParser.
```

<a id="sym-2004153"></a>

## webrtc::EventParser::ParseStringField

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 118 · prototype

```
RtcEventLogParseStatusOr<rtc::ArrayView<absl::string_view>> webrtc::EventParser::ParseStringField(const FieldParameters & params,bool required_field=true)
```

Комментарий исходника

```
Attempts to parse the field specified by `params`, skipping past
other fields that may occur before it. If 'required_field == true',
then failing to find the field is an error, otherwise the functions
return success, but with an empty view of values.
```

<a id="sym-2004154"></a>

## webrtc::EventParser::ParseNumericField

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 121 · prototype

```
RtcEventLogParseStatusOr<rtc::ArrayView<uint64_t>> webrtc::EventParser::ParseNumericField(const FieldParameters & params,bool required_field=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004155"></a>

## webrtc::EventParser::ParseOptionalNumericField

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 124 · prototype

```
RtcEventLogParseStatusOr<ValueAndPostionView> webrtc::EventParser::ParseOptionalNumericField(const FieldParameters & params,bool required_field=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004156"></a>

## webrtc::EventParser::NumEventsInBatch

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 129 · function

```
uint64_t webrtc::EventParser::NumEventsInBatch() const
```

AST · строки 129–129

```
129 Возвращает num_events_
```

<a id="sym-2004157"></a>

## webrtc::EventParser::RemainingBytes

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 134 · function

```
size_t webrtc::EventParser::RemainingBytes() const
```

Возвращает результат pending_data_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает pending_data_.size()
```

<a id="sym-2004158"></a>

## webrtc::EventParser::ReadLittleEndian

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 137 · prototype

```
uint64_t webrtc::EventParser::ReadLittleEndian(uint8_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004159"></a>

## webrtc::EventParser::ReadVarInt

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 138 · prototype

```
uint64_t webrtc::EventParser::ReadVarInt()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004160"></a>

## webrtc::EventParser::ReadSingleValue

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 139 · prototype

```
uint64_t webrtc::EventParser::ReadSingleValue(FieldType field_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004161"></a>

## webrtc::EventParser::ReadOptionalValuePositions

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 140 · prototype

```
uint64_t webrtc::EventParser::ReadOptionalValuePositions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004162"></a>

## webrtc::EventParser::ReadDeltasAndPopulateValues

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 141 · prototype

```
void webrtc::EventParser::ReadDeltasAndPopulateValues(FixedLengthEncodingParametersV3 params,uint64_t num_deltas,uint64_t base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004163"></a>

## webrtc::EventParser::ParseNumericFieldInternal

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 144 · prototype

```
RtcEventLogParseStatus webrtc::EventParser::ParseNumericFieldInternal(uint64_t value_bit_width,FieldType field_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004164"></a>

## webrtc::EventParser::ParseStringFieldInternal

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 146 · prototype

```
RtcEventLogParseStatus webrtc::EventParser::ParseStringFieldInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004165"></a>

## webrtc::EventParser::ParseField

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 155 · prototype

```
RtcEventLogParseStatus webrtc::EventParser::ParseField(const FieldParameters & params)
```

Комментарий исходника

```
Attempts to parse the field specified by `params`, skipping past
other fields that may occur before it. Returns
RtcEventLogParseStatus::Success() and populates `values_` (and
`positions_`) if the field is found. Returns
RtcEventLogParseStatus::Success() and clears `values_` (and `positions_`)
if the field doesn't exist. Returns a RtcEventLogParseStatus::Error() if
the log is incomplete, malformed or otherwise can't be parsed.
```

<a id="sym-2004166"></a>

## webrtc::EventParser::SetError

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 157 · function

```
void webrtc::EventParser::SetError()
```

Выполняет присваивание error_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–157

```
157 Записывает в error_ значение true
```

<a id="sym-2004167"></a>

## webrtc::EventParser::Ok

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 158 · function

```
bool webrtc::EventParser::Ok() const
```

Возвращает результат применения оператора ! к error_.

AST · строки 158–158

```
158 Возвращает !error_
```

<a id="sym-2004168"></a>

## webrtc::EventParser::GetValues

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 160 · function

```
rtc::ArrayView<uint64_t> webrtc::EventParser::GetValues()
```

AST · строки 160–160

```
160 Возвращает values_
```

<a id="sym-2004169"></a>

## webrtc::EventParser::GetPositions

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 161 · function

```
rtc::ArrayView<uint8_t> webrtc::EventParser::GetPositions()
```

AST · строки 161–161

```
161 Возвращает positions_
```

<a id="sym-2004170"></a>

## webrtc::EventParser::GetStrings

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 162 · function

```
rtc::ArrayView<absl::string_view> webrtc::EventParser::GetStrings()
```

AST · строки 162–162

```
162 Возвращает strings_
```

<a id="sym-2004171"></a>

## webrtc::EventParser::ClearTemporaries

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 164 · function

```
void webrtc::EventParser::ClearTemporaries()
```

AST · строки 164–168

```
165 Вызывает positions_.clear()
166 Вызывает values_.clear()
167 Вызывает strings_.clear()
```

<a id="sym-2004172"></a>

## webrtc::PopulateRtcEventMember

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 192 · function

```
ABSL_MUST_USE_RESULT RtcEventLogParseStatus webrtc::PopulateRtcEventMember(const rtc::ArrayView<uint64_t> values,T E::* member,rtc::ArrayView<E> output)
```

AST · строки 192–201

```
195 Объявляет — size_t batch_size = values.size();
196 Вызывает RTC_CHECK_EQ(output.size(), batch_size)
197 Цикл — for (size_t i = 0; i < batch_size; ++i)
198   Записывает в output[i].*member значение DecodeFromUnsignedToType<T>(values[i])
200 Возвращает RtcEventLogParseStatus::Success()
```

<a id="sym-2004173"></a>

## webrtc::PopulateRtcEventMember

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 208 · function

```
ABSL_MUST_USE_RESULT RtcEventLogParseStatus webrtc::PopulateRtcEventMember(const rtc::ArrayView<uint8_t> positions,const rtc::ArrayView<uint64_t> values,absl::optional<T> E::* member,rtc::ArrayView<E> output)
```

AST · строки 208–227

```
212 Объявляет — size_t batch_size = positions.size();
213 Вызывает RTC_CHECK_EQ(output.size(), batch_size)
214 Вызывает RTC_CHECK_LE(values.size(), batch_size)
215 Объявляет — auto value_it = values.begin();
216 Цикл — for (size_t i = 0; i < batch_size; ++i)
217   Если (positions[i])
218     Вызывает RTC_CHECK(value_it != values.end())
219     Записывает в output[i].*member значение DecodeFromUnsignedToType<T>(value_it)
220     Операция — ++value_it
221   Иначе
222     Записывает в output[i].*member значение absl::nullopt
225 Вызывает RTC_CHECK(value_it == values.end())
226 Возвращает RtcEventLogParseStatus::Success()
```

<a id="sym-2004174"></a>

## webrtc::PopulateRtcEventMember

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 234 · function

```
ABSL_MUST_USE_RESULT RtcEventLogParseStatus webrtc::PopulateRtcEventMember(const rtc::ArrayView<uint64_t> values,T E::* member,rtc::ArrayView<E> output)
```

AST · строки 234–247

```
237 Объявляет — size_t batch_size = values.size();
238 Вызывает RTC_CHECK_EQ(output.size(), batch_size)
239 Цикл — for (size_t i = 0; i < batch_size; ++i)
240   Объявляет — auto result = RtcEventLogEnum<T>::Decode(values[i]);
241   Если (!result.ok())
242     Возвращает result.status()
244   Записывает в output[i].*member значение result.value()
246 Возвращает RtcEventLogParseStatus::Success()
```

<a id="sym-2004175"></a>

## webrtc::PopulateRtcEventMember

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 252 · function

```
ABSL_MUST_USE_RESULT RtcEventLogParseStatus webrtc::PopulateRtcEventMember(const rtc::ArrayView<absl::string_view> values,std::string E::* member,rtc::ArrayView<E> output)
```

AST · строки 252–261

```
255 Объявляет — size_t batch_size = values.size();
256 Вызывает RTC_CHECK_EQ(output.size(), batch_size)
257 Цикл — for (size_t i = 0; i < batch_size; ++i)
258   Записывает в output[i].*member значение values[i]
260 Возвращает RtcEventLogParseStatus::Success()
```

<a id="sym-2004176"></a>

## webrtc::PopulateRtcEventTimestamp

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 267 · function

```
ABSL_MUST_USE_RESULT RtcEventLogParseStatus webrtc::PopulateRtcEventTimestamp(const rtc::ArrayView<uint64_t> & values,Timestamp E::* timestamp,rtc::ArrayView<E> output)
```

AST · строки 267–277

```
270 Объявляет — size_t batch_size = values.size();
271 Вызывает RTC_CHECK_EQ(batch_size, output.size())
272 Цикл — for (size_t i = 0; i < batch_size; ++i)
273   Записывает в output[i].*timestamp значение Timestamp::Millis(DecodeFromUnsignedToType<int64_t>(values[i]))
276 Возвращает RtcEventLogParseStatus::Success()
```

<a id="sym-2004177"></a>

## webrtc::ExtendLoggedBatch

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_encoding_parser.h, строка 280 · function

```
rtc::ArrayView<E> webrtc::ExtendLoggedBatch(std::vector<E> & output,size_t new_elements)
```

AST · строки 280–288

```
282 Объявляет — size_t old_size = output.size();
283 Вызывает output.insert(output.end(), old_size + new_elements, E())
284 Объявляет — rtc::ArrayView<E> output_batch = output;
285 Вызывает output_batch.subview(old_size)
286 Вызывает RTC_DCHECK_EQ(output_batch.size(), new_elements)
287 Возвращает output_batch
```

<a id="sym-2004178"></a>

## webrtc_event_logging::UnsignedBitWidth

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_extraction.h, строка 25 · prototype

```
uint8_t webrtc_event_logging::UnsignedBitWidth(uint64_t max_magnitude)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004179"></a>

## webrtc_event_logging::SignedBitWidth

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_extraction.h, строка 26 · prototype

```
uint8_t webrtc_event_logging::SignedBitWidth(uint64_t max_pos_magnitude,uint64_t max_neg_magnitude)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004180"></a>

## webrtc_event_logging::MaxUnsignedValueOfBitWidth

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_extraction.h, строка 27 · prototype

```
uint64_t webrtc_event_logging::MaxUnsignedValueOfBitWidth(uint64_t bit_width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004181"></a>

## webrtc_event_logging::UnsignedDelta

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_extraction.h, строка 28 · prototype

```
uint64_t webrtc_event_logging::UnsignedDelta(uint64_t previous,uint64_t current,uint64_t bit_mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004182"></a>

## webrtc::EncodeAsUnsigned

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_extraction.h, строка 33 · function

```
uint64_t webrtc::EncodeAsUnsigned(T value)
```

Возвращает результат webrtc_event_logging::ToUnsigned с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает webrtc_event_logging::ToUnsigned(value)
```

<a id="sym-2004183"></a>

## webrtc::EncodeAsUnsigned

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_extraction.h, строка 38 · function

```
uint64_t webrtc::EncodeAsUnsigned(T value)
```

AST · строки 38–40

```
39 Возвращает static_cast<uint64_t>(value)
```

<a id="sym-2004184"></a>

## webrtc::DecodeFromUnsignedToType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_extraction.h, строка 43 · function

```
T webrtc::DecodeFromUnsignedToType(uint64_t value)
```

AST · строки 43–51

```
44 Объявляет — T signed_value = 0;
45 Объявляет — bool success = webrtc_event_logging::ToSigned<T>(value, &signed_value);
46 Если (!success)
47   Операция — RTC_LOG(LS_ERROR) << "Failed to convert " << value << "to signed type."
50 Возвращает signed_value
```

<a id="sym-2004185"></a>

## webrtc::DecodeFromUnsignedToType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_field_extraction.h, строка 54 · function

```
T webrtc::DecodeFromUnsignedToType(uint64_t value)
```

AST · строки 54–57

```
56 Возвращает static_cast<T>(value)
```

<a id="sym-2004186"></a>

## webrtc::LoggedFrameDecoded::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 30 · function

```
int64_t webrtc::LoggedFrameDecoded::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает timestamp.us()
```

<a id="sym-2004187"></a>

## webrtc::LoggedFrameDecoded::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 31 · function

```
int64_t webrtc::LoggedFrameDecoded::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает timestamp.ms()
```

<a id="sym-2004188"></a>

## webrtc::LoggedFrameDecoded::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 32 · function

```
Timestamp webrtc::LoggedFrameDecoded::log_time() const
```

AST · строки 32–32

```
32 Возвращает timestamp
```

<a id="sym-2004189"></a>

## webrtc::RtcEventFrameDecoded::RtcEventFrameDecoded

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 47 · prototype

```
webrtc::RtcEventFrameDecoded::RtcEventFrameDecoded(int64_t render_time_ms,uint32_t ssrc,int width,int height,VideoCodecType codec,uint8_t qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004190"></a>

## webrtc::RtcEventFrameDecoded::~RtcEventFrameDecoded

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 53 · prototype

```
webrtc::RtcEventFrameDecoded::~RtcEventFrameDecoded()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004191"></a>

## webrtc::RtcEventFrameDecoded::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 55 · function

```
Type webrtc::RtcEventFrameDecoded::GetType() const
```

AST · строки 55–55

```
55 Возвращает kType
```

<a id="sym-2004192"></a>

## webrtc::RtcEventFrameDecoded::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 56 · function

```
bool webrtc::RtcEventFrameDecoded::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-2004193"></a>

## webrtc::RtcEventFrameDecoded::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 58 · prototype

```
std::unique_ptr<RtcEventFrameDecoded> webrtc::RtcEventFrameDecoded::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004194"></a>

## webrtc::RtcEventFrameDecoded::render_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 60 · function

```
int64_t webrtc::RtcEventFrameDecoded::render_time_ms() const
```

AST · строки 60–60

```
60 Возвращает render_time_ms_
```

<a id="sym-2004195"></a>

## webrtc::RtcEventFrameDecoded::ssrc

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 61 · function

```
uint32_t webrtc::RtcEventFrameDecoded::ssrc() const
```

AST · строки 61–61

```
61 Возвращает ssrc_
```

<a id="sym-2004196"></a>

## webrtc::RtcEventFrameDecoded::width

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 62 · function

```
int webrtc::RtcEventFrameDecoded::width() const
```

AST · строки 62–62

```
62 Возвращает width_
```

<a id="sym-2004197"></a>

## webrtc::RtcEventFrameDecoded::height

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 63 · function

```
int webrtc::RtcEventFrameDecoded::height() const
```

AST · строки 63–63

```
63 Возвращает height_
```

<a id="sym-2004198"></a>

## webrtc::RtcEventFrameDecoded::codec

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 64 · function

```
VideoCodecType webrtc::RtcEventFrameDecoded::codec() const
```

AST · строки 64–64

```
64 Возвращает codec_
```

<a id="sym-2004199"></a>

## webrtc::RtcEventFrameDecoded::qp

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 65 · function

```
uint8_t webrtc::RtcEventFrameDecoded::qp() const
```

AST · строки 65–65

```
65 Возвращает qp_
```

<a id="sym-2004200"></a>

## webrtc::RtcEventFrameDecoded::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 67 · function

```
std::string webrtc::RtcEventFrameDecoded::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 67–70

```
69 Возвращает ""
```

<a id="sym-2004201"></a>

## webrtc::RtcEventFrameDecoded::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 72 · function

```
RtcEventLogParseStatus webrtc::RtcEventFrameDecoded::Parse(absl::string_view encoded_bytes,bool batched,std::map<uint32_t,std::vector<LoggedFrameDecoded>> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–78

```
77 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004202"></a>

## webrtc::RtcEventFrameDecoded::RtcEventFrameDecoded

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_frame_decoded.h, строка 81 · prototype

```
webrtc::RtcEventFrameDecoded::RtcEventFrameDecoded(const RtcEventFrameDecoded & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004203"></a>

## webrtc::LoggedGenericAckReceived::LoggedGenericAckReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 27 · prototype

```
webrtc::LoggedGenericAckReceived::LoggedGenericAckReceived()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004204"></a>

## webrtc::LoggedGenericAckReceived::LoggedGenericAckReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 28 · function

```
webrtc::LoggedGenericAckReceived::LoggedGenericAckReceived(Timestamp timestamp,int64_t packet_number,int64_t acked_packet_number,absl::optional<int64_t> receive_acked_packet_time_ms)
```

AST · строки 28–35

```
32 Инициализирует — : timestamp(timestamp), packet_number(packet_number), acked_packet_number(acked_packet_number), receive_acked_packet_time_ms(receive_acked_packet_time_ms)
35 Пустое тело функции.
```

<a id="sym-2004205"></a>

## webrtc::LoggedGenericAckReceived::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 37 · function

```
int64_t webrtc::LoggedGenericAckReceived::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает timestamp.us()
```

<a id="sym-2004206"></a>

## webrtc::LoggedGenericAckReceived::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 38 · function

```
int64_t webrtc::LoggedGenericAckReceived::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает timestamp.ms()
```

<a id="sym-2004207"></a>

## webrtc::LoggedGenericAckReceived::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 39 · function

```
Timestamp webrtc::LoggedGenericAckReceived::log_time() const
```

AST · строки 39–39

```
39 Возвращает timestamp
```

<a id="sym-2004208"></a>

## webrtc::RtcEventGenericAckReceived::CreateLogs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 62 · prototype

```
std::vector<std::unique_ptr<RtcEventGenericAckReceived>> webrtc::RtcEventGenericAckReceived::CreateLogs(int64_t packet_number,const std::vector<AckedPacket> & acked_packets)
```

Комментарий исходника

```
For a collection of acked packets, it creates a vector of logs to log with
the same timestamp.
```

<a id="sym-2004209"></a>

## webrtc::RtcEventGenericAckReceived::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 68 · prototype

```
std::unique_ptr<RtcEventGenericAckReceived> webrtc::RtcEventGenericAckReceived::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004210"></a>

## webrtc::RtcEventGenericAckReceived::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 70 · function

```
Type webrtc::RtcEventGenericAckReceived::GetType() const
```

AST · строки 70–70

```
70 Возвращает kType
```

<a id="sym-2004211"></a>

## webrtc::RtcEventGenericAckReceived::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 71 · function

```
bool webrtc::RtcEventGenericAckReceived::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-2004212"></a>

## webrtc::RtcEventGenericAckReceived::packet_number

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 74 · function

```
int64_t webrtc::RtcEventGenericAckReceived::packet_number() const
```

AST · строки 74–74

```
74 Возвращает packet_number_
```

<a id="sym-2004213"></a>

## webrtc::RtcEventGenericAckReceived::acked_packet_number

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 77 · function

```
int64_t webrtc::RtcEventGenericAckReceived::acked_packet_number() const
```

AST · строки 77–77

```
77 Возвращает acked_packet_number_
```

<a id="sym-2004214"></a>

## webrtc::RtcEventGenericAckReceived::receive_acked_packet_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 80 · function

```
absl::optional<int64_t> webrtc::RtcEventGenericAckReceived::receive_acked_packet_time_ms() const
```

AST · строки 80–82

```
81 Возвращает receive_acked_packet_time_ms_
```

<a id="sym-2004215"></a>

## webrtc::RtcEventGenericAckReceived::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 84 · function

```
std::string webrtc::RtcEventGenericAckReceived::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 84–87

```
86 Возвращает ""
```

<a id="sym-2004216"></a>

## webrtc::RtcEventGenericAckReceived::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 89 · function

```
RtcEventLogParseStatus webrtc::RtcEventGenericAckReceived::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedGenericAckReceived> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–95

```
94 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004217"></a>

## webrtc::RtcEventGenericAckReceived::RtcEventGenericAckReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 98 · prototype

```
webrtc::RtcEventGenericAckReceived::RtcEventGenericAckReceived(const RtcEventGenericAckReceived & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004218"></a>

## webrtc::RtcEventGenericAckReceived::RtcEventGenericAckReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_ack_received.h, строка 105 · prototype

```
webrtc::RtcEventGenericAckReceived::RtcEventGenericAckReceived(int64_t timestamp_us,int64_t packet_number,int64_t acked_packet_number,absl::optional<int64_t> receive_acked_packet_time_ms)
```

Комментарий исходника

```
When the ack is received, `packet_number` identifies the packet which
contained an ack for `acked_packet_number`, and contains the
`receive_acked_packet_time_ms` on which the `acked_packet_number` was
received on the remote side. The `receive_acked_packet_time_ms` may be
null.
```

<a id="sym-2004219"></a>

## webrtc::LoggedGenericPacketReceived::LoggedGenericPacketReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 26 · prototype

```
webrtc::LoggedGenericPacketReceived::LoggedGenericPacketReceived()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004220"></a>

## webrtc::LoggedGenericPacketReceived::LoggedGenericPacketReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 27 · function

```
webrtc::LoggedGenericPacketReceived::LoggedGenericPacketReceived(Timestamp timestamp,int64_t packet_number,int packet_length)
```

AST · строки 27–32

```
30 Инициализирует — : timestamp(timestamp), packet_number(packet_number), packet_length(packet_length)
32 Пустое тело функции.
```

<a id="sym-2004221"></a>

## webrtc::LoggedGenericPacketReceived::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 34 · function

```
int64_t webrtc::LoggedGenericPacketReceived::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает timestamp.us()
```

<a id="sym-2004222"></a>

## webrtc::LoggedGenericPacketReceived::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 35 · function

```
int64_t webrtc::LoggedGenericPacketReceived::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает timestamp.ms()
```

<a id="sym-2004223"></a>

## webrtc::LoggedGenericPacketReceived::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 36 · function

```
Timestamp webrtc::LoggedGenericPacketReceived::log_time() const
```

AST · строки 36–36

```
36 Возвращает timestamp
```

<a id="sym-2004224"></a>

## webrtc::RtcEventGenericPacketReceived::RtcEventGenericPacketReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 47 · prototype

```
webrtc::RtcEventGenericPacketReceived::RtcEventGenericPacketReceived(int64_t packet_number,size_t packet_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004225"></a>

## webrtc::RtcEventGenericPacketReceived::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 50 · prototype

```
std::unique_ptr<RtcEventGenericPacketReceived> webrtc::RtcEventGenericPacketReceived::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004226"></a>

## webrtc::RtcEventGenericPacketReceived::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 52 · function

```
Type webrtc::RtcEventGenericPacketReceived::GetType() const
```

AST · строки 52–52

```
52 Возвращает kType
```

<a id="sym-2004227"></a>

## webrtc::RtcEventGenericPacketReceived::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 53 · function

```
bool webrtc::RtcEventGenericPacketReceived::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-2004228"></a>

## webrtc::RtcEventGenericPacketReceived::packet_number

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 56 · function

```
int64_t webrtc::RtcEventGenericPacketReceived::packet_number() const
```

AST · строки 56–56

```
56 Возвращает packet_number_
```

<a id="sym-2004229"></a>

## webrtc::RtcEventGenericPacketReceived::packet_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 60 · function

```
size_t webrtc::RtcEventGenericPacketReceived::packet_length() const
```

AST · строки 60–60

```
60 Возвращает packet_length_
```

<a id="sym-2004230"></a>

## webrtc::RtcEventGenericPacketReceived::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 62 · function

```
std::string webrtc::RtcEventGenericPacketReceived::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 62–65

```
64 Возвращает ""
```

<a id="sym-2004231"></a>

## webrtc::RtcEventGenericPacketReceived::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 67 · function

```
RtcEventLogParseStatus webrtc::RtcEventGenericPacketReceived::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedGenericPacketReceived> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–73

```
72 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004232"></a>

## webrtc::RtcEventGenericPacketReceived::RtcEventGenericPacketReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_received.h, строка 76 · prototype

```
webrtc::RtcEventGenericPacketReceived::RtcEventGenericPacketReceived(const RtcEventGenericPacketReceived & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004233"></a>

## webrtc::LoggedGenericPacketSent::LoggedGenericPacketSent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 26 · prototype

```
webrtc::LoggedGenericPacketSent::LoggedGenericPacketSent()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004234"></a>

## webrtc::LoggedGenericPacketSent::LoggedGenericPacketSent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 27 · function

```
webrtc::LoggedGenericPacketSent::LoggedGenericPacketSent(Timestamp timestamp,int64_t packet_number,size_t overhead_length,size_t payload_length,size_t padding_length)
```

AST · строки 27–36

```
32 Инициализирует — : timestamp(timestamp), packet_number(packet_number), overhead_length(overhead_length), payload_length(payload_length), padding_length(padding_length)
36 Пустое тело функции.
```

<a id="sym-2004235"></a>

## webrtc::LoggedGenericPacketSent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 38 · function

```
int64_t webrtc::LoggedGenericPacketSent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает timestamp.us()
```

<a id="sym-2004236"></a>

## webrtc::LoggedGenericPacketSent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 39 · function

```
int64_t webrtc::LoggedGenericPacketSent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает timestamp.ms()
```

<a id="sym-2004237"></a>

## webrtc::LoggedGenericPacketSent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 40 · function

```
Timestamp webrtc::LoggedGenericPacketSent::log_time() const
```

AST · строки 40–40

```
40 Возвращает timestamp
```

<a id="sym-2004238"></a>

## webrtc::LoggedGenericPacketSent::packet_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 42 · function

```
size_t webrtc::LoggedGenericPacketSent::packet_length() const
```

AST · строки 42–44

```
43 Возвращает payload_length + padding_length + overhead_length
```

<a id="sym-2004239"></a>

## webrtc::RtcEventGenericPacketSent::RtcEventGenericPacketSent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 56 · prototype

```
webrtc::RtcEventGenericPacketSent::RtcEventGenericPacketSent(int64_t packet_number,size_t overhead_length,size_t payload_length,size_t padding_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004240"></a>

## webrtc::RtcEventGenericPacketSent::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 62 · prototype

```
std::unique_ptr<RtcEventGenericPacketSent> webrtc::RtcEventGenericPacketSent::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004241"></a>

## webrtc::RtcEventGenericPacketSent::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 64 · function

```
Type webrtc::RtcEventGenericPacketSent::GetType() const
```

AST · строки 64–64

```
64 Возвращает kType
```

<a id="sym-2004242"></a>

## webrtc::RtcEventGenericPacketSent::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 65 · function

```
bool webrtc::RtcEventGenericPacketSent::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-2004243"></a>

## webrtc::RtcEventGenericPacketSent::packet_number

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 68 · function

```
int64_t webrtc::RtcEventGenericPacketSent::packet_number() const
```

AST · строки 68–68

```
68 Возвращает packet_number_
```

<a id="sym-2004244"></a>

## webrtc::RtcEventGenericPacketSent::packet_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 72 · function

```
size_t webrtc::RtcEventGenericPacketSent::packet_length() const
```

AST · строки 72–74

```
73 Возвращает overhead_length_ + payload_length_ + padding_length_
```

<a id="sym-2004245"></a>

## webrtc::RtcEventGenericPacketSent::overhead_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 78 · function

```
size_t webrtc::RtcEventGenericPacketSent::overhead_length() const
```

AST · строки 78–78

```
78 Возвращает overhead_length_
```

<a id="sym-2004246"></a>

## webrtc::RtcEventGenericPacketSent::payload_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 82 · function

```
size_t webrtc::RtcEventGenericPacketSent::payload_length() const
```

AST · строки 82–82

```
82 Возвращает payload_length_
```

<a id="sym-2004247"></a>

## webrtc::RtcEventGenericPacketSent::padding_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 84 · function

```
size_t webrtc::RtcEventGenericPacketSent::padding_length() const
```

AST · строки 84–84

```
84 Возвращает padding_length_
```

<a id="sym-2004248"></a>

## webrtc::RtcEventGenericPacketSent::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 86 · function

```
std::string webrtc::RtcEventGenericPacketSent::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 86–89

```
88 Возвращает ""
```

<a id="sym-2004249"></a>

## webrtc::RtcEventGenericPacketSent::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 91 · function

```
RtcEventLogParseStatus webrtc::RtcEventGenericPacketSent::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedGenericPacketSent> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–97

```
96 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004250"></a>

## webrtc::RtcEventGenericPacketSent::RtcEventGenericPacketSent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_generic_packet_sent.h, строка 100 · prototype

```
webrtc::RtcEventGenericPacketSent::RtcEventGenericPacketSent(const RtcEventGenericPacketSent & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004251"></a>

## webrtc::LoggedIceCandidatePairEvent::LoggedIceCandidatePairEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 36 · prototype

```
webrtc::LoggedIceCandidatePairEvent::LoggedIceCandidatePairEvent()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004252"></a>

## webrtc::LoggedIceCandidatePairEvent::LoggedIceCandidatePairEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 37 · function

```
webrtc::LoggedIceCandidatePairEvent::LoggedIceCandidatePairEvent(Timestamp timestamp,IceCandidatePairEventType type,uint32_t candidate_pair_id,uint32_t transaction_id)
```

AST · строки 37–44

```
41 Инициализирует — : timestamp(timestamp), type(type), candidate_pair_id(candidate_pair_id), transaction_id(transaction_id)
44 Пустое тело функции.
```

<a id="sym-2004253"></a>

## webrtc::LoggedIceCandidatePairEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 46 · function

```
int64_t webrtc::LoggedIceCandidatePairEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает timestamp.us()
```

<a id="sym-2004254"></a>

## webrtc::LoggedIceCandidatePairEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 47 · function

```
int64_t webrtc::LoggedIceCandidatePairEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает timestamp.ms()
```

<a id="sym-2004255"></a>

## webrtc::LoggedIceCandidatePairEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 48 · function

```
Timestamp webrtc::LoggedIceCandidatePairEvent::log_time() const
```

AST · строки 48–48

```
48 Возвращает timestamp
```

<a id="sym-2004256"></a>

## webrtc::RtcEventIceCandidatePair::RtcEventIceCandidatePair

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 60 · prototype

```
webrtc::RtcEventIceCandidatePair::RtcEventIceCandidatePair(IceCandidatePairEventType type,uint32_t candidate_pair_id,uint32_t transaction_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004257"></a>

## webrtc::RtcEventIceCandidatePair::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 66 · function

```
Type webrtc::RtcEventIceCandidatePair::GetType() const
```

AST · строки 66–66

```
66 Возвращает kType
```

<a id="sym-2004258"></a>

## webrtc::RtcEventIceCandidatePair::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 67 · function

```
bool webrtc::RtcEventIceCandidatePair::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-2004259"></a>

## webrtc::RtcEventIceCandidatePair::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 69 · prototype

```
std::unique_ptr<RtcEventIceCandidatePair> webrtc::RtcEventIceCandidatePair::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004260"></a>

## webrtc::RtcEventIceCandidatePair::type

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 71 · function

```
IceCandidatePairEventType webrtc::RtcEventIceCandidatePair::type() const
```

AST · строки 71–71

```
71 Возвращает type_
```

<a id="sym-2004261"></a>

## webrtc::RtcEventIceCandidatePair::candidate_pair_id

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 72 · function

```
uint32_t webrtc::RtcEventIceCandidatePair::candidate_pair_id() const
```

AST · строки 72–72

```
72 Возвращает candidate_pair_id_
```

<a id="sym-2004262"></a>

## webrtc::RtcEventIceCandidatePair::transaction_id

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 73 · function

```
uint32_t webrtc::RtcEventIceCandidatePair::transaction_id() const
```

AST · строки 73–73

```
73 Возвращает transaction_id_
```

<a id="sym-2004263"></a>

## webrtc::RtcEventIceCandidatePair::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 75 · function

```
std::string webrtc::RtcEventIceCandidatePair::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 75–78

```
77 Возвращает ""
```

<a id="sym-2004264"></a>

## webrtc::RtcEventIceCandidatePair::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 80 · function

```
RtcEventLogParseStatus webrtc::RtcEventIceCandidatePair::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedIceCandidatePairEvent> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–86

```
85 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004265"></a>

## webrtc::RtcEventIceCandidatePair::RtcEventIceCandidatePair

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair.h, строка 89 · prototype

```
webrtc::RtcEventIceCandidatePair::RtcEventIceCandidatePair(const RtcEventIceCandidatePair & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004266"></a>

## webrtc::LoggedIceCandidatePairConfig::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 73 · function

```
int64_t webrtc::LoggedIceCandidatePairConfig::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает timestamp.us()
```

<a id="sym-2004267"></a>

## webrtc::LoggedIceCandidatePairConfig::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 74 · function

```
int64_t webrtc::LoggedIceCandidatePairConfig::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает timestamp.ms()
```

<a id="sym-2004268"></a>

## webrtc::LoggedIceCandidatePairConfig::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 75 · function

```
Timestamp webrtc::LoggedIceCandidatePairConfig::log_time() const
```

AST · строки 75–75

```
75 Возвращает timestamp
```

<a id="sym-2004269"></a>

## webrtc::IceCandidatePairDescription::IceCandidatePairDescription

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 91 · prototype

```
webrtc::IceCandidatePairDescription::IceCandidatePairDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004270"></a>

## webrtc::IceCandidatePairDescription::IceCandidatePairDescription

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 92 · prototype

```
webrtc::IceCandidatePairDescription::IceCandidatePairDescription(const IceCandidatePairDescription & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004271"></a>

## webrtc::IceCandidatePairDescription::~IceCandidatePairDescription

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 95 · prototype

```
webrtc::IceCandidatePairDescription::~IceCandidatePairDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004272"></a>

## webrtc::RtcEventIceCandidatePairConfig::RtcEventIceCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 110 · prototype

```
webrtc::RtcEventIceCandidatePairConfig::RtcEventIceCandidatePairConfig(IceCandidatePairConfigType type,uint32_t candidate_pair_id,const IceCandidatePairDescription & candidate_pair_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004273"></a>

## webrtc::RtcEventIceCandidatePairConfig::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 117 · function

```
Type webrtc::RtcEventIceCandidatePairConfig::GetType() const
```

AST · строки 117–117

```
117 Возвращает kType
```

<a id="sym-2004274"></a>

## webrtc::RtcEventIceCandidatePairConfig::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 119 · function

```
bool webrtc::RtcEventIceCandidatePairConfig::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-2004275"></a>

## webrtc::RtcEventIceCandidatePairConfig::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 121 · prototype

```
std::unique_ptr<RtcEventIceCandidatePairConfig> webrtc::RtcEventIceCandidatePairConfig::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004276"></a>

## webrtc::RtcEventIceCandidatePairConfig::type

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 123 · function

```
IceCandidatePairConfigType webrtc::RtcEventIceCandidatePairConfig::type() const
```

AST · строки 123–123

```
123 Возвращает type_
```

<a id="sym-2004277"></a>

## webrtc::RtcEventIceCandidatePairConfig::candidate_pair_id

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 124 · function

```
uint32_t webrtc::RtcEventIceCandidatePairConfig::candidate_pair_id() const
```

AST · строки 124–124

```
124 Возвращает candidate_pair_id_
```

<a id="sym-2004278"></a>

## webrtc::RtcEventIceCandidatePairConfig::candidate_pair_desc

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 125 · function

```
const IceCandidatePairDescription & webrtc::RtcEventIceCandidatePairConfig::candidate_pair_desc() const
```

Границы Ctags · строки 125–127

```
126 Возвращает candidate_pair_desc_
```

<a id="sym-2004279"></a>

## webrtc::RtcEventIceCandidatePairConfig::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 129 · function

```
std::string webrtc::RtcEventIceCandidatePairConfig::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 129–132

```
131 Возвращает ""
```

<a id="sym-2004280"></a>

## webrtc::RtcEventIceCandidatePairConfig::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 134 · function

```
RtcEventLogParseStatus webrtc::RtcEventIceCandidatePairConfig::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedIceCandidatePairConfig> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–140

```
139 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004281"></a>

## webrtc::RtcEventIceCandidatePairConfig::RtcEventIceCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_ice_candidate_pair_config.h, строка 143 · prototype

```
webrtc::RtcEventIceCandidatePairConfig::RtcEventIceCandidatePairConfig(const RtcEventIceCandidatePairConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004282"></a>

## webrtc::LoggedBweProbeClusterCreatedEvent::LoggedBweProbeClusterCreatedEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 28 · prototype

```
webrtc::LoggedBweProbeClusterCreatedEvent::LoggedBweProbeClusterCreatedEvent()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004283"></a>

## webrtc::LoggedBweProbeClusterCreatedEvent::LoggedBweProbeClusterCreatedEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 29 · function

```
webrtc::LoggedBweProbeClusterCreatedEvent::LoggedBweProbeClusterCreatedEvent(Timestamp timestamp,int32_t id,int32_t bitrate_bps,uint32_t min_packets,uint32_t min_bytes)
```

AST · строки 29–38

```
34 Инициализирует — : timestamp(timestamp), id(id), bitrate_bps(bitrate_bps), min_packets(min_packets), min_bytes(min_bytes)
38 Пустое тело функции.
```

<a id="sym-2004284"></a>

## webrtc::LoggedBweProbeClusterCreatedEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 40 · function

```
int64_t webrtc::LoggedBweProbeClusterCreatedEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает timestamp.us()
```

<a id="sym-2004285"></a>

## webrtc::LoggedBweProbeClusterCreatedEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 41 · function

```
int64_t webrtc::LoggedBweProbeClusterCreatedEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает timestamp.ms()
```

<a id="sym-2004286"></a>

## webrtc::LoggedBweProbeClusterCreatedEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 42 · function

```
Timestamp webrtc::LoggedBweProbeClusterCreatedEvent::log_time() const
```

AST · строки 42–42

```
42 Возвращает timestamp
```

<a id="sym-2004287"></a>

## webrtc::RtcEventProbeClusterCreated::RtcEventProbeClusterCreated

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 55 · prototype

```
webrtc::RtcEventProbeClusterCreated::RtcEventProbeClusterCreated(int32_t id,int32_t bitrate_bps,uint32_t min_probes,uint32_t min_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004288"></a>

## webrtc::RtcEventProbeClusterCreated::~RtcEventProbeClusterCreated

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 59 · prototype

```
webrtc::RtcEventProbeClusterCreated::~RtcEventProbeClusterCreated()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004289"></a>

## webrtc::RtcEventProbeClusterCreated::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 61 · function

```
Type webrtc::RtcEventProbeClusterCreated::GetType() const
```

AST · строки 61–61

```
61 Возвращает kType
```

<a id="sym-2004290"></a>

## webrtc::RtcEventProbeClusterCreated::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 62 · function

```
bool webrtc::RtcEventProbeClusterCreated::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-2004291"></a>

## webrtc::RtcEventProbeClusterCreated::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 64 · prototype

```
std::unique_ptr<RtcEventProbeClusterCreated> webrtc::RtcEventProbeClusterCreated::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004292"></a>

## webrtc::RtcEventProbeClusterCreated::id

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 66 · function

```
int32_t webrtc::RtcEventProbeClusterCreated::id() const
```

AST · строки 66–66

```
66 Возвращает id_
```

<a id="sym-2004293"></a>

## webrtc::RtcEventProbeClusterCreated::bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 67 · function

```
int32_t webrtc::RtcEventProbeClusterCreated::bitrate_bps() const
```

AST · строки 67–67

```
67 Возвращает bitrate_bps_
```

<a id="sym-2004294"></a>

## webrtc::RtcEventProbeClusterCreated::min_probes

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 68 · function

```
uint32_t webrtc::RtcEventProbeClusterCreated::min_probes() const
```

AST · строки 68–68

```
68 Возвращает min_probes_
```

<a id="sym-2004295"></a>

## webrtc::RtcEventProbeClusterCreated::min_bytes

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 69 · function

```
uint32_t webrtc::RtcEventProbeClusterCreated::min_bytes() const
```

AST · строки 69–69

```
69 Возвращает min_bytes_
```

<a id="sym-2004296"></a>

## webrtc::RtcEventProbeClusterCreated::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 71 · function

```
std::string webrtc::RtcEventProbeClusterCreated::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 71–74

```
73 Возвращает ""
```

<a id="sym-2004297"></a>

## webrtc::RtcEventProbeClusterCreated::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 76 · function

```
RtcEventLogParseStatus webrtc::RtcEventProbeClusterCreated::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedBweProbeClusterCreatedEvent> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–82

```
81 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004298"></a>

## webrtc::RtcEventProbeClusterCreated::RtcEventProbeClusterCreated

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_cluster_created.h, строка 85 · prototype

```
webrtc::RtcEventProbeClusterCreated::RtcEventProbeClusterCreated(const RtcEventProbeClusterCreated & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004299"></a>

## webrtc::LoggedBweProbeFailureEvent::LoggedBweProbeFailureEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 35 · prototype

```
webrtc::LoggedBweProbeFailureEvent::LoggedBweProbeFailureEvent()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004300"></a>

## webrtc::LoggedBweProbeFailureEvent::LoggedBweProbeFailureEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 36 · function

```
webrtc::LoggedBweProbeFailureEvent::LoggedBweProbeFailureEvent(Timestamp timestamp,int32_t id,ProbeFailureReason failure_reason)
```

AST · строки 36–39

```
39 Инициализирует — : timestamp(timestamp), id(id), failure_reason(failure_reason)
39 Пустое тело функции.
```

<a id="sym-2004301"></a>

## webrtc::LoggedBweProbeFailureEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 41 · function

```
int64_t webrtc::LoggedBweProbeFailureEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает timestamp.us()
```

<a id="sym-2004302"></a>

## webrtc::LoggedBweProbeFailureEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 42 · function

```
int64_t webrtc::LoggedBweProbeFailureEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает timestamp.ms()
```

<a id="sym-2004303"></a>

## webrtc::LoggedBweProbeFailureEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 43 · function

```
Timestamp webrtc::LoggedBweProbeFailureEvent::log_time() const
```

AST · строки 43–43

```
43 Возвращает timestamp
```

<a id="sym-2004304"></a>

## webrtc::RtcEventProbeResultFailure::RtcEventProbeResultFailure

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 54 · prototype

```
webrtc::RtcEventProbeResultFailure::RtcEventProbeResultFailure(int32_t id,ProbeFailureReason failure_reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004305"></a>

## webrtc::RtcEventProbeResultFailure::~RtcEventProbeResultFailure

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 55 · prototype

```
webrtc::RtcEventProbeResultFailure::~RtcEventProbeResultFailure()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004306"></a>

## webrtc::RtcEventProbeResultFailure::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 57 · function

```
Type webrtc::RtcEventProbeResultFailure::GetType() const
```

AST · строки 57–57

```
57 Возвращает kType
```

<a id="sym-2004307"></a>

## webrtc::RtcEventProbeResultFailure::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 58 · function

```
bool webrtc::RtcEventProbeResultFailure::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-2004308"></a>

## webrtc::RtcEventProbeResultFailure::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 60 · prototype

```
std::unique_ptr<RtcEventProbeResultFailure> webrtc::RtcEventProbeResultFailure::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004309"></a>

## webrtc::RtcEventProbeResultFailure::id

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 62 · function

```
int32_t webrtc::RtcEventProbeResultFailure::id() const
```

AST · строки 62–62

```
62 Возвращает id_
```

<a id="sym-2004310"></a>

## webrtc::RtcEventProbeResultFailure::failure_reason

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 63 · function

```
ProbeFailureReason webrtc::RtcEventProbeResultFailure::failure_reason() const
```

AST · строки 63–63

```
63 Возвращает failure_reason_
```

<a id="sym-2004311"></a>

## webrtc::RtcEventProbeResultFailure::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 65 · function

```
std::string webrtc::RtcEventProbeResultFailure::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 65–68

```
67 Возвращает ""
```

<a id="sym-2004312"></a>

## webrtc::RtcEventProbeResultFailure::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 70 · function

```
RtcEventLogParseStatus webrtc::RtcEventProbeResultFailure::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedBweProbeFailureEvent> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–76

```
75 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004313"></a>

## webrtc::RtcEventProbeResultFailure::RtcEventProbeResultFailure

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_failure.h, строка 79 · prototype

```
webrtc::RtcEventProbeResultFailure::RtcEventProbeResultFailure(const RtcEventProbeResultFailure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004314"></a>

## webrtc::LoggedBweProbeSuccessEvent::LoggedBweProbeSuccessEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 28 · prototype

```
webrtc::LoggedBweProbeSuccessEvent::LoggedBweProbeSuccessEvent()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004315"></a>

## webrtc::LoggedBweProbeSuccessEvent::LoggedBweProbeSuccessEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 29 · function

```
webrtc::LoggedBweProbeSuccessEvent::LoggedBweProbeSuccessEvent(Timestamp timestamp,int32_t id,int32_t bitrate_bps)
```

AST · строки 29–32

```
32 Инициализирует — : timestamp(timestamp), id(id), bitrate_bps(bitrate_bps)
32 Пустое тело функции.
```

<a id="sym-2004316"></a>

## webrtc::LoggedBweProbeSuccessEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 34 · function

```
int64_t webrtc::LoggedBweProbeSuccessEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает timestamp.us()
```

<a id="sym-2004317"></a>

## webrtc::LoggedBweProbeSuccessEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 35 · function

```
int64_t webrtc::LoggedBweProbeSuccessEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает timestamp.ms()
```

<a id="sym-2004318"></a>

## webrtc::LoggedBweProbeSuccessEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 36 · function

```
Timestamp webrtc::LoggedBweProbeSuccessEvent::log_time() const
```

AST · строки 36–36

```
36 Возвращает timestamp
```

<a id="sym-2004319"></a>

## webrtc::RtcEventProbeResultSuccess::RtcEventProbeResultSuccess

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 47 · prototype

```
webrtc::RtcEventProbeResultSuccess::RtcEventProbeResultSuccess(int32_t id,int32_t bitrate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004320"></a>

## webrtc::RtcEventProbeResultSuccess::~RtcEventProbeResultSuccess

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 48 · prototype

```
webrtc::RtcEventProbeResultSuccess::~RtcEventProbeResultSuccess()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004321"></a>

## webrtc::RtcEventProbeResultSuccess::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 50 · function

```
Type webrtc::RtcEventProbeResultSuccess::GetType() const
```

AST · строки 50–50

```
50 Возвращает kType
```

<a id="sym-2004322"></a>

## webrtc::RtcEventProbeResultSuccess::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 51 · function

```
bool webrtc::RtcEventProbeResultSuccess::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-2004323"></a>

## webrtc::RtcEventProbeResultSuccess::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 53 · prototype

```
std::unique_ptr<RtcEventProbeResultSuccess> webrtc::RtcEventProbeResultSuccess::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004324"></a>

## webrtc::RtcEventProbeResultSuccess::id

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 55 · function

```
int32_t webrtc::RtcEventProbeResultSuccess::id() const
```

AST · строки 55–55

```
55 Возвращает id_
```

<a id="sym-2004325"></a>

## webrtc::RtcEventProbeResultSuccess::bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 56 · function

```
int32_t webrtc::RtcEventProbeResultSuccess::bitrate_bps() const
```

AST · строки 56–56

```
56 Возвращает bitrate_bps_
```

<a id="sym-2004326"></a>

## webrtc::RtcEventProbeResultSuccess::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 58 · function

```
std::string webrtc::RtcEventProbeResultSuccess::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 58–61

```
60 Возвращает ""
```

<a id="sym-2004327"></a>

## webrtc::RtcEventProbeResultSuccess::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 63 · function

```
RtcEventLogParseStatus webrtc::RtcEventProbeResultSuccess::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedBweProbeSuccessEvent> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–69

```
68 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004328"></a>

## webrtc::RtcEventProbeResultSuccess::RtcEventProbeResultSuccess

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_probe_result_success.h, строка 72 · prototype

```
webrtc::RtcEventProbeResultSuccess::RtcEventProbeResultSuccess(const RtcEventProbeResultSuccess & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004329"></a>

## webrtc::LoggedRemoteEstimateEvent::LoggedRemoteEstimateEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_remote_estimate.h, строка 27 · prototype

```
webrtc::LoggedRemoteEstimateEvent::LoggedRemoteEstimateEvent()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004330"></a>

## webrtc::LoggedRemoteEstimateEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_remote_estimate.h, строка 29 · function

```
int64_t webrtc::LoggedRemoteEstimateEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает timestamp.us()
```

<a id="sym-2004331"></a>

## webrtc::LoggedRemoteEstimateEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_remote_estimate.h, строка 30 · function

```
int64_t webrtc::LoggedRemoteEstimateEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает timestamp.ms()
```

<a id="sym-2004332"></a>

## webrtc::LoggedRemoteEstimateEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_remote_estimate.h, строка 31 · function

```
Timestamp webrtc::LoggedRemoteEstimateEvent::log_time() const
```

AST · строки 31–31

```
31 Возвращает timestamp
```

<a id="sym-2004333"></a>

## webrtc::RtcEventRemoteEstimate::RtcEventRemoteEstimate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_remote_estimate.h, строка 42 · function

```
webrtc::RtcEventRemoteEstimate::RtcEventRemoteEstimate(DataRate link_capacity_lower,DataRate link_capacity_upper)
```

AST · строки 42–45

```
44 Инициализирует — : link_capacity_lower_(link_capacity_lower), link_capacity_upper_(link_capacity_upper)
45 Пустое тело функции.
```

<a id="sym-2004334"></a>

## webrtc::RtcEventRemoteEstimate::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_remote_estimate.h, строка 47 · function

```
Type webrtc::RtcEventRemoteEstimate::GetType() const
```

AST · строки 47–47

```
47 Возвращает kType
```

<a id="sym-2004335"></a>

## webrtc::RtcEventRemoteEstimate::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_remote_estimate.h, строка 48 · function

```
bool webrtc::RtcEventRemoteEstimate::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-2004336"></a>

## webrtc::RtcEventRemoteEstimate::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_remote_estimate.h, строка 50 · function

```
std::string webrtc::RtcEventRemoteEstimate::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 50–53

```
52 Возвращает ""
```

<a id="sym-2004337"></a>

## webrtc::RtcEventRemoteEstimate::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_remote_estimate.h, строка 55 · function

```
RtcEventLogParseStatus webrtc::RtcEventRemoteEstimate::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedRemoteEstimateEvent> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–61

```
60 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004338"></a>

## webrtc::LoggedRouteChangeEvent::LoggedRouteChangeEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 26 · prototype

```
webrtc::LoggedRouteChangeEvent::LoggedRouteChangeEvent()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004339"></a>

## webrtc::LoggedRouteChangeEvent::LoggedRouteChangeEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 27 · function

```
webrtc::LoggedRouteChangeEvent::LoggedRouteChangeEvent(Timestamp timestamp,bool connected,uint32_t overhead)
```

AST · строки 27–28

```
28 Инициализирует — : timestamp(timestamp), connected(connected), overhead(overhead)
28 Пустое тело функции.
```

<a id="sym-2004340"></a>

## webrtc::LoggedRouteChangeEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 30 · function

```
int64_t webrtc::LoggedRouteChangeEvent::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает timestamp.us()
```

<a id="sym-2004341"></a>

## webrtc::LoggedRouteChangeEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 31 · function

```
int64_t webrtc::LoggedRouteChangeEvent::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает timestamp.ms()
```

<a id="sym-2004342"></a>

## webrtc::LoggedRouteChangeEvent::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 32 · function

```
Timestamp webrtc::LoggedRouteChangeEvent::log_time() const
```

AST · строки 32–32

```
32 Возвращает timestamp
```

<a id="sym-2004343"></a>

## webrtc::RtcEventRouteChange::RtcEventRouteChange

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 43 · prototype

```
webrtc::RtcEventRouteChange::RtcEventRouteChange(bool connected,uint32_t overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004344"></a>

## webrtc::RtcEventRouteChange::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 46 · function

```
Type webrtc::RtcEventRouteChange::GetType() const
```

AST · строки 46–46

```
46 Возвращает kType
```

<a id="sym-2004345"></a>

## webrtc::RtcEventRouteChange::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 47 · function

```
bool webrtc::RtcEventRouteChange::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-2004346"></a>

## webrtc::RtcEventRouteChange::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 49 · prototype

```
std::unique_ptr<RtcEventRouteChange> webrtc::RtcEventRouteChange::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004347"></a>

## webrtc::RtcEventRouteChange::connected

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 51 · function

```
bool webrtc::RtcEventRouteChange::connected() const
```

AST · строки 51–51

```
51 Возвращает connected_
```

<a id="sym-2004348"></a>

## webrtc::RtcEventRouteChange::overhead

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 52 · function

```
uint32_t webrtc::RtcEventRouteChange::overhead() const
```

AST · строки 52–52

```
52 Возвращает overhead_
```

<a id="sym-2004349"></a>

## webrtc::RtcEventRouteChange::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 54 · function

```
std::string webrtc::RtcEventRouteChange::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 54–57

```
56 Возвращает ""
```

<a id="sym-2004350"></a>

## webrtc::RtcEventRouteChange::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 59 · function

```
RtcEventLogParseStatus webrtc::RtcEventRouteChange::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedRouteChangeEvent> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–65

```
64 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004351"></a>

## webrtc::RtcEventRouteChange::RtcEventRouteChange

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_route_change.h, строка 68 · prototype

```
webrtc::RtcEventRouteChange::RtcEventRouteChange(const RtcEventRouteChange & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004352"></a>

## webrtc::RtcEventRtcpPacketIncoming::RtcEventRtcpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_incoming.h, строка 33 · prototype

```
webrtc::RtcEventRtcpPacketIncoming::RtcEventRtcpPacketIncoming(rtc::ArrayView<const uint8_t> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004353"></a>

## webrtc::RtcEventRtcpPacketIncoming::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_incoming.h, строка 36 · function

```
Type webrtc::RtcEventRtcpPacketIncoming::GetType() const
```

AST · строки 36–36

```
36 Возвращает kType
```

<a id="sym-2004354"></a>

## webrtc::RtcEventRtcpPacketIncoming::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_incoming.h, строка 37 · function

```
bool webrtc::RtcEventRtcpPacketIncoming::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-2004355"></a>

## webrtc::RtcEventRtcpPacketIncoming::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_incoming.h, строка 39 · prototype

```
std::unique_ptr<RtcEventRtcpPacketIncoming> webrtc::RtcEventRtcpPacketIncoming::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004356"></a>

## webrtc::RtcEventRtcpPacketIncoming::packet

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_incoming.h, строка 41 · function

```
const rtc::Buffer & webrtc::RtcEventRtcpPacketIncoming::packet() const
```

Границы Ctags · строки 41–41

```
41 Возвращает packet_
```

<a id="sym-2004357"></a>

## webrtc::RtcEventRtcpPacketIncoming::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_incoming.h, строка 43 · function

```
std::string webrtc::RtcEventRtcpPacketIncoming::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 43–46

```
45 Возвращает ""
```

<a id="sym-2004358"></a>

## webrtc::RtcEventRtcpPacketIncoming::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_incoming.h, строка 48 · function

```
RtcEventLogParseStatus webrtc::RtcEventRtcpPacketIncoming::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedRtcpPacketIncoming> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–54

```
53 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004359"></a>

## webrtc::RtcEventRtcpPacketIncoming::RtcEventRtcpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_incoming.h, строка 57 · prototype

```
webrtc::RtcEventRtcpPacketIncoming::RtcEventRtcpPacketIncoming(const RtcEventRtcpPacketIncoming & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004360"></a>

## webrtc::RtcEventRtcpPacketOutgoing::RtcEventRtcpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_outgoing.h, строка 33 · prototype

```
webrtc::RtcEventRtcpPacketOutgoing::RtcEventRtcpPacketOutgoing(rtc::ArrayView<const uint8_t> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004361"></a>

## webrtc::RtcEventRtcpPacketOutgoing::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_outgoing.h, строка 36 · function

```
Type webrtc::RtcEventRtcpPacketOutgoing::GetType() const
```

AST · строки 36–36

```
36 Возвращает kType
```

<a id="sym-2004362"></a>

## webrtc::RtcEventRtcpPacketOutgoing::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_outgoing.h, строка 37 · function

```
bool webrtc::RtcEventRtcpPacketOutgoing::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-2004363"></a>

## webrtc::RtcEventRtcpPacketOutgoing::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_outgoing.h, строка 39 · prototype

```
std::unique_ptr<RtcEventRtcpPacketOutgoing> webrtc::RtcEventRtcpPacketOutgoing::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004364"></a>

## webrtc::RtcEventRtcpPacketOutgoing::packet

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_outgoing.h, строка 41 · function

```
const rtc::Buffer & webrtc::RtcEventRtcpPacketOutgoing::packet() const
```

Границы Ctags · строки 41–41

```
41 Возвращает packet_
```

<a id="sym-2004365"></a>

## webrtc::RtcEventRtcpPacketOutgoing::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_outgoing.h, строка 43 · function

```
std::string webrtc::RtcEventRtcpPacketOutgoing::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 43–46

```
45 Возвращает ""
```

<a id="sym-2004366"></a>

## webrtc::RtcEventRtcpPacketOutgoing::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_outgoing.h, строка 48 · function

```
RtcEventLogParseStatus webrtc::RtcEventRtcpPacketOutgoing::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedRtcpPacketOutgoing> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–54

```
53 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004367"></a>

## webrtc::RtcEventRtcpPacketOutgoing::RtcEventRtcpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtcp_packet_outgoing.h, строка 57 · prototype

```
webrtc::RtcEventRtcpPacketOutgoing::RtcEventRtcpPacketOutgoing(const RtcEventRtcpPacketOutgoing & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004368"></a>

## webrtc::RtcEventRtpPacketIncoming::RtcEventRtpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 37 · prototype

```
webrtc::RtcEventRtpPacketIncoming::RtcEventRtpPacketIncoming(const RtpPacketReceived & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004369"></a>

## webrtc::RtcEventRtpPacketIncoming::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 40 · function

```
Type webrtc::RtcEventRtpPacketIncoming::GetType() const
```

AST · строки 40–40

```
40 Возвращает kType
```

<a id="sym-2004370"></a>

## webrtc::RtcEventRtpPacketIncoming::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 41 · function

```
bool webrtc::RtcEventRtpPacketIncoming::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-2004371"></a>

## webrtc::RtcEventRtpPacketIncoming::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 43 · prototype

```
std::unique_ptr<RtcEventRtpPacketIncoming> webrtc::RtcEventRtpPacketIncoming::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004372"></a>

## webrtc::RtcEventRtpPacketIncoming::packet_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 45 · function

```
size_t webrtc::RtcEventRtpPacketIncoming::packet_length() const
```

Возвращает результат packet_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает packet_.size()
```

<a id="sym-2004373"></a>

## webrtc::RtcEventRtpPacketIncoming::RawHeader

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 47 · function

```
rtc::ArrayView<const uint8_t> webrtc::RtcEventRtpPacketIncoming::RawHeader() const
```

AST · строки 47–49

```
48 Возвращает rtc::MakeArrayView(packet_.data(), header_length())
```

<a id="sym-2004374"></a>

## webrtc::RtcEventRtpPacketIncoming::Ssrc

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 50 · function

```
uint32_t webrtc::RtcEventRtpPacketIncoming::Ssrc() const
```

Возвращает результат packet_.Ssrc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает packet_.Ssrc()
```

<a id="sym-2004375"></a>

## webrtc::RtcEventRtpPacketIncoming::Timestamp

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 51 · function

```
uint32_t webrtc::RtcEventRtpPacketIncoming::Timestamp() const
```

Возвращает результат packet_.Timestamp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает packet_.Timestamp()
```

<a id="sym-2004376"></a>

## webrtc::RtcEventRtpPacketIncoming::SequenceNumber

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 52 · function

```
uint16_t webrtc::RtcEventRtpPacketIncoming::SequenceNumber() const
```

Возвращает результат packet_.SequenceNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает packet_.SequenceNumber()
```

<a id="sym-2004377"></a>

## webrtc::RtcEventRtpPacketIncoming::PayloadType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 53 · function

```
uint8_t webrtc::RtcEventRtpPacketIncoming::PayloadType() const
```

Возвращает результат packet_.PayloadType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает packet_.PayloadType()
```

<a id="sym-2004378"></a>

## webrtc::RtcEventRtpPacketIncoming::Marker

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 54 · function

```
bool webrtc::RtcEventRtpPacketIncoming::Marker() const
```

Возвращает результат packet_.Marker без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает packet_.Marker()
```

<a id="sym-2004379"></a>

## webrtc::RtcEventRtpPacketIncoming::GetExtension

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 56 · function

```
bool webrtc::RtcEventRtpPacketIncoming::GetExtension(Args &&...args) const
```

AST · строки 56–58

```
57 Возвращает packet_.GetExtension<ExtensionTrait>(std::forward<Args>(args)...)
```

<a id="sym-2004380"></a>

## webrtc::RtcEventRtpPacketIncoming::HasExtension

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 60 · function

```
bool webrtc::RtcEventRtpPacketIncoming::HasExtension() const
```

AST · строки 60–62

```
61 Возвращает packet_.HasExtension<ExtensionTrait>()
```

<a id="sym-2004381"></a>

## webrtc::RtcEventRtpPacketIncoming::payload_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 64 · function

```
size_t webrtc::RtcEventRtpPacketIncoming::payload_length() const
```

Возвращает результат packet_.payload_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает packet_.payload_size()
```

<a id="sym-2004382"></a>

## webrtc::RtcEventRtpPacketIncoming::header_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 65 · function

```
size_t webrtc::RtcEventRtpPacketIncoming::header_length() const
```

Возвращает результат packet_.headers_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает packet_.headers_size()
```

<a id="sym-2004383"></a>

## webrtc::RtcEventRtpPacketIncoming::padding_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 66 · function

```
size_t webrtc::RtcEventRtpPacketIncoming::padding_length() const
```

Возвращает результат packet_.padding_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает packet_.padding_size()
```

<a id="sym-2004384"></a>

## webrtc::RtcEventRtpPacketIncoming::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 68 · function

```
std::string webrtc::RtcEventRtpPacketIncoming::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 68–71

```
70 Возвращает ""
```

<a id="sym-2004385"></a>

## webrtc::RtcEventRtpPacketIncoming::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 73 · function

```
RtcEventLogParseStatus webrtc::RtcEventRtpPacketIncoming::Parse(absl::string_view encoded_bytes,bool batched,std::map<uint32_t,std::vector<LoggedRtpPacketIncoming>> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–79

```
78 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004386"></a>

## webrtc::RtcEventRtpPacketIncoming::RtcEventRtpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_incoming.h, строка 82 · prototype

```
webrtc::RtcEventRtpPacketIncoming::RtcEventRtpPacketIncoming(const RtcEventRtpPacketIncoming & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004387"></a>

## webrtc::RtcEventRtpPacketOutgoing::RtcEventRtpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 37 · prototype

```
webrtc::RtcEventRtpPacketOutgoing::RtcEventRtpPacketOutgoing(const RtpPacketToSend & packet,int probe_cluster_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004388"></a>

## webrtc::RtcEventRtpPacketOutgoing::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 41 · function

```
Type webrtc::RtcEventRtpPacketOutgoing::GetType() const
```

AST · строки 41–41

```
41 Возвращает kType
```

<a id="sym-2004389"></a>

## webrtc::RtcEventRtpPacketOutgoing::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 42 · function

```
bool webrtc::RtcEventRtpPacketOutgoing::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-2004390"></a>

## webrtc::RtcEventRtpPacketOutgoing::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 44 · prototype

```
std::unique_ptr<RtcEventRtpPacketOutgoing> webrtc::RtcEventRtpPacketOutgoing::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004391"></a>

## webrtc::RtcEventRtpPacketOutgoing::packet_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 46 · function

```
size_t webrtc::RtcEventRtpPacketOutgoing::packet_length() const
```

Возвращает результат packet_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает packet_.size()
```

<a id="sym-2004392"></a>

## webrtc::RtcEventRtpPacketOutgoing::RawHeader

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 48 · function

```
rtc::ArrayView<const uint8_t> webrtc::RtcEventRtpPacketOutgoing::RawHeader() const
```

AST · строки 48–50

```
49 Возвращает rtc::MakeArrayView(packet_.data(), header_length())
```

<a id="sym-2004393"></a>

## webrtc::RtcEventRtpPacketOutgoing::Ssrc

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 51 · function

```
uint32_t webrtc::RtcEventRtpPacketOutgoing::Ssrc() const
```

Возвращает результат packet_.Ssrc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает packet_.Ssrc()
```

<a id="sym-2004394"></a>

## webrtc::RtcEventRtpPacketOutgoing::Timestamp

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 52 · function

```
uint32_t webrtc::RtcEventRtpPacketOutgoing::Timestamp() const
```

Возвращает результат packet_.Timestamp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает packet_.Timestamp()
```

<a id="sym-2004395"></a>

## webrtc::RtcEventRtpPacketOutgoing::SequenceNumber

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 53 · function

```
uint16_t webrtc::RtcEventRtpPacketOutgoing::SequenceNumber() const
```

Возвращает результат packet_.SequenceNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает packet_.SequenceNumber()
```

<a id="sym-2004396"></a>

## webrtc::RtcEventRtpPacketOutgoing::PayloadType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 54 · function

```
uint8_t webrtc::RtcEventRtpPacketOutgoing::PayloadType() const
```

Возвращает результат packet_.PayloadType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает packet_.PayloadType()
```

<a id="sym-2004397"></a>

## webrtc::RtcEventRtpPacketOutgoing::Marker

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 55 · function

```
bool webrtc::RtcEventRtpPacketOutgoing::Marker() const
```

Возвращает результат packet_.Marker без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает packet_.Marker()
```

<a id="sym-2004398"></a>

## webrtc::RtcEventRtpPacketOutgoing::GetExtension

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 57 · function

```
bool webrtc::RtcEventRtpPacketOutgoing::GetExtension(Args &&...args) const
```

AST · строки 57–59

```
58 Возвращает packet_.GetExtension<ExtensionTrait>(std::forward<Args>(args)...)
```

<a id="sym-2004399"></a>

## webrtc::RtcEventRtpPacketOutgoing::HasExtension

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 61 · function

```
bool webrtc::RtcEventRtpPacketOutgoing::HasExtension() const
```

AST · строки 61–63

```
62 Возвращает packet_.HasExtension<ExtensionTrait>()
```

<a id="sym-2004400"></a>

## webrtc::RtcEventRtpPacketOutgoing::payload_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 65 · function

```
size_t webrtc::RtcEventRtpPacketOutgoing::payload_length() const
```

Возвращает результат packet_.payload_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает packet_.payload_size()
```

<a id="sym-2004401"></a>

## webrtc::RtcEventRtpPacketOutgoing::header_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 66 · function

```
size_t webrtc::RtcEventRtpPacketOutgoing::header_length() const
```

Возвращает результат packet_.headers_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает packet_.headers_size()
```

<a id="sym-2004402"></a>

## webrtc::RtcEventRtpPacketOutgoing::padding_length

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 67 · function

```
size_t webrtc::RtcEventRtpPacketOutgoing::padding_length() const
```

Возвращает результат packet_.padding_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает packet_.padding_size()
```

<a id="sym-2004403"></a>

## webrtc::RtcEventRtpPacketOutgoing::probe_cluster_id

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 68 · function

```
int webrtc::RtcEventRtpPacketOutgoing::probe_cluster_id() const
```

AST · строки 68–68

```
68 Возвращает probe_cluster_id_
```

<a id="sym-2004404"></a>

## webrtc::RtcEventRtpPacketOutgoing::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 70 · function

```
std::string webrtc::RtcEventRtpPacketOutgoing::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 70–73

```
72 Возвращает ""
```

<a id="sym-2004405"></a>

## webrtc::RtcEventRtpPacketOutgoing::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 75 · function

```
RtcEventLogParseStatus webrtc::RtcEventRtpPacketOutgoing::Parse(absl::string_view encoded_bytes,bool batched,std::map<uint32_t,std::vector<LoggedRtpPacketOutgoing>> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–81

```
80 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004406"></a>

## webrtc::RtcEventRtpPacketOutgoing::RtcEventRtpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_rtp_packet_outgoing.h, строка 84 · prototype

```
webrtc::RtcEventRtpPacketOutgoing::RtcEventRtpPacketOutgoing(const RtcEventRtpPacketOutgoing & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004407"></a>

## webrtc::LoggedVideoRecvConfig::LoggedVideoRecvConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 27 · prototype

```
webrtc::LoggedVideoRecvConfig::LoggedVideoRecvConfig()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004408"></a>

## webrtc::LoggedVideoRecvConfig::LoggedVideoRecvConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 28 · function

```
webrtc::LoggedVideoRecvConfig::LoggedVideoRecvConfig(Timestamp timestamp,const rtclog::StreamConfig config)
```

AST · строки 28–29

```
29 Инициализирует — : timestamp(timestamp), config(config)
29 Пустое тело функции.
```

<a id="sym-2004409"></a>

## webrtc::LoggedVideoRecvConfig::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 31 · function

```
int64_t webrtc::LoggedVideoRecvConfig::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает timestamp.us()
```

<a id="sym-2004410"></a>

## webrtc::LoggedVideoRecvConfig::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 32 · function

```
int64_t webrtc::LoggedVideoRecvConfig::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает timestamp.ms()
```

<a id="sym-2004411"></a>

## webrtc::LoggedVideoRecvConfig::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 33 · function

```
Timestamp webrtc::LoggedVideoRecvConfig::log_time() const
```

AST · строки 33–33

```
33 Возвращает timestamp
```

<a id="sym-2004412"></a>

## webrtc::RtcEventVideoReceiveStreamConfig::RtcEventVideoReceiveStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 43 · prototype

```
webrtc::RtcEventVideoReceiveStreamConfig::RtcEventVideoReceiveStreamConfig(std::unique_ptr<rtclog::StreamConfig> config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004413"></a>

## webrtc::RtcEventVideoReceiveStreamConfig::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 47 · function

```
Type webrtc::RtcEventVideoReceiveStreamConfig::GetType() const
```

AST · строки 47–47

```
47 Возвращает kType
```

<a id="sym-2004414"></a>

## webrtc::RtcEventVideoReceiveStreamConfig::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 48 · function

```
bool webrtc::RtcEventVideoReceiveStreamConfig::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-2004415"></a>

## webrtc::RtcEventVideoReceiveStreamConfig::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 50 · prototype

```
std::unique_ptr<RtcEventVideoReceiveStreamConfig> webrtc::RtcEventVideoReceiveStreamConfig::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004416"></a>

## webrtc::RtcEventVideoReceiveStreamConfig::config

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 52 · function

```
const rtclog::StreamConfig & webrtc::RtcEventVideoReceiveStreamConfig::config() const
```

Границы Ctags · строки 52–52

```
52 Возвращает *config_
```

<a id="sym-2004417"></a>

## webrtc::RtcEventVideoReceiveStreamConfig::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 54 · function

```
std::string webrtc::RtcEventVideoReceiveStreamConfig::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 54–57

```
56 Возвращает ""
```

<a id="sym-2004418"></a>

## webrtc::RtcEventVideoReceiveStreamConfig::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 59 · function

```
RtcEventLogParseStatus webrtc::RtcEventVideoReceiveStreamConfig::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedVideoRecvConfig> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–65

```
64 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004419"></a>

## webrtc::RtcEventVideoReceiveStreamConfig::RtcEventVideoReceiveStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_receive_stream_config.h, строка 68 · prototype

```
webrtc::RtcEventVideoReceiveStreamConfig::RtcEventVideoReceiveStreamConfig(const RtcEventVideoReceiveStreamConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004420"></a>

## webrtc::LoggedVideoSendConfig::LoggedVideoSendConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 27 · prototype

```
webrtc::LoggedVideoSendConfig::LoggedVideoSendConfig()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004421"></a>

## webrtc::LoggedVideoSendConfig::LoggedVideoSendConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 28 · function

```
webrtc::LoggedVideoSendConfig::LoggedVideoSendConfig(Timestamp timestamp,const rtclog::StreamConfig config)
```

AST · строки 28–29

```
29 Инициализирует — : timestamp(timestamp), config(config)
29 Пустое тело функции.
```

<a id="sym-2004422"></a>

## webrtc::LoggedVideoSendConfig::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 31 · function

```
int64_t webrtc::LoggedVideoSendConfig::log_time_us() const
```

Возвращает результат timestamp.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает timestamp.us()
```

<a id="sym-2004423"></a>

## webrtc::LoggedVideoSendConfig::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 32 · function

```
int64_t webrtc::LoggedVideoSendConfig::log_time_ms() const
```

Возвращает результат timestamp.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает timestamp.ms()
```

<a id="sym-2004424"></a>

## webrtc::LoggedVideoSendConfig::log_time

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 33 · function

```
Timestamp webrtc::LoggedVideoSendConfig::log_time() const
```

AST · строки 33–33

```
33 Возвращает timestamp
```

<a id="sym-2004425"></a>

## webrtc::RtcEventVideoSendStreamConfig::RtcEventVideoSendStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 43 · prototype

```
webrtc::RtcEventVideoSendStreamConfig::RtcEventVideoSendStreamConfig(std::unique_ptr<rtclog::StreamConfig> config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004426"></a>

## webrtc::RtcEventVideoSendStreamConfig::GetType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 47 · function

```
Type webrtc::RtcEventVideoSendStreamConfig::GetType() const
```

AST · строки 47–47

```
47 Возвращает kType
```

<a id="sym-2004427"></a>

## webrtc::RtcEventVideoSendStreamConfig::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 48 · function

```
bool webrtc::RtcEventVideoSendStreamConfig::IsConfigEvent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-2004428"></a>

## webrtc::RtcEventVideoSendStreamConfig::Copy

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 50 · prototype

```
std::unique_ptr<RtcEventVideoSendStreamConfig> webrtc::RtcEventVideoSendStreamConfig::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004429"></a>

## webrtc::RtcEventVideoSendStreamConfig::config

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 52 · function

```
const rtclog::StreamConfig & webrtc::RtcEventVideoSendStreamConfig::config() const
```

Границы Ctags · строки 52–52

```
52 Возвращает *config_
```

<a id="sym-2004430"></a>

## webrtc::RtcEventVideoSendStreamConfig::Encode

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 54 · function

```
std::string webrtc::RtcEventVideoSendStreamConfig::Encode(rtc::ArrayView<const RtcEvent * > batch)
```

AST · строки 54–57

```
56 Возвращает ""
```

<a id="sym-2004431"></a>

## webrtc::RtcEventVideoSendStreamConfig::Parse

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 59 · function

```
RtcEventLogParseStatus webrtc::RtcEventVideoSendStreamConfig::Parse(absl::string_view encoded_bytes,bool batched,std::vector<LoggedVideoSendConfig> & output)
```

Возвращает результат RtcEventLogParseStatus::Error с аргументами "Not Implemented", __FILE__, __LINE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–65

```
64 Возвращает RtcEventLogParseStatus::Error("Not Implemented", __FILE__, __LINE__)
```

<a id="sym-2004432"></a>

## webrtc::RtcEventVideoSendStreamConfig::RtcEventVideoSendStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/events/rtc_event_video_send_stream_config.h, строка 68 · prototype

```
webrtc::RtcEventVideoSendStreamConfig::RtcEventVideoSendStreamConfig(const RtcEventVideoSendStreamConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004433"></a>

## webrtc::FakeRtcEventLog::FakeRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log.h, строка 26 · prototype

```
webrtc::FakeRtcEventLog::FakeRtcEventLog()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004434"></a>

## webrtc::FakeRtcEventLog::~FakeRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log.h, строка 27 · prototype

```
webrtc::FakeRtcEventLog::~FakeRtcEventLog()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004435"></a>

## webrtc::FakeRtcEventLog::StartLogging

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log.h, строка 29 · prototype

```
bool webrtc::FakeRtcEventLog::StartLogging(std::unique_ptr<RtcEventLogOutput> output,int64_t output_period_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004436"></a>

## webrtc::FakeRtcEventLog::StopLogging

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log.h, строка 31 · prototype

```
void webrtc::FakeRtcEventLog::StopLogging()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004437"></a>

## webrtc::FakeRtcEventLog::Log

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log.h, строка 32 · prototype

```
void webrtc::FakeRtcEventLog::Log(std::unique_ptr<RtcEvent> event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004438"></a>

## webrtc::FakeRtcEventLog::GetEventCount

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log.h, строка 33 · prototype

```
int webrtc::FakeRtcEventLog::GetEventCount(RtcEvent::Type event_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004439"></a>

## webrtc::FakeRtcEventLog::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log.h, строка 37 · prototype

```
std::map<RtcEvent::Type,int> count_ webrtc::FakeRtcEventLog::RTC_GUARDED_BY(mu_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2004440"></a>

## webrtc::FakeRtcEventLogFactory::FakeRtcEventLogFactory

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log_factory.h, строка 23 · prototype

```
webrtc::FakeRtcEventLogFactory::FakeRtcEventLogFactory()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004441"></a>

## webrtc::FakeRtcEventLogFactory::~FakeRtcEventLogFactory

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log_factory.h, строка 24 · prototype

```
webrtc::FakeRtcEventLogFactory::~FakeRtcEventLogFactory()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004442"></a>

## webrtc::FakeRtcEventLogFactory::Create

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log_factory.h, строка 26 · prototype

```
std::unique_ptr<RtcEventLog> webrtc::FakeRtcEventLogFactory::Create(RtcEventLog::EncodingType encoding_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004443"></a>

## webrtc::FakeRtcEventLogFactory::CreateRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log_factory.h, строка 29 · prototype

```
std::unique_ptr<RtcEventLog> webrtc::FakeRtcEventLogFactory::CreateRtcEventLog(RtcEventLog::EncodingType encoding_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004444"></a>

## webrtc::FakeRtcEventLogFactory::last_log_created

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/fake_rtc_event_log_factory.h, строка 32 · function

```
webrtc::FakeRtcEventLog * webrtc::FakeRtcEventLogFactory::last_log_created()
```

AST · строки 32–32

```
32 Возвращает last_log_created_
```

<a id="sym-2004445"></a>

## webrtc::IceEventLog::IceEventLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/ice_logger.h, строка 28 · prototype

```
webrtc::IceEventLog::IceEventLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004446"></a>

## webrtc::IceEventLog::~IceEventLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/ice_logger.h, строка 29 · prototype

```
webrtc::IceEventLog::~IceEventLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004447"></a>

## webrtc::IceEventLog::set_event_log

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/ice_logger.h, строка 31 · function

```
void webrtc::IceEventLog::set_event_log(RtcEventLog * event_log)
```

Выполняет присваивание event_log_ из event_log. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в event_log_ значение event_log
```

<a id="sym-2004448"></a>

## webrtc::IceEventLog::LogCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/ice_logger.h, строка 33 · prototype

```
void webrtc::IceEventLog::LogCandidatePairConfig(IceCandidatePairConfigType type,uint32_t candidate_pair_id,const IceCandidatePairDescription & candidate_pair_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004449"></a>

## webrtc::IceEventLog::LogCandidatePairEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/ice_logger.h, строка 38 · prototype

```
void webrtc::IceEventLog::LogCandidatePairEvent(IceCandidatePairEventType type,uint32_t candidate_pair_id,uint32_t transaction_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004450"></a>

## webrtc::IceEventLog::DumpCandidatePairDescriptionToMemoryAsConfigEvents

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/ice_logger.h, строка 46 · prototype

```
void webrtc::IceEventLog::DumpCandidatePairDescriptionToMemoryAsConfigEvents() const
```

Комментарий исходника

```
This method constructs a config event for each candidate pair with their
description and logs these config events. It is intended to be called when
logging starts to ensure that we have at least one config for each
candidate pair id.
```

<a id="sym-2004451"></a>

## webrtc::MockRtcEventLog::MockRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/mock/mock_rtc_event_log.h, строка 23 · prototype

```
webrtc::MockRtcEventLog::MockRtcEventLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004452"></a>

## webrtc::MockRtcEventLog::Log

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/mock/mock_rtc_event_log.h, строка 34 · function

```
void webrtc::MockRtcEventLog::Log(std::unique_ptr<RtcEvent> event)
```

AST · строки 34–36

```
35 Возвращает LogProxy(event.get())
```

<a id="sym-2004453"></a>

## webrtc::RtcEventLogImpl::RtcEventLogImpl

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 36 · prototype

```
webrtc::RtcEventLogImpl::RtcEventLogImpl(EncodingType encoding_type,TaskQueueFactory * task_queue_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004454"></a>

## webrtc::RtcEventLogImpl::RtcEventLogImpl

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 38 · prototype

```
webrtc::RtcEventLogImpl::RtcEventLogImpl(const RtcEventLogImpl &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2004455"></a>

## webrtc::RtcEventLogImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 39 · prototype

```
RtcEventLogImpl & webrtc::RtcEventLogImpl::operator =(const RtcEventLogImpl &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2004456"></a>

## webrtc::RtcEventLogImpl::StartLogging

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 45 · prototype

```
bool webrtc::RtcEventLogImpl::StartLogging(std::unique_ptr<RtcEventLogOutput> output,int64_t output_period_ms)
```

Комментарий исходника

```
TODO(eladalon): We should change these name to reflect that what we're
actually starting/stopping is the output of the log, not the log itself.
```

<a id="sym-2004457"></a>

## webrtc::RtcEventLogImpl::StopLogging

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 47 · prototype

```
void webrtc::RtcEventLogImpl::StopLogging()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004458"></a>

## webrtc::RtcEventLogImpl::StopLogging

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 48 · prototype

```
void webrtc::RtcEventLogImpl::StopLogging(std::function<void ()> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004459"></a>

## webrtc::RtcEventLogImpl::Log

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 50 · prototype

```
void webrtc::RtcEventLogImpl::Log(std::unique_ptr<RtcEvent> event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004460"></a>

## webrtc::RtcEventLogImpl::LogToMemory

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 53 · prototype

```
void webrtc::RtcEventLogImpl::LogToMemory(std::unique_ptr<RtcEvent> event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004461"></a>

## webrtc::RtcEventLogImpl::LogEventsFromMemoryToOutput

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 54 · prototype

```
void webrtc::RtcEventLogImpl::LogEventsFromMemoryToOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004462"></a>

## webrtc::RtcEventLogImpl::StopOutput

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 56 · prototype

```
void webrtc::RtcEventLogImpl::StopOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004463"></a>

## webrtc::RtcEventLogImpl::WriteConfigsAndHistoryToOutput

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 58 · prototype

```
void webrtc::RtcEventLogImpl::WriteConfigsAndHistoryToOutput(absl::string_view encoded_configs,absl::string_view encoded_history)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004464"></a>

## webrtc::RtcEventLogImpl::WriteToOutput

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 61 · prototype

```
void webrtc::RtcEventLogImpl::WriteToOutput(absl::string_view output_string)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004465"></a>

## webrtc::RtcEventLogImpl::StopLoggingInternal

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 63 · prototype

```
void webrtc::RtcEventLogImpl::StopLoggingInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004466"></a>

## webrtc::RtcEventLogImpl::ScheduleOutput

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 65 · prototype

```
void webrtc::RtcEventLogImpl::ScheduleOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004467"></a>

## webrtc::RtcEventLogImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_impl.h, строка 84 · prototype

```
bool logging_state_started_ webrtc::RtcEventLogImpl::RTC_GUARDED_BY(logging_state_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2004468"></a>

## webrtc::LoggedPacketInfo::LoggedPacketInfo

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 76 · prototype

```
webrtc::LoggedPacketInfo::LoggedPacketInfo(const LoggedRtpPacket & rtp,LoggedMediaType media_type,bool rtx,Timestamp capture_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004469"></a>

## webrtc::LoggedPacketInfo::LoggedPacketInfo

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 80 · prototype

```
webrtc::LoggedPacketInfo::LoggedPacketInfo(const LoggedPacketInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004470"></a>

## webrtc::LoggedPacketInfo::~LoggedPacketInfo

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 81 · prototype

```
webrtc::LoggedPacketInfo::~LoggedPacketInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004471"></a>

## webrtc::LoggedPacketInfo::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 82 · function

```
int64_t webrtc::LoggedPacketInfo::log_time_ms() const
```

Возвращает результат log_packet_time.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает log_packet_time.ms()
```

<a id="sym-2004472"></a>

## webrtc::LoggedPacketInfo::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 83 · function

```
int64_t webrtc::LoggedPacketInfo::log_time_us() const
```

Возвращает результат log_packet_time.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает log_packet_time.us()
```

<a id="sym-2004473"></a>

## webrtc::InferredRouteChangeEvent::log_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 122 · function

```
int64_t webrtc::InferredRouteChangeEvent::log_time_ms() const
```

Возвращает результат log_time.ms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает log_time.ms()
```

<a id="sym-2004474"></a>

## webrtc::InferredRouteChangeEvent::log_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 123 · function

```
int64_t webrtc::InferredRouteChangeEvent::log_time_us() const
```

Возвращает результат log_time.us без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает log_time.us()
```

<a id="sym-2004475"></a>

## webrtc::DereferencingVector::DereferencingIterator::DereferencingIterator

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 167 · function

```
webrtc::DereferencingVector::DereferencingIterator::DereferencingIterator(representation ptr)
```

AST · строки 167–167

```
167 Инициализирует — : ptr_(ptr)
167 Пустое тело функции.
```

<a id="sym-2004476"></a>

## webrtc::DereferencingVector::DereferencingIterator::DereferencingIterator

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 169 · function

```
webrtc::DereferencingVector::DereferencingIterator::DereferencingIterator(const DereferencingIterator & other)
```

AST · строки 169–170

```
170 Инициализирует — : ptr_(other.ptr_)
170 Пустое тело функции.
```

<a id="sym-2004477"></a>

## webrtc::DereferencingVector::DereferencingIterator::DereferencingIterator

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 171 · function

```
webrtc::DereferencingVector::DereferencingIterator::DereferencingIterator(const DereferencingIterator && other)
```

AST · строки 171–172

```
172 Инициализирует — : ptr_(other.ptr_)
172 Пустое тело функции.
```

<a id="sym-2004478"></a>

## webrtc::DereferencingVector::DereferencingIterator::~DereferencingIterator

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 173 · prototype

```
webrtc::DereferencingVector::DereferencingIterator::~DereferencingIterator()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004479"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 175 · function

```
DereferencingIterator & webrtc::DereferencingVector::DereferencingIterator::operator =(const DereferencingIterator & other)
```

Границы Ctags · строки 175–178

```
176 Записывает в ptr_ значение other.ptr_
177 Возвращает *this
```

<a id="sym-2004480"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 179 · function

```
DereferencingIterator & webrtc::DereferencingVector::DereferencingIterator::operator =(const DereferencingIterator && other)
```

Границы Ctags · строки 179–182

```
180 Записывает в ptr_ значение other.ptr_
181 Возвращает *this
```

<a id="sym-2004481"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 184 · function

```
bool webrtc::DereferencingVector::DereferencingIterator::operator ==(const DereferencingIterator & other) const
```

Результат определяет оператор == для левого операнда ptr_ и правого операнда other.ptr_.

AST · строки 184–186

```
185 Возвращает ptr_ == other.ptr_
```

<a id="sym-2004482"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 187 · function

```
bool webrtc::DereferencingVector::DereferencingIterator::operator !=(const DereferencingIterator & other) const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда other.ptr_.

AST · строки 187–189

```
188 Возвращает ptr_ != other.ptr_
```

<a id="sym-2004483"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 191 · function

```
DereferencingIterator & webrtc::DereferencingVector::DereferencingIterator::operator ++()
```

Границы Ctags · строки 191–194

```
192 Операция — ++ptr_
193 Возвращает *this
```

<a id="sym-2004484"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator --

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 195 · function

```
DereferencingIterator & webrtc::DereferencingVector::DereferencingIterator::operator --()
```

Границы Ctags · строки 195–198

```
196 Операция — --ptr_
197 Возвращает *this
```

<a id="sym-2004485"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 199 · function

```
DereferencingIterator webrtc::DereferencingVector::DereferencingIterator::operator ++(int)
```

AST · строки 199–203

```
200 Объявляет — DereferencingIterator iter_copy(ptr_);
201 Операция — ++ptr_
202 Возвращает iter_copy
```

<a id="sym-2004486"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator --

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 204 · function

```
DereferencingIterator webrtc::DereferencingVector::DereferencingIterator::operator --(int)
```

AST · строки 204–208

```
205 Объявляет — DereferencingIterator iter_copy(ptr_);
206 Операция — --ptr_
207 Возвращает iter_copy
```

<a id="sym-2004487"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 211 · function

```
std::enable_if_t<!_IsConst,reference> webrtc::DereferencingVector::DereferencingIterator::operator *()
```

AST · строки 211–213

```
212 Возвращает **ptr_
```

<a id="sym-2004488"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 216 · function

```
std::enable_if_t<_IsConst,reference> webrtc::DereferencingVector::DereferencingIterator::operator *() const
```

AST · строки 216–218

```
217 Возвращает **ptr_
```

<a id="sym-2004489"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 221 · function

```
std::enable_if_t<!_IsConst,pointer> webrtc::DereferencingVector::DereferencingIterator::operator ->()
```

AST · строки 221–223

```
222 Возвращает *ptr_
```

<a id="sym-2004490"></a>

## webrtc::DereferencingVector::DereferencingIterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 226 · function

```
std::enable_if_t<_IsConst,pointer> webrtc::DereferencingVector::DereferencingIterator::operator ->() const
```

AST · строки 226–228

```
227 Возвращает *ptr_
```

<a id="sym-2004491"></a>

## webrtc::DereferencingVector::begin

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 243 · function

```
iterator webrtc::DereferencingVector::begin()
```

AST · строки 243–243

```
243 Возвращает iterator(elems_.data())
```

<a id="sym-2004492"></a>

## webrtc::DereferencingVector::end

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 244 · function

```
iterator webrtc::DereferencingVector::end()
```

AST · строки 244–244

```
244 Возвращает iterator(elems_.data() + elems_.size())
```

<a id="sym-2004493"></a>

## webrtc::DereferencingVector::begin

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 246 · function

```
const_iterator webrtc::DereferencingVector::begin() const
```

AST · строки 246–246

```
246 Возвращает const_iterator(elems_.data())
```

<a id="sym-2004494"></a>

## webrtc::DereferencingVector::end

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 247 · function

```
const_iterator webrtc::DereferencingVector::end() const
```

AST · строки 247–249

```
248 Возвращает const_iterator(elems_.data() + elems_.size())
```

<a id="sym-2004495"></a>

## webrtc::DereferencingVector::rbegin

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 251 · function

```
reverse_iterator webrtc::DereferencingVector::rbegin()
```

AST · строки 251–251

```
251 Возвращает reverse_iterator(end())
```

<a id="sym-2004496"></a>

## webrtc::DereferencingVector::rend

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 252 · function

```
reverse_iterator webrtc::DereferencingVector::rend()
```

AST · строки 252–252

```
252 Возвращает reverse_iterator(begin())
```

<a id="sym-2004497"></a>

## webrtc::DereferencingVector::rbegin

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 254 · function

```
const_reverse_iterator webrtc::DereferencingVector::rbegin() const
```

AST · строки 254–256

```
255 Возвращает const_reverse_iterator(end())
```

<a id="sym-2004498"></a>

## webrtc::DereferencingVector::rend

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 257 · function

```
const_reverse_iterator webrtc::DereferencingVector::rend() const
```

AST · строки 257–259

```
258 Возвращает const_reverse_iterator(begin())
```

<a id="sym-2004499"></a>

## webrtc::DereferencingVector::size

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 261 · function

```
size_t webrtc::DereferencingVector::size() const
```

Возвращает результат elems_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает elems_.size()
```

<a id="sym-2004500"></a>

## webrtc::DereferencingVector::empty

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 263 · function

```
bool webrtc::DereferencingVector::empty() const
```

Возвращает результат elems_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает elems_.empty()
```

<a id="sym-2004501"></a>

## webrtc::DereferencingVector::operator []

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 265 · function

```
T & webrtc::DereferencingVector::operator [](size_t i)
```

Границы Ctags · строки 265–268

```
266 Вызывает RTC_DCHECK_LT(i, elems_.size())
267 Возвращает *elems_[i]
```

<a id="sym-2004502"></a>

## webrtc::DereferencingVector::operator []

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 270 · function

```
const T & webrtc::DereferencingVector::operator [](size_t i) const
```

Границы Ctags · строки 270–273

```
271 Вызывает RTC_DCHECK_LT(i, elems_.size())
272 Возвращает *elems_[i]
```

<a id="sym-2004503"></a>

## webrtc::DereferencingVector::push_back

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 275 · function

```
void webrtc::DereferencingVector::push_back(T * elem)
```

AST · строки 275–278

```
276 Вызывает RTC_DCHECK(elem != nullptr)
277 Вызывает elems_.push_back(elem)
```

<a id="sym-2004504"></a>

## webrtc::GetRuntimeDetectorState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 285 · prototype

```
BandwidthUsage webrtc::GetRuntimeDetectorState(rtclog2::DelayBasedBweUpdates::DetectorState detector_state)
```

Комментарий исходника

```
Conversion functions for version 2 of the wire format.
```

<a id="sym-2004505"></a>

## webrtc::GetRuntimeProbeFailureReason

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 288 · prototype

```
ProbeFailureReason webrtc::GetRuntimeProbeFailureReason(rtclog2::BweProbeResultFailure::FailureReason failure)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004506"></a>

## webrtc::GetRuntimeDtlsTransportState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 291 · prototype

```
DtlsTransportState webrtc::GetRuntimeDtlsTransportState(rtclog2::DtlsTransportStateEvent::DtlsTransportState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004507"></a>

## webrtc::GetRuntimeIceCandidatePairConfigType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 294 · prototype

```
IceCandidatePairConfigType webrtc::GetRuntimeIceCandidatePairConfigType(rtclog2::IceCandidatePairConfig::IceCandidatePairConfigType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004508"></a>

## webrtc::GetRuntimeIceCandidateType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 297 · prototype

```
IceCandidateType webrtc::GetRuntimeIceCandidateType(rtclog2::IceCandidatePairConfig::IceCandidateType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004509"></a>

## webrtc::GetRuntimeIceCandidatePairProtocol

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 300 · prototype

```
IceCandidatePairProtocol webrtc::GetRuntimeIceCandidatePairProtocol(rtclog2::IceCandidatePairConfig::Protocol protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004510"></a>

## webrtc::GetRuntimeIceCandidatePairAddressFamily

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 303 · prototype

```
IceCandidatePairAddressFamily webrtc::GetRuntimeIceCandidatePairAddressFamily(rtclog2::IceCandidatePairConfig::AddressFamily address_family)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004511"></a>

## webrtc::GetRuntimeIceCandidateNetworkType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 306 · prototype

```
IceCandidateNetworkType webrtc::GetRuntimeIceCandidateNetworkType(rtclog2::IceCandidatePairConfig::NetworkType network_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004512"></a>

## webrtc::GetRuntimeIceCandidatePairEventType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 309 · prototype

```
IceCandidatePairEventType webrtc::GetRuntimeIceCandidatePairEventType(rtclog2::IceCandidatePairEvent::IceCandidatePairEventType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004513"></a>

## webrtc::GetRuntimeRtpHeaderExtensionConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 312 · prototype

```
std::vector<RtpExtension> webrtc::GetRuntimeRtpHeaderExtensionConfig(const rtclog2::RtpHeaderExtensionConfig & proto_header_extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004514"></a>

## webrtc::ParsedRtcEventLog::LoggedRtpStreamIncoming::LoggedRtpStreamIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 330 · prototype

```
webrtc::ParsedRtcEventLog::LoggedRtpStreamIncoming::LoggedRtpStreamIncoming()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004515"></a>

## webrtc::ParsedRtcEventLog::LoggedRtpStreamIncoming::LoggedRtpStreamIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 331 · prototype

```
webrtc::ParsedRtcEventLog::LoggedRtpStreamIncoming::LoggedRtpStreamIncoming(const LoggedRtpStreamIncoming &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004516"></a>

## webrtc::ParsedRtcEventLog::LoggedRtpStreamIncoming::~LoggedRtpStreamIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 332 · prototype

```
webrtc::ParsedRtcEventLog::LoggedRtpStreamIncoming::~LoggedRtpStreamIncoming()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004517"></a>

## webrtc::ParsedRtcEventLog::LoggedRtpStreamOutgoing::LoggedRtpStreamOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 338 · prototype

```
webrtc::ParsedRtcEventLog::LoggedRtpStreamOutgoing::LoggedRtpStreamOutgoing()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004518"></a>

## webrtc::ParsedRtcEventLog::LoggedRtpStreamOutgoing::LoggedRtpStreamOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 339 · prototype

```
webrtc::ParsedRtcEventLog::LoggedRtpStreamOutgoing::LoggedRtpStreamOutgoing(const LoggedRtpStreamOutgoing &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004519"></a>

## webrtc::ParsedRtcEventLog::LoggedRtpStreamOutgoing::~LoggedRtpStreamOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 340 · prototype

```
webrtc::ParsedRtcEventLog::LoggedRtpStreamOutgoing::~LoggedRtpStreamOutgoing()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004520"></a>

## webrtc::ParsedRtcEventLog::LoggedRtpStreamView::LoggedRtpStreamView

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 346 · prototype

```
webrtc::ParsedRtcEventLog::LoggedRtpStreamView::LoggedRtpStreamView(uint32_t ssrc,const std::vector<LoggedRtpPacketIncoming> & packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004521"></a>

## webrtc::ParsedRtcEventLog::LoggedRtpStreamView::LoggedRtpStreamView

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 348 · prototype

```
webrtc::ParsedRtcEventLog::LoggedRtpStreamView::LoggedRtpStreamView(uint32_t ssrc,const std::vector<LoggedRtpPacketOutgoing> & packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004522"></a>

## webrtc::ParsedRtcEventLog::LoggedRtpStreamView::LoggedRtpStreamView

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 350 · prototype

```
webrtc::ParsedRtcEventLog::LoggedRtpStreamView::LoggedRtpStreamView(const LoggedRtpStreamView &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004523"></a>

## webrtc::ParsedRtcEventLog::LogSegment::LogSegment

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 357 · function

```
webrtc::ParsedRtcEventLog::LogSegment::LogSegment(int64_t start_time_us,int64_t stop_time_us)
```

AST · строки 357–358

```
358 Инициализирует — : start_time_us_(start_time_us), stop_time_us_(stop_time_us)
358 Пустое тело функции.
```

<a id="sym-2004524"></a>

## webrtc::ParsedRtcEventLog::LogSegment::start_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 359 · function

```
int64_t webrtc::ParsedRtcEventLog::LogSegment::start_time_ms() const
```

AST · строки 359–359

```
359 Возвращает start_time_us_ / 1000
```

<a id="sym-2004525"></a>

## webrtc::ParsedRtcEventLog::LogSegment::start_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 360 · function

```
int64_t webrtc::ParsedRtcEventLog::LogSegment::start_time_us() const
```

AST · строки 360–360

```
360 Возвращает start_time_us_
```

<a id="sym-2004526"></a>

## webrtc::ParsedRtcEventLog::LogSegment::stop_time_ms

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 361 · function

```
int64_t webrtc::ParsedRtcEventLog::LogSegment::stop_time_ms() const
```

AST · строки 361–361

```
361 Возвращает stop_time_us_ / 1000
```

<a id="sym-2004527"></a>

## webrtc::ParsedRtcEventLog::LogSegment::stop_time_us

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 362 · function

```
int64_t webrtc::ParsedRtcEventLog::LogSegment::stop_time_us() const
```

AST · строки 362–362

```
362 Возвращает stop_time_us_
```

<a id="sym-2004528"></a>

## webrtc::ParsedRtcEventLog::GetDefaultHeaderExtensionMap

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 369 · prototype

```
webrtc::RtpHeaderExtensionMap webrtc::ParsedRtcEventLog::GetDefaultHeaderExtensionMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004529"></a>

## webrtc::ParsedRtcEventLog::ParsedRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 371 · prototype

```
webrtc::ParsedRtcEventLog::ParsedRtcEventLog(UnconfiguredHeaderExtensions parse_unconfigured_header_extensions=UnconfiguredHeaderExtensions::kDontParse,bool allow_incomplete_log=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004530"></a>

## webrtc::ParsedRtcEventLog::~ParsedRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 376 · prototype

```
webrtc::ParsedRtcEventLog::~ParsedRtcEventLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004531"></a>

## webrtc::ParsedRtcEventLog::Clear

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 380 · prototype

```
void webrtc::ParsedRtcEventLog::Clear()
```

Комментарий исходника

```
Clears previously parsed events and resets the ParsedRtcEventLogNew to an
empty state.
```

<a id="sym-2004532"></a>

## webrtc::ParsedRtcEventLog::ParseFile

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 383 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::ParseFile(absl::string_view file_name)
```

Комментарий исходника

```
Reads an RtcEventLog file and returns success if parsing was successful.
```

<a id="sym-2004533"></a>

## webrtc::ParsedRtcEventLog::ParseString

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 386 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::ParseString(absl::string_view s)
```

Комментарий исходника

```
Reads an RtcEventLog from a string and returns success if successful.
```

<a id="sym-2004534"></a>

## webrtc::ParsedRtcEventLog::ParseStream

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 389 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::ParseStream(absl::string_view s)
```

Комментарий исходника

```
Reads an RtcEventLog from an string and returns success if successful.
```

<a id="sym-2004535"></a>

## webrtc::ParsedRtcEventLog::GetMediaType

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 391 · prototype

```
MediaType webrtc::ParsedRtcEventLog::GetMediaType(uint32_t ssrc,PacketDirection direction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004536"></a>

## webrtc::ParsedRtcEventLog::incoming_rtx_ssrcs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 394 · function

```
const std::set<uint32_t> & webrtc::ParsedRtcEventLog::incoming_rtx_ssrcs() const
```

Границы Ctags · строки 394–396

```
395 Возвращает incoming_rtx_ssrcs_
```

<a id="sym-2004537"></a>

## webrtc::ParsedRtcEventLog::incoming_video_ssrcs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 398 · function

```
const std::set<uint32_t> & webrtc::ParsedRtcEventLog::incoming_video_ssrcs() const
```

Границы Ctags · строки 398–400

```
399 Возвращает incoming_video_ssrcs_
```

<a id="sym-2004538"></a>

## webrtc::ParsedRtcEventLog::incoming_audio_ssrcs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 402 · function

```
const std::set<uint32_t> & webrtc::ParsedRtcEventLog::incoming_audio_ssrcs() const
```

Границы Ctags · строки 402–404

```
403 Возвращает incoming_audio_ssrcs_
```

<a id="sym-2004539"></a>

## webrtc::ParsedRtcEventLog::outgoing_rtx_ssrcs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 406 · function

```
const std::set<uint32_t> & webrtc::ParsedRtcEventLog::outgoing_rtx_ssrcs() const
```

Границы Ctags · строки 406–408

```
407 Возвращает outgoing_rtx_ssrcs_
```

<a id="sym-2004540"></a>

## webrtc::ParsedRtcEventLog::outgoing_video_ssrcs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 410 · function

```
const std::set<uint32_t> & webrtc::ParsedRtcEventLog::outgoing_video_ssrcs() const
```

Границы Ctags · строки 410–412

```
411 Возвращает outgoing_video_ssrcs_
```

<a id="sym-2004541"></a>

## webrtc::ParsedRtcEventLog::outgoing_audio_ssrcs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 414 · function

```
const std::set<uint32_t> & webrtc::ParsedRtcEventLog::outgoing_audio_ssrcs() const
```

Границы Ctags · строки 414–416

```
415 Возвращает outgoing_audio_ssrcs_
```

<a id="sym-2004542"></a>

## webrtc::ParsedRtcEventLog::audio_recv_configs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 419 · function

```
const std::vector<LoggedAudioRecvConfig> & webrtc::ParsedRtcEventLog::audio_recv_configs() const
```

Границы Ctags · строки 419–421

```
420 Возвращает audio_recv_configs_
```

<a id="sym-2004543"></a>

## webrtc::ParsedRtcEventLog::audio_send_configs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 423 · function

```
const std::vector<LoggedAudioSendConfig> & webrtc::ParsedRtcEventLog::audio_send_configs() const
```

Границы Ctags · строки 423–425

```
424 Возвращает audio_send_configs_
```

<a id="sym-2004544"></a>

## webrtc::ParsedRtcEventLog::video_recv_configs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 427 · function

```
const std::vector<LoggedVideoRecvConfig> & webrtc::ParsedRtcEventLog::video_recv_configs() const
```

Границы Ctags · строки 427–429

```
428 Возвращает video_recv_configs_
```

<a id="sym-2004545"></a>

## webrtc::ParsedRtcEventLog::video_send_configs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 431 · function

```
const std::vector<LoggedVideoSendConfig> & webrtc::ParsedRtcEventLog::video_send_configs() const
```

Границы Ctags · строки 431–433

```
432 Возвращает video_send_configs_
```

<a id="sym-2004546"></a>

## webrtc::ParsedRtcEventLog::start_log_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 436 · function

```
const std::vector<LoggedStartEvent> & webrtc::ParsedRtcEventLog::start_log_events() const
```

Границы Ctags · строки 436–438

```
437 Возвращает start_log_events_
```

<a id="sym-2004547"></a>

## webrtc::ParsedRtcEventLog::stop_log_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 440 · function

```
const std::vector<LoggedStopEvent> & webrtc::ParsedRtcEventLog::stop_log_events() const
```

Границы Ctags · строки 440–442

```
441 Возвращает stop_log_events_
```

<a id="sym-2004548"></a>

## webrtc::ParsedRtcEventLog::alr_state_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 444 · function

```
const std::vector<LoggedAlrStateEvent> & webrtc::ParsedRtcEventLog::alr_state_events() const
```

Границы Ctags · строки 444–446

```
445 Возвращает alr_state_events_
```

<a id="sym-2004549"></a>

## webrtc::ParsedRtcEventLog::audio_playout_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 450 · function

```
const std::map<uint32_t,std::vector<LoggedAudioPlayoutEvent>> & webrtc::ParsedRtcEventLog::audio_playout_events() const
```

AST · строки 450–452

```
451 Возвращает audio_playout_events_
```

<a id="sym-2004550"></a>

## webrtc::ParsedRtcEventLog::audio_network_adaptation_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 455 · function

```
const std::vector<LoggedAudioNetworkAdaptationEvent> & webrtc::ParsedRtcEventLog::audio_network_adaptation_events() const
```

AST · строки 455–457

```
456 Возвращает audio_network_adaptation_events_
```

<a id="sym-2004551"></a>

## webrtc::ParsedRtcEventLog::bwe_probe_cluster_created_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 461 · function

```
const std::vector<LoggedBweProbeClusterCreatedEvent> & webrtc::ParsedRtcEventLog::bwe_probe_cluster_created_events() const
```

AST · строки 461–463

```
462 Возвращает bwe_probe_cluster_created_events_
```

<a id="sym-2004552"></a>

## webrtc::ParsedRtcEventLog::bwe_probe_failure_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 465 · function

```
const std::vector<LoggedBweProbeFailureEvent> & webrtc::ParsedRtcEventLog::bwe_probe_failure_events() const
```

Границы Ctags · строки 465–468

```
467 Возвращает bwe_probe_failure_events_
```

<a id="sym-2004553"></a>

## webrtc::ParsedRtcEventLog::bwe_probe_success_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 470 · function

```
const std::vector<LoggedBweProbeSuccessEvent> & webrtc::ParsedRtcEventLog::bwe_probe_success_events() const
```

Границы Ctags · строки 470–473

```
472 Возвращает bwe_probe_success_events_
```

<a id="sym-2004554"></a>

## webrtc::ParsedRtcEventLog::bwe_delay_updates

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 475 · function

```
const std::vector<LoggedBweDelayBasedUpdate> & webrtc::ParsedRtcEventLog::bwe_delay_updates() const
```

Границы Ctags · строки 475–477

```
476 Возвращает bwe_delay_updates_
```

<a id="sym-2004555"></a>

## webrtc::ParsedRtcEventLog::bwe_loss_updates

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 479 · function

```
const std::vector<LoggedBweLossBasedUpdate> & webrtc::ParsedRtcEventLog::bwe_loss_updates() const
```

Границы Ctags · строки 479–481

```
480 Возвращает bwe_loss_updates_
```

<a id="sym-2004556"></a>

## webrtc::ParsedRtcEventLog::dtls_transport_states

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 484 · function

```
const std::vector<LoggedDtlsTransportState> & webrtc::ParsedRtcEventLog::dtls_transport_states() const
```

Границы Ctags · строки 484–486

```
485 Возвращает dtls_transport_states_
```

<a id="sym-2004557"></a>

## webrtc::ParsedRtcEventLog::dtls_writable_states

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 488 · function

```
const std::vector<LoggedDtlsWritableState> & webrtc::ParsedRtcEventLog::dtls_writable_states() const
```

Границы Ctags · строки 488–490

```
489 Возвращает dtls_writable_states_
```

<a id="sym-2004558"></a>

## webrtc::ParsedRtcEventLog::ice_candidate_pair_configs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 493 · function

```
const std::vector<LoggedIceCandidatePairConfig> & webrtc::ParsedRtcEventLog::ice_candidate_pair_configs() const
```

Границы Ctags · строки 493–496

```
495 Возвращает ice_candidate_pair_configs_
```

<a id="sym-2004559"></a>

## webrtc::ParsedRtcEventLog::ice_candidate_pair_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 498 · function

```
const std::vector<LoggedIceCandidatePairEvent> & webrtc::ParsedRtcEventLog::ice_candidate_pair_events() const
```

Границы Ctags · строки 498–501

```
500 Возвращает ice_candidate_pair_events_
```

<a id="sym-2004560"></a>

## webrtc::ParsedRtcEventLog::route_change_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 503 · function

```
const std::vector<LoggedRouteChangeEvent> & webrtc::ParsedRtcEventLog::route_change_events() const
```

Границы Ctags · строки 503–505

```
504 Возвращает route_change_events_
```

<a id="sym-2004561"></a>

## webrtc::ParsedRtcEventLog::remote_estimate_events

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 507 · function

```
const std::vector<LoggedRemoteEstimateEvent> & webrtc::ParsedRtcEventLog::remote_estimate_events() const
```

Границы Ctags · строки 507–509

```
508 Возвращает remote_estimate_events_
```

<a id="sym-2004562"></a>

## webrtc::ParsedRtcEventLog::incoming_rtp_packets_by_ssrc

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 512 · function

```
const std::vector<LoggedRtpStreamIncoming> & webrtc::ParsedRtcEventLog::incoming_rtp_packets_by_ssrc() const
```

Границы Ctags · строки 512–515

```
514 Возвращает incoming_rtp_packets_by_ssrc_
```

<a id="sym-2004563"></a>

## webrtc::ParsedRtcEventLog::outgoing_rtp_packets_by_ssrc

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 517 · function

```
const std::vector<LoggedRtpStreamOutgoing> & webrtc::ParsedRtcEventLog::outgoing_rtp_packets_by_ssrc() const
```

Границы Ctags · строки 517–520

```
519 Возвращает outgoing_rtp_packets_by_ssrc_
```

<a id="sym-2004564"></a>

## webrtc::ParsedRtcEventLog::rtp_packets_by_ssrc

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 522 · function

```
const std::vector<LoggedRtpStreamView> & webrtc::ParsedRtcEventLog::rtp_packets_by_ssrc(PacketDirection direction) const
```

Границы Ctags · строки 522–528

```
524 Если (direction == kIncomingPacket)
525   Возвращает incoming_rtp_packet_views_by_ssrc_
526 Иначе
527   Возвращает outgoing_rtp_packet_views_by_ssrc_
```

<a id="sym-2004565"></a>

## webrtc::ParsedRtcEventLog::incoming_rtcp_packets

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 531 · function

```
const std::vector<LoggedRtcpPacketIncoming> & webrtc::ParsedRtcEventLog::incoming_rtcp_packets() const
```

Границы Ctags · строки 531–533

```
532 Возвращает incoming_rtcp_packets_
```

<a id="sym-2004566"></a>

## webrtc::ParsedRtcEventLog::outgoing_rtcp_packets

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 535 · function

```
const std::vector<LoggedRtcpPacketOutgoing> & webrtc::ParsedRtcEventLog::outgoing_rtcp_packets() const
```

Границы Ctags · строки 535–537

```
536 Возвращает outgoing_rtcp_packets_
```

<a id="sym-2004567"></a>

## webrtc::ParsedRtcEventLog::receiver_reports

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 539 · function

```
const std::vector<LoggedRtcpPacketReceiverReport> & webrtc::ParsedRtcEventLog::receiver_reports(PacketDirection direction) const
```

Границы Ctags · строки 539–546

```
541 Если (direction == kIncomingPacket)
542   Возвращает incoming_rr_
543 Иначе
544   Возвращает outgoing_rr_
```

<a id="sym-2004568"></a>

## webrtc::ParsedRtcEventLog::sender_reports

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 548 · function

```
const std::vector<LoggedRtcpPacketSenderReport> & webrtc::ParsedRtcEventLog::sender_reports(PacketDirection direction) const
```

Границы Ctags · строки 548–555

```
550 Если (direction == kIncomingPacket)
551   Возвращает incoming_sr_
552 Иначе
553   Возвращает outgoing_sr_
```

<a id="sym-2004569"></a>

## webrtc::ParsedRtcEventLog::extended_reports

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 557 · function

```
const std::vector<LoggedRtcpPacketExtendedReports> & webrtc::ParsedRtcEventLog::extended_reports(PacketDirection direction) const
```

Границы Ctags · строки 557–564

```
559 Если (direction == kIncomingPacket)
560   Возвращает incoming_xr_
561 Иначе
562   Возвращает outgoing_xr_
```

<a id="sym-2004570"></a>

## webrtc::ParsedRtcEventLog::nacks

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 566 · function

```
const std::vector<LoggedRtcpPacketNack> & webrtc::ParsedRtcEventLog::nacks(PacketDirection direction) const
```

Границы Ctags · строки 566–573

```
568 Если (direction == kIncomingPacket)
569   Возвращает incoming_nack_
570 Иначе
571   Возвращает outgoing_nack_
```

<a id="sym-2004571"></a>

## webrtc::ParsedRtcEventLog::rembs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 575 · function

```
const std::vector<LoggedRtcpPacketRemb> & webrtc::ParsedRtcEventLog::rembs(PacketDirection direction) const
```

Границы Ctags · строки 575–582

```
577 Если (direction == kIncomingPacket)
578   Возвращает incoming_remb_
579 Иначе
580   Возвращает outgoing_remb_
```

<a id="sym-2004572"></a>

## webrtc::ParsedRtcEventLog::firs

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 584 · function

```
const std::vector<LoggedRtcpPacketFir> & webrtc::ParsedRtcEventLog::firs(PacketDirection direction) const
```

Границы Ctags · строки 584–591

```
586 Если (direction == kIncomingPacket)
587   Возвращает incoming_fir_
588 Иначе
589   Возвращает outgoing_fir_
```

<a id="sym-2004573"></a>

## webrtc::ParsedRtcEventLog::plis

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 593 · function

```
const std::vector<LoggedRtcpPacketPli> & webrtc::ParsedRtcEventLog::plis(PacketDirection direction) const
```

Границы Ctags · строки 593–600

```
595 Если (direction == kIncomingPacket)
596   Возвращает incoming_pli_
597 Иначе
598   Возвращает outgoing_pli_
```

<a id="sym-2004574"></a>

## webrtc::ParsedRtcEventLog::byes

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 602 · function

```
const std::vector<LoggedRtcpPacketBye> & webrtc::ParsedRtcEventLog::byes(PacketDirection direction) const
```

Границы Ctags · строки 602–609

```
604 Если (direction == kIncomingPacket)
605   Возвращает incoming_bye_
606 Иначе
607   Возвращает outgoing_bye_
```

<a id="sym-2004575"></a>

## webrtc::ParsedRtcEventLog::transport_feedbacks

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 611 · function

```
const std::vector<LoggedRtcpPacketTransportFeedback> & webrtc::ParsedRtcEventLog::transport_feedbacks(PacketDirection direction) const
```

Границы Ctags · строки 611–618

```
613 Если (direction == kIncomingPacket)
614   Возвращает incoming_transport_feedback_
615 Иначе
616   Возвращает outgoing_transport_feedback_
```

<a id="sym-2004576"></a>

## webrtc::ParsedRtcEventLog::loss_notifications

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 620 · function

```
const std::vector<LoggedRtcpPacketLossNotification> & webrtc::ParsedRtcEventLog::loss_notifications(PacketDirection direction)
```

Границы Ctags · строки 620–627

```
622 Если (direction == kIncomingPacket)
623   Возвращает incoming_loss_notification_
624 Иначе
625   Возвращает outgoing_loss_notification_
```

<a id="sym-2004577"></a>

## webrtc::ParsedRtcEventLog::generic_packets_received

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 629 · function

```
const std::vector<LoggedGenericPacketReceived> & webrtc::ParsedRtcEventLog::generic_packets_received() const
```

Границы Ctags · строки 629–632

```
631 Возвращает generic_packets_received_
```

<a id="sym-2004578"></a>

## webrtc::ParsedRtcEventLog::generic_packets_sent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 633 · function

```
const std::vector<LoggedGenericPacketSent> & webrtc::ParsedRtcEventLog::generic_packets_sent() const
```

Границы Ctags · строки 633–635

```
634 Возвращает generic_packets_sent_
```

<a id="sym-2004579"></a>

## webrtc::ParsedRtcEventLog::generic_acks_received

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 637 · function

```
const std::vector<LoggedGenericAckReceived> & webrtc::ParsedRtcEventLog::generic_acks_received() const
```

Границы Ctags · строки 637–639

```
638 Возвращает generic_acks_received_
```

<a id="sym-2004580"></a>

## webrtc::ParsedRtcEventLog::decoded_frames

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 642 · function

```
const std::map<uint32_t,std::vector<LoggedFrameDecoded>> & webrtc::ParsedRtcEventLog::decoded_frames() const
```

Границы Ctags · строки 642–645

```
644 Возвращает decoded_frames_
```

<a id="sym-2004581"></a>

## webrtc::ParsedRtcEventLog::first_timestamp

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 647 · function

```
Timestamp webrtc::ParsedRtcEventLog::first_timestamp() const
```

AST · строки 647–647

```
647 Возвращает first_timestamp_
```

<a id="sym-2004582"></a>

## webrtc::ParsedRtcEventLog::last_timestamp

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 648 · function

```
Timestamp webrtc::ParsedRtcEventLog::last_timestamp() const
```

AST · строки 648–648

```
648 Возвращает last_timestamp_
```

<a id="sym-2004583"></a>

## webrtc::ParsedRtcEventLog::first_log_segment

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 650 · function

```
const LogSegment & webrtc::ParsedRtcEventLog::first_log_segment() const
```

Границы Ctags · строки 650–650

```
650 Возвращает first_log_segment_
```

<a id="sym-2004584"></a>

## webrtc::ParsedRtcEventLog::GetPacketInfos

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 652 · prototype

```
std::vector<LoggedPacketInfo> webrtc::ParsedRtcEventLog::GetPacketInfos(PacketDirection direction) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 654](symbols-2005.md#sym-2004585) · [строка 657](symbols-2005.md#sym-2004586)

<a id="sym-2004585"></a>

## webrtc::ParsedRtcEventLog::GetIncomingPacketInfos

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 653 · function

```
std::vector<LoggedPacketInfo> webrtc::ParsedRtcEventLog::GetIncomingPacketInfos() const
```

Возвращает результат GetPacketInfos с аргументами kIncomingPacket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–655

```
654 Возвращает GetPacketInfos(kIncomingPacket)
```

<a id="sym-2004586"></a>

## webrtc::ParsedRtcEventLog::GetOutgoingPacketInfos

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 656 · function

```
std::vector<LoggedPacketInfo> webrtc::ParsedRtcEventLog::GetOutgoingPacketInfos() const
```

Возвращает результат GetPacketInfos с аргументами kOutgoingPacket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–658

```
657 Возвращает GetPacketInfos(kOutgoingPacket)
```

<a id="sym-2004587"></a>

## webrtc::ParsedRtcEventLog::GetIceCandidates

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 659 · prototype

```
std::vector<LoggedIceCandidatePairConfig> webrtc::ParsedRtcEventLog::GetIceCandidates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004588"></a>

## webrtc::ParsedRtcEventLog::GetIceEvents

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 660 · prototype

```
std::vector<LoggedIceEvent> webrtc::ParsedRtcEventLog::GetIceEvents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004589"></a>

## webrtc::ParsedRtcEventLog::GetRouteChanges

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 662 · prototype

```
std::vector<InferredRouteChangeEvent> webrtc::ParsedRtcEventLog::GetRouteChanges() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004590"></a>

## webrtc::ParsedRtcEventLog::ParseStreamInternal

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 665 · prototype

```
ABSL_MUST_USE_RESULT ParseStatus webrtc::ParsedRtcEventLog::ParseStreamInternal(absl::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004591"></a>

## webrtc::ParsedRtcEventLog::ParseStreamInternalV3

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 666 · prototype

```
ABSL_MUST_USE_RESULT ParseStatus webrtc::ParsedRtcEventLog::ParseStreamInternalV3(absl::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004592"></a>

## webrtc::ParsedRtcEventLog::StoreParsedLegacyEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 669 · prototype

```
ABSL_MUST_USE_RESULT ParseStatus webrtc::ParsedRtcEventLog::StoreParsedLegacyEvent(const rtclog::Event & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004593"></a>

## webrtc::ParsedRtcEventLog::StoreFirstAndLastTimestamp

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 672 · prototype

```
void webrtc::ParsedRtcEventLog::StoreFirstAndLastTimestamp(const std::vector<T> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004594"></a>

## webrtc::ParsedRtcEventLog::GetRtpHeaderExtensionMap

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 678 · prototype

```
const RtpHeaderExtensionMap * webrtc::ParsedRtcEventLog::GetRtpHeaderExtensionMap(bool incoming,uint32_t ssrc)
```

Комментарий исходника

```
Returns: a pointer to a header extensions map acquired from parsing
corresponding Audio/Video Sender/Receiver config events.
Warning: if the same SSRC is reused by both video and audio streams during
call, extensions maps may be incorrect (the last one would be returned).
```

<a id="sym-2004595"></a>

## webrtc::ParsedRtcEventLog::GetRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 685 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::GetRtcpPacket(const rtclog::Event & event,PacketDirection * incoming,std::vector<uint8_t> * packet) const
```

Комментарий исходника

```
Reads packet, direction and packet length from the RTCP event at `index`,
and stores the values in the corresponding output parameters.
Each output parameter can be set to nullptr if that value isn't needed.
NB: The packet must have space for at least IP_PACKET_SIZE bytes.
```

<a id="sym-2004596"></a>

## webrtc::ParsedRtcEventLog::GetVideoReceiveConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 689 · prototype

```
ParseStatusOr<rtclog::StreamConfig> webrtc::ParsedRtcEventLog::GetVideoReceiveConfig(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004597"></a>

## webrtc::ParsedRtcEventLog::GetVideoSendConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 691 · prototype

```
ParseStatusOr<rtclog::StreamConfig> webrtc::ParsedRtcEventLog::GetVideoSendConfig(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004598"></a>

## webrtc::ParsedRtcEventLog::GetAudioReceiveConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 693 · prototype

```
ParseStatusOr<rtclog::StreamConfig> webrtc::ParsedRtcEventLog::GetAudioReceiveConfig(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004599"></a>

## webrtc::ParsedRtcEventLog::GetAudioSendConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 695 · prototype

```
ParseStatusOr<rtclog::StreamConfig> webrtc::ParsedRtcEventLog::GetAudioSendConfig(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004600"></a>

## webrtc::ParsedRtcEventLog::GetAudioPlayout

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 698 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedAudioPlayoutEvent> webrtc::ParsedRtcEventLog::GetAudioPlayout(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004601"></a>

## webrtc::ParsedRtcEventLog::GetLossBasedBweUpdate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 702 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedBweLossBasedUpdate> webrtc::ParsedRtcEventLog::GetLossBasedBweUpdate(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004602"></a>

## webrtc::ParsedRtcEventLog::GetDelayBasedBweUpdate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 705 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedBweDelayBasedUpdate> webrtc::ParsedRtcEventLog::GetDelayBasedBweUpdate(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004603"></a>

## webrtc::ParsedRtcEventLog::GetAudioNetworkAdaptation

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 708 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedAudioNetworkAdaptationEvent> webrtc::ParsedRtcEventLog::GetAudioNetworkAdaptation(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004604"></a>

## webrtc::ParsedRtcEventLog::GetBweProbeClusterCreated

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 711 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedBweProbeClusterCreatedEvent> webrtc::ParsedRtcEventLog::GetBweProbeClusterCreated(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004605"></a>

## webrtc::ParsedRtcEventLog::GetBweProbeFailure

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 714 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedBweProbeFailureEvent> webrtc::ParsedRtcEventLog::GetBweProbeFailure(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004606"></a>

## webrtc::ParsedRtcEventLog::GetBweProbeSuccess

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 717 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedBweProbeSuccessEvent> webrtc::ParsedRtcEventLog::GetBweProbeSuccess(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004607"></a>

## webrtc::ParsedRtcEventLog::GetAlrState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 719 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedAlrStateEvent> webrtc::ParsedRtcEventLog::GetAlrState(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004608"></a>

## webrtc::ParsedRtcEventLog::GetIceCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 723 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedIceCandidatePairConfig> webrtc::ParsedRtcEventLog::GetIceCandidatePairConfig(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004609"></a>

## webrtc::ParsedRtcEventLog::GetIceCandidatePairEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 726 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedIceCandidatePairEvent> webrtc::ParsedRtcEventLog::GetIceCandidatePairEvent(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004610"></a>

## webrtc::ParsedRtcEventLog::GetRemoteEstimateEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 729 · prototype

```
ParsedRtcEventLog::ParseStatusOr<LoggedRemoteEstimateEvent> webrtc::ParsedRtcEventLog::GetRemoteEstimateEvent(const rtclog::Event & event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004611"></a>

## webrtc::ParsedRtcEventLog::StoreAlrStateEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 732 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreAlrStateEvent(const rtclog2::AlrState & proto)
```

Комментарий исходника

```
Parsing functions for new format.
```

<a id="sym-2004612"></a>

## webrtc::ParsedRtcEventLog::StoreAudioNetworkAdaptationEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 733 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreAudioNetworkAdaptationEvent(const rtclog2::AudioNetworkAdaptations & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004613"></a>

## webrtc::ParsedRtcEventLog::StoreAudioPlayoutEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 735 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreAudioPlayoutEvent(const rtclog2::AudioPlayoutEvents & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004614"></a>

## webrtc::ParsedRtcEventLog::StoreAudioRecvConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 736 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreAudioRecvConfig(const rtclog2::AudioRecvStreamConfig & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004615"></a>

## webrtc::ParsedRtcEventLog::StoreAudioSendConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 737 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreAudioSendConfig(const rtclog2::AudioSendStreamConfig & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004616"></a>

## webrtc::ParsedRtcEventLog::StoreBweDelayBasedUpdate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 738 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreBweDelayBasedUpdate(const rtclog2::DelayBasedBweUpdates & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004617"></a>

## webrtc::ParsedRtcEventLog::StoreBweLossBasedUpdate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 740 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreBweLossBasedUpdate(const rtclog2::LossBasedBweUpdates & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004618"></a>

## webrtc::ParsedRtcEventLog::StoreBweProbeClusterCreated

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 742 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreBweProbeClusterCreated(const rtclog2::BweProbeCluster & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004619"></a>

## webrtc::ParsedRtcEventLog::StoreBweProbeFailureEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 744 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreBweProbeFailureEvent(const rtclog2::BweProbeResultFailure & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004620"></a>

## webrtc::ParsedRtcEventLog::StoreBweProbeSuccessEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 746 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreBweProbeSuccessEvent(const rtclog2::BweProbeResultSuccess & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004621"></a>

## webrtc::ParsedRtcEventLog::StoreDtlsTransportState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 748 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreDtlsTransportState(const rtclog2::DtlsTransportStateEvent & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004622"></a>

## webrtc::ParsedRtcEventLog::StoreDtlsWritableState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 750 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreDtlsWritableState(const rtclog2::DtlsWritableState & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004623"></a>

## webrtc::ParsedRtcEventLog::StoreFrameDecodedEvents

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 751 · prototype

```
ParsedRtcEventLog::ParseStatus webrtc::ParsedRtcEventLog::StoreFrameDecodedEvents(const rtclog2::FrameDecodedEvents & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004624"></a>

## webrtc::ParsedRtcEventLog::StoreGenericAckReceivedEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 753 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreGenericAckReceivedEvent(const rtclog2::GenericAckReceived & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004625"></a>

## webrtc::ParsedRtcEventLog::StoreGenericPacketReceivedEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 755 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreGenericPacketReceivedEvent(const rtclog2::GenericPacketReceived & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004626"></a>

## webrtc::ParsedRtcEventLog::StoreGenericPacketSentEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 757 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreGenericPacketSentEvent(const rtclog2::GenericPacketSent & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004627"></a>

## webrtc::ParsedRtcEventLog::StoreIceCandidateEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 759 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreIceCandidateEvent(const rtclog2::IceCandidatePairEvent & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004628"></a>

## webrtc::ParsedRtcEventLog::StoreIceCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 761 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreIceCandidatePairConfig(const rtclog2::IceCandidatePairConfig & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004629"></a>

## webrtc::ParsedRtcEventLog::StoreIncomingRtcpPackets

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 763 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreIncomingRtcpPackets(const rtclog2::IncomingRtcpPackets & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004630"></a>

## webrtc::ParsedRtcEventLog::StoreIncomingRtpPackets

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 765 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreIncomingRtpPackets(const rtclog2::IncomingRtpPackets & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004631"></a>

## webrtc::ParsedRtcEventLog::StoreOutgoingRtcpPackets

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 766 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreOutgoingRtcpPackets(const rtclog2::OutgoingRtcpPackets & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004632"></a>

## webrtc::ParsedRtcEventLog::StoreOutgoingRtpPackets

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 768 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreOutgoingRtpPackets(const rtclog2::OutgoingRtpPackets & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004633"></a>

## webrtc::ParsedRtcEventLog::StoreParsedNewFormatEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 769 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreParsedNewFormatEvent(const rtclog2::EventStream & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004634"></a>

## webrtc::ParsedRtcEventLog::StoreRouteChangeEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 770 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreRouteChangeEvent(const rtclog2::RouteChange & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004635"></a>

## webrtc::ParsedRtcEventLog::StoreRemoteEstimateEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 771 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreRemoteEstimateEvent(const rtclog2::RemoteEstimates & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004636"></a>

## webrtc::ParsedRtcEventLog::StoreStartEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 772 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreStartEvent(const rtclog2::BeginLogEvent & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004637"></a>

## webrtc::ParsedRtcEventLog::StoreStopEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 773 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreStopEvent(const rtclog2::EndLogEvent & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004638"></a>

## webrtc::ParsedRtcEventLog::StoreVideoRecvConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 774 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreVideoRecvConfig(const rtclog2::VideoRecvStreamConfig & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004639"></a>

## webrtc::ParsedRtcEventLog::StoreVideoSendConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 775 · prototype

```
ParseStatus webrtc::ParsedRtcEventLog::StoreVideoSendConfig(const rtclog2::VideoSendStreamConfig & proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004640"></a>

## webrtc::ParsedRtcEventLog::Stream::Stream

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 779 · function

```
webrtc::ParsedRtcEventLog::Stream::Stream(uint32_t ssrc,MediaType media_type,PacketDirection direction,webrtc::RtpHeaderExtensionMap map)
```

AST · строки 779–786

```
783 Инициализирует — : ssrc(ssrc), media_type(media_type), direction(direction), rtp_extensions_map(map)
786 Пустое тело функции.
```

<a id="sym-2004641"></a>

## webrtc::MatchedSendArrivalTimes::MatchedSendArrivalTimes

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 915 · function

```
webrtc::MatchedSendArrivalTimes::MatchedSendArrivalTimes(int64_t fb,int64_t tx,int64_t rx,int64_t ps)
```

AST · строки 915–919

```
916 Инициализирует — : feedback_arrival_time_ms(fb), send_time_ms(tx), arrival_time_ms(rx), payload_size(ps)
919 Пустое тело функции.
```

<a id="sym-2004642"></a>

## webrtc::GetNetworkTrace

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_parser.h, строка 926 · prototype

```
const std::vector<MatchedSendArrivalTimes> webrtc::GetNetworkTrace(const ParsedRtcEventLog & parsed_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004643"></a>

## webrtc::test::EventGenerator::EventGenerator

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 67 · function

```
webrtc::test::EventGenerator::EventGenerator(uint64_t seed)
```

AST · строки 67–67

```
67 Инициализирует — : prng_(seed)
67 Пустое тело функции.
```

<a id="sym-2004644"></a>

## webrtc::test::EventGenerator::NewAlrState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 69 · prototype

```
std::unique_ptr<RtcEventAlrState> webrtc::test::EventGenerator::NewAlrState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004645"></a>

## webrtc::test::EventGenerator::NewAudioNetworkAdaptation

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 70 · prototype

```
std::unique_ptr<RtcEventAudioNetworkAdaptation> webrtc::test::EventGenerator::NewAudioNetworkAdaptation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004646"></a>

## webrtc::test::EventGenerator::NewAudioPlayout

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 71 · prototype

```
std::unique_ptr<RtcEventAudioPlayout> webrtc::test::EventGenerator::NewAudioPlayout(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004647"></a>

## webrtc::test::EventGenerator::NewBweUpdateDelayBased

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 72 · prototype

```
std::unique_ptr<RtcEventBweUpdateDelayBased> webrtc::test::EventGenerator::NewBweUpdateDelayBased()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004648"></a>

## webrtc::test::EventGenerator::NewBweUpdateLossBased

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 73 · prototype

```
std::unique_ptr<RtcEventBweUpdateLossBased> webrtc::test::EventGenerator::NewBweUpdateLossBased()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004649"></a>

## webrtc::test::EventGenerator::NewDtlsTransportState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 74 · prototype

```
std::unique_ptr<RtcEventDtlsTransportState> webrtc::test::EventGenerator::NewDtlsTransportState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004650"></a>

## webrtc::test::EventGenerator::NewDtlsWritableState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 75 · prototype

```
std::unique_ptr<RtcEventDtlsWritableState> webrtc::test::EventGenerator::NewDtlsWritableState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004651"></a>

## webrtc::test::EventGenerator::NewFrameDecodedEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 76 · prototype

```
std::unique_ptr<RtcEventFrameDecoded> webrtc::test::EventGenerator::NewFrameDecodedEvent(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004652"></a>

## webrtc::test::EventGenerator::NewGenericAckReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 77 · prototype

```
std::unique_ptr<RtcEventGenericAckReceived> webrtc::test::EventGenerator::NewGenericAckReceived()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004653"></a>

## webrtc::test::EventGenerator::NewGenericPacketReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 78 · prototype

```
std::unique_ptr<RtcEventGenericPacketReceived> webrtc::test::EventGenerator::NewGenericPacketReceived()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004654"></a>

## webrtc::test::EventGenerator::NewGenericPacketSent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 79 · prototype

```
std::unique_ptr<RtcEventGenericPacketSent> webrtc::test::EventGenerator::NewGenericPacketSent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004655"></a>

## webrtc::test::EventGenerator::NewIceCandidatePair

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 80 · prototype

```
std::unique_ptr<RtcEventIceCandidatePair> webrtc::test::EventGenerator::NewIceCandidatePair()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004656"></a>

## webrtc::test::EventGenerator::NewIceCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 81 · prototype

```
std::unique_ptr<RtcEventIceCandidatePairConfig> webrtc::test::EventGenerator::NewIceCandidatePairConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004657"></a>

## webrtc::test::EventGenerator::NewProbeClusterCreated

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 82 · prototype

```
std::unique_ptr<RtcEventProbeClusterCreated> webrtc::test::EventGenerator::NewProbeClusterCreated()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004658"></a>

## webrtc::test::EventGenerator::NewProbeResultFailure

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 83 · prototype

```
std::unique_ptr<RtcEventProbeResultFailure> webrtc::test::EventGenerator::NewProbeResultFailure()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004659"></a>

## webrtc::test::EventGenerator::NewProbeResultSuccess

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 84 · prototype

```
std::unique_ptr<RtcEventProbeResultSuccess> webrtc::test::EventGenerator::NewProbeResultSuccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004660"></a>

## webrtc::test::EventGenerator::NewRouteChange

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 85 · prototype

```
std::unique_ptr<RtcEventRouteChange> webrtc::test::EventGenerator::NewRouteChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004661"></a>

## webrtc::test::EventGenerator::NewRemoteEstimate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 86 · prototype

```
std::unique_ptr<RtcEventRemoteEstimate> webrtc::test::EventGenerator::NewRemoteEstimate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004662"></a>

## webrtc::test::EventGenerator::NewRtcpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 87 · prototype

```
std::unique_ptr<RtcEventRtcpPacketIncoming> webrtc::test::EventGenerator::NewRtcpPacketIncoming()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004663"></a>

## webrtc::test::EventGenerator::NewRtcpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 88 · prototype

```
std::unique_ptr<RtcEventRtcpPacketOutgoing> webrtc::test::EventGenerator::NewRtcpPacketOutgoing()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004664"></a>

## webrtc::test::EventGenerator::NewSenderReport

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 90 · prototype

```
rtcp::SenderReport webrtc::test::EventGenerator::NewSenderReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004665"></a>

## webrtc::test::EventGenerator::NewReceiverReport

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 91 · prototype

```
rtcp::ReceiverReport webrtc::test::EventGenerator::NewReceiverReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004666"></a>

## webrtc::test::EventGenerator::NewExtendedReports

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 92 · prototype

```
rtcp::ExtendedReports webrtc::test::EventGenerator::NewExtendedReports()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004667"></a>

## webrtc::test::EventGenerator::NewNack

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 93 · prototype

```
rtcp::Nack webrtc::test::EventGenerator::NewNack()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004668"></a>

## webrtc::test::EventGenerator::NewRemb

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 94 · prototype

```
rtcp::Remb webrtc::test::EventGenerator::NewRemb()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004669"></a>

## webrtc::test::EventGenerator::NewFir

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 95 · prototype

```
rtcp::Fir webrtc::test::EventGenerator::NewFir()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004670"></a>

## webrtc::test::EventGenerator::NewPli

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 96 · prototype

```
rtcp::Pli webrtc::test::EventGenerator::NewPli()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004671"></a>

## webrtc::test::EventGenerator::NewBye

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 97 · prototype

```
rtcp::Bye webrtc::test::EventGenerator::NewBye()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004672"></a>

## webrtc::test::EventGenerator::NewTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 98 · prototype

```
rtcp::TransportFeedback webrtc::test::EventGenerator::NewTransportFeedback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004673"></a>

## webrtc::test::EventGenerator::NewLossNotification

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 99 · prototype

```
rtcp::LossNotification webrtc::test::EventGenerator::NewLossNotification()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004674"></a>

## webrtc::test::EventGenerator::RandomizeRtpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 103 · prototype

```
void webrtc::test::EventGenerator::RandomizeRtpPacket(size_t payload_size,size_t padding_size,uint32_t ssrc,const RtpHeaderExtensionMap & extension_map,RtpPacket * rtp_packet,bool all_configured_exts)
```

Комментарий исходника

```
`all_configured_exts` determines whether the RTP packet exhibits all
configured extensions, or a random subset thereof.
```

<a id="sym-2004675"></a>

## webrtc::test::EventGenerator::NewRtpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 112 · prototype

```
std::unique_ptr<RtcEventRtpPacketIncoming> webrtc::test::EventGenerator::NewRtpPacketIncoming(uint32_t ssrc,const RtpHeaderExtensionMap & extension_map,bool all_configured_exts=true)
```

Комментарий исходника

```
`all_configured_exts` determines whether the RTP packet exhibits all
configured extensions, or a random subset thereof.
```

<a id="sym-2004676"></a>

## webrtc::test::EventGenerator::NewRtpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 119 · prototype

```
std::unique_ptr<RtcEventRtpPacketOutgoing> webrtc::test::EventGenerator::NewRtpPacketOutgoing(uint32_t ssrc,const RtpHeaderExtensionMap & extension_map,bool all_configured_exts=true)
```

Комментарий исходника

```
`all_configured_exts` determines whether the RTP packet exhibits all
configured extensions, or a random subset thereof.
```

<a id="sym-2004677"></a>

## webrtc::test::EventGenerator::NewRtpHeaderExtensionMap

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 126 · prototype

```
RtpHeaderExtensionMap webrtc::test::EventGenerator::NewRtpHeaderExtensionMap(bool configure_all=false)
```

Комментарий исходника

```
`configure_all` determines whether all supported extensions are configured,
or a random subset.
```

<a id="sym-2004678"></a>

## webrtc::test::EventGenerator::NewAudioReceiveStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 128 · prototype

```
std::unique_ptr<RtcEventAudioReceiveStreamConfig> webrtc::test::EventGenerator::NewAudioReceiveStreamConfig(uint32_t ssrc,const RtpHeaderExtensionMap & extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004679"></a>

## webrtc::test::EventGenerator::NewAudioSendStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 132 · prototype

```
std::unique_ptr<RtcEventAudioSendStreamConfig> webrtc::test::EventGenerator::NewAudioSendStreamConfig(uint32_t ssrc,const RtpHeaderExtensionMap & extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004680"></a>

## webrtc::test::EventGenerator::NewVideoReceiveStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 136 · prototype

```
std::unique_ptr<RtcEventVideoReceiveStreamConfig> webrtc::test::EventGenerator::NewVideoReceiveStreamConfig(uint32_t ssrc,const RtpHeaderExtensionMap & extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004681"></a>

## webrtc::test::EventGenerator::NewVideoSendStreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 140 · prototype

```
std::unique_ptr<RtcEventVideoSendStreamConfig> webrtc::test::EventGenerator::NewVideoSendStreamConfig(uint32_t ssrc,const RtpHeaderExtensionMap & extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004682"></a>

## webrtc::test::EventGenerator::NewReportBlock

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 145 · prototype

```
rtcp::ReportBlock webrtc::test::EventGenerator::NewReportBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004683"></a>

## webrtc::test::EventVerifier::EventVerifier

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 154 · function

```
webrtc::test::EventVerifier::EventVerifier(RtcEventLog::EncodingType encoding_type)
```

AST · строки 154–155

```
155 Инициализирует — : encoding_type_(encoding_type)
155 Пустое тело функции.
```

<a id="sym-2004684"></a>

## webrtc::test::EventVerifier::VerifyLoggedAlrStateEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 157 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedAlrStateEvent(const RtcEventAlrState & original_event,const LoggedAlrStateEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004685"></a>

## webrtc::test::EventVerifier::VerifyLoggedAudioPlayoutEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 160 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedAudioPlayoutEvent(const RtcEventAudioPlayout & original_event,const LoggedAudioPlayoutEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004686"></a>

## webrtc::test::EventVerifier::VerifyLoggedAudioNetworkAdaptationEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 164 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedAudioNetworkAdaptationEvent(const RtcEventAudioNetworkAdaptation & original_event,const LoggedAudioNetworkAdaptationEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004687"></a>

## webrtc::test::EventVerifier::VerifyLoggedBweDelayBasedUpdate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 168 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedBweDelayBasedUpdate(const RtcEventBweUpdateDelayBased & original_event,const LoggedBweDelayBasedUpdate & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004688"></a>

## webrtc::test::EventVerifier::VerifyLoggedBweLossBasedUpdate

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 172 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedBweLossBasedUpdate(const RtcEventBweUpdateLossBased & original_event,const LoggedBweLossBasedUpdate & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004689"></a>

## webrtc::test::EventVerifier::VerifyLoggedBweProbeClusterCreatedEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 176 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedBweProbeClusterCreatedEvent(const RtcEventProbeClusterCreated & original_event,const LoggedBweProbeClusterCreatedEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004690"></a>

## webrtc::test::EventVerifier::VerifyLoggedBweProbeFailureEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 180 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedBweProbeFailureEvent(const RtcEventProbeResultFailure & original_event,const LoggedBweProbeFailureEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004691"></a>

## webrtc::test::EventVerifier::VerifyLoggedBweProbeSuccessEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 184 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedBweProbeSuccessEvent(const RtcEventProbeResultSuccess & original_event,const LoggedBweProbeSuccessEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004692"></a>

## webrtc::test::EventVerifier::VerifyLoggedDtlsTransportState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 188 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedDtlsTransportState(const RtcEventDtlsTransportState & original_event,const LoggedDtlsTransportState & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004693"></a>

## webrtc::test::EventVerifier::VerifyLoggedDtlsWritableState

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 192 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedDtlsWritableState(const RtcEventDtlsWritableState & original_event,const LoggedDtlsWritableState & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004694"></a>

## webrtc::test::EventVerifier::VerifyLoggedFrameDecoded

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 196 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedFrameDecoded(const RtcEventFrameDecoded & original_event,const LoggedFrameDecoded & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004695"></a>

## webrtc::test::EventVerifier::VerifyLoggedIceCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 199 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedIceCandidatePairConfig(const RtcEventIceCandidatePairConfig & original_event,const LoggedIceCandidatePairConfig & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004696"></a>

## webrtc::test::EventVerifier::VerifyLoggedIceCandidatePairEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 203 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedIceCandidatePairEvent(const RtcEventIceCandidatePair & original_event,const LoggedIceCandidatePairEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004697"></a>

## webrtc::test::EventVerifier::VerifyLoggedRouteChangeEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 207 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedRouteChangeEvent(const RtcEventRouteChange & original_event,const LoggedRouteChangeEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004698"></a>

## webrtc::test::EventVerifier::VerifyLoggedRemoteEstimateEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 211 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedRemoteEstimateEvent(const RtcEventRemoteEstimate & original_event,const LoggedRemoteEstimateEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004699"></a>

## webrtc::test::EventVerifier::VerifyLoggedRtpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 215 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedRtpPacketIncoming(const RtcEventRtpPacketIncoming & original_event,const LoggedRtpPacketIncoming & logged_event) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 246](symbols-2005.md#sym-2004705)

<a id="sym-2004700"></a>

## webrtc::test::EventVerifier::VerifyLoggedRtpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 219 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedRtpPacketOutgoing(const RtcEventRtpPacketOutgoing & original_event,const LoggedRtpPacketOutgoing & logged_event) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 252](symbols-2005.md#sym-2004706)

<a id="sym-2004701"></a>

## webrtc::test::EventVerifier::VerifyLoggedGenericPacketSent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 223 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedGenericPacketSent(const RtcEventGenericPacketSent & original_event,const LoggedGenericPacketSent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004702"></a>

## webrtc::test::EventVerifier::VerifyLoggedGenericPacketReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 227 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedGenericPacketReceived(const RtcEventGenericPacketReceived & original_event,const LoggedGenericPacketReceived & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004703"></a>

## webrtc::test::EventVerifier::VerifyLoggedGenericAckReceived

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 231 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedGenericAckReceived(const RtcEventGenericAckReceived & original_event,const LoggedGenericAckReceived & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004704"></a>

## webrtc::test::EventVerifier::VerifyLoggedRtpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 236 · function

```
void webrtc::test::EventVerifier::VerifyLoggedRtpPacket(const EventType & original_event,const ParsedType & logged_event)
```

AST · строки 236–241

```
238 Операция — static_assert(sizeof(ParsedType) == 0, "You have to use one of the two defined template " "specializations of VerifyLoggedRtpPacket");
```

<a id="sym-2004705"></a>

## webrtc::test::EventVerifier::VerifyLoggedRtpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 244 · function

```
void webrtc::test::EventVerifier::VerifyLoggedRtpPacket(const RtcEventRtpPacketIncoming & original_event,const LoggedRtpPacketIncoming & logged_event)
```

Передаёт управление VerifyLoggedRtpPacketIncoming с аргументами original_event, logged_event. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает VerifyLoggedRtpPacketIncoming(original_event, logged_event)
```

<a id="sym-2004706"></a>

## webrtc::test::EventVerifier::VerifyLoggedRtpPacket

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 250 · function

```
void webrtc::test::EventVerifier::VerifyLoggedRtpPacket(const RtcEventRtpPacketOutgoing & original_event,const LoggedRtpPacketOutgoing & logged_event)
```

Передаёт управление VerifyLoggedRtpPacketOutgoing с аргументами original_event, logged_event. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает VerifyLoggedRtpPacketOutgoing(original_event, logged_event)
```

<a id="sym-2004707"></a>

## webrtc::test::EventVerifier::VerifyLoggedRtcpPacketIncoming

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 255 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedRtcpPacketIncoming(const RtcEventRtcpPacketIncoming & original_event,const LoggedRtcpPacketIncoming & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004708"></a>

## webrtc::test::EventVerifier::VerifyLoggedRtcpPacketOutgoing

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 259 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedRtcpPacketOutgoing(const RtcEventRtcpPacketOutgoing & original_event,const LoggedRtcpPacketOutgoing & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004709"></a>

## webrtc::test::EventVerifier::VerifyLoggedSenderReport

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 263 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedSenderReport(int64_t log_time_ms,const rtcp::SenderReport & original_sr,const LoggedRtcpPacketSenderReport & logged_sr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004710"></a>

## webrtc::test::EventVerifier::VerifyLoggedReceiverReport

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 266 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedReceiverReport(int64_t log_time_ms,const rtcp::ReceiverReport & original_rr,const LoggedRtcpPacketReceiverReport & logged_rr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004711"></a>

## webrtc::test::EventVerifier::VerifyLoggedExtendedReports

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 270 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedExtendedReports(int64_t log_time_ms,const rtcp::ExtendedReports & original_xr,const LoggedRtcpPacketExtendedReports & logged_xr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004712"></a>

## webrtc::test::EventVerifier::VerifyLoggedFir

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 274 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedFir(int64_t log_time_ms,const rtcp::Fir & original_fir,const LoggedRtcpPacketFir & logged_fir)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004713"></a>

## webrtc::test::EventVerifier::VerifyLoggedPli

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 277 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedPli(int64_t log_time_ms,const rtcp::Pli & original_pli,const LoggedRtcpPacketPli & logged_pli)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004714"></a>

## webrtc::test::EventVerifier::VerifyLoggedBye

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 280 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedBye(int64_t log_time_ms,const rtcp::Bye & original_bye,const LoggedRtcpPacketBye & logged_bye)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004715"></a>

## webrtc::test::EventVerifier::VerifyLoggedNack

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 283 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedNack(int64_t log_time_ms,const rtcp::Nack & original_nack,const LoggedRtcpPacketNack & logged_nack)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004716"></a>

## webrtc::test::EventVerifier::VerifyLoggedTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 286 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedTransportFeedback(int64_t log_time_ms,const rtcp::TransportFeedback & original_transport_feedback,const LoggedRtcpPacketTransportFeedback & logged_transport_feedback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004717"></a>

## webrtc::test::EventVerifier::VerifyLoggedRemb

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 290 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedRemb(int64_t log_time_ms,const rtcp::Remb & original_remb,const LoggedRtcpPacketRemb & logged_remb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004718"></a>

## webrtc::test::EventVerifier::VerifyLoggedLossNotification

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 293 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedLossNotification(int64_t log_time_ms,const rtcp::LossNotification & original_loss_notification,const LoggedRtcpPacketLossNotification & logged_loss_notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004719"></a>

## webrtc::test::EventVerifier::VerifyLoggedStartEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 298 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedStartEvent(int64_t start_time_us,int64_t utc_start_time_us,const LoggedStartEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004720"></a>

## webrtc::test::EventVerifier::VerifyLoggedStopEvent

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 301 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedStopEvent(int64_t stop_time_us,const LoggedStopEvent & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004721"></a>

## webrtc::test::EventVerifier::VerifyLoggedAudioRecvConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 304 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedAudioRecvConfig(const RtcEventAudioReceiveStreamConfig & original_event,const LoggedAudioRecvConfig & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004722"></a>

## webrtc::test::EventVerifier::VerifyLoggedAudioSendConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 308 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedAudioSendConfig(const RtcEventAudioSendStreamConfig & original_event,const LoggedAudioSendConfig & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004723"></a>

## webrtc::test::EventVerifier::VerifyLoggedVideoRecvConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 312 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedVideoRecvConfig(const RtcEventVideoReceiveStreamConfig & original_event,const LoggedVideoRecvConfig & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004724"></a>

## webrtc::test::EventVerifier::VerifyLoggedVideoSendConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 316 · prototype

```
void webrtc::test::EventVerifier::VerifyLoggedVideoSendConfig(const RtcEventVideoSendStreamConfig & original_event,const LoggedVideoSendConfig & logged_event) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004725"></a>

## webrtc::test::EventVerifier::VerifyReportBlock

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_log_unittest_helper.h, строка 321 · prototype

```
void webrtc::test::EventVerifier::VerifyReportBlock(const rtcp::ReportBlock & original_report_block,const rtcp::ReportBlock & logged_report_block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004726"></a>

## webrtc::event_processor_impl::ProcessableEventListInterface::~ProcessableEventListInterface

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 38 · prototype

```
webrtc::event_processor_impl::ProcessableEventListInterface::~ProcessableEventListInterface()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004727"></a>

## webrtc::event_processor_impl::ProcessableEventListInterface::ProcessNext

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 39 · prototype

```
void webrtc::event_processor_impl::ProcessableEventListInterface::ProcessNext()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2004728"></a>

## webrtc::event_processor_impl::ProcessableEventListInterface::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 40 · prototype

```
bool webrtc::event_processor_impl::ProcessableEventListInterface::IsEmpty() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2004729"></a>

## webrtc::event_processor_impl::ProcessableEventListInterface::GetNextTime

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 41 · prototype

```
int64_t webrtc::event_processor_impl::ProcessableEventListInterface::GetNextTime() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2004730"></a>

## webrtc::event_processor_impl::ProcessableEventListInterface::GetTieBreaker

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 42 · prototype

```
int webrtc::event_processor_impl::ProcessableEventListInterface::GetTieBreaker() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2004731"></a>

## webrtc::event_processor_impl::ProcessableEventList::ProcessableEventList

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 50 · function

```
webrtc::event_processor_impl::ProcessableEventList::ProcessableEventList(Iterator begin,Iterator end,std::function<void (const T &)> f,int tie_breaker)
```

AST · строки 50–54

```
54 Инициализирует — : begin_(begin), end_(end), f_(f), tie_breaker_(tie_breaker)
54 Пустое тело функции.
```

<a id="sym-2004732"></a>

## webrtc::event_processor_impl::ProcessableEventList::ProcessNext

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 56 · function

```
void webrtc::event_processor_impl::ProcessableEventList::ProcessNext()
```

AST · строки 56–60

```
57 Вызывает RTC_DCHECK(!IsEmpty())
58 Вызывает f_(*begin_)
59 Операция — ++begin_
```

<a id="sym-2004733"></a>

## webrtc::event_processor_impl::ProcessableEventList::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 62 · function

```
bool webrtc::event_processor_impl::ProcessableEventList::IsEmpty() const
```

Результат определяет оператор == для левого операнда begin_ и правого операнда end_.

AST · строки 62–62

```
62 Возвращает begin_ == end_
```

<a id="sym-2004734"></a>

## webrtc::event_processor_impl::ProcessableEventList::GetNextTime

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 64 · function

```
int64_t webrtc::event_processor_impl::ProcessableEventList::GetNextTime() const
```

AST · строки 64–67

```
65 Вызывает RTC_DCHECK(!IsEmpty())
66 Возвращает begin_->log_time_us()
```

<a id="sym-2004735"></a>

## webrtc::event_processor_impl::ProcessableEventList::GetTieBreaker

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 68 · function

```
int webrtc::event_processor_impl::ProcessableEventList::GetTieBreaker() const
```

AST · строки 68–68

```
68 Возвращает tie_breaker_
```

<a id="sym-2004736"></a>

## webrtc::RtcEventProcessor::RtcEventProcessor

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 96 · prototype

```
webrtc::RtcEventProcessor::RtcEventProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004737"></a>

## webrtc::RtcEventProcessor::~RtcEventProcessor

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 97 · prototype

```
webrtc::RtcEventProcessor::~RtcEventProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004738"></a>

## webrtc::RtcEventProcessor::AddEvents

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 105 · function

```
void webrtc::RtcEventProcessor::AddEvents(const Iterable & iterable,std::function<void (const typename Iterable::value_type &)> handler)
```

AST · строки 105–116

```
108 Если (iterable.begin() == iterable.end())
109   Завершает вызов без значения
110 Вызывает event_lists_.push_back( std::make_unique<event_processor_impl::ProcessableEventList< typename Iterable::const_iterator, typename Iterable::value_type>>( iterable.begin(), iterable.end(), handler, insertion_order_index_++))
115 Вызывает std::push_heap(event_lists_.begin(), event_lists_.end(), Cmp)
```

<a id="sym-2004739"></a>

## webrtc::RtcEventProcessor::ProcessEventsInOrder

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 118 · prototype

```
void webrtc::RtcEventProcessor::ProcessEventsInOrder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004740"></a>

## webrtc::RtcEventProcessor::Cmp

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_event_processor.h, строка 126 · prototype

```
bool webrtc::RtcEventProcessor::Cmp(const ListPtrType & a,const ListPtrType & b)
```

Комментарий исходника

```
Comparison function to make `event_lists_` into a min heap.
```

<a id="sym-2004741"></a>

## webrtc::rtclog::StreamConfig::StreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_stream_config.h, строка 27 · prototype

```
webrtc::rtclog::StreamConfig::StreamConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004742"></a>

## webrtc::rtclog::StreamConfig::StreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_stream_config.h, строка 28 · prototype

```
webrtc::rtclog::StreamConfig::StreamConfig(const StreamConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004743"></a>

## webrtc::rtclog::StreamConfig::~StreamConfig

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_stream_config.h, строка 29 · prototype

```
webrtc::rtclog::StreamConfig::~StreamConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004744"></a>

## webrtc::rtclog::StreamConfig::operator ==

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_stream_config.h, строка 31 · prototype

```
bool webrtc::rtclog::StreamConfig::operator ==(const StreamConfig & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004745"></a>

## webrtc::rtclog::StreamConfig::operator !=

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_stream_config.h, строка 32 · prototype

```
bool webrtc::rtclog::StreamConfig::operator !=(const StreamConfig & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004746"></a>

## webrtc::rtclog::StreamConfig::Codec::Codec

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_stream_config.h, строка 45 · prototype

```
webrtc::rtclog::StreamConfig::Codec::Codec(absl::string_view payload_name,int payload_type,int rtx_payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004747"></a>

## webrtc::rtclog::StreamConfig::Codec::operator ==

Source/ThirdParty/WebRTC/5414/Include/logging/rtc_event_log/rtc_stream_config.h, строка 49 · prototype

```
bool webrtc::rtclog::StreamConfig::Codec::operator ==(const Codec & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004748"></a>

## rtc::AdaptedVideoTrackSource::AdaptedVideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 37 · prototype

```
rtc::AdaptedVideoTrackSource::AdaptedVideoTrackSource()
```

Вхождение вызова · строки 37–37

```
37 В теле другой функции вызывается AdaptedVideoTrackSource(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2004749"></a>

## rtc::AdaptedVideoTrackSource::AdaptedVideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 43 · prototype

```
rtc::AdaptedVideoTrackSource::AdaptedVideoTrackSource(int required_alignment)
```

Комментарий исходника

```
Allows derived classes to initialize `video_adapter_` with a custom
alignment.
```

<a id="sym-2004750"></a>

## rtc::AdaptedVideoTrackSource::OnFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 47 · prototype

```
void rtc::AdaptedVideoTrackSource::OnFrame(const webrtc::VideoFrame & frame)
```

Комментарий исходника

```
Checks the apply_rotation() flag. If the frame needs rotation, and it is a
plain memory frame, it is rotated. Subclasses producing native frames must
handle apply_rotation() themselves.
```

<a id="sym-2004751"></a>

## rtc::AdaptedVideoTrackSource::OnFrameDropped

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 49 · prototype

```
void rtc::AdaptedVideoTrackSource::OnFrameDropped()
```

Комментарий исходника

```
Indication from source that a frame was dropped.
```

<a id="sym-2004752"></a>

## rtc::AdaptedVideoTrackSource::AdaptFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 54 · prototype

```
bool rtc::AdaptedVideoTrackSource::AdaptFrame(int width,int height,int64_t time_us,int * out_width,int * out_height,int * crop_width,int * crop_height,int * crop_x,int * crop_y)
```

Комментарий исходника

```
Reports the appropriate frame size after adaptation. Returns true
if a frame is wanted. Returns false if there are no interested
sinks, or if the VideoAdapter decides to drop the frame.
```

<a id="sym-2004753"></a>

## rtc::AdaptedVideoTrackSource::apply_rotation

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 69 · prototype

```
bool rtc::AdaptedVideoTrackSource::apply_rotation()
```

Комментарий исходника

```
Returns the current value of the apply_rotation flag, derived
from the VideoSinkWants of registered sinks. The value is derived
from sinks' wants, in AddOrUpdateSink and RemoveSink. Beware that
when using this method from a different thread, the value may
become stale before it is used.
```

<a id="sym-2004754"></a>

## rtc::AdaptedVideoTrackSource::video_adapter

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 71 · function

```
cricket::VideoAdapter * rtc::AdaptedVideoTrackSource::video_adapter()
```

Применяет унарный оператор & к video_adapter_ и возвращает результат.

AST · строки 71–71

```
71 Возвращает &video_adapter_
```

<a id="sym-2004755"></a>

## rtc::AdaptedVideoTrackSource::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 75 · prototype

```
void rtc::AdaptedVideoTrackSource::AddOrUpdateSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink,const rtc::VideoSinkWants & wants)
```

Комментарий исходника

```
Implements rtc::VideoSourceInterface.
```

<a id="sym-2004756"></a>

## rtc::AdaptedVideoTrackSource::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 77 · prototype

```
void rtc::AdaptedVideoTrackSource::RemoveSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004757"></a>

## rtc::AdaptedVideoTrackSource::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 80 · prototype

```
bool rtc::AdaptedVideoTrackSource::GetStats(Stats * stats)
```

Комментарий исходника

```
Part of VideoTrackSourceInterface.
```

<a id="sym-2004758"></a>

## rtc::AdaptedVideoTrackSource::OnSinkWantsChanged

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 82 · prototype

```
void rtc::AdaptedVideoTrackSource::OnSinkWantsChanged(const rtc::VideoSinkWants & wants)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004759"></a>

## rtc::AdaptedVideoTrackSource::SupportsEncodedOutput

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 85 · function

```
bool rtc::AdaptedVideoTrackSource::SupportsEncodedOutput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-2004760"></a>

## rtc::AdaptedVideoTrackSource::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 86 · function

```
void rtc::AdaptedVideoTrackSource::GenerateKeyFrame()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-2004761"></a>

## rtc::AdaptedVideoTrackSource::AddEncodedSink

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 87 · function

```
void rtc::AdaptedVideoTrackSource::AddEncodedSink(rtc::VideoSinkInterface<webrtc::RecordableEncodedFrame> * sink)
```

AST · строки 87–88

```
88 Пустое тело функции.
```

<a id="sym-2004762"></a>

## rtc::AdaptedVideoTrackSource::RemoveEncodedSink

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 89 · function

```
void rtc::AdaptedVideoTrackSource::RemoveEncodedSink(rtc::VideoSinkInterface<webrtc::RecordableEncodedFrame> * sink)
```

AST · строки 89–90

```
90 Пустое тело функции.
```

<a id="sym-2004763"></a>

## rtc::AdaptedVideoTrackSource::ProcessConstraints

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 91 · prototype

```
void rtc::AdaptedVideoTrackSource::ProcessConstraints(const webrtc::VideoTrackSourceConstraints & constraints)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004764"></a>

## rtc::AdaptedVideoTrackSource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/adapted_video_track_source.h, строка 97 · prototype

```
absl::optional<Stats> stats_ rtc::AdaptedVideoTrackSource::RTC_GUARDED_BY(stats_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2004765"></a>

## cricket::AudioSource::Sink::OnData

Source/ThirdParty/WebRTC/5414/Include/media/base/audio_source.h, строка 28 · prototype

```
void cricket::AudioSource::Sink::OnData(const void * audio_data,int bits_per_sample,int sample_rate,size_t number_of_channels,size_t number_of_frames,absl::optional<int64_t> absolute_capture_timestamp_ms)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2004766"></a>

## cricket::AudioSource::Sink::OnClose

Source/ThirdParty/WebRTC/5414/Include/media/base/audio_source.h, строка 37 · prototype

```
void cricket::AudioSource::Sink::OnClose()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2004767"></a>

## cricket::AudioSource::Sink::NumPreferredChannels

Source/ThirdParty/WebRTC/5414/Include/media/base/audio_source.h, строка 42 · prototype

```
int cricket::AudioSource::Sink::NumPreferredChannels() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2004768"></a>

## cricket::AudioSource::Sink::~Sink

Source/ThirdParty/WebRTC/5414/Include/media/base/audio_source.h, строка 45 · function

```
cricket::AudioSource::Sink::~Sink()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-2004769"></a>

## cricket::AudioSource::SetSink

Source/ThirdParty/WebRTC/5414/Include/media/base/audio_source.h, строка 50 · prototype

```
void cricket::AudioSource::SetSink(Sink * sink)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2004770"></a>

## cricket::AudioSource::~AudioSource

Source/ThirdParty/WebRTC/5414/Include/media/base/audio_source.h, строка 53 · function

```
cricket::AudioSource::~AudioSource()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-2004771"></a>

## cricket::FeedbackParam::FeedbackParam

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 34 · prototype

```
cricket::FeedbackParam::FeedbackParam()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004772"></a>

## cricket::FeedbackParam::FeedbackParam

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 35 · function

```
cricket::FeedbackParam::FeedbackParam(absl::string_view id,const std::string & param)
```

AST · строки 35–36

```
36 Инициализирует — : id_(id), param_(param)
36 Пустое тело функции.
```

<a id="sym-2004773"></a>

## cricket::FeedbackParam::FeedbackParam

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 37 · function

```
cricket::FeedbackParam::FeedbackParam(absl::string_view id)
```

AST · строки 37–38

```
38 Инициализирует — : id_(id), param_(kParamValueEmpty)
38 Пустое тело функции.
```

<a id="sym-2004774"></a>

## cricket::FeedbackParam::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 40 · prototype

```
bool cricket::FeedbackParam::operator ==(const FeedbackParam & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004775"></a>

## cricket::FeedbackParam::id

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 42 · function

```
const std::string & cricket::FeedbackParam::id() const
```

Границы Ctags · строки 42–42

```
42 Возвращает id_
```

<a id="sym-2004776"></a>

## cricket::FeedbackParam::param

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 43 · function

```
const std::string & cricket::FeedbackParam::param() const
```

Границы Ctags · строки 43–43

```
43 Возвращает param_
```

<a id="sym-2004777"></a>

## cricket::FeedbackParams::FeedbackParams

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 52 · prototype

```
cricket::FeedbackParams::FeedbackParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004778"></a>

## cricket::FeedbackParams::~FeedbackParams

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 53 · prototype

```
cricket::FeedbackParams::~FeedbackParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004779"></a>

## cricket::FeedbackParams::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 54 · prototype

```
bool cricket::FeedbackParams::operator ==(const FeedbackParams & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004780"></a>

## cricket::FeedbackParams::Has

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 56 · prototype

```
bool cricket::FeedbackParams::Has(const FeedbackParam & param) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004781"></a>

## cricket::FeedbackParams::Add

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 57 · prototype

```
void cricket::FeedbackParams::Add(const FeedbackParam & param)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004782"></a>

## cricket::FeedbackParams::Intersect

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 59 · prototype

```
void cricket::FeedbackParams::Intersect(const FeedbackParams & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004783"></a>

## cricket::FeedbackParams::params

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 61 · function

```
const std::vector<FeedbackParam> & cricket::FeedbackParams::params() const
```

Границы Ctags · строки 61–61

```
61 Возвращает params_
```

<a id="sym-2004784"></a>

## cricket::FeedbackParams::HasDuplicateEntries

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 64 · prototype

```
bool cricket::FeedbackParams::HasDuplicateEntries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004785"></a>

## cricket::Codec::~Codec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 78 · prototype

```
cricket::Codec::~Codec()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004786"></a>

## cricket::Codec::Matches

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 81 · prototype

```
bool cricket::Codec::Matches(const Codec & codec,const webrtc::FieldTrialsView * field_trials=nullptr) const
```

Комментарий исходника

```
Indicates if this codec is compatible with the specified codec.
```

<a id="sym-2004787"></a>

## cricket::Codec::MatchesCapability

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 83 · prototype

```
bool cricket::Codec::MatchesCapability(const webrtc::RtpCodecCapability & capability) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004788"></a>

## cricket::Codec::GetParam

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 86 · prototype

```
bool cricket::Codec::GetParam(const std::string & name,std::string * out) const
```

Комментарий исходника

```
Find the parameter for `name` and write the value to `out`.
```

<a id="sym-2004789"></a>

## cricket::Codec::GetParam

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 87 · prototype

```
bool cricket::Codec::GetParam(const std::string & name,int * out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004790"></a>

## cricket::Codec::SetParam

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 89 · prototype

```
void cricket::Codec::SetParam(const std::string & name,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004791"></a>

## cricket::Codec::SetParam

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 90 · prototype

```
void cricket::Codec::SetParam(const std::string & name,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004792"></a>

## cricket::Codec::RemoveParam

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 94 · prototype

```
bool cricket::Codec::RemoveParam(const std::string & name)
```

Комментарий исходника

```
It is safe to input a non-existent parameter.
Returns true if the parameter existed, false if it did not exist.
```

<a id="sym-2004793"></a>

## cricket::Codec::HasFeedbackParam

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 96 · prototype

```
bool cricket::Codec::HasFeedbackParam(const FeedbackParam & param) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004794"></a>

## cricket::Codec::AddFeedbackParam

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 97 · prototype

```
void cricket::Codec::AddFeedbackParam(const FeedbackParam & param)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004795"></a>

## cricket::Codec::IntersectFeedbackParams

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 101 · prototype

```
void cricket::Codec::IntersectFeedbackParams(const Codec & other)
```

Комментарий исходника

```
Filter `this` feedbacks params such that only those shared by both `this`
and `other` are kept.
```

<a id="sym-2004796"></a>

## cricket::Codec::ToCodecParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 103 · prototype

```
webrtc::RtpCodecParameters cricket::Codec::ToCodecParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004797"></a>

## cricket::Codec::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 105 · prototype

```
Codec & cricket::Codec::operator =(const Codec & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004798"></a>

## cricket::Codec::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 106 · prototype

```
Codec & cricket::Codec::operator =(Codec && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004799"></a>

## cricket::Codec::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 108 · prototype

```
bool cricket::Codec::operator ==(const Codec & c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004800"></a>

## cricket::Codec::operator !=

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 110 · function

```
bool cricket::Codec::operator !=(const Codec & c) const
```

AST · строки 110–110

```
110 Возвращает !(*this == c)
```

<a id="sym-2004801"></a>

## cricket::Codec::Codec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 115 · prototype

```
cricket::Codec::Codec(int id,const std::string & name,int clockrate)
```

Комментарий исходника

```
A Codec can't be created without a subclass.
Creates a codec with the given parameters.
```

<a id="sym-2004802"></a>

## cricket::Codec::Codec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 117 · prototype

```
cricket::Codec::Codec()
```

Комментарий исходника

```
Creates an empty codec.
```

<a id="sym-2004803"></a>

## cricket::Codec::Codec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 118 · prototype

```
cricket::Codec::Codec(const Codec & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004804"></a>

## cricket::Codec::Codec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 119 · prototype

```
cricket::Codec::Codec(Codec && c)
```

Вхождение вызова · строки 119–119

```
119 В теле другой функции вызывается Codec(Codec&& c). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2004805"></a>

## cricket::AudioCodec::AudioCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 127 · prototype

```
cricket::AudioCodec::AudioCodec(int id,const std::string & name,int clockrate,int bitrate,size_t channels)
```

Комментарий исходника

```
Creates a codec with the given parameters.
```

<a id="sym-2004806"></a>

## cricket::AudioCodec::AudioCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 133 · prototype

```
cricket::AudioCodec::AudioCodec()
```

Комментарий исходника

```
Creates an empty codec.
```

<a id="sym-2004807"></a>

## cricket::AudioCodec::AudioCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 134 · prototype

```
cricket::AudioCodec::AudioCodec(const AudioCodec & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004808"></a>

## cricket::AudioCodec::AudioCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 135 · prototype

```
cricket::AudioCodec::AudioCodec(AudioCodec && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004809"></a>

## cricket::AudioCodec::~AudioCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 136 · prototype

```
cricket::AudioCodec::~AudioCodec()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004810"></a>

## cricket::AudioCodec::Matches

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 139 · prototype

```
bool cricket::AudioCodec::Matches(const AudioCodec & codec,const webrtc::FieldTrialsView * field_trials=nullptr) const
```

Комментарий исходника

```
Indicates if this codec is compatible with the specified codec.
```

<a id="sym-2004811"></a>

## cricket::AudioCodec::ToString

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 142 · prototype

```
std::string cricket::AudioCodec::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004812"></a>

## cricket::AudioCodec::ToCodecParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 144 · prototype

```
webrtc::RtpCodecParameters cricket::AudioCodec::ToCodecParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004813"></a>

## cricket::AudioCodec::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 146 · prototype

```
AudioCodec & cricket::AudioCodec::operator =(const AudioCodec & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004814"></a>

## cricket::AudioCodec::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 147 · prototype

```
AudioCodec & cricket::AudioCodec::operator =(AudioCodec && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004815"></a>

## cricket::AudioCodec::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 149 · prototype

```
bool cricket::AudioCodec::operator ==(const AudioCodec & c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004816"></a>

## cricket::AudioCodec::operator !=

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 151 · function

```
bool cricket::AudioCodec::operator !=(const AudioCodec & c) const
```

AST · строки 151–151

```
151 Возвращает !(*this == c)
```

<a id="sym-2004817"></a>

## cricket::VideoCodec::VideoCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 160 · prototype

```
cricket::VideoCodec::VideoCodec(int id,const std::string & name)
```

Комментарий исходника

```
Creates a codec with the given parameters.
```

<a id="sym-2004818"></a>

## cricket::VideoCodec::VideoCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 162 · prototype

```
cricket::VideoCodec::VideoCodec(const std::string & name)
```

Комментарий исходника

```
Creates a codec with the given name and empty id.
```

<a id="sym-2004819"></a>

## cricket::VideoCodec::VideoCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 164 · prototype

```
cricket::VideoCodec::VideoCodec()
```

Комментарий исходника

```
Creates an empty codec.
```

<a id="sym-2004820"></a>

## cricket::VideoCodec::VideoCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 165 · prototype

```
cricket::VideoCodec::VideoCodec(const VideoCodec & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004821"></a>

## cricket::VideoCodec::VideoCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 166 · prototype

```
cricket::VideoCodec::VideoCodec(const webrtc::SdpVideoFormat & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004822"></a>

## cricket::VideoCodec::VideoCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 167 · prototype

```
cricket::VideoCodec::VideoCodec(VideoCodec && c)
```

Вхождение вызова · строки 167–167

```
167 В теле другой функции вызывается VideoCodec(VideoCodec&& c). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2004823"></a>

## cricket::VideoCodec::~VideoCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 168 · prototype

```
cricket::VideoCodec::~VideoCodec()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004824"></a>

## cricket::VideoCodec::Matches

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 173 · prototype

```
bool cricket::VideoCodec::Matches(const VideoCodec & codec,const webrtc::FieldTrialsView * field_trials=nullptr) const
```

Комментарий исходника

```
Indicates if this video codec is the same as the other video codec, e.g. if
they are both VP8 or VP9, or if they are both H264 with the same H264
profile. H264 levels however are not compared.
```

<a id="sym-2004825"></a>

## cricket::VideoCodec::ToString

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 176 · prototype

```
std::string cricket::VideoCodec::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004826"></a>

## cricket::VideoCodec::ToCodecParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 178 · prototype

```
webrtc::RtpCodecParameters cricket::VideoCodec::ToCodecParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004827"></a>

## cricket::VideoCodec::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 180 · prototype

```
VideoCodec & cricket::VideoCodec::operator =(const VideoCodec & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004828"></a>

## cricket::VideoCodec::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 181 · prototype

```
VideoCodec & cricket::VideoCodec::operator =(VideoCodec && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004829"></a>

## cricket::VideoCodec::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 183 · prototype

```
bool cricket::VideoCodec::operator ==(const VideoCodec & c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004830"></a>

## cricket::VideoCodec::operator !=

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 185 · function

```
bool cricket::VideoCodec::operator !=(const VideoCodec & c) const
```

AST · строки 185–185

```
185 Возвращает !(*this == c)
```

<a id="sym-2004831"></a>

## cricket::VideoCodec::IntersectPacketization

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 188 · prototype

```
absl::optional<std::string> cricket::VideoCodec::IntersectPacketization(const VideoCodec & local_codec,const VideoCodec & remote_codec)
```

Комментарий исходника

```
Return packetization which both `local_codec` and `remote_codec` support.
```

<a id="sym-2004832"></a>

## cricket::VideoCodec::CreateRtxCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 192 · prototype

```
VideoCodec cricket::VideoCodec::CreateRtxCodec(int rtx_payload_type,int associated_payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004833"></a>

## cricket::VideoCodec::GetCodecType

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 203 · prototype

```
CodecType cricket::VideoCodec::GetCodecType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004834"></a>

## cricket::VideoCodec::ValidateCodecFormat

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 207 · prototype

```
bool cricket::VideoCodec::ValidateCodecFormat() const
```

Комментарий исходника

```
Validates a VideoCodec's payload type, dimensions and bitrates etc. If they
don't make sense (such as max < min bitrate), and error is logged and
ValidateCodecFormat returns false.
```

<a id="sym-2004835"></a>

## cricket::VideoCodec::SetDefaultParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 210 · prototype

```
void cricket::VideoCodec::SetDefaultParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004836"></a>

## cricket::FindCodecById

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 216 · function

```
const Codec * cricket::FindCodecById(const std::vector<Codec> & codecs,int payload_type)
```

AST · строки 216–222

```
217 Перебор — for (const auto& codec : codecs)
218   Если (codec.id == payload_type)
219     Возвращает &codec
221 Возвращает nullptr
```

<a id="sym-2004837"></a>

## cricket::HasLntf

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 224 · prototype

```
bool cricket::HasLntf(const Codec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004838"></a>

## cricket::HasNack

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 225 · prototype

```
bool cricket::HasNack(const Codec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004839"></a>

## cricket::HasRemb

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 226 · prototype

```
bool cricket::HasRemb(const Codec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004840"></a>

## cricket::HasRrtr

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 227 · prototype

```
bool cricket::HasRrtr(const Codec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004841"></a>

## cricket::HasTransportCc

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 228 · prototype

```
bool cricket::HasTransportCc(const Codec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004842"></a>

## cricket::FindMatchingCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 231 · prototype

```
const VideoCodec * cricket::FindMatchingCodec(const std::vector<VideoCodec> & supported_codecs,const VideoCodec & codec)
```

Комментарий исходника

```
Returns the first codec in `supported_codecs` that matches `codec`, or
nullptr if no codec matches.
```

<a id="sym-2004843"></a>

## cricket::AddH264ConstrainedBaselineProfileToSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/media/base/codec.h, строка 235 · prototype

```
RTC_EXPORT void cricket::AddH264ConstrainedBaselineProfileToSupportedFormats(std::vector<webrtc::SdpVideoFormat> * supported_formats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004844"></a>

## cricket::Delayable::~Delayable

Source/ThirdParty/WebRTC/5414/Include/media/base/delayable.h, строка 24 · function

```
cricket::Delayable::~Delayable()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-2004845"></a>

## cricket::Delayable::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/base/delayable.h, строка 29 · prototype

```
bool cricket::Delayable::SetBaseMinimumPlayoutDelayMs(uint32_t ssrc,int delay_ms)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2004846"></a>

## cricket::Delayable::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/base/delayable.h, строка 32 · prototype

```
absl::optional<int> cricket::Delayable::GetBaseMinimumPlayoutDelayMs(uint32_t ssrc) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2004847"></a>

## cricket::FakeFrameSource::FakeFrameSource

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_frame_source.h, строка 21 · prototype

```
cricket::FakeFrameSource::FakeFrameSource(int width,int height,int interval_us,int64_t timestamp_offset_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004848"></a>

## cricket::FakeFrameSource::FakeFrameSource

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_frame_source.h, строка 25 · prototype

```
cricket::FakeFrameSource::FakeFrameSource(int width,int height,int interval_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004849"></a>

## cricket::FakeFrameSource::GetRotation

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_frame_source.h, строка 27 · prototype

```
webrtc::VideoRotation cricket::FakeFrameSource::GetRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004850"></a>

## cricket::FakeFrameSource::SetRotation

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_frame_source.h, строка 28 · prototype

```
void cricket::FakeFrameSource::SetRotation(webrtc::VideoRotation rotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004851"></a>

## cricket::FakeFrameSource::GetFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_frame_source.h, строка 30 · prototype

```
webrtc::VideoFrame cricket::FakeFrameSource::GetFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004852"></a>

## cricket::FakeFrameSource::GetFrameRotationApplied

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_frame_source.h, строка 31 · prototype

```
webrtc::VideoFrame cricket::FakeFrameSource::GetFrameRotationApplied()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004853"></a>

## cricket::FakeFrameSource::GetFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_frame_source.h, строка 34 · prototype

```
webrtc::VideoFrame cricket::FakeFrameSource::GetFrame(int width,int height,webrtc::VideoRotation rotation,int interval_us)
```

Комментарий исходника

```
Override configuration.
```

<a id="sym-2004854"></a>

## cricket::RtpHelper::RtpHelper

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 46 · function

```
cricket::RtpHelper::RtpHelper(webrtc::TaskQueueBase * network_thread)
```

AST · строки 46–55

```
47 Инициализирует — : Base(network_thread), sending_(false), playout_(false), fail_set_send_codecs_(false), fail_set_recv_codecs_(false), send_ssrc_(0), ready_to_send_(false), transport_overhead_per_packet_(0), num_network_route_changes_(0)
55 Пустое тело функции.
```

<a id="sym-2004855"></a>

## cricket::RtpHelper::~RtpHelper

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 56 · prototype

```
cricket::RtpHelper::~RtpHelper()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2004856"></a>

## cricket::RtpHelper::recv_extensions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 57 · function

```
const std::vector<RtpExtension> & cricket::RtpHelper::recv_extensions()
```

Границы Ctags · строки 57–59

```
58 Возвращает recv_extensions_
```

<a id="sym-2004857"></a>

## cricket::RtpHelper::send_extensions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 60 · function

```
const std::vector<RtpExtension> & cricket::RtpHelper::send_extensions()
```

Границы Ctags · строки 60–62

```
61 Возвращает send_extensions_
```

<a id="sym-2004858"></a>

## cricket::RtpHelper::sending

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 63 · function

```
bool cricket::RtpHelper::sending() const
```

AST · строки 63–63

```
63 Возвращает sending_
```

<a id="sym-2004859"></a>

## cricket::RtpHelper::playout

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 64 · function

```
bool cricket::RtpHelper::playout() const
```

AST · строки 64–64

```
64 Возвращает playout_
```

<a id="sym-2004860"></a>

## cricket::RtpHelper::rtp_packets

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 65 · function

```
const std::list<std::string> & cricket::RtpHelper::rtp_packets() const
```

Границы Ctags · строки 65–65

```
65 Возвращает rtp_packets_
```

<a id="sym-2004861"></a>

## cricket::RtpHelper::rtcp_packets

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 66 · function

```
const std::list<std::string> & cricket::RtpHelper::rtcp_packets() const
```

Границы Ctags · строки 66–66

```
66 Возвращает rtcp_packets_
```

<a id="sym-2004862"></a>

## cricket::RtpHelper::SendRtp

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 68 · function

```
bool cricket::RtpHelper::SendRtp(const void * data,size_t len,const rtc::PacketOptions & options)
```

AST · строки 68–77

```
71 Если (!sending_)
72   Возвращает false
74 Объявляет — rtc::CopyOnWriteBuffer packet(reinterpret_cast<const uint8_t*>(data), len, kMaxRtpPacketLen);
76 Возвращает Base::SendPacket(&packet, options)
```

<a id="sym-2004863"></a>

## cricket::RtpHelper::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 78 · function

```
bool cricket::RtpHelper::SendRtcp(const void * data,size_t len)
```

AST · строки 78–82

```
79 Объявляет — rtc::CopyOnWriteBuffer packet(reinterpret_cast<const uint8_t*>(data), len, kMaxRtpPacketLen);
81 Возвращает Base::SendRtcp(&packet, rtc::PacketOptions())
```

<a id="sym-2004864"></a>

## cricket::RtpHelper::CheckRtp

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 84 · function

```
bool cricket::RtpHelper::CheckRtp(const void * data,size_t len)
```

AST · строки 84–92

```
85 Объявляет — bool success = !rtp_packets_.empty();
86 Если (success)
87   Объявляет — std::string packet = rtp_packets_.front();
88   Вызывает rtp_packets_.pop_front()
89   Записывает в success значение (packet == std::string(static_cast<const char*>(data), len))
91 Возвращает success
```

<a id="sym-2004865"></a>

## cricket::RtpHelper::CheckRtcp

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 93 · function

```
bool cricket::RtpHelper::CheckRtcp(const void * data,size_t len)
```

AST · строки 93–101

```
94 Объявляет — bool success = !rtcp_packets_.empty();
95 Если (success)
96   Объявляет — std::string packet = rtcp_packets_.front();
97   Вызывает rtcp_packets_.pop_front()
98   Записывает в success значение (packet == std::string(static_cast<const char*>(data), len))
100 Возвращает success
```

<a id="sym-2004866"></a>

## cricket::RtpHelper::CheckNoRtp

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 102 · function

```
bool cricket::RtpHelper::CheckNoRtp()
```

Возвращает результат rtp_packets_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает rtp_packets_.empty()
```

<a id="sym-2004867"></a>

## cricket::RtpHelper::CheckNoRtcp

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 103 · function

```
bool cricket::RtpHelper::CheckNoRtcp()
```

Возвращает результат rtcp_packets_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает rtcp_packets_.empty()
```

<a id="sym-2004868"></a>

## cricket::RtpHelper::set_fail_set_send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 104 · function

```
void cricket::RtpHelper::set_fail_set_send_codecs(bool fail)
```

Выполняет присваивание fail_set_send_codecs_ из fail. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в fail_set_send_codecs_ значение fail
```

<a id="sym-2004869"></a>

## cricket::RtpHelper::set_fail_set_recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 105 · function

```
void cricket::RtpHelper::set_fail_set_recv_codecs(bool fail)
```

Выполняет присваивание fail_set_recv_codecs_ из fail. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в fail_set_recv_codecs_ значение fail
```

<a id="sym-2004870"></a>

## cricket::RtpHelper::AddSendStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 106 · function

```
bool cricket::RtpHelper::AddSendStream(const StreamParams & sp)
```

AST · строки 106–114

```
107 Если (absl::c_linear_search(send_streams_, sp))
108   Возвращает false
110 Вызывает send_streams_.push_back(sp)
111 Записывает в rtp_send_parameters_[sp.first_ssrc()] значение CreateRtpParametersWithEncodings(sp)
113 Возвращает true
```

<a id="sym-2004871"></a>

## cricket::RtpHelper::RemoveSendStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 115 · function

```
bool cricket::RtpHelper::RemoveSendStream(uint32_t ssrc)
```

AST · строки 115–121

```
116 Объявляет — auto parameters_iterator = rtp_send_parameters_.find(ssrc);
117 Если (parameters_iterator != rtp_send_parameters_.end())
118   Вызывает rtp_send_parameters_.erase(parameters_iterator)
120 Возвращает RemoveStreamBySsrc(&send_streams_, ssrc)
```

<a id="sym-2004872"></a>

## cricket::RtpHelper::ResetUnsignaledRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 122 · function

```
void cricket::RtpHelper::ResetUnsignaledRecvStream()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-2004873"></a>

## cricket::RtpHelper::OnDemuxerCriteriaUpdatePending

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 123 · function

```
void cricket::RtpHelper::OnDemuxerCriteriaUpdatePending()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-2004874"></a>

## cricket::RtpHelper::OnDemuxerCriteriaUpdateComplete

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 124 · function

```
void cricket::RtpHelper::OnDemuxerCriteriaUpdateComplete()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-2004875"></a>

## cricket::RtpHelper::AddRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 126 · function

```
bool cricket::RtpHelper::AddRecvStream(const StreamParams & sp)
```

AST · строки 126–134

```
127 Если (absl::c_linear_search(receive_streams_, sp))
128   Возвращает false
130 Вызывает receive_streams_.push_back(sp)
131 Записывает в rtp_receive_parameters_[sp.first_ssrc()] значение CreateRtpParametersWithEncodings(sp)
133 Возвращает true
```

<a id="sym-2004876"></a>

## cricket::RtpHelper::RemoveRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 135 · function

```
bool cricket::RtpHelper::RemoveRecvStream(uint32_t ssrc)
```

AST · строки 135–141

```
136 Объявляет — auto parameters_iterator = rtp_receive_parameters_.find(ssrc);
137 Если (parameters_iterator != rtp_receive_parameters_.end())
138   Вызывает rtp_receive_parameters_.erase(parameters_iterator)
140 Возвращает RemoveStreamBySsrc(&receive_streams_, ssrc)
```

<a id="sym-2004877"></a>

## cricket::RtpHelper::GetRtpSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 143 · function

```
webrtc::RtpParameters cricket::RtpHelper::GetRtpSendParameters(uint32_t ssrc) const
```

AST · строки 143–149

```
144 Объявляет — auto parameters_iterator = rtp_send_parameters_.find(ssrc);
145 Если (parameters_iterator != rtp_send_parameters_.end())
146   Возвращает parameters_iterator->second
148 Возвращает webrtc::RtpParameters()
```

<a id="sym-2004878"></a>

## cricket::RtpHelper::SetRtpSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 150 · function

```
webrtc::RTCError cricket::RtpHelper::SetRtpSendParameters(uint32_t ssrc,const webrtc::RtpParameters & parameters)
```

AST · строки 150–166

```
153 Объявляет — auto parameters_iterator = rtp_send_parameters_.find(ssrc);
154 Если (parameters_iterator != rtp_send_parameters_.end())
155   Объявляет — auto result = CheckRtpParametersInvalidModificationAndValues( parameters_iterator->second, parameters);
157   Если (!result.ok())
158     Возвращает result
160   Записывает в parameters_iterator->second значение parameters
161   Возвращает webrtc::RTCError::OK()
165 Возвращает webrtc::RTCError(webrtc::RTCErrorType::INTERNAL_ERROR)
```

<a id="sym-2004879"></a>

## cricket::RtpHelper::GetRtpReceiveParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 168 · function

```
webrtc::RtpParameters cricket::RtpHelper::GetRtpReceiveParameters(uint32_t ssrc) const
```

AST · строки 168–174

```
169 Объявляет — auto parameters_iterator = rtp_receive_parameters_.find(ssrc);
170 Если (parameters_iterator != rtp_receive_parameters_.end())
171   Возвращает parameters_iterator->second
173 Возвращает webrtc::RtpParameters()
```

<a id="sym-2004880"></a>

## cricket::RtpHelper::GetDefaultRtpReceiveParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 175 · function

```
webrtc::RtpParameters cricket::RtpHelper::GetDefaultRtpReceiveParameters() const
```

Возвращает результат webrtc::RtpParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–177

```
176 Возвращает webrtc::RtpParameters()
```

<a id="sym-2004881"></a>

## cricket::RtpHelper::IsStreamMuted

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 179 · function

```
bool cricket::RtpHelper::IsStreamMuted(uint32_t ssrc) const
```

AST · строки 179–187

```
180 Объявляет — bool ret = muted_streams_.find(ssrc) != muted_streams_.end();
182 Если (!ret && ssrc == 0 && !send_streams_.empty())
183   Возвращает muted_streams_.find(send_streams_[0].first_ssrc()) != muted_streams_.end()
186 Возвращает ret
```

<a id="sym-2004882"></a>

## cricket::RtpHelper::send_streams

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 188 · function

```
const std::vector<StreamParams> & cricket::RtpHelper::send_streams() const
```

Границы Ctags · строки 188–190

```
189 Возвращает send_streams_
```

<a id="sym-2004883"></a>

## cricket::RtpHelper::recv_streams

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 191 · function

```
const std::vector<StreamParams> & cricket::RtpHelper::recv_streams() const
```

Границы Ctags · строки 191–193

```
192 Возвращает receive_streams_
```

<a id="sym-2004884"></a>

## cricket::RtpHelper::HasRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 194 · function

```
bool cricket::RtpHelper::HasRecvStream(uint32_t ssrc) const
```

AST · строки 194–196

```
195 Возвращает GetStreamBySsrc(receive_streams_, ssrc) != nullptr
```

<a id="sym-2004885"></a>

## cricket::RtpHelper::HasSendStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 197 · function

```
bool cricket::RtpHelper::HasSendStream(uint32_t ssrc) const
```

AST · строки 197–199

```
198 Возвращает GetStreamBySsrc(send_streams_, ssrc) != nullptr
```

<a id="sym-2004886"></a>

## cricket::RtpHelper::send_ssrc

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 202 · function

```
uint32_t cricket::RtpHelper::send_ssrc() const
```

AST · строки 202–206

```
203 Если (send_streams_.empty())
204   Возвращает 0
205 Возвращает send_streams_[0].first_ssrc()
```

<a id="sym-2004887"></a>

## cricket::RtpHelper::rtcp_cname

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 210 · function

```
const std::string cricket::RtpHelper::rtcp_cname()
```

AST · строки 210–214

```
211 Если (send_streams_.empty())
212   Возвращает ""
213 Возвращает send_streams_[0].cname
```

<a id="sym-2004888"></a>

## cricket::RtpHelper::send_rtcp_parameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 215 · function

```
const RtcpParameters & cricket::RtpHelper::send_rtcp_parameters()
```

Границы Ctags · строки 215–215

```
215 Возвращает send_rtcp_parameters_
```

<a id="sym-2004889"></a>

## cricket::RtpHelper::recv_rtcp_parameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 216 · function

```
const RtcpParameters & cricket::RtpHelper::recv_rtcp_parameters()
```

Границы Ctags · строки 216–216

```
216 Возвращает recv_rtcp_parameters_
```

<a id="sym-2004890"></a>

## cricket::RtpHelper::ready_to_send

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 218 · function

```
bool cricket::RtpHelper::ready_to_send() const
```

AST · строки 218–218

```
218 Возвращает ready_to_send_
```

<a id="sym-2004891"></a>

## cricket::RtpHelper::transport_overhead_per_packet

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 220 · function

```
int cricket::RtpHelper::transport_overhead_per_packet() const
```

AST · строки 220–222

```
221 Возвращает transport_overhead_per_packet_
```

<a id="sym-2004892"></a>

## cricket::RtpHelper::last_network_route

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 224 · function

```
rtc::NetworkRoute cricket::RtpHelper::last_network_route() const
```

AST · строки 224–224

```
224 Возвращает last_network_route_
```

<a id="sym-2004893"></a>

## cricket::RtpHelper::num_network_route_changes

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 225 · function

```
int cricket::RtpHelper::num_network_route_changes() const
```

AST · строки 225–225

```
225 Возвращает num_network_route_changes_
```

<a id="sym-2004894"></a>

## cricket::RtpHelper::set_num_network_route_changes

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 226 · function

```
void cricket::RtpHelper::set_num_network_route_changes(int changes)
```

Выполняет присваивание num_network_route_changes_ из changes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–228

```
227 Записывает в num_network_route_changes_ значение changes
```

<a id="sym-2004895"></a>

## cricket::RtpHelper::OnRtcpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 230 · function

```
void cricket::RtpHelper::OnRtcpPacketReceived(rtc::CopyOnWriteBuffer * packet,int64_t packet_time_us)
```

AST · строки 230–233

```
232 Вызывает rtcp_packets_.push_back(std::string(packet->cdata<char>(), packet->size()))
```

<a id="sym-2004896"></a>

## cricket::RtpHelper::MuteStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 236 · function

```
bool cricket::RtpHelper::MuteStream(uint32_t ssrc,bool mute)
```

AST · строки 236–246

```
237 Если (!HasSendStream(ssrc) && ssrc != 0)
238   Возвращает false
240 Если (mute)
241   Вызывает muted_streams_.insert(ssrc)
242 Иначе
243   Вызывает muted_streams_.erase(ssrc)
245 Возвращает true
```

<a id="sym-2004897"></a>

## cricket::RtpHelper::set_sending

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 247 · function

```
bool cricket::RtpHelper::set_sending(bool send)
```

AST · строки 247–250

```
248 Записывает в sending_ значение send
249 Возвращает true
```

<a id="sym-2004898"></a>

## cricket::RtpHelper::set_playout

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 251 · function

```
void cricket::RtpHelper::set_playout(bool playout)
```

Выполняет присваивание playout_ из playout. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–251

```
251 Записывает в playout_ значение playout
```

<a id="sym-2004899"></a>

## cricket::RtpHelper::SetRecvRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 252 · function

```
bool cricket::RtpHelper::SetRecvRtpHeaderExtensions(const std::vector<RtpExtension> & extensions)
```

AST · строки 252–255

```
253 Записывает в recv_extensions_ значение extensions
254 Возвращает true
```

<a id="sym-2004900"></a>

## cricket::RtpHelper::SetSendExtmapAllowMixed

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 256 · function

```
bool cricket::RtpHelper::SetSendExtmapAllowMixed(bool extmap_allow_mixed)
```

AST · строки 256–261

```
257 Если (Base::ExtmapAllowMixed() != extmap_allow_mixed)
258   Вызывает Base::SetExtmapAllowMixed(extmap_allow_mixed)
260 Возвращает true
```

<a id="sym-2004901"></a>

## cricket::RtpHelper::SetSendRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 262 · function

```
bool cricket::RtpHelper::SetSendRtpHeaderExtensions(const std::vector<RtpExtension> & extensions)
```

AST · строки 262–265

```
263 Записывает в send_extensions_ значение extensions
264 Возвращает true
```

<a id="sym-2004902"></a>

## cricket::RtpHelper::set_send_rtcp_parameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 266 · function

```
void cricket::RtpHelper::set_send_rtcp_parameters(const RtcpParameters & params)
```

Выполняет присваивание send_rtcp_parameters_ из params. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–268

```
267 Записывает в send_rtcp_parameters_ значение params
```

<a id="sym-2004903"></a>

## cricket::RtpHelper::set_recv_rtcp_parameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 269 · function

```
void cricket::RtpHelper::set_recv_rtcp_parameters(const RtcpParameters & params)
```

Выполняет присваивание recv_rtcp_parameters_ из params. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 269–271

```
270 Записывает в recv_rtcp_parameters_ значение params
```

<a id="sym-2004904"></a>

## cricket::RtpHelper::OnPacketReceived

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 272 · function

```
void cricket::RtpHelper::OnPacketReceived(rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

AST · строки 272–275

```
274 Вызывает rtp_packets_.push_back(std::string(packet.cdata<char>(), packet.size()))
```

<a id="sym-2004905"></a>

## cricket::RtpHelper::OnPacketSent

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 276 · function

```
void cricket::RtpHelper::OnPacketSent(const rtc::SentPacket & sent_packet)
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-2004906"></a>

## cricket::RtpHelper::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 277 · function

```
void cricket::RtpHelper::OnReadyToSend(bool ready)
```

Выполняет присваивание ready_to_send_ из ready. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–277

```
277 Записывает в ready_to_send_ значение ready
```

<a id="sym-2004907"></a>

## cricket::RtpHelper::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 278 · function

```
void cricket::RtpHelper::OnNetworkRouteChanged(absl::string_view transport_name,const rtc::NetworkRoute & network_route)
```

AST · строки 278–283

```
280 Записывает в last_network_route_ значение network_route
281 Операция — ++num_network_route_changes_
282 Записывает в transport_overhead_per_packet_ значение network_route.packet_overhead
```

<a id="sym-2004908"></a>

## cricket::RtpHelper::fail_set_send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 284 · function

```
bool cricket::RtpHelper::fail_set_send_codecs() const
```

AST · строки 284–284

```
284 Возвращает fail_set_send_codecs_
```

<a id="sym-2004909"></a>

## cricket::RtpHelper::fail_set_recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 285 · function

```
bool cricket::RtpHelper::fail_set_recv_codecs() const
```

AST · строки 285–285

```
285 Возвращает fail_set_recv_codecs_
```

<a id="sym-2004910"></a>

## cricket::FakeVoiceMediaChannel::DtmfInfo::DtmfInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 317 · prototype

```
cricket::FakeVoiceMediaChannel::DtmfInfo::DtmfInfo(uint32_t ssrc,int event_code,int duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004911"></a>

## cricket::FakeVoiceMediaChannel::FakeVoiceMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 322 · prototype

```
cricket::FakeVoiceMediaChannel::FakeVoiceMediaChannel(FakeVoiceEngine * engine,const AudioOptions & options,webrtc::TaskQueueBase * network_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004912"></a>

## cricket::FakeVoiceMediaChannel::~FakeVoiceMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 325 · prototype

```
cricket::FakeVoiceMediaChannel::~FakeVoiceMediaChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004913"></a>

## cricket::FakeVoiceMediaChannel::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 326 · prototype

```
const std::vector<AudioCodec> & cricket::FakeVoiceMediaChannel::recv_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004914"></a>

## cricket::FakeVoiceMediaChannel::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 327 · prototype

```
const std::vector<AudioCodec> & cricket::FakeVoiceMediaChannel::send_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004915"></a>

## cricket::FakeVoiceMediaChannel::codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 328 · prototype

```
const std::vector<AudioCodec> & cricket::FakeVoiceMediaChannel::codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004916"></a>

## cricket::FakeVoiceMediaChannel::dtmf_info_queue

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 329 · prototype

```
const std::vector<DtmfInfo> & cricket::FakeVoiceMediaChannel::dtmf_info_queue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004917"></a>

## cricket::FakeVoiceMediaChannel::options

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 330 · prototype

```
const AudioOptions & cricket::FakeVoiceMediaChannel::options() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004918"></a>

## cricket::FakeVoiceMediaChannel::max_bps

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 331 · prototype

```
int cricket::FakeVoiceMediaChannel::max_bps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004919"></a>

## cricket::FakeVoiceMediaChannel::SetSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 332 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetSendParameters(const AudioSendParameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004920"></a>

## cricket::FakeVoiceMediaChannel::SetRecvParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 334 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetRecvParameters(const AudioRecvParameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004921"></a>

## cricket::FakeVoiceMediaChannel::SetPlayout

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 336 · prototype

```
void cricket::FakeVoiceMediaChannel::SetPlayout(bool playout)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004922"></a>

## cricket::FakeVoiceMediaChannel::SetSend

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 337 · prototype

```
void cricket::FakeVoiceMediaChannel::SetSend(bool send)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004923"></a>

## cricket::FakeVoiceMediaChannel::SetAudioSend

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 338 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetAudioSend(uint32_t ssrc,bool enable,const AudioOptions * options,AudioSource * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004924"></a>

## cricket::FakeVoiceMediaChannel::HasSource

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 343 · prototype

```
bool cricket::FakeVoiceMediaChannel::HasSource(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004925"></a>

## cricket::FakeVoiceMediaChannel::AddRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 345 · prototype

```
bool cricket::FakeVoiceMediaChannel::AddRecvStream(const StreamParams & sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004926"></a>

## cricket::FakeVoiceMediaChannel::RemoveRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 346 · prototype

```
bool cricket::FakeVoiceMediaChannel::RemoveRecvStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004927"></a>

## cricket::FakeVoiceMediaChannel::CanInsertDtmf

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 348 · prototype

```
bool cricket::FakeVoiceMediaChannel::CanInsertDtmf()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004928"></a>

## cricket::FakeVoiceMediaChannel::InsertDtmf

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 349 · prototype

```
bool cricket::FakeVoiceMediaChannel::InsertDtmf(uint32_t ssrc,int event_code,int duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004929"></a>

## cricket::FakeVoiceMediaChannel::SetOutputVolume

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 351 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetOutputVolume(uint32_t ssrc,double volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004930"></a>

## cricket::FakeVoiceMediaChannel::SetDefaultOutputVolume

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 352 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetDefaultOutputVolume(double volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004931"></a>

## cricket::FakeVoiceMediaChannel::GetOutputVolume

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 354 · prototype

```
bool cricket::FakeVoiceMediaChannel::GetOutputVolume(uint32_t ssrc,double * volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004932"></a>

## cricket::FakeVoiceMediaChannel::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 356 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetBaseMinimumPlayoutDelayMs(uint32_t ssrc,int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004933"></a>

## cricket::FakeVoiceMediaChannel::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 357 · prototype

```
absl::optional<int> cricket::FakeVoiceMediaChannel::GetBaseMinimumPlayoutDelayMs(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004934"></a>

## cricket::FakeVoiceMediaChannel::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 360 · prototype

```
bool cricket::FakeVoiceMediaChannel::GetStats(VoiceMediaInfo * info,bool get_and_clear_legacy_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004935"></a>

## cricket::FakeVoiceMediaChannel::SetRawAudioSink

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 362 · prototype

```
void cricket::FakeVoiceMediaChannel::SetRawAudioSink(uint32_t ssrc,std::unique_ptr<webrtc::AudioSinkInterface> sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004936"></a>

## cricket::FakeVoiceMediaChannel::SetDefaultRawAudioSink

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 365 · prototype

```
void cricket::FakeVoiceMediaChannel::SetDefaultRawAudioSink(std::unique_ptr<webrtc::AudioSinkInterface> sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004937"></a>

## cricket::FakeVoiceMediaChannel::GetSources

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 368 · prototype

```
std::vector<webrtc::RtpSource> cricket::FakeVoiceMediaChannel::GetSources(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004938"></a>

## cricket::FakeVoiceMediaChannel::VoiceChannelAudioSink::VoiceChannelAudioSink

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 373 · prototype

```
cricket::FakeVoiceMediaChannel::VoiceChannelAudioSink::VoiceChannelAudioSink(AudioSource * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004939"></a>

## cricket::FakeVoiceMediaChannel::VoiceChannelAudioSink::OnData

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 375 · prototype

```
void cricket::FakeVoiceMediaChannel::VoiceChannelAudioSink::OnData(const void * audio_data,int bits_per_sample,int sample_rate,size_t number_of_channels,size_t number_of_frames,absl::optional<int64_t> absolute_capture_timestamp_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004940"></a>

## cricket::FakeVoiceMediaChannel::VoiceChannelAudioSink::OnClose

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 381 · prototype

```
void cricket::FakeVoiceMediaChannel::VoiceChannelAudioSink::OnClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004941"></a>

## cricket::FakeVoiceMediaChannel::VoiceChannelAudioSink::NumPreferredChannels

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 382 · function

```
int cricket::FakeVoiceMediaChannel::VoiceChannelAudioSink::NumPreferredChannels() const
```

AST · строки 382–382

```
382 Возвращает -1
```

<a id="sym-2004942"></a>

## cricket::FakeVoiceMediaChannel::VoiceChannelAudioSink::source

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 383 · prototype

```
AudioSource * cricket::FakeVoiceMediaChannel::VoiceChannelAudioSink::source() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004943"></a>

## cricket::FakeVoiceMediaChannel::SetRecvCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 389 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetRecvCodecs(const std::vector<AudioCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004944"></a>

## cricket::FakeVoiceMediaChannel::SetSendCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 390 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetSendCodecs(const std::vector<AudioCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004945"></a>

## cricket::FakeVoiceMediaChannel::SetMaxSendBandwidth

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 391 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetMaxSendBandwidth(int bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004946"></a>

## cricket::FakeVoiceMediaChannel::SetOptions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 392 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetOptions(const AudioOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004947"></a>

## cricket::FakeVoiceMediaChannel::SetLocalSource

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 393 · prototype

```
bool cricket::FakeVoiceMediaChannel::SetLocalSource(uint32_t ssrc,AudioSource * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004948"></a>

## cricket::CompareDtmfInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 408 · prototype

```
bool cricket::CompareDtmfInfo(const FakeVoiceMediaChannel::DtmfInfo & info,uint32_t ssrc,int event_code,int duration)
```

Комментарий исходника

```
A helper function to compare the FakeVoiceMediaChannel::DtmfInfo.
```

<a id="sym-2004949"></a>

## cricket::FakeVideoMediaChannel::FakeVideoMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 415 · prototype

```
cricket::FakeVideoMediaChannel::FakeVideoMediaChannel(FakeVideoEngine * engine,const VideoOptions & options,webrtc::TaskQueueBase * network_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004950"></a>

## cricket::FakeVideoMediaChannel::~FakeVideoMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 419 · prototype

```
cricket::FakeVideoMediaChannel::~FakeVideoMediaChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004951"></a>

## cricket::FakeVideoMediaChannel::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 421 · prototype

```
const std::vector<VideoCodec> & cricket::FakeVideoMediaChannel::recv_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004952"></a>

## cricket::FakeVideoMediaChannel::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 422 · prototype

```
const std::vector<VideoCodec> & cricket::FakeVideoMediaChannel::send_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004953"></a>

## cricket::FakeVideoMediaChannel::codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 423 · prototype

```
const std::vector<VideoCodec> & cricket::FakeVideoMediaChannel::codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004954"></a>

## cricket::FakeVideoMediaChannel::rendering

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 424 · prototype

```
bool cricket::FakeVideoMediaChannel::rendering() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004955"></a>

## cricket::FakeVideoMediaChannel::options

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 425 · prototype

```
const VideoOptions & cricket::FakeVideoMediaChannel::options() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004956"></a>

## cricket::FakeVideoMediaChannel::sinks

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 427 · prototype

```
const std::map<uint32_t,rtc::VideoSinkInterface<webrtc::VideoFrame> * > & cricket::FakeVideoMediaChannel::sinks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004957"></a>

## cricket::FakeVideoMediaChannel::max_bps

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 428 · prototype

```
int cricket::FakeVideoMediaChannel::max_bps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004958"></a>

## cricket::FakeVideoMediaChannel::SetSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 429 · prototype

```
bool cricket::FakeVideoMediaChannel::SetSendParameters(const VideoSendParameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004959"></a>

## cricket::FakeVideoMediaChannel::SetRecvParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 430 · prototype

```
bool cricket::FakeVideoMediaChannel::SetRecvParameters(const VideoRecvParameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004960"></a>

## cricket::FakeVideoMediaChannel::AddSendStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 431 · prototype

```
bool cricket::FakeVideoMediaChannel::AddSendStream(const StreamParams & sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004961"></a>

## cricket::FakeVideoMediaChannel::RemoveSendStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 432 · prototype

```
bool cricket::FakeVideoMediaChannel::RemoveSendStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004962"></a>

## cricket::FakeVideoMediaChannel::GetSendCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 434 · prototype

```
bool cricket::FakeVideoMediaChannel::GetSendCodec(VideoCodec * send_codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004963"></a>

## cricket::FakeVideoMediaChannel::SetSink

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 435 · prototype

```
bool cricket::FakeVideoMediaChannel::SetSink(uint32_t ssrc,rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004964"></a>

## cricket::FakeVideoMediaChannel::SetDefaultSink

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 437 · prototype

```
void cricket::FakeVideoMediaChannel::SetDefaultSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004965"></a>

## cricket::FakeVideoMediaChannel::HasSink

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 439 · prototype

```
bool cricket::FakeVideoMediaChannel::HasSink(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004966"></a>

## cricket::FakeVideoMediaChannel::SetSend

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 441 · prototype

```
bool cricket::FakeVideoMediaChannel::SetSend(bool send)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004967"></a>

## cricket::FakeVideoMediaChannel::SetVideoSend

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 442 · prototype

```
bool cricket::FakeVideoMediaChannel::SetVideoSend(uint32_t ssrc,const VideoOptions * options,rtc::VideoSourceInterface<webrtc::VideoFrame> * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004968"></a>

## cricket::FakeVideoMediaChannel::HasSource

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 447 · prototype

```
bool cricket::FakeVideoMediaChannel::HasSource(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004969"></a>

## cricket::FakeVideoMediaChannel::AddRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 448 · prototype

```
bool cricket::FakeVideoMediaChannel::AddRecvStream(const StreamParams & sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004970"></a>

## cricket::FakeVideoMediaChannel::RemoveRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 449 · prototype

```
bool cricket::FakeVideoMediaChannel::RemoveRecvStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004971"></a>

## cricket::FakeVideoMediaChannel::FillBitrateInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 451 · prototype

```
void cricket::FakeVideoMediaChannel::FillBitrateInfo(BandwidthEstimationInfo * bwe_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004972"></a>

## cricket::FakeVideoMediaChannel::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 452 · prototype

```
bool cricket::FakeVideoMediaChannel::GetStats(VideoMediaInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004973"></a>

## cricket::FakeVideoMediaChannel::GetSources

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 454 · prototype

```
std::vector<webrtc::RtpSource> cricket::FakeVideoMediaChannel::GetSources(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004974"></a>

## cricket::FakeVideoMediaChannel::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 456 · prototype

```
bool cricket::FakeVideoMediaChannel::SetBaseMinimumPlayoutDelayMs(uint32_t ssrc,int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004975"></a>

## cricket::FakeVideoMediaChannel::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 457 · prototype

```
absl::optional<int> cricket::FakeVideoMediaChannel::GetBaseMinimumPlayoutDelayMs(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004976"></a>

## cricket::FakeVideoMediaChannel::SetRecordableEncodedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 460 · prototype

```
void cricket::FakeVideoMediaChannel::SetRecordableEncodedFrameCallback(uint32_t ssrc,std::function<void (const webrtc::RecordableEncodedFrame &)> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004977"></a>

## cricket::FakeVideoMediaChannel::ClearRecordableEncodedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 464 · prototype

```
void cricket::FakeVideoMediaChannel::ClearRecordableEncodedFrameCallback(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004978"></a>

## cricket::FakeVideoMediaChannel::RequestRecvKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 465 · prototype

```
void cricket::FakeVideoMediaChannel::RequestRecvKeyFrame(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004979"></a>

## cricket::FakeVideoMediaChannel::GenerateSendKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 466 · prototype

```
void cricket::FakeVideoMediaChannel::GenerateSendKeyFrame(uint32_t ssrc,const std::vector<std::string> & rids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004980"></a>

## cricket::FakeVideoMediaChannel::SetRecvCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 470 · prototype

```
bool cricket::FakeVideoMediaChannel::SetRecvCodecs(const std::vector<VideoCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004981"></a>

## cricket::FakeVideoMediaChannel::SetSendCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 471 · prototype

```
bool cricket::FakeVideoMediaChannel::SetSendCodecs(const std::vector<VideoCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004982"></a>

## cricket::FakeVideoMediaChannel::SetOptions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 472 · prototype

```
bool cricket::FakeVideoMediaChannel::SetOptions(const VideoOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004983"></a>

## cricket::FakeVideoMediaChannel::SetMaxSendBandwidth

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 473 · prototype

```
bool cricket::FakeVideoMediaChannel::SetMaxSendBandwidth(int bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004984"></a>

## cricket::FakeVoiceEngine::FakeVoiceEngine

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 487 · prototype

```
cricket::FakeVoiceEngine::FakeVoiceEngine()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004985"></a>

## cricket::FakeVoiceEngine::Init

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 488 · prototype

```
void cricket::FakeVoiceEngine::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004986"></a>

## cricket::FakeVoiceEngine::GetAudioState

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 489 · prototype

```
rtc::scoped_refptr<webrtc::AudioState> cricket::FakeVoiceEngine::GetAudioState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004987"></a>

## cricket::FakeVoiceEngine::CreateMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 491 · prototype

```
VoiceMediaChannel * cricket::FakeVoiceEngine::CreateMediaChannel(webrtc::Call * call,const MediaConfig & config,const AudioOptions & options,const webrtc::CryptoOptions & crypto_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004988"></a>

## cricket::FakeVoiceEngine::GetChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 496 · prototype

```
FakeVoiceMediaChannel * cricket::FakeVoiceEngine::GetChannel(size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004989"></a>

## cricket::FakeVoiceEngine::UnregisterChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 497 · prototype

```
void cricket::FakeVoiceEngine::UnregisterChannel(VoiceMediaChannel * channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004990"></a>

## cricket::FakeVoiceEngine::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 501 · prototype

```
const std::vector<AudioCodec> & cricket::FakeVoiceEngine::send_codecs() const
```

Комментарий исходника

```
TODO(ossu): For proper testing, These should either individually settable
or the voice engine should reference mockable factories.
```

<a id="sym-2004991"></a>

## cricket::FakeVoiceEngine::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 502 · prototype

```
const std::vector<AudioCodec> & cricket::FakeVoiceEngine::recv_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004992"></a>

## cricket::FakeVoiceEngine::SetCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 503 · prototype

```
void cricket::FakeVoiceEngine::SetCodecs(const std::vector<AudioCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004993"></a>

## cricket::FakeVoiceEngine::SetRecvCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 504 · prototype

```
void cricket::FakeVoiceEngine::SetRecvCodecs(const std::vector<AudioCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004994"></a>

## cricket::FakeVoiceEngine::SetSendCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 505 · prototype

```
void cricket::FakeVoiceEngine::SetSendCodecs(const std::vector<AudioCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004995"></a>

## cricket::FakeVoiceEngine::GetInputLevel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 506 · prototype

```
int cricket::FakeVoiceEngine::GetInputLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004996"></a>

## cricket::FakeVoiceEngine::StartAecDump

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 507 · prototype

```
bool cricket::FakeVoiceEngine::StartAecDump(webrtc::FileWrapper file,int64_t max_size_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2004997"></a>

## cricket::FakeVoiceEngine::StopAecDump

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 508 · prototype

```
void cricket::FakeVoiceEngine::StopAecDump()
```

Реализация для этой записи пока не установлена.

<a id="sym-2004998"></a>

## cricket::FakeVoiceEngine::GetRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 509 · prototype

```
std::vector<webrtc::RtpHeaderExtensionCapability> cricket::FakeVoiceEngine::GetRtpHeaderExtensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2004999"></a>

## cricket::FakeVoiceEngine::SetRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 511 · prototype

```
void cricket::FakeVoiceEngine::SetRtpHeaderExtensions(std::vector<webrtc::RtpHeaderExtensionCapability> header_extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005000"></a>

## cricket::FakeVideoEngine::FakeVideoEngine

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 526 · prototype

```
cricket::FakeVideoEngine::FakeVideoEngine()
```

Реализация для этой записи пока не установлена.

