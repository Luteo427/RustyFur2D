# Записи 2005001–2006000

[По модулям](README.md) · [Предыдущий том](symbols-2005.md) · [Следующий том](symbols-2007.md)

<a id="sym-2005001"></a>

## cricket::FakeVideoEngine::SetOptions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 527 · prototype

```
bool cricket::FakeVideoEngine::SetOptions(const VideoOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005002"></a>

## cricket::FakeVideoEngine::CreateMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 528 · prototype

```
VideoMediaChannel * cricket::FakeVideoEngine::CreateMediaChannel(webrtc::Call * call,const MediaConfig & config,const VideoOptions & options,const webrtc::CryptoOptions & crypto_options,webrtc::VideoBitrateAllocatorFactory * video_bitrate_allocator_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005003"></a>

## cricket::FakeVideoEngine::GetChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 535 · prototype

```
FakeVideoMediaChannel * cricket::FakeVideoEngine::GetChannel(size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005004"></a>

## cricket::FakeVideoEngine::UnregisterChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 536 · prototype

```
void cricket::FakeVideoEngine::UnregisterChannel(VideoMediaChannel * channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005005"></a>

## cricket::FakeVideoEngine::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 537 · function

```
std::vector<VideoCodec> cricket::FakeVideoEngine::send_codecs() const
```

Возвращает результат send_codecs с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–539

```
538 Возвращает send_codecs(true)
```

<a id="sym-2005006"></a>

## cricket::FakeVideoEngine::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 540 · function

```
std::vector<VideoCodec> cricket::FakeVideoEngine::recv_codecs() const
```

Возвращает результат recv_codecs с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–542

```
541 Возвращает recv_codecs(true)
```

<a id="sym-2005007"></a>

## cricket::FakeVideoEngine::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 543 · prototype

```
std::vector<VideoCodec> cricket::FakeVideoEngine::send_codecs(bool include_rtx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005008"></a>

## cricket::FakeVideoEngine::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 544 · prototype

```
std::vector<VideoCodec> cricket::FakeVideoEngine::recv_codecs(bool include_rtx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005009"></a>

## cricket::FakeVideoEngine::SetSendCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 545 · prototype

```
void cricket::FakeVideoEngine::SetSendCodecs(const std::vector<VideoCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005010"></a>

## cricket::FakeVideoEngine::SetRecvCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 546 · prototype

```
void cricket::FakeVideoEngine::SetRecvCodecs(const std::vector<VideoCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005011"></a>

## cricket::FakeVideoEngine::SetCapture

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 547 · prototype

```
bool cricket::FakeVideoEngine::SetCapture(bool capture)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005012"></a>

## cricket::FakeVideoEngine::GetRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 548 · prototype

```
std::vector<webrtc::RtpHeaderExtensionCapability> cricket::FakeVideoEngine::GetRtpHeaderExtensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005013"></a>

## cricket::FakeVideoEngine::SetRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 550 · prototype

```
void cricket::FakeVideoEngine::SetRtpHeaderExtensions(std::vector<webrtc::RtpHeaderExtensionCapability> header_extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005014"></a>

## cricket::FakeMediaEngine::FakeMediaEngine

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 567 · prototype

```
cricket::FakeMediaEngine::FakeMediaEngine()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005015"></a>

## cricket::FakeMediaEngine::SetAudioCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 571 · prototype

```
void cricket::FakeMediaEngine::SetAudioCodecs(const std::vector<AudioCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005016"></a>

## cricket::FakeMediaEngine::SetAudioRecvCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 572 · prototype

```
void cricket::FakeMediaEngine::SetAudioRecvCodecs(const std::vector<AudioCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005017"></a>

## cricket::FakeMediaEngine::SetAudioSendCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 573 · prototype

```
void cricket::FakeMediaEngine::SetAudioSendCodecs(const std::vector<AudioCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005018"></a>

## cricket::FakeMediaEngine::SetVideoCodecs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 574 · prototype

```
void cricket::FakeMediaEngine::SetVideoCodecs(const std::vector<VideoCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005019"></a>

## cricket::FakeMediaEngine::GetVoiceChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 576 · prototype

```
FakeVoiceMediaChannel * cricket::FakeMediaEngine::GetVoiceChannel(size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005020"></a>

## cricket::FakeMediaEngine::GetVideoChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 577 · prototype

```
FakeVideoMediaChannel * cricket::FakeMediaEngine::GetVideoChannel(size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005021"></a>

## cricket::FakeMediaEngine::set_fail_create_channel

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_media_engine.h, строка 579 · prototype

```
void cricket::FakeMediaEngine::set_fail_create_channel(bool fail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005022"></a>

## cricket::FakeNetworkInterface::FakeNetworkInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 36 · function

```
cricket::FakeNetworkInterface::FakeNetworkInterface()
```

AST · строки 36–42

```
37 Инициализирует — : thread_(rtc::Thread::Current()), dest_(NULL), conf_(false), sendbuf_size_(-1), recvbuf_size_(-1), dscp_(rtc::DSCP_NO_CHANGE)
42 Пустое тело функции.
```

<a id="sym-2005023"></a>

## cricket::FakeNetworkInterface::SetDestination

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 44 · function

```
void cricket::FakeNetworkInterface::SetDestination(MediaChannel * dest)
```

Выполняет присваивание dest_ из dest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в dest_ значение dest
```

<a id="sym-2005024"></a>

## cricket::FakeNetworkInterface::SetConferenceMode

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 49 · function

```
void cricket::FakeNetworkInterface::SetConferenceMode(bool conf,const std::vector<uint32_t> & ssrcs)
```

Границы Ctags · строки 49–54

```
51 Объявляет — webrtc::MutexLock lock(&mutex_);
52 Записывает в conf_ значение conf
53 Записывает в conf_sent_ssrcs_ значение ssrcs
```

<a id="sym-2005025"></a>

## cricket::FakeNetworkInterface::NumRtpBytes

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 56 · function

```
int cricket::FakeNetworkInterface::NumRtpBytes()
```

Границы Ctags · строки 56–63

```
57 Объявляет — webrtc::MutexLock lock(&mutex_);
58 Объявляет — int bytes = 0;
59 Цикл — for (size_t i = 0; i < rtp_packets_.size(); ++i)
60   Обновляет bytes операцией += с static_cast<int>(rtp_packets_[i].size())
62 Возвращает bytes
```

<a id="sym-2005026"></a>

## cricket::FakeNetworkInterface::NumRtpBytes

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 65 · function

```
int cricket::FakeNetworkInterface::NumRtpBytes(uint32_t ssrc)
```

Границы Ctags · строки 65–70

```
66 Объявляет — webrtc::MutexLock lock(&mutex_);
67 Объявляет — int bytes = 0;
68 Вызывает GetNumRtpBytesAndPackets(ssrc, &bytes, NULL)
69 Возвращает bytes
```

<a id="sym-2005027"></a>

## cricket::FakeNetworkInterface::NumRtpPackets

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 72 · function

```
int cricket::FakeNetworkInterface::NumRtpPackets()
```

Границы Ctags · строки 72–75

```
73 Объявляет — webrtc::MutexLock lock(&mutex_);
74 Возвращает static_cast<int>(rtp_packets_.size())
```

<a id="sym-2005028"></a>

## cricket::FakeNetworkInterface::NumRtpPackets

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 77 · function

```
int cricket::FakeNetworkInterface::NumRtpPackets(uint32_t ssrc)
```

Границы Ctags · строки 77–82

```
78 Объявляет — webrtc::MutexLock lock(&mutex_);
79 Объявляет — int packets = 0;
80 Вызывает GetNumRtpBytesAndPackets(ssrc, NULL, &packets)
81 Возвращает packets
```

<a id="sym-2005029"></a>

## cricket::FakeNetworkInterface::NumSentSsrcs

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 84 · function

```
int cricket::FakeNetworkInterface::NumSentSsrcs()
```

Границы Ctags · строки 84–87

```
85 Объявляет — webrtc::MutexLock lock(&mutex_);
86 Возвращает static_cast<int>(sent_ssrcs_.size())
```

<a id="sym-2005030"></a>

## cricket::FakeNetworkInterface::GetRtpPacket

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 89 · function

```
rtc::CopyOnWriteBuffer cricket::FakeNetworkInterface::GetRtpPacket(int index)
```

Границы Ctags · строки 89–95

```
90 Объявляет — webrtc::MutexLock lock(&mutex_);
91 Если (index >= static_cast<int>(rtp_packets_.size()))
92   Возвращает {}
94 Возвращает rtp_packets_[index]
```

<a id="sym-2005031"></a>

## cricket::FakeNetworkInterface::NumRtcpPackets

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 97 · function

```
int cricket::FakeNetworkInterface::NumRtcpPackets()
```

Границы Ctags · строки 97–100

```
98 Объявляет — webrtc::MutexLock lock(&mutex_);
99 Возвращает static_cast<int>(rtcp_packets_.size())
```

<a id="sym-2005032"></a>

## cricket::FakeNetworkInterface::GetRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 103 · function

```
const rtc::CopyOnWriteBuffer * cricket::FakeNetworkInterface::GetRtcpPacket(int index)
```

Границы Ctags · строки 103–110

```
105 Объявляет — webrtc::MutexLock lock(&mutex_);
106 Если (index >= static_cast<int>(rtcp_packets_.size()))
107   Возвращает NULL
109 Возвращает new rtc::CopyOnWriteBuffer(rtcp_packets_[index])
```

<a id="sym-2005033"></a>

## cricket::FakeNetworkInterface::sendbuf_size

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 112 · function

```
int cricket::FakeNetworkInterface::sendbuf_size() const
```

AST · строки 112–112

```
112 Возвращает sendbuf_size_
```

<a id="sym-2005034"></a>

## cricket::FakeNetworkInterface::recvbuf_size

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 113 · function

```
int cricket::FakeNetworkInterface::recvbuf_size() const
```

AST · строки 113–113

```
113 Возвращает recvbuf_size_
```

<a id="sym-2005035"></a>

## cricket::FakeNetworkInterface::dscp

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 114 · function

```
rtc::DiffServCodePoint cricket::FakeNetworkInterface::dscp() const
```

AST · строки 114–114

```
114 Возвращает dscp_
```

<a id="sym-2005036"></a>

## cricket::FakeNetworkInterface::options

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 115 · function

```
rtc::PacketOptions cricket::FakeNetworkInterface::options() const
```

AST · строки 115–115

```
115 Возвращает options_
```

<a id="sym-2005037"></a>

## cricket::FakeNetworkInterface::SendPacket

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 118 · function

```
bool cricket::FakeNetworkInterface::SendPacket(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options)
```

Границы Ctags · строки 118–139

```
121 Если (!webrtc::IsRtpPacket(*packet))
122   Возвращает false
125 Объявляет — webrtc::MutexLock lock(&mutex_);
126 Операция — sent_ssrcs_[webrtc::ParseRtpSsrc(*packet)]++
127 Записывает в options_ значение options
129 Вызывает rtp_packets_.push_back(*packet)
130 Если (conf_)
131   Цикл — for (size_t i = 0; i < conf_sent_ssrcs_.size(); ++i)
132     Вызывает SetRtpSsrc(conf_sent_ssrcs_[i], *packet)
133     Вызывает PostPacket(*packet)
135 Иначе
136   Вызывает PostPacket(*packet)
138 Возвращает true
```

<a id="sym-2005038"></a>

## cricket::FakeNetworkInterface::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 141 · function

```
bool cricket::FakeNetworkInterface::SendRtcp(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options)
```

Границы Ctags · строки 141–153

```
144 Объявляет — webrtc::MutexLock lock(&mutex_);
145 Вызывает rtcp_packets_.push_back(*packet)
146 Записывает в options_ значение options
147 Если (!conf_)
149   Операция — RTC_LOG(LS_VERBOSE) << "Dropping RTCP packet, they are not handled by " "MediaChannel anymore."
152 Возвращает true
```

<a id="sym-2005039"></a>

## cricket::FakeNetworkInterface::SetOption

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 155 · function

```
int cricket::FakeNetworkInterface::SetOption(SocketType type,rtc::Socket::Option opt,int option)
```

AST · строки 155–164

```
156 Если (opt == rtc::Socket::OPT_SNDBUF)
157   Записывает в sendbuf_size_ значение option
158 Иначе
158   Если (opt == rtc::Socket::OPT_RCVBUF)
159     Записывает в recvbuf_size_ значение option
160   Иначе
160     Если (opt == rtc::Socket::OPT_DSCP)
161       Записывает в dscp_ значение static_cast<rtc::DiffServCodePoint>(option)
163 Возвращает 0
```

<a id="sym-2005040"></a>

## cricket::FakeNetworkInterface::PostPacket

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 166 · function

```
void cricket::FakeNetworkInterface::PostPacket(rtc::CopyOnWriteBuffer packet)
```

AST · строки 166–173

```
167 Вызывает thread_->PostTask( SafeTask(safety_.flag(), [this, packet = std::move(packet)]() mutable { if (dest_) { dest_->OnPacketReceived(std::move(packet), rtc::TimeMicros()); } }))
```

<a id="sym-2005041"></a>

## cricket::FakeNetworkInterface::PostPacket::__anon4208d0240102

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 168 · function

```
cricket::FakeNetworkInterface::PostPacket::__anon4208d0240102()
```

Лямбда AST · строки 168–172

```
168 Захват лямбды — [this, packet = std::move(packet)]
169 Если (dest_)
170   Вызывает dest_->OnPacketReceived(std::move(packet), rtc::TimeMicros())
```

<a id="sym-2005042"></a>

## cricket::FakeNetworkInterface::SetRtpSsrc

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 176 · function

```
void cricket::FakeNetworkInterface::SetRtpSsrc(uint32_t ssrc,rtc::CopyOnWriteBuffer & buffer)
```

AST · строки 176–179

```
177 Вызывает RTC_CHECK_GE(buffer.size(), 12)
178 Вызывает rtc::SetBE32(buffer.MutableData() + 8, ssrc)
```

<a id="sym-2005043"></a>

## cricket::FakeNetworkInterface::GetNumRtpBytesAndPackets

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_network_interface.h, строка 181 · function

```
void cricket::FakeNetworkInterface::GetNumRtpBytesAndPackets(uint32_t ssrc,int * bytes,int * packets)
```

AST · строки 181–198

```
182 Если (bytes)
183   Записывает в *bytes значение 0
185 Если (packets)
186   Записывает в *packets значение 0
188 Цикл — for (size_t i = 0; i < rtp_packets_.size(); ++i)
189   Если (ssrc == webrtc::ParseRtpSsrc(rtp_packets_[i]))
190     Если (bytes)
191       Обновляет *bytes операцией += с static_cast<int>(rtp_packets_[i].size())
193     Если (packets)
194       Операция — ++(*packets)
```

<a id="sym-2005044"></a>

## CompareHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_rtp.h, строка 294 · prototype

```
void CompareHeaderExtensions(const char * packet1,size_t packet1_size,const char * packet2,size_t packet2_size,const std::vector<int> & encrypted_headers,bool expect_equal)
```

Комментарий исходника

```
This expects both packets to be based on kPcmuFrameWithExtensions.
Header extensions with an id in "encrypted_headers" are expected to be
different in the packets unless "expect_equal" is set to "true".
```

<a id="sym-2005045"></a>

## cricket::FakeVideoRenderer::FakeVideoRenderer

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_video_renderer.h, строка 28 · prototype

```
cricket::FakeVideoRenderer::FakeVideoRenderer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005046"></a>

## cricket::FakeVideoRenderer::OnFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_video_renderer.h, строка 30 · prototype

```
void cricket::FakeVideoRenderer::OnFrame(const webrtc::VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005047"></a>

## cricket::FakeVideoRenderer::width

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_video_renderer.h, строка 32 · function

```
int cricket::FakeVideoRenderer::width() const
```

AST · строки 32–35

```
33 Объявляет — webrtc::MutexLock lock(&mutex_);
34 Возвращает width_
```

<a id="sym-2005048"></a>

## cricket::FakeVideoRenderer::height

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_video_renderer.h, строка 36 · function

```
int cricket::FakeVideoRenderer::height() const
```

AST · строки 36–39

```
37 Объявляет — webrtc::MutexLock lock(&mutex_);
38 Возвращает height_
```

<a id="sym-2005049"></a>

## cricket::FakeVideoRenderer::rotation

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_video_renderer.h, строка 41 · function

```
webrtc::VideoRotation cricket::FakeVideoRenderer::rotation() const
```

AST · строки 41–44

```
42 Объявляет — webrtc::MutexLock lock(&mutex_);
43 Возвращает rotation_
```

<a id="sym-2005050"></a>

## cricket::FakeVideoRenderer::timestamp_us

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_video_renderer.h, строка 46 · function

```
int64_t cricket::FakeVideoRenderer::timestamp_us() const
```

AST · строки 46–49

```
47 Объявляет — webrtc::MutexLock lock(&mutex_);
48 Возвращает timestamp_us_
```

<a id="sym-2005051"></a>

## cricket::FakeVideoRenderer::num_rendered_frames

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_video_renderer.h, строка 51 · function

```
int cricket::FakeVideoRenderer::num_rendered_frames() const
```

AST · строки 51–54

```
52 Объявляет — webrtc::MutexLock lock(&mutex_);
53 Возвращает num_rendered_frames_
```

<a id="sym-2005052"></a>

## cricket::FakeVideoRenderer::black_frame

Source/ThirdParty/WebRTC/5414/Include/media/base/fake_video_renderer.h, строка 56 · function

```
bool cricket::FakeVideoRenderer::black_frame() const
```

AST · строки 56–59

```
57 Объявляет — webrtc::MutexLock lock(&mutex_);
58 Возвращает black_frame_
```

<a id="sym-2005053"></a>

## cricket::ToStringIfSet

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 76 · function

```
std::string cricket::ToStringIfSet(const char * key,const absl::optional<T> & val)
```

AST · строки 76–86

```
78 Объявляет — std::string str;
79 Если (val)
80   Записывает в str значение key
81   Обновляет str операцией += с ": "
82   Обновляет str операцией += с val ? rtc::ToString(*val) : ""
83   Обновляет str операцией += с ", "
85 Возвращает str
```

<a id="sym-2005054"></a>

## cricket::VectorToString

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 89 · function

```
std::string cricket::VectorToString(const std::vector<T> & vals)
```

AST · строки 89–100

```
90 Объявляет — rtc::StringBuilder ost;
91 Операция — ost << "["
92 Цикл — for (size_t i = 0; i < vals.size(); ++i)
93   Если (i > 0)
94     Операция — ost << ", "
96   Операция — ost << vals[i].ToString()
98 Операция — ost << "]"
99 Возвращает ost.Release()
```

<a id="sym-2005055"></a>

## cricket::VideoOptions::VideoOptions

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 107 · prototype

```
cricket::VideoOptions::VideoOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005056"></a>

## cricket::VideoOptions::~VideoOptions

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 108 · prototype

```
cricket::VideoOptions::~VideoOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005057"></a>

## cricket::VideoOptions::SetAll

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 110 · function

```
void cricket::VideoOptions::SetAll(const VideoOptions & change)
```

AST · строки 110–114

```
111 Вызывает SetFrom(&video_noise_reduction, change.video_noise_reduction)
112 Вызывает SetFrom(&screencast_min_bitrate_kbps, change.screencast_min_bitrate_kbps)
113 Вызывает SetFrom(&is_screencast, change.is_screencast)
```

<a id="sym-2005058"></a>

## cricket::VideoOptions::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 116 · function

```
bool cricket::VideoOptions::operator ==(const VideoOptions & o) const
```

AST · строки 116–120

```
117 Возвращает video_noise_reduction == o.video_noise_reduction && screencast_min_bitrate_kbps == o.screencast_min_bitrate_kbps && is_screencast == o.is_screencast
```

<a id="sym-2005059"></a>

## cricket::VideoOptions::operator !=

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 121 · function

```
bool cricket::VideoOptions::operator !=(const VideoOptions & o) const
```

AST · строки 121–121

```
121 Возвращает !(*this == o)
```

<a id="sym-2005060"></a>

## cricket::VideoOptions::ToString

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 123 · function

```
std::string cricket::VideoOptions::ToString() const
```

AST · строки 123–132

```
124 Объявляет — rtc::StringBuilder ost;
125 Операция — ost << "VideoOptions {"
126 Операция — ost << ToStringIfSet("noise reduction", video_noise_reduction)
127 Операция — ost << ToStringIfSet("screencast min bitrate kbps", screencast_min_bitrate_kbps)
129 Операция — ost << ToStringIfSet("is_screencast ", is_screencast)
130 Операция — ost << "}"
131 Возвращает ost.Release()
```

<a id="sym-2005061"></a>

## cricket::VideoOptions::SetFrom

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 153 · function

```
void cricket::VideoOptions::SetFrom(absl::optional<T> * s,const absl::optional<T> & o)
```

AST · строки 153–157

```
154 Если (o)
155   Записывает в *s значение o
```

<a id="sym-2005062"></a>

## cricket::MediaChannel::NetworkInterface::SendPacket

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 165 · prototype

```
bool cricket::MediaChannel::NetworkInterface::SendPacket(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005063"></a>

## cricket::MediaChannel::NetworkInterface::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 167 · prototype

```
bool cricket::MediaChannel::NetworkInterface::SendRtcp(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005064"></a>

## cricket::MediaChannel::NetworkInterface::SetOption

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 169 · prototype

```
int cricket::MediaChannel::NetworkInterface::SetOption(SocketType type,rtc::Socket::Option opt,int option)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005065"></a>

## cricket::MediaChannel::NetworkInterface::~NetworkInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 172 · function

```
cricket::MediaChannel::NetworkInterface::~NetworkInterface()
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-2005066"></a>

## cricket::MediaChannel::MediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 175 · prototype

```
cricket::MediaChannel::MediaChannel(webrtc::TaskQueueBase * network_thread,bool enable_dscp=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005067"></a>

## cricket::MediaChannel::~MediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 177 · prototype

```
cricket::MediaChannel::~MediaChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005068"></a>

## cricket::MediaChannel::media_type

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 179 · prototype

```
cricket::MediaType cricket::MediaChannel::media_type() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005069"></a>

## cricket::MediaChannel::SetInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 182 · prototype

```
void cricket::MediaChannel::SetInterface(NetworkInterface * iface)
```

Комментарий исходника

```
Sets the abstract interface class for sending RTP/RTCP data.
```

<a id="sym-2005070"></a>

## cricket::MediaChannel::OnPacketReceived

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 184 · prototype

```
void cricket::MediaChannel::OnPacketReceived(rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005071"></a>

## cricket::MediaChannel::OnPacketSent

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 188 · prototype

```
void cricket::MediaChannel::OnPacketSent(const rtc::SentPacket & sent_packet)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005072"></a>

## cricket::MediaChannel::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 190 · prototype

```
void cricket::MediaChannel::OnReadyToSend(bool ready)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005073"></a>

## cricket::MediaChannel::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 192 · prototype

```
void cricket::MediaChannel::OnNetworkRouteChanged(absl::string_view transport_name,const rtc::NetworkRoute & network_route)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005074"></a>

## cricket::MediaChannel::AddSendStream

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 197 · prototype

```
bool cricket::MediaChannel::AddSendStream(const StreamParams & sp)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005075"></a>

## cricket::MediaChannel::RemoveSendStream

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 202 · prototype

```
bool cricket::MediaChannel::RemoveSendStream(uint32_t ssrc)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005076"></a>

## cricket::MediaChannel::AddRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 206 · prototype

```
bool cricket::MediaChannel::AddRecvStream(const StreamParams & sp)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005077"></a>

## cricket::MediaChannel::RemoveRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 210 · prototype

```
bool cricket::MediaChannel::RemoveRecvStream(uint32_t ssrc)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005078"></a>

## cricket::MediaChannel::ResetUnsignaledRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 213 · prototype

```
void cricket::MediaChannel::ResetUnsignaledRecvStream()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005079"></a>

## cricket::MediaChannel::OnDemuxerCriteriaUpdatePending

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 226 · prototype

```
void cricket::MediaChannel::OnDemuxerCriteriaUpdatePending()
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005080"></a>

## cricket::MediaChannel::OnDemuxerCriteriaUpdateComplete

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 227 · prototype

```
void cricket::MediaChannel::OnDemuxerCriteriaUpdateComplete()
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005081"></a>

## cricket::MediaChannel::GetRtpSendTimeExtnId

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 229 · prototype

```
int cricket::MediaChannel::GetRtpSendTimeExtnId() const
```

Комментарий исходника

```
Returns the absoulte sendtime extension id value from media channel.
```

<a id="sym-2005082"></a>

## cricket::MediaChannel::SetFrameEncryptor

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 234 · prototype

```
void cricket::MediaChannel::SetFrameEncryptor(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameEncryptorInterface> frame_encryptor)
```

Комментарий исходника

```
Set the frame encryptor to use on all outgoing frames. This is optional.
This pointers lifetime is managed by the set of RtpSender it is attached
to.
TODO(benwright) make pure virtual once internal supports it.
```

<a id="sym-2005083"></a>

## cricket::MediaChannel::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 241 · prototype

```
void cricket::MediaChannel::SetFrameDecryptor(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameDecryptorInterface> frame_decryptor)
```

Комментарий исходника

```
Set the frame decryptor to use on all incoming frames. This is optional.
This pointers lifetimes is managed by the set of RtpReceivers it is
attached to.
TODO(benwright) make pure virtual once internal supports it.
```

<a id="sym-2005084"></a>

## cricket::MediaChannel::SetVideoCodecSwitchingEnabled

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 246 · prototype

```
void cricket::MediaChannel::SetVideoCodecSwitchingEnabled(bool enabled)
```

Комментарий исходника

```
Enable network condition based codec switching.
```

<a id="sym-2005085"></a>

## cricket::MediaChannel::SetEncoderSelector

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 250 · function

```
void cricket::MediaChannel::SetEncoderSelector(uint32_t ssrc,webrtc::VideoEncoderFactory::EncoderSelectorInterface * encoder_selector)
```

AST · строки 250–253

```
252 Пустое тело функции.
```

<a id="sym-2005086"></a>

## cricket::MediaChannel::SendPacket

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 256 · prototype

```
bool cricket::MediaChannel::SendPacket(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options)
```

Комментарий исходника

```
Base method to send packet using NetworkInterface.
```

<a id="sym-2005087"></a>

## cricket::MediaChannel::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 259 · prototype

```
bool cricket::MediaChannel::SendRtcp(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005088"></a>

## cricket::MediaChannel::SetOption

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 262 · prototype

```
int cricket::MediaChannel::SetOption(NetworkInterface::SocketType type,rtc::Socket::Option opt,int option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005089"></a>

## cricket::MediaChannel::SetExtmapAllowMixed

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 270 · prototype

```
void cricket::MediaChannel::SetExtmapAllowMixed(bool extmap_allow_mixed)
```

Комментарий исходника

```
Corresponds to the SDP attribute extmap-allow-mixed, see RFC8285.
Set to true if it's allowed to mix one- and two-byte RTP header extensions
in the same stream. The setter and getter must only be called from
worker_thread.
```

<a id="sym-2005090"></a>

## cricket::MediaChannel::ExtmapAllowMixed

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 271 · prototype

```
bool cricket::MediaChannel::ExtmapAllowMixed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005091"></a>

## cricket::MediaChannel::HasNetworkInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 275 · prototype

```
bool cricket::MediaChannel::HasNetworkInterface() const
```

Комментарий исходника

```
Returns `true` if a non-null NetworkInterface pointer is held.
Must be called on the network thread.
```

<a id="sym-2005092"></a>

## cricket::MediaChannel::GetRtpSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 277 · prototype

```
webrtc::RtpParameters cricket::MediaChannel::GetRtpSendParameters(uint32_t ssrc) const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005093"></a>

## cricket::MediaChannel::SetRtpSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 278 · prototype

```
webrtc::RTCError cricket::MediaChannel::SetRtpSendParameters(uint32_t ssrc,const webrtc::RtpParameters & parameters)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005094"></a>

## cricket::MediaChannel::SetEncoderToPacketizerFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 282 · prototype

```
void cricket::MediaChannel::SetEncoderToPacketizerFrameTransformer(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005095"></a>

## cricket::MediaChannel::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 285 · prototype

```
void cricket::MediaChannel::SetDepacketizerToDecoderFrameTransformer(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005096"></a>

## cricket::MediaChannel::SetOptionLocked

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 290 · prototype

```
int cricket::MediaChannel::SetOptionLocked(NetworkInterface::SocketType type,rtc::Socket::Option opt,int option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005097"></a>

## cricket::MediaChannel::DscpEnabled

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 294 · prototype

```
bool cricket::MediaChannel::DscpEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005098"></a>

## cricket::MediaChannel::PreferredDscp

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 298 · prototype

```
rtc::DiffServCodePoint cricket::MediaChannel::PreferredDscp() const
```

Комментарий исходника

```
This is the DSCP value used for both RTP and RTCP channels if DSCP is
enabled. It can be changed at any time via `SetPreferredDscp`.
```

<a id="sym-2005099"></a>

## cricket::MediaChannel::SetPreferredDscp

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 299 · prototype

```
void cricket::MediaChannel::SetPreferredDscp(rtc::DiffServCodePoint new_dscp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005100"></a>

## cricket::MediaChannel::network_safety

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 301 · prototype

```
rtc::scoped_refptr<webrtc::PendingTaskSafetyFlag> cricket::MediaChannel::network_safety()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005101"></a>

## cricket::MediaChannel::SendRtp

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 305 · prototype

```
void cricket::MediaChannel::SendRtp(const uint8_t * data,size_t len,const webrtc::PacketOptions & options)
```

Комментарий исходника

```
Utility implementation for derived classes (video/voice) that applies
the packet options and passes the data onwards to `SendPacket`.
```

<a id="sym-2005102"></a>

## cricket::MediaChannel::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 309 · prototype

```
void cricket::MediaChannel::SendRtcp(const uint8_t * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005103"></a>

## cricket::MediaChannel::UpdateDscp

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 314 · prototype

```
void cricket::MediaChannel::UpdateDscp()
```

Комментарий исходника

```
Apply the preferred DSCP setting to the underlying network interface RTP
and RTCP channels. If DSCP is disabled, then apply the default DSCP value.
```

<a id="sym-2005104"></a>

## cricket::MediaChannel::DoSendPacket

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 316 · prototype

```
bool cricket::MediaChannel::DoSendPacket(rtc::CopyOnWriteBuffer * packet,bool rtcp,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005105"></a>

## cricket::MediaChannel::RTC_PT_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 322 · prototype

```
const rtc::scoped_refptr<webrtc::PendingTaskSafetyFlag> network_safety_ cricket::MediaChannel::RTC_PT_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1754)

<a id="sym-2005106"></a>

## cricket::MediaChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 324 · prototype

```
NetworkInterface * network_interface_ cricket::MediaChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005107"></a>

## cricket::MediaChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 326 · prototype

```
rtc::DiffServCodePoint preferred_dscp_ cricket::MediaChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005108"></a>

## cricket::MediaSenderInfo::MediaSenderInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 349 · prototype

```
cricket::MediaSenderInfo::MediaSenderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005109"></a>

## cricket::MediaSenderInfo::~MediaSenderInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 350 · prototype

```
cricket::MediaSenderInfo::~MediaSenderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005110"></a>

## cricket::MediaSenderInfo::add_ssrc

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 351 · function

```
void cricket::MediaSenderInfo::add_ssrc(const SsrcSenderInfo & stat)
```

Передаёт управление local_stats.push_back с аргументами stat. Сам вызов записан как отдельная инструкция.

AST · строки 351–351

```
351 Вызывает local_stats.push_back(stat)
```

<a id="sym-2005111"></a>

## cricket::MediaSenderInfo::add_ssrc

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 354 · function

```
void cricket::MediaSenderInfo::add_ssrc(uint32_t ssrc)
```

AST · строки 354–358

```
355 Объявляет — SsrcSenderInfo stat;
356 Записывает в stat.ssrc значение ssrc
357 Вызывает add_ssrc(stat)
```

<a id="sym-2005112"></a>

## cricket::MediaSenderInfo::ssrcs

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 360 · function

```
std::vector<uint32_t> cricket::MediaSenderInfo::ssrcs() const
```

AST · строки 360–367

```
361 Объявляет — std::vector<uint32_t> retval;
362 Цикл — for (std::vector<SsrcSenderInfo>::const_iterator it = local_stats.begin(); it != local_stats.end(); ++it)
364   Вызывает retval.push_back(it->ssrc)
366 Возвращает retval
```

<a id="sym-2005113"></a>

## cricket::MediaSenderInfo::connected

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 369 · function

```
bool cricket::MediaSenderInfo::connected() const
```

AST · строки 369–369

```
369 Возвращает local_stats.size() > 0
```

<a id="sym-2005114"></a>

## cricket::MediaSenderInfo::ssrc

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 375 · function

```
uint32_t cricket::MediaSenderInfo::ssrc() const
```

AST · строки 375–381

```
376 Если (connected())
377   Возвращает local_stats[0].ssrc
378 Иначе
379   Возвращает 0
```

<a id="sym-2005115"></a>

## cricket::MediaReceiverInfo::MediaReceiverInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 413 · prototype

```
cricket::MediaReceiverInfo::MediaReceiverInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005116"></a>

## cricket::MediaReceiverInfo::~MediaReceiverInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 414 · prototype

```
cricket::MediaReceiverInfo::~MediaReceiverInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005117"></a>

## cricket::MediaReceiverInfo::add_ssrc

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 415 · function

```
void cricket::MediaReceiverInfo::add_ssrc(const SsrcReceiverInfo & stat)
```

Передаёт управление local_stats.push_back с аргументами stat. Сам вызов записан как отдельная инструкция.

AST · строки 415–415

```
415 Вызывает local_stats.push_back(stat)
```

<a id="sym-2005118"></a>

## cricket::MediaReceiverInfo::add_ssrc

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 418 · function

```
void cricket::MediaReceiverInfo::add_ssrc(uint32_t ssrc)
```

AST · строки 418–422

```
419 Объявляет — SsrcReceiverInfo stat;
420 Записывает в stat.ssrc значение ssrc
421 Вызывает add_ssrc(stat)
```

<a id="sym-2005119"></a>

## cricket::MediaReceiverInfo::ssrcs

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 423 · function

```
std::vector<uint32_t> cricket::MediaReceiverInfo::ssrcs() const
```

AST · строки 423–430

```
424 Объявляет — std::vector<uint32_t> retval;
425 Цикл — for (std::vector<SsrcReceiverInfo>::const_iterator it = local_stats.begin(); it != local_stats.end(); ++it)
427   Вызывает retval.push_back(it->ssrc)
429 Возвращает retval
```

<a id="sym-2005120"></a>

## cricket::MediaReceiverInfo::connected

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 432 · function

```
bool cricket::MediaReceiverInfo::connected() const
```

AST · строки 432–432

```
432 Возвращает local_stats.size() > 0
```

<a id="sym-2005121"></a>

## cricket::MediaReceiverInfo::ssrc

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 438 · function

```
uint32_t cricket::MediaReceiverInfo::ssrc() const
```

AST · строки 438–444

```
439 Если (connected())
440   Возвращает local_stats[0].ssrc
441 Иначе
442   Возвращает 0
```

<a id="sym-2005122"></a>

## cricket::VoiceSenderInfo::VoiceSenderInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 482 · prototype

```
cricket::VoiceSenderInfo::VoiceSenderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005123"></a>

## cricket::VoiceSenderInfo::~VoiceSenderInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 483 · prototype

```
cricket::VoiceSenderInfo::~VoiceSenderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005124"></a>

## cricket::VoiceReceiverInfo::VoiceReceiverInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 496 · prototype

```
cricket::VoiceReceiverInfo::VoiceReceiverInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005125"></a>

## cricket::VoiceReceiverInfo::~VoiceReceiverInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 497 · prototype

```
cricket::VoiceReceiverInfo::~VoiceReceiverInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005126"></a>

## cricket::VideoSenderInfo::VideoSenderInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 569 · prototype

```
cricket::VideoSenderInfo::VideoSenderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005127"></a>

## cricket::VideoSenderInfo::~VideoSenderInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 570 · prototype

```
cricket::VideoSenderInfo::~VideoSenderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005128"></a>

## cricket::VideoReceiverInfo::VideoReceiverInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 613 · prototype

```
cricket::VideoReceiverInfo::VideoReceiverInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005129"></a>

## cricket::VideoReceiverInfo::~VideoReceiverInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 614 · prototype

```
cricket::VideoReceiverInfo::~VideoReceiverInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005130"></a>

## cricket::VoiceMediaInfo::VoiceMediaInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 700 · prototype

```
cricket::VoiceMediaInfo::VoiceMediaInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005131"></a>

## cricket::VoiceMediaInfo::~VoiceMediaInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 701 · prototype

```
cricket::VoiceMediaInfo::~VoiceMediaInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005132"></a>

## cricket::VoiceMediaInfo::Clear

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 702 · function

```
void cricket::VoiceMediaInfo::Clear()
```

AST · строки 702–707

```
703 Вызывает senders.clear()
704 Вызывает receivers.clear()
705 Вызывает send_codecs.clear()
706 Вызывает receive_codecs.clear()
```

<a id="sym-2005133"></a>

## cricket::VideoMediaInfo::VideoMediaInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 716 · prototype

```
cricket::VideoMediaInfo::VideoMediaInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005134"></a>

## cricket::VideoMediaInfo::~VideoMediaInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 717 · prototype

```
cricket::VideoMediaInfo::~VideoMediaInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005135"></a>

## cricket::VideoMediaInfo::Clear

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 718 · function

```
void cricket::VideoMediaInfo::Clear()
```

AST · строки 718–724

```
719 Вызывает senders.clear()
720 Вызывает aggregated_senders.clear()
721 Вызывает receivers.clear()
722 Вызывает send_codecs.clear()
723 Вызывает receive_codecs.clear()
```

<a id="sym-2005136"></a>

## cricket::RtpParameters::~RtpParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 746 · prototype

```
cricket::RtpParameters::~RtpParameters()
```

Явное объявление · строки 746–746

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005137"></a>

## cricket::RtpParameters::ToString

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 757 · function

```
std::string cricket::RtpParameters::ToString() const
```

AST · строки 757–767

```
758 Объявляет — rtc::StringBuilder ost;
759 Операция — ost << "{"
760 Объявляет — const char* separator = "";
761 Перебор — for (const auto& entry : ToStringMap())
762   Операция — ost << separator << entry.first << ": " << entry.second
763   Записывает в separator значение ", "
765 Операция — ost << "}"
766 Возвращает ost.Release()
```

<a id="sym-2005138"></a>

## cricket::RtpParameters::ToStringMap

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 770 · function

```
std::map<std::string,std::string> cricket::RtpParameters::ToStringMap() const
```

AST · строки 770–773

```
771 Возвращает {{"codecs", VectorToString(codecs)}, {"extensions", VectorToString(extensions)}}
```

<a id="sym-2005139"></a>

## cricket::RtpSendParameters::ToStringMap

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 787 · function

```
std::map<std::string,std::string> cricket::RtpSendParameters::ToStringMap() const
```

AST · строки 787–793

```
788 Объявляет — auto params = RtpParameters<Codec>::ToStringMap();
789 Записывает в params["max_bandwidth_bps"] значение rtc::ToString(max_bandwidth_bps)
790 Записывает в params["mid"] значение (mid.empty() ? "<not set>" : mid)
791 Записывает в params["extmap-allow-mixed"] значение extmap_allow_mixed ? "true" : "false"
792 Возвращает params
```

<a id="sym-2005140"></a>

## cricket::AudioSendParameters::AudioSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 797 · prototype

```
cricket::AudioSendParameters::AudioSendParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005141"></a>

## cricket::AudioSendParameters::ToStringMap

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 802 · prototype

```
std::map<std::string,std::string> cricket::AudioSendParameters::ToStringMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005142"></a>

## cricket::VoiceMediaChannel::VoiceMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 809 · function

```
cricket::VoiceMediaChannel::VoiceMediaChannel(webrtc::TaskQueueBase * network_thread,bool enable_dscp=false)
```

AST · строки 809–811

```
811 Инициализирует — : MediaChannel(network_thread, enable_dscp)
811 Пустое тело функции.
```

<a id="sym-2005143"></a>

## cricket::VoiceMediaChannel::~VoiceMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 812 · function

```
cricket::VoiceMediaChannel::~VoiceMediaChannel()
```

AST · строки 812–812

```
812 Пустое тело функции.
```

<a id="sym-2005144"></a>

## cricket::VoiceMediaChannel::media_type

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 814 · prototype

```
cricket::MediaType cricket::VoiceMediaChannel::media_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005145"></a>

## cricket::VoiceMediaChannel::SetSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 815 · prototype

```
bool cricket::VoiceMediaChannel::SetSendParameters(const AudioSendParameters & params)
```

Явное объявление · строки 815–815

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005146"></a>

## cricket::VoiceMediaChannel::SetRecvParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 816 · prototype

```
bool cricket::VoiceMediaChannel::SetRecvParameters(const AudioRecvParameters & params)
```

Явное объявление · строки 816–816

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005147"></a>

## cricket::VoiceMediaChannel::GetRtpReceiveParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 818 · prototype

```
webrtc::RtpParameters cricket::VoiceMediaChannel::GetRtpReceiveParameters(uint32_t ssrc) const
```

Явное объявление · строки 818–818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005148"></a>

## cricket::VoiceMediaChannel::GetDefaultRtpReceiveParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 822 · prototype

```
webrtc::RtpParameters cricket::VoiceMediaChannel::GetDefaultRtpReceiveParameters() const
```

Явное объявление · строки 822–822

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005149"></a>

## cricket::VoiceMediaChannel::SetPlayout

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 824 · prototype

```
void cricket::VoiceMediaChannel::SetPlayout(bool playout)
```

Явное объявление · строки 824–824

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005150"></a>

## cricket::VoiceMediaChannel::SetSend

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 826 · prototype

```
void cricket::VoiceMediaChannel::SetSend(bool send)
```

Явное объявление · строки 826–826

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005151"></a>

## cricket::VoiceMediaChannel::SetAudioSend

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 828 · prototype

```
bool cricket::VoiceMediaChannel::SetAudioSend(uint32_t ssrc,bool enable,const AudioOptions * options,AudioSource * source)
```

Явное объявление · строки 828–828

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005152"></a>

## cricket::VoiceMediaChannel::SetOutputVolume

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 833 · prototype

```
bool cricket::VoiceMediaChannel::SetOutputVolume(uint32_t ssrc,double volume)
```

Явное объявление · строки 833–833

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005153"></a>

## cricket::VoiceMediaChannel::SetDefaultOutputVolume

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 835 · prototype

```
bool cricket::VoiceMediaChannel::SetDefaultOutputVolume(double volume)
```

Явное объявление · строки 835–835

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005154"></a>

## cricket::VoiceMediaChannel::CanInsertDtmf

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 837 · prototype

```
bool cricket::VoiceMediaChannel::CanInsertDtmf()
```

Явное объявление · строки 837–837

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005155"></a>

## cricket::VoiceMediaChannel::InsertDtmf

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 842 · prototype

```
bool cricket::VoiceMediaChannel::InsertDtmf(uint32_t ssrc,int event,int duration)
```

Явное объявление · строки 842–842

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005156"></a>

## cricket::VoiceMediaChannel::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 844 · prototype

```
bool cricket::VoiceMediaChannel::GetStats(VoiceMediaInfo * info,bool get_and_clear_legacy_stats)
```

Явное объявление · строки 844–844

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005157"></a>

## cricket::VoiceMediaChannel::SetRawAudioSink

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 847 · prototype

```
void cricket::VoiceMediaChannel::SetRawAudioSink(uint32_t ssrc,std::unique_ptr<webrtc::AudioSinkInterface> sink)
```

Явное объявление · строки 847–847

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005158"></a>

## cricket::VoiceMediaChannel::SetDefaultRawAudioSink

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 850 · prototype

```
void cricket::VoiceMediaChannel::SetDefaultRawAudioSink(std::unique_ptr<webrtc::AudioSinkInterface> sink)
```

Явное объявление · строки 850–850

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005159"></a>

## cricket::VoiceMediaChannel::GetSources

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 853 · prototype

```
std::vector<webrtc::RtpSource> cricket::VoiceMediaChannel::GetSources(uint32_t ssrc) const
```

Явное объявление · строки 853–853

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005160"></a>

## cricket::VideoSendParameters::VideoSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 859 · prototype

```
cricket::VideoSendParameters::VideoSendParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005161"></a>

## cricket::VideoSendParameters::ToStringMap

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 870 · prototype

```
std::map<std::string,std::string> cricket::VideoSendParameters::ToStringMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005162"></a>

## cricket::VideoMediaChannel::VideoMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 879 · function

```
cricket::VideoMediaChannel::VideoMediaChannel(webrtc::TaskQueueBase * network_thread,bool enable_dscp=false)
```

AST · строки 879–881

```
881 Инициализирует — : MediaChannel(network_thread, enable_dscp)
881 Пустое тело функции.
```

<a id="sym-2005163"></a>

## cricket::VideoMediaChannel::~VideoMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 882 · function

```
cricket::VideoMediaChannel::~VideoMediaChannel()
```

AST · строки 882–882

```
882 Пустое тело функции.
```

<a id="sym-2005164"></a>

## cricket::VideoMediaChannel::media_type

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 884 · prototype

```
cricket::MediaType cricket::VideoMediaChannel::media_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005165"></a>

## cricket::VideoMediaChannel::SetSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 885 · prototype

```
bool cricket::VideoMediaChannel::SetSendParameters(const VideoSendParameters & params)
```

Явное объявление · строки 885–885

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005166"></a>

## cricket::VideoMediaChannel::SetRecvParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 886 · prototype

```
bool cricket::VideoMediaChannel::SetRecvParameters(const VideoRecvParameters & params)
```

Явное объявление · строки 886–886

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005167"></a>

## cricket::VideoMediaChannel::GetRtpReceiveParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 888 · prototype

```
webrtc::RtpParameters cricket::VideoMediaChannel::GetRtpReceiveParameters(uint32_t ssrc) const
```

Явное объявление · строки 888–888

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005168"></a>

## cricket::VideoMediaChannel::GetDefaultRtpReceiveParameters

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 892 · prototype

```
webrtc::RtpParameters cricket::VideoMediaChannel::GetDefaultRtpReceiveParameters() const
```

Явное объявление · строки 892–892

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005169"></a>

## cricket::VideoMediaChannel::GetSendCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 894 · prototype

```
bool cricket::VideoMediaChannel::GetSendCodec(VideoCodec * send_codec)
```

Явное объявление · строки 894–894

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005170"></a>

## cricket::VideoMediaChannel::SetSend

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 896 · prototype

```
bool cricket::VideoMediaChannel::SetSend(bool send)
```

Явное объявление · строки 896–896

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005171"></a>

## cricket::VideoMediaChannel::SetVideoSend

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 899 · prototype

```
bool cricket::VideoMediaChannel::SetVideoSend(uint32_t ssrc,const VideoOptions * options,rtc::VideoSourceInterface<webrtc::VideoFrame> * source)
```

Явное объявление · строки 899–899

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005172"></a>

## cricket::VideoMediaChannel::SetSink

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 904 · prototype

```
bool cricket::VideoMediaChannel::SetSink(uint32_t ssrc,rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Явное объявление · строки 904–904

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005173"></a>

## cricket::VideoMediaChannel::SetDefaultSink

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 907 · prototype

```
void cricket::VideoMediaChannel::SetDefaultSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Явное объявление · строки 907–907

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005174"></a>

## cricket::VideoMediaChannel::FillBitrateInfo

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 917 · prototype

```
void cricket::VideoMediaChannel::FillBitrateInfo(BandwidthEstimationInfo * bwe_info)
```

Явное объявление · строки 917–917

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005175"></a>

## cricket::VideoMediaChannel::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 919 · prototype

```
bool cricket::VideoMediaChannel::GetStats(VideoMediaInfo * info)
```

Явное объявление · строки 919–919

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005176"></a>

## cricket::VideoMediaChannel::SetRecordableEncodedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 921 · prototype

```
void cricket::VideoMediaChannel::SetRecordableEncodedFrameCallback(uint32_t ssrc,std::function<void (const webrtc::RecordableEncodedFrame &)> callback)
```

Явное объявление · строки 921–921

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005177"></a>

## cricket::VideoMediaChannel::ClearRecordableEncodedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 925 · prototype

```
void cricket::VideoMediaChannel::ClearRecordableEncodedFrameCallback(uint32_t ssrc)
```

Явное объявление · строки 925–925

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005178"></a>

## cricket::VideoMediaChannel::RequestRecvKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 928 · prototype

```
void cricket::VideoMediaChannel::RequestRecvKeyFrame(uint32_t ssrc)
```

Явное объявление · строки 928–928

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005179"></a>

## cricket::VideoMediaChannel::GenerateSendKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 930 · prototype

```
void cricket::VideoMediaChannel::GenerateSendKeyFrame(uint32_t ssrc,const std::vector<std::string> & rids)
```

Явное объявление · строки 930–930

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005180"></a>

## cricket::VideoMediaChannel::GetSources

Source/ThirdParty/WebRTC/5414/Include/media/base/media_channel.h, строка 933 · prototype

```
std::vector<webrtc::RtpSource> cricket::VideoMediaChannel::GetSources(uint32_t ssrc) const
```

Явное объявление · строки 933–933

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005181"></a>

## cricket::MediaConfig::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/media_config.h, строка 73 · function

```
bool cricket::MediaConfig::operator ==(const MediaConfig & o) const
```

AST · строки 73–86

```
74 Возвращает enable_dscp == o.enable_dscp && video.enable_cpu_adaptation == o.video.enable_cpu_adaptation && video.suspend_below_min_bitrate == o.video.suspend_below_min_bitrate && video.enable_prerenderer_smoothing == o.video.enable_prerenderer_smoothing && video.periodic_alr_bandwidth_probing == o.video.periodic_alr_bandwidth_probing && video.experiment_cpu_load_estimator == o.video.experiment_cpu_load_estimator && video.rtcp_report_interval_ms == o.video.rtcp_report_interval_ms && audio.rtcp_report_interval_ms == o.audio.rtcp_report_interval_ms
```

<a id="sym-2005182"></a>

## cricket::MediaConfig::operator !=

Source/ThirdParty/WebRTC/5414/Include/media/base/media_config.h, строка 88 · function

```
bool cricket::MediaConfig::operator !=(const MediaConfig & o) const
```

AST · строки 88–88

```
88 Возвращает !(*this == o)
```

<a id="sym-2005183"></a>

## cricket::CheckScalabilityModeValues

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 42 · prototype

```
webrtc::RTCError cricket::CheckScalabilityModeValues(const webrtc::RtpParameters & new_parameters,rtc::ArrayView<cricket::VideoCodec> codecs)
```

Комментарий исходника

```
Checks that the scalability_mode value of each encoding is supported by at
least one video codec of the list. If the list is empty, no check is done.
```

<a id="sym-2005184"></a>

## cricket::CheckRtpParametersValues

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 48 · prototype

```
webrtc::RTCError cricket::CheckRtpParametersValues(const webrtc::RtpParameters & new_parameters,rtc::ArrayView<cricket::VideoCodec> codecs)
```

Комментарий исходника

```
Checks the parameters have valid and supported values, and checks parameters
with CheckScalabilityModeValues().
```

<a id="sym-2005185"></a>

## cricket::CheckRtpParametersInvalidModificationAndValues

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 54 · prototype

```
webrtc::RTCError cricket::CheckRtpParametersInvalidModificationAndValues(const webrtc::RtpParameters & old_parameters,const webrtc::RtpParameters & new_parameters,rtc::ArrayView<cricket::VideoCodec> codecs)
```

Комментарий исходника

```
Checks that the immutable values have not changed in new_parameters and
checks all parameters with CheckRtpParametersValues().
```

<a id="sym-2005186"></a>

## cricket::CheckRtpParametersInvalidModificationAndValues

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 62 · prototype

```
webrtc::RTCError cricket::CheckRtpParametersInvalidModificationAndValues(const webrtc::RtpParameters & old_parameters,const webrtc::RtpParameters & new_parameters)
```

Комментарий исходника

```
Checks that the immutable values have not changed in new_parameters and
checks parameters (except SVC) with CheckRtpParametersValues(). It should
usually be paired with a call to CheckScalabilityModeValues().
```

<a id="sym-2005187"></a>

## cricket::RtpCapabilities::RtpCapabilities

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 67 · prototype

```
cricket::RtpCapabilities::RtpCapabilities()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005188"></a>

## cricket::RtpCapabilities::~RtpCapabilities

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 68 · prototype

```
cricket::RtpCapabilities::~RtpCapabilities()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005189"></a>

## cricket::RtpHeaderExtensionQueryInterface::~RtpHeaderExtensionQueryInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 74 · prototype

```
cricket::RtpHeaderExtensionQueryInterface::~RtpHeaderExtensionQueryInterface()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005190"></a>

## cricket::RtpHeaderExtensionQueryInterface::GetRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 79 · prototype

```
std::vector<webrtc::RtpHeaderExtensionCapability> cricket::RtpHeaderExtensionQueryInterface::GetRtpHeaderExtensions() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005191"></a>

## cricket::VoiceEngineInterface::VoiceEngineInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 84 · prototype

```
cricket::VoiceEngineInterface::VoiceEngineInterface()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005192"></a>

## cricket::VoiceEngineInterface::~VoiceEngineInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 85 · prototype

```
cricket::VoiceEngineInterface::~VoiceEngineInterface()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005193"></a>

## cricket::VoiceEngineInterface::VoiceEngineInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 87 · prototype

```
cricket::VoiceEngineInterface::VoiceEngineInterface(const VoiceEngineInterface &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005194"></a>

## cricket::VoiceEngineInterface::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 88 · prototype

```
VoiceEngineInterface & cricket::VoiceEngineInterface::operator =(const VoiceEngineInterface &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005195"></a>

## cricket::VoiceEngineInterface::Init

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 92 · prototype

```
void cricket::VoiceEngineInterface::Init()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005196"></a>

## cricket::VoiceEngineInterface::GetAudioState

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 95 · prototype

```
rtc::scoped_refptr<webrtc::AudioState> cricket::VoiceEngineInterface::GetAudioState() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005197"></a>

## cricket::VoiceEngineInterface::CreateMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 99 · prototype

```
VoiceMediaChannel * cricket::VoiceEngineInterface::CreateMediaChannel(webrtc::Call * call,const MediaConfig & config,const AudioOptions & options,const webrtc::CryptoOptions & crypto_options)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005198"></a>

## cricket::VoiceEngineInterface::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 105 · prototype

```
const std::vector<AudioCodec> & cricket::VoiceEngineInterface::send_codecs() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005199"></a>

## cricket::VoiceEngineInterface::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 106 · prototype

```
const std::vector<AudioCodec> & cricket::VoiceEngineInterface::recv_codecs() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005200"></a>

## cricket::VoiceEngineInterface::StartAecDump

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 111 · prototype

```
bool cricket::VoiceEngineInterface::StartAecDump(webrtc::FileWrapper file,int64_t max_size_bytes)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005201"></a>

## cricket::VoiceEngineInterface::StopAecDump

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 115 · prototype

```
void cricket::VoiceEngineInterface::StopAecDump()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005202"></a>

## cricket::VideoEngineInterface::VideoEngineInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 120 · prototype

```
cricket::VideoEngineInterface::VideoEngineInterface()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005203"></a>

## cricket::VideoEngineInterface::~VideoEngineInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 121 · prototype

```
cricket::VideoEngineInterface::~VideoEngineInterface()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005204"></a>

## cricket::VideoEngineInterface::VideoEngineInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 123 · prototype

```
cricket::VideoEngineInterface::VideoEngineInterface(const VideoEngineInterface &)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005205"></a>

## cricket::VideoEngineInterface::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 124 · prototype

```
VideoEngineInterface & cricket::VideoEngineInterface::operator =(const VideoEngineInterface &)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005206"></a>

## cricket::VideoEngineInterface::CreateMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 128 · prototype

```
VideoMediaChannel * cricket::VideoEngineInterface::CreateMediaChannel(webrtc::Call * call,const MediaConfig & config,const VideoOptions & options,const webrtc::CryptoOptions & crypto_options,webrtc::VideoBitrateAllocatorFactory * video_bitrate_allocator_factory)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005207"></a>

## cricket::VideoEngineInterface::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 137 · prototype

```
std::vector<VideoCodec> cricket::VideoEngineInterface::send_codecs() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005208"></a>

## cricket::VideoEngineInterface::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 138 · prototype

```
std::vector<VideoCodec> cricket::VideoEngineInterface::recv_codecs() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005209"></a>

## cricket::VideoEngineInterface::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 142 · function

```
std::vector<VideoCodec> cricket::VideoEngineInterface::send_codecs(bool include_rtx) const
```

AST · строки 142–145

```
143 Вызывает RTC_DCHECK(include_rtx)
144 Возвращает send_codecs()
```

<a id="sym-2005210"></a>

## cricket::VideoEngineInterface::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 146 · function

```
std::vector<VideoCodec> cricket::VideoEngineInterface::recv_codecs(bool include_rtx) const
```

AST · строки 146–149

```
147 Вызывает RTC_DCHECK(include_rtx)
148 Возвращает recv_codecs()
```

<a id="sym-2005211"></a>

## cricket::MediaEngineInterface::~MediaEngineInterface

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 158 · function

```
cricket::MediaEngineInterface::~MediaEngineInterface()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-2005212"></a>

## cricket::MediaEngineInterface::Init

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 161 · prototype

```
bool cricket::MediaEngineInterface::Init()
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005213"></a>

## cricket::MediaEngineInterface::voice

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 163 · prototype

```
VoiceEngineInterface & cricket::MediaEngineInterface::voice()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005214"></a>

## cricket::MediaEngineInterface::video

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 164 · prototype

```
VideoEngineInterface & cricket::MediaEngineInterface::video()
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005215"></a>

## cricket::MediaEngineInterface::voice

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 165 · prototype

```
const VoiceEngineInterface & cricket::MediaEngineInterface::voice() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005216"></a>

## cricket::MediaEngineInterface::video

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 166 · prototype

```
const VideoEngineInterface & cricket::MediaEngineInterface::video() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005217"></a>

## cricket::CompositeMediaEngine::CompositeMediaEngine

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 174 · prototype

```
cricket::CompositeMediaEngine::CompositeMediaEngine(std::unique_ptr<webrtc::FieldTrialsView> trials,std::unique_ptr<VoiceEngineInterface> audio_engine,std::unique_ptr<VideoEngineInterface> video_engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005218"></a>

## cricket::CompositeMediaEngine::CompositeMediaEngine

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 177 · prototype

```
cricket::CompositeMediaEngine::CompositeMediaEngine(std::unique_ptr<VoiceEngineInterface> audio_engine,std::unique_ptr<VideoEngineInterface> video_engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005219"></a>

## cricket::CompositeMediaEngine::Init

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 182 · prototype

```
bool cricket::CompositeMediaEngine::Init()
```

Комментарий исходника

```
Always succeeds.
```

<a id="sym-2005220"></a>

## cricket::CompositeMediaEngine::voice

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 184 · prototype

```
VoiceEngineInterface & cricket::CompositeMediaEngine::voice()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005221"></a>

## cricket::CompositeMediaEngine::video

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 185 · prototype

```
VideoEngineInterface & cricket::CompositeMediaEngine::video()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005222"></a>

## cricket::CompositeMediaEngine::voice

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 186 · prototype

```
const VoiceEngineInterface & cricket::CompositeMediaEngine::voice() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005223"></a>

## cricket::CompositeMediaEngine::video

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 187 · prototype

```
const VideoEngineInterface & cricket::CompositeMediaEngine::video() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005224"></a>

## cricket::CreateRtpParametersWithOneEncoding

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 195 · prototype

```
webrtc::RtpParameters cricket::CreateRtpParametersWithOneEncoding()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005225"></a>

## cricket::CreateRtpParametersWithEncodings

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 196 · prototype

```
webrtc::RtpParameters cricket::CreateRtpParametersWithEncodings(StreamParams sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005226"></a>

## cricket::GetDefaultEnabledRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/base/media_engine.h, строка 202 · prototype

```
std::vector<webrtc::RtpExtension> cricket::GetDefaultEnabledRtpHeaderExtensions(const RtpHeaderExtensionQueryInterface & query_interface)
```

Комментарий исходника

```
Returns a vector of RTP extensions as visible from RtpSender/Receiver
GetCapabilities(). The returned vector only shows what will definitely be
offered by default, i.e. the list of extensions returned from
GetRtpHeaderExtensions() that are not kStopped.
```

<a id="sym-2005227"></a>

## cricket::RidDescription::RidDescription

Source/ThirdParty/WebRTC/5414/Include/media/base/rid_description.h, строка 46 · prototype

```
cricket::RidDescription::RidDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005228"></a>

## cricket::RidDescription::RidDescription

Source/ThirdParty/WebRTC/5414/Include/media/base/rid_description.h, строка 47 · prototype

```
cricket::RidDescription::RidDescription(const std::string & rid,RidDirection direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005229"></a>

## cricket::RidDescription::RidDescription

Source/ThirdParty/WebRTC/5414/Include/media/base/rid_description.h, строка 48 · prototype

```
cricket::RidDescription::RidDescription(const RidDescription & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005230"></a>

## cricket::RidDescription::~RidDescription

Source/ThirdParty/WebRTC/5414/Include/media/base/rid_description.h, строка 49 · prototype

```
cricket::RidDescription::~RidDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005231"></a>

## cricket::RidDescription::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/rid_description.h, строка 50 · prototype

```
RidDescription & cricket::RidDescription::operator =(const RidDescription & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005232"></a>

## cricket::RidDescription::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/rid_description.h, строка 54 · prototype

```
bool cricket::RidDescription::operator ==(const RidDescription & other) const
```

Комментарий исходника

```
This is currently required for unit tests of StreamParams which contains
RidDescription objects and checks for equality using operator==.
```

<a id="sym-2005233"></a>

## cricket::RidDescription::operator !=

Source/ThirdParty/WebRTC/5414/Include/media/base/rid_description.h, строка 55 · function

```
bool cricket::RidDescription::operator !=(const RidDescription & other) const
```

AST · строки 55–57

```
56 Возвращает !(*this == other)
```

<a id="sym-2005234"></a>

## cricket::GetRtcpType

Source/ThirdParty/WebRTC/5414/Include/media/base/rtp_utils.h, строка 45 · prototype

```
bool cricket::GetRtcpType(const void * data,size_t len,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005235"></a>

## cricket::GetRtcpSsrc

Source/ThirdParty/WebRTC/5414/Include/media/base/rtp_utils.h, строка 46 · prototype

```
bool cricket::GetRtcpSsrc(const void * data,size_t len,uint32_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005236"></a>

## cricket::InferRtpPacketType

Source/ThirdParty/WebRTC/5414/Include/media/base/rtp_utils.h, строка 49 · prototype

```
RtpPacketType cricket::InferRtpPacketType(rtc::ArrayView<const char> packet)
```

Комментарий исходника

```
Checks the packet header to determine if it can be an RTP or RTCP packet.
```

<a id="sym-2005237"></a>

## cricket::IsValidRtpPayloadType

Source/ThirdParty/WebRTC/5414/Include/media/base/rtp_utils.h, строка 51 · prototype

```
bool cricket::IsValidRtpPayloadType(int payload_type)
```

Комментарий исходника

```
True if |payload type| is 0-127.
```

<a id="sym-2005238"></a>

## cricket::IsValidRtpPacketSize

Source/ThirdParty/WebRTC/5414/Include/media/base/rtp_utils.h, строка 54 · prototype

```
bool cricket::IsValidRtpPacketSize(RtpPacketType packet_type,size_t size)
```

Комментарий исходника

```
True if `size` is appropriate for the indicated packet type.
```

<a id="sym-2005239"></a>

## cricket::RtpPacketTypeToString

Source/ThirdParty/WebRTC/5414/Include/media/base/rtp_utils.h, строка 57 · prototype

```
absl::string_view cricket::RtpPacketTypeToString(RtpPacketType packet_type)
```

Комментарий исходника

```
Returns "RTCP", "RTP" or "Unknown" according to `packet_type`.
```

<a id="sym-2005240"></a>

## cricket::ValidateRtpHeader

Source/ThirdParty/WebRTC/5414/Include/media/base/rtp_utils.h, строка 60 · prototype

```
bool RTC_EXPORT cricket::ValidateRtpHeader(const uint8_t * rtp,size_t length,size_t * header_length)
```

Комментарий исходника

```
Verifies that a packet has a valid RTP header.
```

<a id="sym-2005241"></a>

## cricket::UpdateRtpAbsSendTimeExtension

Source/ThirdParty/WebRTC/5414/Include/media/base/rtp_utils.h, строка 65 · prototype

```
bool cricket::UpdateRtpAbsSendTimeExtension(uint8_t * rtp,size_t length,int extension_id,uint64_t time_us)
```

Комментарий исходника

```
Helper method which updates the absolute send time extension if present.
```

<a id="sym-2005242"></a>

## cricket::ApplyPacketOptions

Source/ThirdParty/WebRTC/5414/Include/media/base/rtp_utils.h, строка 73 · prototype

```
bool RTC_EXPORT cricket::ApplyPacketOptions(uint8_t * data,size_t length,const rtc::PacketTimeUpdateParams & packet_time_params,uint64_t time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005243"></a>

## webrtc::H264GenerateProfileLevelIdForAnswer

Source/ThirdParty/WebRTC/5414/Include/media/base/sdp_video_format_utils.h, строка 34 · prototype

```
void webrtc::H264GenerateProfileLevelIdForAnswer(const SdpVideoFormat::Parameters & local_supported_params,const SdpVideoFormat::Parameters & remote_offered_params,SdpVideoFormat::Parameters * answer_params)
```

Комментарий исходника

```
Generate codec parameters that will be used as answer in an SDP negotiation
based on local supported parameters and remote offered parameters. Both
`local_supported_params`, `remote_offered_params`, and `answer_params`
represent sendrecv media descriptions, i.e they are a mix of both encode and
decode capabilities. In theory, when the profile in `local_supported_params`
represent a strict superset of the profile in `remote_offered_params`, we
could limit the profile in `answer_params` to the profile in
`remote_offered_params`. However, to simplify the code, each supported H264
profile should be listed explicitly in the list of local supported codecs,
even if they are redundant. Then each local codec in the list should be
tested one at a time against the remote codec, and only when the profiles are
equal should this function be called. Therefore, this function does not need
to handle profile intersection, and the profile of `local_supported_params`
and `remote_offered_params` must be equal before calling this function. The
parameters that are used when negotiating are the level part of
profile-level-id and level-asymmetry-allowed.
```

<a id="sym-2005244"></a>

## webrtc::ParseSdpForVPxMaxFrameRate

Source/ThirdParty/WebRTC/5414/Include/media/base/sdp_video_format_utils.h, строка 41 · prototype

```
absl::optional<int> webrtc::ParseSdpForVPxMaxFrameRate(const SdpVideoFormat::Parameters & params)
```

Комментарий исходника

```
Parse max frame rate from SDP FMTP line. absl::nullopt is returned if the
field is missing or not a number.
```

<a id="sym-2005245"></a>

## webrtc::ParseSdpForVPxMaxFrameSize

Source/ThirdParty/WebRTC/5414/Include/media/base/sdp_video_format_utils.h, строка 47 · prototype

```
absl::optional<int> webrtc::ParseSdpForVPxMaxFrameSize(const SdpVideoFormat::Parameters & params)
```

Комментарий исходника

```
Parse max frame size from SDP FMTP line. absl::nullopt is returned if the
field is missing or not a number. Please note that the value is stored in sub
blocks but the returned value is in total number of pixels.
```

<a id="sym-2005246"></a>

## cricket::SsrcGroup::SsrcGroup

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 67 · prototype

```
cricket::SsrcGroup::SsrcGroup(const std::string & usage,const std::vector<uint32_t> & ssrcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005247"></a>

## cricket::SsrcGroup::SsrcGroup

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 68 · prototype

```
cricket::SsrcGroup::SsrcGroup(const SsrcGroup &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005248"></a>

## cricket::SsrcGroup::SsrcGroup

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 69 · prototype

```
cricket::SsrcGroup::SsrcGroup(SsrcGroup &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005249"></a>

## cricket::SsrcGroup::~SsrcGroup

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 70 · prototype

```
cricket::SsrcGroup::~SsrcGroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005250"></a>

## cricket::SsrcGroup::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 71 · prototype

```
SsrcGroup & cricket::SsrcGroup::operator =(const SsrcGroup &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005251"></a>

## cricket::SsrcGroup::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 72 · prototype

```
SsrcGroup & cricket::SsrcGroup::operator =(SsrcGroup &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005252"></a>

## cricket::SsrcGroup::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 74 · function

```
bool cricket::SsrcGroup::operator ==(const SsrcGroup & other) const
```

AST · строки 74–76

```
75 Возвращает (semantics == other.semantics && ssrcs == other.ssrcs)
```

<a id="sym-2005253"></a>

## cricket::SsrcGroup::operator !=

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 77 · function

```
bool cricket::SsrcGroup::operator !=(const SsrcGroup & other) const
```

AST · строки 77–77

```
77 Возвращает !(*this == other)
```

<a id="sym-2005254"></a>

## cricket::SsrcGroup::has_semantics

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 79 · prototype

```
bool cricket::SsrcGroup::has_semantics(const std::string & semantics) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005255"></a>

## cricket::SsrcGroup::ToString

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 81 · prototype

```
std::string cricket::SsrcGroup::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005256"></a>

## cricket::StreamParams::StreamParams

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 92 · prototype

```
cricket::StreamParams::StreamParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005257"></a>

## cricket::StreamParams::StreamParams

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 93 · prototype

```
cricket::StreamParams::StreamParams(const StreamParams &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005258"></a>

## cricket::StreamParams::StreamParams

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 94 · prototype

```
cricket::StreamParams::StreamParams(StreamParams &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005259"></a>

## cricket::StreamParams::~StreamParams

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 95 · prototype

```
cricket::StreamParams::~StreamParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005260"></a>

## cricket::StreamParams::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 96 · prototype

```
StreamParams & cricket::StreamParams::operator =(const StreamParams &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005261"></a>

## cricket::StreamParams::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 97 · prototype

```
StreamParams & cricket::StreamParams::operator =(StreamParams &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005262"></a>

## cricket::StreamParams::CreateLegacy

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 99 · function

```
StreamParams cricket::StreamParams::CreateLegacy(uint32_t ssrc)
```

AST · строки 99–103

```
100 Объявляет — StreamParams stream;
101 Вызывает stream.ssrcs.push_back(ssrc)
102 Возвращает stream
```

<a id="sym-2005263"></a>

## cricket::StreamParams::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 105 · prototype

```
bool cricket::StreamParams::operator ==(const StreamParams & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005264"></a>

## cricket::StreamParams::operator !=

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 106 · function

```
bool cricket::StreamParams::operator !=(const StreamParams & other) const
```

AST · строки 106–106

```
106 Возвращает !(*this == other)
```

<a id="sym-2005265"></a>

## cricket::StreamParams::first_ssrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 108 · function

```
uint32_t cricket::StreamParams::first_ssrc() const
```

AST · строки 108–114

```
109 Если (ssrcs.empty())
110   Возвращает 0
113 Возвращает ssrcs[0]
```

<a id="sym-2005266"></a>

## cricket::StreamParams::has_ssrcs

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 115 · function

```
bool cricket::StreamParams::has_ssrcs() const
```

AST · строки 115–115

```
115 Возвращает !ssrcs.empty()
```

<a id="sym-2005267"></a>

## cricket::StreamParams::has_ssrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 116 · function

```
bool cricket::StreamParams::has_ssrc(uint32_t ssrc) const
```

Возвращает результат absl::c_linear_search с аргументами ssrcs, ssrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает absl::c_linear_search(ssrcs, ssrc)
```

<a id="sym-2005268"></a>

## cricket::StreamParams::add_ssrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 119 · function

```
void cricket::StreamParams::add_ssrc(uint32_t ssrc)
```

Передаёт управление ssrcs.push_back с аргументами ssrc. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает ssrcs.push_back(ssrc)
```

<a id="sym-2005269"></a>

## cricket::StreamParams::has_ssrc_groups

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 120 · function

```
bool cricket::StreamParams::has_ssrc_groups() const
```

AST · строки 120–120

```
120 Возвращает !ssrc_groups.empty()
```

<a id="sym-2005270"></a>

## cricket::StreamParams::has_ssrc_group

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 121 · function

```
bool cricket::StreamParams::has_ssrc_group(const std::string & semantics) const
```

AST · строки 121–123

```
122 Возвращает (get_ssrc_group(semantics) != NULL)
```

<a id="sym-2005271"></a>

## cricket::StreamParams::get_ssrc_group

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 124 · function

```
const SsrcGroup * cricket::StreamParams::get_ssrc_group(const std::string & semantics) const
```

AST · строки 124–131

```
125 Перебор — for (const SsrcGroup& ssrc_group : ssrc_groups)
126   Если (ssrc_group.has_semantics(semantics))
127     Возвращает &ssrc_group
130 Возвращает NULL
```

<a id="sym-2005272"></a>

## cricket::StreamParams::AddFidSsrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 135 · function

```
bool cricket::StreamParams::AddFidSsrc(uint32_t primary_ssrc,uint32_t fid_ssrc)
```

Возвращает результат AddSecondarySsrc с аргументами kFidSsrcGroupSemantics, primary_ssrc, fid_ssrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает AddSecondarySsrc(kFidSsrcGroupSemantics, primary_ssrc, fid_ssrc)
```

<a id="sym-2005273"></a>

## cricket::StreamParams::GetFidSsrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 141 · function

```
bool cricket::StreamParams::GetFidSsrc(uint32_t primary_ssrc,uint32_t * fid_ssrc) const
```

Возвращает результат GetSecondarySsrc с аргументами kFidSsrcGroupSemantics, primary_ssrc, fid_ssrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает GetSecondarySsrc(kFidSsrcGroupSemantics, primary_ssrc, fid_ssrc)
```

<a id="sym-2005274"></a>

## cricket::StreamParams::AddFecFrSsrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 147 · function

```
bool cricket::StreamParams::AddFecFrSsrc(uint32_t primary_ssrc,uint32_t fecfr_ssrc)
```

Возвращает результат AddSecondarySsrc с аргументами kFecFrSsrcGroupSemantics, primary_ssrc, fecfr_ssrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–149

```
148 Возвращает AddSecondarySsrc(kFecFrSsrcGroupSemantics, primary_ssrc, fecfr_ssrc)
```

<a id="sym-2005275"></a>

## cricket::StreamParams::GetFecFrSsrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 153 · function

```
bool cricket::StreamParams::GetFecFrSsrc(uint32_t primary_ssrc,uint32_t * fecfr_ssrc) const
```

Возвращает результат GetSecondarySsrc с аргументами kFecFrSsrcGroupSemantics, primary_ssrc, fecfr_ssrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает GetSecondarySsrc(kFecFrSsrcGroupSemantics, primary_ssrc, fecfr_ssrc)
```

<a id="sym-2005276"></a>

## cricket::StreamParams::GenerateSsrcs

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 160 · prototype

```
void cricket::StreamParams::GenerateSsrcs(int num_layers,bool generate_fid,bool generate_fec_fr,rtc::UniqueRandomIdGenerator * ssrc_generator)
```

Комментарий исходника

```
Convenience function to populate the StreamParams with the requested number
of SSRCs along with accompanying FID and FEC-FR ssrcs if requested.
SSRCs are generated using the given generator.
```

<a id="sym-2005277"></a>

## cricket::StreamParams::GetPrimarySsrcs

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 167 · prototype

```
void cricket::StreamParams::GetPrimarySsrcs(std::vector<uint32_t> * ssrcs) const
```

Комментарий исходника

```
Convenience to get all the SIM SSRCs if there are SIM ssrcs, or
the first SSRC otherwise.
```

<a id="sym-2005278"></a>

## cricket::StreamParams::GetFidSsrcs

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 172 · prototype

```
void cricket::StreamParams::GetFidSsrcs(const std::vector<uint32_t> & primary_ssrcs,std::vector<uint32_t> * fid_ssrcs) const
```

Комментарий исходника

```
Convenience to get all the FID SSRCs for the given primary ssrcs.
If a given primary SSRC does not have a FID SSRC, the list of FID
SSRCS will be smaller than the list of primary SSRCs.
```

<a id="sym-2005279"></a>

## cricket::StreamParams::stream_ids

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 176 · prototype

```
std::vector<std::string> cricket::StreamParams::stream_ids() const
```

Комментарий исходника

```
Stream ids serialized to SDP.
```

<a id="sym-2005280"></a>

## cricket::StreamParams::set_stream_ids

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 177 · prototype

```
void cricket::StreamParams::set_stream_ids(const std::vector<std::string> & stream_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005281"></a>

## cricket::StreamParams::first_stream_id

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 181 · prototype

```
std::string cricket::StreamParams::first_stream_id() const
```

Комментарий исходника

```
Returns the first stream id or "" if none exist. This method exists only
as temporary backwards compatibility with the old sync_label.
```

<a id="sym-2005282"></a>

## cricket::StreamParams::ToString

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 183 · prototype

```
std::string cricket::StreamParams::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005283"></a>

## cricket::StreamParams::has_rids

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 201 · function

```
bool cricket::StreamParams::has_rids() const
```

AST · строки 201–201

```
201 Возвращает !rids_.empty()
```

<a id="sym-2005284"></a>

## cricket::StreamParams::rids

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 202 · function

```
const std::vector<RidDescription> & cricket::StreamParams::rids() const
```

Границы Ctags · строки 202–202

```
202 Возвращает rids_
```

<a id="sym-2005285"></a>

## cricket::StreamParams::set_rids

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 203 · function

```
void cricket::StreamParams::set_rids(const std::vector<RidDescription> & rids)
```

Выполняет присваивание rids_ из rids. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–203

```
203 Записывает в rids_ значение rids
```

<a id="sym-2005286"></a>

## cricket::StreamParams::AddSecondarySsrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 206 · prototype

```
bool cricket::StreamParams::AddSecondarySsrc(const std::string & semantics,uint32_t primary_ssrc,uint32_t secondary_ssrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-2006.md#sym-2005272) · [строка 148](symbols-2006.md#sym-2005274)

<a id="sym-2005287"></a>

## cricket::StreamParams::GetSecondarySsrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 209 · prototype

```
bool cricket::StreamParams::GetSecondarySsrc(const std::string & semantics,uint32_t primary_ssrc,uint32_t * secondary_ssrc) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 142](symbols-2006.md#sym-2005273) · [строка 154](symbols-2006.md#sym-2005275)

<a id="sym-2005288"></a>

## cricket::StreamSelector::StreamSelector

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 223 · function

```
cricket::StreamSelector::StreamSelector(uint32_t ssrc)
```

AST · строки 223–223

```
223 Инициализирует — : ssrc(ssrc)
223 Пустое тело функции.
```

<a id="sym-2005289"></a>

## cricket::StreamSelector::StreamSelector

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 225 · function

```
cricket::StreamSelector::StreamSelector(const std::string & streamid)
```

AST · строки 225–226

```
226 Инициализирует — : ssrc(0), streamid(streamid)
226 Пустое тело функции.
```

<a id="sym-2005290"></a>

## cricket::StreamSelector::Matches

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 228 · function

```
bool cricket::StreamSelector::Matches(const StreamParams & stream) const
```

AST · строки 228–234

```
229 Если (ssrc == 0)
230   Возвращает stream.id == streamid
231 Иначе
232   Возвращает stream.has_ssrc(ssrc)
```

<a id="sym-2005291"></a>

## cricket::GetStream

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 243 · function

```
const StreamParams * cricket::GetStream(const StreamParamsVec & streams,Condition condition)
```

AST · строки 243–247

```
245 Объявляет — auto found = absl::c_find_if(streams, condition);
246 Возвращает found == streams.end() ? nullptr : &(*found)
```

<a id="sym-2005292"></a>

## cricket::GetStream

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 250 · function

```
StreamParams * cricket::GetStream(StreamParamsVec & streams,Condition condition)
```

AST · строки 250–253

```
251 Объявляет — auto found = absl::c_find_if(streams, condition);
252 Возвращает found == streams.end() ? nullptr : &(*found)
```

<a id="sym-2005293"></a>

## cricket::HasStreamWithNoSsrcs

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 255 · function

```
bool cricket::HasStreamWithNoSsrcs(const StreamParamsVec & streams)
```

AST · строки 255–258

```
256 Возвращает GetStream(streams, [](const StreamParams& sp) { return !sp.has_ssrcs(); }) != nullptr
```

<a id="sym-2005294"></a>

## cricket::HasStreamWithNoSsrcs::__anon8b9ceb030102

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 257 · function

```
cricket::HasStreamWithNoSsrcs::__anon8b9ceb030102(const StreamParams& sp)
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — []
257 Возвращает !sp.has_ssrcs()
```

<a id="sym-2005295"></a>

## cricket::GetStreamBySsrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 260 · function

```
const StreamParams * cricket::GetStreamBySsrc(const StreamParamsVec & streams,uint32_t ssrc)
```

AST · строки 260–264

```
262 Возвращает GetStream( streams, [&ssrc](const StreamParams& sp) { return sp.has_ssrc(ssrc); })
```

<a id="sym-2005296"></a>

## cricket::GetStreamBySsrc::__anon8b9ceb030202

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 263 · function

```
cricket::GetStreamBySsrc::__anon8b9ceb030202(const StreamParams& sp)
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [&ssrc]
263 Возвращает sp.has_ssrc(ssrc)
```

<a id="sym-2005297"></a>

## cricket::GetStreamByIds

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 266 · function

```
const StreamParams * cricket::GetStreamByIds(const StreamParamsVec & streams,const std::string & id)
```

AST · строки 266–270

```
268 Возвращает GetStream(streams, [&id](const StreamParams& sp) { return sp.id == id; })
```

<a id="sym-2005298"></a>

## cricket::GetStreamByIds::__anon8b9ceb030302

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 269 · function

```
cricket::GetStreamByIds::__anon8b9ceb030302(const StreamParams& sp)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [&id]
269 Возвращает sp.id == id
```

<a id="sym-2005299"></a>

## cricket::GetStreamByIds

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 272 · function

```
StreamParams * cricket::GetStreamByIds(StreamParamsVec & streams,const std::string & id)
```

AST · строки 272–276

```
274 Возвращает GetStream(streams, [&id](const StreamParams& sp) { return sp.id == id; })
```

<a id="sym-2005300"></a>

## cricket::GetStreamByIds::__anon8b9ceb030402

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 275 · function

```
cricket::GetStreamByIds::__anon8b9ceb030402(const StreamParams& sp)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [&id]
275 Возвращает sp.id == id
```

<a id="sym-2005301"></a>

## cricket::GetStream

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 278 · function

```
const StreamParams * cricket::GetStream(const StreamParamsVec & streams,const StreamSelector & selector)
```

AST · строки 278–283

```
280 Возвращает GetStream(streams, [&selector](const StreamParams& sp) { return selector.Matches(sp); })
```

<a id="sym-2005302"></a>

## cricket::GetStream::__anon8b9ceb030502

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 280 · function

```
cricket::GetStream::__anon8b9ceb030502(const StreamParams& sp)
```

Лямбда AST · строки 280–282

```
280 Захват лямбды — [&selector]
281 Возвращает selector.Matches(sp)
```

<a id="sym-2005303"></a>

## cricket::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 286 · function

```
bool cricket::RemoveStream(StreamParamsVec * streams,Condition condition)
```

AST · строки 286–292

```
287 Объявляет — auto iter(std::remove_if(streams->begin(), streams->end(), condition));
288 Если (iter == streams->end())
289   Возвращает false
290 Вызывает streams->erase(iter, streams->end())
291 Возвращает true
```

<a id="sym-2005304"></a>

## cricket::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 296 · function

```
bool cricket::RemoveStream(StreamParamsVec * streams,const StreamSelector & selector)
```

AST · строки 296–301

```
298 Возвращает RemoveStream(streams, [&selector](const StreamParams& sp) { return selector.Matches(sp); })
```

<a id="sym-2005305"></a>

## cricket::RemoveStream::__anon8b9ceb030602

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 298 · function

```
cricket::RemoveStream::__anon8b9ceb030602(const StreamParams& sp)
```

Лямбда AST · строки 298–300

```
298 Захват лямбды — [&selector]
299 Возвращает selector.Matches(sp)
```

<a id="sym-2005306"></a>

## cricket::RemoveStreamBySsrc

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 302 · function

```
bool cricket::RemoveStreamBySsrc(StreamParamsVec * streams,uint32_t ssrc)
```

AST · строки 302–305

```
303 Возвращает RemoveStream( streams, [&ssrc](const StreamParams& sp) { return sp.has_ssrc(ssrc); })
```

<a id="sym-2005307"></a>

## cricket::RemoveStreamBySsrc::__anon8b9ceb030702

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 304 · function

```
cricket::RemoveStreamBySsrc::__anon8b9ceb030702(const StreamParams& sp)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [&ssrc]
304 Возвращает sp.has_ssrc(ssrc)
```

<a id="sym-2005308"></a>

## cricket::RemoveStreamByIds

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 306 · function

```
bool cricket::RemoveStreamByIds(StreamParamsVec * streams,const std::string & id)
```

AST · строки 306–310

```
308 Возвращает RemoveStream(streams, [&id](const StreamParams& sp) { return sp.id == id; })
```

<a id="sym-2005309"></a>

## cricket::RemoveStreamByIds::__anon8b9ceb030802

Source/ThirdParty/WebRTC/5414/Include/media/base/stream_params.h, строка 309 · function

```
cricket::RemoveStreamByIds::__anon8b9ceb030802(const StreamParams& sp)
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [&id]
309 Возвращает sp.id == id
```

<a id="sym-2005310"></a>

## cricket::MakeVector

Source/ThirdParty/WebRTC/5414/Include/media/base/test_utils.h, строка 33 · function

```
std::vector<T> cricket::MakeVector(const T a[],size_t s)
```

AST · строки 33–35

```
34 Возвращает std::vector<T>(a, a + s)
```

<a id="sym-2005311"></a>

## cricket::ContainsMatchingCodec

Source/ThirdParty/WebRTC/5414/Include/media/base/test_utils.h, строка 40 · function

```
bool cricket::ContainsMatchingCodec(const std::vector<C> & codecs,const C & codec,const webrtc::FieldTrialsView * field_trials)
```

AST · строки 40–50

```
43 Объявляет — typename std::vector<C>::const_iterator it;
44 Цикл — for (it = codecs.begin(); it != codecs.end(); ++it)
45   Если (it->Matches(codec, field_trials))
46     Возвращает true
49 Возвращает false
```

<a id="sym-2005312"></a>

## cricket::CreateSimStreamParams

Source/ThirdParty/WebRTC/5414/Include/media/base/test_utils.h, строка 53 · prototype

```
cricket::StreamParams cricket::CreateSimStreamParams(const std::string & cname,const std::vector<uint32_t> & ssrcs)
```

Комментарий исходника

```
Create Simulcast StreamParams with given `ssrcs` and `cname`.
```

<a id="sym-2005313"></a>

## cricket::CreateSimWithRtxStreamParams

Source/ThirdParty/WebRTC/5414/Include/media/base/test_utils.h, строка 57 · prototype

```
cricket::StreamParams cricket::CreateSimWithRtxStreamParams(const std::string & cname,const std::vector<uint32_t> & ssrcs,const std::vector<uint32_t> & rtx_ssrcs)
```

Комментарий исходника

```
Create Simulcast stream with given `ssrcs` and `rtx_ssrcs`.
The number of `rtx_ssrcs` must match number of `ssrcs`.
```

<a id="sym-2005314"></a>

## cricket::CreatePrimaryWithFecFrStreamParams

Source/ThirdParty/WebRTC/5414/Include/media/base/test_utils.h, строка 63 · prototype

```
cricket::StreamParams cricket::CreatePrimaryWithFecFrStreamParams(const std::string & cname,uint32_t primary_ssrc,uint32_t flexfec_ssrc)
```

Комментарий исходника

```
Create StreamParams with single primary SSRC and corresponding FlexFEC SSRC.
```

<a id="sym-2005315"></a>

## cricket::UnwrapTurnPacket

Source/ThirdParty/WebRTC/5414/Include/media/base/turn_utils.h, строка 23 · prototype

```
bool RTC_EXPORT cricket::UnwrapTurnPacket(const uint8_t * packet,size_t packet_size,size_t * content_position,size_t * content_size)
```

Комментарий исходника

```
Finds data location within a TURN Channel Message or TURN Send Indication
message.
```

<a id="sym-2005316"></a>

## cricket::VideoAdapter::VideoAdapter

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 35 · prototype

```
cricket::VideoAdapter::VideoAdapter()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается VideoAdapter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2005317"></a>

## cricket::VideoAdapter::VideoAdapter

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 38 · prototype

```
cricket::VideoAdapter::VideoAdapter(int source_resolution_alignment)
```

Комментарий исходника

```
The source requests output frames whose width and height are divisible
by `source_resolution_alignment`.
```

<a id="sym-2005318"></a>

## cricket::VideoAdapter::~VideoAdapter

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 39 · prototype

```
cricket::VideoAdapter::~VideoAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005319"></a>

## cricket::VideoAdapter::VideoAdapter

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 41 · prototype

```
cricket::VideoAdapter::VideoAdapter(const VideoAdapter &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005320"></a>

## cricket::VideoAdapter::operator =

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 42 · prototype

```
VideoAdapter & cricket::VideoAdapter::operator =(const VideoAdapter &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005321"></a>

## cricket::VideoAdapter::AdaptFrameResolution

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 48 · prototype

```
bool cricket::VideoAdapter::AdaptFrameResolution(int in_width,int in_height,int64_t in_timestamp_ns,int * cropped_width,int * cropped_height,int * out_width,int * out_height)
```

Комментарий исходника

```
Return the adapted resolution and cropping parameters given the
input resolution. The input frame should first be cropped, then
scaled to the final output resolution. Returns true if the frame
should be adapted, and false if it should be dropped.
```

<a id="sym-2005322"></a>

## cricket::VideoAdapter::OnOutputFormatRequest

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 65 · prototype

```
void cricket::VideoAdapter::OnOutputFormatRequest(const absl::optional<VideoFormat> & format)
```

Комментарий исходника

```
DEPRECATED. Please use OnOutputFormatRequest below.
TODO(asapersson): Remove this once it is no longer used.
Requests the output frame size and frame interval from
`AdaptFrameResolution` to not be larger than `format`. Also, the input
frame size will be cropped to match the requested aspect ratio. The
requested aspect ratio is orientation agnostic and will be adjusted to
maintain the input orientation, so it doesn't matter if e.g. 1280x720 or
720x1280 is requested.
Note: Should be called from the source only.
```

<a id="sym-2005323"></a>

## cricket::VideoAdapter::OnOutputFormatRequest

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 76 · prototype

```
void cricket::VideoAdapter::OnOutputFormatRequest(const absl::optional<std::pair<int,int>> & target_aspect_ratio,const absl::optional<int> & max_pixel_count,const absl::optional<int> & max_fps)
```

Комментарий исходника

```
Requests output frame size and frame interval from `AdaptFrameResolution`.
`target_aspect_ratio`: The input frame size will be cropped to match the
requested aspect ratio. The aspect ratio is orientation agnostic and will
be adjusted to maintain the input orientation (i.e. it doesn't matter if
e.g. <1280,720> or <720,1280> is requested).
`max_pixel_count`: The maximum output frame size.
`max_fps`: The maximum output framerate.
Note: Should be called from the source only.
```

<a id="sym-2005324"></a>

## cricket::VideoAdapter::OnOutputFormatRequest

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 85 · prototype

```
void cricket::VideoAdapter::OnOutputFormatRequest(const absl::optional<std::pair<int,int>> & target_landscape_aspect_ratio,const absl::optional<int> & max_landscape_pixel_count,const absl::optional<std::pair<int,int>> & target_portrait_aspect_ratio,const absl::optional<int> & max_portrait_pixel_count,const absl::optional<int> & max_fps)
```

Комментарий исходника

```
Same as above, but allows setting two different target aspect ratios
depending on incoming frame orientation. This gives more fine-grained
control and can e.g. be used to force landscape video to be cropped to
portrait video.
```

<a id="sym-2005325"></a>

## cricket::VideoAdapter::OnSinkWants

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 102 · prototype

```
void cricket::VideoAdapter::OnSinkWants(const rtc::VideoSinkWants & sink_wants)
```

Комментарий исходника

```
Requests the output frame size from `AdaptFrameResolution` to have as close
as possible to `sink_wants.target_pixel_count` pixels (if set)
but no more than `sink_wants.max_pixel_count`.
`sink_wants.max_framerate_fps` is essentially analogous to
`sink_wants.max_pixel_count`, but for framerate rather than resolution.
Set `sink_wants.max_pixel_count` and/or `sink_wants.max_framerate_fps` to
std::numeric_limit<int>::max() if no upper limit is desired.
The sink resolution alignment requirement is given by
`sink_wants.resolution_alignment`.
Note: Should be called from the sink only.
```

<a id="sym-2005326"></a>

## cricket::VideoAdapter::GetTargetPixels

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 107 · prototype

```
int cricket::VideoAdapter::GetTargetPixels() const
```

Комментарий исходника

```
Returns maximum image area, which shouldn't impose any adaptations.
Can return `numeric_limits<int>::max()` if no limit is set.
```

<a id="sym-2005327"></a>

## cricket::VideoAdapter::GetMaxFramerate

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 111 · prototype

```
float cricket::VideoAdapter::GetMaxFramerate() const
```

Комментарий исходника

```
Returns current frame-rate limit.
Can return `numeric_limits<float>::infinity()` if no limit is set.
```

<a id="sym-2005328"></a>

## cricket::VideoAdapter::DropFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 115 · prototype

```
bool cricket::VideoAdapter::DropFrame(int64_t in_timestamp_ns)
```

Комментарий исходника

```
Determine if frame should be dropped based on input fps and requested fps.
```

<a id="sym-2005329"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 117 · prototype

```
int frames_in_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005330"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 118 · prototype

```
int frames_out_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005331"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 119 · prototype

```
int frames_scaled_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005332"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 121 · prototype

```
int adaption_changes_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005333"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 122 · prototype

```
int previous_width_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005334"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 124 · prototype

```
int previous_height_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005335"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 132 · prototype

```
int resolution_alignment_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The currently applied resolution alignment, as given by the requirements:
- the fixed `source_resolution_alignment_`; and
- the latest `sink_wants.resolution_alignment`.
```

<a id="sym-2005336"></a>

## cricket::VideoAdapter::OutputFormatRequest::ToString

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 145 · prototype

```
std::string cricket::VideoAdapter::OutputFormatRequest::ToString() const
```

Комментарий исходника

```
For logging.
```

<a id="sym-2005337"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 148 · prototype

```
OutputFormatRequest output_format_request_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005338"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 149 · prototype

```
int resolution_request_target_pixel_count_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005339"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 150 · prototype

```
int resolution_request_max_pixel_count_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005340"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 151 · prototype

```
int max_framerate_request_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005341"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 162 · prototype

```
absl::optional<OutputFormatRequest> stashed_output_format_request_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005342"></a>

## cricket::VideoAdapter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_adapter.h, строка 164 · prototype

```
webrtc::FramerateController framerate_controller_ cricket::VideoAdapter::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005343"></a>

## rtc::VideoBroadcaster::VideoBroadcaster

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 33 · prototype

```
rtc::VideoBroadcaster::VideoBroadcaster()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005344"></a>

## rtc::VideoBroadcaster::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 40 · prototype

```
void rtc::VideoBroadcaster::AddOrUpdateSink(VideoSinkInterface<webrtc::VideoFrame> * sink,const VideoSinkWants & wants)
```

Комментарий исходника

```
Adds a new, or updates an already existing sink. If the sink is new and
ProcessConstraints has been called previously, the new sink's
OnConstraintsCalled method will be invoked with the most recent
constraints.
```

<a id="sym-2005345"></a>

## rtc::VideoBroadcaster::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 42 · prototype

```
void rtc::VideoBroadcaster::RemoveSink(VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005346"></a>

## rtc::VideoBroadcaster::frame_wanted

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 45 · prototype

```
bool rtc::VideoBroadcaster::frame_wanted() const
```

Комментарий исходника

```
Returns true if the next frame will be delivered to at least one sink.
```

<a id="sym-2005347"></a>

## rtc::VideoBroadcaster::wants

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 49 · prototype

```
VideoSinkWants rtc::VideoBroadcaster::wants() const
```

Комментарий исходника

```
Returns VideoSinkWants a source is requested to fulfill. They are
aggregated by all VideoSinkWants from all sinks.
```

<a id="sym-2005348"></a>

## rtc::VideoBroadcaster::OnFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 55 · prototype

```
void rtc::VideoBroadcaster::OnFrame(const webrtc::VideoFrame & frame)
```

Комментарий исходника

```
This method ensures that if a sink sets rotation_applied == true,
it will never receive a frame with pending rotation. Our caller
may pass in frames without precise synchronization with changes
to the VideoSinkWants.
```

<a id="sym-2005349"></a>

## rtc::VideoBroadcaster::OnDiscardedFrame

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 57 · prototype

```
void rtc::VideoBroadcaster::OnDiscardedFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005350"></a>

## rtc::VideoBroadcaster::ProcessConstraints

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 61 · prototype

```
void rtc::VideoBroadcaster::ProcessConstraints(const webrtc::VideoTrackSourceConstraints & constraints)
```

Комментарий исходника

```
Called on the network thread when constraints change. Forwards the
constraints to sinks added with AddOrUpdateSink via OnConstraintsChanged.
```

<a id="sym-2005351"></a>

## rtc::VideoBroadcaster::UpdateWants

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 65 · prototype

```
void rtc::VideoBroadcaster::UpdateWants()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005352"></a>

## rtc::VideoBroadcaster::GetBlackFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 66 · prototype

```
const rtc::scoped_refptr<webrtc::VideoFrameBuffer> & rtc::VideoBroadcaster::GetBlackFrameBuffer(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005353"></a>

## rtc::VideoBroadcaster::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 72 · prototype

```
VideoSinkWants current_wants_ rtc::VideoBroadcaster::RTC_GUARDED_BY(sinks_and_wants_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005354"></a>

## rtc::VideoBroadcaster::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 74 · prototype

```
bool previous_frame_sent_to_all_sinks_ rtc::VideoBroadcaster::RTC_GUARDED_BY(sinks_and_wants_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005355"></a>

## rtc::VideoBroadcaster::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/base/video_broadcaster.h, строка 77 · prototype

```
absl::optional<webrtc::VideoTrackSourceConstraints> last_constraints_ rtc::VideoBroadcaster::RTC_GUARDED_BY(sinks_and_wants_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005356"></a>

## cricket::CanonicalFourCC

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 118 · prototype

```
uint32_t cricket::CanonicalFourCC(uint32_t fourcc)
```

Комментарий исходника

```
Converts fourcc aliases into canonical ones.
```

<a id="sym-2005357"></a>

## cricket::GetFourccName

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 121 · function

```
std::string cricket::GetFourccName(uint32_t fourcc)
```

AST · строки 121–128

```
122 Объявляет — std::string name;
123 Вызывает name.push_back(static_cast<char>(fourcc & 0xFF))
124 Вызывает name.push_back(static_cast<char>((fourcc >> 8) & 0xFF))
125 Вызывает name.push_back(static_cast<char>((fourcc >> 16) & 0xFF))
126 Вызывает name.push_back(static_cast<char>((fourcc >> 24) & 0xFF))
127 Возвращает name
```

<a id="sym-2005358"></a>

## cricket::VideoFormat::VideoFormat

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 146 · function

```
cricket::VideoFormat::VideoFormat()
```

Передаёт управление Construct с аргументами 0, 0, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 146–146

```
146 Вызывает Construct(0, 0, 0, 0)
```

<a id="sym-2005359"></a>

## cricket::VideoFormat::VideoFormat

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 148 · function

```
cricket::VideoFormat::VideoFormat(int w,int h,int64_t interval_ns,uint32_t cc)
```

Передаёт управление Construct с аргументами w, h, interval_ns, cc. Сам вызов записан как отдельная инструкция.

AST · строки 148–150

```
149 Вызывает Construct(w, h, interval_ns, cc)
```

<a id="sym-2005360"></a>

## cricket::VideoFormat::VideoFormat

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 152 · function

```
cricket::VideoFormat::VideoFormat(const VideoFormatPod & format)
```

Передаёт управление Construct с аргументами format.width, format.height, format.interval, format.fourcc. Сам вызов записан как отдельная инструкция.

AST · строки 152–154

```
153 Вызывает Construct(format.width, format.height, format.interval, format.fourcc)
```

<a id="sym-2005361"></a>

## cricket::VideoFormat::Construct

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 156 · function

```
void cricket::VideoFormat::Construct(int w,int h,int64_t interval_ns,uint32_t cc)
```

AST · строки 156–161

```
157 Записывает в width значение w
158 Записывает в height значение h
159 Записывает в interval значение interval_ns
160 Записывает в fourcc значение cc
```

<a id="sym-2005362"></a>

## cricket::VideoFormat::FpsToInterval

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 163 · function

```
int64_t cricket::VideoFormat::FpsToInterval(int fps)
```

AST · строки 163–165

```
164 Возвращает fps ? rtc::kNumNanosecsPerSec / fps : kMinimumInterval
```

<a id="sym-2005363"></a>

## cricket::VideoFormat::IntervalToFps

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 167 · function

```
int cricket::VideoFormat::IntervalToFps(int64_t interval)
```

AST · строки 167–172

```
168 Если (!interval)
169   Возвращает 0
171 Возвращает static_cast<int>(rtc::kNumNanosecsPerSec / interval)
```

<a id="sym-2005364"></a>

## cricket::VideoFormat::IntervalToFpsFloat

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 174 · function

```
float cricket::VideoFormat::IntervalToFpsFloat(int64_t interval)
```

AST · строки 174–180

```
175 Если (!interval)
176   Возвращает 0.f
178 Возвращает static_cast<float>(rtc::kNumNanosecsPerSec) / static_cast<float>(interval)
```

<a id="sym-2005365"></a>

## cricket::VideoFormat::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 182 · function

```
bool cricket::VideoFormat::operator ==(const VideoFormat & format) const
```

AST · строки 182–185

```
183 Возвращает width == format.width && height == format.height && interval == format.interval && fourcc == format.fourcc
```

<a id="sym-2005366"></a>

## cricket::VideoFormat::operator !=

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 187 · function

```
bool cricket::VideoFormat::operator !=(const VideoFormat & format) const
```

AST · строки 187–189

```
188 Возвращает !(*this == format)
```

<a id="sym-2005367"></a>

## cricket::VideoFormat::operator <

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 191 · function

```
bool cricket::VideoFormat::operator <(const VideoFormat & format) const
```

AST · строки 191–198

```
192 Возвращает (fourcc < format.fourcc) || (fourcc == format.fourcc && width < format.width) || (fourcc == format.fourcc && width == format.width && height < format.height) || (fourcc == format.fourcc && width == format.width && height == format.height && interval > format.interval)
```

<a id="sym-2005368"></a>

## cricket::VideoFormat::framerate

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 200 · function

```
int cricket::VideoFormat::framerate() const
```

Возвращает результат IntervalToFps с аргументами interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает IntervalToFps(interval)
```

<a id="sym-2005369"></a>

## cricket::VideoFormat::IsSize0x0

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 203 · function

```
bool cricket::VideoFormat::IsSize0x0() const
```

AST · строки 203–203

```
203 Возвращает 0 == width && 0 == height
```

<a id="sym-2005370"></a>

## cricket::VideoFormat::IsPixelRateLess

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 207 · function

```
bool cricket::VideoFormat::IsPixelRateLess(const VideoFormat & format) const
```

AST · строки 207–210

```
208 Возвращает width * height * framerate() < format.width * format.height * format.framerate()
```

<a id="sym-2005371"></a>

## cricket::VideoFormat::ToString

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 213 · prototype

```
std::string cricket::VideoFormat::ToString() const
```

Комментарий исходника

```
Get a string presentation in the form of "fourcc width x height x fps"
```

<a id="sym-2005372"></a>

## cricket::GreatestCommonDivisor

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 217 · prototype

```
int cricket::GreatestCommonDivisor(int a,int b)
```

Комментарий исходника

```
Returns the largest positive integer that divides both `a` and `b`.
```

<a id="sym-2005373"></a>

## cricket::LeastCommonMultiple

Source/ThirdParty/WebRTC/5414/Include/media/base/video_common.h, строка 220 · prototype

```
int cricket::LeastCommonMultiple(int a,int b)
```

Комментарий исходника

```
Returns the smallest positive integer that is divisible by both `a` and `b`.
```

<a id="sym-2005374"></a>

## rtc::VideoSourceBase::VideoSourceBase

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 30 · prototype

```
rtc::VideoSourceBase::VideoSourceBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005375"></a>

## rtc::VideoSourceBase::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 32 · prototype

```
void rtc::VideoSourceBase::AddOrUpdateSink(VideoSinkInterface<webrtc::VideoFrame> * sink,const VideoSinkWants & wants)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005376"></a>

## rtc::VideoSourceBase::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 34 · prototype

```
void rtc::VideoSourceBase::RemoveSink(VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005377"></a>

## rtc::VideoSourceBase::SinkPair::SinkPair

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 38 · function

```
rtc::VideoSourceBase::SinkPair::SinkPair(VideoSinkInterface<webrtc::VideoFrame> * sink,VideoSinkWants wants)
```

AST · строки 38–39

```
39 Инициализирует — : sink(sink), wants(wants)
39 Пустое тело функции.
```

<a id="sym-2005378"></a>

## rtc::VideoSourceBase::FindSinkPair

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 43 · prototype

```
SinkPair * rtc::VideoSourceBase::FindSinkPair(const VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005379"></a>

## rtc::VideoSourceBase::sink_pairs

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 45 · function

```
const std::vector<SinkPair> & rtc::VideoSourceBase::sink_pairs() const
```

Границы Ctags · строки 45–45

```
45 Возвращает sinks_
```

<a id="sym-2005380"></a>

## rtc::VideoSourceBaseGuarded::VideoSourceBaseGuarded

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 55 · prototype

```
rtc::VideoSourceBaseGuarded::VideoSourceBaseGuarded()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005381"></a>

## rtc::VideoSourceBaseGuarded::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 58 · prototype

```
void rtc::VideoSourceBaseGuarded::AddOrUpdateSink(VideoSinkInterface<webrtc::VideoFrame> * sink,const VideoSinkWants & wants)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005382"></a>

## rtc::VideoSourceBaseGuarded::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 60 · prototype

```
void rtc::VideoSourceBaseGuarded::RemoveSink(VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005383"></a>

## rtc::VideoSourceBaseGuarded::SinkPair::SinkPair

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 64 · function

```
rtc::VideoSourceBaseGuarded::SinkPair::SinkPair(VideoSinkInterface<webrtc::VideoFrame> * sink,VideoSinkWants wants)
```

AST · строки 64–65

```
65 Инициализирует — : sink(sink), wants(wants)
65 Пустое тело функции.
```

<a id="sym-2005384"></a>

## rtc::VideoSourceBaseGuarded::FindSinkPair

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 70 · prototype

```
SinkPair * rtc::VideoSourceBaseGuarded::FindSinkPair(const VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005385"></a>

## rtc::VideoSourceBaseGuarded::sink_pairs

Source/ThirdParty/WebRTC/5414/Include/media/base/video_source_base.h, строка 71 · prototype

```
const std::vector<SinkPair> & rtc::VideoSourceBaseGuarded::sink_pairs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005386"></a>

## webrtc::adm_helpers::Init

Source/ThirdParty/WebRTC/5414/Include/media/engine/adm_helpers.h, строка 20 · prototype

```
void webrtc::adm_helpers::Init(AudioDeviceModule * adm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005387"></a>

## webrtc::EncoderSimulcastProxy::EncoderSimulcastProxy

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 36 · prototype

```
webrtc::EncoderSimulcastProxy::EncoderSimulcastProxy(VideoEncoderFactory * factory,const SdpVideoFormat & format)
```

Вхождение вызова · строки 36–37

```
36 В теле другой функции вызывается EncoderSimulcastProxy(VideoEncoderFactory* factory, const SdpVideoFormat& format). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2005388"></a>

## webrtc::EncoderSimulcastProxy::Release

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 41 · prototype

```
int webrtc::EncoderSimulcastProxy::Release()
```

Комментарий исходника

```
Implements VideoEncoder.
```

<a id="sym-2005389"></a>

## webrtc::EncoderSimulcastProxy::SetFecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 42 · prototype

```
void webrtc::EncoderSimulcastProxy::SetFecControllerOverride(FecControllerOverride * fec_controller_override)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005390"></a>

## webrtc::EncoderSimulcastProxy::InitEncode

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 44 · prototype

```
int webrtc::EncoderSimulcastProxy::InitEncode(const VideoCodec * codec_settings,const VideoEncoder::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005391"></a>

## webrtc::EncoderSimulcastProxy::Encode

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 46 · prototype

```
int webrtc::EncoderSimulcastProxy::Encode(const VideoFrame & input_image,const std::vector<VideoFrameType> * frame_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005392"></a>

## webrtc::EncoderSimulcastProxy::RegisterEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 48 · prototype

```
int webrtc::EncoderSimulcastProxy::RegisterEncodeCompleteCallback(EncodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005393"></a>

## webrtc::EncoderSimulcastProxy::SetRates

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 49 · prototype

```
void webrtc::EncoderSimulcastProxy::SetRates(const RateControlParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005394"></a>

## webrtc::EncoderSimulcastProxy::OnPacketLossRateUpdate

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 50 · prototype

```
void webrtc::EncoderSimulcastProxy::OnPacketLossRateUpdate(float packet_loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005395"></a>

## webrtc::EncoderSimulcastProxy::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 51 · prototype

```
void webrtc::EncoderSimulcastProxy::OnRttUpdate(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005396"></a>

## webrtc::EncoderSimulcastProxy::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 52 · prototype

```
void webrtc::EncoderSimulcastProxy::OnLossNotification(const LossNotification & loss_notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005397"></a>

## webrtc::EncoderSimulcastProxy::GetEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/media/engine/encoder_simulcast_proxy.h, строка 53 · prototype

```
EncoderInfo webrtc::EncoderSimulcastProxy::GetEncoderInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005398"></a>

## webrtc::FakeVideoEncoderFactory::FakeVideoEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_video_codec_factory.h, строка 27 · prototype

```
webrtc::FakeVideoEncoderFactory::FakeVideoEncoderFactory()
```

Вхождение вызова · строки 27–27

```
27 В теле другой функции вызывается FakeVideoEncoderFactory(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2005399"></a>

## webrtc::FakeVideoEncoderFactory::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_video_codec_factory.h, строка 29 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::FakeVideoEncoderFactory::CreateVideoEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005400"></a>

## webrtc::FakeVideoEncoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_video_codec_factory.h, строка 32 · prototype

```
std::vector<SdpVideoFormat> webrtc::FakeVideoEncoderFactory::GetSupportedFormats() const
```

Комментарий исходника

```
VideoEncoderFactory implementation
```

<a id="sym-2005401"></a>

## webrtc::FakeVideoEncoderFactory::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_video_codec_factory.h, строка 33 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::FakeVideoEncoderFactory::CreateVideoEncoder(const SdpVideoFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005402"></a>

## webrtc::FakeVideoDecoderFactory::FakeVideoDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_video_codec_factory.h, строка 41 · prototype

```
webrtc::FakeVideoDecoderFactory::FakeVideoDecoderFactory()
```

Вхождение вызова · строки 41–41

```
41 В теле другой функции вызывается FakeVideoDecoderFactory(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2005403"></a>

## webrtc::FakeVideoDecoderFactory::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_video_codec_factory.h, строка 43 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::FakeVideoDecoderFactory::CreateVideoDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005404"></a>

## webrtc::FakeVideoDecoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_video_codec_factory.h, строка 46 · prototype

```
std::vector<SdpVideoFormat> webrtc::FakeVideoDecoderFactory::GetSupportedFormats() const
```

Комментарий исходника

```
VideoDecoderFactory implementation
```

<a id="sym-2005405"></a>

## webrtc::FakeVideoDecoderFactory::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_video_codec_factory.h, строка 47 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::FakeVideoDecoderFactory::CreateVideoDecoder(const SdpVideoFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005406"></a>

## cricket::FakeAudioSendStream::FakeAudioSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 53 · prototype

```
cricket::FakeAudioSendStream::FakeAudioSendStream(int id,const webrtc::AudioSendStream::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005407"></a>

## cricket::FakeAudioSendStream::id

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 56 · function

```
int cricket::FakeAudioSendStream::id() const
```

AST · строки 56–56

```
56 Возвращает id_
```

<a id="sym-2005408"></a>

## cricket::FakeAudioSendStream::GetConfig

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 57 · prototype

```
const webrtc::AudioSendStream::Config & cricket::FakeAudioSendStream::GetConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005409"></a>

## cricket::FakeAudioSendStream::SetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 58 · prototype

```
void cricket::FakeAudioSendStream::SetStats(const webrtc::AudioSendStream::Stats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005410"></a>

## cricket::FakeAudioSendStream::GetLatestTelephoneEvent

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 59 · prototype

```
TelephoneEvent cricket::FakeAudioSendStream::GetLatestTelephoneEvent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005411"></a>

## cricket::FakeAudioSendStream::IsSending

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 60 · function

```
bool cricket::FakeAudioSendStream::IsSending() const
```

AST · строки 60–60

```
60 Возвращает sending_
```

<a id="sym-2005412"></a>

## cricket::FakeAudioSendStream::muted

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 61 · function

```
bool cricket::FakeAudioSendStream::muted() const
```

AST · строки 61–61

```
61 Возвращает muted_
```

<a id="sym-2005413"></a>

## cricket::FakeAudioSendStream::Reconfigure

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 65 · prototype

```
void cricket::FakeAudioSendStream::Reconfigure(const webrtc::AudioSendStream::Config & config)
```

Комментарий исходника

```
webrtc::AudioSendStream implementation.
```

<a id="sym-2005414"></a>

## cricket::FakeAudioSendStream::Start

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 66 · function

```
void cricket::FakeAudioSendStream::Start()
```

Выполняет присваивание sending_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в sending_ значение true
```

<a id="sym-2005415"></a>

## cricket::FakeAudioSendStream::Stop

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 67 · function

```
void cricket::FakeAudioSendStream::Stop()
```

Выполняет присваивание sending_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в sending_ значение false
```

<a id="sym-2005416"></a>

## cricket::FakeAudioSendStream::SendAudioData

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 68 · function

```
void cricket::FakeAudioSendStream::SendAudioData(std::unique_ptr<webrtc::AudioFrame> audio_frame)
```

AST · строки 68–69

```
68 Пустое тело функции.
```

<a id="sym-2005417"></a>

## cricket::FakeAudioSendStream::SendTelephoneEvent

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 70 · prototype

```
bool cricket::FakeAudioSendStream::SendTelephoneEvent(int payload_type,int payload_frequency,int event,int duration_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005418"></a>

## cricket::FakeAudioSendStream::SetMuted

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 74 · prototype

```
void cricket::FakeAudioSendStream::SetMuted(bool muted)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005419"></a>

## cricket::FakeAudioSendStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 75 · prototype

```
webrtc::AudioSendStream::Stats cricket::FakeAudioSendStream::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005420"></a>

## cricket::FakeAudioSendStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 76 · prototype

```
webrtc::AudioSendStream::Stats cricket::FakeAudioSendStream::GetStats(bool has_remote_tracks) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005421"></a>

## cricket::FakeAudioReceiveStream::FakeAudioReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 90 · prototype

```
cricket::FakeAudioReceiveStream::FakeAudioReceiveStream(int id,const webrtc::AudioReceiveStreamInterface::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005422"></a>

## cricket::FakeAudioReceiveStream::id

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 94 · function

```
int cricket::FakeAudioReceiveStream::id() const
```

AST · строки 94–94

```
94 Возвращает id_
```

<a id="sym-2005423"></a>

## cricket::FakeAudioReceiveStream::GetConfig

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 95 · prototype

```
const webrtc::AudioReceiveStreamInterface::Config & cricket::FakeAudioReceiveStream::GetConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005424"></a>

## cricket::FakeAudioReceiveStream::SetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 96 · prototype

```
void cricket::FakeAudioReceiveStream::SetStats(const webrtc::AudioReceiveStreamInterface::Stats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005425"></a>

## cricket::FakeAudioReceiveStream::received_packets

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 97 · function

```
int cricket::FakeAudioReceiveStream::received_packets() const
```

AST · строки 97–97

```
97 Возвращает received_packets_
```

<a id="sym-2005426"></a>

## cricket::FakeAudioReceiveStream::VerifyLastPacket

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 98 · prototype

```
bool cricket::FakeAudioReceiveStream::VerifyLastPacket(const uint8_t * data,size_t length) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005427"></a>

## cricket::FakeAudioReceiveStream::sink

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 99 · function

```
const webrtc::AudioSinkInterface * cricket::FakeAudioReceiveStream::sink() const
```

AST · строки 99–99

```
99 Возвращает sink_
```

<a id="sym-2005428"></a>

## cricket::FakeAudioReceiveStream::gain

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 100 · function

```
float cricket::FakeAudioReceiveStream::gain() const
```

AST · строки 100–100

```
100 Возвращает gain_
```

<a id="sym-2005429"></a>

## cricket::FakeAudioReceiveStream::DeliverRtp

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 101 · prototype

```
bool cricket::FakeAudioReceiveStream::DeliverRtp(const uint8_t * packet,size_t length,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005430"></a>

## cricket::FakeAudioReceiveStream::started

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 102 · function

```
bool cricket::FakeAudioReceiveStream::started() const
```

AST · строки 102–102

```
102 Возвращает started_
```

<a id="sym-2005431"></a>

## cricket::FakeAudioReceiveStream::base_mininum_playout_delay_ms

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 103 · function

```
int cricket::FakeAudioReceiveStream::base_mininum_playout_delay_ms() const
```

AST · строки 103–105

```
104 Возвращает base_mininum_playout_delay_ms_
```

<a id="sym-2005432"></a>

## cricket::FakeAudioReceiveStream::SetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 107 · function

```
void cricket::FakeAudioReceiveStream::SetLocalSsrc(uint32_t local_ssrc)
```

Выполняет присваивание config_.rtp.local_ssrc из local_ssrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–109

```
108 Записывает в config_.rtp.local_ssrc значение local_ssrc
```

<a id="sym-2005433"></a>

## cricket::FakeAudioReceiveStream::SetSyncGroup

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 111 · function

```
void cricket::FakeAudioReceiveStream::SetSyncGroup(absl::string_view sync_group)
```

AST · строки 111–113

```
112 Записывает в config_.sync_group значение std::string(sync_group)
```

<a id="sym-2005434"></a>

## cricket::FakeAudioReceiveStream::transport_cc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 115 · function

```
bool cricket::FakeAudioReceiveStream::transport_cc() const
```

AST · строки 115–115

```
115 Возвращает config_.rtp.transport_cc
```

<a id="sym-2005435"></a>

## cricket::FakeAudioReceiveStream::SetTransportCc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 116 · function

```
void cricket::FakeAudioReceiveStream::SetTransportCc(bool transport_cc)
```

Выполняет присваивание config_.rtp.transport_cc из transport_cc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–118

```
117 Записывает в config_.rtp.transport_cc значение transport_cc
```

<a id="sym-2005436"></a>

## cricket::FakeAudioReceiveStream::remote_ssrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 119 · function

```
uint32_t cricket::FakeAudioReceiveStream::remote_ssrc() const
```

AST · строки 119–119

```
119 Возвращает config_.rtp.remote_ssrc
```

<a id="sym-2005437"></a>

## cricket::FakeAudioReceiveStream::Start

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 120 · function

```
void cricket::FakeAudioReceiveStream::Start()
```

Выполняет присваивание started_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в started_ значение true
```

<a id="sym-2005438"></a>

## cricket::FakeAudioReceiveStream::Stop

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 121 · function

```
void cricket::FakeAudioReceiveStream::Stop()
```

Выполняет присваивание started_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в started_ значение false
```

<a id="sym-2005439"></a>

## cricket::FakeAudioReceiveStream::IsRunning

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 122 · function

```
bool cricket::FakeAudioReceiveStream::IsRunning() const
```

AST · строки 122–122

```
122 Возвращает started_
```

<a id="sym-2005440"></a>

## cricket::FakeAudioReceiveStream::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 123 · prototype

```
void cricket::FakeAudioReceiveStream::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005441"></a>

## cricket::FakeAudioReceiveStream::SetDecoderMap

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 126 · prototype

```
void cricket::FakeAudioReceiveStream::SetDecoderMap(std::map<int,webrtc::SdpAudioFormat> decoder_map)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005442"></a>

## cricket::FakeAudioReceiveStream::SetNackHistory

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 128 · prototype

```
void cricket::FakeAudioReceiveStream::SetNackHistory(int history_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005443"></a>

## cricket::FakeAudioReceiveStream::SetNonSenderRttMeasurement

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 129 · prototype

```
void cricket::FakeAudioReceiveStream::SetNonSenderRttMeasurement(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005444"></a>

## cricket::FakeAudioReceiveStream::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 130 · prototype

```
void cricket::FakeAudioReceiveStream::SetFrameDecryptor(rtc::scoped_refptr<webrtc::FrameDecryptorInterface> frame_decryptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005445"></a>

## cricket::FakeAudioReceiveStream::SetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 132 · prototype

```
void cricket::FakeAudioReceiveStream::SetRtpExtensions(std::vector<webrtc::RtpExtension> extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005446"></a>

## cricket::FakeAudioReceiveStream::GetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 133 · prototype

```
const std::vector<webrtc::RtpExtension> & cricket::FakeAudioReceiveStream::GetRtpExtensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005447"></a>

## cricket::FakeAudioReceiveStream::GetRtpExtensionMap

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 134 · prototype

```
webrtc::RtpHeaderExtensionMap cricket::FakeAudioReceiveStream::GetRtpExtensionMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005448"></a>

## cricket::FakeAudioReceiveStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 136 · prototype

```
webrtc::AudioReceiveStreamInterface::Stats cricket::FakeAudioReceiveStream::GetStats(bool get_and_clear_legacy_stats) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005449"></a>

## cricket::FakeAudioReceiveStream::SetSink

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 138 · prototype

```
void cricket::FakeAudioReceiveStream::SetSink(webrtc::AudioSinkInterface * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005450"></a>

## cricket::FakeAudioReceiveStream::SetGain

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 139 · prototype

```
void cricket::FakeAudioReceiveStream::SetGain(float gain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005451"></a>

## cricket::FakeAudioReceiveStream::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 140 · function

```
bool cricket::FakeAudioReceiveStream::SetBaseMinimumPlayoutDelayMs(int delay_ms)
```

AST · строки 140–143

```
141 Записывает в base_mininum_playout_delay_ms_ значение delay_ms
142 Возвращает true
```

<a id="sym-2005452"></a>

## cricket::FakeAudioReceiveStream::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 144 · function

```
int cricket::FakeAudioReceiveStream::GetBaseMinimumPlayoutDelayMs() const
```

AST · строки 144–146

```
145 Возвращает base_mininum_playout_delay_ms_
```

<a id="sym-2005453"></a>

## cricket::FakeAudioReceiveStream::GetSources

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 147 · function

```
std::vector<webrtc::RtpSource> cricket::FakeAudioReceiveStream::GetSources() const
```

AST · строки 147–149

```
148 Возвращает std::vector<webrtc::RtpSource>()
```

<a id="sym-2005454"></a>

## cricket::FakeVideoSendStream::FakeVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 167 · prototype

```
cricket::FakeVideoSendStream::FakeVideoSendStream(webrtc::VideoSendStream::Config config,webrtc::VideoEncoderConfig encoder_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005455"></a>

## cricket::FakeVideoSendStream::GetConfig

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 170 · prototype

```
const webrtc::VideoSendStream::Config & cricket::FakeVideoSendStream::GetConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005456"></a>

## cricket::FakeVideoSendStream::GetEncoderConfig

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 171 · prototype

```
const webrtc::VideoEncoderConfig & cricket::FakeVideoSendStream::GetEncoderConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005457"></a>

## cricket::FakeVideoSendStream::GetVideoStreams

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 172 · prototype

```
const std::vector<webrtc::VideoStream> & cricket::FakeVideoSendStream::GetVideoStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005458"></a>

## cricket::FakeVideoSendStream::IsSending

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 174 · prototype

```
bool cricket::FakeVideoSendStream::IsSending() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 207](symbols-2006.md#sym-2005477)

<a id="sym-2005459"></a>

## cricket::FakeVideoSendStream::GetVp8Settings

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 175 · prototype

```
bool cricket::FakeVideoSendStream::GetVp8Settings(webrtc::VideoCodecVP8 * settings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005460"></a>

## cricket::FakeVideoSendStream::GetVp9Settings

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 176 · prototype

```
bool cricket::FakeVideoSendStream::GetVp9Settings(webrtc::VideoCodecVP9 * settings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005461"></a>

## cricket::FakeVideoSendStream::GetH264Settings

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 177 · prototype

```
bool cricket::FakeVideoSendStream::GetH264Settings(webrtc::VideoCodecH264 * settings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005462"></a>

## cricket::FakeVideoSendStream::GetNumberOfSwappedFrames

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 179 · prototype

```
int cricket::FakeVideoSendStream::GetNumberOfSwappedFrames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005463"></a>

## cricket::FakeVideoSendStream::GetLastWidth

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 180 · prototype

```
int cricket::FakeVideoSendStream::GetLastWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005464"></a>

## cricket::FakeVideoSendStream::GetLastHeight

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 181 · prototype

```
int cricket::FakeVideoSendStream::GetLastHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005465"></a>

## cricket::FakeVideoSendStream::GetLastTimestamp

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 182 · prototype

```
int64_t cricket::FakeVideoSendStream::GetLastTimestamp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005466"></a>

## cricket::FakeVideoSendStream::SetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 183 · prototype

```
void cricket::FakeVideoSendStream::SetStats(const webrtc::VideoSendStream::Stats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005467"></a>

## cricket::FakeVideoSendStream::num_encoder_reconfigurations

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 184 · function

```
int cricket::FakeVideoSendStream::num_encoder_reconfigurations() const
```

AST · строки 184–186

```
185 Возвращает num_encoder_reconfigurations_
```

<a id="sym-2005468"></a>

## cricket::FakeVideoSendStream::resolution_scaling_enabled

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 188 · function

```
bool cricket::FakeVideoSendStream::resolution_scaling_enabled() const
```

AST · строки 188–190

```
189 Возвращает resolution_scaling_enabled_
```

<a id="sym-2005469"></a>

## cricket::FakeVideoSendStream::framerate_scaling_enabled

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 191 · function

```
bool cricket::FakeVideoSendStream::framerate_scaling_enabled() const
```

AST · строки 191–191

```
191 Возвращает framerate_scaling_enabled_
```

<a id="sym-2005470"></a>

## cricket::FakeVideoSendStream::InjectVideoSinkWants

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 192 · prototype

```
void cricket::FakeVideoSendStream::InjectVideoSinkWants(const rtc::VideoSinkWants & wants)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005471"></a>

## cricket::FakeVideoSendStream::source

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 194 · function

```
rtc::VideoSourceInterface<webrtc::VideoFrame> * cricket::FakeVideoSendStream::source() const
```

AST · строки 194–196

```
195 Возвращает source_
```

<a id="sym-2005472"></a>

## cricket::FakeVideoSendStream::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 197 · function

```
void cricket::FakeVideoSendStream::GenerateKeyFrame(const std::vector<std::string> & rids)
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-2005473"></a>

## cricket::FakeVideoSendStream::OnFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 201 · prototype

```
void cricket::FakeVideoSendStream::OnFrame(const webrtc::VideoFrame & frame)
```

Комментарий исходника

```
rtc::VideoSinkInterface<VideoFrame> implementation.
```

<a id="sym-2005474"></a>

## cricket::FakeVideoSendStream::UpdateActiveSimulcastLayers

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 204 · prototype

```
void cricket::FakeVideoSendStream::UpdateActiveSimulcastLayers(std::vector<bool> active_layers)
```

Комментарий исходника

```
webrtc::VideoSendStream implementation.
```

<a id="sym-2005475"></a>

## cricket::FakeVideoSendStream::Start

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 205 · prototype

```
void cricket::FakeVideoSendStream::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005476"></a>

## cricket::FakeVideoSendStream::Stop

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 206 · prototype

```
void cricket::FakeVideoSendStream::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005477"></a>

## cricket::FakeVideoSendStream::started

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 207 · function

```
bool cricket::FakeVideoSendStream::started()
```

Возвращает результат IsSending без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает IsSending()
```

<a id="sym-2005478"></a>

## cricket::FakeVideoSendStream::AddAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 208 · prototype

```
void cricket::FakeVideoSendStream::AddAdaptationResource(rtc::scoped_refptr<webrtc::Resource> resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005479"></a>

## cricket::FakeVideoSendStream::GetAdaptationResources

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 210 · prototype

```
std::vector<rtc::scoped_refptr<webrtc::Resource>> cricket::FakeVideoSendStream::GetAdaptationResources()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005480"></a>

## cricket::FakeVideoSendStream::SetSource

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 212 · prototype

```
void cricket::FakeVideoSendStream::SetSource(rtc::VideoSourceInterface<webrtc::VideoFrame> * source,const webrtc::DegradationPreference & degradation_preference)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005481"></a>

## cricket::FakeVideoSendStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 215 · prototype

```
webrtc::VideoSendStream::Stats cricket::FakeVideoSendStream::GetStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005482"></a>

## cricket::FakeVideoSendStream::ReconfigureVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 216 · prototype

```
void cricket::FakeVideoSendStream::ReconfigureVideoEncoder(webrtc::VideoEncoderConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005483"></a>

## cricket::FakeVideoReceiveStream::FakeVideoReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 242 · prototype

```
cricket::FakeVideoReceiveStream::FakeVideoReceiveStream(webrtc::VideoReceiveStreamInterface::Config config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005484"></a>

## cricket::FakeVideoReceiveStream::GetConfig

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 245 · prototype

```
const webrtc::VideoReceiveStreamInterface::Config & cricket::FakeVideoReceiveStream::GetConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005485"></a>

## cricket::FakeVideoReceiveStream::IsReceiving

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 247 · prototype

```
bool cricket::FakeVideoReceiveStream::IsReceiving() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005486"></a>

## cricket::FakeVideoReceiveStream::InjectFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 249 · prototype

```
void cricket::FakeVideoReceiveStream::InjectFrame(const webrtc::VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005487"></a>

## cricket::FakeVideoReceiveStream::SetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 251 · prototype

```
void cricket::FakeVideoReceiveStream::SetStats(const webrtc::VideoReceiveStreamInterface::Stats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005488"></a>

## cricket::FakeVideoReceiveStream::GetSources

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 253 · function

```
std::vector<webrtc::RtpSource> cricket::FakeVideoReceiveStream::GetSources() const
```

AST · строки 253–255

```
254 Возвращает std::vector<webrtc::RtpSource>()
```

<a id="sym-2005489"></a>

## cricket::FakeVideoReceiveStream::base_mininum_playout_delay_ms

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 257 · function

```
int cricket::FakeVideoReceiveStream::base_mininum_playout_delay_ms() const
```

AST · строки 257–259

```
258 Возвращает base_mininum_playout_delay_ms_
```

<a id="sym-2005490"></a>

## cricket::FakeVideoReceiveStream::SetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 261 · function

```
void cricket::FakeVideoReceiveStream::SetLocalSsrc(uint32_t local_ssrc)
```

Выполняет присваивание config_.rtp.local_ssrc из local_ssrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–263

```
262 Записывает в config_.rtp.local_ssrc значение local_ssrc
```

<a id="sym-2005491"></a>

## cricket::FakeVideoReceiveStream::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 265 · function

```
void cricket::FakeVideoReceiveStream::SetFrameDecryptor(rtc::scoped_refptr<webrtc::FrameDecryptorInterface> frame_decryptor)
```

AST · строки 265–266

```
266 Пустое тело функции.
```

<a id="sym-2005492"></a>

## cricket::FakeVideoReceiveStream::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 268 · function

```
void cricket::FakeVideoReceiveStream::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

AST · строки 268–270

```
270 Пустое тело функции.
```

<a id="sym-2005493"></a>

## cricket::FakeVideoReceiveStream::SetAndGetRecordingState

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 272 · function

```
RecordingState cricket::FakeVideoReceiveStream::SetAndGetRecordingState(RecordingState state,bool generate_key_frame)
```

Возвращает результат RecordingState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает RecordingState()
```

<a id="sym-2005494"></a>

## cricket::FakeVideoReceiveStream::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 276 · function

```
void cricket::FakeVideoReceiveStream::GenerateKeyFrame()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-2005495"></a>

## cricket::FakeVideoReceiveStream::SetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 279 · prototype

```
void cricket::FakeVideoReceiveStream::SetRtpExtensions(std::vector<webrtc::RtpExtension> extensions)
```

Комментарий исходника

```
webrtc::VideoReceiveStreamInterface implementation.
```

<a id="sym-2005496"></a>

## cricket::FakeVideoReceiveStream::GetRtpExtensionMap

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 280 · prototype

```
webrtc::RtpHeaderExtensionMap cricket::FakeVideoReceiveStream::GetRtpExtensionMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005497"></a>

## cricket::FakeVideoReceiveStream::transport_cc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 281 · function

```
bool cricket::FakeVideoReceiveStream::transport_cc() const
```

AST · строки 281–281

```
281 Возвращает config_.rtp.transport_cc
```

<a id="sym-2005498"></a>

## cricket::FakeVideoReceiveStream::SetTransportCc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 282 · function

```
void cricket::FakeVideoReceiveStream::SetTransportCc(bool transport_cc)
```

Выполняет присваивание config_.rtp.transport_cc из transport_cc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–284

```
283 Записывает в config_.rtp.transport_cc значение transport_cc
```

<a id="sym-2005499"></a>

## cricket::FakeVideoReceiveStream::SetRtcpMode

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 285 · function

```
void cricket::FakeVideoReceiveStream::SetRtcpMode(webrtc::RtcpMode mode)
```

Выполняет присваивание config_.rtp.rtcp_mode из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 285–287

```
286 Записывает в config_.rtp.rtcp_mode значение mode
```

<a id="sym-2005500"></a>

## cricket::FakeVideoReceiveStream::SetFlexFecProtection

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 289 · function

```
void cricket::FakeVideoReceiveStream::SetFlexFecProtection(webrtc::RtpPacketSinkInterface * sink)
```

AST · строки 289–292

```
290 Записывает в config_.rtp.packet_sink_ значение sink
291 Записывает в config_.rtp.protected_by_flexfec значение (sink != nullptr)
```

<a id="sym-2005501"></a>

## cricket::FakeVideoReceiveStream::SetLossNotificationEnabled

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 294 · function

```
void cricket::FakeVideoReceiveStream::SetLossNotificationEnabled(bool enabled)
```

Выполняет присваивание config_.rtp.lntf.enabled из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 294–296

```
295 Записывает в config_.rtp.lntf.enabled значение enabled
```

<a id="sym-2005502"></a>

## cricket::FakeVideoReceiveStream::SetNackHistory

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 298 · function

```
void cricket::FakeVideoReceiveStream::SetNackHistory(webrtc::TimeDelta history)
```

AST · строки 298–300

```
299 Записывает в config_.rtp.nack.rtp_history_ms значение history.ms()
```

<a id="sym-2005503"></a>

## cricket::FakeVideoReceiveStream::SetProtectionPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 302 · function

```
void cricket::FakeVideoReceiveStream::SetProtectionPayloadTypes(int red_payload_type,int ulpfec_payload_type)
```

AST · строки 302–306

```
304 Записывает в config_.rtp.red_payload_type значение red_payload_type
305 Записывает в config_.rtp.ulpfec_payload_type значение ulpfec_payload_type
```

<a id="sym-2005504"></a>

## cricket::FakeVideoReceiveStream::SetRtcpXr

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 308 · function

```
void cricket::FakeVideoReceiveStream::SetRtcpXr(Config::Rtp::RtcpXr rtcp_xr)
```

Выполняет присваивание config_.rtp.rtcp_xr из rtcp_xr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–310

```
309 Записывает в config_.rtp.rtcp_xr значение rtcp_xr
```

<a id="sym-2005505"></a>

## cricket::FakeVideoReceiveStream::SetAssociatedPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 312 · function

```
void cricket::FakeVideoReceiveStream::SetAssociatedPayloadTypes(std::map<int,int> associated_payload_types)
```

AST · строки 312–315

```
313 Записывает в config_.rtp.rtx_associated_payload_types значение std::move(associated_payload_types)
```

<a id="sym-2005506"></a>

## cricket::FakeVideoReceiveStream::Start

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 317 · prototype

```
void cricket::FakeVideoReceiveStream::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005507"></a>

## cricket::FakeVideoReceiveStream::Stop

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 318 · prototype

```
void cricket::FakeVideoReceiveStream::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005508"></a>

## cricket::FakeVideoReceiveStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 320 · prototype

```
webrtc::VideoReceiveStreamInterface::Stats cricket::FakeVideoReceiveStream::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005509"></a>

## cricket::FakeVideoReceiveStream::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 322 · function

```
bool cricket::FakeVideoReceiveStream::SetBaseMinimumPlayoutDelayMs(int delay_ms)
```

AST · строки 322–325

```
323 Записывает в base_mininum_playout_delay_ms_ значение delay_ms
324 Возвращает true
```

<a id="sym-2005510"></a>

## cricket::FakeVideoReceiveStream::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 327 · function

```
int cricket::FakeVideoReceiveStream::GetBaseMinimumPlayoutDelayMs() const
```

AST · строки 327–329

```
328 Возвращает base_mininum_playout_delay_ms_
```

<a id="sym-2005511"></a>

## cricket::FakeFlexfecReceiveStream::FakeFlexfecReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 341 · prototype

```
cricket::FakeFlexfecReceiveStream::FakeFlexfecReceiveStream(const webrtc::FlexfecReceiveStream::Config config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005512"></a>

## cricket::FakeFlexfecReceiveStream::SetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 344 · function

```
void cricket::FakeFlexfecReceiveStream::SetLocalSsrc(uint32_t local_ssrc)
```

Выполняет присваивание config_.rtp.local_ssrc из local_ssrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–346

```
345 Записывает в config_.rtp.local_ssrc значение local_ssrc
```

<a id="sym-2005513"></a>

## cricket::FakeFlexfecReceiveStream::SetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 348 · prototype

```
void cricket::FakeFlexfecReceiveStream::SetRtpExtensions(std::vector<webrtc::RtpExtension> extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005514"></a>

## cricket::FakeFlexfecReceiveStream::GetRtpExtensionMap

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 349 · prototype

```
webrtc::RtpHeaderExtensionMap cricket::FakeFlexfecReceiveStream::GetRtpExtensionMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005515"></a>

## cricket::FakeFlexfecReceiveStream::transport_cc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 350 · function

```
bool cricket::FakeFlexfecReceiveStream::transport_cc() const
```

AST · строки 350–350

```
350 Возвращает config_.rtp.transport_cc
```

<a id="sym-2005516"></a>

## cricket::FakeFlexfecReceiveStream::SetTransportCc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 351 · function

```
void cricket::FakeFlexfecReceiveStream::SetTransportCc(bool transport_cc)
```

Выполняет присваивание config_.rtp.transport_cc из transport_cc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 351–353

```
352 Записывает в config_.rtp.transport_cc значение transport_cc
```

<a id="sym-2005517"></a>

## cricket::FakeFlexfecReceiveStream::SetRtcpMode

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 354 · function

```
void cricket::FakeFlexfecReceiveStream::SetRtcpMode(webrtc::RtcpMode mode)
```

Выполняет присваивание config_.rtcp_mode из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 354–354

```
354 Записывает в config_.rtcp_mode значение mode
```

<a id="sym-2005518"></a>

## cricket::FakeFlexfecReceiveStream::payload_type

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 356 · function

```
int cricket::FakeFlexfecReceiveStream::payload_type() const
```

AST · строки 356–356

```
356 Возвращает config_.payload_type
```

<a id="sym-2005519"></a>

## cricket::FakeFlexfecReceiveStream::SetPayloadType

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 357 · function

```
void cricket::FakeFlexfecReceiveStream::SetPayloadType(int payload_type)
```

Выполняет присваивание config_.payload_type из payload_type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–359

```
358 Записывает в config_.payload_type значение payload_type
```

<a id="sym-2005520"></a>

## cricket::FakeFlexfecReceiveStream::GetConfig

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 361 · prototype

```
const webrtc::FlexfecReceiveStream::Config & cricket::FakeFlexfecReceiveStream::GetConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005521"></a>

## cricket::FakeFlexfecReceiveStream::remote_ssrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 363 · function

```
uint32_t cricket::FakeFlexfecReceiveStream::remote_ssrc() const
```

AST · строки 363–363

```
363 Возвращает config_.rtp.remote_ssrc
```

<a id="sym-2005522"></a>

## cricket::FakeFlexfecReceiveStream::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 366 · prototype

```
void cricket::FakeFlexfecReceiveStream::OnRtpPacket(const webrtc::RtpPacketReceived & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005523"></a>

## cricket::FakeCall::FakeCall

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 373 · prototype

```
cricket::FakeCall::FakeCall(webrtc::test::ScopedKeyValueConfig * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005524"></a>

## cricket::FakeCall::FakeCall

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 374 · prototype

```
cricket::FakeCall::FakeCall(webrtc::TaskQueueBase * worker_thread,webrtc::TaskQueueBase * network_thread,webrtc::test::ScopedKeyValueConfig * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005525"></a>

## cricket::FakeCall::GetMockTransportControllerSend

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 379 · function

```
webrtc::MockRtpTransportControllerSend * cricket::FakeCall::GetMockTransportControllerSend()
```

Применяет унарный оператор & к transport_controller_send_ и возвращает результат.

AST · строки 379–381

```
380 Возвращает &transport_controller_send_
```

<a id="sym-2005526"></a>

## cricket::FakeCall::GetVideoSendStreams

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 383 · prototype

```
const std::vector<FakeVideoSendStream * > & cricket::FakeCall::GetVideoSendStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005527"></a>

## cricket::FakeCall::GetVideoReceiveStreams

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 384 · prototype

```
const std::vector<FakeVideoReceiveStream * > & cricket::FakeCall::GetVideoReceiveStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005528"></a>

## cricket::FakeCall::GetAudioSendStreams

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 386 · prototype

```
const std::vector<FakeAudioSendStream * > & cricket::FakeCall::GetAudioSendStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005529"></a>

## cricket::FakeCall::GetAudioSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 387 · prototype

```
const FakeAudioSendStream * cricket::FakeCall::GetAudioSendStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005530"></a>

## cricket::FakeCall::GetAudioReceiveStreams

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 388 · prototype

```
const std::vector<FakeAudioReceiveStream * > & cricket::FakeCall::GetAudioReceiveStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005531"></a>

## cricket::FakeCall::GetAudioReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 389 · prototype

```
const FakeAudioReceiveStream * cricket::FakeCall::GetAudioReceiveStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005532"></a>

## cricket::FakeCall::GetVideoReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 390 · prototype

```
const FakeVideoReceiveStream * cricket::FakeCall::GetVideoReceiveStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005533"></a>

## cricket::FakeCall::GetFlexfecReceiveStreams

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 392 · prototype

```
const std::vector<FakeFlexfecReceiveStream * > & cricket::FakeCall::GetFlexfecReceiveStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005534"></a>

## cricket::FakeCall::last_sent_packet

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 394 · function

```
rtc::SentPacket cricket::FakeCall::last_sent_packet() const
```

AST · строки 394–394

```
394 Возвращает last_sent_packet_
```

<a id="sym-2005535"></a>

## cricket::FakeCall::GetDeliveredPacketsForSsrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 395 · function

```
size_t cricket::FakeCall::GetDeliveredPacketsForSsrc(uint32_t ssrc) const
```

AST · строки 395–398

```
396 Объявляет — auto it = delivered_packets_by_ssrc_.find(ssrc);
397 Возвращает it != delivered_packets_by_ssrc_.end() ? it->second : 0u
```

<a id="sym-2005536"></a>

## cricket::FakeCall::last_sent_nonnegative_packet_id

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 402 · function

```
int cricket::FakeCall::last_sent_nonnegative_packet_id() const
```

AST · строки 402–404

```
403 Возвращает last_sent_nonnegative_packet_id_
```

<a id="sym-2005537"></a>

## cricket::FakeCall::GetNetworkState

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 406 · prototype

```
webrtc::NetworkState cricket::FakeCall::GetNetworkState(webrtc::MediaType media) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005538"></a>

## cricket::FakeCall::GetNumCreatedSendStreams

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 407 · prototype

```
int cricket::FakeCall::GetNumCreatedSendStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005539"></a>

## cricket::FakeCall::GetNumCreatedReceiveStreams

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 408 · prototype

```
int cricket::FakeCall::GetNumCreatedReceiveStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005540"></a>

## cricket::FakeCall::SetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 409 · prototype

```
void cricket::FakeCall::SetStats(const webrtc::Call::Stats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005541"></a>

## cricket::FakeCall::SetClientBitratePreferences

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 411 · function

```
void cricket::FakeCall::SetClientBitratePreferences(const webrtc::BitrateSettings & preferences)
```

AST · строки 411–412

```
412 Пустое тело функции.
```

<a id="sym-2005542"></a>

## cricket::FakeCall::SetFieldTrial

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 414 · function

```
void cricket::FakeCall::SetFieldTrial(const std::string & field_trial_string)
```

AST · строки 414–417

```
415 Записывает в trials_overrides_ значение std::make_unique<webrtc::test::ScopedKeyValueConfig>( *trials_, field_trial_string)
```

<a id="sym-2005543"></a>

## cricket::FakeCall::trials

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 419 · function

```
const webrtc::FieldTrialsView & cricket::FakeCall::trials() const
```

Границы Ctags · строки 419–419

```
419 Возвращает *trials_
```

<a id="sym-2005544"></a>

## cricket::FakeCall::CreateAudioSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 422 · prototype

```
webrtc::AudioSendStream * cricket::FakeCall::CreateAudioSendStream(const webrtc::AudioSendStream::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005545"></a>

## cricket::FakeCall::DestroyAudioSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 424 · prototype

```
void cricket::FakeCall::DestroyAudioSendStream(webrtc::AudioSendStream * send_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005546"></a>

## cricket::FakeCall::CreateAudioReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 426 · prototype

```
webrtc::AudioReceiveStreamInterface * cricket::FakeCall::CreateAudioReceiveStream(const webrtc::AudioReceiveStreamInterface::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005547"></a>

## cricket::FakeCall::DestroyAudioReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 428 · prototype

```
void cricket::FakeCall::DestroyAudioReceiveStream(webrtc::AudioReceiveStreamInterface * receive_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005548"></a>

## cricket::FakeCall::CreateVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 431 · prototype

```
webrtc::VideoSendStream * cricket::FakeCall::CreateVideoSendStream(webrtc::VideoSendStream::Config config,webrtc::VideoEncoderConfig encoder_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005549"></a>

## cricket::FakeCall::DestroyVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 434 · prototype

```
void cricket::FakeCall::DestroyVideoSendStream(webrtc::VideoSendStream * send_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005550"></a>

## cricket::FakeCall::CreateVideoReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 436 · prototype

```
webrtc::VideoReceiveStreamInterface * cricket::FakeCall::CreateVideoReceiveStream(webrtc::VideoReceiveStreamInterface::Config config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005551"></a>

## cricket::FakeCall::DestroyVideoReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 438 · prototype

```
void cricket::FakeCall::DestroyVideoReceiveStream(webrtc::VideoReceiveStreamInterface * receive_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005552"></a>

## cricket::FakeCall::CreateFlexfecReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 441 · prototype

```
webrtc::FlexfecReceiveStream * cricket::FakeCall::CreateFlexfecReceiveStream(const webrtc::FlexfecReceiveStream::Config config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005553"></a>

## cricket::FakeCall::DestroyFlexfecReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 443 · prototype

```
void cricket::FakeCall::DestroyFlexfecReceiveStream(webrtc::FlexfecReceiveStream * receive_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005554"></a>

## cricket::FakeCall::AddAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 446 · prototype

```
void cricket::FakeCall::AddAdaptationResource(rtc::scoped_refptr<webrtc::Resource> resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005555"></a>

## cricket::FakeCall::Receiver

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 449 · prototype

```
webrtc::PacketReceiver * cricket::FakeCall::Receiver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005556"></a>

## cricket::FakeCall::DeliverPacket

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 451 · prototype

```
DeliveryStatus cricket::FakeCall::DeliverPacket(webrtc::MediaType media_type,rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005557"></a>

## cricket::FakeCall::GetTransportControllerSend

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 455 · function

```
webrtc::RtpTransportControllerSendInterface * cricket::FakeCall::GetTransportControllerSend()
```

Применяет унарный оператор & к transport_controller_send_ и возвращает результат.

AST · строки 455–458

```
457 Возвращает &transport_controller_send_
```

<a id="sym-2005558"></a>

## cricket::FakeCall::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 460 · prototype

```
webrtc::Call::Stats cricket::FakeCall::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005559"></a>

## cricket::FakeCall::network_thread

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 462 · prototype

```
webrtc::TaskQueueBase * cricket::FakeCall::network_thread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005560"></a>

## cricket::FakeCall::worker_thread

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 463 · prototype

```
webrtc::TaskQueueBase * cricket::FakeCall::worker_thread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005561"></a>

## cricket::FakeCall::SignalChannelNetworkState

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 465 · prototype

```
void cricket::FakeCall::SignalChannelNetworkState(webrtc::MediaType media,webrtc::NetworkState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005562"></a>

## cricket::FakeCall::OnAudioTransportOverheadChanged

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 467 · prototype

```
void cricket::FakeCall::OnAudioTransportOverheadChanged(int transport_overhead_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005563"></a>

## cricket::FakeCall::OnLocalSsrcUpdated

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 469 · prototype

```
void cricket::FakeCall::OnLocalSsrcUpdated(webrtc::AudioReceiveStreamInterface & stream,uint32_t local_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005564"></a>

## cricket::FakeCall::OnLocalSsrcUpdated

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 471 · prototype

```
void cricket::FakeCall::OnLocalSsrcUpdated(webrtc::VideoReceiveStreamInterface & stream,uint32_t local_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005565"></a>

## cricket::FakeCall::OnLocalSsrcUpdated

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 473 · prototype

```
void cricket::FakeCall::OnLocalSsrcUpdated(webrtc::FlexfecReceiveStream & stream,uint32_t local_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005566"></a>

## cricket::FakeCall::OnUpdateSyncGroup

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 475 · prototype

```
void cricket::FakeCall::OnUpdateSyncGroup(webrtc::AudioReceiveStreamInterface & stream,absl::string_view sync_group)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005567"></a>

## cricket::FakeCall::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_call.h, строка 477 · prototype

```
void cricket::FakeCall::OnSentPacket(const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005568"></a>

## cricket::FakeWebRtcVideoDecoder::FakeWebRtcVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 44 · prototype

```
cricket::FakeWebRtcVideoDecoder::FakeWebRtcVideoDecoder(FakeWebRtcVideoDecoderFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005569"></a>

## cricket::FakeWebRtcVideoDecoder::~FakeWebRtcVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 45 · prototype

```
cricket::FakeWebRtcVideoDecoder::~FakeWebRtcVideoDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005570"></a>

## cricket::FakeWebRtcVideoDecoder::Configure

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 47 · prototype

```
bool cricket::FakeWebRtcVideoDecoder::Configure(const Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005571"></a>

## cricket::FakeWebRtcVideoDecoder::Decode

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 48 · prototype

```
int32_t cricket::FakeWebRtcVideoDecoder::Decode(const webrtc::EncodedImage &,bool,int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005572"></a>

## cricket::FakeWebRtcVideoDecoder::RegisterDecodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 49 · prototype

```
int32_t cricket::FakeWebRtcVideoDecoder::RegisterDecodeCompleteCallback(webrtc::DecodedImageCallback *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005573"></a>

## cricket::FakeWebRtcVideoDecoder::Release

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 51 · prototype

```
int32_t cricket::FakeWebRtcVideoDecoder::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005574"></a>

## cricket::FakeWebRtcVideoDecoder::GetNumFramesReceived

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 53 · prototype

```
int cricket::FakeWebRtcVideoDecoder::GetNumFramesReceived() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005575"></a>

## cricket::FakeWebRtcVideoDecoderFactory::FakeWebRtcVideoDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 63 · prototype

```
cricket::FakeWebRtcVideoDecoderFactory::FakeWebRtcVideoDecoderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005576"></a>

## cricket::FakeWebRtcVideoDecoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 65 · prototype

```
std::vector<webrtc::SdpVideoFormat> cricket::FakeWebRtcVideoDecoderFactory::GetSupportedFormats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005577"></a>

## cricket::FakeWebRtcVideoDecoderFactory::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 66 · prototype

```
std::unique_ptr<webrtc::VideoDecoder> cricket::FakeWebRtcVideoDecoderFactory::CreateVideoDecoder(const webrtc::SdpVideoFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005578"></a>

## cricket::FakeWebRtcVideoDecoderFactory::DecoderDestroyed

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 69 · prototype

```
void cricket::FakeWebRtcVideoDecoderFactory::DecoderDestroyed(FakeWebRtcVideoDecoder * decoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005579"></a>

## cricket::FakeWebRtcVideoDecoderFactory::AddSupportedVideoCodecType

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 70 · prototype

```
void cricket::FakeWebRtcVideoDecoderFactory::AddSupportedVideoCodecType(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005580"></a>

## cricket::FakeWebRtcVideoDecoderFactory::GetNumCreatedDecoders

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 71 · prototype

```
int cricket::FakeWebRtcVideoDecoderFactory::GetNumCreatedDecoders()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005581"></a>

## cricket::FakeWebRtcVideoDecoderFactory::decoders

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 72 · prototype

```
const std::vector<FakeWebRtcVideoDecoder * > & cricket::FakeWebRtcVideoDecoderFactory::decoders()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005582"></a>

## cricket::FakeWebRtcVideoEncoder::FakeWebRtcVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 83 · prototype

```
cricket::FakeWebRtcVideoEncoder::FakeWebRtcVideoEncoder(FakeWebRtcVideoEncoderFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005583"></a>

## cricket::FakeWebRtcVideoEncoder::~FakeWebRtcVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 84 · prototype

```
cricket::FakeWebRtcVideoEncoder::~FakeWebRtcVideoEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005584"></a>

## cricket::FakeWebRtcVideoEncoder::SetFecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 86 · prototype

```
void cricket::FakeWebRtcVideoEncoder::SetFecControllerOverride(webrtc::FecControllerOverride * fec_controller_override)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005585"></a>

## cricket::FakeWebRtcVideoEncoder::InitEncode

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 88 · prototype

```
int32_t cricket::FakeWebRtcVideoEncoder::InitEncode(const webrtc::VideoCodec * codecSettings,const VideoEncoder::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005586"></a>

## cricket::FakeWebRtcVideoEncoder::Encode

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 90 · prototype

```
int32_t cricket::FakeWebRtcVideoEncoder::Encode(const webrtc::VideoFrame & inputImage,const std::vector<webrtc::VideoFrameType> * frame_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005587"></a>

## cricket::FakeWebRtcVideoEncoder::RegisterEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 93 · prototype

```
int32_t cricket::FakeWebRtcVideoEncoder::RegisterEncodeCompleteCallback(webrtc::EncodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005588"></a>

## cricket::FakeWebRtcVideoEncoder::Release

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 95 · prototype

```
int32_t cricket::FakeWebRtcVideoEncoder::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005589"></a>

## cricket::FakeWebRtcVideoEncoder::SetRates

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 96 · prototype

```
void cricket::FakeWebRtcVideoEncoder::SetRates(const RateControlParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005590"></a>

## cricket::FakeWebRtcVideoEncoder::GetEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 97 · prototype

```
webrtc::VideoEncoder::EncoderInfo cricket::FakeWebRtcVideoEncoder::GetEncoderInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005591"></a>

## cricket::FakeWebRtcVideoEncoder::WaitForInitEncode

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 99 · prototype

```
bool cricket::FakeWebRtcVideoEncoder::WaitForInitEncode()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005592"></a>

## cricket::FakeWebRtcVideoEncoder::GetCodecSettings

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 100 · prototype

```
webrtc::VideoCodec cricket::FakeWebRtcVideoEncoder::GetCodecSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005593"></a>

## cricket::FakeWebRtcVideoEncoder::GetNumEncodedFrames

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 101 · prototype

```
int cricket::FakeWebRtcVideoEncoder::GetNumEncodedFrames()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005594"></a>

## cricket::FakeWebRtcVideoEncoder::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 106 · prototype

```
int num_frames_encoded_ cricket::FakeWebRtcVideoEncoder::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005595"></a>

## cricket::FakeWebRtcVideoEncoder::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 107 · prototype

```
webrtc::VideoCodec codec_settings_ cricket::FakeWebRtcVideoEncoder::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005596"></a>

## cricket::FakeWebRtcVideoEncoderFactory::FakeWebRtcVideoEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 114 · prototype

```
cricket::FakeWebRtcVideoEncoderFactory::FakeWebRtcVideoEncoderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005597"></a>

## cricket::FakeWebRtcVideoEncoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 116 · prototype

```
std::vector<webrtc::SdpVideoFormat> cricket::FakeWebRtcVideoEncoderFactory::GetSupportedFormats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005598"></a>

## cricket::FakeWebRtcVideoEncoderFactory::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 117 · prototype

```
std::unique_ptr<webrtc::VideoEncoder> cricket::FakeWebRtcVideoEncoderFactory::CreateVideoEncoder(const webrtc::SdpVideoFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005599"></a>

## cricket::FakeWebRtcVideoEncoderFactory::WaitForCreatedVideoEncoders

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 120 · prototype

```
bool cricket::FakeWebRtcVideoEncoderFactory::WaitForCreatedVideoEncoders(int num_encoders)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005600"></a>

## cricket::FakeWebRtcVideoEncoderFactory::EncoderDestroyed

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 121 · prototype

```
void cricket::FakeWebRtcVideoEncoderFactory::EncoderDestroyed(FakeWebRtcVideoEncoder * encoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005601"></a>

## cricket::FakeWebRtcVideoEncoderFactory::set_encoders_have_internal_sources

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 122 · prototype

```
void cricket::FakeWebRtcVideoEncoderFactory::set_encoders_have_internal_sources(bool internal_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005602"></a>

## cricket::FakeWebRtcVideoEncoderFactory::AddSupportedVideoCodec

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 123 · prototype

```
void cricket::FakeWebRtcVideoEncoderFactory::AddSupportedVideoCodec(const webrtc::SdpVideoFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005603"></a>

## cricket::FakeWebRtcVideoEncoderFactory::AddSupportedVideoCodecType

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 124 · prototype

```
void cricket::FakeWebRtcVideoEncoderFactory::AddSupportedVideoCodecType(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005604"></a>

## cricket::FakeWebRtcVideoEncoderFactory::GetNumCreatedEncoders

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 125 · prototype

```
int cricket::FakeWebRtcVideoEncoderFactory::GetNumCreatedEncoders()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005605"></a>

## cricket::FakeWebRtcVideoEncoderFactory::encoders

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 126 · prototype

```
const std::vector<FakeWebRtcVideoEncoder * > cricket::FakeWebRtcVideoEncoderFactory::encoders()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005606"></a>

## cricket::FakeWebRtcVideoEncoderFactory::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 132 · prototype

```
std::vector<FakeWebRtcVideoEncoder * > encoders_ cricket::FakeWebRtcVideoEncoderFactory::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005607"></a>

## cricket::FakeWebRtcVideoEncoderFactory::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/fake_webrtc_video_engine.h, строка 133 · prototype

```
int num_created_encoders_ cricket::FakeWebRtcVideoEncoderFactory::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005608"></a>

## webrtc::InternalDecoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/media/engine/internal_decoder_factory.h, строка 26 · prototype

```
std::vector<SdpVideoFormat> webrtc::InternalDecoderFactory::GetSupportedFormats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005609"></a>

## webrtc::InternalDecoderFactory::QueryCodecSupport

Source/ThirdParty/WebRTC/5414/Include/media/engine/internal_decoder_factory.h, строка 27 · prototype

```
CodecSupport webrtc::InternalDecoderFactory::QueryCodecSupport(const SdpVideoFormat & format,bool reference_scaling) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005610"></a>

## webrtc::InternalDecoderFactory::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/internal_decoder_factory.h, строка 29 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::InternalDecoderFactory::CreateVideoDecoder(const SdpVideoFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005611"></a>

## webrtc::InternalEncoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/media/engine/internal_encoder_factory.h, строка 24 · prototype

```
std::vector<SdpVideoFormat> webrtc::InternalEncoderFactory::GetSupportedFormats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005612"></a>

## webrtc::InternalEncoderFactory::QueryCodecSupport

Source/ThirdParty/WebRTC/5414/Include/media/engine/internal_encoder_factory.h, строка 25 · prototype

```
CodecSupport webrtc::InternalEncoderFactory::QueryCodecSupport(const SdpVideoFormat & format,absl::optional<std::string> scalability_mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005613"></a>

## webrtc::InternalEncoderFactory::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/internal_encoder_factory.h, строка 28 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::InternalEncoderFactory::CreateVideoEncoder(const SdpVideoFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005614"></a>

## webrtc::MultiplexEncoderFactory::MultiplexEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/media/engine/multiplex_codec_factory.h, строка 48 · prototype

```
webrtc::MultiplexEncoderFactory::MultiplexEncoderFactory(std::unique_ptr<VideoEncoderFactory> factory,bool supports_augmenting_data=false)
```

Комментарий исходника

```
`supports_augmenting_data` defines if the encoder would support augmenting
data. If set, the encoder expects to receive video frame buffers of type
AugmentedVideoFrameBuffer.
```

<a id="sym-2005615"></a>

## webrtc::MultiplexEncoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/media/engine/multiplex_codec_factory.h, строка 51 · prototype

```
std::vector<SdpVideoFormat> webrtc::MultiplexEncoderFactory::GetSupportedFormats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005616"></a>

## webrtc::MultiplexEncoderFactory::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/multiplex_codec_factory.h, строка 52 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::MultiplexEncoderFactory::CreateVideoEncoder(const SdpVideoFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005617"></a>

## webrtc::MultiplexDecoderFactory::MultiplexDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/media/engine/multiplex_codec_factory.h, строка 65 · prototype

```
webrtc::MultiplexDecoderFactory::MultiplexDecoderFactory(std::unique_ptr<VideoDecoderFactory> factory,bool supports_augmenting_data=false)
```

Комментарий исходника

```
`supports_augmenting_data` defines if the decoder would support augmenting
data. If set, the decoder is expected to output video frame buffers of type
AugmentedVideoFrameBuffer.
```

<a id="sym-2005618"></a>

## webrtc::MultiplexDecoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/media/engine/multiplex_codec_factory.h, строка 68 · prototype

```
std::vector<SdpVideoFormat> webrtc::MultiplexDecoderFactory::GetSupportedFormats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005619"></a>

## webrtc::MultiplexDecoderFactory::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/multiplex_codec_factory.h, строка 69 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::MultiplexDecoderFactory::CreateVideoDecoder(const SdpVideoFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005620"></a>

## cricket::NullWebRtcVideoEngine::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/null_webrtc_video_engine.h, строка 33 · function

```
std::vector<VideoCodec> cricket::NullWebRtcVideoEngine::send_codecs(bool) const
```

AST · строки 33–35

```
34 Возвращает std::vector<VideoCodec>()
```

<a id="sym-2005621"></a>

## cricket::NullWebRtcVideoEngine::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/null_webrtc_video_engine.h, строка 37 · function

```
std::vector<VideoCodec> cricket::NullWebRtcVideoEngine::recv_codecs(bool) const
```

AST · строки 37–39

```
38 Возвращает std::vector<VideoCodec>()
```

<a id="sym-2005622"></a>

## cricket::NullWebRtcVideoEngine::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/null_webrtc_video_engine.h, строка 40 · function

```
std::vector<VideoCodec> cricket::NullWebRtcVideoEngine::send_codecs() const
```

AST · строки 40–42

```
41 Возвращает std::vector<VideoCodec>()
```

<a id="sym-2005623"></a>

## cricket::NullWebRtcVideoEngine::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/null_webrtc_video_engine.h, строка 44 · function

```
std::vector<VideoCodec> cricket::NullWebRtcVideoEngine::recv_codecs() const
```

AST · строки 44–46

```
45 Возвращает std::vector<VideoCodec>()
```

<a id="sym-2005624"></a>

## cricket::NullWebRtcVideoEngine::GetRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/engine/null_webrtc_video_engine.h, строка 48 · function

```
std::vector<webrtc::RtpHeaderExtensionCapability> cricket::NullWebRtcVideoEngine::GetRtpHeaderExtensions() const
```

AST · строки 48–51

```
50 Возвращает {}
```

<a id="sym-2005625"></a>

## cricket::NullWebRtcVideoEngine::CreateMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/engine/null_webrtc_video_engine.h, строка 53 · function

```
VideoMediaChannel * cricket::NullWebRtcVideoEngine::CreateMediaChannel(webrtc::Call * call,const MediaConfig & config,const VideoOptions & options,const webrtc::CryptoOptions & crypto_options,webrtc::VideoBitrateAllocatorFactory * video_bitrate_allocator_factory)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–61

```
60 Возвращает nullptr
```

<a id="sym-2005626"></a>

## cricket::AudioCodecToSdpAudioFormat

Source/ThirdParty/WebRTC/5414/Include/media/engine/payload_type_mapper.h, строка 23 · prototype

```
webrtc::SdpAudioFormat cricket::AudioCodecToSdpAudioFormat(const AudioCodec & ac)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005627"></a>

## cricket::PayloadTypeMapper::PayloadTypeMapper

Source/ThirdParty/WebRTC/5414/Include/media/engine/payload_type_mapper.h, строка 27 · prototype

```
cricket::PayloadTypeMapper::PayloadTypeMapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005628"></a>

## cricket::PayloadTypeMapper::~PayloadTypeMapper

Source/ThirdParty/WebRTC/5414/Include/media/engine/payload_type_mapper.h, строка 28 · prototype

```
cricket::PayloadTypeMapper::~PayloadTypeMapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005629"></a>

## cricket::PayloadTypeMapper::GetMappingFor

Source/ThirdParty/WebRTC/5414/Include/media/engine/payload_type_mapper.h, строка 33 · prototype

```
absl::optional<int> cricket::PayloadTypeMapper::GetMappingFor(const webrtc::SdpAudioFormat & format)
```

Комментарий исходника

```
Finds the current payload type for `format` or assigns a new one, if no
current mapping exists. Will return an empty value if it was unable to
create a mapping, i.e. if all dynamic payload type ids have been used up.
```

<a id="sym-2005630"></a>

## cricket::PayloadTypeMapper::FindMappingFor

Source/ThirdParty/WebRTC/5414/Include/media/engine/payload_type_mapper.h, строка 37 · prototype

```
absl::optional<int> cricket::PayloadTypeMapper::FindMappingFor(const webrtc::SdpAudioFormat & format) const
```

Комментарий исходника

```
Finds the current payload type for `format`, if any. Returns an empty value
if no payload type mapping exists for the format.
```

<a id="sym-2005631"></a>

## cricket::PayloadTypeMapper::ToAudioCodec

Source/ThirdParty/WebRTC/5414/Include/media/engine/payload_type_mapper.h, строка 42 · prototype

```
absl::optional<AudioCodec> cricket::PayloadTypeMapper::ToAudioCodec(const webrtc::SdpAudioFormat & format)
```

Комментарий исходника

```
Like GetMappingFor, but fills in an AudioCodec structure with the necessary
information instead.
```

<a id="sym-2005632"></a>

## cricket::PayloadTypeMapper::SdpAudioFormatOrdering::operator ()

Source/ThirdParty/WebRTC/5414/Include/media/engine/payload_type_mapper.h, строка 46 · prototype

```
bool cricket::PayloadTypeMapper::SdpAudioFormatOrdering::operator ()(const webrtc::SdpAudioFormat & a,const webrtc::SdpAudioFormat & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005633"></a>

## webrtc::SimulcastEncoderAdapter::SimulcastEncoderAdapter

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 44 · prototype

```
webrtc::SimulcastEncoderAdapter::SimulcastEncoderAdapter(VideoEncoderFactory * primarty_factory,const SdpVideoFormat & format)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/11000): Remove when downstream usage is gone.
```

<a id="sym-2005634"></a>

## webrtc::SimulcastEncoderAdapter::SimulcastEncoderAdapter

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 49 · prototype

```
webrtc::SimulcastEncoderAdapter::SimulcastEncoderAdapter(VideoEncoderFactory * primary_factory,VideoEncoderFactory * fallback_factory,const SdpVideoFormat & format)
```

Комментарий исходника

```
`primary_factory` produces the first-choice encoders to use.
`fallback_factory`, if non-null, is used to create fallback encoder that
will be used if InitEncode() fails for the primary encoder.
```

<a id="sym-2005635"></a>

## webrtc::SimulcastEncoderAdapter::SetFecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 55 · prototype

```
void webrtc::SimulcastEncoderAdapter::SetFecControllerOverride(FecControllerOverride * fec_controller_override)
```

Комментарий исходника

```
Implements VideoEncoder.
```

<a id="sym-2005636"></a>

## webrtc::SimulcastEncoderAdapter::Release

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 57 · prototype

```
int webrtc::SimulcastEncoderAdapter::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005637"></a>

## webrtc::SimulcastEncoderAdapter::InitEncode

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 58 · prototype

```
int webrtc::SimulcastEncoderAdapter::InitEncode(const VideoCodec * codec_settings,const VideoEncoder::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005638"></a>

## webrtc::SimulcastEncoderAdapter::Encode

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 60 · prototype

```
int webrtc::SimulcastEncoderAdapter::Encode(const VideoFrame & input_image,const std::vector<VideoFrameType> * frame_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005639"></a>

## webrtc::SimulcastEncoderAdapter::RegisterEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 62 · prototype

```
int webrtc::SimulcastEncoderAdapter::RegisterEncodeCompleteCallback(EncodedImageCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005640"></a>

## webrtc::SimulcastEncoderAdapter::SetRates

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 63 · prototype

```
void webrtc::SimulcastEncoderAdapter::SetRates(const RateControlParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005641"></a>

## webrtc::SimulcastEncoderAdapter::OnPacketLossRateUpdate

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 64 · prototype

```
void webrtc::SimulcastEncoderAdapter::OnPacketLossRateUpdate(float packet_loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005642"></a>

## webrtc::SimulcastEncoderAdapter::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 65 · prototype

```
void webrtc::SimulcastEncoderAdapter::OnRttUpdate(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005643"></a>

## webrtc::SimulcastEncoderAdapter::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 66 · prototype

```
void webrtc::SimulcastEncoderAdapter::OnLossNotification(const LossNotification & loss_notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005644"></a>

## webrtc::SimulcastEncoderAdapter::GetEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 68 · prototype

```
EncoderInfo webrtc::SimulcastEncoderAdapter::GetEncoderInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005645"></a>

## webrtc::SimulcastEncoderAdapter::EncoderContext::EncoderContext

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 73 · prototype

```
webrtc::SimulcastEncoderAdapter::EncoderContext::EncoderContext(std::unique_ptr<VideoEncoder> encoder,bool prefer_temporal_support,VideoEncoder::EncoderInfo primary_info,VideoEncoder::EncoderInfo fallback_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005646"></a>

## webrtc::SimulcastEncoderAdapter::EncoderContext::operator =

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 77 · prototype

```
EncoderContext & webrtc::SimulcastEncoderAdapter::EncoderContext::operator =(EncoderContext &&)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005647"></a>

## webrtc::SimulcastEncoderAdapter::EncoderContext::encoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 79 · function

```
VideoEncoder & webrtc::SimulcastEncoderAdapter::EncoderContext::encoder()
```

Границы Ctags · строки 79–79

```
79 Возвращает *encoder_
```

<a id="sym-2005648"></a>

## webrtc::SimulcastEncoderAdapter::EncoderContext::prefer_temporal_support

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 80 · function

```
bool webrtc::SimulcastEncoderAdapter::EncoderContext::prefer_temporal_support()
```

AST · строки 80–80

```
80 Возвращает prefer_temporal_support_
```

<a id="sym-2005649"></a>

## webrtc::SimulcastEncoderAdapter::EncoderContext::Release

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 81 · prototype

```
void webrtc::SimulcastEncoderAdapter::EncoderContext::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005650"></a>

## webrtc::SimulcastEncoderAdapter::EncoderContext::PrimaryInfo

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 83 · function

```
const VideoEncoder::EncoderInfo & webrtc::SimulcastEncoderAdapter::EncoderContext::PrimaryInfo()
```

Границы Ctags · строки 83–83

```
83 Возвращает primary_info_
```

<a id="sym-2005651"></a>

## webrtc::SimulcastEncoderAdapter::EncoderContext::FallbackInfo

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 85 · function

```
const VideoEncoder::EncoderInfo & webrtc::SimulcastEncoderAdapter::EncoderContext::FallbackInfo()
```

Границы Ctags · строки 85–85

```
85 Возвращает fallback_info_
```

<a id="sym-2005652"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::StreamContext

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 96 · prototype

```
webrtc::SimulcastEncoderAdapter::StreamContext::StreamContext(SimulcastEncoderAdapter * parent,std::unique_ptr<EncoderContext> encoder_context,std::unique_ptr<FramerateController> framerate_controller,int stream_idx,uint16_t width,uint16_t height,bool send_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005653"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::StreamContext

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 103 · prototype

```
webrtc::SimulcastEncoderAdapter::StreamContext::StreamContext(StreamContext && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005654"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::operator =

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 104 · prototype

```
StreamContext & webrtc::SimulcastEncoderAdapter::StreamContext::operator =(StreamContext &&)
```

Явное объявление · строки 104–104

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005655"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::OnEncodedImage

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 107 · prototype

```
Result webrtc::SimulcastEncoderAdapter::StreamContext::OnEncodedImage(const EncodedImage & encoded_image,const CodecSpecificInfo * codec_specific_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005656"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::OnDroppedFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 110 · prototype

```
void webrtc::SimulcastEncoderAdapter::StreamContext::OnDroppedFrame(DropReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005657"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::encoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 112 · function

```
VideoEncoder & webrtc::SimulcastEncoderAdapter::StreamContext::encoder()
```

Возвращает результат encoder_context_->encoder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–112

```
112 Возвращает encoder_context_->encoder()
```

<a id="sym-2005658"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::encoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 113 · function

```
const VideoEncoder & webrtc::SimulcastEncoderAdapter::StreamContext::encoder() const
```

Возвращает результат encoder_context_->encoder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–113

```
113 Возвращает encoder_context_->encoder()
```

<a id="sym-2005659"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::stream_idx

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 114 · function

```
int webrtc::SimulcastEncoderAdapter::StreamContext::stream_idx() const
```

AST · строки 114–114

```
114 Возвращает stream_idx_
```

<a id="sym-2005660"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::width

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 115 · function

```
uint16_t webrtc::SimulcastEncoderAdapter::StreamContext::width() const
```

AST · строки 115–115

```
115 Возвращает width_
```

<a id="sym-2005661"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::height

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 116 · function

```
uint16_t webrtc::SimulcastEncoderAdapter::StreamContext::height() const
```

AST · строки 116–116

```
116 Возвращает height_
```

<a id="sym-2005662"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::is_keyframe_needed

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 117 · function

```
bool webrtc::SimulcastEncoderAdapter::StreamContext::is_keyframe_needed() const
```

AST · строки 117–119

```
118 Возвращает !is_paused_ && is_keyframe_needed_
```

<a id="sym-2005663"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::set_is_keyframe_needed

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 120 · function

```
void webrtc::SimulcastEncoderAdapter::StreamContext::set_is_keyframe_needed()
```

Выполняет присваивание is_keyframe_needed_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в is_keyframe_needed_ значение true
```

<a id="sym-2005664"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::is_paused

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 121 · function

```
bool webrtc::SimulcastEncoderAdapter::StreamContext::is_paused() const
```

AST · строки 121–121

```
121 Возвращает is_paused_
```

<a id="sym-2005665"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::set_is_paused

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 122 · function

```
void webrtc::SimulcastEncoderAdapter::StreamContext::set_is_paused(bool is_paused)
```

Выполняет присваивание is_paused_ из is_paused. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–122

```
122 Записывает в is_paused_ значение is_paused
```

<a id="sym-2005666"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::target_fps

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 123 · function

```
absl::optional<double> webrtc::SimulcastEncoderAdapter::StreamContext::target_fps() const
```

AST · строки 123–128

```
124 Возвращает framerate_controller_ == nullptr ? absl::nullopt : absl::optional<double>( framerate_controller_->GetMaxFramerate())
```

<a id="sym-2005667"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::ReleaseEncoderContext

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 130 · prototype

```
std::unique_ptr<EncoderContext> webrtc::SimulcastEncoderAdapter::StreamContext::ReleaseEncoderContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005668"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::OnKeyframe

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 131 · prototype

```
void webrtc::SimulcastEncoderAdapter::StreamContext::OnKeyframe(Timestamp timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005669"></a>

## webrtc::SimulcastEncoderAdapter::StreamContext::ShouldDropFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 132 · prototype

```
bool webrtc::SimulcastEncoderAdapter::StreamContext::ShouldDropFrame(Timestamp timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005670"></a>

## webrtc::SimulcastEncoderAdapter::Initialized

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 145 · prototype

```
bool webrtc::SimulcastEncoderAdapter::Initialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005671"></a>

## webrtc::SimulcastEncoderAdapter::DestroyStoredEncoders

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 147 · prototype

```
void webrtc::SimulcastEncoderAdapter::DestroyStoredEncoders()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005672"></a>

## webrtc::SimulcastEncoderAdapter::FetchOrCreateEncoderContext

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 152 · prototype

```
std::unique_ptr<EncoderContext> webrtc::SimulcastEncoderAdapter::FetchOrCreateEncoderContext(bool is_lowest_quality_stream) const
```

Комментарий исходника

```
This method creates encoder. May reuse previously created encoders from
`cached_encoder_contexts_`. It's const because it's used from
const GetEncoderInfo().
```

<a id="sym-2005673"></a>

## webrtc::SimulcastEncoderAdapter::MakeStreamCodec

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 155 · prototype

```
webrtc::VideoCodec webrtc::SimulcastEncoderAdapter::MakeStreamCodec(const webrtc::VideoCodec & codec,int stream_idx,uint32_t start_bitrate_kbps,bool is_lowest_quality_stream,bool is_highest_quality_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005674"></a>

## webrtc::SimulcastEncoderAdapter::OnEncodedImage

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 161 · prototype

```
EncodedImageCallback::Result webrtc::SimulcastEncoderAdapter::OnEncodedImage(size_t stream_idx,const EncodedImage & encoded_image,const CodecSpecificInfo * codec_specific_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005675"></a>

## webrtc::SimulcastEncoderAdapter::OnDroppedFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 166 · prototype

```
void webrtc::SimulcastEncoderAdapter::OnDroppedFrame(size_t stream_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005676"></a>

## webrtc::SimulcastEncoderAdapter::OverrideFromFieldTrial

Source/ThirdParty/WebRTC/5414/Include/media/engine/simulcast_encoder_adapter.h, строка 168 · prototype

```
void webrtc::SimulcastEncoderAdapter::OverrideFromFieldTrial(VideoEncoder::EncoderInfo * info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005677"></a>

## cricket::UnhandledPacketsBuffer::UnhandledPacketsBuffer

Source/ThirdParty/WebRTC/5414/Include/media/engine/unhandled_packets_buffer.h, строка 30 · prototype

```
cricket::UnhandledPacketsBuffer::UnhandledPacketsBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005678"></a>

## cricket::UnhandledPacketsBuffer::~UnhandledPacketsBuffer

Source/ThirdParty/WebRTC/5414/Include/media/engine/unhandled_packets_buffer.h, строка 31 · prototype

```
cricket::UnhandledPacketsBuffer::~UnhandledPacketsBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005679"></a>

## cricket::UnhandledPacketsBuffer::AddPacket

Source/ThirdParty/WebRTC/5414/Include/media/engine/unhandled_packets_buffer.h, строка 34 · prototype

```
void cricket::UnhandledPacketsBuffer::AddPacket(uint32_t ssrc,int64_t packet_time_us,rtc::CopyOnWriteBuffer packet)
```

Комментарий исходника

```
Store packet in buffer.
```

<a id="sym-2005680"></a>

## cricket::UnhandledPacketsBuffer::BackfillPackets

Source/ThirdParty/WebRTC/5414/Include/media/engine/unhandled_packets_buffer.h, строка 39 · prototype

```
void cricket::UnhandledPacketsBuffer::BackfillPackets(rtc::ArrayView<const uint32_t> ssrcs,std::function<void (uint32_t,int64_t,rtc::CopyOnWriteBuffer)> consumer)
```

Комментарий исходника

```
Feed all packets with `ssrcs` into `consumer`.
```

<a id="sym-2005681"></a>

## cricket::MediaEngineDependencies::MediaEngineDependencies

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine.h, строка 39 · prototype

```
cricket::MediaEngineDependencies::MediaEngineDependencies()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005682"></a>

## cricket::MediaEngineDependencies::MediaEngineDependencies

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine.h, строка 40 · prototype

```
cricket::MediaEngineDependencies::MediaEngineDependencies(const MediaEngineDependencies &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005683"></a>

## cricket::MediaEngineDependencies::MediaEngineDependencies

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine.h, строка 41 · prototype

```
cricket::MediaEngineDependencies::MediaEngineDependencies(MediaEngineDependencies &&)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005684"></a>

## cricket::MediaEngineDependencies::operator =

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine.h, строка 42 · prototype

```
MediaEngineDependencies & cricket::MediaEngineDependencies::operator =(const MediaEngineDependencies &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005685"></a>

## cricket::MediaEngineDependencies::operator =

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine.h, строка 43 · prototype

```
MediaEngineDependencies & cricket::MediaEngineDependencies::operator =(MediaEngineDependencies &&)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2005686"></a>

## cricket::MediaEngineDependencies::~MediaEngineDependencies

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine.h, строка 44 · prototype

```
cricket::MediaEngineDependencies::~MediaEngineDependencies()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005687"></a>

## cricket::CreateMediaEngine

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine.h, строка 63 · prototype

```
RTC_EXPORT std::unique_ptr<MediaEngineInterface> cricket::CreateMediaEngine(MediaEngineDependencies dependencies)
```

Комментарий исходника

```
CreateMediaEngine may be called on any thread, though the engine is
only expected to be used on one thread, internally called the "worker
thread". This is the thread Init must be called on.
```

<a id="sym-2005688"></a>

## cricket::ValidateRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine.h, строка 69 · prototype

```
bool cricket::ValidateRtpExtensions(rtc::ArrayView<const webrtc::RtpExtension> extennsions,rtc::ArrayView<const webrtc::RtpExtension> old_extensions)
```

Комментарий исходника

```
Verify that extension IDs are within 1-byte extension range and are not
overlapping, and that they form a legal change from previously registerd
extensions (if any).
```

<a id="sym-2005689"></a>

## cricket::FilterRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine.h, строка 76 · prototype

```
std::vector<webrtc::RtpExtension> cricket::FilterRtpExtensions(const std::vector<webrtc::RtpExtension> & extensions,bool (* supported)(absl::string_view),bool filter_redundant_extensions,const webrtc::FieldTrialsView & trials)
```

Комментарий исходника

```
Discard any extensions not validated by the 'supported' predicate. Duplicate
extensions are removed if 'filter_redundant_extensions' is set, and also any
mutually exclusive extensions (see implementation for details) are removed.
```

<a id="sym-2005690"></a>

## cricket::GetBitrateConfigForCodec

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine.h, строка 82 · prototype

```
webrtc::BitrateConstraints cricket::GetBitrateConfigForCodec(const Codec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005691"></a>

## webrtc::SetMediaEngineDefaults

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_media_engine_defaults.h, строка 20 · prototype

```
RTC_EXPORT void webrtc::SetMediaEngineDefaults(cricket::MediaEngineDependencies * deps)
```

Комментарий исходника

```
Sets required but null dependencies with default factories.
```

<a id="sym-2005692"></a>

## cricket::MergeInfoAboutOutboundRtpSubstreamsForTesting

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 60 · prototype

```
std::map<uint32_t,webrtc::VideoSendStream::StreamStats> cricket::MergeInfoAboutOutboundRtpSubstreamsForTesting(const std::map<uint32_t,webrtc::VideoSendStream::StreamStats> & substreams)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005693"></a>

## cricket::UnsignalledSsrcHandler::OnUnsignalledSsrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 69 · prototype

```
Action cricket::UnsignalledSsrcHandler::OnUnsignalledSsrc(WebRtcVideoChannel * channel,uint32_t ssrc,absl::optional<uint32_t> rtx_ssrc)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005694"></a>

## cricket::UnsignalledSsrcHandler::~UnsignalledSsrcHandler

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 72 · prototype

```
cricket::UnsignalledSsrcHandler::~UnsignalledSsrcHandler()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005695"></a>

## cricket::DefaultUnsignalledSsrcHandler::DefaultUnsignalledSsrcHandler

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 78 · prototype

```
cricket::DefaultUnsignalledSsrcHandler::DefaultUnsignalledSsrcHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005696"></a>

## cricket::DefaultUnsignalledSsrcHandler::OnUnsignalledSsrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 79 · prototype

```
Action cricket::DefaultUnsignalledSsrcHandler::OnUnsignalledSsrc(WebRtcVideoChannel * channel,uint32_t ssrc,absl::optional<uint32_t> rtx_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005697"></a>

## cricket::DefaultUnsignalledSsrcHandler::GetDefaultSink

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 83 · prototype

```
rtc::VideoSinkInterface<webrtc::VideoFrame> * cricket::DefaultUnsignalledSsrcHandler::GetDefaultSink() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005698"></a>

## cricket::DefaultUnsignalledSsrcHandler::SetDefaultSink

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 84 · prototype

```
void cricket::DefaultUnsignalledSsrcHandler::SetDefaultSink(WebRtcVideoChannel * channel,rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005699"></a>

## cricket::DefaultUnsignalledSsrcHandler::~DefaultUnsignalledSsrcHandler

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 87 · prototype

```
cricket::DefaultUnsignalledSsrcHandler::~DefaultUnsignalledSsrcHandler()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2005700"></a>

## cricket::WebRtcVideoEngine::WebRtcVideoEngine

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 98 · prototype

```
cricket::WebRtcVideoEngine::WebRtcVideoEngine(std::unique_ptr<webrtc::VideoEncoderFactory> video_encoder_factory,std::unique_ptr<webrtc::VideoDecoderFactory> video_decoder_factory,const webrtc::FieldTrialsView & trials)
```

Комментарий исходника

```
These video codec factories represents all video codecs, i.e. both software
and external hardware codecs.
```

<a id="sym-2005701"></a>

## cricket::WebRtcVideoEngine::CreateMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 105 · prototype

```
VideoMediaChannel * cricket::WebRtcVideoEngine::CreateMediaChannel(webrtc::Call * call,const MediaConfig & config,const VideoOptions & options,const webrtc::CryptoOptions & crypto_options,webrtc::VideoBitrateAllocatorFactory * video_bitrate_allocator_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005702"></a>

## cricket::WebRtcVideoEngine::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 113 · function

```
std::vector<VideoCodec> cricket::WebRtcVideoEngine::send_codecs() const
```

Возвращает результат send_codecs с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает send_codecs(true)
```

<a id="sym-2005703"></a>

## cricket::WebRtcVideoEngine::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 116 · function

```
std::vector<VideoCodec> cricket::WebRtcVideoEngine::recv_codecs() const
```

Возвращает результат recv_codecs с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает recv_codecs(true)
```

<a id="sym-2005704"></a>

## cricket::WebRtcVideoEngine::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 119 · prototype

```
std::vector<VideoCodec> cricket::WebRtcVideoEngine::send_codecs(bool include_rtx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005705"></a>

## cricket::WebRtcVideoEngine::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 120 · prototype

```
std::vector<VideoCodec> cricket::WebRtcVideoEngine::recv_codecs(bool include_rtx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005706"></a>

## cricket::WebRtcVideoEngine::GetRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 121 · prototype

```
std::vector<webrtc::RtpHeaderExtensionCapability> cricket::WebRtcVideoEngine::GetRtpHeaderExtensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005707"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoChannel

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 136 · prototype

```
cricket::WebRtcVideoChannel::WebRtcVideoChannel(webrtc::Call * call,const MediaConfig & config,const VideoOptions & options,const webrtc::CryptoOptions & crypto_options,webrtc::VideoEncoderFactory * encoder_factory,webrtc::VideoDecoderFactory * decoder_factory,webrtc::VideoBitrateAllocatorFactory * bitrate_allocator_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005708"></a>

## cricket::WebRtcVideoChannel::SetSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 147 · prototype

```
bool cricket::WebRtcVideoChannel::SetSendParameters(const VideoSendParameters & params)
```

Комментарий исходника

```
VideoMediaChannel implementation
```

<a id="sym-2005709"></a>

## cricket::WebRtcVideoChannel::SetRecvParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 148 · prototype

```
bool cricket::WebRtcVideoChannel::SetRecvParameters(const VideoRecvParameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005710"></a>

## cricket::WebRtcVideoChannel::GetRtpSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 149 · prototype

```
webrtc::RtpParameters cricket::WebRtcVideoChannel::GetRtpSendParameters(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005711"></a>

## cricket::WebRtcVideoChannel::SetRtpSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 150 · prototype

```
webrtc::RTCError cricket::WebRtcVideoChannel::SetRtpSendParameters(uint32_t ssrc,const webrtc::RtpParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005712"></a>

## cricket::WebRtcVideoChannel::GetRtpReceiveParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 153 · prototype

```
webrtc::RtpParameters cricket::WebRtcVideoChannel::GetRtpReceiveParameters(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005713"></a>

## cricket::WebRtcVideoChannel::GetDefaultRtpReceiveParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 154 · prototype

```
webrtc::RtpParameters cricket::WebRtcVideoChannel::GetDefaultRtpReceiveParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005714"></a>

## cricket::WebRtcVideoChannel::GetSendCodec

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 155 · prototype

```
bool cricket::WebRtcVideoChannel::GetSendCodec(VideoCodec * send_codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005715"></a>

## cricket::WebRtcVideoChannel::SetSend

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 156 · prototype

```
bool cricket::WebRtcVideoChannel::SetSend(bool send)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005716"></a>

## cricket::WebRtcVideoChannel::SetVideoSend

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 157 · prototype

```
bool cricket::WebRtcVideoChannel::SetVideoSend(uint32_t ssrc,const VideoOptions * options,rtc::VideoSourceInterface<webrtc::VideoFrame> * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005717"></a>

## cricket::WebRtcVideoChannel::AddSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 161 · prototype

```
bool cricket::WebRtcVideoChannel::AddSendStream(const StreamParams & sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005718"></a>

## cricket::WebRtcVideoChannel::RemoveSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 162 · prototype

```
bool cricket::WebRtcVideoChannel::RemoveSendStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005719"></a>

## cricket::WebRtcVideoChannel::AddRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 163 · prototype

```
bool cricket::WebRtcVideoChannel::AddRecvStream(const StreamParams & sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005720"></a>

## cricket::WebRtcVideoChannel::AddRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 164 · prototype

```
bool cricket::WebRtcVideoChannel::AddRecvStream(const StreamParams & sp,bool default_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005721"></a>

## cricket::WebRtcVideoChannel::RemoveRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 165 · prototype

```
bool cricket::WebRtcVideoChannel::RemoveRecvStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005722"></a>

## cricket::WebRtcVideoChannel::ResetUnsignaledRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 166 · prototype

```
void cricket::WebRtcVideoChannel::ResetUnsignaledRecvStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005723"></a>

## cricket::WebRtcVideoChannel::OnDemuxerCriteriaUpdatePending

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 167 · prototype

```
void cricket::WebRtcVideoChannel::OnDemuxerCriteriaUpdatePending()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005724"></a>

## cricket::WebRtcVideoChannel::OnDemuxerCriteriaUpdateComplete

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 168 · prototype

```
void cricket::WebRtcVideoChannel::OnDemuxerCriteriaUpdateComplete()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005725"></a>

## cricket::WebRtcVideoChannel::SetSink

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 169 · prototype

```
bool cricket::WebRtcVideoChannel::SetSink(uint32_t ssrc,rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005726"></a>

## cricket::WebRtcVideoChannel::SetDefaultSink

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 171 · prototype

```
void cricket::WebRtcVideoChannel::SetDefaultSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005727"></a>

## cricket::WebRtcVideoChannel::FillBitrateInfo

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 173 · prototype

```
void cricket::WebRtcVideoChannel::FillBitrateInfo(BandwidthEstimationInfo * bwe_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005728"></a>

## cricket::WebRtcVideoChannel::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 174 · prototype

```
bool cricket::WebRtcVideoChannel::GetStats(VideoMediaInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005729"></a>

## cricket::WebRtcVideoChannel::OnPacketReceived

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 176 · prototype

```
void cricket::WebRtcVideoChannel::OnPacketReceived(rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005730"></a>

## cricket::WebRtcVideoChannel::OnPacketSent

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 178 · prototype

```
void cricket::WebRtcVideoChannel::OnPacketSent(const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005731"></a>

## cricket::WebRtcVideoChannel::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 179 · prototype

```
void cricket::WebRtcVideoChannel::OnReadyToSend(bool ready)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005732"></a>

## cricket::WebRtcVideoChannel::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 180 · prototype

```
void cricket::WebRtcVideoChannel::OnNetworkRouteChanged(absl::string_view transport_name,const rtc::NetworkRoute & network_route)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005733"></a>

## cricket::WebRtcVideoChannel::SetInterface

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 182 · prototype

```
void cricket::WebRtcVideoChannel::SetInterface(NetworkInterface * iface)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005734"></a>

## cricket::WebRtcVideoChannel::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 188 · prototype

```
void cricket::WebRtcVideoChannel::SetFrameDecryptor(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameDecryptorInterface> frame_decryptor)
```

Комментарий исходника

```
E2E Encrypted Video Frame API
Set a frame decryptor to a particular ssrc that will intercept all
incoming video frames and attempt to decrypt them before forwarding the
result.
```

<a id="sym-2005735"></a>

## cricket::WebRtcVideoChannel::SetFrameEncryptor

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 194 · prototype

```
void cricket::WebRtcVideoChannel::SetFrameEncryptor(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameEncryptorInterface> frame_encryptor)
```

Комментарий исходника

```
Set a frame encryptor to a particular ssrc that will intercept all
outgoing video frames and attempt to encrypt them and forward the result
to the packetizer.
```

<a id="sym-2005736"></a>

## cricket::WebRtcVideoChannel::SetEncoderSelector

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 200 · prototype

```
void cricket::WebRtcVideoChannel::SetEncoderSelector(uint32_t ssrc,webrtc::VideoEncoderFactory::EncoderSelectorInterface * encoder_selector)
```

Комментарий исходника

```
note: The encoder_selector object must remain valid for the lifetime of the
MediaChannel, unless replaced.
```

<a id="sym-2005737"></a>

## cricket::WebRtcVideoChannel::SetVideoCodecSwitchingEnabled

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 204 · prototype

```
void cricket::WebRtcVideoChannel::SetVideoCodecSwitchingEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005738"></a>

## cricket::WebRtcVideoChannel::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 206 · prototype

```
bool cricket::WebRtcVideoChannel::SetBaseMinimumPlayoutDelayMs(uint32_t ssrc,int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005739"></a>

## cricket::WebRtcVideoChannel::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 208 · prototype

```
absl::optional<int> cricket::WebRtcVideoChannel::GetBaseMinimumPlayoutDelayMs(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005740"></a>

## cricket::WebRtcVideoChannel::sending

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 212 · function

```
bool cricket::WebRtcVideoChannel::sending() const
```

AST · строки 212–215

```
213 Вызывает RTC_DCHECK_RUN_ON(&thread_checker_)
214 Возвращает sending_
```

<a id="sym-2005741"></a>

## cricket::WebRtcVideoChannel::GetDefaultReceiveStreamSsrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 217 · prototype

```
absl::optional<uint32_t> cricket::WebRtcVideoChannel::GetDefaultReceiveStreamSsrc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005742"></a>

## cricket::WebRtcVideoChannel::unsignaled_stream_params

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 219 · function

```
StreamParams cricket::WebRtcVideoChannel::unsignaled_stream_params()
```

AST · строки 219–222

```
220 Вызывает RTC_DCHECK_RUN_ON(&thread_checker_)
221 Возвращает unsignaled_stream_params_
```

<a id="sym-2005743"></a>

## cricket::WebRtcVideoChannel::GetSources

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 235 · prototype

```
std::vector<webrtc::RtpSource> cricket::WebRtcVideoChannel::GetSources(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005744"></a>

## cricket::WebRtcVideoChannel::BackfillBufferedPackets

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 239 · prototype

```
void cricket::WebRtcVideoChannel::BackfillBufferedPackets(rtc::ArrayView<const uint32_t> ssrcs)
```

Комментарий исходника

```
Take the buffered packets for `ssrcs` and feed them into DeliverPacket.
This method does nothing unless unknown_ssrc_packet_buffer_ is configured.
```

<a id="sym-2005745"></a>

## cricket::WebRtcVideoChannel::RequestEncoderFallback

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 242 · prototype

```
void cricket::WebRtcVideoChannel::RequestEncoderFallback()
```

Комментарий исходника

```
Implements webrtc::EncoderSwitchRequestCallback.
```

<a id="sym-2005746"></a>

## cricket::WebRtcVideoChannel::RequestEncoderSwitch

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 243 · prototype

```
void cricket::WebRtcVideoChannel::RequestEncoderSwitch(const webrtc::SdpVideoFormat & format,bool allow_default_fallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005747"></a>

## cricket::WebRtcVideoChannel::SetRecordableEncodedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 246 · prototype

```
void cricket::WebRtcVideoChannel::SetRecordableEncodedFrameCallback(uint32_t ssrc,std::function<void (const webrtc::RecordableEncodedFrame &)> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005748"></a>

## cricket::WebRtcVideoChannel::ClearRecordableEncodedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 250 · prototype

```
void cricket::WebRtcVideoChannel::ClearRecordableEncodedFrameCallback(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005749"></a>

## cricket::WebRtcVideoChannel::RequestRecvKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 251 · prototype

```
void cricket::WebRtcVideoChannel::RequestRecvKeyFrame(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005750"></a>

## cricket::WebRtcVideoChannel::GenerateSendKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 252 · prototype

```
void cricket::WebRtcVideoChannel::GenerateSendKeyFrame(uint32_t ssrc,const std::vector<std::string> & rids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005751"></a>

## cricket::WebRtcVideoChannel::SetEncoderToPacketizerFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 255 · prototype

```
void cricket::WebRtcVideoChannel::SetEncoderToPacketizerFrameTransformer(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005752"></a>

## cricket::WebRtcVideoChannel::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 259 · prototype

```
void cricket::WebRtcVideoChannel::SetDepacketizerToDecoderFrameTransformer(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005753"></a>

## cricket::WebRtcVideoChannel::FindReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 269 · prototype

```
WebRtcVideoReceiveStream * cricket::WebRtcVideoChannel::FindReceiveStream(uint32_t ssrc)
```

Комментарий исходника

```
Finds VideoReceiveStreamInterface corresponding to ssrc. Aware of
unsignalled ssrc handling.
```

<a id="sym-2005754"></a>

## cricket::WebRtcVideoChannel::VideoCodecSettings::VideoCodecSettings

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 273 · prototype

```
cricket::WebRtcVideoChannel::VideoCodecSettings::VideoCodecSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005755"></a>

## cricket::WebRtcVideoChannel::VideoCodecSettings::operator ==

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 277 · prototype

```
bool cricket::WebRtcVideoChannel::VideoCodecSettings::operator ==(const VideoCodecSettings & other) const
```

Комментарий исходника

```
Checks if all members of |*this| are equal to the corresponding members
of `other`.
```

<a id="sym-2005756"></a>

## cricket::WebRtcVideoChannel::VideoCodecSettings::operator !=

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 278 · prototype

```
bool cricket::WebRtcVideoChannel::VideoCodecSettings::operator !=(const VideoCodecSettings & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005757"></a>

## cricket::WebRtcVideoChannel::VideoCodecSettings::EqualsDisregardingFlexfec

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 282 · prototype

```
bool cricket::WebRtcVideoChannel::VideoCodecSettings::EqualsDisregardingFlexfec(const VideoCodecSettings & a,const VideoCodecSettings & b)
```

Комментарий исходника

```
Checks if all members of `a`, except `flexfec_payload_type`, are equal
to the corresponding members of `b`.
```

<a id="sym-2005758"></a>

## cricket::WebRtcVideoChannel::GetChangedSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 314 · prototype

```
bool cricket::WebRtcVideoChannel::GetChangedSendParameters(const VideoSendParameters & params,ChangedSendParameters * changed_params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005759"></a>

## cricket::WebRtcVideoChannel::ApplyChangedParams

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 317 · prototype

```
bool cricket::WebRtcVideoChannel::ApplyChangedParams(const ChangedSendParameters & changed_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005760"></a>

## cricket::WebRtcVideoChannel::GetChangedRecvParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 318 · prototype

```
bool cricket::WebRtcVideoChannel::GetChangedRecvParameters(const VideoRecvParameters & params,ChangedRecvParameters * changed_params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005761"></a>

## cricket::WebRtcVideoChannel::ConfigureReceiverRtp

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 322 · prototype

```
void cricket::WebRtcVideoChannel::ConfigureReceiverRtp(webrtc::VideoReceiveStreamInterface::Config * config,webrtc::FlexfecReceiveStream::Config * flexfec_config,const StreamParams & sp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005762"></a>

## cricket::WebRtcVideoChannel::ValidateSendSsrcAvailability

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 327 · prototype

```
bool cricket::WebRtcVideoChannel::ValidateSendSsrcAvailability(const StreamParams & sp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005763"></a>

## cricket::WebRtcVideoChannel::ValidateReceiveSsrcAvailability

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 329 · prototype

```
bool cricket::WebRtcVideoChannel::ValidateReceiveSsrcAvailability(const StreamParams & sp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005764"></a>

## cricket::WebRtcVideoChannel::DeleteReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 331 · prototype

```
void cricket::WebRtcVideoChannel::DeleteReceiveStream(WebRtcVideoReceiveStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005765"></a>

## cricket::WebRtcVideoChannel::CodecSettingsVectorToString

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 334 · prototype

```
std::string cricket::WebRtcVideoChannel::CodecSettingsVectorToString(const std::vector<VideoCodecSettings> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005766"></a>

## cricket::WebRtcVideoChannel::ExtractCodecInformation

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 340 · prototype

```
void cricket::WebRtcVideoChannel::ExtractCodecInformation(rtc::ArrayView<const VideoCodecSettings> recv_codecs,std::map<int,int> & rtx_associated_payload_types,std::set<int> & raw_payload_types,std::vector<webrtc::VideoReceiveStreamInterface::Decoder> & decoders)
```

Комментарий исходника

```
Populates `rtx_associated_payload_types`, `raw_payload_types` and
`decoders` based on codec settings provided by `recv_codecs`.
`recv_codecs` must be non-empty and all other parameters must be empty.
```

<a id="sym-2005767"></a>

## cricket::WebRtcVideoChannel::SetReceiverReportSsrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 348 · prototype

```
void cricket::WebRtcVideoChannel::SetReceiverReportSsrc(uint32_t ssrc)
```

Комментарий исходника

```
Called when the local ssrc changes. Sets `rtcp_receiver_report_ssrc_` and
updates the receive streams.
```

<a id="sym-2005768"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::WebRtcVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 353 · prototype

```
cricket::WebRtcVideoChannel::WebRtcVideoSendStream::WebRtcVideoSendStream(webrtc::Call * call,const StreamParams & sp,webrtc::VideoSendStream::Config config,const VideoOptions & options,bool enable_cpu_overuse_detection,int max_bitrate_bps,const absl::optional<VideoCodecSettings> & codec_settings,const absl::optional<std::vector<webrtc::RtpExtension>> & rtp_extensions,const VideoSendParameters & send_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005769"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::~WebRtcVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 363 · prototype

```
cricket::WebRtcVideoChannel::WebRtcVideoSendStream::~WebRtcVideoSendStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005770"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 365 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetSendParameters(const ChangedSendParameters & send_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005771"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetRtpParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 366 · prototype

```
webrtc::RTCError cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetRtpParameters(const webrtc::RtpParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005772"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GetRtpParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 367 · prototype

```
webrtc::RtpParameters cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GetRtpParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005773"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetFrameEncryptor

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 369 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetFrameEncryptor(rtc::scoped_refptr<webrtc::FrameEncryptorInterface> frame_encryptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005774"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetVideoSend

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 372 · prototype

```
bool cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetVideoSend(const VideoOptions * options,rtc::VideoSourceInterface<webrtc::VideoFrame> * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005775"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetEncoderSelector

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 377 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetEncoderSelector(webrtc::VideoEncoderFactory::EncoderSelectorInterface * encoder_selector)
```

Комментарий исходника

```
note: The encoder_selector object must remain valid for the lifetime of
the MediaChannel, unless replaced.
```

<a id="sym-2005776"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetSend

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 381 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetSend(bool send)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005777"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GetSsrcs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 383 · prototype

```
const std::vector<uint32_t> & cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GetSsrcs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005778"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GetPerLayerVideoSenderInfos

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 385 · prototype

```
std::vector<VideoSenderInfo> cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GetPerLayerVideoSenderInfos(bool log_stats)
```

Комментарий исходника

```
Returns per ssrc VideoSenderInfos. Useful for simulcast scenario.
```

<a id="sym-2005779"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GetAggregatedVideoSenderInfo

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 388 · prototype

```
VideoSenderInfo cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GetAggregatedVideoSenderInfo(const std::vector<VideoSenderInfo> & infos) const
```

Комментарий исходника

```
Aggregates per ssrc VideoSenderInfos to single VideoSenderInfo for
legacy reasons. Used in old GetStats API and track stats.
```

<a id="sym-2005780"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::FillBitrateInfo

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 390 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::FillBitrateInfo(BandwidthEstimationInfo * bwe_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005781"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetEncoderToPacketizerFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 392 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetEncoderToPacketizerFrameTransformer(rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005782"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 395 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GenerateKeyFrame(const std::vector<std::string> & rids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005783"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::VideoSendStreamParameters::VideoSendStreamParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 403 · prototype

```
cricket::WebRtcVideoChannel::WebRtcVideoSendStream::VideoSendStreamParameters::VideoSendStreamParameters(webrtc::VideoSendStream::Config config,const VideoOptions & options,int max_bitrate_bps,const absl::optional<VideoCodecSettings> & codec_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005784"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::ConfigureVideoEncoderSettings

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 420 · prototype

```
rtc::scoped_refptr<webrtc::VideoEncoderConfig::EncoderSpecificSettings> cricket::WebRtcVideoChannel::WebRtcVideoSendStream::ConfigureVideoEncoderSettings(const VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005785"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetCodec

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 421 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::SetCodec(const VideoCodecSettings & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005786"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::RecreateWebRtcStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 422 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::RecreateWebRtcStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005787"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::CreateVideoEncoderConfig

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 423 · prototype

```
webrtc::VideoEncoderConfig cricket::WebRtcVideoChannel::WebRtcVideoSendStream::CreateVideoEncoderConfig(const VideoCodec & codec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005788"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::ReconfigureEncoder

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 425 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::ReconfigureEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005789"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::UpdateSendState

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 429 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoSendStream::UpdateSendState()
```

Комментарий исходника

```
Calls Start or Stop according to whether or not `sending_` is true,
and whether or not the encoding in `rtp_parameters_` is active.
```

<a id="sym-2005790"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GetDegradationPreference

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 431 · prototype

```
webrtc::DegradationPreference cricket::WebRtcVideoChannel::WebRtcVideoSendStream::GetDegradationPreference() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005791"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::WebRtcVideoReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 469 · prototype

```
cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::WebRtcVideoReceiveStream(WebRtcVideoChannel * channel,webrtc::Call * call,const StreamParams & sp,webrtc::VideoReceiveStreamInterface::Config config,bool default_stream,const std::vector<VideoCodecSettings> & recv_codecs,const webrtc::FlexfecReceiveStream::Config & flexfec_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005792"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::~WebRtcVideoReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 477 · prototype

```
cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::~WebRtcVideoReceiveStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005793"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::stream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 479 · prototype

```
webrtc::VideoReceiveStreamInterface & cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::stream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005794"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::flexfec_stream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 481 · prototype

```
webrtc::FlexfecReceiveStream * cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::flexfec_stream()
```

Комментарий исходника

```
Return value may be nullptr.
```

<a id="sym-2005795"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GetSsrcs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 483 · prototype

```
const std::vector<uint32_t> & cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GetSsrcs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005796"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GetSources

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 485 · prototype

```
std::vector<webrtc::RtpSource> cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GetSources()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005797"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GetRtpParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 488 · prototype

```
webrtc::RtpParameters cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GetRtpParameters() const
```

Комментарий исходника

```
Does not return codecs, they are filled by the owning WebRtcVideoChannel.
```

<a id="sym-2005798"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetFeedbackParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 491 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetFeedbackParameters(bool lntf_enabled,bool nack_enabled,bool transport_cc_enabled,webrtc::RtcpMode rtcp_mode,int rtx_time)
```

Комментарий исходника

```
TODO(deadbeef): Move these feedback parameters into the recv parameters.
```

<a id="sym-2005799"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetRecvParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 496 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetRecvParameters(const ChangedRecvParameters & recv_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005800"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::OnFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 498 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::OnFrame(const webrtc::VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005801"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::IsDefaultStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 499 · prototype

```
bool cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::IsDefaultStream() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005802"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 501 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetFrameDecryptor(rtc::scoped_refptr<webrtc::FrameDecryptorInterface> frame_decryptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005803"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 504 · prototype

```
bool cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetBaseMinimumPlayoutDelayMs(int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005804"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 506 · prototype

```
int cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GetBaseMinimumPlayoutDelayMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005805"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetSink

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 508 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005806"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GetVideoReceiverInfo

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 510 · prototype

```
VideoReceiverInfo cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GetVideoReceiverInfo(bool log_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005807"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetRecordableEncodedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 512 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetRecordableEncodedFrameCallback(std::function<void (const webrtc::RecordableEncodedFrame &)> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005808"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::ClearRecordableEncodedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 514 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::ClearRecordableEncodedFrameCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005809"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 515 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::GenerateKeyFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005810"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 517 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005811"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 521 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetLocalSsrc(uint32_t local_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005812"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetFlexFecPayload

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 527 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::SetFlexFecPayload(int payload_type)
```

Комментарий исходника

```
Attempts to reconfigure an already existing `flexfec_stream_`, create
one if the configuration is now complete or remove a flexfec stream
when disabled.
```

<a id="sym-2005813"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::RecreateReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 529 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::RecreateReceiveStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005814"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::CreateReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 530 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::CreateReceiveStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005815"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::StartReceiveStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 531 · prototype

```
void cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::StartReceiveStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005816"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::ReconfigureCodecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 536 · prototype

```
bool cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::ReconfigureCodecs(const std::vector<VideoCodecSettings> & recv_codecs)
```

Комментарий исходника

```
Applies a new receive codecs configration to `config_`. Returns true
if the internal stream needs to be reconstructed, or false if no changes
were applied.
```

<a id="sym-2005817"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 553 · prototype

```
rtc::VideoSinkInterface<webrtc::VideoFrame> * sink_ cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::RTC_GUARDED_BY(sink_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005818"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 557 · prototype

```
rtc::TimestampWrapAroundHandler timestamp_wraparound_handler_ cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::RTC_GUARDED_BY(sink_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005819"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 558 · prototype

```
int64_t first_frame_timestamp_ cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::RTC_GUARDED_BY(sink_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005820"></a>

## cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 561 · prototype

```
int64_t estimated_remote_start_ntp_time_ms_ cricket::WebRtcVideoChannel::WebRtcVideoReceiveStream::RTC_GUARDED_BY(sink_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Start NTP time is estimated as current remote NTP time (estimated from
RTCP) minus the elapsed time, as soon as remote NTP time is available.
```

<a id="sym-2005821"></a>

## cricket::WebRtcVideoChannel::Construct

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 564 · prototype

```
void cricket::WebRtcVideoChannel::Construct(webrtc::Call * call,WebRtcVideoEngine * engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005822"></a>

## cricket::WebRtcVideoChannel::SendRtp

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 566 · prototype

```
bool cricket::WebRtcVideoChannel::SendRtp(const uint8_t * data,size_t len,const webrtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005823"></a>

## cricket::WebRtcVideoChannel::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 569 · prototype

```
bool cricket::WebRtcVideoChannel::SendRtcp(const uint8_t * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005824"></a>

## cricket::WebRtcVideoChannel::MapCodecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 575 · prototype

```
std::vector<VideoCodecSettings> cricket::WebRtcVideoChannel::MapCodecs(const std::vector<VideoCodec> & codecs)
```

Комментарий исходника

```
Generate the list of codec parameters to pass down based on the negotiated
"codecs". Note that VideoCodecSettings correspond to concrete codecs like
VP8, VP9, H264 while VideoCodecs correspond also to "virtual" codecs like
RTX, ULPFEC, FLEXFEC.
```

<a id="sym-2005825"></a>

## cricket::WebRtcVideoChannel::SelectSendVideoCodecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 578 · prototype

```
std::vector<VideoCodecSettings> cricket::WebRtcVideoChannel::SelectSendVideoCodecs(const std::vector<VideoCodecSettings> & remote_mapped_codecs) const
```

Комментарий исходника

```
Get all codecs that are compatible with the receiver.
```

<a id="sym-2005826"></a>

## cricket::WebRtcVideoChannel::NonFlexfecReceiveCodecsHaveChanged

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 582 · prototype

```
bool cricket::WebRtcVideoChannel::NonFlexfecReceiveCodecsHaveChanged(std::vector<VideoCodecSettings> before,std::vector<VideoCodecSettings> after)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005827"></a>

## cricket::WebRtcVideoChannel::FillSenderStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 586 · prototype

```
void cricket::WebRtcVideoChannel::FillSenderStats(VideoMediaInfo * info,bool log_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005828"></a>

## cricket::WebRtcVideoChannel::FillReceiverStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 588 · prototype

```
void cricket::WebRtcVideoChannel::FillReceiverStats(VideoMediaInfo * info,bool log_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005829"></a>

## cricket::WebRtcVideoChannel::FillBandwidthEstimationStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 590 · prototype

```
void cricket::WebRtcVideoChannel::FillBandwidthEstimationStats(const webrtc::Call::Stats & stats,VideoMediaInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005830"></a>

## cricket::WebRtcVideoChannel::FillSendAndReceiveCodecStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 593 · prototype

```
void cricket::WebRtcVideoChannel::FillSendAndReceiveCodecStats(VideoMediaInfo * video_media_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005831"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 601 · prototype

```
uint32_t rtcp_receiver_report_ssrc_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005832"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 602 · prototype

```
bool sending_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005833"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 606 · prototype

```
DefaultUnsignalledSsrcHandler default_unsignalled_ssrc_handler_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005834"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 608 · prototype

```
UnsignalledSsrcHandler * const unsignalled_ssrc_handler_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005835"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 611 · prototype

```
int default_recv_base_minimum_delay_ms_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

Явное объявление · строки 611–611

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005836"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 613 · prototype

```
const MediaConfig::Video video_config_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005837"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 617 · prototype

```
std::map<uint32_t,WebRtcVideoSendStream * > send_streams_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005838"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 619 · prototype

```
std::map<uint32_t,WebRtcVideoReceiveStream * > receive_streams_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005839"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 634 · prototype

```
uint32_t demuxer_criteria_id_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005840"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 635 · prototype

```
uint32_t demuxer_criteria_completed_id_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

Явное объявление · строки 635–635

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005841"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 637 · prototype

```
absl::optional<int64_t> last_unsignalled_ssrc_creation_time_ms_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005842"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 638 · prototype

```
std::set<uint32_t> send_ssrcs_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005843"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 639 · prototype

```
std::set<uint32_t> receive_ssrcs_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005844"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 642 · prototype

```
absl::optional<VideoCodecSettings> send_codec_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005845"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 644 · prototype

```
std::vector<VideoCodecSettings> negotiated_codecs_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005846"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 647 · prototype

```
std::vector<webrtc::RtpExtension> send_rtp_extensions_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005847"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 650 · prototype

```
webrtc::VideoEncoderFactory * const encoder_factory_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005848"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 652 · prototype

```
webrtc::VideoDecoderFactory * const decoder_factory_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005849"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 654 · prototype

```
webrtc::VideoBitrateAllocatorFactory * const bitrate_allocator_factory_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005850"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 655 · prototype

```
std::vector<VideoCodecSettings> recv_codecs_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005851"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 657 · prototype

```
std::vector<webrtc::RtpExtension> recv_rtp_extensions_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005852"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 660 · prototype

```
int recv_flexfec_payload_type_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
See reason for keeping track of the FlexFEC payload type separately in
comment in WebRtcVideoChannel::ChangedRecvParameters.
```

<a id="sym-2005853"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 661 · prototype

```
webrtc::BitrateConstraints bitrate_config_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005854"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 664 · prototype

```
VideoSendParameters send_params_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
TODO(deadbeef): Don't duplicate information between
send_params/recv_params, rtp_extensions, options, etc.
```

<a id="sym-2005855"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 665 · prototype

```
VideoOptions default_send_options_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005856"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 666 · prototype

```
VideoRecvParameters recv_params_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005857"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 667 · prototype

```
int64_t last_stats_log_ms_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005858"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 668 · prototype

```
const bool discard_unknown_ssrc_packets_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005859"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 673 · prototype

```
StreamParams unsignaled_stream_params_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
This is a stream param that comes from the remote description, but wasn't
signaled with any a=ssrc lines. It holds information that was signaled
before the unsignaled receive stream is created when the first packet is
received.
```

<a id="sym-2005860"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 676 · prototype

```
const webrtc::CryptoOptions crypto_options_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Per peer connection crypto options that last for the lifetime of the peer
connection.
```

<a id="sym-2005861"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 680 · prototype

```
rtc::scoped_refptr<webrtc::FrameTransformerInterface> unsignaled_frame_transformer_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005862"></a>

## cricket::WebRtcVideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_video_engine.h, строка 684 · prototype

```
std::unique_ptr<UnhandledPacketsBuffer> unknown_ssrc_packet_buffer_ cricket::WebRtcVideoChannel::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005863"></a>

## cricket::WebRtcVoiceEngine::WebRtcVoiceEngine

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 50 · prototype

```
cricket::WebRtcVoiceEngine::WebRtcVoiceEngine(webrtc::TaskQueueFactory * task_queue_factory,webrtc::AudioDeviceModule * adm,const rtc::scoped_refptr<webrtc::AudioEncoderFactory> & encoder_factory,const rtc::scoped_refptr<webrtc::AudioDecoderFactory> & decoder_factory,rtc::scoped_refptr<webrtc::AudioMixer> audio_mixer,rtc::scoped_refptr<webrtc::AudioProcessing> audio_processing,webrtc::AudioFrameProcessor * audio_frame_processor,const webrtc::FieldTrialsView & trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005864"></a>

## cricket::WebRtcVoiceEngine::WebRtcVoiceEngine

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 60 · prototype

```
cricket::WebRtcVoiceEngine::WebRtcVoiceEngine()
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005865"></a>

## cricket::WebRtcVoiceEngine::WebRtcVoiceEngine

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 61 · prototype

```
cricket::WebRtcVoiceEngine::WebRtcVoiceEngine(const WebRtcVoiceEngine &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005866"></a>

## cricket::WebRtcVoiceEngine::operator =

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 62 · prototype

```
WebRtcVoiceEngine & cricket::WebRtcVoiceEngine::operator =(const WebRtcVoiceEngine &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005867"></a>

## cricket::WebRtcVoiceEngine::Init

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 67 · prototype

```
void cricket::WebRtcVoiceEngine::Init()
```

Комментарий исходника

```
Does initialization that needs to occur on the worker thread.
```

<a id="sym-2005868"></a>

## cricket::WebRtcVoiceEngine::GetAudioState

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 69 · prototype

```
rtc::scoped_refptr<webrtc::AudioState> cricket::WebRtcVoiceEngine::GetAudioState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005869"></a>

## cricket::WebRtcVoiceEngine::CreateMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 70 · prototype

```
VoiceMediaChannel * cricket::WebRtcVoiceEngine::CreateMediaChannel(webrtc::Call * call,const MediaConfig & config,const AudioOptions & options,const webrtc::CryptoOptions & crypto_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005870"></a>

## cricket::WebRtcVoiceEngine::send_codecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 76 · prototype

```
const std::vector<AudioCodec> & cricket::WebRtcVoiceEngine::send_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005871"></a>

## cricket::WebRtcVoiceEngine::recv_codecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 77 · prototype

```
const std::vector<AudioCodec> & cricket::WebRtcVoiceEngine::recv_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005872"></a>

## cricket::WebRtcVoiceEngine::GetRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 78 · prototype

```
std::vector<webrtc::RtpHeaderExtensionCapability> cricket::WebRtcVoiceEngine::GetRtpHeaderExtensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005873"></a>

## cricket::WebRtcVoiceEngine::StartAecDump

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 85 · prototype

```
bool cricket::WebRtcVoiceEngine::StartAecDump(webrtc::FileWrapper file,int64_t max_size_bytes)
```

Комментарий исходника

```
Starts AEC dump using an existing file. A maximum file size in bytes can be
specified. When the maximum file size is reached, logging is stopped and
the file is closed. If max_size_bytes is set to <= 0, no limit will be
used.
```

<a id="sym-2005874"></a>

## cricket::WebRtcVoiceEngine::StopAecDump

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 88 · prototype

```
void cricket::WebRtcVoiceEngine::StopAecDump()
```

Комментарий исходника

```
Stops AEC dump.
```

<a id="sym-2005875"></a>

## cricket::WebRtcVoiceEngine::ApplyOptions

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 94 · prototype

```
void cricket::WebRtcVoiceEngine::ApplyOptions(const AudioOptions & options)
```

Комментарий исходника

```
Every option that is "set" will be applied. Every option not "set" will be
ignored. This allows us to selectively turn on and off different options
easily at any time.
```

<a id="sym-2005876"></a>

## cricket::WebRtcVoiceEngine::CreateVoEChannel

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 96 · prototype

```
int cricket::WebRtcVoiceEngine::CreateVoEChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005877"></a>

## cricket::WebRtcVoiceEngine::adm

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 101 · prototype

```
webrtc::AudioDeviceModule * cricket::WebRtcVoiceEngine::adm()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005878"></a>

## cricket::WebRtcVoiceEngine::apm

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 102 · prototype

```
webrtc::AudioProcessing * cricket::WebRtcVoiceEngine::apm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005879"></a>

## cricket::WebRtcVoiceEngine::audio_state

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 103 · prototype

```
webrtc::AudioState * cricket::WebRtcVoiceEngine::audio_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005880"></a>

## cricket::WebRtcVoiceEngine::CollectCodecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 105 · prototype

```
std::vector<AudioCodec> cricket::WebRtcVoiceEngine::CollectCodecs(const std::vector<webrtc::AudioCodecSpec> & specs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005881"></a>

## cricket::WebRtcVoiceMediaChannel::WebRtcVoiceMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 140 · prototype

```
cricket::WebRtcVoiceMediaChannel::WebRtcVoiceMediaChannel(WebRtcVoiceEngine * engine,const MediaConfig & config,const AudioOptions & options,const webrtc::CryptoOptions & crypto_options,webrtc::Call * call)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005882"></a>

## cricket::WebRtcVoiceMediaChannel::WebRtcVoiceMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 146 · prototype

```
cricket::WebRtcVoiceMediaChannel::WebRtcVoiceMediaChannel()
```

Явное объявление · строки 146–146

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005883"></a>

## cricket::WebRtcVoiceMediaChannel::WebRtcVoiceMediaChannel

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 147 · prototype

```
cricket::WebRtcVoiceMediaChannel::WebRtcVoiceMediaChannel(const WebRtcVoiceMediaChannel &)
```

Явное объявление · строки 147–147

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005884"></a>

## cricket::WebRtcVoiceMediaChannel::operator =

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 148 · prototype

```
WebRtcVoiceMediaChannel & cricket::WebRtcVoiceMediaChannel::operator =(const WebRtcVoiceMediaChannel &)
```

Явное объявление · строки 148–148

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005885"></a>

## cricket::WebRtcVoiceMediaChannel::options

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 152 · function

```
const AudioOptions & cricket::WebRtcVoiceMediaChannel::options() const
```

Границы Ctags · строки 152–152

```
152 Возвращает options_
```

<a id="sym-2005886"></a>

## cricket::WebRtcVoiceMediaChannel::SetSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 154 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetSendParameters(const AudioSendParameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005887"></a>

## cricket::WebRtcVoiceMediaChannel::SetRecvParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 155 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetRecvParameters(const AudioRecvParameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005888"></a>

## cricket::WebRtcVoiceMediaChannel::GetRtpSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 156 · prototype

```
webrtc::RtpParameters cricket::WebRtcVoiceMediaChannel::GetRtpSendParameters(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005889"></a>

## cricket::WebRtcVoiceMediaChannel::SetRtpSendParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 157 · prototype

```
webrtc::RTCError cricket::WebRtcVoiceMediaChannel::SetRtpSendParameters(uint32_t ssrc,const webrtc::RtpParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005890"></a>

## cricket::WebRtcVoiceMediaChannel::GetRtpReceiveParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 160 · prototype

```
webrtc::RtpParameters cricket::WebRtcVoiceMediaChannel::GetRtpReceiveParameters(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005891"></a>

## cricket::WebRtcVoiceMediaChannel::GetDefaultRtpReceiveParameters

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 161 · prototype

```
webrtc::RtpParameters cricket::WebRtcVoiceMediaChannel::GetDefaultRtpReceiveParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005892"></a>

## cricket::WebRtcVoiceMediaChannel::SetPlayout

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 163 · prototype

```
void cricket::WebRtcVoiceMediaChannel::SetPlayout(bool playout)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005893"></a>

## cricket::WebRtcVoiceMediaChannel::SetSend

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 164 · prototype

```
void cricket::WebRtcVoiceMediaChannel::SetSend(bool send)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005894"></a>

## cricket::WebRtcVoiceMediaChannel::SetAudioSend

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 165 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetAudioSend(uint32_t ssrc,bool enable,const AudioOptions * options,AudioSource * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005895"></a>

## cricket::WebRtcVoiceMediaChannel::AddSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 169 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::AddSendStream(const StreamParams & sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005896"></a>

## cricket::WebRtcVoiceMediaChannel::RemoveSendStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 170 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::RemoveSendStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005897"></a>

## cricket::WebRtcVoiceMediaChannel::AddRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 171 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::AddRecvStream(const StreamParams & sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005898"></a>

## cricket::WebRtcVoiceMediaChannel::RemoveRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 172 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::RemoveRecvStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005899"></a>

## cricket::WebRtcVoiceMediaChannel::ResetUnsignaledRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 173 · prototype

```
void cricket::WebRtcVoiceMediaChannel::ResetUnsignaledRecvStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005900"></a>

## cricket::WebRtcVoiceMediaChannel::OnDemuxerCriteriaUpdatePending

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 174 · prototype

```
void cricket::WebRtcVoiceMediaChannel::OnDemuxerCriteriaUpdatePending()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005901"></a>

## cricket::WebRtcVoiceMediaChannel::OnDemuxerCriteriaUpdateComplete

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 175 · prototype

```
void cricket::WebRtcVoiceMediaChannel::OnDemuxerCriteriaUpdateComplete()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005902"></a>

## cricket::WebRtcVoiceMediaChannel::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 181 · prototype

```
void cricket::WebRtcVoiceMediaChannel::SetFrameDecryptor(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameDecryptorInterface> frame_decryptor)
```

Комментарий исходника

```
E2EE Frame API
Set a frame decryptor to a particular ssrc that will intercept all
incoming audio payloads and attempt to decrypt them before forwarding the
result.
```

<a id="sym-2005903"></a>

## cricket::WebRtcVoiceMediaChannel::SetFrameEncryptor

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 187 · prototype

```
void cricket::WebRtcVoiceMediaChannel::SetFrameEncryptor(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameEncryptorInterface> frame_encryptor)
```

Комментарий исходника

```
Set a frame encryptor to a particular ssrc that will intercept all
outgoing audio payloads frames and attempt to encrypt them and forward the
result to the packetizer.
```

<a id="sym-2005904"></a>

## cricket::WebRtcVoiceMediaChannel::SetOutputVolume

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 191 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetOutputVolume(uint32_t ssrc,double volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005905"></a>

## cricket::WebRtcVoiceMediaChannel::SetDefaultOutputVolume

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 193 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetDefaultOutputVolume(double volume)
```

Комментарий исходника

```
Applies the new volume to current and future unsignaled streams.
```

<a id="sym-2005906"></a>

## cricket::WebRtcVoiceMediaChannel::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 195 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetBaseMinimumPlayoutDelayMs(uint32_t ssrc,int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005907"></a>

## cricket::WebRtcVoiceMediaChannel::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 196 · prototype

```
absl::optional<int> cricket::WebRtcVoiceMediaChannel::GetBaseMinimumPlayoutDelayMs(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005908"></a>

## cricket::WebRtcVoiceMediaChannel::CanInsertDtmf

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 199 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::CanInsertDtmf()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005909"></a>

## cricket::WebRtcVoiceMediaChannel::InsertDtmf

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 200 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::InsertDtmf(uint32_t ssrc,int event,int duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005910"></a>

## cricket::WebRtcVoiceMediaChannel::OnPacketReceived

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 202 · prototype

```
void cricket::WebRtcVoiceMediaChannel::OnPacketReceived(rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005911"></a>

## cricket::WebRtcVoiceMediaChannel::OnPacketSent

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 204 · prototype

```
void cricket::WebRtcVoiceMediaChannel::OnPacketSent(const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005912"></a>

## cricket::WebRtcVoiceMediaChannel::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 205 · prototype

```
void cricket::WebRtcVoiceMediaChannel::OnNetworkRouteChanged(absl::string_view transport_name,const rtc::NetworkRoute & network_route)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005913"></a>

## cricket::WebRtcVoiceMediaChannel::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 207 · prototype

```
void cricket::WebRtcVoiceMediaChannel::OnReadyToSend(bool ready)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005914"></a>

## cricket::WebRtcVoiceMediaChannel::GetStats

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 208 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::GetStats(VoiceMediaInfo * info,bool get_and_clear_legacy_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005915"></a>

## cricket::WebRtcVoiceMediaChannel::SetRawAudioSink

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 211 · prototype

```
void cricket::WebRtcVoiceMediaChannel::SetRawAudioSink(uint32_t ssrc,std::unique_ptr<webrtc::AudioSinkInterface> sink)
```

Комментарий исходника

```
Set the audio sink for an existing stream.
```

<a id="sym-2005916"></a>

## cricket::WebRtcVoiceMediaChannel::SetDefaultRawAudioSink

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 216 · prototype

```
void cricket::WebRtcVoiceMediaChannel::SetDefaultRawAudioSink(std::unique_ptr<webrtc::AudioSinkInterface> sink)
```

Комментарий исходника

```
Will set the audio sink on the latest unsignaled stream, future or
current. Only one stream at a time will use the sink.
```

<a id="sym-2005917"></a>

## cricket::WebRtcVoiceMediaChannel::GetSources

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 219 · prototype

```
std::vector<webrtc::RtpSource> cricket::WebRtcVoiceMediaChannel::GetSources(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005918"></a>

## cricket::WebRtcVoiceMediaChannel::SetEncoderToPacketizerFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 223 · prototype

```
void cricket::WebRtcVoiceMediaChannel::SetEncoderToPacketizerFrameTransformer(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Комментарий исходника

```
Sets a frame transformer between encoder and packetizer, to transform
encoded frames before sending them out the network.
```

<a id="sym-2005919"></a>

## cricket::WebRtcVoiceMediaChannel::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 227 · prototype

```
void cricket::WebRtcVoiceMediaChannel::SetDepacketizerToDecoderFrameTransformer(uint32_t ssrc,rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005920"></a>

## cricket::WebRtcVoiceMediaChannel::SendRtp

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 233 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SendRtp(const uint8_t * data,size_t len,const webrtc::PacketOptions & options)
```

Комментарий исходника

```
implements Transport interface
```

<a id="sym-2005921"></a>

## cricket::WebRtcVoiceMediaChannel::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 237 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SendRtcp(const uint8_t * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005922"></a>

## cricket::WebRtcVoiceMediaChannel::SetOptions

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 240 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetOptions(const AudioOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005923"></a>

## cricket::WebRtcVoiceMediaChannel::SetRecvCodecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 241 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetRecvCodecs(const std::vector<AudioCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005924"></a>

## cricket::WebRtcVoiceMediaChannel::SetSendCodecs

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 242 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetSendCodecs(const std::vector<AudioCodec> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005925"></a>

## cricket::WebRtcVoiceMediaChannel::SetLocalSource

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 243 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetLocalSource(uint32_t ssrc,AudioSource * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005926"></a>

## cricket::WebRtcVoiceMediaChannel::MuteStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 244 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::MuteStream(uint32_t ssrc,bool mute)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005927"></a>

## cricket::WebRtcVoiceMediaChannel::engine

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 246 · function

```
WebRtcVoiceEngine * cricket::WebRtcVoiceMediaChannel::engine()
```

AST · строки 246–246

```
246 Возвращает engine_
```

<a id="sym-2005928"></a>

## cricket::WebRtcVoiceMediaChannel::CreateVoEChannel

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 247 · prototype

```
int cricket::WebRtcVoiceMediaChannel::CreateVoEChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005929"></a>

## cricket::WebRtcVoiceMediaChannel::DeleteVoEChannel

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 248 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::DeleteVoEChannel(int channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005930"></a>

## cricket::WebRtcVoiceMediaChannel::SetMaxSendBitrate

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 249 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::SetMaxSendBitrate(int bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005931"></a>

## cricket::WebRtcVoiceMediaChannel::SetupRecording

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 250 · prototype

```
void cricket::WebRtcVoiceMediaChannel::SetupRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005932"></a>

## cricket::WebRtcVoiceMediaChannel::MaybeDeregisterUnsignaledRecvStream

Source/ThirdParty/WebRTC/5414/Include/media/engine/webrtc_voice_engine.h, строка 253 · prototype

```
bool cricket::WebRtcVoiceMediaChannel::MaybeDeregisterUnsignaledRecvStream(uint32_t ssrc)
```

Комментарий исходника

```
Check if 'ssrc' is an unsignaled stream, and if so mark it as not being
unsignaled anymore (i.e. it is now removed, or signaled), and return true.
```

<a id="sym-2005933"></a>

## webrtc::DcSctpTransport::DcSctpTransport

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 42 · prototype

```
webrtc::DcSctpTransport::DcSctpTransport(rtc::Thread * network_thread,rtc::PacketTransportInternal * transport,Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005934"></a>

## webrtc::DcSctpTransport::DcSctpTransport

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 45 · prototype

```
webrtc::DcSctpTransport::DcSctpTransport(rtc::Thread * network_thread,rtc::PacketTransportInternal * transport,Clock * clock,std::unique_ptr<dcsctp::DcSctpSocketFactory> socket_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005935"></a>

## webrtc::DcSctpTransport::SetOnConnectedCallback

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 52 · prototype

```
void webrtc::DcSctpTransport::SetOnConnectedCallback(std::function<void ()> callback)
```

Комментарий исходника

```
cricket::SctpTransportInternal
```

<a id="sym-2005936"></a>

## webrtc::DcSctpTransport::SetDataChannelSink

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 53 · prototype

```
void webrtc::DcSctpTransport::SetDataChannelSink(DataChannelSink * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005937"></a>

## webrtc::DcSctpTransport::SetDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 54 · prototype

```
void webrtc::DcSctpTransport::SetDtlsTransport(rtc::PacketTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005938"></a>

## webrtc::DcSctpTransport::Start

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 55 · prototype

```
bool webrtc::DcSctpTransport::Start(int local_sctp_port,int remote_sctp_port,int max_message_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005939"></a>

## webrtc::DcSctpTransport::OpenStream

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 58 · prototype

```
bool webrtc::DcSctpTransport::OpenStream(int sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005940"></a>

## webrtc::DcSctpTransport::ResetStream

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 59 · prototype

```
bool webrtc::DcSctpTransport::ResetStream(int sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005941"></a>

## webrtc::DcSctpTransport::SendData

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 60 · prototype

```
bool webrtc::DcSctpTransport::SendData(int sid,const SendDataParams & params,const rtc::CopyOnWriteBuffer & payload,cricket::SendDataResult * result=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005942"></a>

## webrtc::DcSctpTransport::ReadyToSendData

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 64 · prototype

```
bool webrtc::DcSctpTransport::ReadyToSendData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005943"></a>

## webrtc::DcSctpTransport::max_message_size

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 65 · prototype

```
int webrtc::DcSctpTransport::max_message_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005944"></a>

## webrtc::DcSctpTransport::max_outbound_streams

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 66 · prototype

```
absl::optional<int> webrtc::DcSctpTransport::max_outbound_streams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005945"></a>

## webrtc::DcSctpTransport::max_inbound_streams

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 67 · prototype

```
absl::optional<int> webrtc::DcSctpTransport::max_inbound_streams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2005946"></a>

## webrtc::DcSctpTransport::set_debug_name_for_testing

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 68 · prototype

```
void webrtc::DcSctpTransport::set_debug_name_for_testing(const char * debug_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005947"></a>

## webrtc::DcSctpTransport::SendPacketWithStatus

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 72 · prototype

```
dcsctp::SendPacketStatus webrtc::DcSctpTransport::SendPacketWithStatus(rtc::ArrayView<const uint8_t> data)
```

Комментарий исходника

```
dcsctp::DcSctpSocketCallbacks
```

<a id="sym-2005948"></a>

## webrtc::DcSctpTransport::CreateTimeout

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 74 · prototype

```
std::unique_ptr<dcsctp::Timeout> webrtc::DcSctpTransport::CreateTimeout(webrtc::TaskQueueBase::DelayPrecision precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005949"></a>

## webrtc::DcSctpTransport::TimeMillis

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 76 · prototype

```
dcsctp::TimeMs webrtc::DcSctpTransport::TimeMillis()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005950"></a>

## webrtc::DcSctpTransport::GetRandomInt

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 77 · prototype

```
uint32_t webrtc::DcSctpTransport::GetRandomInt(uint32_t low,uint32_t high)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005951"></a>

## webrtc::DcSctpTransport::OnTotalBufferedAmountLow

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 78 · prototype

```
void webrtc::DcSctpTransport::OnTotalBufferedAmountLow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005952"></a>

## webrtc::DcSctpTransport::OnMessageReceived

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 79 · prototype

```
void webrtc::DcSctpTransport::OnMessageReceived(dcsctp::DcSctpMessage message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005953"></a>

## webrtc::DcSctpTransport::OnError

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 80 · prototype

```
void webrtc::DcSctpTransport::OnError(dcsctp::ErrorKind error,absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005954"></a>

## webrtc::DcSctpTransport::OnAborted

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 81 · prototype

```
void webrtc::DcSctpTransport::OnAborted(dcsctp::ErrorKind error,absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005955"></a>

## webrtc::DcSctpTransport::OnConnected

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 82 · prototype

```
void webrtc::DcSctpTransport::OnConnected()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005956"></a>

## webrtc::DcSctpTransport::OnClosed

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 83 · prototype

```
void webrtc::DcSctpTransport::OnClosed()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005957"></a>

## webrtc::DcSctpTransport::OnConnectionRestarted

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 84 · prototype

```
void webrtc::DcSctpTransport::OnConnectionRestarted()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005958"></a>

## webrtc::DcSctpTransport::OnStreamsResetFailed

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 85 · prototype

```
void webrtc::DcSctpTransport::OnStreamsResetFailed(rtc::ArrayView<const dcsctp::StreamID> outgoing_streams,absl::string_view reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005959"></a>

## webrtc::DcSctpTransport::OnStreamsResetPerformed

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 88 · prototype

```
void webrtc::DcSctpTransport::OnStreamsResetPerformed(rtc::ArrayView<const dcsctp::StreamID> outgoing_streams)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005960"></a>

## webrtc::DcSctpTransport::OnIncomingStreamsReset

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 90 · prototype

```
void webrtc::DcSctpTransport::OnIncomingStreamsReset(rtc::ArrayView<const dcsctp::StreamID> incoming_streams)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005961"></a>

## webrtc::DcSctpTransport::ConnectTransportSignals

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 94 · prototype

```
void webrtc::DcSctpTransport::ConnectTransportSignals()
```

Комментарий исходника

```
Transport callbacks
```

<a id="sym-2005962"></a>

## webrtc::DcSctpTransport::DisconnectTransportSignals

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 95 · prototype

```
void webrtc::DcSctpTransport::DisconnectTransportSignals()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005963"></a>

## webrtc::DcSctpTransport::OnTransportWritableState

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 96 · prototype

```
void webrtc::DcSctpTransport::OnTransportWritableState(rtc::PacketTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005964"></a>

## webrtc::DcSctpTransport::OnTransportReadPacket

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 97 · prototype

```
void webrtc::DcSctpTransport::OnTransportReadPacket(rtc::PacketTransportInternal * transport,const char * data,size_t length,const int64_t &,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005965"></a>

## webrtc::DcSctpTransport::OnTransportClosed

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 102 · prototype

```
void webrtc::DcSctpTransport::OnTransportClosed(rtc::PacketTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005966"></a>

## webrtc::DcSctpTransport::MaybeConnectSocket

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 104 · prototype

```
void webrtc::DcSctpTransport::MaybeConnectSocket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005967"></a>

## webrtc::DcSctpTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 134 · prototype

```
flat_map<dcsctp::StreamID,StreamState> stream_states_ webrtc::DcSctpTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005968"></a>

## webrtc::DcSctpTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 136 · prototype

```
std::function<void ()> on_connected_callback_ webrtc::DcSctpTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005969"></a>

## webrtc::DcSctpTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/media/sctp/dcsctp_transport.h, строка 137 · prototype

```
DataChannelSink * data_channel_sink_ webrtc::DcSctpTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2005970"></a>

## cricket::SctpTransportFactory::SctpTransportFactory

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_factory.h, строка 24 · prototype

```
cricket::SctpTransportFactory::SctpTransportFactory(rtc::Thread * network_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005971"></a>

## cricket::SctpTransportFactory::CreateSctpTransport

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_factory.h, строка 26 · prototype

```
std::unique_ptr<SctpTransportInternal> cricket::SctpTransportFactory::CreateSctpTransport(rtc::PacketTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005972"></a>

## cricket::SctpTransportInternal::~SctpTransportInternal

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 78 · function

```
cricket::SctpTransportInternal::~SctpTransportInternal()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-2005973"></a>

## cricket::SctpTransportInternal::SetOnConnectedCallback

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 80 · prototype

```
void cricket::SctpTransportInternal::SetOnConnectedCallback(std::function<void ()> callback)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005974"></a>

## cricket::SctpTransportInternal::SetDataChannelSink

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 81 · prototype

```
void cricket::SctpTransportInternal::SetDataChannelSink(webrtc::DataChannelSink * sink)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005975"></a>

## cricket::SctpTransportInternal::SetDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 85 · prototype

```
void cricket::SctpTransportInternal::SetDtlsTransport(rtc::PacketTransportInternal * transport)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005976"></a>

## cricket::SctpTransportInternal::Start

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 103 · prototype

```
bool cricket::SctpTransportInternal::Start(int local_sctp_port,int remote_sctp_port,int max_message_size)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005977"></a>

## cricket::SctpTransportInternal::OpenStream

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 116 · prototype

```
bool cricket::SctpTransportInternal::OpenStream(int sid)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005978"></a>

## cricket::SctpTransportInternal::ResetStream

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 121 · prototype

```
bool cricket::SctpTransportInternal::ResetStream(int sid)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005979"></a>

## cricket::SctpTransportInternal::SendData

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 126 · prototype

```
bool cricket::SctpTransportInternal::SendData(int sid,const webrtc::SendDataParams & params,const rtc::CopyOnWriteBuffer & payload,SendDataResult * result=nullptr)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005980"></a>

## cricket::SctpTransportInternal::ReadyToSendData

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 137 · prototype

```
bool cricket::SctpTransportInternal::ReadyToSendData()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005981"></a>

## cricket::SctpTransportInternal::max_message_size

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 139 · prototype

```
int cricket::SctpTransportInternal::max_message_size() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005982"></a>

## cricket::SctpTransportInternal::max_outbound_streams

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 142 · prototype

```
absl::optional<int> cricket::SctpTransportInternal::max_outbound_streams() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005983"></a>

## cricket::SctpTransportInternal::max_inbound_streams

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 144 · prototype

```
absl::optional<int> cricket::SctpTransportInternal::max_inbound_streams() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005984"></a>

## cricket::SctpTransportInternal::set_debug_name_for_testing

Source/ThirdParty/WebRTC/5414/Include/media/sctp/sctp_transport_internal.h, строка 147 · prototype

```
void cricket::SctpTransportInternal::set_debug_name_for_testing(const char * debug_name)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2005985"></a>

## webrtc::AsyncAudioProcessing::Factory::Factory

Source/ThirdParty/WebRTC/5414/Include/modules/async_audio_processing/async_audio_processing.h, строка 35 · prototype

```
webrtc::AsyncAudioProcessing::Factory::Factory(const Factory &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005986"></a>

## webrtc::AsyncAudioProcessing::Factory::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/async_audio_processing/async_audio_processing.h, строка 36 · prototype

```
Factory & webrtc::AsyncAudioProcessing::Factory::operator =(const Factory &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005987"></a>

## webrtc::AsyncAudioProcessing::Factory::~Factory

Source/ThirdParty/WebRTC/5414/Include/modules/async_audio_processing/async_audio_processing.h, строка 38 · prototype

```
webrtc::AsyncAudioProcessing::Factory::~Factory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005988"></a>

## webrtc::AsyncAudioProcessing::Factory::Factory

Source/ThirdParty/WebRTC/5414/Include/modules/async_audio_processing/async_audio_processing.h, строка 39 · prototype

```
webrtc::AsyncAudioProcessing::Factory::Factory(AudioFrameProcessor & frame_processor,TaskQueueFactory & task_queue_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005989"></a>

## webrtc::AsyncAudioProcessing::Factory::CreateAsyncAudioProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/async_audio_processing/async_audio_processing.h, строка 42 · prototype

```
std::unique_ptr<AsyncAudioProcessing> webrtc::AsyncAudioProcessing::Factory::CreateAsyncAudioProcessing(AudioFrameProcessor::OnAudioFrameCallback on_frame_processed_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005990"></a>

## webrtc::AsyncAudioProcessing::AsyncAudioProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/async_audio_processing/async_audio_processing.h, строка 50 · prototype

```
webrtc::AsyncAudioProcessing::AsyncAudioProcessing(const AsyncAudioProcessing &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005991"></a>

## webrtc::AsyncAudioProcessing::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/async_audio_processing/async_audio_processing.h, строка 51 · prototype

```
AsyncAudioProcessing & webrtc::AsyncAudioProcessing::operator =(const AsyncAudioProcessing &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005992"></a>

## webrtc::AsyncAudioProcessing::~AsyncAudioProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/async_audio_processing/async_audio_processing.h, строка 53 · prototype

```
webrtc::AsyncAudioProcessing::~AsyncAudioProcessing()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005993"></a>

## webrtc::AsyncAudioProcessing::AsyncAudioProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/async_audio_processing/async_audio_processing.h, строка 60 · prototype

```
webrtc::AsyncAudioProcessing::AsyncAudioProcessing(AudioFrameProcessor & frame_processor,TaskQueueFactory & task_queue_factory,AudioFrameProcessor::OnAudioFrameCallback on_frame_processed_callback)
```

Комментарий исходника

```
Creates AsyncAudioProcessing which will pass audio frames to
`frame_processor` on `task_queue_` and reply with processed frames passed
into `on_frame_processed_callback`, which is posted back onto
`task_queue_`. `task_queue_` is created using the provided
`task_queue_factory`.
```

<a id="sym-2005994"></a>

## webrtc::AsyncAudioProcessing::Process

Source/ThirdParty/WebRTC/5414/Include/modules/async_audio_processing/async_audio_processing.h, строка 66 · prototype

```
void webrtc::AsyncAudioProcessing::Process(std::unique_ptr<AudioFrame> frame)
```

Комментарий исходника

```
Accepts `frame` for asynchronous processing. Thread-safe.
```

<a id="sym-2005995"></a>

## webrtc::test::AcmReceiveTestOldApi::AcmReceiveTestOldApi

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 40 · prototype

```
webrtc::test::AcmReceiveTestOldApi::AcmReceiveTestOldApi(PacketSource * packet_source,AudioSink * audio_sink,int output_freq_hz,NumOutputChannels exptected_output_channels,rtc::scoped_refptr<AudioDecoderFactory> decoder_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2005996"></a>

## webrtc::test::AcmReceiveTestOldApi::~AcmReceiveTestOldApi

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 45 · prototype

```
webrtc::test::AcmReceiveTestOldApi::~AcmReceiveTestOldApi()
```

Реализация для этой записи пока не установлена.

<a id="sym-2005997"></a>

## webrtc::test::AcmReceiveTestOldApi::AcmReceiveTestOldApi

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 47 · prototype

```
webrtc::test::AcmReceiveTestOldApi::AcmReceiveTestOldApi(const AcmReceiveTestOldApi &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2005998"></a>

## webrtc::test::AcmReceiveTestOldApi::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 48 · prototype

```
AcmReceiveTestOldApi & webrtc::test::AcmReceiveTestOldApi::operator =(const AcmReceiveTestOldApi &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2005999"></a>

## webrtc::test::AcmReceiveTestOldApi::RegisterDefaultCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 51 · prototype

```
void webrtc::test::AcmReceiveTestOldApi::RegisterDefaultCodecs()
```

Комментарий исходника

```
Registers the codecs with default parameters from ACM.
```

<a id="sym-2006000"></a>

## webrtc::test::AcmReceiveTestOldApi::RegisterNetEqTestCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 55 · prototype

```
void webrtc::test::AcmReceiveTestOldApi::RegisterNetEqTestCodecs()
```

Комментарий исходника

```
Registers codecs with payload types matching the pre-encoded NetEq test
files.
```

