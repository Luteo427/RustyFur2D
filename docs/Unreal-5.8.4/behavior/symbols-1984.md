# Записи 1983001–1984000

[По модулям](README.md) · [Предыдущий том](symbols-1983.md) · [Следующий том](symbols-1985.md)

<a id="sym-1983001"></a>

## webrtc::DataChannelInterface::maxRetransmitsOpt

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 154 · prototype

```
absl::optional<int> webrtc::DataChannelInterface::maxRetransmitsOpt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983002"></a>

## webrtc::DataChannelInterface::maxPacketLifeTime

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 155 · prototype

```
absl::optional<int> webrtc::DataChannelInterface::maxPacketLifeTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983003"></a>

## webrtc::DataChannelInterface::protocol

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 156 · prototype

```
std::string webrtc::DataChannelInterface::protocol() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983004"></a>

## webrtc::DataChannelInterface::negotiated

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 157 · prototype

```
bool webrtc::DataChannelInterface::negotiated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983005"></a>

## webrtc::DataChannelInterface::id

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 162 · prototype

```
int webrtc::DataChannelInterface::id() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983006"></a>

## webrtc::DataChannelInterface::priority

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 163 · function

```
Priority webrtc::DataChannelInterface::priority() const
```

AST · строки 163–163

```
163 Возвращает Priority::kLow
```

<a id="sym-1983007"></a>

## webrtc::DataChannelInterface::state

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 164 · prototype

```
DataState webrtc::DataChannelInterface::state() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983008"></a>

## webrtc::DataChannelInterface::error

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 168 · function

```
RTCError webrtc::DataChannelInterface::error() const
```

Возвращает результат RTCError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает RTCError()
```

<a id="sym-1983009"></a>

## webrtc::DataChannelInterface::messages_sent

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 169 · prototype

```
uint32_t webrtc::DataChannelInterface::messages_sent() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983010"></a>

## webrtc::DataChannelInterface::bytes_sent

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 170 · prototype

```
uint64_t webrtc::DataChannelInterface::bytes_sent() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983011"></a>

## webrtc::DataChannelInterface::messages_received

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 171 · prototype

```
uint32_t webrtc::DataChannelInterface::messages_received() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983012"></a>

## webrtc::DataChannelInterface::bytes_received

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 172 · prototype

```
uint64_t webrtc::DataChannelInterface::bytes_received() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983013"></a>

## webrtc::DataChannelInterface::buffered_amount

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 178 · prototype

```
uint64_t webrtc::DataChannelInterface::buffered_amount() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983014"></a>

## webrtc::DataChannelInterface::Close

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 182 · prototype

```
void webrtc::DataChannelInterface::Close()
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983015"></a>

## webrtc::DataChannelInterface::Send

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 190 · prototype

```
bool webrtc::DataChannelInterface::Send(const DataBuffer & buffer)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983016"></a>

## webrtc::DataChannelInterface::MaxSendQueueSize

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 194 · prototype

```
uint64_t webrtc::DataChannelInterface::MaxSendQueueSize()
```

Комментарий исходника

```
Amount of bytes that can be queued for sending on the data channel.
Those are bytes that have not yet been processed at the SCTP level.
```

<a id="sym-1983017"></a>

## webrtc::DataChannelInterface::~DataChannelInterface

Source/ThirdParty/WebRTC/5414/Include/api/data_channel_interface.h, строка 197 · prototype

```
webrtc::DataChannelInterface::~DataChannelInterface()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983018"></a>

## webrtc::DtlsTransportInformation::DtlsTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 48 · prototype

```
webrtc::DtlsTransportInformation::DtlsTransportInformation()
```

Вхождение вызова · строки 48–48

```
48 В теле другой функции вызывается DtlsTransportInformation(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983019"></a>

## webrtc::DtlsTransportInformation::DtlsTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 49 · prototype

```
webrtc::DtlsTransportInformation::DtlsTransportInformation(DtlsTransportState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983020"></a>

## webrtc::DtlsTransportInformation::DtlsTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 50 · prototype

```
webrtc::DtlsTransportInformation::DtlsTransportInformation(DtlsTransportState state,absl::optional<DtlsTransportTlsRole> role,absl::optional<int> tls_version,absl::optional<int> ssl_cipher_suite,absl::optional<int> srtp_cipher_suite,std::unique_ptr<rtc::SSLCertChain> remote_ssl_certificates)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983021"></a>

## webrtc::DtlsTransportInformation::DtlsTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 58 · prototype

```
webrtc::DtlsTransportInformation::DtlsTransportInformation(DtlsTransportState state,absl::optional<int> tls_version,absl::optional<int> ssl_cipher_suite,absl::optional<int> srtp_cipher_suite,std::unique_ptr<rtc::SSLCertChain> remote_ssl_certificates)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983022"></a>

## webrtc::DtlsTransportInformation::DtlsTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 66 · prototype

```
webrtc::DtlsTransportInformation::DtlsTransportInformation(const DtlsTransportInformation & c)
```

Комментарий исходника

```
Copy and assign
```

<a id="sym-1983023"></a>

## webrtc::DtlsTransportInformation::operator =

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 67 · prototype

```
DtlsTransportInformation & webrtc::DtlsTransportInformation::operator =(const DtlsTransportInformation & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983024"></a>

## webrtc::DtlsTransportInformation::DtlsTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 69 · prototype

```
webrtc::DtlsTransportInformation::DtlsTransportInformation(DtlsTransportInformation && other)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983025"></a>

## webrtc::DtlsTransportInformation::operator =

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 70 · prototype

```
DtlsTransportInformation & webrtc::DtlsTransportInformation::operator =(DtlsTransportInformation && other)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983026"></a>

## webrtc::DtlsTransportInformation::state

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 73 · function

```
DtlsTransportState webrtc::DtlsTransportInformation::state() const
```

AST · строки 73–73

```
73 Возвращает state_
```

<a id="sym-1983027"></a>

## webrtc::DtlsTransportInformation::role

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 74 · function

```
absl::optional<DtlsTransportTlsRole> webrtc::DtlsTransportInformation::role() const
```

AST · строки 74–74

```
74 Возвращает role_
```

<a id="sym-1983028"></a>

## webrtc::DtlsTransportInformation::tls_version

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 75 · function

```
absl::optional<int> webrtc::DtlsTransportInformation::tls_version() const
```

AST · строки 75–75

```
75 Возвращает tls_version_
```

<a id="sym-1983029"></a>

## webrtc::DtlsTransportInformation::ssl_cipher_suite

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 76 · function

```
absl::optional<int> webrtc::DtlsTransportInformation::ssl_cipher_suite() const
```

AST · строки 76–76

```
76 Возвращает ssl_cipher_suite_
```

<a id="sym-1983030"></a>

## webrtc::DtlsTransportInformation::srtp_cipher_suite

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 77 · function

```
absl::optional<int> webrtc::DtlsTransportInformation::srtp_cipher_suite() const
```

AST · строки 77–77

```
77 Возвращает srtp_cipher_suite_
```

<a id="sym-1983031"></a>

## webrtc::DtlsTransportInformation::remote_ssl_certificates

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 79 · function

```
const rtc::SSLCertChain * webrtc::DtlsTransportInformation::remote_ssl_certificates() const
```

Возвращает результат remote_ssl_certificates_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает remote_ssl_certificates_.get()
```

<a id="sym-1983032"></a>

## webrtc::DtlsTransportObserverInterface::OnStateChange

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 96 · prototype

```
void webrtc::DtlsTransportObserverInterface::OnStateChange(DtlsTransportInformation info)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983033"></a>

## webrtc::DtlsTransportObserverInterface::OnError

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 99 · prototype

```
void webrtc::DtlsTransportObserverInterface::OnError(RTCError error)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983034"></a>

## webrtc::DtlsTransportObserverInterface::~DtlsTransportObserverInterface

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 102 · prototype

```
webrtc::DtlsTransportObserverInterface::~DtlsTransportObserverInterface()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983035"></a>

## webrtc::DtlsTransportInterface::ice_transport

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 113 · prototype

```
rtc::scoped_refptr<IceTransportInterface> webrtc::DtlsTransportInterface::ice_transport()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983036"></a>

## webrtc::DtlsTransportInterface::Information

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 116 · prototype

```
DtlsTransportInformation webrtc::DtlsTransportInterface::Information()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983037"></a>

## webrtc::DtlsTransportInterface::RegisterObserver

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 118 · prototype

```
void webrtc::DtlsTransportInterface::RegisterObserver(DtlsTransportObserverInterface * observer)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983038"></a>

## webrtc::DtlsTransportInterface::UnregisterObserver

Source/ThirdParty/WebRTC/5414/Include/api/dtls_transport_interface.h, строка 119 · prototype

```
void webrtc::DtlsTransportInterface::UnregisterObserver()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983039"></a>

## webrtc::DtmfSenderObserverInterface::OnToneChange

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 31 · function

```
void webrtc::DtmfSenderObserverInterface::OnToneChange(const std::string & tone,const std::string & tone_buffer)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-1983040"></a>

## webrtc::DtmfSenderObserverInterface::OnToneChange

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 36 · function

```
void webrtc::DtmfSenderObserverInterface::OnToneChange(const std::string & tone)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1983041"></a>

## webrtc::DtmfSenderObserverInterface::~DtmfSenderObserverInterface

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 39 · prototype

```
webrtc::DtmfSenderObserverInterface::~DtmfSenderObserverInterface()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983042"></a>

## webrtc::DtmfSenderInterface::RegisterObserver

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 53 · prototype

```
void webrtc::DtmfSenderInterface::RegisterObserver(DtmfSenderObserverInterface * observer)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983043"></a>

## webrtc::DtmfSenderInterface::UnregisterObserver

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 54 · prototype

```
void webrtc::DtmfSenderInterface::UnregisterObserver()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983044"></a>

## webrtc::DtmfSenderInterface::CanInsertDtmf

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 59 · prototype

```
bool webrtc::DtmfSenderInterface::CanInsertDtmf()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983045"></a>

## webrtc::DtmfSenderInterface::InsertDtmf

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 86 · function

```
bool webrtc::DtmfSenderInterface::InsertDtmf(const std::string & tones,int duration,int inter_tone_gap)
```

Возвращает результат InsertDtmf с аргументами tones, duration, inter_tone_gap, kDtmfDefaultCommaDelayMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–91

```
89 Возвращает InsertDtmf(tones, duration, inter_tone_gap, kDtmfDefaultCommaDelayMs)
```

<a id="sym-1983046"></a>

## webrtc::DtmfSenderInterface::InsertDtmf

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 92 · function

```
bool webrtc::DtmfSenderInterface::InsertDtmf(const std::string & tones,int duration,int inter_tone_gap,int comma_delay)
```

Возвращает результат InsertDtmf с аргументами tones, duration, inter_tone_gap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–99

```
98 Возвращает InsertDtmf(tones, duration, inter_tone_gap)
```

<a id="sym-1983047"></a>

## webrtc::DtmfSenderInterface::tones

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 102 · prototype

```
std::string webrtc::DtmfSenderInterface::tones() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983048"></a>

## webrtc::DtmfSenderInterface::duration

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 107 · prototype

```
int webrtc::DtmfSenderInterface::duration() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983049"></a>

## webrtc::DtmfSenderInterface::inter_tone_gap

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 112 · prototype

```
int webrtc::DtmfSenderInterface::inter_tone_gap() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983050"></a>

## webrtc::DtmfSenderInterface::comma_delay

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 117 · function

```
int webrtc::DtmfSenderInterface::comma_delay() const
```

AST · строки 117–117

```
117 Возвращает kDtmfDefaultCommaDelayMs
```

<a id="sym-1983051"></a>

## webrtc::DtmfSenderInterface::~DtmfSenderInterface

Source/ThirdParty/WebRTC/5414/Include/api/dtmf_sender_interface.h, строка 120 · prototype

```
webrtc::DtmfSenderInterface::~DtmfSenderInterface()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983052"></a>

## webrtc::VCMProtectionCallback::ProtectionRequest

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 28 · prototype

```
int webrtc::VCMProtectionCallback::ProtectionRequest(const FecProtectionParams * delta_params,const FecProtectionParams * key_params,uint32_t * sent_video_rate_bps,uint32_t * sent_nack_rate_bps,uint32_t * sent_fec_rate_bps)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983053"></a>

## webrtc::VCMProtectionCallback::~VCMProtectionCallback

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 35 · function

```
webrtc::VCMProtectionCallback::~VCMProtectionCallback()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1983054"></a>

## webrtc::FecController::~FecController

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 52 · function

```
webrtc::FecController::~FecController()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1983055"></a>

## webrtc::FecController::SetProtectionCallback

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 54 · prototype

```
void webrtc::FecController::SetProtectionCallback(VCMProtectionCallback * protection_callback)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983056"></a>

## webrtc::FecController::SetProtectionMethod

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 56 · prototype

```
void webrtc::FecController::SetProtectionMethod(bool enable_fec,bool enable_nack)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983057"></a>

## webrtc::FecController::SetEncodingData

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 59 · prototype

```
void webrtc::FecController::SetEncodingData(size_t width,size_t height,size_t num_temporal_layers,size_t max_payload_size)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983058"></a>

## webrtc::FecController::UpdateFecRates

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 70 · prototype

```
uint32_t webrtc::FecController::UpdateFecRates(uint32_t estimated_bitrate_bps,int actual_framerate,uint8_t fraction_lost,std::vector<bool> loss_mask_vector,int64_t round_trip_time_ms)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983059"></a>

## webrtc::FecController::UpdateWithEncodedData

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 77 · prototype

```
void webrtc::FecController::UpdateWithEncodedData(size_t encoded_image_length,VideoFrameType encoded_image_frametype)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983060"></a>

## webrtc::FecController::UseLossVectorMask

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 82 · prototype

```
bool webrtc::FecController::UseLossVectorMask()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983061"></a>

## webrtc::FecControllerFactoryInterface::CreateFecController

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 87 · prototype

```
std::unique_ptr<FecController> webrtc::FecControllerFactoryInterface::CreateFecController()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983062"></a>

## webrtc::FecControllerFactoryInterface::~FecControllerFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller.h, строка 88 · prototype

```
webrtc::FecControllerFactoryInterface::~FecControllerFactoryInterface()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983063"></a>

## webrtc::FecControllerOverride::SetFecAllowed

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller_override.h, строка 20 · prototype

```
void webrtc::FecControllerOverride::SetFecAllowed(bool fec_allowed)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983064"></a>

## webrtc::FecControllerOverride::~FecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/api/fec_controller_override.h, строка 23 · prototype

```
webrtc::FecControllerOverride::~FecControllerOverride()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983065"></a>

## webrtc::FieldTrials::FieldTrials

Source/ThirdParty/WebRTC/5414/Include/api/field_trials.h, строка 39 · prototype

```
webrtc::FieldTrials::FieldTrials(const std::string & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983066"></a>

## webrtc::FieldTrials::~FieldTrials

Source/ThirdParty/WebRTC/5414/Include/api/field_trials.h, строка 40 · prototype

```
webrtc::FieldTrials::~FieldTrials()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983067"></a>

## webrtc::FieldTrials::CreateNoGlobal

Source/ThirdParty/WebRTC/5414/Include/api/field_trials.h, строка 44 · prototype

```
std::unique_ptr<FieldTrials> webrtc::FieldTrials::CreateNoGlobal(const std::string & s)
```

Комментарий исходника

```
Create a FieldTrials object that is not reading/writing from
global variable (i.e can not be used for all parts of webrtc).
```

<a id="sym-1983068"></a>

## webrtc::FieldTrials::FieldTrials

Source/ThirdParty/WebRTC/5414/Include/api/field_trials.h, строка 47 · prototype

```
webrtc::FieldTrials::FieldTrials(const std::string & s,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983069"></a>

## webrtc::FieldTrials::GetValue

Source/ThirdParty/WebRTC/5414/Include/api/field_trials.h, строка 49 · prototype

```
std::string webrtc::FieldTrials::GetValue(absl::string_view key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983070"></a>

## webrtc::FieldTrialsRegistry::FieldTrialsRegistry

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_registry.h, строка 27 · prototype

```
webrtc::FieldTrialsRegistry::FieldTrialsRegistry()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983071"></a>

## webrtc::FieldTrialsRegistry::FieldTrialsRegistry

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_registry.h, строка 29 · prototype

```
webrtc::FieldTrialsRegistry::FieldTrialsRegistry(const FieldTrialsRegistry &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983072"></a>

## webrtc::FieldTrialsRegistry::operator =

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_registry.h, строка 30 · prototype

```
FieldTrialsRegistry & webrtc::FieldTrialsRegistry::operator =(const FieldTrialsRegistry &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983073"></a>

## webrtc::FieldTrialsRegistry::~FieldTrialsRegistry

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_registry.h, строка 32 · prototype

```
webrtc::FieldTrialsRegistry::~FieldTrialsRegistry()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983074"></a>

## webrtc::FieldTrialsRegistry::Lookup

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_registry.h, строка 37 · prototype

```
std::string webrtc::FieldTrialsRegistry::Lookup(absl::string_view key) const
```

Комментарий исходника

```
Verifies that `key` is a registered field trial and then returns the
configured value for `key` or an empty string if the field trial isn't
configured.
```

<a id="sym-1983075"></a>

## webrtc::FieldTrialsRegistry::RegisterKeysForTesting

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_registry.h, строка 41 · function

```
void webrtc::FieldTrialsRegistry::RegisterKeysForTesting(flat_set<std::string> keys)
```

AST · строки 41–43

```
42 Записывает в test_keys_ значение std::move(keys)
```

<a id="sym-1983076"></a>

## webrtc::FieldTrialsRegistry::GetValue

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_registry.h, строка 46 · prototype

```
std::string webrtc::FieldTrialsRegistry::GetValue(absl::string_view key) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983077"></a>

## webrtc::FieldTrialsView::~FieldTrialsView

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_view.h, строка 28 · prototype

```
webrtc::FieldTrialsView::~FieldTrialsView()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983078"></a>

## webrtc::FieldTrialsView::Lookup

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_view.h, строка 32 · prototype

```
std::string webrtc::FieldTrialsView::Lookup(absl::string_view key) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983079"></a>

## webrtc::FieldTrialsView::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_view.h, строка 34 · function

```
bool webrtc::FieldTrialsView::IsEnabled(absl::string_view key) const
```

AST · строки 34–36

```
35 Возвращает Lookup(key).find("Enabled") == 0
```

<a id="sym-1983080"></a>

## webrtc::FieldTrialsView::IsDisabled

Source/ThirdParty/WebRTC/5414/Include/api/field_trials_view.h, строка 38 · function

```
bool webrtc::FieldTrialsView::IsDisabled(absl::string_view key) const
```

AST · строки 38–40

```
39 Возвращает Lookup(key).find("Disabled") == 0
```

<a id="sym-1983081"></a>

## webrtc::TransformableFrameInterface::~TransformableFrameInterface

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 28 · prototype

```
webrtc::TransformableFrameInterface::~TransformableFrameInterface()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983082"></a>

## webrtc::TransformableFrameInterface::GetData

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 32 · prototype

```
rtc::ArrayView<const uint8_t> webrtc::TransformableFrameInterface::GetData() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983083"></a>

## webrtc::TransformableFrameInterface::SetData

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 35 · prototype

```
void webrtc::TransformableFrameInterface::SetData(rtc::ArrayView<const uint8_t> data)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983084"></a>

## webrtc::TransformableFrameInterface::GetPayloadType

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 37 · prototype

```
uint8_t webrtc::TransformableFrameInterface::GetPayloadType() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983085"></a>

## webrtc::TransformableFrameInterface::GetSsrc

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 38 · prototype

```
uint32_t webrtc::TransformableFrameInterface::GetSsrc() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983086"></a>

## webrtc::TransformableFrameInterface::GetTimestamp

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 39 · prototype

```
uint32_t webrtc::TransformableFrameInterface::GetTimestamp() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983087"></a>

## webrtc::TransformableFrameInterface::GetDirection

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 49 · function

```
Direction webrtc::TransformableFrameInterface::GetDirection() const
```

AST · строки 49–49

```
49 Возвращает Direction::kUnknown
```

<a id="sym-1983088"></a>

## webrtc::TransformableFrameInterface::GetAbsoluteCaptureTimeMs

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 51 · function

```
absl::optional<int64_t> webrtc::TransformableFrameInterface::GetAbsoluteCaptureTimeMs() const
```

AST · строки 51–53

```
52 Возвращает absl::optional<int64_t>{}
```

<a id="sym-1983089"></a>

## webrtc::TransformableVideoFrameInterface::~TransformableVideoFrameInterface

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 58 · prototype

```
webrtc::TransformableVideoFrameInterface::~TransformableVideoFrameInterface()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983090"></a>

## webrtc::TransformableVideoFrameInterface::IsKeyFrame

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 59 · prototype

```
bool webrtc::TransformableVideoFrameInterface::IsKeyFrame() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983091"></a>

## webrtc::TransformableVideoFrameInterface::GetAdditionalData

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 67 · prototype

```
std::vector<uint8_t> webrtc::TransformableVideoFrameInterface::GetAdditionalData() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983092"></a>

## webrtc::TransformableVideoFrameInterface::GetMetadata

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 69 · prototype

```
const VideoFrameMetadata & webrtc::TransformableVideoFrameInterface::GetMetadata() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983093"></a>

## webrtc::TransformableAudioFrameInterface::~TransformableAudioFrameInterface

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 75 · prototype

```
webrtc::TransformableAudioFrameInterface::~TransformableAudioFrameInterface()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983094"></a>

## webrtc::TransformableAudioFrameInterface::GetHeader

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 80 · prototype

```
const RTPHeader & webrtc::TransformableAudioFrameInterface::GetHeader() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983095"></a>

## webrtc::TransformableAudioFrameInterface::GetContributingSources

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 82 · prototype

```
rtc::ArrayView<const uint32_t> webrtc::TransformableAudioFrameInterface::GetContributingSources() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983096"></a>

## webrtc::TransformedFrameCallback::OnTransformedFrame

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 88 · prototype

```
void webrtc::TransformedFrameCallback::OnTransformedFrame(std::unique_ptr<TransformableFrameInterface> frame)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983097"></a>

## webrtc::TransformedFrameCallback::~TransformedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 92 · prototype

```
webrtc::TransformedFrameCallback::~TransformedFrameCallback()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983098"></a>

## webrtc::FrameTransformerInterface::Transform

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 100 · prototype

```
void webrtc::FrameTransformerInterface::Transform(std::unique_ptr<TransformableFrameInterface> transformable_frame)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983099"></a>

## webrtc::FrameTransformerInterface::RegisterTransformedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 103 · function

```
void webrtc::FrameTransformerInterface::RegisterTransformedFrameCallback(rtc::scoped_refptr<TransformedFrameCallback>)
```

AST · строки 103–104

```
104 Пустое тело функции.
```

<a id="sym-1983100"></a>

## webrtc::FrameTransformerInterface::RegisterTransformedFrameSinkCallback

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 105 · function

```
void webrtc::FrameTransformerInterface::RegisterTransformedFrameSinkCallback(rtc::scoped_refptr<TransformedFrameCallback>,uint32_t ssrc)
```

AST · строки 105–107

```
107 Пустое тело функции.
```

<a id="sym-1983101"></a>

## webrtc::FrameTransformerInterface::UnregisterTransformedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 108 · function

```
void webrtc::FrameTransformerInterface::UnregisterTransformedFrameCallback()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1983102"></a>

## webrtc::FrameTransformerInterface::UnregisterTransformedFrameSinkCallback

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 109 · function

```
void webrtc::FrameTransformerInterface::UnregisterTransformedFrameSinkCallback(uint32_t ssrc)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1983103"></a>

## webrtc::FrameTransformerInterface::~FrameTransformerInterface

Source/ThirdParty/WebRTC/5414/Include/api/frame_transformer_interface.h, строка 112 · prototype

```
webrtc::FrameTransformerInterface::~FrameTransformerInterface()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983104"></a>

## rtc::FunctionView::FunctionView

Source/ThirdParty/WebRTC/5414/Include/api/function_view.h, строка 66 · function

```
rtc::FunctionView::FunctionView(F && f)
```

AST · строки 66–69

```
67 Инициализирует — : call_(CallVoidPtr<typename std::remove_reference<F>::type>)
68 Записывает в f_.void_ptr значение &f
```

<a id="sym-1983105"></a>

## rtc::FunctionView::FunctionView

Source/ThirdParty/WebRTC/5414/Include/api/function_view.h, строка 78 · function

```
rtc::FunctionView::FunctionView(F && f)
```

AST · строки 78–81

```
79 Инициализирует — : call_(f ? CallFunPtr<typename std::remove_pointer<F>::type> : nullptr)
80 Записывает в f_.fun_ptr значение reinterpret_cast<void (*)()>(f)
```

<a id="sym-1983106"></a>

## rtc::FunctionView::FunctionView

Source/ThirdParty/WebRTC/5414/Include/api/function_view.h, строка 88 · function

```
rtc::FunctionView::FunctionView(F && f)
```

AST · строки 88–88

```
88 Инициализирует — : call_(nullptr)
88 Пустое тело функции.
```

<a id="sym-1983107"></a>

## rtc::FunctionView::FunctionView

Source/ThirdParty/WebRTC/5414/Include/api/function_view.h, строка 91 · function

```
rtc::FunctionView::FunctionView()
```

AST · строки 91–91

```
91 Инициализирует — : call_(nullptr)
91 Пустое тело функции.
```

<a id="sym-1983108"></a>

## rtc::FunctionView::operator ()

Source/ThirdParty/WebRTC/5414/Include/api/function_view.h, строка 93 · function

```
RetT rtc::FunctionView::operator ()(ArgT...args) const
```

AST · строки 93–96

```
94 Вызывает RTC_DCHECK(call_)
95 Возвращает call_(f_, std::forward<ArgT>(args)...)
```

<a id="sym-1983109"></a>

## rtc::FunctionView::operator bool

Source/ThirdParty/WebRTC/5414/Include/api/function_view.h, строка 99 · function

```
rtc::FunctionView::operator bool() const
```

Границы Ctags · строки 99–99

```
99 Возвращает !!call_
```

<a id="sym-1983110"></a>

## rtc::FunctionView::CallVoidPtr

Source/ThirdParty/WebRTC/5414/Include/api/function_view.h, строка 108 · function

```
RetT rtc::FunctionView::CallVoidPtr(VoidUnion vu,ArgT...args)
```

AST · строки 108–110

```
109 Возвращает (*static_cast<F*>(vu.void_ptr))(std::forward<ArgT>(args)...)
```

<a id="sym-1983111"></a>

## rtc::FunctionView::CallFunPtr

Source/ThirdParty/WebRTC/5414/Include/api/function_view.h, строка 112 · function

```
RetT rtc::FunctionView::CallFunPtr(VoidUnion vu,ArgT...args)
```

AST · строки 112–115

```
113 Возвращает (reinterpret_cast<typename std::add_pointer<F>::type>(vu.fun_ptr))( std::forward<ArgT>(args)...)
```

<a id="sym-1983112"></a>

## webrtc::CreateIceTransport

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_factory.h, строка 31 · prototype

```
RTC_EXPORT rtc::scoped_refptr<IceTransportInterface> webrtc::CreateIceTransport(cricket::PortAllocator * port_allocator)
```

Комментарий исходника

```
Static factory for an IceTransport object that can be created
without using a webrtc::PeerConnection.
The returned object must be accessed and destroyed on the thread that
created it.
The PortAllocator must outlive the created IceTransportInterface object.
TODO(steveanton): Remove in favor of the overload that takes
IceTransportInit.
```

<a id="sym-1983113"></a>

## webrtc::CreateIceTransport

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_factory.h, строка 42 · prototype

```
RTC_EXPORT rtc::scoped_refptr<IceTransportInterface> webrtc::CreateIceTransport(IceTransportInit)
```

Комментарий исходника

```
Static factory for an IceTransport object that can be created
without using a webrtc::PeerConnection.
The returned object must be accessed and destroyed on the thread that
created it.
`init.port_allocator()` is required and must outlive the created
IceTransportInterface object.
`init.async_resolver_factory()` and `init.event_log()` are optional, but if
provided must outlive the created IceTransportInterface object.
```

<a id="sym-1983114"></a>

## webrtc::IceTransportInterface::internal

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 43 · prototype

```
cricket::IceTransportInternal * webrtc::IceTransportInterface::internal()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983115"></a>

## webrtc::IceTransportInit::IceTransportInit

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 48 · prototype

```
webrtc::IceTransportInit::IceTransportInit()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983116"></a>

## webrtc::IceTransportInit::IceTransportInit

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 49 · prototype

```
webrtc::IceTransportInit::IceTransportInit(const IceTransportInit &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983117"></a>

## webrtc::IceTransportInit::IceTransportInit

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 50 · prototype

```
webrtc::IceTransportInit::IceTransportInit(IceTransportInit &&)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983118"></a>

## webrtc::IceTransportInit::operator =

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 51 · prototype

```
IceTransportInit & webrtc::IceTransportInit::operator =(const IceTransportInit &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983119"></a>

## webrtc::IceTransportInit::operator =

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 52 · prototype

```
IceTransportInit & webrtc::IceTransportInit::operator =(IceTransportInit &&)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983120"></a>

## webrtc::IceTransportInit::port_allocator

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 54 · function

```
cricket::PortAllocator * webrtc::IceTransportInit::port_allocator()
```

AST · строки 54–54

```
54 Возвращает port_allocator_
```

<a id="sym-1983121"></a>

## webrtc::IceTransportInit::set_port_allocator

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 55 · function

```
void webrtc::IceTransportInit::set_port_allocator(cricket::PortAllocator * port_allocator)
```

Выполняет присваивание port_allocator_ из port_allocator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–57

```
56 Записывает в port_allocator_ значение port_allocator
```

<a id="sym-1983122"></a>

## webrtc::IceTransportInit::async_dns_resolver_factory

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 59 · function

```
AsyncDnsResolverFactoryInterface * webrtc::IceTransportInit::async_dns_resolver_factory()
```

AST · строки 59–61

```
60 Возвращает async_dns_resolver_factory_
```

<a id="sym-1983123"></a>

## webrtc::IceTransportInit::set_async_dns_resolver_factory

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 62 · function

```
void webrtc::IceTransportInit::set_async_dns_resolver_factory(AsyncDnsResolverFactoryInterface * async_dns_resolver_factory)
```

AST · строки 62–66

```
64 Вызывает RTC_DCHECK(!async_resolver_factory_)
65 Записывает в async_dns_resolver_factory_ значение async_dns_resolver_factory
```

<a id="sym-1983124"></a>

## webrtc::IceTransportInit::async_resolver_factory

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 67 · function

```
AsyncResolverFactory * webrtc::IceTransportInit::async_resolver_factory()
```

AST · строки 67–69

```
68 Возвращает async_resolver_factory_
```

<a id="sym-1983125"></a>

## webrtc::IceTransportInit::set_async_resolver_factory

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 71 · function

```
ABSL_DEPRECATED ("bugs.webrtc.org/12598")void webrtc::IceTransportInit::set_async_resolver_factory(AsyncResolverFactory * async_resolver_factory)
```

AST · строки 71–75

```
73 Вызывает RTC_DCHECK(!async_dns_resolver_factory_)
74 Записывает в async_resolver_factory_ значение async_resolver_factory
```

<a id="sym-1983126"></a>

## webrtc::IceTransportInit::event_log

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 77 · function

```
RtcEventLog * webrtc::IceTransportInit::event_log()
```

AST · строки 77–77

```
77 Возвращает event_log_
```

<a id="sym-1983127"></a>

## webrtc::IceTransportInit::set_event_log

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 78 · function

```
void webrtc::IceTransportInit::set_event_log(RtcEventLog * event_log)
```

Выполняет присваивание event_log_ из event_log. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в event_log_ значение event_log
```

<a id="sym-1983128"></a>

## webrtc::IceTransportInit::set_ice_controller_factory

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 80 · function

```
void webrtc::IceTransportInit::set_ice_controller_factory(cricket::IceControllerFactoryInterface * ice_controller_factory)
```

Выполняет присваивание ice_controller_factory_ из ice_controller_factory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в ice_controller_factory_ значение ice_controller_factory
```

<a id="sym-1983129"></a>

## webrtc::IceTransportInit::ice_controller_factory

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 84 · function

```
cricket::IceControllerFactoryInterface * webrtc::IceTransportInit::ice_controller_factory()
```

AST · строки 84–86

```
85 Возвращает ice_controller_factory_
```

<a id="sym-1983130"></a>

## webrtc::IceTransportInit::set_active_ice_controller_factory

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 106 · function

```
void webrtc::IceTransportInit::set_active_ice_controller_factory(cricket::ActiveIceControllerFactoryInterface * active_ice_controller_factory)
```

Выполняет присваивание active_ice_controller_factory_ из active_ice_controller_factory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–110

```
109 Записывает в active_ice_controller_factory_ значение active_ice_controller_factory
```

<a id="sym-1983131"></a>

## webrtc::IceTransportInit::active_ice_controller_factory

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 112 · function

```
cricket::ActiveIceControllerFactoryInterface * webrtc::IceTransportInit::active_ice_controller_factory()
```

AST · строки 112–114

```
113 Возвращает active_ice_controller_factory_
```

<a id="sym-1983132"></a>

## webrtc::IceTransportInit::field_trials

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 116 · function

```
const FieldTrialsView * webrtc::IceTransportInit::field_trials()
```

AST · строки 116–116

```
116 Возвращает field_trials_
```

<a id="sym-1983133"></a>

## webrtc::IceTransportInit::set_field_trials

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 117 · function

```
void webrtc::IceTransportInit::set_field_trials(const FieldTrialsView * field_trials)
```

Выполняет присваивание field_trials_ из field_trials. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–119

```
118 Записывает в field_trials_ значение field_trials
```

<a id="sym-1983134"></a>

## webrtc::IceTransportFactory::~IceTransportFactory

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 140 · prototype

```
webrtc::IceTransportFactory::~IceTransportFactory()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983135"></a>

## webrtc::IceTransportFactory::CreateIceTransport

Source/ThirdParty/WebRTC/5414/Include/api/ice_transport_interface.h, строка 150 · prototype

```
rtc::scoped_refptr<IceTransportInterface> webrtc::IceTransportFactory::CreateIceTransport(const std::string & transport_name,int component,IceTransportInit init)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983136"></a>

## webrtc::IceCandidateInterface::~IceCandidateInterface

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 57 · function

```
webrtc::IceCandidateInterface::~IceCandidateInterface()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1983137"></a>

## webrtc::IceCandidateInterface::sdp_mid

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 60 · prototype

```
std::string webrtc::IceCandidateInterface::sdp_mid() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983138"></a>

## webrtc::IceCandidateInterface::sdp_mline_index

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 63 · prototype

```
int webrtc::IceCandidateInterface::sdp_mline_index() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983139"></a>

## webrtc::IceCandidateInterface::candidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 65 · prototype

```
const cricket::Candidate & webrtc::IceCandidateInterface::candidate() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983140"></a>

## webrtc::IceCandidateInterface::server_url

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 69 · prototype

```
std::string webrtc::IceCandidateInterface::server_url() const
```

Комментарий исходника

```
The URL of the ICE server which this candidate was gathered from.
TODO(zhihuang): Remove the default implementation once the subclasses
implement this method.
```

<a id="sym-1983141"></a>

## webrtc::IceCandidateInterface::ToString

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 71 · prototype

```
bool webrtc::IceCandidateInterface::ToString(std::string * out) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983142"></a>

## webrtc::CreateIceCandidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 77 · prototype

```
RTC_EXPORT IceCandidateInterface * webrtc::CreateIceCandidate(const std::string & sdp_mid,int sdp_mline_index,const std::string & sdp,SdpParseError * error)
```

Комментарий исходника

```
Creates a IceCandidateInterface based on SDP string.
Returns null if the sdp string can't be parsed.
`error` may be null.
```

<a id="sym-1983143"></a>

## webrtc::CreateIceCandidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 83 · prototype

```
RTC_EXPORT std::unique_ptr<IceCandidateInterface> webrtc::CreateIceCandidate(const std::string & sdp_mid,int sdp_mline_index,const cricket::Candidate & candidate)
```

Комментарий исходника

```
Creates an IceCandidateInterface based on a parsed candidate structure.
```

<a id="sym-1983144"></a>

## webrtc::IceCandidateCollection::~IceCandidateCollection

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 92 · function

```
webrtc::IceCandidateCollection::~IceCandidateCollection()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1983145"></a>

## webrtc::IceCandidateCollection::count

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 93 · prototype

```
size_t webrtc::IceCandidateCollection::count() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983146"></a>

## webrtc::IceCandidateCollection::HasCandidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 95 · prototype

```
bool webrtc::IceCandidateCollection::HasCandidate(const IceCandidateInterface * candidate) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983147"></a>

## webrtc::IceCandidateCollection::at

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 96 · prototype

```
const IceCandidateInterface * webrtc::IceCandidateCollection::at(size_t index) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983148"></a>

## webrtc::SdpTypeToString

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 115 · prototype

```
RTC_EXPORT const char * webrtc::SdpTypeToString(SdpType type)
```

Комментарий исходника

```
Returns the string form of the given SDP type. String forms are defined in
SessionDescriptionInterface.
```

<a id="sym-1983149"></a>

## webrtc::SdpTypeFromString

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 120 · prototype

```
absl::optional<SdpType> webrtc::SdpTypeFromString(const std::string & type_str)
```

Комментарий исходника

```
Returns the SdpType from its string form. The string form can be one of the
constants defined in SessionDescriptionInterface. Passing in any other string
results in nullopt.
```

<a id="sym-1983150"></a>

## webrtc::SessionDescriptionInterface::~SessionDescriptionInterface

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 136 · function

```
webrtc::SessionDescriptionInterface::~SessionDescriptionInterface()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1983151"></a>

## webrtc::SessionDescriptionInterface::Clone

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 141 · function

```
std::unique_ptr<SessionDescriptionInterface> webrtc::SessionDescriptionInterface::Clone() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 141–143

```
142 Возвращает nullptr
```

<a id="sym-1983152"></a>

## webrtc::SessionDescriptionInterface::description

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 146 · prototype

```
cricket::SessionDescription * webrtc::SessionDescriptionInterface::description()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983153"></a>

## webrtc::SessionDescriptionInterface::description

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 147 · prototype

```
const cricket::SessionDescription * webrtc::SessionDescriptionInterface::description() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983154"></a>

## webrtc::SessionDescriptionInterface::session_id

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 151 · prototype

```
std::string webrtc::SessionDescriptionInterface::session_id() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983155"></a>

## webrtc::SessionDescriptionInterface::session_version

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 152 · prototype

```
std::string webrtc::SessionDescriptionInterface::session_version() const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983156"></a>

## webrtc::SessionDescriptionInterface::GetType

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 158 · prototype

```
SdpType webrtc::SessionDescriptionInterface::GetType() const
```

Комментарий исходника

```
Returns the type of this session description as an SdpType. Descriptions of
the various types are found in the SdpType documentation.
TODO(steveanton): Remove default implementation once Chromium has been
updated.
```

<a id="sym-1983157"></a>

## webrtc::SessionDescriptionInterface::type

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 162 · prototype

```
std::string webrtc::SessionDescriptionInterface::type() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983158"></a>

## webrtc::SessionDescriptionInterface::AddCandidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 171 · prototype

```
bool webrtc::SessionDescriptionInterface::AddCandidate(const IceCandidateInterface * candidate)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983159"></a>

## webrtc::SessionDescriptionInterface::RemoveCandidates

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 176 · prototype

```
size_t webrtc::SessionDescriptionInterface::RemoveCandidates(const std::vector<cricket::Candidate> & candidates)
```

Комментарий исходника

```
Removes the candidates from the description, if found.

Returns the number of candidates removed.
```

<a id="sym-1983160"></a>

## webrtc::SessionDescriptionInterface::number_of_mediasections

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 180 · prototype

```
size_t webrtc::SessionDescriptionInterface::number_of_mediasections() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983161"></a>

## webrtc::SessionDescriptionInterface::candidates

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 184 · prototype

```
const IceCandidateCollection * webrtc::SessionDescriptionInterface::candidates(size_t mediasection_index) const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983162"></a>

## webrtc::SessionDescriptionInterface::ToString

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 188 · prototype

```
bool webrtc::SessionDescriptionInterface::ToString(std::string * out) const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983163"></a>

## webrtc::CreateSessionDescription

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 196 · prototype

```
RTC_EXPORT SessionDescriptionInterface * webrtc::CreateSessionDescription(const std::string & type,const std::string & sdp,SdpParseError * error)
```

Комментарий исходника

```
Creates a SessionDescriptionInterface based on the SDP string and the type.
Returns null if the sdp string can't be parsed or the type is unsupported.
`error` may be null.
TODO(steveanton): This function is deprecated. Please use the functions below
which take an SdpType enum instead. Remove this once it is no longer used.
```

<a id="sym-1983164"></a>

## webrtc::CreateSessionDescription

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 206 · prototype

```
RTC_EXPORT std::unique_ptr<SessionDescriptionInterface> webrtc::CreateSessionDescription(SdpType type,const std::string & sdp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983165"></a>

## webrtc::CreateSessionDescription

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 208 · prototype

```
RTC_EXPORT std::unique_ptr<SessionDescriptionInterface> webrtc::CreateSessionDescription(SdpType type,const std::string & sdp,SdpParseError * error_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983166"></a>

## webrtc::CreateSessionDescription

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 214 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::CreateSessionDescription(SdpType type,const std::string & session_id,const std::string & session_version,std::unique_ptr<cricket::SessionDescription> description)
```

Комментарий исходника

```
Creates a SessionDescriptionInterface based on a parsed SDP structure and the
given type, ID and version.
```

<a id="sym-1983167"></a>

## webrtc::CreateSessionDescriptionObserver::OnSuccess

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 227 · prototype

```
void webrtc::CreateSessionDescriptionObserver::OnSuccess(SessionDescriptionInterface * desc)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983168"></a>

## webrtc::CreateSessionDescriptionObserver::OnFailure

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 234 · prototype

```
void webrtc::CreateSessionDescriptionObserver::OnFailure(RTCError error)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983169"></a>

## webrtc::CreateSessionDescriptionObserver::~CreateSessionDescriptionObserver

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 237 · prototype

```
webrtc::CreateSessionDescriptionObserver::~CreateSessionDescriptionObserver()
```

Явное объявление · строки 237–237

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983170"></a>

## webrtc::SetSessionDescriptionObserver::OnSuccess

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 243 · prototype

```
void webrtc::SetSessionDescriptionObserver::OnSuccess()
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983171"></a>

## webrtc::SetSessionDescriptionObserver::OnFailure

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 245 · prototype

```
void webrtc::SetSessionDescriptionObserver::OnFailure(RTCError error)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983172"></a>

## webrtc::SetSessionDescriptionObserver::~SetSessionDescriptionObserver

Source/ThirdParty/WebRTC/5414/Include/api/jsep.h, строка 248 · prototype

```
webrtc::SetSessionDescriptionObserver::~SetSessionDescriptionObserver()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983173"></a>

## webrtc::JsepIceCandidate::JsepIceCandidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 32 · prototype

```
webrtc::JsepIceCandidate::JsepIceCandidate(const std::string & sdp_mid,int sdp_mline_index)
```

Вхождение вызова · строки 32–32

```
32 В теле другой функции вызывается JsepIceCandidate(const std::string& sdp_mid, int sdp_mline_index). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983174"></a>

## webrtc::JsepIceCandidate::JsepIceCandidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 33 · prototype

```
webrtc::JsepIceCandidate::JsepIceCandidate(const std::string & sdp_mid,int sdp_mline_index,const cricket::Candidate & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983175"></a>

## webrtc::JsepIceCandidate::JsepIceCandidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 36 · prototype

```
webrtc::JsepIceCandidate::JsepIceCandidate(const JsepIceCandidate &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983176"></a>

## webrtc::JsepIceCandidate::operator =

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 37 · prototype

```
JsepIceCandidate & webrtc::JsepIceCandidate::operator =(const JsepIceCandidate &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983177"></a>

## webrtc::JsepIceCandidate::Initialize

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 40 · prototype

```
bool webrtc::JsepIceCandidate::Initialize(const std::string & sdp,SdpParseError * err)
```

Комментарий исходника

```
`err` may be null.
```

<a id="sym-1983178"></a>

## webrtc::JsepIceCandidate::SetCandidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 41 · function

```
void webrtc::JsepIceCandidate::SetCandidate(const cricket::Candidate & candidate)
```

Выполняет присваивание candidate_ из candidate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–43

```
42 Записывает в candidate_ значение candidate
```

<a id="sym-1983179"></a>

## webrtc::JsepIceCandidate::sdp_mid

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 45 · prototype

```
std::string webrtc::JsepIceCandidate::sdp_mid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983180"></a>

## webrtc::JsepIceCandidate::sdp_mline_index

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 46 · prototype

```
int webrtc::JsepIceCandidate::sdp_mline_index() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983181"></a>

## webrtc::JsepIceCandidate::candidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 47 · prototype

```
const cricket::Candidate & webrtc::JsepIceCandidate::candidate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983182"></a>

## webrtc::JsepIceCandidate::server_url

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 49 · prototype

```
std::string webrtc::JsepIceCandidate::server_url() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983183"></a>

## webrtc::JsepIceCandidate::ToString

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 51 · prototype

```
bool webrtc::JsepIceCandidate::ToString(std::string * out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983184"></a>

## webrtc::JsepCandidateCollection::JsepCandidateCollection

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 62 · prototype

```
webrtc::JsepCandidateCollection::JsepCandidateCollection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983185"></a>

## webrtc::JsepCandidateCollection::JsepCandidateCollection

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 65 · prototype

```
webrtc::JsepCandidateCollection::JsepCandidateCollection(JsepCandidateCollection && o)
```

Комментарий исходника

```
Move constructor is defined so that a vector of JsepCandidateCollections
can be resized.
```

<a id="sym-1983186"></a>

## webrtc::JsepCandidateCollection::JsepCandidateCollection

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 67 · prototype

```
webrtc::JsepCandidateCollection::JsepCandidateCollection(const JsepCandidateCollection &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983187"></a>

## webrtc::JsepCandidateCollection::operator =

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 68 · prototype

```
JsepCandidateCollection & webrtc::JsepCandidateCollection::operator =(const JsepCandidateCollection &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983188"></a>

## webrtc::JsepCandidateCollection::Clone

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 71 · prototype

```
JsepCandidateCollection webrtc::JsepCandidateCollection::Clone() const
```

Комментарий исходника

```
Returns a copy of the candidate collection.
```

<a id="sym-1983189"></a>

## webrtc::JsepCandidateCollection::count

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 72 · prototype

```
size_t webrtc::JsepCandidateCollection::count() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983190"></a>

## webrtc::JsepCandidateCollection::HasCandidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 73 · prototype

```
bool webrtc::JsepCandidateCollection::HasCandidate(const IceCandidateInterface * candidate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983191"></a>

## webrtc::JsepCandidateCollection::add

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 77 · prototype

```
void webrtc::JsepCandidateCollection::add(JsepIceCandidate * candidate)
```

Комментарий исходника

```
Adds and takes ownership of the JsepIceCandidate.
TODO(deadbeef): Make this use an std::unique_ptr<>, so ownership logic is
more clear.
```

<a id="sym-1983192"></a>

## webrtc::JsepCandidateCollection::at

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 78 · prototype

```
const IceCandidateInterface * webrtc::JsepCandidateCollection::at(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983193"></a>

## webrtc::JsepCandidateCollection::remove

Source/ThirdParty/WebRTC/5414/Include/api/jsep_ice_candidate.h, строка 82 · prototype

```
size_t webrtc::JsepCandidateCollection::remove(const cricket::Candidate & candidate)
```

Комментарий исходника

```
Removes the candidate that has a matching address and protocol.

Returns the number of candidates that were removed.
```

<a id="sym-1983194"></a>

## webrtc::JsepSessionDescription::JsepSessionDescription

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 35 · prototype

```
webrtc::JsepSessionDescription::JsepSessionDescription(SdpType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983195"></a>

## webrtc::JsepSessionDescription::JsepSessionDescription

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 37 · prototype

```
webrtc::JsepSessionDescription::JsepSessionDescription(const std::string & type)
```

Комментарий исходника

```
TODO(steveanton): Remove this once callers have switched to SdpType.
```

<a id="sym-1983196"></a>

## webrtc::JsepSessionDescription::JsepSessionDescription

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 38 · prototype

```
webrtc::JsepSessionDescription::JsepSessionDescription(SdpType type,std::unique_ptr<cricket::SessionDescription> description,absl::string_view session_id,absl::string_view session_version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983197"></a>

## webrtc::JsepSessionDescription::~JsepSessionDescription

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 43 · prototype

```
webrtc::JsepSessionDescription::~JsepSessionDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983198"></a>

## webrtc::JsepSessionDescription::JsepSessionDescription

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 45 · prototype

```
webrtc::JsepSessionDescription::JsepSessionDescription(const JsepSessionDescription &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983199"></a>

## webrtc::JsepSessionDescription::operator =

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 46 · prototype

```
JsepSessionDescription & webrtc::JsepSessionDescription::operator =(const JsepSessionDescription &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983200"></a>

## webrtc::JsepSessionDescription::Initialize

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 49 · prototype

```
bool webrtc::JsepSessionDescription::Initialize(std::unique_ptr<cricket::SessionDescription> description,const std::string & session_id,const std::string & session_version)
```

Комментарий исходника

```
Takes ownership of `description`.
```

<a id="sym-1983201"></a>

## webrtc::JsepSessionDescription::Clone

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 53 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::JsepSessionDescription::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983202"></a>

## webrtc::JsepSessionDescription::description

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 55 · function

```
cricket::SessionDescription * webrtc::JsepSessionDescription::description()
```

Возвращает результат description_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает description_.get()
```

<a id="sym-1983203"></a>

## webrtc::JsepSessionDescription::description

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 58 · function

```
const cricket::SessionDescription * webrtc::JsepSessionDescription::description() const
```

Возвращает результат description_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает description_.get()
```

<a id="sym-1983204"></a>

## webrtc::JsepSessionDescription::session_id

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 61 · function

```
std::string webrtc::JsepSessionDescription::session_id() const
```

AST · строки 61–61

```
61 Возвращает session_id_
```

<a id="sym-1983205"></a>

## webrtc::JsepSessionDescription::session_version

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 62 · function

```
std::string webrtc::JsepSessionDescription::session_version() const
```

AST · строки 62–62

```
62 Возвращает session_version_
```

<a id="sym-1983206"></a>

## webrtc::JsepSessionDescription::GetType

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 63 · function

```
SdpType webrtc::JsepSessionDescription::GetType() const
```

AST · строки 63–63

```
63 Возвращает type_
```

<a id="sym-1983207"></a>

## webrtc::JsepSessionDescription::type

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 64 · function

```
std::string webrtc::JsepSessionDescription::type() const
```

Возвращает результат SdpTypeToString с аргументами type_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает SdpTypeToString(type_)
```

<a id="sym-1983208"></a>

## webrtc::JsepSessionDescription::AddCandidate

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 66 · prototype

```
bool webrtc::JsepSessionDescription::AddCandidate(const IceCandidateInterface * candidate)
```

Комментарий исходника

```
Allows changing the type. Used for testing.
```

<a id="sym-1983209"></a>

## webrtc::JsepSessionDescription::RemoveCandidates

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 67 · prototype

```
size_t webrtc::JsepSessionDescription::RemoveCandidates(const std::vector<cricket::Candidate> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983210"></a>

## webrtc::JsepSessionDescription::number_of_mediasections

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 69 · prototype

```
size_t webrtc::JsepSessionDescription::number_of_mediasections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983211"></a>

## webrtc::JsepSessionDescription::candidates

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 70 · prototype

```
const IceCandidateCollection * webrtc::JsepSessionDescription::candidates(size_t mediasection_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983212"></a>

## webrtc::JsepSessionDescription::ToString

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 72 · prototype

```
bool webrtc::JsepSessionDescription::ToString(std::string * out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983213"></a>

## webrtc::JsepSessionDescription::GetMediasectionIndex

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 84 · prototype

```
bool webrtc::JsepSessionDescription::GetMediasectionIndex(const IceCandidateInterface * candidate,size_t * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983214"></a>

## webrtc::JsepSessionDescription::GetMediasectionIndex

Source/ThirdParty/WebRTC/5414/Include/api/jsep_session_description.h, строка 86 · prototype

```
int webrtc::JsepSessionDescription::GetMediasectionIndex(const cricket::Candidate & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983215"></a>

## rtc::webrtc_make_ref_counted_internal::HasAddRefAndRelease::Test

Source/ThirdParty/WebRTC/5414/Include/api/make_ref_counted.h, строка 27 · prototype

```
int rtc::webrtc_make_ref_counted_internal::HasAddRefAndRelease::Test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983216"></a>

## rtc::webrtc_make_ref_counted_internal::HasAddRefAndRelease::Test

Source/ThirdParty/WebRTC/5414/Include/api/make_ref_counted.h, строка 29 · prototype

```
char rtc::webrtc_make_ref_counted_internal::HasAddRefAndRelease::Test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983217"></a>

## rtc::make_ref_counted

Source/ThirdParty/WebRTC/5414/Include/api/make_ref_counted.h, строка 85 · function

```
scoped_refptr<T> rtc::make_ref_counted(Args &&...args)
```

AST · строки 85–87

```
86 Возвращает scoped_refptr<T>(new RefCountedObject<T>(std::forward<Args>(args)...))
```

<a id="sym-1983218"></a>

## rtc::make_ref_counted

Source/ThirdParty/WebRTC/5414/Include/api/make_ref_counted.h, строка 98 · function

```
scoped_refptr<T> rtc::make_ref_counted(Args &&...args)
```

AST · строки 98–100

```
99 Возвращает scoped_refptr<T>(new T(std::forward<Args>(args)...))
```

<a id="sym-1983219"></a>

## rtc::make_ref_counted

Source/ThirdParty/WebRTC/5414/Include/api/make_ref_counted.h, строка 112 · function

```
scoped_refptr<FinalRefCountedObject<T>> rtc::make_ref_counted(Args &&...args)
```

AST · строки 112–115

```
113 Возвращает scoped_refptr<FinalRefCountedObject<T>>( new FinalRefCountedObject<T>(std::forward<Args>(args)...))
```

<a id="sym-1983220"></a>

## webrtc::ObserverInterface::OnChanged

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 41 · prototype

```
void webrtc::ObserverInterface::OnChanged()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983221"></a>

## webrtc::ObserverInterface::~ObserverInterface

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 44 · function

```
webrtc::ObserverInterface::~ObserverInterface()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1983222"></a>

## webrtc::NotifierInterface::RegisterObserver

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 49 · prototype

```
void webrtc::NotifierInterface::RegisterObserver(ObserverInterface * observer)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983223"></a>

## webrtc::NotifierInterface::UnregisterObserver

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 50 · prototype

```
void webrtc::NotifierInterface::UnregisterObserver(ObserverInterface * observer)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983224"></a>

## webrtc::NotifierInterface::~NotifierInterface

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 52 · function

```
webrtc::NotifierInterface::~NotifierInterface()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1983225"></a>

## webrtc::MediaSourceInterface::state

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 62 · prototype

```
SourceState webrtc::MediaSourceInterface::state() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983226"></a>

## webrtc::MediaSourceInterface::remote

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 64 · prototype

```
bool webrtc::MediaSourceInterface::remote() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983227"></a>

## webrtc::MediaSourceInterface::~MediaSourceInterface

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 67 · prototype

```
webrtc::MediaSourceInterface::~MediaSourceInterface()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983228"></a>

## webrtc::MediaStreamTrackInterface::kind

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 87 · prototype

```
std::string webrtc::MediaStreamTrackInterface::kind() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983229"></a>

## webrtc::MediaStreamTrackInterface::id

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 90 · prototype

```
std::string webrtc::MediaStreamTrackInterface::id() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983230"></a>

## webrtc::MediaStreamTrackInterface::enabled

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 94 · prototype

```
bool webrtc::MediaStreamTrackInterface::enabled() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983231"></a>

## webrtc::MediaStreamTrackInterface::set_enabled

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 95 · prototype

```
bool webrtc::MediaStreamTrackInterface::set_enabled(bool enable)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983232"></a>

## webrtc::MediaStreamTrackInterface::state

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 98 · prototype

```
TrackState webrtc::MediaStreamTrackInterface::state() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983233"></a>

## webrtc::MediaStreamTrackInterface::~MediaStreamTrackInterface

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 101 · prototype

```
webrtc::MediaStreamTrackInterface::~MediaStreamTrackInterface()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983234"></a>

## webrtc::VideoTrackSourceInterface::is_screencast

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 125 · prototype

```
bool webrtc::VideoTrackSourceInterface::is_screencast() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983235"></a>

## webrtc::VideoTrackSourceInterface::needs_denoising

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 132 · prototype

```
absl::optional<bool> webrtc::VideoTrackSourceInterface::needs_denoising() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983236"></a>

## webrtc::VideoTrackSourceInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 138 · prototype

```
bool webrtc::VideoTrackSourceInterface::GetStats(Stats * stats)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983237"></a>

## webrtc::VideoTrackSourceInterface::SupportsEncodedOutput

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 141 · prototype

```
bool webrtc::VideoTrackSourceInterface::SupportsEncodedOutput() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983238"></a>

## webrtc::VideoTrackSourceInterface::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 145 · prototype

```
void webrtc::VideoTrackSourceInterface::GenerateKeyFrame()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983239"></a>

## webrtc::VideoTrackSourceInterface::AddEncodedSink

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 150 · prototype

```
void webrtc::VideoTrackSourceInterface::AddEncodedSink(rtc::VideoSinkInterface<RecordableEncodedFrame> * sink)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983240"></a>

## webrtc::VideoTrackSourceInterface::RemoveEncodedSink

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 154 · prototype

```
void webrtc::VideoTrackSourceInterface::RemoveEncodedSink(rtc::VideoSinkInterface<RecordableEncodedFrame> * sink)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983241"></a>

## webrtc::VideoTrackSourceInterface::ProcessConstraints

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 161 · function

```
void webrtc::VideoTrackSourceInterface::ProcessConstraints(const webrtc::VideoTrackSourceConstraints & constraints)
```

AST · строки 161–162

```
162 Пустое тело функции.
```

<a id="sym-1983242"></a>

## webrtc::VideoTrackSourceInterface::~VideoTrackSourceInterface

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 165 · prototype

```
webrtc::VideoTrackSourceInterface::~VideoTrackSourceInterface()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983243"></a>

## webrtc::VideoTrackInterface::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 185 · function

```
void webrtc::VideoTrackInterface::AddOrUpdateSink(rtc::VideoSinkInterface<VideoFrame> * sink,const rtc::VideoSinkWants & wants)
```

AST · строки 185–186

```
186 Пустое тело функции.
```

<a id="sym-1983244"></a>

## webrtc::VideoTrackInterface::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 187 · function

```
void webrtc::VideoTrackInterface::RemoveSink(rtc::VideoSinkInterface<VideoFrame> * sink)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1983245"></a>

## webrtc::VideoTrackInterface::GetSource

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 189 · prototype

```
VideoTrackSourceInterface * webrtc::VideoTrackInterface::GetSource() const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983246"></a>

## webrtc::VideoTrackInterface::content_hint

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 191 · prototype

```
ContentHint webrtc::VideoTrackInterface::content_hint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983247"></a>

## webrtc::VideoTrackInterface::set_content_hint

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 192 · function

```
void webrtc::VideoTrackInterface::set_content_hint(ContentHint hint)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1983248"></a>

## webrtc::VideoTrackInterface::~VideoTrackInterface

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 195 · prototype

```
webrtc::VideoTrackInterface::~VideoTrackInterface()
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983249"></a>

## webrtc::AudioTrackSinkInterface::OnData

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 201 · function

```
void webrtc::AudioTrackSinkInterface::OnData(const void * audio_data,int bits_per_sample,int sample_rate,size_t number_of_channels,size_t number_of_frames)
```

AST · строки 201–207

```
206 Операция — RTC_DCHECK_NOTREACHED() << "This method must be overridden, or not used."
```

<a id="sym-1983250"></a>

## webrtc::AudioTrackSinkInterface::OnData

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 213 · function

```
void webrtc::AudioTrackSinkInterface::OnData(const void * audio_data,int bits_per_sample,int sample_rate,size_t number_of_channels,size_t number_of_frames,absl::optional<int64_t> absolute_capture_timestamp_ms)
```

Возвращает результат OnData с аргументами audio_data, bits_per_sample, sample_rate, number_of_channels, number_of_frames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–223

```
221 Возвращает OnData(audio_data, bits_per_sample, sample_rate, number_of_channels, number_of_frames)
```

<a id="sym-1983251"></a>

## webrtc::AudioTrackSinkInterface::NumPreferredChannels

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 228 · function

```
int webrtc::AudioTrackSinkInterface::NumPreferredChannels() const
```

AST · строки 228–228

```
228 Возвращает -1
```

<a id="sym-1983252"></a>

## webrtc::AudioTrackSinkInterface::~AudioTrackSinkInterface

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 231 · function

```
webrtc::AudioTrackSinkInterface::~AudioTrackSinkInterface()
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-1983253"></a>

## webrtc::AudioSourceInterface::AudioObserver::OnSetVolume

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 240 · prototype

```
void webrtc::AudioSourceInterface::AudioObserver::OnSetVolume(double volume)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983254"></a>

## webrtc::AudioSourceInterface::AudioObserver::~AudioObserver

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 243 · function

```
webrtc::AudioSourceInterface::AudioObserver::~AudioObserver()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1983255"></a>

## webrtc::AudioSourceInterface::SetVolume

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 252 · function

```
void webrtc::AudioSourceInterface::SetVolume(double volume)
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-1983256"></a>

## webrtc::AudioSourceInterface::RegisterAudioObserver

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 255 · function

```
void webrtc::AudioSourceInterface::RegisterAudioObserver(AudioObserver * observer)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1983257"></a>

## webrtc::AudioSourceInterface::UnregisterAudioObserver

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 256 · function

```
void webrtc::AudioSourceInterface::UnregisterAudioObserver(AudioObserver * observer)
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1983258"></a>

## webrtc::AudioSourceInterface::AddSink

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 259 · function

```
void webrtc::AudioSourceInterface::AddSink(AudioTrackSinkInterface * sink)
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-1983259"></a>

## webrtc::AudioSourceInterface::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 260 · function

```
void webrtc::AudioSourceInterface::RemoveSink(AudioTrackSinkInterface * sink)
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-1983260"></a>

## webrtc::AudioSourceInterface::options

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 265 · prototype

```
const cricket::AudioOptions webrtc::AudioSourceInterface::options() const
```

Комментарий исходника

```
Returns options for the AudioSource.
(for some of the settings this approach is broken, e.g. setting
audio network adaptation on the source is the wrong layer of abstraction).
```

<a id="sym-1983261"></a>

## webrtc::AudioProcessorInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 282 · prototype

```
AudioProcessorStatistics webrtc::AudioProcessorInterface::GetStats(bool has_remote_tracks)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983262"></a>

## webrtc::AudioProcessorInterface::~AudioProcessorInterface

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 285 · prototype

```
webrtc::AudioProcessorInterface::~AudioProcessorInterface()
```

Явное объявление · строки 285–285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983263"></a>

## webrtc::AudioTrackInterface::GetSource

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 292 · prototype

```
AudioSourceInterface * webrtc::AudioTrackInterface::GetSource() const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983264"></a>

## webrtc::AudioTrackInterface::AddSink

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 295 · prototype

```
void webrtc::AudioTrackInterface::AddSink(AudioTrackSinkInterface * sink)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983265"></a>

## webrtc::AudioTrackInterface::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 296 · prototype

```
void webrtc::AudioTrackInterface::RemoveSink(AudioTrackSinkInterface * sink)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983266"></a>

## webrtc::AudioTrackInterface::GetSignalLevel

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 302 · prototype

```
bool webrtc::AudioTrackInterface::GetSignalLevel(int * level)
```

Комментарий исходника

```
Get the signal level from the audio track.
Return true on success, otherwise false.
TODO(deadbeef): Change the interface to int GetSignalLevel() and pure
virtual after it's implemented in chromium.
```

<a id="sym-1983267"></a>

## webrtc::AudioTrackInterface::GetAudioProcessor

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 307 · prototype

```
rtc::scoped_refptr<AudioProcessorInterface> webrtc::AudioTrackInterface::GetAudioProcessor()
```

Комментарий исходника

```
Get the audio processor used by the audio track. Return null if the track
does not have any processor.
TODO(deadbeef): Make the interface pure virtual.
```

<a id="sym-1983268"></a>

## webrtc::AudioTrackInterface::~AudioTrackInterface

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 310 · prototype

```
webrtc::AudioTrackInterface::~AudioTrackInterface()
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983269"></a>

## webrtc::MediaStreamInterface::id

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 327 · prototype

```
std::string webrtc::MediaStreamInterface::id() const
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983270"></a>

## webrtc::MediaStreamInterface::GetAudioTracks

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 329 · prototype

```
AudioTrackVector webrtc::MediaStreamInterface::GetAudioTracks()
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983271"></a>

## webrtc::MediaStreamInterface::GetVideoTracks

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 330 · prototype

```
VideoTrackVector webrtc::MediaStreamInterface::GetVideoTracks()
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983272"></a>

## webrtc::MediaStreamInterface::FindAudioTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 331 · prototype

```
rtc::scoped_refptr<AudioTrackInterface> webrtc::MediaStreamInterface::FindAudioTrack(const std::string & track_id)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983273"></a>

## webrtc::MediaStreamInterface::FindVideoTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 333 · prototype

```
rtc::scoped_refptr<VideoTrackInterface> webrtc::MediaStreamInterface::FindVideoTrack(const std::string & track_id)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983274"></a>

## webrtc::MediaStreamInterface::AddTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 340 · function

```
bool webrtc::MediaStreamInterface::AddTrack(rtc::scoped_refptr<AudioTrackInterface> track)
```

Передаёт управление RTC_CHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 340–342

```
341 Вызывает RTC_CHECK_NOTREACHED()
```

<a id="sym-1983275"></a>

## webrtc::MediaStreamInterface::AddTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 343 · function

```
bool webrtc::MediaStreamInterface::AddTrack(rtc::scoped_refptr<VideoTrackInterface> track)
```

Передаёт управление RTC_CHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 343–345

```
344 Вызывает RTC_CHECK_NOTREACHED()
```

<a id="sym-1983276"></a>

## webrtc::MediaStreamInterface::RemoveTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 346 · function

```
bool webrtc::MediaStreamInterface::RemoveTrack(rtc::scoped_refptr<AudioTrackInterface> track)
```

Передаёт управление RTC_CHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 346–348

```
347 Вызывает RTC_CHECK_NOTREACHED()
```

<a id="sym-1983277"></a>

## webrtc::MediaStreamInterface::RemoveTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 349 · function

```
bool webrtc::MediaStreamInterface::RemoveTrack(rtc::scoped_refptr<VideoTrackInterface> track)
```

Передаёт управление RTC_CHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 349–351

```
350 Вызывает RTC_CHECK_NOTREACHED()
```

<a id="sym-1983278"></a>

## webrtc::MediaStreamInterface::AddTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 353 · function

```
bool webrtc::MediaStreamInterface::AddTrack(AudioTrackInterface * track)
```

AST · строки 353–356

```
355 Возвращает AddTrack(rtc::scoped_refptr<AudioTrackInterface>(track))
```

<a id="sym-1983279"></a>

## webrtc::MediaStreamInterface::AddTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 357 · function

```
bool webrtc::MediaStreamInterface::AddTrack(VideoTrackInterface * track)
```

AST · строки 357–360

```
359 Возвращает AddTrack(rtc::scoped_refptr<VideoTrackInterface>(track))
```

<a id="sym-1983280"></a>

## webrtc::MediaStreamInterface::RemoveTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 361 · function

```
bool webrtc::MediaStreamInterface::RemoveTrack(AudioTrackInterface * track)
```

AST · строки 361–364

```
363 Возвращает RemoveTrack(rtc::scoped_refptr<AudioTrackInterface>(track))
```

<a id="sym-1983281"></a>

## webrtc::MediaStreamInterface::RemoveTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 365 · function

```
bool webrtc::MediaStreamInterface::RemoveTrack(VideoTrackInterface * track)
```

AST · строки 365–368

```
367 Возвращает RemoveTrack(rtc::scoped_refptr<VideoTrackInterface>(track))
```

<a id="sym-1983282"></a>

## webrtc::MediaStreamInterface::~MediaStreamInterface

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_interface.h, строка 371 · prototype

```
webrtc::MediaStreamInterface::~MediaStreamInterface()
```

Явное объявление · строки 371–371

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983283"></a>

## webrtc::MediaStreamTrack::id

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_track.h, строка 29 · function

```
std::string webrtc::MediaStreamTrack::id() const
```

AST · строки 29–29

```
29 Возвращает id_
```

<a id="sym-1983284"></a>

## webrtc::MediaStreamTrack::state

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_track.h, строка 30 · function

```
MediaStreamTrackInterface::TrackState webrtc::MediaStreamTrack::state() const
```

AST · строки 30–32

```
31 Возвращает state_
```

<a id="sym-1983285"></a>

## webrtc::MediaStreamTrack::enabled

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_track.h, строка 33 · function

```
bool webrtc::MediaStreamTrack::enabled() const
```

AST · строки 33–33

```
33 Возвращает enabled_
```

<a id="sym-1983286"></a>

## webrtc::MediaStreamTrack::set_enabled

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_track.h, строка 34 · function

```
bool webrtc::MediaStreamTrack::set_enabled(bool enable)
```

AST · строки 34–41

```
35 Объявляет — bool fire_on_change = (enable != enabled_);
36 Записывает в enabled_ значение enable
37 Если (fire_on_change)
38   Вызывает Notifier<T>::FireOnChanged()
40 Возвращает fire_on_change
```

<a id="sym-1983287"></a>

## webrtc::MediaStreamTrack::set_ended

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_track.h, строка 42 · function

```
void webrtc::MediaStreamTrack::set_ended()
```

Передаёт управление set_state с аргументами MediaStreamTrackInterface::TrackState::kEnded. Сам вызов записан как отдельная инструкция.

AST · строки 42–42

```
42 Вызывает set_state(MediaStreamTrackInterface::TrackState::kEnded)
```

<a id="sym-1983288"></a>

## webrtc::MediaStreamTrack::MediaStreamTrack

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_track.h, строка 45 · function

```
webrtc::MediaStreamTrack::MediaStreamTrack(absl::string_view id)
```

AST · строки 45–46

```
46 Инициализирует — : enabled_(true), id_(id), state_(MediaStreamTrackInterface::kLive)
46 Пустое тело функции.
```

<a id="sym-1983289"></a>

## webrtc::MediaStreamTrack::set_state

Source/ThirdParty/WebRTC/5414/Include/api/media_stream_track.h, строка 48 · function

```
bool webrtc::MediaStreamTrack::set_state(MediaStreamTrackInterface::TrackState new_state)
```

AST · строки 48–54

```
49 Объявляет — bool fire_on_change = (state_ != new_state);
50 Записывает в state_ значение new_state
51 Если (fire_on_change)
52   Вызывает Notifier<T>::FireOnChanged()
53 Возвращает true
```

<a id="sym-1983290"></a>

## cricket::MediaTypeToString

Source/ThirdParty/WebRTC/5414/Include/api/media_types.h, строка 34 · prototype

```
RTC_EXPORT std::string cricket::MediaTypeToString(MediaType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983291"></a>

## webrtc::Metronome::~Metronome

Source/ThirdParty/WebRTC/5414/Include/api/metronome/metronome.h, строка 33 · prototype

```
webrtc::Metronome::~Metronome()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983292"></a>

## webrtc::Metronome::RequestCallOnNextTick

Source/ThirdParty/WebRTC/5414/Include/api/metronome/metronome.h, строка 39 · function

```
void webrtc::Metronome::RequestCallOnNextTick(absl::AnyInvocable<void ()&&> callback)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1983293"></a>

## webrtc::Metronome::TickPeriod

Source/ThirdParty/WebRTC/5414/Include/api/metronome/metronome.h, строка 42 · prototype

```
TimeDelta webrtc::Metronome::TickPeriod() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983294"></a>

## webrtc::test::ForcedTickMetronome::ForcedTickMetronome

Source/ThirdParty/WebRTC/5414/Include/api/metronome/test/fake_metronome.h, строка 33 · prototype

```
webrtc::test::ForcedTickMetronome::ForcedTickMetronome(TimeDelta tick_period)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983295"></a>

## webrtc::test::ForcedTickMetronome::Tick

Source/ThirdParty/WebRTC/5414/Include/api/metronome/test/fake_metronome.h, строка 36 · prototype

```
void webrtc::test::ForcedTickMetronome::Tick()
```

Комментарий исходника

```
Forces all TickListeners to run `OnTick`.
```

<a id="sym-1983296"></a>

## webrtc::test::ForcedTickMetronome::NumListeners

Source/ThirdParty/WebRTC/5414/Include/api/metronome/test/fake_metronome.h, строка 37 · prototype

```
size_t webrtc::test::ForcedTickMetronome::NumListeners()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983297"></a>

## webrtc::test::ForcedTickMetronome::RequestCallOnNextTick

Source/ThirdParty/WebRTC/5414/Include/api/metronome/test/fake_metronome.h, строка 40 · prototype

```
void webrtc::test::ForcedTickMetronome::RequestCallOnNextTick(absl::AnyInvocable<void ()&&> callback)
```

Комментарий исходника

```
Metronome implementation.
```

<a id="sym-1983298"></a>

## webrtc::test::ForcedTickMetronome::TickPeriod

Source/ThirdParty/WebRTC/5414/Include/api/metronome/test/fake_metronome.h, строка 41 · prototype

```
TimeDelta webrtc::test::ForcedTickMetronome::TickPeriod() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983299"></a>

## webrtc::test::FakeMetronome::FakeMetronome

Source/ThirdParty/WebRTC/5414/Include/api/metronome/test/fake_metronome.h, строка 56 · prototype

```
webrtc::test::FakeMetronome::FakeMetronome(TimeDelta tick_period)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983300"></a>

## webrtc::test::FakeMetronome::RequestCallOnNextTick

Source/ThirdParty/WebRTC/5414/Include/api/metronome/test/fake_metronome.h, строка 59 · prototype

```
void webrtc::test::FakeMetronome::RequestCallOnNextTick(absl::AnyInvocable<void ()&&> callback)
```

Комментарий исходника

```
Metronome implementation.
```

<a id="sym-1983301"></a>

## webrtc::test::FakeMetronome::TickPeriod

Source/ThirdParty/WebRTC/5414/Include/api/metronome/test/fake_metronome.h, строка 60 · prototype

```
TimeDelta webrtc::test::FakeMetronome::TickPeriod() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983302"></a>

## webrtc::CustomNetEqFactory::CustomNetEqFactory

Source/ThirdParty/WebRTC/5414/Include/api/neteq/custom_neteq_factory.h, строка 28 · prototype

```
webrtc::CustomNetEqFactory::CustomNetEqFactory(std::unique_ptr<NetEqControllerFactory> controller_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983303"></a>

## webrtc::CustomNetEqFactory::CustomNetEqFactory

Source/ThirdParty/WebRTC/5414/Include/api/neteq/custom_neteq_factory.h, строка 31 · prototype

```
webrtc::CustomNetEqFactory::CustomNetEqFactory(const CustomNetEqFactory &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983304"></a>

## webrtc::CustomNetEqFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/api/neteq/custom_neteq_factory.h, строка 32 · prototype

```
CustomNetEqFactory & webrtc::CustomNetEqFactory::operator =(const CustomNetEqFactory &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983305"></a>

## webrtc::CustomNetEqFactory::CreateNetEq

Source/ThirdParty/WebRTC/5414/Include/api/neteq/custom_neteq_factory.h, строка 34 · prototype

```
std::unique_ptr<NetEq> webrtc::CustomNetEqFactory::CreateNetEq(const NetEq::Config & config,const rtc::scoped_refptr<AudioDecoderFactory> & decoder_factory,Clock * clock) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983306"></a>

## webrtc::DefaultNetEqControllerFactory::DefaultNetEqControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/neteq/default_neteq_controller_factory.h, строка 23 · prototype

```
webrtc::DefaultNetEqControllerFactory::DefaultNetEqControllerFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983307"></a>

## webrtc::DefaultNetEqControllerFactory::DefaultNetEqControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/neteq/default_neteq_controller_factory.h, строка 25 · prototype

```
webrtc::DefaultNetEqControllerFactory::DefaultNetEqControllerFactory(const DefaultNetEqControllerFactory &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983308"></a>

## webrtc::DefaultNetEqControllerFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/api/neteq/default_neteq_controller_factory.h, строка 26 · prototype

```
DefaultNetEqControllerFactory & webrtc::DefaultNetEqControllerFactory::operator =(const DefaultNetEqControllerFactory &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983309"></a>

## webrtc::DefaultNetEqControllerFactory::CreateNetEqController

Source/ThirdParty/WebRTC/5414/Include/api/neteq/default_neteq_controller_factory.h, строка 29 · prototype

```
std::unique_ptr<NetEqController> webrtc::DefaultNetEqControllerFactory::CreateNetEqController(const NetEqController::Config & config) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983310"></a>

## webrtc::NetEq::Config::Config

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 122 · prototype

```
webrtc::NetEq::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983311"></a>

## webrtc::NetEq::Config::Config

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 123 · prototype

```
webrtc::NetEq::Config::Config(const Config &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983312"></a>

## webrtc::NetEq::Config::Config

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 124 · prototype

```
webrtc::NetEq::Config::Config(Config &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983313"></a>

## webrtc::NetEq::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 125 · prototype

```
webrtc::NetEq::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983314"></a>

## webrtc::NetEq::Config::operator =

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 126 · prototype

```
Config & webrtc::NetEq::Config::operator =(const Config &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983315"></a>

## webrtc::NetEq::Config::operator =

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 127 · prototype

```
Config & webrtc::NetEq::Config::operator =(Config &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983316"></a>

## webrtc::NetEq::Config::ToString

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 129 · prototype

```
std::string webrtc::NetEq::Config::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983317"></a>

## webrtc::NetEq::~NetEq

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 184 · function

```
webrtc::NetEq::~NetEq()
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-1983318"></a>

## webrtc::NetEq::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 188 · prototype

```
int webrtc::NetEq::InsertPacket(const RTPHeader & rtp_header,rtc::ArrayView<const uint8_t> payload)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983319"></a>

## webrtc::NetEq::InsertEmptyPacket

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 195 · prototype

```
void webrtc::NetEq::InsertEmptyPacket(const RTPHeader & rtp_header)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983320"></a>

## webrtc::NetEq::GetAudio

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 212 · prototype

```
int webrtc::NetEq::GetAudio(AudioFrame * audio_frame,bool * muted,int * current_sample_rate_hz=nullptr,absl::optional<Operation> action_override=absl::nullopt)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983321"></a>

## webrtc::NetEq::SetCodecs

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 219 · prototype

```
void webrtc::NetEq::SetCodecs(const std::map<int,SdpAudioFormat> & codecs)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983322"></a>

## webrtc::NetEq::RegisterPayloadType

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 223 · prototype

```
bool webrtc::NetEq::RegisterPayloadType(int rtp_payload_type,const SdpAudioFormat & audio_format)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983323"></a>

## webrtc::NetEq::RemovePayloadType

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 229 · prototype

```
int webrtc::NetEq::RemovePayloadType(uint8_t rtp_payload_type)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983324"></a>

## webrtc::NetEq::RemoveAllPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 232 · prototype

```
void webrtc::NetEq::RemoveAllPayloadTypes()
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983325"></a>

## webrtc::NetEq::SetMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 238 · prototype

```
bool webrtc::NetEq::SetMinimumDelay(int delay_ms)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983326"></a>

## webrtc::NetEq::SetMaximumDelay

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 244 · prototype

```
bool webrtc::NetEq::SetMaximumDelay(int delay_ms)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983327"></a>

## webrtc::NetEq::SetBaseMinimumDelayMs

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 251 · prototype

```
bool webrtc::NetEq::SetBaseMinimumDelayMs(int delay_ms)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983328"></a>

## webrtc::NetEq::GetBaseMinimumDelayMs

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 254 · prototype

```
int webrtc::NetEq::GetBaseMinimumDelayMs() const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983329"></a>

## webrtc::NetEq::TargetDelayMs

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 258 · prototype

```
int webrtc::NetEq::TargetDelayMs() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983330"></a>

## webrtc::NetEq::FilteredCurrentDelayMs

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 263 · prototype

```
int webrtc::NetEq::FilteredCurrentDelayMs() const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983331"></a>

## webrtc::NetEq::NetworkStatistics

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 267 · prototype

```
int webrtc::NetEq::NetworkStatistics(NetEqNetworkStatistics * stats)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983332"></a>

## webrtc::NetEq::CurrentNetworkStatistics

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 270 · prototype

```
NetEqNetworkStatistics webrtc::NetEq::CurrentNetworkStatistics() const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983333"></a>

## webrtc::NetEq::GetLifetimeStatistics

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 274 · prototype

```
NetEqLifetimeStatistics webrtc::NetEq::GetLifetimeStatistics() const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983334"></a>

## webrtc::NetEq::GetOperationsAndState

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 278 · prototype

```
NetEqOperationsAndState webrtc::NetEq::GetOperationsAndState() const
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983335"></a>

## webrtc::NetEq::EnableVad

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 282 · prototype

```
void webrtc::NetEq::EnableVad()
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983336"></a>

## webrtc::NetEq::DisableVad

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 285 · prototype

```
void webrtc::NetEq::DisableVad()
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983337"></a>

## webrtc::NetEq::GetPlayoutTimestamp

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 289 · prototype

```
absl::optional<uint32_t> webrtc::NetEq::GetPlayoutTimestamp() const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983338"></a>

## webrtc::NetEq::last_output_sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 294 · prototype

```
int webrtc::NetEq::last_output_sample_rate_hz() const
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983339"></a>

## webrtc::NetEq::GetDecoderFormat

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 298 · prototype

```
absl::optional<DecoderFormat> webrtc::NetEq::GetDecoderFormat(int payload_type) const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983340"></a>

## webrtc::NetEq::FlushBuffers

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 302 · prototype

```
void webrtc::NetEq::FlushBuffers()
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983341"></a>

## webrtc::NetEq::EnableNack

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 307 · prototype

```
void webrtc::NetEq::EnableNack(size_t max_nack_list_size)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983342"></a>

## webrtc::NetEq::DisableNack

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 309 · prototype

```
void webrtc::NetEq::DisableNack()
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983343"></a>

## webrtc::NetEq::GetNackList

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 313 · prototype

```
std::vector<uint16_t> webrtc::NetEq::GetNackList(int64_t round_trip_time_ms) const
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983344"></a>

## webrtc::NetEq::SyncBufferSizeMs

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq.h, строка 318 · prototype

```
int webrtc::NetEq::SyncBufferSizeMs() const
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983345"></a>

## webrtc::NetEqController::~NetEqController

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 109 · prototype

```
webrtc::NetEqController::~NetEqController()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983346"></a>

## webrtc::NetEqController::Reset

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 112 · prototype

```
void webrtc::NetEqController::Reset()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983347"></a>

## webrtc::NetEqController::SoftReset

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 115 · prototype

```
void webrtc::NetEqController::SoftReset()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983348"></a>

## webrtc::NetEqController::GetDecision

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 126 · prototype

```
NetEq::Operation webrtc::NetEqController::GetDecision(const NetEqStatus & status,bool * reset_decoder)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983349"></a>

## webrtc::NetEqController::RegisterEmptyPacket

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 130 · prototype

```
void webrtc::NetEqController::RegisterEmptyPacket()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983350"></a>

## webrtc::NetEqController::SetSampleRate

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 133 · prototype

```
void webrtc::NetEqController::SetSampleRate(int fs_hz,size_t output_size_samples)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983351"></a>

## webrtc::NetEqController::SetMaximumDelay

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 137 · prototype

```
bool webrtc::NetEqController::SetMaximumDelay(int delay_ms)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983352"></a>

## webrtc::NetEqController::SetMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 138 · prototype

```
bool webrtc::NetEqController::SetMinimumDelay(int delay_ms)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983353"></a>

## webrtc::NetEqController::SetBaseMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 144 · prototype

```
bool webrtc::NetEqController::SetBaseMinimumDelay(int delay_ms)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983354"></a>

## webrtc::NetEqController::GetBaseMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 145 · prototype

```
int webrtc::NetEqController::GetBaseMinimumDelay() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983355"></a>

## webrtc::NetEqController::CngRfc3389On

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 148 · prototype

```
bool webrtc::NetEqController::CngRfc3389On() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983356"></a>

## webrtc::NetEqController::CngOff

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 149 · prototype

```
bool webrtc::NetEqController::CngOff() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983357"></a>

## webrtc::NetEqController::SetCngOff

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 152 · prototype

```
void webrtc::NetEqController::SetCngOff()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983358"></a>

## webrtc::NetEqController::ExpandDecision

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 158 · prototype

```
void webrtc::NetEqController::ExpandDecision(NetEq::Operation operation)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983359"></a>

## webrtc::NetEqController::AddSampleMemory

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 161 · prototype

```
void webrtc::NetEqController::AddSampleMemory(int32_t value)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983360"></a>

## webrtc::NetEqController::TargetLevelMs

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 164 · prototype

```
int webrtc::NetEqController::TargetLevelMs() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983361"></a>

## webrtc::NetEqController::UnlimitedTargetLevelMs

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 170 · function

```
int webrtc::NetEqController::UnlimitedTargetLevelMs() const
```

AST · строки 170–170

```
170 Возвращает 0
```

<a id="sym-1983362"></a>

## webrtc::NetEqController::PacketArrived

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 174 · prototype

```
absl::optional<int> webrtc::NetEqController::PacketArrived(int fs_hz,bool should_update_stats,const PacketArrivedInfo & info)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983363"></a>

## webrtc::NetEqController::NotifyMutedState

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 180 · function

```
void webrtc::NetEqController::NotifyMutedState()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1983364"></a>

## webrtc::NetEqController::PeakFound

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 183 · prototype

```
bool webrtc::NetEqController::PeakFound() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983365"></a>

## webrtc::NetEqController::GetFilteredBufferLevel

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 186 · prototype

```
int webrtc::NetEqController::GetFilteredBufferLevel() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983366"></a>

## webrtc::NetEqController::set_sample_memory

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 189 · prototype

```
void webrtc::NetEqController::set_sample_memory(int32_t value)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983367"></a>

## webrtc::NetEqController::noise_fast_forward

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 190 · prototype

```
size_t webrtc::NetEqController::noise_fast_forward() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983368"></a>

## webrtc::NetEqController::packet_length_samples

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 191 · prototype

```
size_t webrtc::NetEqController::packet_length_samples() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983369"></a>

## webrtc::NetEqController::set_packet_length_samples

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 192 · prototype

```
void webrtc::NetEqController::set_packet_length_samples(size_t value)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983370"></a>

## webrtc::NetEqController::set_prev_time_scale

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller.h, строка 193 · prototype

```
void webrtc::NetEqController::set_prev_time_scale(bool value)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983371"></a>

## webrtc::NetEqControllerFactory::~NetEqControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller_factory.h, строка 24 · prototype

```
webrtc::NetEqControllerFactory::~NetEqControllerFactory()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983372"></a>

## webrtc::NetEqControllerFactory::CreateNetEqController

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_controller_factory.h, строка 27 · prototype

```
std::unique_ptr<NetEqController> webrtc::NetEqControllerFactory::CreateNetEqController(const NetEqController::Config & config) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983373"></a>

## webrtc::NetEqFactory::~NetEqFactory

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_factory.h, строка 25 · prototype

```
webrtc::NetEqFactory::~NetEqFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983374"></a>

## webrtc::NetEqFactory::CreateNetEq

Source/ThirdParty/WebRTC/5414/Include/api/neteq/neteq_factory.h, строка 30 · prototype

```
std::unique_ptr<NetEq> webrtc::NetEqFactory::CreateNetEq(const NetEq::Config & config,const rtc::scoped_refptr<AudioDecoderFactory> & decoder_factory,Clock * clock) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983375"></a>

## webrtc::TickTimer::Stopwatch::Stopwatch

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 36 · prototype

```
webrtc::TickTimer::Stopwatch::Stopwatch(const TickTimer & ticktimer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983376"></a>

## webrtc::TickTimer::Stopwatch::ElapsedTicks

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 38 · function

```
uint64_t webrtc::TickTimer::Stopwatch::ElapsedTicks() const
```

AST · строки 38–38

```
38 Возвращает ticktimer_.ticks() - starttick_
```

<a id="sym-1983377"></a>

## webrtc::TickTimer::Stopwatch::ElapsedMs

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 40 · function

```
uint64_t webrtc::TickTimer::Stopwatch::ElapsedMs() const
```

AST · строки 40–46

```
41 Объявляет — const uint64_t elapsed_ticks = ticktimer_.ticks() - starttick_;
42 Объявляет — const int ms_per_tick = ticktimer_.ms_per_tick();
43 Возвращает elapsed_ticks < UINT64_MAX / ms_per_tick ? elapsed_ticks * ms_per_tick : UINT64_MAX
```

<a id="sym-1983378"></a>

## webrtc::TickTimer::Countdown::Countdown

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 62 · prototype

```
webrtc::TickTimer::Countdown::Countdown(const TickTimer & ticktimer,uint64_t ticks_to_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983379"></a>

## webrtc::TickTimer::Countdown::~Countdown

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 64 · prototype

```
webrtc::TickTimer::Countdown::~Countdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983380"></a>

## webrtc::TickTimer::Countdown::Finished

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 66 · function

```
bool webrtc::TickTimer::Countdown::Finished() const
```

AST · строки 66–68

```
67 Возвращает stopwatch_->ElapsedTicks() >= ticks_to_count_
```

<a id="sym-1983381"></a>

## webrtc::TickTimer::TickTimer

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 75 · function

```
webrtc::TickTimer::TickTimer()
```

AST · строки 75–75

```
75 Инициализирует — : TickTimer(10)
75 Пустое тело функции.
```

<a id="sym-1983382"></a>

## webrtc::TickTimer::TickTimer

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 76 · function

```
webrtc::TickTimer::TickTimer(int ms_per_tick)
```

AST · строки 76–78

```
76 Инициализирует — : ms_per_tick_(ms_per_tick)
77 Вызывает RTC_DCHECK_GT(ms_per_tick_, 0)
```

<a id="sym-1983383"></a>

## webrtc::TickTimer::TickTimer

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 80 · prototype

```
webrtc::TickTimer::TickTimer(const TickTimer &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983384"></a>

## webrtc::TickTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 81 · prototype

```
TickTimer & webrtc::TickTimer::operator =(const TickTimer &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983385"></a>

## webrtc::TickTimer::Increment

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 83 · function

```
void webrtc::TickTimer::Increment()
```

AST · строки 83–83

```
83 Операция — ++ticks_
```

<a id="sym-1983386"></a>

## webrtc::TickTimer::Increment

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 86 · function

```
void webrtc::TickTimer::Increment(uint64_t x)
```

AST · строки 86–86

```
86 Обновляет ticks_ операцией += с x
```

<a id="sym-1983387"></a>

## webrtc::TickTimer::ticks

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 88 · function

```
uint64_t webrtc::TickTimer::ticks() const
```

AST · строки 88–88

```
88 Возвращает ticks_
```

<a id="sym-1983388"></a>

## webrtc::TickTimer::ms_per_tick

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 90 · function

```
int webrtc::TickTimer::ms_per_tick() const
```

AST · строки 90–90

```
90 Возвращает ms_per_tick_
```

<a id="sym-1983389"></a>

## webrtc::TickTimer::GetNewStopwatch

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 95 · function

```
std::unique_ptr<Stopwatch> webrtc::TickTimer::GetNewStopwatch() const
```

AST · строки 95–97

```
96 Возвращает std::unique_ptr<Stopwatch>(new Stopwatch(*this))
```

<a id="sym-1983390"></a>

## webrtc::TickTimer::GetNewCountdown

Source/ThirdParty/WebRTC/5414/Include/api/neteq/tick_timer.h, строка 102 · function

```
std::unique_ptr<Countdown> webrtc::TickTimer::GetNewCountdown(uint64_t ticks_to_count) const
```

AST · строки 102–104

```
103 Возвращает std::unique_ptr<Countdown>(new Countdown(*this, ticks_to_count))
```

<a id="sym-1983391"></a>

## webrtc::NetworkStatePredictor::~NetworkStatePredictor

Source/ThirdParty/WebRTC/5414/Include/api/network_state_predictor.h, строка 36 · function

```
webrtc::NetworkStatePredictor::~NetworkStatePredictor()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1983392"></a>

## webrtc::NetworkStatePredictor::Update

Source/ThirdParty/WebRTC/5414/Include/api/network_state_predictor.h, строка 42 · prototype

```
BandwidthUsage webrtc::NetworkStatePredictor::Update(int64_t send_time_ms,int64_t arrival_time_ms,BandwidthUsage network_state)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983393"></a>

## webrtc::NetworkStatePredictorFactoryInterface::CreateNetworkStatePredictor

Source/ThirdParty/WebRTC/5414/Include/api/network_state_predictor.h, строка 50 · prototype

```
std::unique_ptr<NetworkStatePredictor> webrtc::NetworkStatePredictorFactoryInterface::CreateNetworkStatePredictor()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983394"></a>

## webrtc::NetworkStatePredictorFactoryInterface::~NetworkStatePredictorFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/api/network_state_predictor.h, строка 51 · prototype

```
webrtc::NetworkStatePredictorFactoryInterface::~NetworkStatePredictorFactoryInterface()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983395"></a>

## webrtc::Notifier::Notifier

Source/ThirdParty/WebRTC/5414/Include/api/notifier.h, строка 28 · function

```
webrtc::Notifier::Notifier()
```

Передаёт управление sequence_checker_.Detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает sequence_checker_.Detach()
```

<a id="sym-1983396"></a>

## webrtc::Notifier::RegisterObserver

Source/ThirdParty/WebRTC/5414/Include/api/notifier.h, строка 30 · function

```
void webrtc::Notifier::RegisterObserver(ObserverInterface * observer)
```

AST · строки 30–34

```
31 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
32 Вызывает RTC_DCHECK(observer != nullptr)
33 Вызывает observers_.push_back(observer)
```

<a id="sym-1983397"></a>

## webrtc::Notifier::UnregisterObserver

Source/ThirdParty/WebRTC/5414/Include/api/notifier.h, строка 36 · function

```
void webrtc::Notifier::UnregisterObserver(ObserverInterface * observer)
```

AST · строки 36–45

```
37 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
38 Цикл — for (std::list<ObserverInterface*>::iterator it = observers_.begin(); it != observers_.end(); it++)
40   Если (*it == observer)
41     Вызывает observers_.erase(it)
42     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1983398"></a>

## webrtc::Notifier::FireOnChanged

Source/ThirdParty/WebRTC/5414/Include/api/notifier.h, строка 47 · function

```
void webrtc::Notifier::FireOnChanged()
```

AST · строки 47–57

```
48 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
52 Объявляет — std::list<ObserverInterface*> observers = observers_;
53 Цикл — for (std::list<ObserverInterface*>::iterator it = observers.begin(); it != observers.end(); ++it)
55   Вызывает (*it)->OnChanged()
```

<a id="sym-1983399"></a>

## webrtc::Notifier::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/api/notifier.h, строка 60 · prototype

```
std::list<ObserverInterface * > observers_ webrtc::Notifier::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1983400"></a>

## webrtc::SamplesStatsCounter::SamplesStatsCounter

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 36 · prototype

```
webrtc::SamplesStatsCounter::SamplesStatsCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983401"></a>

## webrtc::SamplesStatsCounter::SamplesStatsCounter

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 37 · prototype

```
webrtc::SamplesStatsCounter::SamplesStatsCounter(size_t expected_samples_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983402"></a>

## webrtc::SamplesStatsCounter::~SamplesStatsCounter

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 38 · prototype

```
webrtc::SamplesStatsCounter::~SamplesStatsCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983403"></a>

## webrtc::SamplesStatsCounter::SamplesStatsCounter

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 39 · prototype

```
webrtc::SamplesStatsCounter::SamplesStatsCounter(const SamplesStatsCounter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983404"></a>

## webrtc::SamplesStatsCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 40 · prototype

```
SamplesStatsCounter & webrtc::SamplesStatsCounter::operator =(const SamplesStatsCounter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983405"></a>

## webrtc::SamplesStatsCounter::SamplesStatsCounter

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 41 · prototype

```
webrtc::SamplesStatsCounter::SamplesStatsCounter(SamplesStatsCounter &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983406"></a>

## webrtc::SamplesStatsCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 42 · prototype

```
SamplesStatsCounter & webrtc::SamplesStatsCounter::operator =(SamplesStatsCounter &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983407"></a>

## webrtc::SamplesStatsCounter::AddSample

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 45 · prototype

```
void webrtc::SamplesStatsCounter::AddSample(double value)
```

Комментарий исходника

```
Adds sample to the stats in amortized O(1) time.
```

<a id="sym-1983408"></a>

## webrtc::SamplesStatsCounter::AddSample

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 46 · prototype

```
void webrtc::SamplesStatsCounter::AddSample(StatsSample sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983409"></a>

## webrtc::SamplesStatsCounter::AddSamples

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 49 · prototype

```
void webrtc::SamplesStatsCounter::AddSamples(const SamplesStatsCounter & other)
```

Комментарий исходника

```
Adds samples from another counter.
```

<a id="sym-1983410"></a>

## webrtc::SamplesStatsCounter::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 52 · function

```
bool webrtc::SamplesStatsCounter::IsEmpty() const
```

Возвращает результат samples_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает samples_.empty()
```

<a id="sym-1983411"></a>

## webrtc::SamplesStatsCounter::NumSamples

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 54 · function

```
int64_t webrtc::SamplesStatsCounter::NumSamples() const
```

Возвращает результат stats_.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает stats_.Size()
```

<a id="sym-1983412"></a>

## webrtc::SamplesStatsCounter::GetMin

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 58 · function

```
double webrtc::SamplesStatsCounter::GetMin() const
```

AST · строки 58–61

```
59 Вызывает RTC_DCHECK(!IsEmpty())
60 Возвращает *stats_.GetMin()
```

<a id="sym-1983413"></a>

## webrtc::SamplesStatsCounter::GetMax

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 64 · function

```
double webrtc::SamplesStatsCounter::GetMax() const
```

AST · строки 64–67

```
65 Вызывает RTC_DCHECK(!IsEmpty())
66 Возвращает *stats_.GetMax()
```

<a id="sym-1983414"></a>

## webrtc::SamplesStatsCounter::GetAverage

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 70 · function

```
double webrtc::SamplesStatsCounter::GetAverage() const
```

AST · строки 70–73

```
71 Вызывает RTC_DCHECK(!IsEmpty())
72 Возвращает *stats_.GetMean()
```

<a id="sym-1983415"></a>

## webrtc::SamplesStatsCounter::GetVariance

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 76 · function

```
double webrtc::SamplesStatsCounter::GetVariance() const
```

AST · строки 76–79

```
77 Вызывает RTC_DCHECK(!IsEmpty())
78 Возвращает *stats_.GetVariance()
```

<a id="sym-1983416"></a>

## webrtc::SamplesStatsCounter::GetStandardDeviation

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 82 · function

```
double webrtc::SamplesStatsCounter::GetStandardDeviation() const
```

AST · строки 82–85

```
83 Вызывает RTC_DCHECK(!IsEmpty())
84 Возвращает *stats_.GetStandardDeviation()
```

<a id="sym-1983417"></a>

## webrtc::SamplesStatsCounter::GetPercentile

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 92 · prototype

```
double webrtc::SamplesStatsCounter::GetPercentile(double percentile)
```

Комментарий исходника

```
Returns percentile in O(nlogn) on first call and in O(1) after, if no
additions were done. This function may not be called if there are no
samples.

`percentile` has to be in [0; 1]. 0 percentile is the min in the array and
1 percentile is the max in the array.
```

<a id="sym-1983418"></a>

## webrtc::SamplesStatsCounter::GetTimedSamples

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 97 · function

```
rtc::ArrayView<const StatsSample> webrtc::SamplesStatsCounter::GetTimedSamples() const
```

AST · строки 97–97

```
97 Возвращает samples_
```

<a id="sym-1983419"></a>

## webrtc::SamplesStatsCounter::GetSamples

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 98 · function

```
std::vector<double> webrtc::SamplesStatsCounter::GetSamples() const
```

AST · строки 98–105

```
99 Объявляет — std::vector<double> out;
100 Вызывает out.reserve(samples_.size())
101 Перебор — for (const auto& sample : samples_)
102   Вызывает out.push_back(sample.value)
104 Возвращает out
```

<a id="sym-1983420"></a>

## webrtc::operator *

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 115 · prototype

```
SamplesStatsCounter webrtc::operator *(const SamplesStatsCounter & counter,double value)
```

Комментарий исходника

```
Multiply all sample values on `value` and return new SamplesStatsCounter
with resulted samples. Doesn't change origin SamplesStatsCounter.
```

<a id="sym-1983421"></a>

## webrtc::operator *

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 116 · function

```
SamplesStatsCounter webrtc::operator *(double value,const SamplesStatsCounter & counter)
```

AST · строки 116–119

```
118 Возвращает counter * value
```

<a id="sym-1983422"></a>

## webrtc::operator /

Source/ThirdParty/WebRTC/5414/Include/api/numerics/samples_stats_counter.h, строка 122 · prototype

```
SamplesStatsCounter webrtc::operator /(const SamplesStatsCounter & counter,double value)
```

Комментарий исходника

```
Divide all sample values on `value` and return new SamplesStatsCounter with
resulted samples. Doesn't change origin SamplesStatsCounter.
```

<a id="sym-1983423"></a>

## rtc::PacketSocketTcpOptions::PacketSocketTcpOptions

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 30 · prototype

```
rtc::PacketSocketTcpOptions::PacketSocketTcpOptions()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983424"></a>

## rtc::PacketSocketTcpOptions::~PacketSocketTcpOptions

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 31 · prototype

```
rtc::PacketSocketTcpOptions::~PacketSocketTcpOptions()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983425"></a>

## rtc::PacketSocketFactory::PacketSocketFactory

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 56 · prototype

```
rtc::PacketSocketFactory::PacketSocketFactory()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983426"></a>

## rtc::PacketSocketFactory::~PacketSocketFactory

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 57 · prototype

```
rtc::PacketSocketFactory::~PacketSocketFactory()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983427"></a>

## rtc::PacketSocketFactory::CreateUdpSocket

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 59 · prototype

```
AsyncPacketSocket * rtc::PacketSocketFactory::CreateUdpSocket(const SocketAddress & address,uint16_t min_port,uint16_t max_port)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983428"></a>

## rtc::PacketSocketFactory::CreateServerTcpSocket

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 62 · prototype

```
AsyncListenSocket * rtc::PacketSocketFactory::CreateServerTcpSocket(const SocketAddress & local_address,uint16_t min_port,uint16_t max_port,int opts)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983429"></a>

## rtc::PacketSocketFactory::CreateClientTcpSocket

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 68 · prototype

```
AsyncPacketSocket * rtc::PacketSocketFactory::CreateClientTcpSocket(const SocketAddress & local_address,const SocketAddress & remote_address,const ProxyInfo & proxy_info,const std::string & user_agent,const PacketSocketTcpOptions & tcp_options)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983430"></a>

## rtc::PacketSocketFactory::CreateAsyncResolver

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 79 · function

```
AsyncResolverInterface * rtc::PacketSocketFactory::CreateAsyncResolver()
```

AST · строки 79–84

```
82 Вызывает RTC_DCHECK_NOTREACHED()
83 Возвращает nullptr
```

<a id="sym-1983431"></a>

## rtc::PacketSocketFactory::CreateAsyncDnsResolver

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 87 · function

```
std::unique_ptr<webrtc::AsyncDnsResolverInterface> rtc::PacketSocketFactory::CreateAsyncDnsResolver()
```

AST · строки 87–91

```
89 Возвращает std::make_unique<webrtc::WrappingAsyncDnsResolver>( CreateAsyncResolver())
```

<a id="sym-1983432"></a>

## rtc::PacketSocketFactory::PacketSocketFactory

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 94 · prototype

```
rtc::PacketSocketFactory::PacketSocketFactory(const PacketSocketFactory &)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983433"></a>

## rtc::PacketSocketFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/api/packet_socket_factory.h, строка 95 · prototype

```
PacketSocketFactory & rtc::PacketSocketFactory::operator =(const PacketSocketFactory &)
```

Явное объявление · строки 95–95

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983434"></a>

## webrtc::StreamCollectionInterface::count

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 152 · prototype

```
size_t webrtc::StreamCollectionInterface::count()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983435"></a>

## webrtc::StreamCollectionInterface::at

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 153 · prototype

```
MediaStreamInterface * webrtc::StreamCollectionInterface::at(size_t index)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983436"></a>

## webrtc::StreamCollectionInterface::find

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 154 · prototype

```
MediaStreamInterface * webrtc::StreamCollectionInterface::find(const std::string & label)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983437"></a>

## webrtc::StreamCollectionInterface::FindAudioTrack

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 155 · prototype

```
MediaStreamTrackInterface * webrtc::StreamCollectionInterface::FindAudioTrack(const std::string & id)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983438"></a>

## webrtc::StreamCollectionInterface::FindVideoTrack

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 156 · prototype

```
MediaStreamTrackInterface * webrtc::StreamCollectionInterface::FindVideoTrack(const std::string & id)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983439"></a>

## webrtc::StreamCollectionInterface::~StreamCollectionInterface

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 160 · prototype

```
webrtc::StreamCollectionInterface::~StreamCollectionInterface()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983440"></a>

## webrtc::StatsObserver::OnComplete

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 165 · prototype

```
void webrtc::StatsObserver::OnComplete(const StatsReports & reports)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983441"></a>

## webrtc::StatsObserver::~StatsObserver

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 168 · prototype

```
webrtc::StatsObserver::~StatsObserver()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983442"></a>

## webrtc::PeerConnectionInterface::AsString

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 189 · prototype

```
absl::string_view webrtc::PeerConnectionInterface::AsString(SignalingState)
```

[Разбор связанной реализации](symbols-1984.md#sym-1983589)

<a id="sym-1983443"></a>

## webrtc::PeerConnectionInterface::AsString

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 197 · prototype

```
absl::string_view webrtc::PeerConnectionInterface::AsString(IceGatheringState state)
```

[Разбор связанной реализации](symbols-1984.md#sym-1983590)

<a id="sym-1983444"></a>

## webrtc::PeerConnectionInterface::AsString

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 208 · prototype

```
absl::string_view webrtc::PeerConnectionInterface::AsString(PeerConnectionState state)
```

[Разбор связанной реализации](symbols-1984.md#sym-1983591)

<a id="sym-1983445"></a>

## webrtc::PeerConnectionInterface::AsString

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 221 · prototype

```
absl::string_view webrtc::PeerConnectionInterface::AsString(IceConnectionState state)
```

[Разбор связанной реализации](symbols-1984.md#sym-1983592)

<a id="sym-1983446"></a>

## webrtc::PeerConnectionInterface::IceServer::IceServer

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 235 · prototype

```
webrtc::PeerConnectionInterface::IceServer::IceServer()
```

Вхождение вызова · строки 235–235

```
235 В теле другой функции вызывается IceServer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983447"></a>

## webrtc::PeerConnectionInterface::IceServer::IceServer

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 236 · prototype

```
webrtc::PeerConnectionInterface::IceServer::IceServer(const IceServer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983448"></a>

## webrtc::PeerConnectionInterface::IceServer::~IceServer

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 237 · prototype

```
webrtc::PeerConnectionInterface::IceServer::~IceServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983449"></a>

## webrtc::PeerConnectionInterface::IceServer::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 258 · function

```
bool webrtc::PeerConnectionInterface::IceServer::operator ==(const IceServer & o) const
```

AST · строки 258–264

```
259 Возвращает uri == o.uri && urls == o.urls && username == o.username && password == o.password && tls_cert_policy == o.tls_cert_policy && hostname == o.hostname && tls_alpn_protocols == o.tls_alpn_protocols && tls_elliptic_curves == o.tls_elliptic_curves
```

<a id="sym-1983450"></a>

## webrtc::PeerConnectionInterface::IceServer::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 265 · function

```
bool webrtc::PeerConnectionInterface::IceServer::operator !=(const IceServer & o) const
```

AST · строки 265–265

```
265 Возвращает !(*this == o)
```

<a id="sym-1983451"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::RTCConfiguration

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 332 · prototype

```
webrtc::PeerConnectionInterface::RTCConfiguration::RTCConfiguration()
```

Вхождение вызова · строки 332–332

```
332 В теле другой функции вызывается RTCConfiguration(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983452"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::RTCConfiguration

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 333 · prototype

```
webrtc::PeerConnectionInterface::RTCConfiguration::RTCConfiguration(const RTCConfiguration &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983453"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::RTCConfiguration

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 334 · prototype

```
webrtc::PeerConnectionInterface::RTCConfiguration::RTCConfiguration(RTCConfigurationType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983454"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::~RTCConfiguration

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 335 · prototype

```
webrtc::PeerConnectionInterface::RTCConfiguration::~RTCConfiguration()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983455"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 337 · prototype

```
bool webrtc::PeerConnectionInterface::RTCConfiguration::operator ==(const RTCConfiguration & o) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983456"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 338 · prototype

```
bool webrtc::PeerConnectionInterface::RTCConfiguration::operator !=(const RTCConfiguration & o) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983457"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::dscp

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 340 · function

```
bool webrtc::PeerConnectionInterface::RTCConfiguration::dscp() const
```

AST · строки 340–340

```
340 Возвращает media_config.enable_dscp
```

<a id="sym-1983458"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::set_dscp

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 341 · function

```
void webrtc::PeerConnectionInterface::RTCConfiguration::set_dscp(bool enable)
```

Выполняет присваивание media_config.enable_dscp из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 341–341

```
341 Записывает в media_config.enable_dscp значение enable
```

<a id="sym-1983459"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::cpu_adaptation

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 343 · function

```
bool webrtc::PeerConnectionInterface::RTCConfiguration::cpu_adaptation() const
```

AST · строки 343–345

```
344 Возвращает media_config.video.enable_cpu_adaptation
```

<a id="sym-1983460"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::set_cpu_adaptation

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 346 · function

```
void webrtc::PeerConnectionInterface::RTCConfiguration::set_cpu_adaptation(bool enable)
```

Выполняет присваивание media_config.video.enable_cpu_adaptation из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–348

```
347 Записывает в media_config.video.enable_cpu_adaptation значение enable
```

<a id="sym-1983461"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::suspend_below_min_bitrate

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 350 · function

```
bool webrtc::PeerConnectionInterface::RTCConfiguration::suspend_below_min_bitrate() const
```

AST · строки 350–352

```
351 Возвращает media_config.video.suspend_below_min_bitrate
```

<a id="sym-1983462"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::set_suspend_below_min_bitrate

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 353 · function

```
void webrtc::PeerConnectionInterface::RTCConfiguration::set_suspend_below_min_bitrate(bool enable)
```

Выполняет присваивание media_config.video.suspend_below_min_bitrate из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 353–355

```
354 Записывает в media_config.video.suspend_below_min_bitrate значение enable
```

<a id="sym-1983463"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::prerenderer_smoothing

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 357 · function

```
bool webrtc::PeerConnectionInterface::RTCConfiguration::prerenderer_smoothing() const
```

AST · строки 357–359

```
358 Возвращает media_config.video.enable_prerenderer_smoothing
```

<a id="sym-1983464"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::set_prerenderer_smoothing

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 360 · function

```
void webrtc::PeerConnectionInterface::RTCConfiguration::set_prerenderer_smoothing(bool enable)
```

Выполняет присваивание media_config.video.enable_prerenderer_smoothing из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–362

```
361 Записывает в media_config.video.enable_prerenderer_smoothing значение enable
```

<a id="sym-1983465"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::experiment_cpu_load_estimator

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 364 · function

```
bool webrtc::PeerConnectionInterface::RTCConfiguration::experiment_cpu_load_estimator() const
```

AST · строки 364–366

```
365 Возвращает media_config.video.experiment_cpu_load_estimator
```

<a id="sym-1983466"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::set_experiment_cpu_load_estimator

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 367 · function

```
void webrtc::PeerConnectionInterface::RTCConfiguration::set_experiment_cpu_load_estimator(bool enable)
```

Выполняет присваивание media_config.video.experiment_cpu_load_estimator из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 367–369

```
368 Записывает в media_config.video.experiment_cpu_load_estimator значение enable
```

<a id="sym-1983467"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::audio_rtcp_report_interval_ms

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 371 · function

```
int webrtc::PeerConnectionInterface::RTCConfiguration::audio_rtcp_report_interval_ms() const
```

AST · строки 371–373

```
372 Возвращает media_config.audio.rtcp_report_interval_ms
```

<a id="sym-1983468"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::set_audio_rtcp_report_interval_ms

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 374 · function

```
void webrtc::PeerConnectionInterface::RTCConfiguration::set_audio_rtcp_report_interval_ms(int audio_rtcp_report_interval_ms)
```

Выполняет присваивание media_config.audio.rtcp_report_interval_ms из audio_rtcp_report_interval_ms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 374–377

```
375 Записывает в media_config.audio.rtcp_report_interval_ms значение audio_rtcp_report_interval_ms
```

<a id="sym-1983469"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::video_rtcp_report_interval_ms

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 379 · function

```
int webrtc::PeerConnectionInterface::RTCConfiguration::video_rtcp_report_interval_ms() const
```

AST · строки 379–381

```
380 Возвращает media_config.video.rtcp_report_interval_ms
```

<a id="sym-1983470"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::set_video_rtcp_report_interval_ms

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 382 · function

```
void webrtc::PeerConnectionInterface::RTCConfiguration::set_video_rtcp_report_interval_ms(int video_rtcp_report_interval_ms)
```

Выполняет присваивание media_config.video.rtcp_report_interval_ms из video_rtcp_report_interval_ms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 382–385

```
383 Записывает в media_config.video.rtcp_report_interval_ms значение video_rtcp_report_interval_ms
```

<a id="sym-1983471"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::min_port

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 390 · function

```
int webrtc::PeerConnectionInterface::RTCConfiguration::min_port() const
```

AST · строки 390–390

```
390 Возвращает port_allocator_config.min_port
```

<a id="sym-1983472"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::set_min_port

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 391 · function

```
void webrtc::PeerConnectionInterface::RTCConfiguration::set_min_port(int port)
```

Выполняет присваивание port_allocator_config.min_port из port. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 391–391

```
391 Записывает в port_allocator_config.min_port значение port
```

<a id="sym-1983473"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::max_port

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 392 · function

```
int webrtc::PeerConnectionInterface::RTCConfiguration::max_port() const
```

AST · строки 392–392

```
392 Возвращает port_allocator_config.max_port
```

<a id="sym-1983474"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::set_max_port

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 393 · function

```
void webrtc::PeerConnectionInterface::RTCConfiguration::set_max_port(int port)
```

Выполняет присваивание port_allocator_config.max_port из port. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 393–393

```
393 Записывает в port_allocator_config.max_port значение port
```

<a id="sym-1983475"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::port_allocator_flags

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 394 · function

```
uint32_t webrtc::PeerConnectionInterface::RTCConfiguration::port_allocator_flags()
```

AST · строки 394–394

```
394 Возвращает port_allocator_config.flags
```

<a id="sym-1983476"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::set_port_allocator_flags

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 395 · function

```
void webrtc::PeerConnectionInterface::RTCConfiguration::set_port_allocator_flags(uint32_t flags)
```

Выполняет присваивание port_allocator_config.flags из flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 395–397

```
396 Записывает в port_allocator_config.flags значение flags
```

<a id="sym-1983477"></a>

## webrtc::PeerConnectionInterface::RTCConfiguration::GetTurnPortPrunePolicy

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 535 · function

```
PortPrunePolicy webrtc::PeerConnectionInterface::RTCConfiguration::GetTurnPortPrunePolicy() const
```

Выбирает возвращаемое выражение по условию prune_turn_ports. При истинном условии вычисляется PRUNE_BASED_ON_PRIORITY, при ложном — turn_port_prune_policy.

AST · строки 535–538

```
536 Возвращает prune_turn_ports ? PRUNE_BASED_ON_PRIORITY : turn_port_prune_policy
```

<a id="sym-1983478"></a>

## webrtc::PeerConnectionInterface::RTCOfferAnswerOptions::RTCOfferAnswerOptions

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 742 · prototype

```
webrtc::PeerConnectionInterface::RTCOfferAnswerOptions::RTCOfferAnswerOptions()
```

Явное объявление · строки 742–742

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983479"></a>

## webrtc::PeerConnectionInterface::RTCOfferAnswerOptions::RTCOfferAnswerOptions

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 744 · function

```
webrtc::PeerConnectionInterface::RTCOfferAnswerOptions::RTCOfferAnswerOptions(int offer_to_receive_video,int offer_to_receive_audio,bool voice_activity_detection,bool ice_restart,bool use_rtp_mux)
```

AST · строки 744–753

```
749 Инициализирует — : offer_to_receive_video(offer_to_receive_video), offer_to_receive_audio(offer_to_receive_audio), voice_activity_detection(voice_activity_detection), ice_restart(ice_restart), use_rtp_mux(use_rtp_mux)
753 Пустое тело функции.
```

<a id="sym-1983480"></a>

## webrtc::PeerConnectionInterface::local_streams

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 768 · prototype

```
rtc::scoped_refptr<StreamCollectionInterface> webrtc::PeerConnectionInterface::local_streams()
```

Явное объявление · строки 768–768

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983481"></a>

## webrtc::PeerConnectionInterface::remote_streams

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 773 · prototype

```
rtc::scoped_refptr<StreamCollectionInterface> webrtc::PeerConnectionInterface::remote_streams()
```

Явное объявление · строки 773–773

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983482"></a>

## webrtc::PeerConnectionInterface::AddStream

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 787 · prototype

```
bool webrtc::PeerConnectionInterface::AddStream(MediaStreamInterface * stream)
```

Явное объявление · строки 787–787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983483"></a>

## webrtc::PeerConnectionInterface::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 795 · prototype

```
void webrtc::PeerConnectionInterface::RemoveStream(MediaStreamInterface * stream)
```

Явное объявление · строки 795–795

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983484"></a>

## webrtc::PeerConnectionInterface::AddTrack

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 805 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpSenderInterface>> webrtc::PeerConnectionInterface::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids)
```

Явное объявление · строки 805–805

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983485"></a>

## webrtc::PeerConnectionInterface::AddTrack

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 814 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpSenderInterface>> webrtc::PeerConnectionInterface::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids,const std::vector<RtpEncodingParameters> & init_send_encodings)
```

Явное объявление · строки 814–814

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983486"></a>

## webrtc::PeerConnectionInterface::RemoveTrackOrError

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 833 · function

```
RTCError webrtc::PeerConnectionInterface::RemoveTrackOrError(rtc::scoped_refptr<RtpSenderInterface> sender)
```

AST · строки 833–837

```
835 Вызывает RTC_CHECK_NOTREACHED()
836 Возвращает RTCError()
```

<a id="sym-1983487"></a>

## webrtc::PeerConnectionInterface::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 864 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnectionInterface::AddTransceiver(rtc::scoped_refptr<MediaStreamTrackInterface> track)
```

Явное объявление · строки 864–864

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983488"></a>

## webrtc::PeerConnectionInterface::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 866 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnectionInterface::AddTransceiver(rtc::scoped_refptr<MediaStreamTrackInterface> track,const RtpTransceiverInit & init)
```

Явное объявление · строки 866–866

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983489"></a>

## webrtc::PeerConnectionInterface::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 875 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnectionInterface::AddTransceiver(cricket::MediaType media_type)
```

Явное объявление · строки 875–875

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983490"></a>

## webrtc::PeerConnectionInterface::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 877 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnectionInterface::AddTransceiver(cricket::MediaType media_type,const RtpTransceiverInit & init)
```

Явное объявление · строки 877–877

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983491"></a>

## webrtc::PeerConnectionInterface::CreateSender

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 894 · prototype

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::PeerConnectionInterface::CreateSender(const std::string & kind,const std::string & stream_id)
```

Явное объявление · строки 894–894

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983492"></a>

## webrtc::PeerConnectionInterface::GetSenders

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 904 · prototype

```
std::vector<rtc::scoped_refptr<RtpSenderInterface>> webrtc::PeerConnectionInterface::GetSenders() const
```

Явное объявление · строки 904–904

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983493"></a>

## webrtc::PeerConnectionInterface::GetReceivers

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 915 · prototype

```
std::vector<rtc::scoped_refptr<RtpReceiverInterface>> webrtc::PeerConnectionInterface::GetReceivers() const
```

Явное объявление · строки 915–915

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983494"></a>

## webrtc::PeerConnectionInterface::GetTransceivers

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 924 · prototype

```
std::vector<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnectionInterface::GetTransceivers() const
```

Явное объявление · строки 924–924

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983495"></a>

## webrtc::PeerConnectionInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 942 · prototype

```
bool webrtc::PeerConnectionInterface::GetStats(StatsObserver * observer,MediaStreamTrackInterface * track,StatsOutputLevel level)
```

Явное объявление · строки 942–942

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983496"></a>

## webrtc::PeerConnectionInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 953 · prototype

```
void webrtc::PeerConnectionInterface::GetStats(RTCStatsCollectorCallback * callback)
```

Явное объявление · строки 953–953

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983497"></a>

## webrtc::PeerConnectionInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 956 · prototype

```
void webrtc::PeerConnectionInterface::GetStats(rtc::scoped_refptr<RtpSenderInterface> selector,rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

Явное объявление · строки 956–956

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983498"></a>

## webrtc::PeerConnectionInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 961 · prototype

```
void webrtc::PeerConnectionInterface::GetStats(rtc::scoped_refptr<RtpReceiverInterface> selector,rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

Явное объявление · строки 961–961

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983499"></a>

## webrtc::PeerConnectionInterface::ClearStatsCache

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 965 · function

```
void webrtc::PeerConnectionInterface::ClearStatsCache()
```

AST · строки 965–965

```
965 Пустое тело функции.
```

<a id="sym-1983500"></a>

## webrtc::PeerConnectionInterface::CreateDataChannelOrError

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 975 · function

```
RTCErrorOr<rtc::scoped_refptr<DataChannelInterface>> webrtc::PeerConnectionInterface::CreateDataChannelOrError(const std::string & label,const DataChannelInit * config)
```

Возвращает результат RTCError с аргументами RTCErrorType::INTERNAL_ERROR, "dummy function called". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–978

```
977 Возвращает RTCError(RTCErrorType::INTERNAL_ERROR, "dummy function called")
```

<a id="sym-1983501"></a>

## webrtc::PeerConnectionInterface::CreateDataChannel

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 982 · function

```
webrtc::PeerConnectionInterface::CreateDataChannel(const std::string & label,const DataChannelInit * config)
```

AST · строки 982–991

```
985 Объявляет — auto result = CreateDataChannelOrError(label, config);
986 Если (!result.ok())
987   Возвращает nullptr
988 Иначе
989   Возвращает result.MoveValue()
```

<a id="sym-1983502"></a>

## webrtc::PeerConnectionInterface::local_description

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 999 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnectionInterface::local_description() const
```

Явное объявление · строки 999–999

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983503"></a>

## webrtc::PeerConnectionInterface::remote_description

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1000 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnectionInterface::remote_description() const
```

Явное объявление · строки 1000–1000

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983504"></a>

## webrtc::PeerConnectionInterface::current_local_description

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1004 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnectionInterface::current_local_description() const
```

Явное объявление · строки 1004–1004

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983505"></a>

## webrtc::PeerConnectionInterface::current_remote_description

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1006 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnectionInterface::current_remote_description() const
```

Явное объявление · строки 1006–1006

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983506"></a>

## webrtc::PeerConnectionInterface::pending_local_description

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1012 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnectionInterface::pending_local_description() const
```

Явное объявление · строки 1012–1012

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983507"></a>

## webrtc::PeerConnectionInterface::pending_remote_description

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1014 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnectionInterface::pending_remote_description() const
```

Явное объявление · строки 1014–1014

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983508"></a>

## webrtc::PeerConnectionInterface::RestartIce

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1023 · prototype

```
void webrtc::PeerConnectionInterface::RestartIce()
```

Явное объявление · строки 1023–1023

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983509"></a>

## webrtc::PeerConnectionInterface::CreateOffer

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1027 · prototype

```
void webrtc::PeerConnectionInterface::CreateOffer(CreateSessionDescriptionObserver * observer,const RTCOfferAnswerOptions & options)
```

Явное объявление · строки 1027–1027

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983510"></a>

## webrtc::PeerConnectionInterface::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1032 · prototype

```
void webrtc::PeerConnectionInterface::CreateAnswer(CreateSessionDescriptionObserver * observer,const RTCOfferAnswerOptions & options)
```

Явное объявление · строки 1032–1032

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983511"></a>

## webrtc::PeerConnectionInterface::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1046 · function

```
void webrtc::PeerConnectionInterface::SetLocalDescription(std::unique_ptr<SessionDescriptionInterface> desc,rtc::scoped_refptr<SetLocalDescriptionObserverInterface> observer)
```

AST · строки 1046–1048

```
1048 Пустое тело функции.
```

<a id="sym-1983512"></a>

## webrtc::PeerConnectionInterface::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1054 · function

```
void webrtc::PeerConnectionInterface::SetLocalDescription(rtc::scoped_refptr<SetLocalDescriptionObserverInterface> observer)
```

AST · строки 1054–1055

```
1055 Пустое тело функции.
```

<a id="sym-1983513"></a>

## webrtc::PeerConnectionInterface::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1063 · prototype

```
void webrtc::PeerConnectionInterface::SetLocalDescription(SetSessionDescriptionObserver * observer,SessionDescriptionInterface * desc)
```

Явное объявление · строки 1063–1063

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983514"></a>

## webrtc::PeerConnectionInterface::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1065 · function

```
void webrtc::PeerConnectionInterface::SetLocalDescription(SetSessionDescriptionObserver * observer)
```

AST · строки 1065–1065

```
1065 Пустое тело функции.
```

<a id="sym-1983515"></a>

## webrtc::PeerConnectionInterface::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1074 · prototype

```
void webrtc::PeerConnectionInterface::SetRemoteDescription(std::unique_ptr<SessionDescriptionInterface> desc,rtc::scoped_refptr<SetRemoteDescriptionObserverInterface> observer)
```

Явное объявление · строки 1074–1074

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983516"></a>

## webrtc::PeerConnectionInterface::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1084 · function

```
void webrtc::PeerConnectionInterface::SetRemoteDescription(SetSessionDescriptionObserver * observer,SessionDescriptionInterface * desc)
```

AST · строки 1084–1085

```
1085 Пустое тело функции.
```

<a id="sym-1983517"></a>

## webrtc::PeerConnectionInterface::ShouldFireNegotiationNeededEvent

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1093 · function

```
bool webrtc::PeerConnectionInterface::ShouldFireNegotiationNeededEvent(uint32_t event_id)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1093–1095

```
1094 Возвращает true
```

<a id="sym-1983518"></a>

## webrtc::PeerConnectionInterface::GetConfiguration

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1097 · prototype

```
PeerConnectionInterface::RTCConfiguration webrtc::PeerConnectionInterface::GetConfiguration()
```

Явное объявление · строки 1097–1097

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983519"></a>

## webrtc::PeerConnectionInterface::SetConfiguration

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1119 · prototype

```
RTCError webrtc::PeerConnectionInterface::SetConfiguration(const PeerConnectionInterface::RTCConfiguration & config)
```

Явное объявление · строки 1119–1119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983520"></a>

## webrtc::PeerConnectionInterface::AddIceCandidate

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1129 · prototype

```
bool webrtc::PeerConnectionInterface::AddIceCandidate(const IceCandidateInterface * candidate)
```

Явное объявление · строки 1129–1129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983521"></a>

## webrtc::PeerConnectionInterface::AddIceCandidate

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1132 · function

```
void webrtc::PeerConnectionInterface::AddIceCandidate(std::unique_ptr<IceCandidateInterface> candidate,std::function<void (RTCError)> callback)
```

AST · строки 1132–1133

```
1133 Пустое тело функции.
```

<a id="sym-1983522"></a>

## webrtc::PeerConnectionInterface::RemoveIceCandidates

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1141 · prototype

```
bool webrtc::PeerConnectionInterface::RemoveIceCandidates(const std::vector<cricket::Candidate> & candidates)
```

Явное объявление · строки 1141–1141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983523"></a>

## webrtc::PeerConnectionInterface::SetBitrate

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1150 · prototype

```
RTCError webrtc::PeerConnectionInterface::SetBitrate(const BitrateSettings & bitrate)
```

Явное объявление · строки 1150–1150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983524"></a>

## webrtc::PeerConnectionInterface::SetAudioPlayout

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1158 · function

```
void webrtc::PeerConnectionInterface::SetAudioPlayout(bool playout)
```

AST · строки 1158–1158

```
1158 Пустое тело функции.
```

<a id="sym-1983525"></a>

## webrtc::PeerConnectionInterface::SetAudioRecording

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1163 · function

```
void webrtc::PeerConnectionInterface::SetAudioRecording(bool recording)
```

AST · строки 1163–1163

```
1163 Пустое тело функции.
```

<a id="sym-1983526"></a>

## webrtc::PeerConnectionInterface::LookupDtlsTransportByMid

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1169 · prototype

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::PeerConnectionInterface::LookupDtlsTransportByMid(const std::string & mid)
```

Явное объявление · строки 1169–1169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983527"></a>

## webrtc::PeerConnectionInterface::GetSctpTransport

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1173 · prototype

```
rtc::scoped_refptr<SctpTransportInterface> webrtc::PeerConnectionInterface::GetSctpTransport() const
```

Явное объявление · строки 1173–1173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983528"></a>

## webrtc::PeerConnectionInterface::signaling_state

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1177 · prototype

```
SignalingState webrtc::PeerConnectionInterface::signaling_state()
```

Явное объявление · строки 1177–1177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983529"></a>

## webrtc::PeerConnectionInterface::ice_connection_state

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1183 · prototype

```
IceConnectionState webrtc::PeerConnectionInterface::ice_connection_state()
```

Явное объявление · строки 1183–1183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983530"></a>

## webrtc::PeerConnectionInterface::standardized_ice_connection_state

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1186 · prototype

```
IceConnectionState webrtc::PeerConnectionInterface::standardized_ice_connection_state()
```

Явное объявление · строки 1186–1186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983531"></a>

## webrtc::PeerConnectionInterface::peer_connection_state

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1189 · prototype

```
PeerConnectionState webrtc::PeerConnectionInterface::peer_connection_state()
```

Явное объявление · строки 1189–1189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983532"></a>

## webrtc::PeerConnectionInterface::ice_gathering_state

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1191 · prototype

```
IceGatheringState webrtc::PeerConnectionInterface::ice_gathering_state()
```

Явное объявление · строки 1191–1191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983533"></a>

## webrtc::PeerConnectionInterface::can_trickle_ice_candidates

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1195 · function

```
absl::optional<bool> webrtc::PeerConnectionInterface::can_trickle_ice_candidates()
```

AST · строки 1195–1198

```
1197 Возвращает absl::nullopt
```

<a id="sym-1983534"></a>

## webrtc::PeerConnectionInterface::AddAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1206 · function

```
void webrtc::PeerConnectionInterface::AddAdaptationResource(rtc::scoped_refptr<Resource> resource)
```

AST · строки 1206–1206

```
1206 Пустое тело функции.
```

<a id="sym-1983535"></a>

## webrtc::PeerConnectionInterface::StartRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1217 · prototype

```
bool webrtc::PeerConnectionInterface::StartRtcEventLog(std::unique_ptr<RtcEventLogOutput> output,int64_t output_period_ms)
```

Явное объявление · строки 1217–1217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983536"></a>

## webrtc::PeerConnectionInterface::StartRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1219 · prototype

```
bool webrtc::PeerConnectionInterface::StartRtcEventLog(std::unique_ptr<RtcEventLogOutput> output)
```

Явное объявление · строки 1219–1219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983537"></a>

## webrtc::PeerConnectionInterface::StopRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1222 · prototype

```
void webrtc::PeerConnectionInterface::StopRtcEventLog()
```

Явное объявление · строки 1222–1222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983538"></a>

## webrtc::PeerConnectionInterface::Close

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1230 · prototype

```
void webrtc::PeerConnectionInterface::Close()
```

Явное объявление · строки 1230–1230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983539"></a>

## webrtc::PeerConnectionInterface::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1238 · function

```
rtc::Thread * webrtc::PeerConnectionInterface::signaling_thread() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1238–1238

```
1238 Возвращает nullptr
```

<a id="sym-1983540"></a>

## webrtc::PeerConnectionInterface::~PeerConnectionInterface

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1242 · prototype

```
webrtc::PeerConnectionInterface::~PeerConnectionInterface()
```

Явное объявление · строки 1242–1242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983541"></a>

## webrtc::PeerConnectionObserver::~PeerConnectionObserver

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1249 · prototype

```
webrtc::PeerConnectionObserver::~PeerConnectionObserver()
```

Явное объявление · строки 1249–1249

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983542"></a>

## webrtc::PeerConnectionObserver::OnSignalingChange

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1252 · prototype

```
void webrtc::PeerConnectionObserver::OnSignalingChange(PeerConnectionInterface::SignalingState new_state)
```

Явное объявление · строки 1252–1252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983543"></a>

## webrtc::PeerConnectionObserver::OnAddStream

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1256 · function

```
void webrtc::PeerConnectionObserver::OnAddStream(rtc::scoped_refptr<MediaStreamInterface> stream)
```

AST · строки 1256–1256

```
1256 Пустое тело функции.
```

<a id="sym-1983544"></a>

## webrtc::PeerConnectionObserver::OnRemoveStream

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1259 · function

```
void webrtc::PeerConnectionObserver::OnRemoveStream(rtc::scoped_refptr<MediaStreamInterface> stream)
```

AST · строки 1259–1260

```
1259 Пустое тело функции.
```

<a id="sym-1983545"></a>

## webrtc::PeerConnectionObserver::OnDataChannel

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1263 · prototype

```
void webrtc::PeerConnectionObserver::OnDataChannel(rtc::scoped_refptr<DataChannelInterface> data_channel)
```

Явное объявление · строки 1263–1263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983546"></a>

## webrtc::PeerConnectionObserver::OnRenegotiationNeeded

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1270 · function

```
void webrtc::PeerConnectionObserver::OnRenegotiationNeeded()
```

AST · строки 1270–1270

```
1270 Пустое тело функции.
```

<a id="sym-1983547"></a>

## webrtc::PeerConnectionObserver::OnNegotiationNeededEvent

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1278 · function

```
void webrtc::PeerConnectionObserver::OnNegotiationNeededEvent(uint32_t event_id)
```

AST · строки 1278–1278

```
1278 Пустое тело функции.
```

<a id="sym-1983548"></a>

## webrtc::PeerConnectionObserver::OnIceConnectionChange

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1288 · function

```
void webrtc::PeerConnectionObserver::OnIceConnectionChange(PeerConnectionInterface::IceConnectionState new_state)
```

AST · строки 1288–1289

```
1289 Пустое тело функции.
```

<a id="sym-1983549"></a>

## webrtc::PeerConnectionObserver::OnStandardizedIceConnectionChange

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1292 · function

```
void webrtc::PeerConnectionObserver::OnStandardizedIceConnectionChange(PeerConnectionInterface::IceConnectionState new_state)
```

AST · строки 1292–1293

```
1293 Пустое тело функции.
```

<a id="sym-1983550"></a>

## webrtc::PeerConnectionObserver::OnConnectionChange

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1296 · function

```
void webrtc::PeerConnectionObserver::OnConnectionChange(PeerConnectionInterface::PeerConnectionState new_state)
```

AST · строки 1296–1297

```
1297 Пустое тело функции.
```

<a id="sym-1983551"></a>

## webrtc::PeerConnectionObserver::OnIceGatheringChange

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1300 · prototype

```
void webrtc::PeerConnectionObserver::OnIceGatheringChange(PeerConnectionInterface::IceGatheringState new_state)
```

Явное объявление · строки 1300–1300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983552"></a>

## webrtc::PeerConnectionObserver::OnIceCandidate

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1304 · prototype

```
void webrtc::PeerConnectionObserver::OnIceCandidate(const IceCandidateInterface * candidate)
```

Явное объявление · строки 1304–1304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983553"></a>

## webrtc::PeerConnectionObserver::OnIceCandidateError

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1308 · function

```
void webrtc::PeerConnectionObserver::OnIceCandidateError(const std::string & address,int port,const std::string & url,int error_code,const std::string & error_text)
```

AST · строки 1308–1312

```
1312 Пустое тело функции.
```

<a id="sym-1983554"></a>

## webrtc::PeerConnectionObserver::OnIceCandidatesRemoved

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1317 · function

```
void webrtc::PeerConnectionObserver::OnIceCandidatesRemoved(const std::vector<cricket::Candidate> & candidates)
```

AST · строки 1317–1318

```
1318 Пустое тело функции.
```

<a id="sym-1983555"></a>

## webrtc::PeerConnectionObserver::OnIceConnectionReceivingChange

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1321 · function

```
void webrtc::PeerConnectionObserver::OnIceConnectionReceivingChange(bool receiving)
```

AST · строки 1321–1321

```
1321 Пустое тело функции.
```

<a id="sym-1983556"></a>

## webrtc::PeerConnectionObserver::OnIceSelectedCandidatePairChanged

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1324 · function

```
void webrtc::PeerConnectionObserver::OnIceSelectedCandidatePairChanged(const cricket::CandidatePairChangeEvent & event)
```

AST · строки 1324–1325

```
1325 Пустое тело функции.
```

<a id="sym-1983557"></a>

## webrtc::PeerConnectionObserver::OnAddTrack

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1332 · function

```
void webrtc::PeerConnectionObserver::OnAddTrack(rtc::scoped_refptr<RtpReceiverInterface> receiver,const std::vector<rtc::scoped_refptr<MediaStreamInterface>> & streams)
```

AST · строки 1332–1334

```
1334 Пустое тело функции.
```

<a id="sym-1983558"></a>

## webrtc::PeerConnectionObserver::OnTrack

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1345 · function

```
void webrtc::PeerConnectionObserver::OnTrack(rtc::scoped_refptr<RtpTransceiverInterface> transceiver)
```

AST · строки 1345–1346

```
1346 Пустое тело функции.
```

<a id="sym-1983559"></a>

## webrtc::PeerConnectionObserver::OnRemoveTrack

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1356 · function

```
void webrtc::PeerConnectionObserver::OnRemoveTrack(rtc::scoped_refptr<RtpReceiverInterface> receiver)
```

AST · строки 1356–1357

```
1357 Пустое тело функции.
```

<a id="sym-1983560"></a>

## webrtc::PeerConnectionObserver::OnInterestingUsage

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1365 · function

```
void webrtc::PeerConnectionObserver::OnInterestingUsage(int usage_pattern)
```

AST · строки 1365–1365

```
1365 Пустое тело функции.
```

<a id="sym-1983561"></a>

## webrtc::PeerConnectionDependencies::PeerConnectionDependencies

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1376 · prototype

```
webrtc::PeerConnectionDependencies::PeerConnectionDependencies(PeerConnectionObserver * observer_in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983562"></a>

## webrtc::PeerConnectionDependencies::PeerConnectionDependencies

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1378 · prototype

```
webrtc::PeerConnectionDependencies::PeerConnectionDependencies(const PeerConnectionDependencies &)
```

Явное объявление · строки 1378–1378

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983563"></a>

## webrtc::PeerConnectionDependencies::operator =

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1379 · prototype

```
PeerConnectionDependencies & webrtc::PeerConnectionDependencies::operator =(const PeerConnectionDependencies &)
```

Явное объявление · строки 1379–1379

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983564"></a>

## webrtc::PeerConnectionDependencies::PeerConnectionDependencies

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1382 · prototype

```
webrtc::PeerConnectionDependencies::PeerConnectionDependencies(PeerConnectionDependencies &&)
```

Комментарий исходника

```
This object is only moveable.
```

<a id="sym-1983565"></a>

## webrtc::PeerConnectionDependencies::operator =

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1383 · prototype

```
PeerConnectionDependencies & webrtc::PeerConnectionDependencies::operator =(PeerConnectionDependencies &&)
```

Явное объявление · строки 1383–1383

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983566"></a>

## webrtc::PeerConnectionDependencies::~PeerConnectionDependencies

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1384 · prototype

```
webrtc::PeerConnectionDependencies::~PeerConnectionDependencies()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983567"></a>

## webrtc::PeerConnectionFactoryDependencies::PeerConnectionFactoryDependencies

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1414 · prototype

```
webrtc::PeerConnectionFactoryDependencies::PeerConnectionFactoryDependencies()
```

Вхождение вызова · строки 1414–1414

```
1414 В теле другой функции вызывается PeerConnectionFactoryDependencies(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983568"></a>

## webrtc::PeerConnectionFactoryDependencies::PeerConnectionFactoryDependencies

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1416 · prototype

```
webrtc::PeerConnectionFactoryDependencies::PeerConnectionFactoryDependencies(const PeerConnectionFactoryDependencies &)
```

Явное объявление · строки 1416–1416

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983569"></a>

## webrtc::PeerConnectionFactoryDependencies::operator =

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1418 · prototype

```
PeerConnectionFactoryDependencies & webrtc::PeerConnectionFactoryDependencies::operator =(const PeerConnectionFactoryDependencies &)
```

Явное объявление · строки 1418–1418

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983570"></a>

## webrtc::PeerConnectionFactoryDependencies::PeerConnectionFactoryDependencies

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1421 · prototype

```
webrtc::PeerConnectionFactoryDependencies::PeerConnectionFactoryDependencies(PeerConnectionFactoryDependencies &&)
```

Комментарий исходника

```
This object is only moveable.
```

<a id="sym-1983571"></a>

## webrtc::PeerConnectionFactoryDependencies::operator =

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1422 · prototype

```
PeerConnectionFactoryDependencies & webrtc::PeerConnectionFactoryDependencies::operator =(PeerConnectionFactoryDependencies &&)
```

Явное объявление · строки 1422–1422

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983572"></a>

## webrtc::PeerConnectionFactoryDependencies::~PeerConnectionFactoryDependencies

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1424 · prototype

```
webrtc::PeerConnectionFactoryDependencies::~PeerConnectionFactoryDependencies()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983573"></a>

## webrtc::PeerConnectionFactoryInterface::Options::Options

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1475 · function

```
webrtc::PeerConnectionFactoryInterface::Options::Options()
```

AST · строки 1475–1475

```
1475 Пустое тело функции.
```

<a id="sym-1983574"></a>

## webrtc::PeerConnectionFactoryInterface::SetOptions

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1504 · prototype

```
void webrtc::PeerConnectionFactoryInterface::SetOptions(const Options & options)
```

Явное объявление · строки 1504–1504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983575"></a>

## webrtc::PeerConnectionFactoryInterface::CreatePeerConnectionOrError

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1511 · prototype

```
RTCErrorOr<rtc::scoped_refptr<PeerConnectionInterface>> webrtc::PeerConnectionFactoryInterface::CreatePeerConnectionOrError(const PeerConnectionInterface::RTCConfiguration & configuration,PeerConnectionDependencies dependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983576"></a>

## webrtc::PeerConnectionFactoryInterface::CreatePeerConnection

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1517 · prototype

```
webrtc::PeerConnectionFactoryInterface::CreatePeerConnection(const PeerConnectionInterface::RTCConfiguration & configuration,PeerConnectionDependencies dependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983577"></a>

## webrtc::PeerConnectionFactoryInterface::CreatePeerConnection

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1531 · prototype

```
webrtc::PeerConnectionFactoryInterface::CreatePeerConnection(const PeerConnectionInterface::RTCConfiguration & configuration,std::unique_ptr<cricket::PortAllocator> allocator,std::unique_ptr<rtc::RTCCertificateGeneratorInterface> cert_generator,PeerConnectionObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983578"></a>

## webrtc::PeerConnectionFactoryInterface::GetRtpSenderCapabilities

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1540 · prototype

```
RtpCapabilities webrtc::PeerConnectionFactoryInterface::GetRtpSenderCapabilities(cricket::MediaType kind) const
```

Комментарий исходника

```
Returns the capabilities of an RTP sender of type `kind`.
If for some reason you pass in MEDIA_TYPE_DATA, returns an empty structure.
TODO(orphis): Make pure virtual when all subclasses implement it.
```

<a id="sym-1983579"></a>

## webrtc::PeerConnectionFactoryInterface::GetRtpReceiverCapabilities

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1546 · prototype

```
RtpCapabilities webrtc::PeerConnectionFactoryInterface::GetRtpReceiverCapabilities(cricket::MediaType kind) const
```

Комментарий исходника

```
Returns the capabilities of an RTP receiver of type `kind`.
If for some reason you pass in MEDIA_TYPE_DATA, returns an empty structure.
TODO(orphis): Make pure virtual when all subclasses implement it.
```

<a id="sym-1983580"></a>

## webrtc::PeerConnectionFactoryInterface::CreateLocalMediaStream

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1549 · prototype

```
rtc::scoped_refptr<MediaStreamInterface> webrtc::PeerConnectionFactoryInterface::CreateLocalMediaStream(const std::string & stream_id)
```

Явное объявление · строки 1549–1549

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983581"></a>

## webrtc::PeerConnectionFactoryInterface::CreateAudioSource

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1554 · prototype

```
rtc::scoped_refptr<AudioSourceInterface> webrtc::PeerConnectionFactoryInterface::CreateAudioSource(const cricket::AudioOptions & options)
```

Явное объявление · строки 1554–1554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983582"></a>

## webrtc::PeerConnectionFactoryInterface::CreateVideoTrack

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1559 · prototype

```
rtc::scoped_refptr<VideoTrackInterface> webrtc::PeerConnectionFactoryInterface::CreateVideoTrack(const std::string & label,VideoTrackSourceInterface * source)
```

Явное объявление · строки 1559–1559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983583"></a>

## webrtc::PeerConnectionFactoryInterface::CreateAudioTrack

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1564 · prototype

```
rtc::scoped_refptr<AudioTrackInterface> webrtc::PeerConnectionFactoryInterface::CreateAudioTrack(const std::string & label,AudioSourceInterface * source)
```

Явное объявление · строки 1564–1564

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983584"></a>

## webrtc::PeerConnectionFactoryInterface::StartAecDump

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1577 · function

```
bool webrtc::PeerConnectionFactoryInterface::StartAecDump(FILE * file,int64_t max_size_bytes)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1577–1579

```
1578 Возвращает false
```

<a id="sym-1983585"></a>

## webrtc::PeerConnectionFactoryInterface::StopAecDump

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1582 · prototype

```
void webrtc::PeerConnectionFactoryInterface::StopAecDump()
```

Явное объявление · строки 1582–1582

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983586"></a>

## webrtc::PeerConnectionFactoryInterface::PeerConnectionFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1587 · function

```
webrtc::PeerConnectionFactoryInterface::PeerConnectionFactoryInterface()
```

AST · строки 1587–1587

```
1587 Пустое тело функции.
```

<a id="sym-1983587"></a>

## webrtc::PeerConnectionFactoryInterface::~PeerConnectionFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1588 · prototype

```
webrtc::PeerConnectionFactoryInterface::~PeerConnectionFactoryInterface()
```

Явное объявление · строки 1588–1588

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983588"></a>

## webrtc::CreateModularPeerConnectionFactory

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1608 · prototype

```
RTC_EXPORT rtc::scoped_refptr<PeerConnectionFactoryInterface> webrtc::CreateModularPeerConnectionFactory(PeerConnectionFactoryDependencies dependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983589"></a>

## webrtc::PeerConnectionInterface::AsString

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1612 · function

```
absl::string_view webrtc::PeerConnectionInterface::AsString(SignalingState state)
```

AST · строки 1612–1631

```
1614 Выбор ветви — switch (state)
1615   Ветка SignalingState::kStable
1616     Возвращает "stable"
1617   Ветка SignalingState::kHaveLocalOffer
1618     Возвращает "have-local-offer"
1619   Ветка SignalingState::kHaveLocalPrAnswer
1620     Возвращает "have-local-pranswer"
1621   Ветка SignalingState::kHaveRemoteOffer
1622     Возвращает "have-remote-offer"
1623   Ветка SignalingState::kHaveRemotePrAnswer
1624     Возвращает "have-remote-pranswer"
1625   Ветка SignalingState::kClosed
1626     Возвращает "closed"
1630 Возвращает ""
```

<a id="sym-1983590"></a>

## webrtc::PeerConnectionInterface::AsString

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1634 · function

```
absl::string_view webrtc::PeerConnectionInterface::AsString(IceGatheringState state)
```

AST · строки 1634–1647

```
1636 Выбор ветви — switch (state)
1637   Ветка IceGatheringState::kIceGatheringNew
1638     Возвращает "new"
1639   Ветка IceGatheringState::kIceGatheringGathering
1640     Возвращает "gathering"
1641   Ветка IceGatheringState::kIceGatheringComplete
1642     Возвращает "complete"
1646 Возвращает ""
```

<a id="sym-1983591"></a>

## webrtc::PeerConnectionInterface::AsString

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1650 · function

```
absl::string_view webrtc::PeerConnectionInterface::AsString(PeerConnectionState state)
```

AST · строки 1650–1669

```
1652 Выбор ветви — switch (state)
1653   Ветка PeerConnectionState::kNew
1654     Возвращает "new"
1655   Ветка PeerConnectionState::kConnecting
1656     Возвращает "connecting"
1657   Ветка PeerConnectionState::kConnected
1658     Возвращает "connected"
1659   Ветка PeerConnectionState::kDisconnected
1660     Возвращает "disconnected"
1661   Ветка PeerConnectionState::kFailed
1662     Возвращает "failed"
1663   Ветка PeerConnectionState::kClosed
1664     Возвращает "closed"
1668 Возвращает ""
```

<a id="sym-1983592"></a>

## webrtc::PeerConnectionInterface::AsString

Source/ThirdParty/WebRTC/5414/Include/api/peer_connection_interface.h, строка 1671 · function

```
absl::string_view webrtc::PeerConnectionInterface::AsString(IceConnectionState state)
```

AST · строки 1671–1696

```
1673 Выбор ветви — switch (state)
1674   Ветка kIceConnectionNew
1675     Возвращает "new"
1676   Ветка kIceConnectionChecking
1677     Возвращает "checking"
1678   Ветка kIceConnectionConnected
1679     Возвращает "connected"
1680   Ветка kIceConnectionCompleted
1681     Возвращает "completed"
1682   Ветка kIceConnectionFailed
1683     Возвращает "failed"
1684   Ветка kIceConnectionDisconnected
1685     Возвращает "disconnected"
1686   Ветка kIceConnectionClosed
1687     Возвращает "closed"
1688   Ветка kIceConnectionMax
1691     Возвращает ""
1695 Возвращает ""
```

<a id="sym-1983593"></a>

## rtc::RefCountedBase::RefCountedBase

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 21 · prototype

```
rtc::RefCountedBase::RefCountedBase()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983594"></a>

## rtc::RefCountedBase::RefCountedBase

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 23 · prototype

```
rtc::RefCountedBase::RefCountedBase(const RefCountedBase &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983595"></a>

## rtc::RefCountedBase::operator =

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 24 · prototype

```
RefCountedBase & rtc::RefCountedBase::operator =(const RefCountedBase &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983596"></a>

## rtc::RefCountedBase::AddRef

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 26 · function

```
void rtc::RefCountedBase::AddRef() const
```

Передаёт управление ref_count_.IncRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает ref_count_.IncRef()
```

<a id="sym-1983597"></a>

## rtc::RefCountedBase::Release

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 27 · function

```
RefCountReleaseStatus rtc::RefCountedBase::Release() const
```

AST · строки 27–33

```
28 Объявляет — const auto status = ref_count_.DecRef();
29 Если (status == RefCountReleaseStatus::kDroppedLastRef)
30   Операция — delete this
32 Возвращает status
```

<a id="sym-1983598"></a>

## rtc::RefCountedBase::HasOneRef

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 38 · function

```
bool rtc::RefCountedBase::HasOneRef() const
```

Возвращает результат ref_count_.HasOneRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает ref_count_.HasOneRef()
```

<a id="sym-1983599"></a>

## rtc::RefCountedBase::~RefCountedBase

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 40 · prototype

```
rtc::RefCountedBase::~RefCountedBase()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983600"></a>

## rtc::RefCountedNonVirtual::RefCountedNonVirtual

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 62 · prototype

```
rtc::RefCountedNonVirtual::RefCountedNonVirtual()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983601"></a>

## rtc::RefCountedNonVirtual::RefCountedNonVirtual

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 64 · prototype

```
rtc::RefCountedNonVirtual::RefCountedNonVirtual(const RefCountedNonVirtual &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983602"></a>

## rtc::RefCountedNonVirtual::operator =

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 65 · prototype

```
RefCountedNonVirtual & rtc::RefCountedNonVirtual::operator =(const RefCountedNonVirtual &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983603"></a>

## rtc::RefCountedNonVirtual::AddRef

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 67 · function

```
void rtc::RefCountedNonVirtual::AddRef() const
```

Передаёт управление ref_count_.IncRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает ref_count_.IncRef()
```

<a id="sym-1983604"></a>

## rtc::RefCountedNonVirtual::Release

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 68 · function

```
RefCountReleaseStatus rtc::RefCountedNonVirtual::Release() const
```

AST · строки 68–83

```
76 Операция — static_assert(!std::is_polymorphic<T>::value, "T has virtual methods. RefCountedBase is a better fit.");
78 Объявляет — const auto status = ref_count_.DecRef();
79 Если (status == RefCountReleaseStatus::kDroppedLastRef)
80   Операция — delete static_cast<const T*>(this)
82 Возвращает status
```

<a id="sym-1983605"></a>

## rtc::RefCountedNonVirtual::HasOneRef

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 88 · function

```
bool rtc::RefCountedNonVirtual::HasOneRef() const
```

Возвращает результат ref_count_.HasOneRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает ref_count_.HasOneRef()
```

<a id="sym-1983606"></a>

## rtc::RefCountedNonVirtual::~RefCountedNonVirtual

Source/ThirdParty/WebRTC/5414/Include/api/ref_counted_base.h, строка 90 · prototype

```
rtc::RefCountedNonVirtual::~RefCountedNonVirtual()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983607"></a>

## webrtc::RTCError::RTCError

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 108 · function

```
webrtc::RTCError::RTCError()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1983608"></a>

## webrtc::RTCError::RTCError

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 109 · function

```
webrtc::RTCError::RTCError(RTCErrorType type)
```

AST · строки 109–109

```
109 Инициализирует — : type_(type)
109 Пустое тело функции.
```

<a id="sym-1983609"></a>

## webrtc::RTCError::RTCError

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 111 · function

```
webrtc::RTCError::RTCError(RTCErrorType type,std::string message)
```

AST · строки 111–112

```
112 Инициализирует — : type_(type), message_(std::move(message))
112 Пустое тело функции.
```

<a id="sym-1983610"></a>

## webrtc::RTCError::RTCError

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 117 · prototype

```
webrtc::RTCError::RTCError(const RTCError & other)
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983611"></a>

## webrtc::RTCError::RTCError

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 118 · prototype

```
webrtc::RTCError::RTCError(RTCError &&)
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983612"></a>

## webrtc::RTCError::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 119 · prototype

```
RTCError & webrtc::RTCError::operator =(const RTCError & other)
```

Явное объявление · строки 119–119

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983613"></a>

## webrtc::RTCError::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 120 · prototype

```
RTCError & webrtc::RTCError::operator =(RTCError &&)
```

Явное объявление · строки 120–120

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983614"></a>

## webrtc::RTCError::OK

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 125 · prototype

```
RTCError webrtc::RTCError::OK()
```

Комментарий исходника

```
Identical to default constructed error.

Preferred over the default constructor for code readability.
```

<a id="sym-1983615"></a>

## webrtc::RTCError::type

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 128 · function

```
RTCErrorType webrtc::RTCError::type() const
```

AST · строки 128–128

```
128 Возвращает type_
```

<a id="sym-1983616"></a>

## webrtc::RTCError::set_type

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 129 · function

```
void webrtc::RTCError::set_type(RTCErrorType type)
```

Выполняет присваивание type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в type_ значение type
```

<a id="sym-1983617"></a>

## webrtc::RTCError::message

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 134 · prototype

```
const char * webrtc::RTCError::message() const
```

Комментарий исходника

```
Human-readable message describing the error. Shouldn't be used for
anything but logging/diagnostics, since messages are not guaranteed to be
stable.
```

<a id="sym-1983618"></a>

## webrtc::RTCError::set_message

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 136 · prototype

```
void webrtc::RTCError::set_message(std::string message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983619"></a>

## webrtc::RTCError::error_detail

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 138 · function

```
RTCErrorDetailType webrtc::RTCError::error_detail() const
```

AST · строки 138–138

```
138 Возвращает error_detail_
```

<a id="sym-1983620"></a>

## webrtc::RTCError::set_error_detail

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 139 · function

```
void webrtc::RTCError::set_error_detail(RTCErrorDetailType detail)
```

Выполняет присваивание error_detail_ из detail. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в error_detail_ значение detail
```

<a id="sym-1983621"></a>

## webrtc::RTCError::sctp_cause_code

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 140 · function

```
absl::optional<uint16_t> webrtc::RTCError::sctp_cause_code() const
```

AST · строки 140–140

```
140 Возвращает sctp_cause_code_
```

<a id="sym-1983622"></a>

## webrtc::RTCError::set_sctp_cause_code

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 141 · function

```
void webrtc::RTCError::set_sctp_cause_code(uint16_t cause_code)
```

Выполняет присваивание sctp_cause_code_ из cause_code. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–143

```
142 Записывает в sctp_cause_code_ значение cause_code
```

<a id="sym-1983623"></a>

## webrtc::RTCError::ok

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 147 · function

```
bool webrtc::RTCError::ok() const
```

Результат определяет оператор == для левого операнда type_ и правого операнда RTCErrorType::NONE.

AST · строки 147–147

```
147 Возвращает type_ == RTCErrorType::NONE
```

<a id="sym-1983624"></a>

## webrtc::ToString

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 161 · prototype

```
RTC_EXPORT const char * webrtc::ToString(RTCErrorType error)
```

Употребления имени в той же области · [строка 142](symbols-1985.md#sym-1984993) · [строка 53](symbols-1986.md#sym-1985001) · [строка 89](symbols-1986.md#sym-1985014) · [строка 97](symbols-1986.md#sym-1985030)

Комментарий исходника

```
Outputs the error as a friendly string. Update this method when adding a new
error type.

Only intended to be used for logging/diagnostics. The returned char* points
to literal string that lives for the whole duration of the program.
```

<a id="sym-1983625"></a>

## webrtc::ToString

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 162 · prototype

```
RTC_EXPORT const char * webrtc::ToString(RTCErrorDetailType error)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 142](symbols-1985.md#sym-1984993) · [строка 53](symbols-1986.md#sym-1985001) · [строка 89](symbols-1986.md#sym-1985014) · [строка 97](symbols-1986.md#sym-1985030)

<a id="sym-1983626"></a>

## webrtc::operator <<

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 165 · function

```
std::ostream & webrtc::operator <<(std::ostream & stream,RTCErrorType error)
```

Границы Ctags · строки 165–169

```
168 Возвращает stream << ToString(error)
```

<a id="sym-1983627"></a>

## webrtc::operator <<

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 171 · function

```
std::ostream & webrtc::operator <<(std::ostream & stream,RTCErrorDetailType error)
```

Границы Ctags · строки 171–175

```
174 Возвращает stream << ToString(error)
```

<a id="sym-1983628"></a>

## webrtc::RTCErrorOr::RTCErrorOr

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 236 · function

```
webrtc::RTCErrorOr::RTCErrorOr()
```

AST · строки 236–236

```
236 Инициализирует — : error_(RTCErrorType::INTERNAL_ERROR)
236 Пустое тело функции.
```

<a id="sym-1983629"></a>

## webrtc::RTCErrorOr::RTCErrorOr

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 246 · function

```
webrtc::RTCErrorOr::RTCErrorOr(RTCError && error)
```

AST · строки 246–248

```
246 Инициализирует — : error_(std::move(error))
247 Вызывает RTC_DCHECK(!error_.ok())
```

<a id="sym-1983630"></a>

## webrtc::RTCErrorOr::RTCErrorOr

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 257 · function

```
webrtc::RTCErrorOr::RTCErrorOr(const T & value)
```

AST · строки 257–257

```
257 Инициализирует — : value_(value)
257 Пустое тело функции.
```

<a id="sym-1983631"></a>

## webrtc::RTCErrorOr::RTCErrorOr

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 258 · function

```
webrtc::RTCErrorOr::RTCErrorOr(T && value)
```

AST · строки 258–258

```
258 Инициализирует — : value_(std::move(value))
258 Пустое тело функции.
```

<a id="sym-1983632"></a>

## webrtc::RTCErrorOr::RTCErrorOr

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 263 · prototype

```
webrtc::RTCErrorOr::RTCErrorOr(const RTCErrorOr & other)
```

Явное объявление · строки 263–263

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1983633"></a>

## webrtc::RTCErrorOr::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 264 · prototype

```
RTCErrorOr & webrtc::RTCErrorOr::operator =(const RTCErrorOr & other)
```

Явное объявление · строки 264–264

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1983634"></a>

## webrtc::RTCErrorOr::RTCErrorOr

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 271 · function

```
webrtc::RTCErrorOr::RTCErrorOr(RTCErrorOr && other)
```

AST · строки 271–272

```
272 Инициализирует — : error_(std::move(other.error_)), value_(std::move(other.value_))
272 Пустое тело функции.
```

<a id="sym-1983635"></a>

## webrtc::RTCErrorOr::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 273 · function

```
RTCErrorOr & webrtc::RTCErrorOr::operator =(RTCErrorOr && other)
```

Границы Ctags · строки 273–277

```
274 Записывает в error_ значение std::move(other.error_)
275 Записывает в value_ значение std::move(other.value_)
276 Возвращает *this
```

<a id="sym-1983636"></a>

## webrtc::RTCErrorOr::RTCErrorOr

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 282 · function

```
webrtc::RTCErrorOr::RTCErrorOr(RTCErrorOr<U> other)
```

AST · строки 282–283

```
283 Инициализирует — : error_(std::move(other.error_)), value_(std::move(other.value_))
283 Пустое тело функции.
```

<a id="sym-1983637"></a>

## webrtc::RTCErrorOr::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 285 · function

```
RTCErrorOr & webrtc::RTCErrorOr::operator =(RTCErrorOr<U> other)
```

Границы Ctags · строки 285–289

```
286 Записывает в error_ значение std::move(other.error_)
287 Записывает в value_ значение std::move(other.value_)
288 Возвращает *this
```

<a id="sym-1983638"></a>

## webrtc::RTCErrorOr::error

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 293 · function

```
const RTCError & webrtc::RTCErrorOr::error() const
```

Границы Ctags · строки 293–293

```
293 Возвращает error_
```

<a id="sym-1983639"></a>

## webrtc::RTCErrorOr::MoveError

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 298 · function

```
RTCError webrtc::RTCErrorOr::MoveError()
```

Возвращает результат std::move с аргументами error_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает std::move(error_)
```

<a id="sym-1983640"></a>

## webrtc::RTCErrorOr::ok

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 301 · function

```
bool webrtc::RTCErrorOr::ok() const
```

Возвращает результат error_.ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает error_.ok()
```

<a id="sym-1983641"></a>

## webrtc::RTCErrorOr::value

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 308 · function

```
const T & webrtc::RTCErrorOr::value() const
```

Границы Ctags · строки 308–311

```
309 Вызывает RTC_DCHECK(ok())
310 Возвращает value_
```

<a id="sym-1983642"></a>

## webrtc::RTCErrorOr::value

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 312 · function

```
T & webrtc::RTCErrorOr::value()
```

Границы Ctags · строки 312–315

```
313 Вызывает RTC_DCHECK(ok())
314 Возвращает value_
```

<a id="sym-1983643"></a>

## webrtc::RTCErrorOr::MoveValue

Source/ThirdParty/WebRTC/5414/Include/api/rtc_error.h, строка 319 · function

```
T webrtc::RTCErrorOr::MoveValue()
```

AST · строки 319–322

```
320 Вызывает RTC_DCHECK(ok())
321 Возвращает std::move(value_)
```

<a id="sym-1983644"></a>

## webrtc::RtcEvent::RtcEvent

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event.h, строка 61 · prototype

```
webrtc::RtcEvent::RtcEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983645"></a>

## webrtc::RtcEvent::~RtcEvent

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event.h, строка 62 · prototype

```
webrtc::RtcEvent::~RtcEvent()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983646"></a>

## webrtc::RtcEvent::GetType

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event.h, строка 64 · prototype

```
Type webrtc::RtcEvent::GetType() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983647"></a>

## webrtc::RtcEvent::IsConfigEvent

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event.h, строка 66 · prototype

```
bool webrtc::RtcEvent::IsConfigEvent() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983648"></a>

## webrtc::RtcEvent::GetGroupKey

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event.h, строка 73 · function

```
uint32_t webrtc::RtcEvent::GetGroupKey() const
```

AST · строки 73–73

```
73 Возвращает 0
```

<a id="sym-1983649"></a>

## webrtc::RtcEvent::timestamp_ms

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event.h, строка 75 · function

```
int64_t webrtc::RtcEvent::timestamp_ms() const
```

AST · строки 75–75

```
75 Возвращает timestamp_us_ / 1000
```

<a id="sym-1983650"></a>

## webrtc::RtcEvent::timestamp_us

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event.h, строка 76 · function

```
int64_t webrtc::RtcEvent::timestamp_us() const
```

AST · строки 76–76

```
76 Возвращает timestamp_us_
```

<a id="sym-1983651"></a>

## webrtc::RtcEvent::RtcEvent

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event.h, строка 79 · function

```
webrtc::RtcEvent::RtcEvent(int64_t timestamp_us)
```

AST · строки 79–79

```
79 Инициализирует — : timestamp_us_(timestamp_us)
79 Пустое тело функции.
```

<a id="sym-1983652"></a>

## webrtc::RtcEventLog::~RtcEventLog

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log.h, строка 34 · prototype

```
webrtc::RtcEventLog::~RtcEventLog()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983653"></a>

## webrtc::RtcEventLog::StartLogging

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log.h, строка 38 · prototype

```
bool webrtc::RtcEventLog::StartLogging(std::unique_ptr<RtcEventLogOutput> output,int64_t output_period_ms)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983654"></a>

## webrtc::RtcEventLog::StopLogging

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log.h, строка 43 · prototype

```
void webrtc::RtcEventLog::StopLogging()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983655"></a>

## webrtc::RtcEventLog::StopLogging

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log.h, строка 49 · function

```
void webrtc::RtcEventLog::StopLogging(std::function<void ()> callback)
```

AST · строки 49–52

```
50 Вызывает StopLogging()
51 Вызывает callback()
```

<a id="sym-1983656"></a>

## webrtc::RtcEventLog::Log

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log.h, строка 55 · prototype

```
void webrtc::RtcEventLog::Log(std::unique_ptr<RtcEvent> event)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983657"></a>

## webrtc::RtcEventLogNull::StartLogging

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log.h, строка 61 · prototype

```
bool webrtc::RtcEventLogNull::StartLogging(std::unique_ptr<RtcEventLogOutput> output,int64_t output_period_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983658"></a>

## webrtc::RtcEventLogNull::StopLogging

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log.h, строка 63 · function

```
void webrtc::RtcEventLogNull::StopLogging()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1983659"></a>

## webrtc::RtcEventLogNull::Log

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log.h, строка 64 · function

```
void webrtc::RtcEventLogNull::Log(std::unique_ptr<RtcEvent> event)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1983660"></a>

## webrtc::RtcEventLogFactory::RtcEventLogFactory

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log_factory.h, строка 25 · prototype

```
webrtc::RtcEventLogFactory::RtcEventLogFactory(TaskQueueFactory * task_queue_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983661"></a>

## webrtc::RtcEventLogFactory::~RtcEventLogFactory

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log_factory.h, строка 26 · function

```
webrtc::RtcEventLogFactory::~RtcEventLogFactory()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1983662"></a>

## webrtc::RtcEventLogFactory::Create

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log_factory.h, строка 28 · prototype

```
std::unique_ptr<RtcEventLog> webrtc::RtcEventLogFactory::Create(RtcEventLog::EncodingType encoding_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983663"></a>

## webrtc::RtcEventLogFactory::CreateRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log_factory.h, строка 30 · prototype

```
std::unique_ptr<RtcEventLog> webrtc::RtcEventLogFactory::CreateRtcEventLog(RtcEventLog::EncodingType encoding_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983664"></a>

## webrtc::RtcEventLogFactoryInterface::~RtcEventLogFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log_factory_interface.h, строка 25 · prototype

```
webrtc::RtcEventLogFactoryInterface::~RtcEventLogFactoryInterface()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983665"></a>

## webrtc::RtcEventLogFactoryInterface::Create

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log_factory_interface.h, строка 27 · prototype

```
std::unique_ptr<RtcEventLog> webrtc::RtcEventLogFactoryInterface::Create(RtcEventLog::EncodingType encoding_type) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983666"></a>

## webrtc::RtcEventLogFactoryInterface::CreateRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log/rtc_event_log_factory_interface.h, строка 29 · prototype

```
std::unique_ptr<RtcEventLog> webrtc::RtcEventLogFactoryInterface::CreateRtcEventLog(RtcEventLog::EncodingType encoding_type)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983667"></a>

## webrtc::RtcEventLogOutput::~RtcEventLogOutput

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output.h, строка 23 · prototype

```
webrtc::RtcEventLogOutput::~RtcEventLogOutput()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983668"></a>

## webrtc::RtcEventLogOutput::IsActive

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output.h, строка 29 · prototype

```
bool webrtc::RtcEventLogOutput::IsActive() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983669"></a>

## webrtc::RtcEventLogOutput::Write

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output.h, строка 36 · prototype

```
bool webrtc::RtcEventLogOutput::Write(absl::string_view output)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983670"></a>

## webrtc::RtcEventLogOutput::Flush

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output.h, строка 39 · function

```
void webrtc::RtcEventLogOutput::Flush()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1983671"></a>

## webrtc::RtcEventLogOutputFile::RtcEventLogOutputFile

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output_file.h, строка 29 · prototype

```
webrtc::RtcEventLogOutputFile::RtcEventLogOutputFile(const std::string & file_name)
```

Комментарий исходника

```
Unlimited/limited-size output file (by filename).
```

<a id="sym-1983672"></a>

## webrtc::RtcEventLogOutputFile::RtcEventLogOutputFile

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output_file.h, строка 30 · prototype

```
webrtc::RtcEventLogOutputFile::RtcEventLogOutputFile(const std::string & file_name,size_t max_size_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983673"></a>

## webrtc::RtcEventLogOutputFile::RtcEventLogOutputFile

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output_file.h, строка 34 · prototype

```
webrtc::RtcEventLogOutputFile::RtcEventLogOutputFile(FILE * file,size_t max_size_bytes)
```

Комментарий исходника

```
Limited-size output file (by FILE*). This class takes ownership
of the FILE*, and closes it on destruction.
```

<a id="sym-1983674"></a>

## webrtc::RtcEventLogOutputFile::~RtcEventLogOutputFile

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output_file.h, строка 36 · prototype

```
webrtc::RtcEventLogOutputFile::~RtcEventLogOutputFile()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983675"></a>

## webrtc::RtcEventLogOutputFile::IsActive

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output_file.h, строка 38 · prototype

```
bool webrtc::RtcEventLogOutputFile::IsActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983676"></a>

## webrtc::RtcEventLogOutputFile::Write

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output_file.h, строка 40 · prototype

```
bool webrtc::RtcEventLogOutputFile::Write(absl::string_view output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983677"></a>

## webrtc::RtcEventLogOutputFile::RtcEventLogOutputFile

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output_file.h, строка 43 · prototype

```
webrtc::RtcEventLogOutputFile::RtcEventLogOutputFile(FileWrapper file,size_t max_size_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983678"></a>

## webrtc::RtcEventLogOutputFile::IsActiveInternal

Source/ThirdParty/WebRTC/5414/Include/api/rtc_event_log_output_file.h, строка 48 · prototype

```
bool webrtc::RtcEventLogOutputFile::IsActiveInternal() const
```

Комментарий исходника

```
IsActive() can be called either from outside or from inside, but we don't
want to incur the overhead of a virtual function call if called from inside
some other function of this class.
```

<a id="sym-1983679"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_headers.h, строка 80 · function

```
bool webrtc::operator ==(const AbsoluteCaptureTime & lhs,const AbsoluteCaptureTime & rhs)
```

AST · строки 80–85

```
82 Возвращает (lhs.absolute_capture_timestamp == rhs.absolute_capture_timestamp) && (lhs.estimated_capture_clock_offset == rhs.estimated_capture_clock_offset)
```

<a id="sym-1983680"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_headers.h, строка 87 · function

```
bool webrtc::operator !=(const AbsoluteCaptureTime & lhs,const AbsoluteCaptureTime & rhs)
```

AST · строки 87–90

```
89 Возвращает !(lhs == rhs)
```

<a id="sym-1983681"></a>

## webrtc::RTPHeaderExtension::RTPHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/api/rtp_headers.h, строка 93 · prototype

```
webrtc::RTPHeaderExtension::RTPHeaderExtension()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983682"></a>

## webrtc::RTPHeaderExtension::RTPHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/api/rtp_headers.h, строка 94 · prototype

```
webrtc::RTPHeaderExtension::RTPHeaderExtension(const RTPHeaderExtension & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983683"></a>

## webrtc::RTPHeaderExtension::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtp_headers.h, строка 95 · prototype

```
RTPHeaderExtension & webrtc::RTPHeaderExtension::operator =(const RTPHeaderExtension & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983684"></a>

## webrtc::RTPHeaderExtension::GetAbsoluteSendTimestamp

Source/ThirdParty/WebRTC/5414/Include/api/rtp_headers.h, строка 99 · function

```
Timestamp webrtc::RTPHeaderExtension::GetAbsoluteSendTimestamp() const
```

AST · строки 99–104

```
100 Вызывает RTC_DCHECK(hasAbsoluteSendTime)
101 Вызывает RTC_DCHECK(absoluteSendTime < (1ul << 24))
102 Возвращает Timestamp::Micros((absoluteSendTime * 1000000ll) / (1 << kAbsSendTimeFraction))
```

<a id="sym-1983685"></a>

## webrtc::RTPHeader::RTPHeader

Source/ThirdParty/WebRTC/5414/Include/api/rtp_headers.h, строка 152 · prototype

```
webrtc::RTPHeader::RTPHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983686"></a>

## webrtc::RTPHeader::RTPHeader

Source/ThirdParty/WebRTC/5414/Include/api/rtp_headers.h, строка 153 · prototype

```
webrtc::RTPHeader::RTPHeader(const RTPHeader & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983687"></a>

## webrtc::RTPHeader::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtp_headers.h, строка 154 · prototype

```
RTPHeader & webrtc::RTPHeader::operator =(const RTPHeader & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983688"></a>

## webrtc::RtpPacketInfo::RtpPacketInfo

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 33 · prototype

```
webrtc::RtpPacketInfo::RtpPacketInfo()
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается RtpPacketInfo(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983689"></a>

## webrtc::RtpPacketInfo::RtpPacketInfo

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 35 · prototype

```
webrtc::RtpPacketInfo::RtpPacketInfo(uint32_t ssrc,std::vector<uint32_t> csrcs,uint32_t rtp_timestamp,Timestamp receive_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983690"></a>

## webrtc::RtpPacketInfo::RtpPacketInfo

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 40 · prototype

```
webrtc::RtpPacketInfo::RtpPacketInfo(const RTPHeader & rtp_header,Timestamp receive_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983691"></a>

## webrtc::RtpPacketInfo::RtpPacketInfo

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 42 · prototype

```
webrtc::RtpPacketInfo::RtpPacketInfo(const RtpPacketInfo & other)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983692"></a>

## webrtc::RtpPacketInfo::RtpPacketInfo

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 43 · prototype

```
webrtc::RtpPacketInfo::RtpPacketInfo(RtpPacketInfo && other)
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983693"></a>

## webrtc::RtpPacketInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 44 · prototype

```
RtpPacketInfo & webrtc::RtpPacketInfo::operator =(const RtpPacketInfo & other)
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983694"></a>

## webrtc::RtpPacketInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 45 · prototype

```
RtpPacketInfo & webrtc::RtpPacketInfo::operator =(RtpPacketInfo && other)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983695"></a>

## webrtc::RtpPacketInfo::ssrc

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 47 · function

```
uint32_t webrtc::RtpPacketInfo::ssrc() const
```

AST · строки 47–47

```
47 Возвращает ssrc_
```

<a id="sym-1983696"></a>

## webrtc::RtpPacketInfo::set_ssrc

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 48 · function

```
void webrtc::RtpPacketInfo::set_ssrc(uint32_t value)
```

Выполняет присваивание ssrc_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в ssrc_ значение value
```

<a id="sym-1983697"></a>

## webrtc::RtpPacketInfo::csrcs

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 50 · function

```
const std::vector<uint32_t> & webrtc::RtpPacketInfo::csrcs() const
```

Границы Ctags · строки 50–50

```
50 Возвращает csrcs_
```

<a id="sym-1983698"></a>

## webrtc::RtpPacketInfo::set_csrcs

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 51 · function

```
void webrtc::RtpPacketInfo::set_csrcs(std::vector<uint32_t> value)
```

AST · строки 51–51

```
51 Записывает в csrcs_ значение std::move(value)
```

<a id="sym-1983699"></a>

## webrtc::RtpPacketInfo::rtp_timestamp

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 53 · function

```
uint32_t webrtc::RtpPacketInfo::rtp_timestamp() const
```

AST · строки 53–53

```
53 Возвращает rtp_timestamp_
```

<a id="sym-1983700"></a>

## webrtc::RtpPacketInfo::set_rtp_timestamp

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 54 · function

```
void webrtc::RtpPacketInfo::set_rtp_timestamp(uint32_t value)
```

Выполняет присваивание rtp_timestamp_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в rtp_timestamp_ значение value
```

<a id="sym-1983701"></a>

## webrtc::RtpPacketInfo::receive_time

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 56 · function

```
Timestamp webrtc::RtpPacketInfo::receive_time() const
```

AST · строки 56–56

```
56 Возвращает receive_time_
```

<a id="sym-1983702"></a>

## webrtc::RtpPacketInfo::set_receive_time

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 57 · function

```
void webrtc::RtpPacketInfo::set_receive_time(Timestamp value)
```

Выполняет присваивание receive_time_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в receive_time_ значение value
```

<a id="sym-1983703"></a>

## webrtc::RtpPacketInfo::audio_level

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 59 · function

```
absl::optional<uint8_t> webrtc::RtpPacketInfo::audio_level() const
```

AST · строки 59–59

```
59 Возвращает audio_level_
```

<a id="sym-1983704"></a>

## webrtc::RtpPacketInfo::set_audio_level

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 60 · function

```
RtpPacketInfo & webrtc::RtpPacketInfo::set_audio_level(absl::optional<uint8_t> value)
```

Границы Ctags · строки 60–63

```
61 Записывает в audio_level_ значение value
62 Возвращает *this
```

<a id="sym-1983705"></a>

## webrtc::RtpPacketInfo::absolute_capture_time

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 65 · function

```
const absl::optional<AbsoluteCaptureTime> & webrtc::RtpPacketInfo::absolute_capture_time() const
```

Границы Ctags · строки 65–67

```
66 Возвращает absolute_capture_time_
```

<a id="sym-1983706"></a>

## webrtc::RtpPacketInfo::set_absolute_capture_time

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 68 · function

```
RtpPacketInfo & webrtc::RtpPacketInfo::set_absolute_capture_time(const absl::optional<AbsoluteCaptureTime> & value)
```

Границы Ctags · строки 68–72

```
70 Записывает в absolute_capture_time_ значение value
71 Возвращает *this
```

<a id="sym-1983707"></a>

## webrtc::RtpPacketInfo::local_capture_clock_offset

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 74 · function

```
const absl::optional<TimeDelta> & webrtc::RtpPacketInfo::local_capture_clock_offset() const
```

Границы Ctags · строки 74–76

```
75 Возвращает local_capture_clock_offset_
```

<a id="sym-1983708"></a>

## webrtc::RtpPacketInfo::set_local_capture_clock_offset

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 77 · function

```
RtpPacketInfo & webrtc::RtpPacketInfo::set_local_capture_clock_offset(absl::optional<TimeDelta> value)
```

Границы Ctags · строки 77–81

```
79 Записывает в local_capture_clock_offset_ значение value
80 Возвращает *this
```

<a id="sym-1983709"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 109 · prototype

```
bool webrtc::operator ==(const RtpPacketInfo & lhs,const RtpPacketInfo & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983710"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_info.h, строка 111 · function

```
bool webrtc::operator !=(const RtpPacketInfo & lhs,const RtpPacketInfo & rhs)
```

AST · строки 111–113

```
112 Возвращает !(lhs == rhs)
```

<a id="sym-1983711"></a>

## webrtc::RtpPacketInfos::RtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 51 · function

```
webrtc::RtpPacketInfos::RtpPacketInfos()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1983712"></a>

## webrtc::RtpPacketInfos::RtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 52 · function

```
webrtc::RtpPacketInfos::RtpPacketInfos(const vector_type & entries)
```

AST · строки 52–53

```
53 Инициализирует — : data_(Data::Create(entries))
53 Пустое тело функции.
```

<a id="sym-1983713"></a>

## webrtc::RtpPacketInfos::RtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 55 · function

```
webrtc::RtpPacketInfos::RtpPacketInfos(vector_type && entries)
```

AST · строки 55–56

```
56 Инициализирует — : data_(Data::Create(std::move(entries)))
56 Пустое тело функции.
```

<a id="sym-1983714"></a>

## webrtc::RtpPacketInfos::RtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 58 · prototype

```
webrtc::RtpPacketInfos::RtpPacketInfos(const RtpPacketInfos & other)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983715"></a>

## webrtc::RtpPacketInfos::RtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 59 · prototype

```
webrtc::RtpPacketInfos::RtpPacketInfos(RtpPacketInfos && other)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983716"></a>

## webrtc::RtpPacketInfos::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 60 · prototype

```
RtpPacketInfos & webrtc::RtpPacketInfos::operator =(const RtpPacketInfos & other)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983717"></a>

## webrtc::RtpPacketInfos::operator =

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 61 · prototype

```
RtpPacketInfos & webrtc::RtpPacketInfos::operator =(RtpPacketInfos && other)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1983718"></a>

## webrtc::RtpPacketInfos::operator []

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 63 · function

```
const_reference webrtc::RtpPacketInfos::operator [](size_type pos) const
```

AST · строки 63–63

```
63 Возвращает entries()[pos]
```

<a id="sym-1983719"></a>

## webrtc::RtpPacketInfos::at

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 65 · function

```
const_reference webrtc::RtpPacketInfos::at(size_type pos) const
```

AST · строки 65–65

```
65 Возвращает entries().at(pos)
```

<a id="sym-1983720"></a>

## webrtc::RtpPacketInfos::front

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 66 · function

```
const_reference webrtc::RtpPacketInfos::front() const
```

AST · строки 66–66

```
66 Возвращает entries().front()
```

<a id="sym-1983721"></a>

## webrtc::RtpPacketInfos::back

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 67 · function

```
const_reference webrtc::RtpPacketInfos::back() const
```

AST · строки 67–67

```
67 Возвращает entries().back()
```

<a id="sym-1983722"></a>

## webrtc::RtpPacketInfos::begin

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 69 · function

```
const_iterator webrtc::RtpPacketInfos::begin() const
```

AST · строки 69–69

```
69 Возвращает entries().begin()
```

<a id="sym-1983723"></a>

## webrtc::RtpPacketInfos::end

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 70 · function

```
const_iterator webrtc::RtpPacketInfos::end() const
```

AST · строки 70–70

```
70 Возвращает entries().end()
```

<a id="sym-1983724"></a>

## webrtc::RtpPacketInfos::rbegin

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 71 · function

```
const_reverse_iterator webrtc::RtpPacketInfos::rbegin() const
```

AST · строки 71–71

```
71 Возвращает entries().rbegin()
```

<a id="sym-1983725"></a>

## webrtc::RtpPacketInfos::rend

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 72 · function

```
const_reverse_iterator webrtc::RtpPacketInfos::rend() const
```

AST · строки 72–72

```
72 Возвращает entries().rend()
```

<a id="sym-1983726"></a>

## webrtc::RtpPacketInfos::cbegin

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 74 · function

```
const_iterator webrtc::RtpPacketInfos::cbegin() const
```

AST · строки 74–74

```
74 Возвращает entries().cbegin()
```

<a id="sym-1983727"></a>

## webrtc::RtpPacketInfos::cend

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 75 · function

```
const_iterator webrtc::RtpPacketInfos::cend() const
```

AST · строки 75–75

```
75 Возвращает entries().cend()
```

<a id="sym-1983728"></a>

## webrtc::RtpPacketInfos::crbegin

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 76 · function

```
const_reverse_iterator webrtc::RtpPacketInfos::crbegin() const
```

AST · строки 76–76

```
76 Возвращает entries().crbegin()
```

<a id="sym-1983729"></a>

## webrtc::RtpPacketInfos::crend

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 77 · function

```
const_reverse_iterator webrtc::RtpPacketInfos::crend() const
```

AST · строки 77–77

```
77 Возвращает entries().crend()
```

<a id="sym-1983730"></a>

## webrtc::RtpPacketInfos::empty

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 79 · function

```
bool webrtc::RtpPacketInfos::empty() const
```

AST · строки 79–79

```
79 Возвращает entries().empty()
```

<a id="sym-1983731"></a>

## webrtc::RtpPacketInfos::size

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 80 · function

```
size_type webrtc::RtpPacketInfos::size() const
```

AST · строки 80–80

```
80 Возвращает entries().size()
```

<a id="sym-1983732"></a>

## webrtc::RtpPacketInfos::Data::Create

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 85 · function

```
rtc::scoped_refptr<Data> webrtc::RtpPacketInfos::Data::Create(const vector_type & entries)
```

AST · строки 85–92

```
87 Если (entries.empty())
88   Возвращает nullptr
91 Возвращает rtc::make_ref_counted<Data>(entries)
```

<a id="sym-1983733"></a>

## webrtc::RtpPacketInfos::Data::Create

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 94 · function

```
rtc::scoped_refptr<Data> webrtc::RtpPacketInfos::Data::Create(vector_type && entries)
```

AST · строки 94–101

```
96 Если (entries.empty())
97   Возвращает nullptr
100 Возвращает rtc::make_ref_counted<Data>(std::move(entries))
```

<a id="sym-1983734"></a>

## webrtc::RtpPacketInfos::Data::entries

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 103 · function

```
const vector_type & webrtc::RtpPacketInfos::Data::entries() const
```

Границы Ctags · строки 103–103

```
103 Возвращает entries_
```

<a id="sym-1983735"></a>

## webrtc::RtpPacketInfos::Data::Data

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 105 · function

```
webrtc::RtpPacketInfos::Data::Data(const vector_type & entries)
```

AST · строки 105–105

```
105 Инициализирует — : entries_(entries)
105 Пустое тело функции.
```

<a id="sym-1983736"></a>

## webrtc::RtpPacketInfos::Data::Data

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 106 · function

```
webrtc::RtpPacketInfos::Data::Data(vector_type && entries)
```

AST · строки 106–106

```
106 Инициализирует — : entries_(std::move(entries))
106 Пустое тело функции.
```

<a id="sym-1983737"></a>

## webrtc::RtpPacketInfos::Data::~Data

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 107 · prototype

```
webrtc::RtpPacketInfos::Data::~Data()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983738"></a>

## webrtc::RtpPacketInfos::empty_entries

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 113 · function

```
const vector_type & webrtc::RtpPacketInfos::empty_entries()
```

Границы Ctags · строки 113–116

```
114 Объявляет — static const vector_type& value = *new vector_type();
115 Возвращает value
```

<a id="sym-1983739"></a>

## webrtc::RtpPacketInfos::entries

Source/ThirdParty/WebRTC/5414/Include/api/rtp_packet_infos.h, строка 118 · function

```
const vector_type & webrtc::RtpPacketInfos::entries() const
```

Границы Ctags · строки 118–124

```
119 Если (data_ != nullptr)
120   Возвращает data_->entries()
121 Иначе
122   Возвращает empty_entries()
```

<a id="sym-1983740"></a>

## webrtc::DegradationPreferenceToString

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 98 · prototype

```
RTC_EXPORT const char * webrtc::DegradationPreferenceToString(DegradationPreference degradation_preference)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983741"></a>

## webrtc::RtcpFeedback::RtcpFeedback

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 113 · prototype

```
webrtc::RtcpFeedback::RtcpFeedback()
```

Комментарий исходника

```
Constructors for convenience.
```

<a id="sym-1983742"></a>

## webrtc::RtcpFeedback::RtcpFeedback

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 114 · prototype

```
webrtc::RtcpFeedback::RtcpFeedback(RtcpFeedbackType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983743"></a>

## webrtc::RtcpFeedback::RtcpFeedback

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 115 · prototype

```
webrtc::RtcpFeedback::RtcpFeedback(RtcpFeedbackType type,RtcpFeedbackMessageType message_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983744"></a>

## webrtc::RtcpFeedback::RtcpFeedback

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 116 · prototype

```
webrtc::RtcpFeedback::RtcpFeedback(const RtcpFeedback &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983745"></a>

## webrtc::RtcpFeedback::~RtcpFeedback

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 117 · prototype

```
webrtc::RtcpFeedback::~RtcpFeedback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983746"></a>

## webrtc::RtcpFeedback::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 119 · function

```
bool webrtc::RtcpFeedback::operator ==(const RtcpFeedback & o) const
```

AST · строки 119–121

```
120 Возвращает type == o.type && message_type == o.message_type
```

<a id="sym-1983747"></a>

## webrtc::RtcpFeedback::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 122 · function

```
bool webrtc::RtcpFeedback::operator !=(const RtcpFeedback & o) const
```

AST · строки 122–122

```
122 Возвращает !(*this == o)
```

<a id="sym-1983748"></a>

## webrtc::RtpCodecCapability::RtpCodecCapability

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 129 · prototype

```
webrtc::RtpCodecCapability::RtpCodecCapability()
```

Вхождение вызова · строки 129–129

```
129 В теле другой функции вызывается RtpCodecCapability(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983749"></a>

## webrtc::RtpCodecCapability::~RtpCodecCapability

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 130 · prototype

```
webrtc::RtpCodecCapability::~RtpCodecCapability()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983750"></a>

## webrtc::RtpCodecCapability::mime_type

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 133 · function

```
std::string webrtc::RtpCodecCapability::mime_type() const
```

AST · строки 133–133

```
133 Возвращает MediaTypeToString(kind) + "/" + name
```

<a id="sym-1983751"></a>

## webrtc::RtpCodecCapability::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 195 · function

```
bool webrtc::RtpCodecCapability::operator ==(const RtpCodecCapability & o) const
```

AST · строки 195–205

```
196 Возвращает name == o.name && kind == o.kind && clock_rate == o.clock_rate && preferred_payload_type == o.preferred_payload_type && max_ptime == o.max_ptime && ptime == o.ptime && num_channels == o.num_channels && rtcp_feedback == o.rtcp_feedback && parameters == o.parameters && options == o.options && max_temporal_layer_extensions == o.max_temporal_layer_extensions && max_spatial_layer_extensions == o.max_spatial_layer_extensions && svc_multi_stream_support == o.svc_multi_stream_support && scalability_modes == o.scalability_modes
```

<a id="sym-1983752"></a>

## webrtc::RtpCodecCapability::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 206 · function

```
bool webrtc::RtpCodecCapability::operator !=(const RtpCodecCapability & o) const
```

AST · строки 206–206

```
206 Возвращает !(*this == o)
```

<a id="sym-1983753"></a>

## webrtc::RtpHeaderExtensionCapability::RtpHeaderExtensionCapability

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 237 · prototype

```
webrtc::RtpHeaderExtensionCapability::RtpHeaderExtensionCapability()
```

Комментарий исходника

```
Constructors for convenience.
```

<a id="sym-1983754"></a>

## webrtc::RtpHeaderExtensionCapability::RtpHeaderExtensionCapability

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 238 · prototype

```
webrtc::RtpHeaderExtensionCapability::RtpHeaderExtensionCapability(absl::string_view uri)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983755"></a>

## webrtc::RtpHeaderExtensionCapability::RtpHeaderExtensionCapability

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 239 · prototype

```
webrtc::RtpHeaderExtensionCapability::RtpHeaderExtensionCapability(absl::string_view uri,int preferred_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983756"></a>

## webrtc::RtpHeaderExtensionCapability::RtpHeaderExtensionCapability

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 240 · prototype

```
webrtc::RtpHeaderExtensionCapability::RtpHeaderExtensionCapability(absl::string_view uri,int preferred_id,RtpTransceiverDirection direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983757"></a>

## webrtc::RtpHeaderExtensionCapability::~RtpHeaderExtensionCapability

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 243 · prototype

```
webrtc::RtpHeaderExtensionCapability::~RtpHeaderExtensionCapability()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983758"></a>

## webrtc::RtpHeaderExtensionCapability::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 245 · function

```
bool webrtc::RtpHeaderExtensionCapability::operator ==(const RtpHeaderExtensionCapability & o) const
```

AST · строки 245–248

```
246 Возвращает uri == o.uri && preferred_id == o.preferred_id && preferred_encrypt == o.preferred_encrypt && direction == o.direction
```

<a id="sym-1983759"></a>

## webrtc::RtpHeaderExtensionCapability::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 249 · function

```
bool webrtc::RtpHeaderExtensionCapability::operator !=(const RtpHeaderExtensionCapability & o) const
```

AST · строки 249–251

```
250 Возвращает !(*this == o)
```

<a id="sym-1983760"></a>

## webrtc::RtpExtension::RtpExtension

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 268 · prototype

```
webrtc::RtpExtension::RtpExtension()
```

Вхождение вызова · строки 268–268

```
268 В теле другой функции вызывается RtpExtension(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983761"></a>

## webrtc::RtpExtension::RtpExtension

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 269 · prototype

```
webrtc::RtpExtension::RtpExtension(absl::string_view uri,int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983762"></a>

## webrtc::RtpExtension::RtpExtension

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 270 · prototype

```
webrtc::RtpExtension::RtpExtension(absl::string_view uri,int id,bool encrypt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983763"></a>

## webrtc::RtpExtension::~RtpExtension

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 271 · prototype

```
webrtc::RtpExtension::~RtpExtension()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983764"></a>

## webrtc::RtpExtension::ToString

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 273 · prototype

```
std::string webrtc::RtpExtension::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983765"></a>

## webrtc::RtpExtension::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 274 · function

```
bool webrtc::RtpExtension::operator ==(const RtpExtension & rhs) const
```

AST · строки 274–276

```
275 Возвращает uri == rhs.uri && id == rhs.id && encrypt == rhs.encrypt
```

<a id="sym-1983766"></a>

## webrtc::RtpExtension::IsSupportedForAudio

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 277 · prototype

```
bool webrtc::RtpExtension::IsSupportedForAudio(absl::string_view uri)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983767"></a>

## webrtc::RtpExtension::IsSupportedForVideo

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 278 · prototype

```
bool webrtc::RtpExtension::IsSupportedForVideo(absl::string_view uri)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983768"></a>

## webrtc::RtpExtension::IsEncryptionSupported

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 280 · prototype

```
bool webrtc::RtpExtension::IsEncryptionSupported(absl::string_view uri)
```

Комментарий исходника

```
Return "true" if the given RTP header extension URI may be encrypted.
```

<a id="sym-1983769"></a>

## webrtc::RtpExtension::FindHeaderExtensionByUri

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 283 · prototype

```
const RtpExtension * webrtc::RtpExtension::FindHeaderExtensionByUri(const std::vector<RtpExtension> & extensions,absl::string_view uri,Filter filter)
```

Комментарий исходника

```
Returns the header extension with the given URI or nullptr if not found.
```

<a id="sym-1983770"></a>

## webrtc::RtpExtension::FindHeaderExtensionByUriAndEncryption

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 290 · prototype

```
const RtpExtension * webrtc::RtpExtension::FindHeaderExtensionByUriAndEncryption(const std::vector<RtpExtension> & extensions,absl::string_view uri,bool encrypt)
```

Комментарий исходника

```
Returns the header extension with the given URI and encrypt parameter,
if found, otherwise nullptr.
```

<a id="sym-1983771"></a>

## webrtc::RtpExtension::DeduplicateHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 299 · prototype

```
const std::vector<RtpExtension> webrtc::RtpExtension::DeduplicateHeaderExtensions(const std::vector<RtpExtension> & extensions,Filter filter)
```

Комментарий исходника

```
Returns a list of extensions where any extension URI is unique.
The returned list will be sorted by uri first, then encrypt and id last.
Having the list sorted allows the caller fo compare filtered lists for
equality to detect when changes have been made.
```

<a id="sym-1983772"></a>

## webrtc::RtpFecParameters::RtpFecParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 414 · prototype

```
webrtc::RtpFecParameters::RtpFecParameters()
```

Комментарий исходника

```
Constructors for convenience.
```

<a id="sym-1983773"></a>

## webrtc::RtpFecParameters::RtpFecParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 415 · prototype

```
webrtc::RtpFecParameters::RtpFecParameters(FecMechanism mechanism)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983774"></a>

## webrtc::RtpFecParameters::RtpFecParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 416 · prototype

```
webrtc::RtpFecParameters::RtpFecParameters(FecMechanism mechanism,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983775"></a>

## webrtc::RtpFecParameters::RtpFecParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 417 · prototype

```
webrtc::RtpFecParameters::RtpFecParameters(const RtpFecParameters &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983776"></a>

## webrtc::RtpFecParameters::~RtpFecParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 418 · prototype

```
webrtc::RtpFecParameters::~RtpFecParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983777"></a>

## webrtc::RtpFecParameters::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 420 · function

```
bool webrtc::RtpFecParameters::operator ==(const RtpFecParameters & o) const
```

AST · строки 420–422

```
421 Возвращает ssrc == o.ssrc && mechanism == o.mechanism
```

<a id="sym-1983778"></a>

## webrtc::RtpFecParameters::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 423 · function

```
bool webrtc::RtpFecParameters::operator !=(const RtpFecParameters & o) const
```

AST · строки 423–423

```
423 Возвращает !(*this == o)
```

<a id="sym-1983779"></a>

## webrtc::RtpRtxParameters::RtpRtxParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 432 · prototype

```
webrtc::RtpRtxParameters::RtpRtxParameters()
```

Комментарий исходника

```
Constructors for convenience.
```

<a id="sym-1983780"></a>

## webrtc::RtpRtxParameters::RtpRtxParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 433 · prototype

```
webrtc::RtpRtxParameters::RtpRtxParameters(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983781"></a>

## webrtc::RtpRtxParameters::RtpRtxParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 434 · prototype

```
webrtc::RtpRtxParameters::RtpRtxParameters(const RtpRtxParameters &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983782"></a>

## webrtc::RtpRtxParameters::~RtpRtxParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 435 · prototype

```
webrtc::RtpRtxParameters::~RtpRtxParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983783"></a>

## webrtc::RtpRtxParameters::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 437 · function

```
bool webrtc::RtpRtxParameters::operator ==(const RtpRtxParameters & o) const
```

Результат определяет оператор == для левого операнда ssrc и правого операнда o.ssrc.

AST · строки 437–437

```
437 Возвращает ssrc == o.ssrc
```

<a id="sym-1983784"></a>

## webrtc::RtpRtxParameters::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 438 · function

```
bool webrtc::RtpRtxParameters::operator !=(const RtpRtxParameters & o) const
```

AST · строки 438–438

```
438 Возвращает !(*this == o)
```

<a id="sym-1983785"></a>

## webrtc::RtpEncodingParameters::RtpEncodingParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 442 · prototype

```
webrtc::RtpEncodingParameters::RtpEncodingParameters()
```

Вхождение вызова · строки 442–442

```
442 В теле другой функции вызывается RtpEncodingParameters(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983786"></a>

## webrtc::RtpEncodingParameters::RtpEncodingParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 443 · prototype

```
webrtc::RtpEncodingParameters::RtpEncodingParameters(const RtpEncodingParameters &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983787"></a>

## webrtc::RtpEncodingParameters::~RtpEncodingParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 444 · prototype

```
webrtc::RtpEncodingParameters::~RtpEncodingParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983788"></a>

## webrtc::RtpEncodingParameters::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 540 · function

```
bool webrtc::RtpEncodingParameters::operator ==(const RtpEncodingParameters & o) const
```

AST · строки 540–551

```
541 Возвращает ssrc == o.ssrc && bitrate_priority == o.bitrate_priority && network_priority == o.network_priority && max_bitrate_bps == o.max_bitrate_bps && min_bitrate_bps == o.min_bitrate_bps && max_framerate == o.max_framerate && num_temporal_layers == o.num_temporal_layers && scale_resolution_down_by == o.scale_resolution_down_by && active == o.active && rid == o.rid && adaptive_ptime == o.adaptive_ptime && requested_resolution == o.requested_resolution
```

<a id="sym-1983789"></a>

## webrtc::RtpEncodingParameters::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 552 · function

```
bool webrtc::RtpEncodingParameters::operator !=(const RtpEncodingParameters & o) const
```

AST · строки 552–554

```
553 Возвращает !(*this == o)
```

<a id="sym-1983790"></a>

## webrtc::RtpCodecParameters::RtpCodecParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 558 · prototype

```
webrtc::RtpCodecParameters::RtpCodecParameters()
```

Вхождение вызова · строки 558–558

```
558 В теле другой функции вызывается RtpCodecParameters(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983791"></a>

## webrtc::RtpCodecParameters::RtpCodecParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 559 · prototype

```
webrtc::RtpCodecParameters::RtpCodecParameters(const RtpCodecParameters &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983792"></a>

## webrtc::RtpCodecParameters::~RtpCodecParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 560 · prototype

```
webrtc::RtpCodecParameters::~RtpCodecParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983793"></a>

## webrtc::RtpCodecParameters::mime_type

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 563 · function

```
std::string webrtc::RtpCodecParameters::mime_type() const
```

AST · строки 563–563

```
563 Возвращает MediaTypeToString(kind) + "/" + name
```

<a id="sym-1983794"></a>

## webrtc::RtpCodecParameters::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 609 · function

```
bool webrtc::RtpCodecParameters::operator ==(const RtpCodecParameters & o) const
```

AST · строки 609–614

```
610 Возвращает name == o.name && kind == o.kind && payload_type == o.payload_type && clock_rate == o.clock_rate && num_channels == o.num_channels && max_ptime == o.max_ptime && ptime == o.ptime && rtcp_feedback == o.rtcp_feedback && parameters == o.parameters
```

<a id="sym-1983795"></a>

## webrtc::RtpCodecParameters::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 615 · function

```
bool webrtc::RtpCodecParameters::operator !=(const RtpCodecParameters & o) const
```

AST · строки 615–615

```
615 Возвращает !(*this == o)
```

<a id="sym-1983796"></a>

## webrtc::RtpCapabilities::RtpCapabilities

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 621 · prototype

```
webrtc::RtpCapabilities::RtpCapabilities()
```

Вхождение вызова · строки 621–621

```
621 В теле другой функции вызывается RtpCapabilities(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983797"></a>

## webrtc::RtpCapabilities::~RtpCapabilities

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 622 · prototype

```
webrtc::RtpCapabilities::~RtpCapabilities()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983798"></a>

## webrtc::RtpCapabilities::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 635 · function

```
bool webrtc::RtpCapabilities::operator ==(const RtpCapabilities & o) const
```

AST · строки 635–638

```
636 Возвращает codecs == o.codecs && header_extensions == o.header_extensions && fec == o.fec
```

<a id="sym-1983799"></a>

## webrtc::RtpCapabilities::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 639 · function

```
bool webrtc::RtpCapabilities::operator !=(const RtpCapabilities & o) const
```

AST · строки 639–639

```
639 Возвращает !(*this == o)
```

<a id="sym-1983800"></a>

## webrtc::RtcpParameters::RtcpParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 643 · prototype

```
webrtc::RtcpParameters::RtcpParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983801"></a>

## webrtc::RtcpParameters::RtcpParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 644 · prototype

```
webrtc::RtcpParameters::RtcpParameters(const RtcpParameters &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983802"></a>

## webrtc::RtcpParameters::~RtcpParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 645 · prototype

```
webrtc::RtcpParameters::~RtcpParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983803"></a>

## webrtc::RtcpParameters::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 670 · function

```
bool webrtc::RtcpParameters::operator ==(const RtcpParameters & o) const
```

AST · строки 670–673

```
671 Возвращает ssrc == o.ssrc && cname == o.cname && reduced_size == o.reduced_size && mux == o.mux
```

<a id="sym-1983804"></a>

## webrtc::RtcpParameters::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 674 · function

```
bool webrtc::RtcpParameters::operator !=(const RtcpParameters & o) const
```

AST · строки 674–674

```
674 Возвращает !(*this == o)
```

<a id="sym-1983805"></a>

## webrtc::RtpParameters::RtpParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 678 · prototype

```
webrtc::RtpParameters::RtpParameters()
```

Вхождение вызова · строки 678–678

```
678 В теле другой функции вызывается RtpParameters(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983806"></a>

## webrtc::RtpParameters::RtpParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 679 · prototype

```
webrtc::RtpParameters::RtpParameters(const RtpParameters &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983807"></a>

## webrtc::RtpParameters::~RtpParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 680 · prototype

```
webrtc::RtpParameters::~RtpParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983808"></a>

## webrtc::RtpParameters::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 708 · function

```
bool webrtc::RtpParameters::operator ==(const RtpParameters & o) const
```

AST · строки 708–713

```
709 Возвращает mid == o.mid && codecs == o.codecs && header_extensions == o.header_extensions && encodings == o.encodings && rtcp == o.rtcp && degradation_preference == o.degradation_preference
```

<a id="sym-1983809"></a>

## webrtc::RtpParameters::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/rtp_parameters.h, строка 714 · function

```
bool webrtc::RtpParameters::operator !=(const RtpParameters & o) const
```

AST · строки 714–714

```
714 Возвращает !(*this == o)
```

<a id="sym-1983810"></a>

## webrtc::RtpReceiverObserverInterface::OnFirstPacketReceived

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 41 · prototype

```
void webrtc::RtpReceiverObserverInterface::OnFirstPacketReceived(cricket::MediaType media_type)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983811"></a>

## webrtc::RtpReceiverObserverInterface::~RtpReceiverObserverInterface

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 44 · function

```
webrtc::RtpReceiverObserverInterface::~RtpReceiverObserverInterface()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1983812"></a>

## webrtc::RtpReceiverInterface::track

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 49 · prototype

```
rtc::scoped_refptr<MediaStreamTrackInterface> webrtc::RtpReceiverInterface::track() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983813"></a>

## webrtc::RtpReceiverInterface::dtls_transport

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 55 · prototype

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::RtpReceiverInterface::dtls_transport() const
```

Комментарий исходника

```
The dtlsTransport attribute exposes the DTLS transport on which the
media is received. It may be null.
https://w3c.github.io/webrtc-pc/#dom-rtcrtpreceiver-transport
TODO(https://bugs.webrtc.org/907849) remove default implementation
```

<a id="sym-1983814"></a>

## webrtc::RtpReceiverInterface::stream_ids

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 64 · prototype

```
std::vector<std::string> webrtc::RtpReceiverInterface::stream_ids() const
```

Комментарий исходника

```
The list of streams that `track` is associated with. This is the same as
the [[AssociatedRemoteMediaStreams]] internal slot in the spec.
https://w3c.github.io/webrtc-pc/#dfn-associatedremotemediastreams
TODO(hbos): Make pure virtual as soon as Chromium's mock implements this.
TODO(https://crbug.com/webrtc/9480): Remove streams() in favor of
stream_ids() as soon as downstream projects are no longer dependent on
stream objects.
```

<a id="sym-1983815"></a>

## webrtc::RtpReceiverInterface::streams

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 65 · prototype

```
std::vector<rtc::scoped_refptr<MediaStreamInterface>> webrtc::RtpReceiverInterface::streams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983816"></a>

## webrtc::RtpReceiverInterface::media_type

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 68 · prototype

```
cricket::MediaType webrtc::RtpReceiverInterface::media_type() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983817"></a>

## webrtc::RtpReceiverInterface::id

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 72 · prototype

```
std::string webrtc::RtpReceiverInterface::id() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983818"></a>

## webrtc::RtpReceiverInterface::GetParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 77 · prototype

```
RtpParameters webrtc::RtpReceiverInterface::GetParameters() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983819"></a>

## webrtc::RtpReceiverInterface::SetParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 80 · function

```
bool webrtc::RtpReceiverInterface::SetParameters(const RtpParameters & parameters)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-1983820"></a>

## webrtc::RtpReceiverInterface::SetObserver

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 84 · prototype

```
void webrtc::RtpReceiverInterface::SetObserver(RtpReceiverObserverInterface * observer)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983821"></a>

## webrtc::RtpReceiverInterface::SetJitterBufferMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 90 · prototype

```
void webrtc::RtpReceiverInterface::SetJitterBufferMinimumDelay(absl::optional<double> delay_seconds)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983822"></a>

## webrtc::RtpReceiverInterface::GetSources

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 96 · prototype

```
std::vector<RtpSource> webrtc::RtpReceiverInterface::GetSources() const
```

Комментарий исходника

```
TODO(zhihuang): Remove the default implementation once the subclasses
implement this. Currently, the only relevant subclass is the
content::FakeRtpReceiver in Chromium.
```

<a id="sym-1983823"></a>

## webrtc::RtpReceiverInterface::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 103 · prototype

```
void webrtc::RtpReceiverInterface::SetFrameDecryptor(rtc::scoped_refptr<FrameDecryptorInterface> frame_decryptor)
```

Комментарий исходника

```
Sets a user defined frame decryptor that will decrypt the entire frame
before it is sent across the network. This will decrypt the entire frame
using the user provided decryption mechanism regardless of whether SRTP is
enabled or not.
TODO(bugs.webrtc.org/12772): Remove.
```

<a id="sym-1983824"></a>

## webrtc::RtpReceiverInterface::GetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 109 · prototype

```
rtc::scoped_refptr<FrameDecryptorInterface> webrtc::RtpReceiverInterface::GetFrameDecryptor() const
```

Комментарий исходника

```
Returns a pointer to the frame decryptor set previously by the
user. This can be used to update the state of the object.
TODO(bugs.webrtc.org/12772): Remove.
```

<a id="sym-1983825"></a>

## webrtc::RtpReceiverInterface::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 114 · prototype

```
void webrtc::RtpReceiverInterface::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<FrameTransformerInterface> frame_transformer)
```

Комментарий исходника

```
Sets a frame transformer between the depacketizer and the decoder to enable
client code to transform received frames according to their own processing
logic.
```

<a id="sym-1983826"></a>

## webrtc::RtpReceiverInterface::~RtpReceiverInterface

Source/ThirdParty/WebRTC/5414/Include/api/rtp_receiver_interface.h, строка 118 · prototype

```
webrtc::RtpReceiverInterface::~RtpReceiverInterface()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983827"></a>

## webrtc::RtpSenderInterface::SetTrack

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 40 · prototype

```
bool webrtc::RtpSenderInterface::SetTrack(MediaStreamTrackInterface * track)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983828"></a>

## webrtc::RtpSenderInterface::track

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 41 · prototype

```
rtc::scoped_refptr<MediaStreamTrackInterface> webrtc::RtpSenderInterface::track() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983829"></a>

## webrtc::RtpSenderInterface::dtls_transport

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 46 · prototype

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::RtpSenderInterface::dtls_transport() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983830"></a>

## webrtc::RtpSenderInterface::ssrc

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 52 · prototype

```
uint32_t webrtc::RtpSenderInterface::ssrc() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983831"></a>

## webrtc::RtpSenderInterface::media_type

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 55 · prototype

```
cricket::MediaType webrtc::RtpSenderInterface::media_type() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983832"></a>

## webrtc::RtpSenderInterface::id

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 59 · prototype

```
std::string webrtc::RtpSenderInterface::id() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983833"></a>

## webrtc::RtpSenderInterface::stream_ids

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 64 · prototype

```
std::vector<std::string> webrtc::RtpSenderInterface::stream_ids() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983834"></a>

## webrtc::RtpSenderInterface::SetStreams

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 69 · prototype

```
void webrtc::RtpSenderInterface::SetStreams(const std::vector<std::string> & stream_ids)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983835"></a>

## webrtc::RtpSenderInterface::init_send_encodings

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 75 · prototype

```
std::vector<RtpEncodingParameters> webrtc::RtpSenderInterface::init_send_encodings() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983836"></a>

## webrtc::RtpSenderInterface::GetParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 77 · prototype

```
RtpParameters webrtc::RtpSenderInterface::GetParameters() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983837"></a>

## webrtc::RtpSenderInterface::SetParameters

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 81 · prototype

```
RTCError webrtc::RtpSenderInterface::SetParameters(const RtpParameters & parameters)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983838"></a>

## webrtc::RtpSenderInterface::GetDtmfSender

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 84 · prototype

```
rtc::scoped_refptr<DtmfSenderInterface> webrtc::RtpSenderInterface::GetDtmfSender() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983839"></a>

## webrtc::RtpSenderInterface::SetFrameEncryptor

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 90 · prototype

```
void webrtc::RtpSenderInterface::SetFrameEncryptor(rtc::scoped_refptr<FrameEncryptorInterface> frame_encryptor)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983840"></a>

## webrtc::RtpSenderInterface::GetFrameEncryptor

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 95 · prototype

```
rtc::scoped_refptr<FrameEncryptorInterface> webrtc::RtpSenderInterface::GetFrameEncryptor() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983841"></a>

## webrtc::RtpSenderInterface::SetEncoderToPacketizerFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 98 · prototype

```
void webrtc::RtpSenderInterface::SetEncoderToPacketizerFrameTransformer(rtc::scoped_refptr<FrameTransformerInterface> frame_transformer)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983842"></a>

## webrtc::RtpSenderInterface::SetEncoderSelector

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 103 · prototype

```
void webrtc::RtpSenderInterface::SetEncoderSelector(std::unique_ptr<VideoEncoderFactory::EncoderSelectorInterface> encoder_selector)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983843"></a>

## webrtc::RtpSenderInterface::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 108 · function

```
RTCError webrtc::RtpSenderInterface::GenerateKeyFrame(const std::vector<std::string> & rids)
```

Возвращает результат RTCError::OK без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–110

```
109 Возвращает RTCError::OK()
```

<a id="sym-1983844"></a>

## webrtc::RtpSenderInterface::~RtpSenderInterface

Source/ThirdParty/WebRTC/5414/Include/api/rtp_sender_interface.h, строка 113 · prototype

```
webrtc::RtpSenderInterface::~RtpSenderInterface()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983845"></a>

## webrtc::RtpTransceiverInit::RtpTransceiverInit

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 35 · prototype

```
webrtc::RtpTransceiverInit::RtpTransceiverInit()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается RtpTransceiverInit(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1983846"></a>

## webrtc::RtpTransceiverInit::RtpTransceiverInit

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 36 · prototype

```
webrtc::RtpTransceiverInit::RtpTransceiverInit(const RtpTransceiverInit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983847"></a>

## webrtc::RtpTransceiverInit::~RtpTransceiverInit

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 37 · prototype

```
webrtc::RtpTransceiverInit::~RtpTransceiverInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983848"></a>

## webrtc::RtpTransceiverInterface::media_type

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 66 · prototype

```
cricket::MediaType webrtc::RtpTransceiverInterface::media_type() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983849"></a>

## webrtc::RtpTransceiverInterface::mid

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 72 · prototype

```
absl::optional<std::string> webrtc::RtpTransceiverInterface::mid() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983850"></a>

## webrtc::RtpTransceiverInterface::sender

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 78 · prototype

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::RtpTransceiverInterface::sender() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983851"></a>

## webrtc::RtpTransceiverInterface::receiver

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 84 · prototype

```
rtc::scoped_refptr<RtpReceiverInterface> webrtc::RtpTransceiverInterface::receiver() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983852"></a>

## webrtc::RtpTransceiverInterface::stopped

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 91 · prototype

```
bool webrtc::RtpTransceiverInterface::stopped() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983853"></a>

## webrtc::RtpTransceiverInterface::stopping

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 100 · prototype

```
bool webrtc::RtpTransceiverInterface::stopping() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983854"></a>

## webrtc::RtpTransceiverInterface::direction

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 105 · prototype

```
RtpTransceiverDirection webrtc::RtpTransceiverInterface::direction() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983855"></a>

## webrtc::RtpTransceiverInterface::SetDirection

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 115 · prototype

```
ABSL_DEPRECATED ("Use SetDirectionWithError instead")void webrtc::RtpTransceiverInterface::SetDirection(RtpTransceiverDirection new_direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983856"></a>

## webrtc::RtpTransceiverInterface::SetDirectionWithError

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 116 · prototype

```
RTCError webrtc::RtpTransceiverInterface::SetDirectionWithError(RtpTransceiverDirection new_direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983857"></a>

## webrtc::RtpTransceiverInterface::current_direction

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 122 · prototype

```
absl::optional<RtpTransceiverDirection> webrtc::RtpTransceiverInterface::current_direction() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983858"></a>

## webrtc::RtpTransceiverInterface::fired_direction

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 129 · prototype

```
absl::optional<RtpTransceiverDirection> webrtc::RtpTransceiverInterface::fired_direction() const
```

Комментарий исходника

```
An internal slot designating for which direction the relevant
PeerConnection events have been fired. This is to ensure that events like
OnAddTrack only get fired once even if the same session description is
applied again.
Exposed in the public interface for use by Chromium.
```

<a id="sym-1983859"></a>

## webrtc::RtpTransceiverInterface::StopStandard

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 137 · prototype

```
RTCError webrtc::RtpTransceiverInterface::StopStandard()
```

Комментарий исходника

```
Initiates a stop of the transceiver.
The stop is complete when stopped() returns true.
A stopped transceiver can be reused for a different track.
https://w3c.github.io/webrtc-pc/#dom-rtcrtptransceiver-stop
TODO(hta): Rename to Stop() when users of the non-standard Stop() are
updated.
```

<a id="sym-1983860"></a>

## webrtc::RtpTransceiverInterface::StopInternal

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 142 · prototype

```
void webrtc::RtpTransceiverInterface::StopInternal()
```

Комментарий исходника

```
Stops a transceiver immediately, without waiting for signalling.
This is an internal function, and is exposed for historical reasons.
https://w3c.github.io/webrtc-pc/#dfn-stop-the-rtcrtptransceiver
```

<a id="sym-1983861"></a>

## webrtc::RtpTransceiverInterface::Stop

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 143 · prototype

```
ABSL_DEPRECATED ("Use StopStandard instead")void webrtc::RtpTransceiverInterface::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983862"></a>

## webrtc::RtpTransceiverInterface::SetCodecPreferences

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 148 · prototype

```
RTCError webrtc::RtpTransceiverInterface::SetCodecPreferences(rtc::ArrayView<RtpCodecCapability> codecs)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983863"></a>

## webrtc::RtpTransceiverInterface::codec_preferences

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 150 · prototype

```
std::vector<RtpCodecCapability> webrtc::RtpTransceiverInterface::codec_preferences() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983864"></a>

## webrtc::RtpTransceiverInterface::HeaderExtensionsToOffer

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 156 · prototype

```
std::vector<RtpHeaderExtensionCapability> webrtc::RtpTransceiverInterface::HeaderExtensionsToOffer() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983865"></a>

## webrtc::RtpTransceiverInterface::HeaderExtensionsNegotiated

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 162 · prototype

```
std::vector<RtpHeaderExtensionCapability> webrtc::RtpTransceiverInterface::HeaderExtensionsNegotiated() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983866"></a>

## webrtc::RtpTransceiverInterface::SetOfferedRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 168 · prototype

```
webrtc::RTCError webrtc::RtpTransceiverInterface::SetOfferedRtpHeaderExtensions(rtc::ArrayView<const RtpHeaderExtensionCapability> header_extensions_to_offer)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983867"></a>

## webrtc::RtpTransceiverInterface::~RtpTransceiverInterface

Source/ThirdParty/WebRTC/5414/Include/api/rtp_transceiver_interface.h, строка 173 · prototype

```
webrtc::RtpTransceiverInterface::~RtpTransceiverInterface()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983868"></a>

## rtc::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 76 · function

```
rtc::scoped_refptr::scoped_refptr()
```

AST · строки 76–76

```
76 Инициализирует — : ptr_(nullptr)
76 Пустое тело функции.
```

<a id="sym-1983869"></a>

## rtc::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 77 · function

```
rtc::scoped_refptr::scoped_refptr(std::nullptr_t)
```

AST · строки 77–77

```
77 Инициализирует — : ptr_(nullptr)
77 Пустое тело функции.
```

<a id="sym-1983870"></a>

## rtc::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 79 · function

```
rtc::scoped_refptr::scoped_refptr(T * p)
```

AST · строки 79–82

```
79 Инициализирует — : ptr_(p)
80 Если (ptr_)
81   Вызывает ptr_->AddRef()
```

<a id="sym-1983871"></a>

## rtc::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 84 · function

```
rtc::scoped_refptr::scoped_refptr(const scoped_refptr<T> & r)
```

AST · строки 84–87

```
84 Инициализирует — : ptr_(r.ptr_)
85 Если (ptr_)
86   Вызывает ptr_->AddRef()
```

<a id="sym-1983872"></a>

## rtc::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 90 · function

```
rtc::scoped_refptr::scoped_refptr(const scoped_refptr<U> & r)
```

AST · строки 90–93

```
90 Инициализирует — : ptr_(r.get())
91 Если (ptr_)
92   Вызывает ptr_->AddRef()
```

<a id="sym-1983873"></a>

## rtc::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 96 · function

```
rtc::scoped_refptr::scoped_refptr(scoped_refptr<T> && r)
```

AST · строки 96–96

```
96 Инициализирует — : ptr_(r.release())
96 Пустое тело функции.
```

<a id="sym-1983874"></a>

## rtc::scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 99 · function

```
rtc::scoped_refptr::scoped_refptr(scoped_refptr<U> && r)
```

AST · строки 99–99

```
99 Инициализирует — : ptr_(r.release())
99 Пустое тело функции.
```

<a id="sym-1983875"></a>

## rtc::scoped_refptr::~scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 101 · function

```
rtc::scoped_refptr::~scoped_refptr()
```

AST · строки 101–104

```
102 Если (ptr_)
103   Вызывает ptr_->Release()
```

<a id="sym-1983876"></a>

## rtc::scoped_refptr::get

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 106 · function

```
T * rtc::scoped_refptr::get() const
```

AST · строки 106–106

```
106 Возвращает ptr_
```

<a id="sym-1983877"></a>

## rtc::scoped_refptr::operator bool

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 107 · function

```
rtc::scoped_refptr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 107–107

```
107 Возвращает ptr_ != nullptr
```

<a id="sym-1983878"></a>

## rtc::scoped_refptr::operator *

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 108 · function

```
T & rtc::scoped_refptr::operator *() const
```

Границы Ctags · строки 108–108

```
108 Возвращает *ptr_
```

<a id="sym-1983879"></a>

## rtc::scoped_refptr::operator ->

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 109 · function

```
T * rtc::scoped_refptr::operator ->() const
```

AST · строки 109–109

```
109 Возвращает ptr_
```

<a id="sym-1983880"></a>

## rtc::scoped_refptr::release

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 116 · function

```
T * rtc::scoped_refptr::release()
```

AST · строки 116–120

```
117 Объявляет — T* retVal = ptr_;
118 Записывает в ptr_ значение nullptr
119 Возвращает retVal
```

<a id="sym-1983881"></a>

## rtc::scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 122 · function

```
scoped_refptr<T> & rtc::scoped_refptr::operator =(T * p)
```

Границы Ctags · строки 122–130

```
124 Если (p)
125   Вызывает p->AddRef()
126 Если (ptr_)
127   Вызывает ptr_->Release()
128 Записывает в ptr_ значение p
129 Возвращает *this
```

<a id="sym-1983882"></a>

## rtc::scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 132 · function

```
scoped_refptr<T> & rtc::scoped_refptr::operator =(const scoped_refptr<T> & r)
```

Границы Ctags · строки 132–134

```
133 Возвращает *this = r.ptr_
```

<a id="sym-1983883"></a>

## rtc::scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 137 · function

```
scoped_refptr<T> & rtc::scoped_refptr::operator =(const scoped_refptr<U> & r)
```

Границы Ctags · строки 137–139

```
138 Возвращает *this = r.get()
```

<a id="sym-1983884"></a>

## rtc::scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 141 · function

```
scoped_refptr<T> & rtc::scoped_refptr::operator =(scoped_refptr<T> && r)
```

Границы Ctags · строки 141–144

```
142 Вызывает scoped_refptr<T>(std::move(r)).swap(*this)
143 Возвращает *this
```

<a id="sym-1983885"></a>

## rtc::scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 147 · function

```
scoped_refptr<T> & rtc::scoped_refptr::operator =(scoped_refptr<U> && r)
```

Границы Ctags · строки 147–150

```
148 Вызывает scoped_refptr<T>(std::move(r)).swap(*this)
149 Возвращает *this
```

<a id="sym-1983886"></a>

## rtc::scoped_refptr::swap

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 152 · function

```
void rtc::scoped_refptr::swap(T ** pp)
```

AST · строки 152–156

```
153 Объявляет — T* p = ptr_;
154 Записывает в ptr_ значение *pp
155 Записывает в *pp значение p
```

<a id="sym-1983887"></a>

## rtc::scoped_refptr::swap

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 158 · function

```
void rtc::scoped_refptr::swap(scoped_refptr<T> & r)
```

Передаёт управление swap с аргументами &r.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 158–158

```
158 Вызывает swap(&r.ptr_)
```

<a id="sym-1983888"></a>

## rtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 165 · function

```
bool rtc::operator ==(const rtc::scoped_refptr<T> & a,const rtc::scoped_refptr<U> & b)
```

AST · строки 165–168

```
167 Возвращает a.get() == b.get()
```

<a id="sym-1983889"></a>

## rtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 170 · function

```
bool rtc::operator !=(const rtc::scoped_refptr<T> & a,const rtc::scoped_refptr<U> & b)
```

AST · строки 170–173

```
172 Возвращает !(a == b)
```

<a id="sym-1983890"></a>

## rtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 176 · function

```
bool rtc::operator ==(const rtc::scoped_refptr<T> & a,std::nullptr_t)
```

AST · строки 176–178

```
177 Возвращает a.get() == nullptr
```

<a id="sym-1983891"></a>

## rtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 181 · function

```
bool rtc::operator !=(const rtc::scoped_refptr<T> & a,std::nullptr_t)
```

AST · строки 181–183

```
182 Возвращает !(a == nullptr)
```

<a id="sym-1983892"></a>

## rtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 186 · function

```
bool rtc::operator ==(std::nullptr_t,const rtc::scoped_refptr<T> & a)
```

AST · строки 186–188

```
187 Возвращает a.get() == nullptr
```

<a id="sym-1983893"></a>

## rtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 191 · function

```
bool rtc::operator !=(std::nullptr_t,const rtc::scoped_refptr<T> & a)
```

AST · строки 191–193

```
192 Возвращает !(a == nullptr)
```

<a id="sym-1983894"></a>

## rtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 197 · function

```
bool rtc::operator ==(const rtc::scoped_refptr<T> & a,const U * b)
```

AST · строки 197–199

```
198 Возвращает a.get() == b
```

<a id="sym-1983895"></a>

## rtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 201 · function

```
bool rtc::operator !=(const rtc::scoped_refptr<T> & a,const U * b)
```

AST · строки 201–203

```
202 Возвращает !(a == b)
```

<a id="sym-1983896"></a>

## rtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 206 · function

```
bool rtc::operator ==(const T * a,const rtc::scoped_refptr<U> & b)
```

AST · строки 206–208

```
207 Возвращает a == b.get()
```

<a id="sym-1983897"></a>

## rtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 210 · function

```
bool rtc::operator !=(const T * a,const rtc::scoped_refptr<U> & b)
```

AST · строки 210–212

```
211 Возвращает !(a == b)
```

<a id="sym-1983898"></a>

## rtc::operator <

Source/ThirdParty/WebRTC/5414/Include/api/scoped_refptr.h, строка 216 · function

```
bool rtc::operator <(const rtc::scoped_refptr<T> & a,const rtc::scoped_refptr<U> & b)
```

AST · строки 216–218

```
217 Возвращает a.get() < b.get()
```

<a id="sym-1983899"></a>

## webrtc::SctpTransportInformation::SctpTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 38 · prototype

```
webrtc::SctpTransportInformation::SctpTransportInformation()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983900"></a>

## webrtc::SctpTransportInformation::SctpTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 39 · prototype

```
webrtc::SctpTransportInformation::SctpTransportInformation(const SctpTransportInformation &)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983901"></a>

## webrtc::SctpTransportInformation::SctpTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 40 · prototype

```
webrtc::SctpTransportInformation::SctpTransportInformation(SctpTransportState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983902"></a>

## webrtc::SctpTransportInformation::SctpTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 41 · prototype

```
webrtc::SctpTransportInformation::SctpTransportInformation(SctpTransportState state,rtc::scoped_refptr<DtlsTransportInterface> dtls_transport,absl::optional<double> max_message_size,absl::optional<int> max_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1983903"></a>

## webrtc::SctpTransportInformation::~SctpTransportInformation

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 46 · prototype

```
webrtc::SctpTransportInformation::~SctpTransportInformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1983904"></a>

## webrtc::SctpTransportInformation::dtls_transport

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 48 · function

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::SctpTransportInformation::dtls_transport() const
```

AST · строки 48–50

```
49 Возвращает dtls_transport_
```

<a id="sym-1983905"></a>

## webrtc::SctpTransportInformation::state

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 51 · function

```
SctpTransportState webrtc::SctpTransportInformation::state() const
```

AST · строки 51–51

```
51 Возвращает state_
```

<a id="sym-1983906"></a>

## webrtc::SctpTransportInformation::MaxMessageSize

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 52 · function

```
absl::optional<double> webrtc::SctpTransportInformation::MaxMessageSize() const
```

AST · строки 52–52

```
52 Возвращает max_message_size_
```

<a id="sym-1983907"></a>

## webrtc::SctpTransportInformation::MaxChannels

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 53 · function

```
absl::optional<int> webrtc::SctpTransportInformation::MaxChannels() const
```

AST · строки 53–53

```
53 Возвращает max_channels_
```

<a id="sym-1983908"></a>

## webrtc::SctpTransportObserverInterface::OnStateChange

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 67 · prototype

```
void webrtc::SctpTransportObserverInterface::OnStateChange(SctpTransportInformation info)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983909"></a>

## webrtc::SctpTransportObserverInterface::~SctpTransportObserverInterface

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 70 · prototype

```
webrtc::SctpTransportObserverInterface::~SctpTransportObserverInterface()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1983910"></a>

## webrtc::SctpTransportInterface::dtls_transport

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 81 · prototype

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::SctpTransportInterface::dtls_transport() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983911"></a>

## webrtc::SctpTransportInterface::Information

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 84 · prototype

```
SctpTransportInformation webrtc::SctpTransportInterface::Information() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983912"></a>

## webrtc::SctpTransportInterface::RegisterObserver

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 86 · prototype

```
void webrtc::SctpTransportInterface::RegisterObserver(SctpTransportObserverInterface * observer)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983913"></a>

## webrtc::SctpTransportInterface::UnregisterObserver

Source/ThirdParty/WebRTC/5414/Include/api/sctp_transport_interface.h, строка 87 · prototype

```
void webrtc::SctpTransportInterface::UnregisterObserver()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983914"></a>

## webrtc::SequenceChecker::IsCurrent

Source/ThirdParty/WebRTC/5414/Include/api/sequence_checker.h, строка 48 · function

```
bool webrtc::SequenceChecker::IsCurrent() const
```

Возвращает результат Impl::IsCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает Impl::IsCurrent()
```

<a id="sym-1983915"></a>

## webrtc::SequenceChecker::Detach

Source/ThirdParty/WebRTC/5414/Include/api/sequence_checker.h, строка 52 · function

```
void webrtc::SequenceChecker::Detach()
```

Передаёт управление Impl::Detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает Impl::Detach()
```

<a id="sym-1983916"></a>

## webrtc::SetLocalDescriptionObserverInterface::OnSetLocalDescriptionComplete

Source/ThirdParty/WebRTC/5414/Include/api/set_local_description_observer_interface.h, строка 25 · prototype

```
void webrtc::SetLocalDescriptionObserverInterface::OnSetLocalDescriptionComplete(RTCError error)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983917"></a>

## webrtc::SetRemoteDescriptionObserverInterface::OnSetRemoteDescriptionComplete

Source/ThirdParty/WebRTC/5414/Include/api/set_remote_description_observer_interface.h, строка 26 · prototype

```
void webrtc::SetRemoteDescriptionObserverInterface::OnSetRemoteDescriptionComplete(RTCError error)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983918"></a>

## webrtc::RTCStats::RTCStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 58 · function

```
webrtc::RTCStats::RTCStats(const std::string & id,int64_t timestamp_us)
```

AST · строки 58–59

```
59 Инициализирует — : id_(id), timestamp_us_(timestamp_us)
59 Пустое тело функции.
```

<a id="sym-1983919"></a>

## webrtc::RTCStats::RTCStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 60 · function

```
webrtc::RTCStats::RTCStats(std::string && id,int64_t timestamp_us)
```

AST · строки 60–61

```
61 Инициализирует — : id_(std::move(id)), timestamp_us_(timestamp_us)
61 Пустое тело функции.
```

<a id="sym-1983920"></a>

## webrtc::RTCStats::~RTCStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 62 · function

```
webrtc::RTCStats::~RTCStats()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1983921"></a>

## webrtc::RTCStats::copy

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 64 · prototype

```
std::unique_ptr<RTCStats> webrtc::RTCStats::copy() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983922"></a>

## webrtc::RTCStats::id

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 66 · function

```
const std::string & webrtc::RTCStats::id() const
```

Границы Ctags · строки 66–66

```
66 Возвращает id_
```

<a id="sym-1983923"></a>

## webrtc::RTCStats::timestamp_us

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 68 · function

```
int64_t webrtc::RTCStats::timestamp_us() const
```

AST · строки 68–68

```
68 Возвращает timestamp_us_
```

<a id="sym-1983924"></a>

## webrtc::RTCStats::type

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 70 · prototype

```
const char * webrtc::RTCStats::type() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983925"></a>

## webrtc::RTCStats::Members

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 74 · prototype

```
std::vector<const RTCStatsMemberInterface * > webrtc::RTCStats::Members() const
```

Комментарий исходника

```
Returns a vector of pointers to all the `RTCStatsMemberInterface` members
of this class. This allows for iteration of members. For a given class,
`Members` always returns the same members in the same order.
```

<a id="sym-1983926"></a>

## webrtc::RTCStats::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 78 · prototype

```
bool webrtc::RTCStats::operator ==(const RTCStats & other) const
```

Комментарий исходника

```
Checks if the two stats objects are of the same type and have the same
member values. Timestamps are not compared. These operators are exposed for
testing.
```

<a id="sym-1983927"></a>

## webrtc::RTCStats::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 79 · prototype

```
bool webrtc::RTCStats::operator !=(const RTCStats & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983928"></a>

## webrtc::RTCStats::ToJson

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 83 · prototype

```
std::string webrtc::RTCStats::ToJson() const
```

Комментарий исходника

```
Creates a JSON readable string representation of the stats
object, listing all of its members (names and values).
```

<a id="sym-1983929"></a>

## webrtc::RTCStats::cast_to

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 88 · function

```
const T & webrtc::RTCStats::cast_to() const
```

Границы Ctags · строки 88–91

```
89 Вызывает RTC_DCHECK_EQ(type(), T::kType)
90 Возвращает static_cast<const T&>(*this)
```

<a id="sym-1983930"></a>

## webrtc::RTCStats::MembersOfThisObjectAndAncestors

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 99 · prototype

```
std::vector<const RTCStatsMemberInterface * > webrtc::RTCStats::MembersOfThisObjectAndAncestors(size_t additional_capacity) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983931"></a>

## webrtc::RTCStatsMemberInterface::~RTCStatsMemberInterface

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 258 · function

```
webrtc::RTCStatsMemberInterface::~RTCStatsMemberInterface()
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-1983932"></a>

## webrtc::RTCStatsMemberInterface::name

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 260 · function

```
const char * webrtc::RTCStatsMemberInterface::name() const
```

AST · строки 260–260

```
260 Возвращает name_
```

<a id="sym-1983933"></a>

## webrtc::RTCStatsMemberInterface::type

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 261 · prototype

```
Type webrtc::RTCStatsMemberInterface::type() const
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983934"></a>

## webrtc::RTCStatsMemberInterface::is_sequence

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 262 · prototype

```
bool webrtc::RTCStatsMemberInterface::is_sequence() const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983935"></a>

## webrtc::RTCStatsMemberInterface::is_string

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 263 · prototype

```
bool webrtc::RTCStatsMemberInterface::is_string() const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983936"></a>

## webrtc::RTCStatsMemberInterface::is_defined

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 264 · prototype

```
bool webrtc::RTCStatsMemberInterface::is_defined() const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983937"></a>

## webrtc::RTCStatsMemberInterface::is_standardized

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 267 · prototype

```
bool webrtc::RTCStatsMemberInterface::is_standardized() const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983938"></a>

## webrtc::RTCStatsMemberInterface::group_ids

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 270 · function

```
std::vector<NonStandardGroupId> webrtc::RTCStatsMemberInterface::group_ids() const
```

AST · строки 270–270

```
270 Возвращает {}
```

<a id="sym-1983939"></a>

## webrtc::RTCStatsMemberInterface::exposure_criteria

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 274 · function

```
StatExposureCriteria webrtc::RTCStatsMemberInterface::exposure_criteria() const
```

AST · строки 274–276

```
275 Возвращает StatExposureCriteria::kAlways
```

<a id="sym-1983940"></a>

## webrtc::RTCStatsMemberInterface::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 279 · function

```
bool webrtc::RTCStatsMemberInterface::operator ==(const RTCStatsMemberInterface & other) const
```

Возвращает результат IsEqual с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–281

```
280 Возвращает IsEqual(other)
```

<a id="sym-1983941"></a>

## webrtc::RTCStatsMemberInterface::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 282 · function

```
bool webrtc::RTCStatsMemberInterface::operator !=(const RTCStatsMemberInterface & other) const
```

AST · строки 282–284

```
283 Возвращает !(*this == other)
```

<a id="sym-1983942"></a>

## webrtc::RTCStatsMemberInterface::ValueToString

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 285 · prototype

```
std::string webrtc::RTCStatsMemberInterface::ValueToString() const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983943"></a>

## webrtc::RTCStatsMemberInterface::ValueToJson

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 291 · prototype

```
std::string webrtc::RTCStatsMemberInterface::ValueToJson() const
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983944"></a>

## webrtc::RTCStatsMemberInterface::cast_to

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 294 · function

```
const T & webrtc::RTCStatsMemberInterface::cast_to() const
```

Границы Ctags · строки 294–297

```
295 Вызывает RTC_DCHECK_EQ(type(), T::StaticType())
296 Возвращает static_cast<const T&>(*this)
```

<a id="sym-1983945"></a>

## webrtc::RTCStatsMemberInterface::RTCStatsMemberInterface

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 300 · function

```
webrtc::RTCStatsMemberInterface::RTCStatsMemberInterface(const char * name)
```

AST · строки 300–300

```
300 Инициализирует — : name_(name)
300 Пустое тело функции.
```

<a id="sym-1983946"></a>

## webrtc::RTCStatsMemberInterface::IsEqual

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 302 · prototype

```
bool webrtc::RTCStatsMemberInterface::IsEqual(const RTCStatsMemberInterface & other) const
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1983947"></a>

## webrtc::RTCStatsMember::RTCStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 313 · function

```
webrtc::RTCStatsMember::RTCStatsMember(const char * name)
```

AST · строки 313–314

```
314 Инициализирует — : RTCStatsMemberInterface(name), value_()
314 Пустое тело функции.
```

<a id="sym-1983948"></a>

## webrtc::RTCStatsMember::RTCStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 315 · function

```
webrtc::RTCStatsMember::RTCStatsMember(const char * name,const T & value)
```

AST · строки 315–316

```
316 Инициализирует — : RTCStatsMemberInterface(name), value_(value)
316 Пустое тело функции.
```

<a id="sym-1983949"></a>

## webrtc::RTCStatsMember::RTCStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 317 · function

```
webrtc::RTCStatsMember::RTCStatsMember(const char * name,T && value)
```

AST · строки 317–318

```
318 Инициализирует — : RTCStatsMemberInterface(name), value_(std::move(value))
318 Пустое тело функции.
```

<a id="sym-1983950"></a>

## webrtc::RTCStatsMember::RTCStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 319 · function

```
webrtc::RTCStatsMember::RTCStatsMember(const RTCStatsMember<T> & other)
```

AST · строки 319–320

```
320 Инициализирует — : RTCStatsMemberInterface(other.name_), value_(other.value_)
320 Пустое тело функции.
```

<a id="sym-1983951"></a>

## webrtc::RTCStatsMember::RTCStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 321 · function

```
webrtc::RTCStatsMember::RTCStatsMember(RTCStatsMember<T> && other)
```

AST · строки 321–322

```
322 Инициализирует — : RTCStatsMemberInterface(other.name_), value_(std::move(other.value_))
322 Пустое тело функции.
```

<a id="sym-1983952"></a>

## webrtc::RTCStatsMember::StaticType

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 324 · prototype

```
Type webrtc::RTCStatsMember::StaticType()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 325](symbols-1984.md#sym-1983953)

<a id="sym-1983953"></a>

## webrtc::RTCStatsMember::type

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 325 · function

```
Type webrtc::RTCStatsMember::type() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–325

```
325 Возвращает StaticType()
```

<a id="sym-1983954"></a>

## webrtc::RTCStatsMember::is_sequence

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 326 · prototype

```
bool webrtc::RTCStatsMember::is_sequence() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983955"></a>

## webrtc::RTCStatsMember::is_string

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 327 · prototype

```
bool webrtc::RTCStatsMember::is_string() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983956"></a>

## webrtc::RTCStatsMember::is_defined

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 328 · function

```
bool webrtc::RTCStatsMember::is_defined() const
```

Возвращает результат value_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–328

```
328 Возвращает value_.has_value()
```

<a id="sym-1983957"></a>

## webrtc::RTCStatsMember::is_standardized

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 329 · function

```
bool webrtc::RTCStatsMember::is_standardized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 329–329

```
329 Возвращает true
```

<a id="sym-1983958"></a>

## webrtc::RTCStatsMember::ValueToString

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 330 · prototype

```
std::string webrtc::RTCStatsMember::ValueToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983959"></a>

## webrtc::RTCStatsMember::ValueToJson

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 331 · prototype

```
std::string webrtc::RTCStatsMember::ValueToJson() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1983960"></a>

## webrtc::RTCStatsMember::ValueOrDefault

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 334 · function

```
T webrtc::RTCStatsMember::ValueOrDefault(U default_value) const
```

Возвращает результат value_.value_or с аргументами default_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–336

```
335 Возвращает value_.value_or(default_value)
```

<a id="sym-1983961"></a>

## webrtc::RTCStatsMember::operator =

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 339 · function

```
T & webrtc::RTCStatsMember::operator =(const T & value)
```

Границы Ctags · строки 339–342

```
340 Записывает в value_ значение value
341 Возвращает value_.value()
```

<a id="sym-1983962"></a>

## webrtc::RTCStatsMember::operator =

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 343 · function

```
T & webrtc::RTCStatsMember::operator =(const T && value)
```

Границы Ctags · строки 343–346

```
344 Записывает в value_ значение std::move(value)
345 Возвращает value_.value()
```

<a id="sym-1983963"></a>

## webrtc::RTCStatsMember::operator *

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 349 · function

```
T & webrtc::RTCStatsMember::operator *()
```

Границы Ctags · строки 349–352

```
350 Вызывает RTC_DCHECK(value_)
351 Возвращает *value_
```

<a id="sym-1983964"></a>

## webrtc::RTCStatsMember::operator *

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 353 · function

```
const T & webrtc::RTCStatsMember::operator *() const
```

Границы Ctags · строки 353–356

```
354 Вызывает RTC_DCHECK(value_)
355 Возвращает *value_
```

<a id="sym-1983965"></a>

## webrtc::RTCStatsMember::operator ->

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 359 · function

```
T * webrtc::RTCStatsMember::operator ->()
```

AST · строки 359–362

```
360 Вызывает RTC_DCHECK(value_)
361 Возвращает &(*value_)
```

<a id="sym-1983966"></a>

## webrtc::RTCStatsMember::operator ->

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 363 · function

```
const T * webrtc::RTCStatsMember::operator ->() const
```

AST · строки 363–366

```
364 Вызывает RTC_DCHECK(value_)
365 Возвращает &(*value_)
```

<a id="sym-1983967"></a>

## webrtc::RTCStatsMember::IsEqual

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 369 · function

```
bool webrtc::RTCStatsMember::IsEqual(const RTCStatsMemberInterface & other) const
```

AST · строки 369–377

```
370 Если (type() != other.type() || is_standardized() != other.is_standardized() || exposure_criteria() != other.exposure_criteria())
373   Возвращает false
374 Объявляет — const RTCStatsMember<T>& other_t = static_cast<const RTCStatsMember<T>&>(other);
376 Возвращает value_ == other_t.value_
```

<a id="sym-1983968"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 404 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(bool)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983969"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 405 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(int32_t)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983970"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 406 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983971"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 407 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(int64_t)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983972"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 408 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983973"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 409 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(double)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983974"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 410 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(std::string)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983975"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 411 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(std::vector<bool>)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983976"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 412 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(std::vector<int32_t>)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983977"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 413 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(std::vector<uint32_t>)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983978"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 414 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(std::vector<int64_t>)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983979"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 415 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(std::vector<uint64_t>)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983980"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 416 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(std::vector<double>)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983981"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 417 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(std::vector<std::string>)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983982"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 418 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(rtc_stats_internal::MapStringUint64)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983983"></a>

## webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 419 · prototype

```
webrtc::WEBRTC_DECLARE_RTCSTATSMEMBER(rtc_stats_internal::MapStringDouble)
```

[Одноимённые определения макроса](macros.md#macro-2033)

<a id="sym-1983984"></a>

## webrtc::RTCRestrictedStatsMember::RTCRestrictedStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 425 · function

```
webrtc::RTCRestrictedStatsMember::RTCRestrictedStatsMember(const char * name)
```

AST · строки 425–426

```
426 Инициализирует — : RTCStatsMember<T>(name)
426 Пустое тело функции.
```

<a id="sym-1983985"></a>

## webrtc::RTCRestrictedStatsMember::RTCRestrictedStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 427 · function

```
webrtc::RTCRestrictedStatsMember::RTCRestrictedStatsMember(const char * name,const T & value)
```

AST · строки 427–428

```
428 Инициализирует — : RTCStatsMember<T>(name, value)
428 Пустое тело функции.
```

<a id="sym-1983986"></a>

## webrtc::RTCRestrictedStatsMember::RTCRestrictedStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 429 · function

```
webrtc::RTCRestrictedStatsMember::RTCRestrictedStatsMember(const char * name,T && value)
```

AST · строки 429–430

```
430 Инициализирует — : RTCStatsMember<T>(name, std::move(value))
430 Пустое тело функции.
```

<a id="sym-1983987"></a>

## webrtc::RTCRestrictedStatsMember::RTCRestrictedStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 431 · function

```
webrtc::RTCRestrictedStatsMember::RTCRestrictedStatsMember(const RTCRestrictedStatsMember<T,E> & other)
```

AST · строки 431–432

```
432 Инициализирует — : RTCStatsMember<T>(other)
432 Пустое тело функции.
```

<a id="sym-1983988"></a>

## webrtc::RTCRestrictedStatsMember::RTCRestrictedStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 433 · function

```
webrtc::RTCRestrictedStatsMember::RTCRestrictedStatsMember(RTCRestrictedStatsMember<T,E> && other)
```

AST · строки 433–434

```
434 Инициализирует — : RTCStatsMember<T>(std::move(other))
434 Пустое тело функции.
```

<a id="sym-1983989"></a>

## webrtc::RTCRestrictedStatsMember::exposure_criteria

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 436 · function

```
StatExposureCriteria webrtc::RTCRestrictedStatsMember::exposure_criteria() const
```

AST · строки 436–436

```
436 Возвращает E
```

<a id="sym-1983990"></a>

## webrtc::RTCRestrictedStatsMember::operator =

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 438 · function

```
T & webrtc::RTCRestrictedStatsMember::operator =(const T & value)
```

Границы Ctags · строки 438–438

```
438 Возвращает RTCStatsMember<T>::operator=(value)
```

<a id="sym-1983991"></a>

## webrtc::RTCRestrictedStatsMember::operator =

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 439 · function

```
T & webrtc::RTCRestrictedStatsMember::operator =(const T && value)
```

Границы Ctags · строки 439–441

```
440 Возвращает RTCStatsMember<T>::operator=(std::move(value))
```

<a id="sym-1983992"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 449 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1983993"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 451 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1983994"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 454 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1983995"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 457 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1983996"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 460 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1983997"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 463 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1983998"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 465 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1983999"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 468 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984000"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 471 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

